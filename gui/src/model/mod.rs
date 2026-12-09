//! What the overview shows, worked out from the core's replies: the six
//! first replies as types ([`reply`]), and the QML window's pure functions
//! over them, ported one to one, each with the lines of the QML it comes
//! from. UPCOMING's rows are [`upcoming`]'s; the chart's lines, the
//! sidebar's figures and the legend are [`lines`]'s; how the chart scales,
//! places and colours its lines, and what its readout says, are
//! [`chart`]'s. The dates everything is as of are `today::AsOf`'s, and how
//! a date is shown is [`dates`]'s. A recurring payment's rule, as the forms
//! build it and read it back, is [`rule`]'s, and how well a search matches
//! what the window searches, [`rank`]'s. Nothing here draws.
//!
//! Amounts are minor units in an i64 ([`Minor`]), as the core keeps them.
//! The QML held them as JavaScript numbers, which are doubles: exact up to
//! 2^53, and past it already rounded when the reply's JSON was parsed
//! (MinkaLink's NdjsonRpc.qml:63). Here every amount is read to the unit.
//! Where the QML added amounts up, the port adds in i128 and clamps the sum
//! to i64's range ([`total`]): within 2^53 of zero the figure is the QML's.
//! A float enters in one place, where the chart turns a balance into a
//! height (`chart::unit`).
//!
//! Every amount is written by `minka_ledger::money::format_minor`, the
//! core's own rule, at its currency's scale ([`Scales`]). The QML's copy of
//! that rule, services/Money.qml, is not ported: for every amount within
//! 2^53 of zero it writes what format_minor writes, and past that it writes
//! the double the amount had been rounded to.

pub mod chart;
pub mod dates;
pub mod lines;
pub mod rank;
pub mod reply;
pub mod rule;
pub mod upcoming;

use minka_ledger::money::{Minor, format_minor};
use reply::Currency;
use std::collections::HashMap;

/// The scale of a currency currency.list did not name, as before its first
/// answer (services/Money.qml:42-47).
pub const FALLBACK_DIGITS: u32 = 2;

/// Each currency's scale, its `minor_digits`, as currency.list answers
/// them: what services/Money.qml keeps (Money.qml:20-34) and writes amounts
/// with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scales(HashMap<String, u32>);

impl Scales {
    pub fn of(currencies: &[Currency]) -> Scales {
        Scales(
            currencies
                .iter()
                .map(|currency| (currency.code.clone(), currency.minor_digits))
                .collect(),
        )
    }

    /// A currency's scale, or 2 for a code it was not told of
    /// (`Money.digits`, Money.qml:44-47).
    pub fn digits(&self, code: &str) -> u32 {
        self.known(code).unwrap_or(FALLBACK_DIGITS)
    }

    /// A currency's scale, if it was told of it. An amount the forms send
    /// is read at a scale told, never at the 2 of [`Scales::digits`]: "1000"
    /// typed for yen before currency.list has answered would go to the
    /// book as 100000.
    pub fn known(&self, code: &str) -> Option<u32> {
        self.0.get(code).copied()
    }

    /// An amount at its currency's scale: a `-` before it below zero, no
    /// symbol and no separators (`Money.format`, Money.qml:50-62).
    pub fn format(&self, minor: Minor, code: &str) -> String {
        format_minor(minor, self.digits(code))
    }

    /// The same, with the code after it (`Money.formatWith`,
    /// Money.qml:65-67).
    pub fn format_with(&self, minor: Minor, code: &str) -> String {
        format!("{} {code}", self.format(minor, code))
    }
}

/// What an account is: the four kinds the core knows, in the order the new
/// account form offers them (shell.qml:607).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Asset,
    Liability,
    Income,
    Expense,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Asset, Kind::Liability, Kind::Income, Kind::Expense];

    /// The word the core takes and answers.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Asset => "asset",
            Kind::Liability => "liability",
            Kind::Income => "income",
            Kind::Expense => "expense",
        }
    }

    /// The kind the core's `word` is, if it is one.
    pub fn of(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// Whether an account of this kind holds money, and so may start with
    /// a balance, and money may pass through it: an income or an expense
    /// account is a running total of what flowed, which starts at zero
    /// (shell.qml:645-652, modules/EntryForm.qml:91-93).
    pub fn holds(self) -> bool {
        matches!(self, Kind::Asset | Kind::Liability)
    }
}

/// Amounts added up, as the QML's `+=` adds them (shell.qml:260-263,
/// :364-369), but in i128, so no partial sum overflows, and clamped to
/// i64's range. While every amount and every partial sum is within 2^53 of
/// zero the figure is the QML's; past that the QML's doubles had lost the
/// unit, and this has not. Past i64's own ends, which no balance of the
/// core reaches since the core keeps its own in an i64, it stops at the
/// end rather than wrapping.
pub fn total(amounts: impl IntoIterator<Item = Minor>) -> Minor {
    let sum: i128 = amounts.into_iter().map(i128::from).sum();
    // In range once clamped.
    sum.clamp(i128::from(Minor::MIN), i128::from(Minor::MAX)) as Minor
}

#[cfg(test)]
pub(crate) mod tests {
    use super::chart::Chart;
    use super::lines::{Sources, chart_account_ids, legend, sidebar};
    use super::upcoming::{Tone, group_upcoming};
    use super::*;
    use crate::core::Core;
    use crate::core::tests::{Scratch, book as named_book};
    use crate::shot::seed;
    use crate::state::AppState;
    use crate::theme::{RED, TEXT};
    use crate::today::tests::day;
    use crate::today::{AsOf, iso};
    use minka_ledger::Book;
    use serde_json::{Value, json};
    use std::cell::RefCell;
    use std::rc::Rc;

    pub(crate) fn currency(code: &str, digits: u32) -> Currency {
        Currency {
            code: code.into(),
            minor_digits: digits,
            name: code.into(),
            accounts: 0,
            postings: 0,
            is_display: false,
        }
    }

    /// Scales for the currencies named, as currency.list would give them.
    pub(crate) fn scales(digits: &[(&str, u32)]) -> Scales {
        let currencies: Vec<Currency> = digits.iter().map(|&(code, d)| currency(code, d)).collect();
        Scales::of(&currencies)
    }

    #[test]
    fn a_currencys_scale_is_currency_lists_and_2_for_a_code_it_did_not_name() {
        // services/Money.qml:24-34, :44-47.
        let scales = scales(&[("GBP", 2), ("JPY", 0), ("BHD", 3), ("BTC", 8)]);
        assert_eq!(
            ["GBP", "JPY", "BHD", "BTC", "XYZ"].map(|code| scales.digits(code)),
            [2, 0, 3, 8, FALLBACK_DIGITS]
        );
        assert_eq!(Scales::default().digits("GBP"), 2);
        // Known only when told.
        assert_eq!(scales.known("JPY"), Some(0));
        assert_eq!(scales.known("XYZ"), None);
        assert_eq!(Scales::default().known("GBP"), None);
    }

    #[test]
    fn an_amount_is_written_by_format_minor_at_its_currencys_scale() {
        // What services/Money.qml:50-67 wrote, and :44-47 before
        // currency.list has answered.
        let scales = scales(&[("GBP", 2), ("JPY", 0), ("BHD", 3), ("BTC", 8)]);
        assert_eq!(scales.format(303_851, "GBP"), "3038.51");
        assert_eq!(scales.format(-5, "GBP"), "-0.05");
        assert_eq!(scales.format(1_000, "JPY"), "1000");
        assert_eq!(scales.format(-1_000, "JPY"), "-1000");
        assert_eq!(scales.format(1_234, "BHD"), "1.234");
        assert_eq!(scales.format(1, "BTC"), "0.00000001");
        // Before currency.list has answered: 2 digits, whatever the code.
        assert_eq!(Scales::default().format(1_000, "JPY"), "10.00");
        assert_eq!(scales.format_with(-12_000, "GBP"), "-120.00 GBP");
        assert_eq!(scales.format_with(900, "JPY"), "900 JPY");
    }

    /// services/Money.qml:50-62 as JavaScript runs it, in doubles, to
    /// compare with format_minor. Not used to write anything.
    fn money_qml(minor: f64, digits: u32) -> String {
        let sign = if minor < 0.0 { "-" } else { "" };
        let abs = minor.abs();
        if digits == 0 {
            return format!("{sign}{abs}");
        }
        let unit = 10f64.powi(digits as i32);
        let whole = (abs / unit).floor();
        let frac = format!("{}", abs % unit);
        format!("{sign}{whole}.{frac:0>width$}", width = digits as usize)
    }

    #[test]
    fn money_qml_writes_what_format_minor_writes_for_every_amount_within_2_53_of_zero() {
        const LIMIT: i64 = 1 << 53;
        for digits in 0..=8 {
            let scale = 10_i64.pow(digits);
            let amounts = [
                0,
                1,
                5,
                99,
                100,
                101,
                12_345,
                123_456_789,
                scale - 1,
                scale,
                scale + 1,
                LIMIT - scale - 1,
                LIMIT - 1,
                LIMIT,
            ];
            for amount in amounts.into_iter().flat_map(|a| [a, -a]) {
                assert_eq!(
                    money_qml(amount as f64, digits),
                    format_minor(amount, digits),
                    "{amount} at {digits} digits"
                );
            }
        }
    }

    #[test]
    fn past_2_53_the_qml_wrote_the_double_its_amount_had_been_rounded_to() {
        // The first whole number a double cannot hold is read as the one
        // below it, and so written.
        let amount: i64 = (1 << 53) + 1;
        assert_eq!(format_minor(amount, 2), "90071992547409.93");
        assert_eq!(money_qml(amount as f64, 2), "90071992547409.92");
    }

    #[test]
    fn a_kind_is_the_cores_word_for_it() {
        for kind in Kind::ALL {
            assert_eq!(Kind::of(kind.word()), Some(kind));
        }
        assert_eq!(Kind::of("equity"), None);
        assert_eq!(Kind::of("Asset"), None);
    }

    #[test]
    fn a_total_is_exact_and_stops_at_i64s_ends() {
        // shell.qml:260-263 and :364-369 add with `+=`, in doubles; this
        // adds in i128.
        assert_eq!(total(Vec::new()), 0);
        assert_eq!(total([1_i64 << 53, 1, 1]), (1_i64 << 53) + 2);
        assert_eq!(total([Minor::MAX, 1]), Minor::MAX);
        assert_eq!(total([Minor::MIN, -1]), Minor::MIN);
        // A sum that leaves i64's range on the way and comes back is exact.
        assert_eq!(total([Minor::MAX, 10, -20]), Minor::MAX - 10);
    }

    fn call(book: &mut Book, method: &str, params: Value) -> Value {
        book.call(method, params)
            .unwrap_or_else(|e| panic!("{method}: {e}"))
    }

    fn id_of(made: &Value) -> i64 {
        made["id"].as_i64().unwrap()
    }

    /// The JSON list under `answer`.
    fn listed(answer: &Option<Value>) -> &Vec<Value> {
        answer.as_ref().unwrap().as_array().unwrap()
    }

    #[test]
    fn a_books_first_answers_read_by_the_model_give_the_cores_own_figures() {
        // A book of its own, in this test's directory: the seeded picture's
        // (`shot::seed`: a current account in pounds, a travel card in
        // euros, savings opened before the chart's window starts, so they
        // carry a balance into it, a card owed on and paid off in part on
        // the 20th, payments before and after 5/12/2026, the rent each month
        // from January and a cheaper rent in a what-if), and yen in cash,
        // whose scale is 0 digits.
        let scratch = Scratch::new("model-book");
        let file = scratch.0.join("book.db");
        let mut book = Book::open(file.to_str().unwrap()).unwrap();
        seed(&mut book).unwrap();
        let account =
            |book: &mut Book, name: &str, kind: &str, currency: &str, opening: i64, on: &str| {
                id_of(&call(
                    book,
                    "account.create",
                    json!({ "name": name, "kind": kind, "currency": currency,
                            "opening_minor": opening, "opening_on": on }),
                ))
            };
        account(&mut book, "Yen", "asset", "JPY", 12_345, "2026-11-20");
        let what_if = id_of(&call(&mut book, "scenario.list", json!({}))[0]);

        // Asked as the window asks, as of 5/12/2026: AppState::refresh's
        // six requests, each answered by the book through Book::call.
        let window = AsOf::of(day(2026, 12, 5));
        let book = Rc::new(RefCell::new(book));
        let answering = book.clone();
        let state = AppState::new(Some(named_book()), window.today);
        state.attach(Core::local(state.core, move |method, params| {
            crate::core::answered_by(&mut answering.borrow_mut(), method, params)
        }));
        state.refresh();
        state.attach(Core::none(state.core));
        assert_eq!(
            state.core.error.get_untracked(),
            "",
            "every request was answered"
        );
        let loaded = state.loaded.get_untracked();
        let answer = |reply: &Option<Value>| reply.clone().expect("answered");

        // Every reply is read, a row to a row.
        let balances = reply::balances(&answer(&loaded.balances)).unwrap();
        let history = reply::history(&answer(&loaded.history)).unwrap();
        let currencies = reply::currencies(&answer(&loaded.currencies)).unwrap();
        let projection = reply::projection(&answer(&loaded.projection)).unwrap();
        let scenarios = reply::scenarios(&answer(&loaded.scenarios)).unwrap();
        assert_eq!(balances.len(), listed(&loaded.balances).len());
        assert_eq!(history.len(), listed(&loaded.history).len());
        assert_eq!(
            reply::accounts(&answer(&loaded.accounts)).unwrap().len(),
            listed(&loaded.accounts).len()
        );
        assert_eq!(currencies.len(), listed(&loaded.currencies).len());
        // The what-if has one payment of its own, the cheaper rent, and puts
        // it in the place of one of the book's, the rent.
        assert_eq!(
            (
                scenarios.len(),
                scenarios[0].series_count,
                scenarios[0].supersedes_count
            ),
            (1, 1, 1)
        );
        let raw = loaded.projection.as_ref().unwrap();
        assert_eq!(
            projection.occurrences.len(),
            raw["occurrences"].as_array().unwrap().len()
        );
        assert_eq!(
            projection.balances.len(),
            raw["balances"].as_array().unwrap().len()
        );
        assert_eq!(
            (projection.as_of, projection.horizon),
            (window.today, window.horizon)
        );

        // The sidebar's figures are account.balances', amount for amount,
        // each written at the scale currency.list gives its currency.
        let scales = Scales::of(&currencies);
        let digits_of = |code: &str| -> u32 {
            let found = listed(&loaded.currencies)
                .iter()
                .find(|c| c["code"] == code)
                .unwrap();
            found["minor_digits"].as_u64().unwrap() as u32
        };
        assert_eq!(digits_of("JPY"), 0);
        let rows = sidebar(&balances, &scales);
        let raw_balances = listed(&loaded.balances);
        assert_eq!(rows.len(), raw_balances.len());
        for (row, raw) in rows.iter().zip(raw_balances) {
            let minor = raw["balance_minor"].as_i64().unwrap();
            assert_eq!(row.account_id, raw["account_id"].as_i64().unwrap());
            assert_eq!(row.name, raw["name"].as_str().unwrap());
            assert_eq!(
                row.figure,
                format_minor(minor, digits_of(raw["currency"].as_str().unwrap()))
            );
            assert_eq!(row.figure_colour, if minor < 0 { RED } else { TEXT });
        }
        let figure = |name: &str| {
            rows.iter()
                .find(|row| row.name == name)
                .unwrap()
                .figure
                .clone()
        };
        assert_eq!(
            ["Current", "Travel card", "Savings", "Yen", "Card"].map(figure),
            ["3038.51", "196.20", "1250.00", "12345", "-120.00"]
        );

        // Each account's line is account.history's points, then today at
        // account.balances' figure, then forecast.project's points, amount
        // for amount. (Nothing in this book moves on 5/12, so neither the
        // history nor the projection has a point on today.)
        let today = iso(window.today);
        let raw_projected = raw["balances"].as_array().unwrap();
        assert!(raw_projected.iter().all(|b| b["on"] != today.as_str()));
        // What the savings carry into the window, as the core answers it.
        let opening_of = |name: &str| {
            listed(&loaded.history)
                .iter()
                .find(|h| h["name"] == name)
                .unwrap()["opening_minor"]
                .as_i64()
                .unwrap()
        };
        assert_eq!(opening_of("Savings"), 50_000);
        let sources = Sources {
            window,
            balances: &balances,
            history: &history,
            projected: &projection.balances,
        };
        for raw in raw_balances {
            let id = raw["account_id"].as_i64().unwrap();
            let raw_history = listed(&loaded.history)
                .iter()
                .find(|h| h["account_id"] == id)
                .unwrap();
            let mut expected = vec![(
                iso(window.history_from),
                raw_history["opening_minor"].as_i64().unwrap(),
            )];
            for point in raw_history["points"].as_array().unwrap() {
                expected.push((
                    point["on"].as_str().unwrap().to_owned(),
                    point["balance_minor"].as_i64().unwrap(),
                ));
            }
            expected.push((today.clone(), raw["balance_minor"].as_i64().unwrap()));
            for point in raw_projected.iter().filter(|b| b["account_id"] == id) {
                expected.push((
                    point["on"].as_str().unwrap().to_owned(),
                    point["balance_minor"].as_i64().unwrap(),
                ));
            }
            let line = sources.line_for(id);
            let drawn: Vec<(String, i64)> = line
                .points
                .iter()
                .map(|p| (iso(p.on), p.balance_minor))
                .collect();
            assert_eq!(drawn, expected, "{}", line.label);
            assert_eq!(line.label, raw["name"].as_str().unwrap());
        }

        // The totals: all assets in euros, in pounds and in yen, and the
        // card, each ending where the core's last figures for its accounts
        // add up to.
        let lines = sources.chart_lines(&[]);
        let last_of = |id: i64| -> i64 {
            raw_projected
                .iter()
                .rev()
                .find(|b| b["account_id"] == id)
                .or_else(|| raw_balances.iter().find(|b| b["account_id"] == id))
                .unwrap()["balance_minor"]
                .as_i64()
                .unwrap()
        };
        let ends_of = |kind: &str, currency: &str| -> i64 {
            raw_balances
                .iter()
                .filter(|b| b["kind"] == kind && b["currency"] == currency)
                .map(|b| last_of(b["account_id"].as_i64().unwrap()))
                .sum()
        };
        let chips = legend(&lines, &[], &scales);
        assert_eq!(
            chips
                .iter()
                .map(|chip| (chip.label.as_str(), chip.end_minor))
                .collect::<Vec<_>>(),
            [
                ("all assets · EUR", ends_of("asset", "EUR")),
                ("all assets · GBP", ends_of("asset", "GBP")),
                ("all assets · JPY", ends_of("asset", "JPY")),
                ("total liabilities · GBP", ends_of("liability", "GBP")),
            ]
        );
        // Twelve rents from January take the pounds below zero; the yen
        // stay as they are; the card is £70 down from £120.
        assert_eq!(
            chips
                .iter()
                .map(|chip| chip.end.as_str())
                .collect::<Vec<_>>(),
            ["196.20", "-6606.49", "12345", "-70.00"]
        );
        // The chart runs from a year back to the last rent, not to the
        // horizon, and today is inside it.
        let chart = Chart::of(&lines, window.today);
        assert_eq!(chart.ends(), Some((window.history_from, day(2027, 12, 1))));
        assert!(
            chart
                .today_x(super::chart::Plot {
                    width: 600.0,
                    height: 200.0
                })
                .is_some()
        );

        // UPCOMING: the shop on the 9th and the card payment, both in the
        // book already, then a rent a month.
        let charted = chart_account_ids(&[], &balances);
        let upcoming = group_upcoming(&projection.occurrences, &charted, window.today, &scales);
        let said: Vec<(String, String, Tone, bool)> = upcoming
            .iter()
            .map(|row| {
                (
                    iso(row.value_on),
                    row.amount_text.clone(),
                    row.tone,
                    row.recorded,
                )
            })
            .collect();
        assert_eq!(said.len(), 14, "{said:?}");
        assert_eq!(
            said[0],
            ("2026-12-09".into(), "-45.00".into(), Tone::Out, true)
        );
        assert_eq!(
            said[1],
            ("2026-12-20".into(), "50.00".into(), Tone::Plain, true)
        );
        assert_eq!(
            said[2],
            ("2027-01-01".into(), "-900.00".into(), Tone::Out, false)
        );
        assert!(
            upcoming[2..]
                .iter()
                .all(|row| row.editable && row.route == "Current → Rent")
        );
        assert_eq!(upcoming[1].route, "Current → Card");

        // With the what-if on, its cheaper rent is there in the rent's
        // place, marked, and the rent is not.
        let on = book
            .borrow_mut()
            .call(
                "forecast.project",
                json!({ "as_of": today, "horizon": iso(window.horizon), "scenarios": [what_if] }),
            )
            .unwrap();
        let on = super::reply::projection(&on).unwrap();
        let upcoming = group_upcoming(&on.occurrences, &charted, window.today, &scales);
        let what_ifs: Vec<&str> = upcoming
            .iter()
            .filter(|row| row.hypothetical)
            .map(|row| row.amount_text.as_str())
            .collect();
        assert_eq!(what_ifs, ["-700.00"; 12]);
        assert_eq!(upcoming.len(), 14);
        assert!(upcoming.iter().all(|row| row.amount_text != "-900.00"));
        drop(book);
    }
}
