//! UPCOMING: what is coming, a row to a payment (shell.qml:206-295) and
//! how a row reads (shell.qml:1063-1117).
//!
//! The projection's occurrences are legs, because the core's walk of the
//! balances needs them so. A row is a payment: a payment in the book, a
//! wave of a recurring chain, or the slot of a recurring payment or a
//! rule, with every leg of it. A row shows when one of its legs is on an
//! account the chart draws, and its amount is what those accounts gain or
//! lose by it.

use super::dates::dmy;
use super::reply::Occurrence;
use super::{Scales, total};
use crate::theme::{OK_GREEN, PURPLE, RED, TEXT, TEXT_FAINT, WARN_AMBER};
use crate::today::iso;
use chrono::NaiveDate;
use minka_ledger::money::Minor;
use std::collections::{BTreeMap, HashMap};

/// What a row stands for, and so what its legs are grouped by
/// (shell.qml:222-225). The QML grouped by the key's text ([`RowKey::text`]);
/// here legs are grouped by its parts, so two rows are never taken for one,
/// whatever a kind is called. For every kind the core writes the two are
/// the same.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RowKey {
    /// A payment in the book, dated after today.
    Payment(i64),
    /// One wave of a recurring chain: its hops, which share the slot.
    Wave { chain_id: i64, slot: NaiveDate },
    /// A slot of a recurring payment, or a rule's legs on a day. What made
    /// it is part of the key: an interest rule and a payment rule can have
    /// the same id, and the legs of both carry it negated.
    Made {
        kind: String,
        series_id: i64,
        slot: NaiveDate,
    },
}

impl RowKey {
    /// The key of the row a leg belongs to.
    pub fn of(leg: &Occurrence) -> RowKey {
        match (leg.txn_id, leg.chain_id) {
            (Some(txn), _) => RowKey::Payment(txn),
            (None, Some(chain_id)) => RowKey::Wave {
                chain_id,
                slot: leg.occurrence_on,
            },
            (None, None) => RowKey::Made {
                kind: leg.kind.clone(),
                series_id: leg.series_id,
                slot: leg.occurrence_on,
            },
        }
    }

    /// The key as the QML writes it: `t31`, `c2:2026-12-12`,
    /// `interest:-3:2026-12-31`. The rows of a day are in the order of
    /// these, as text (shell.qml:292-293).
    pub fn text(&self) -> String {
        match self {
            RowKey::Payment(txn) => format!("t{txn}"),
            RowKey::Wave { chain_id, slot } => format!("c{chain_id}:{}", iso(*slot)),
            RowKey::Made {
                kind,
                series_id,
                slot,
            } => format!("{kind}:{series_id}:{}", iso(*slot)),
        }
    }
}

/// How a row's amount reads (`tone`, shell.qml:278, drawn :1112-1113).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Money leaves the accounts the chart draws.
    Out,
    /// Neither: a transfer between two of them, nothing on them at all, or
    /// a conversion, whose two amounts do not add up.
    Plain,
    /// Money arrives on them.
    In,
}

impl Tone {
    /// Red out, green in, the text colour otherwise (shell.qml:1112-1113).
    pub fn colour(self) -> u32 {
        match self {
            Tone::Out => RED,
            Tone::Plain => TEXT,
            Tone::In => OK_GREEN,
        }
    }
}

/// A row of UPCOMING (shell.qml:271-290).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpcomingRow {
    pub key: RowKey,
    /// When the money moves: the earliest day of the row's legs.
    pub value_on: NaiveDate,
    /// The slot, before a weekend moved it.
    pub occurrence_on: NaiveDate,
    pub description: String,
    /// Where the money goes: the account it leaves, then where each hop
    /// arrives, joined by arrows.
    pub route: String,
    /// What the accounts the chart draws gain or lose, written at the
    /// currency's scale: signed, or the size of a transfer between two of
    /// them, or what left and what arrived across a conversion.
    pub amount_text: String,
    pub tone: Tone,
    /// How many hops its chain has, 0 for a payment that is no chain's.
    pub chain_len: i64,
    /// A payment in the book, dated after today.
    pub recorded: bool,
    /// Only a slot of a recurring payment can be changed or recorded: not a
    /// rule's leg, and not a payment in the book.
    pub editable: bool,
    /// A weekend or a change moved the money off its slot's day.
    pub moved: bool,
    /// A slot whose money was owed before today and is not recorded: the
    /// projection counts it today.
    pub due: bool,
    /// A what-if's, not the book's own.
    pub hypothetical: bool,
    /// The leg that speaks for the row: the first hop's first leg that
    /// money leaves, or its first leg.
    pub rep: Occurrence,
}

impl UpcomingRow {
    /// What the row says between its date and its amount
    /// (shell.qml:1089-1093): the description, the hops of a chain, that it
    /// is due or where a weekend moved it from, and the route. The day it
    /// was moved from is written as the window shows a date, where the QML
    /// wrote it as the core sends it.
    pub fn text(&self) -> String {
        let mut text = self.description.clone();
        if self.chain_len > 1 {
            text.push_str(&format!("  ⛓ {} hops", self.chain_len));
        }
        if self.due {
            text.push_str("  (due, not yet recorded)");
        } else if self.moved {
            text.push_str(&format!("  (moved from {})", dmy(self.occurrence_on)));
        }
        text.push_str("   ");
        text.push_str(&self.route);
        text
    }

    /// The date's colour: amber while it is due (shell.qml:1083).
    pub fn date_colour(&self) -> u32 {
        if self.due { WARN_AMBER } else { TEXT_FAINT }
    }

    /// The word after the text (shell.qml:1103-1108): "recorded" for a
    /// payment in the book, so it is not taken for a projection, and
    /// "what-if" for a scenario's, so it is not taken for a commitment, in
    /// purple. None for the rest.
    pub fn tag(&self) -> Option<(&'static str, u32)> {
        if !(self.recorded || self.hypothetical) {
            return None;
        }
        let text = if self.recorded { "recorded" } else { "what-if" };
        let colour = if self.hypothetical {
            PURPLE
        } else {
            TEXT_FAINT
        };
        Some((text, colour))
    }
}

/// The rows of UPCOMING (`groupUpcoming`, shell.qml:217-295): the legs of
/// the projection grouped a row to a payment ([`RowKey`]), in the order
/// each row's first leg comes; the rows with a leg on a `charted` account
/// kept; sorted by date, and the rows of a day by their keys as text.
///
/// The amount adds the legs on charted accounts in one currency. The QML
/// added doubles, exact within 2^53 of zero; this adds as [`total`] does.
/// The size of a leg is its amount written without its sign (`size`), so
/// i64's lowest amount, past what the QML could hold, is written to the
/// unit.
pub fn group_upcoming(
    occurrences: &[Occurrence],
    charted: &[i64],
    today: NaiveDate,
    scales: &Scales,
) -> Vec<UpcomingRow> {
    let mut groups: Vec<(RowKey, Vec<&Occurrence>)> = Vec::new();
    let mut found: HashMap<RowKey, usize> = HashMap::new();
    for leg in occurrences {
        let key = RowKey::of(leg);
        match found.get(&key) {
            Some(&at) => groups[at].1.push(leg),
            None => {
                found.insert(key.clone(), groups.len());
                groups.push((key, vec![leg]));
            }
        }
    }

    let mut rows = Vec::new();
    for (key, legs) in groups {
        if !legs.iter().any(|leg| charted.contains(&leg.account_id)) {
            continue;
        }
        // Hops in order; a payment that is no chain's is one hop
        // (shell.qml:239-245).
        let mut hops: BTreeMap<i64, Vec<&Occurrence>> = BTreeMap::new();
        for leg in &legs {
            hops.entry(leg.chain_seq.unwrap_or(0))
                .or_default()
                .push(leg);
        }
        // The account money leaves, then where each hop arrives
        // (shell.qml:246-254).
        let mut route: Vec<String> = Vec::new();
        for hop in hops.values() {
            let leaving: Vec<&str> = hop
                .iter()
                .filter(|leg| leg.amount_minor < 0)
                .map(|leg| leg.account.as_str())
                .collect();
            let arriving: Vec<&str> = hop
                .iter()
                .filter(|leg| leg.amount_minor > 0)
                .map(|leg| leg.account.as_str())
                .collect();
            if route.is_empty() && !leaving.is_empty() {
                route.push(leaving.join(" + "));
            }
            if !arriving.is_empty() {
                route.push(arriving.join(" + "));
            }
        }
        let Some(first) = hops.values().next() else {
            continue;
        };
        let rep = first
            .iter()
            .copied()
            .find(|leg| leg.amount_minor < 0)
            .unwrap_or(first[0]);
        // Minor units add up only within one currency: across a conversion
        // the row says what left and what arrived (shell.qml:257-268).
        let arrived = first
            .iter()
            .copied()
            .find(|leg| leg.amount_minor > 0 && leg.currency != rep.currency);
        let net = total(
            legs.iter()
                .filter(|leg| charted.contains(&leg.account_id) && leg.currency == rep.currency)
                .map(|leg| leg.amount_minor),
        );
        let amount_text = match arrived {
            Some(arrived) => format!(
                "{} {} → {}",
                size(scales, rep.amount_minor, &rep.currency),
                rep.currency,
                scales.format_with(arrived.amount_minor, &arrived.currency)
            ),
            None if net != 0 => scales.format(net, &rep.currency),
            None => size(scales, rep.amount_minor, &rep.currency),
        };
        let tone = match (arrived, net) {
            (Some(_), _) | (None, 0) => Tone::Plain,
            (None, net) if net < 0 => Tone::Out,
            (None, _) => Tone::In,
        };
        let recorded = rep.txn_id.is_some();
        let slot = rep.kind == "series";
        rows.push(UpcomingRow {
            key,
            value_on: legs
                .iter()
                .map(|leg| leg.value_on)
                .min()
                .unwrap_or(rep.value_on),
            occurrence_on: rep.occurrence_on,
            description: rep.description.clone(),
            route: route.join(" → "),
            amount_text,
            tone,
            chain_len: rep.chain_len.unwrap_or(0),
            recorded,
            editable: slot && rep.series_id > 0 && !recorded,
            moved: slot && rep.value_on != rep.occurrence_on,
            due: slot && rep.value_on < today,
            hypothetical: rep.scenario_id.is_some(),
            rep: rep.clone(),
        });
    }
    rows.sort_by_cached_key(|row| (row.value_on, row.key.text()));
    rows
}

/// An amount's size at its currency's scale (`Math.abs`, shell.qml:266,
/// :268): the amount written, less its sign. So i64's lowest amount, whose
/// size no i64 holds, is written to the unit too.
fn size(scales: &Scales, minor: Minor, code: &str) -> String {
    let written = scales.format(minor, code);
    match written.strip_prefix('-') {
        Some(size) => size.to_owned(),
        None => written,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::scales;
    use crate::today::tests::day;

    const TODAY: (i32, u32, u32) = (2026, 12, 5);

    fn today() -> NaiveDate {
        day(TODAY.0, TODAY.1, TODAY.2)
    }

    /// A slot of recurring payment 4, "Rent", on 12/12/2026: `account_id`
    /// moves by `amount`, in pounds.
    fn leg(account_id: i64, account: &str, amount: Minor) -> Occurrence {
        Occurrence {
            kind: "series".into(),
            series_id: 4,
            occurrence_on: day(2026, 12, 12),
            value_on: day(2026, 12, 12),
            description: "Rent".into(),
            account_id,
            account: account.into(),
            currency: "GBP".into(),
            amount_minor: amount,
            chain_id: None,
            chain_seq: None,
            chain_len: None,
            txn_id: None,
            scenario_id: None,
            amended: false,
        }
    }

    /// Rent from the current account (1) to the rent account (3).
    fn rent() -> [Occurrence; 2] {
        [leg(1, "Current", -90_000), leg(3, "Rent", 90_000)]
    }

    fn rows(legs: &[Occurrence], charted: &[i64]) -> Vec<UpcomingRow> {
        group_upcoming(legs, charted, today(), &Scales::default())
    }

    #[test]
    fn a_payment_is_one_row_however_many_legs_it_has() {
        // shell.qml:217-231: grouped by series and slot; :246-254 the route;
        // :260-268 the amount; :283 editable.
        let rows = rows(&rent(), &[1]);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.key.text(), "series:4:2026-12-12");
        assert_eq!(row.route, "Current → Rent");
        assert_eq!(row.amount_text, "-900.00");
        assert_eq!(row.tone, Tone::Out);
        assert_eq!(row.value_on, day(2026, 12, 12));
        assert_eq!(row.rep, rent()[0]);
        assert!(row.editable);
        assert!(!row.recorded && !row.moved && !row.due && !row.hypothetical);
        assert_eq!(row.text(), "Rent   Current → Rent");
        assert_eq!(row.tag(), None);
        assert_eq!(row.date_colour(), TEXT_FAINT);
    }

    #[test]
    fn interest_and_payment_rule_legs_with_the_same_id_are_two_rows() {
        // Interest rule 3 and payment rule 3, both on the card (7) on the
        // same day: their legs carry -3 alike, and only the kind in the key
        // keeps them apart (shell.qml:222-225).
        let on = day(2026, 12, 31);
        let made = |kind: &str, account_id, account: &str, amount| Occurrence {
            kind: kind.into(),
            series_id: -3,
            occurrence_on: on,
            value_on: on,
            description: String::from(if kind == "interest" {
                "Interest (apr)"
            } else {
                "Payment"
            }),
            ..leg(account_id, account, amount)
        };
        let legs = [
            made("interest", 7, "Card", -1_234),
            made("interest", 8, "Card interest", 1_234),
            made("payment", 1, "Current", -5_000),
            made("payment", 7, "Card", 5_000),
        ];
        let rows = rows(&legs, &[1, 7]);
        assert_eq!(
            rows.iter().map(|row| row.key.text()).collect::<Vec<_>>(),
            ["interest:-3:2026-12-31", "payment:-3:2026-12-31"]
        );
        assert_ne!(rows[0].key, rows[1].key);
        // Each row is its own rule's: the interest is what the card is
        // charged, the payment a transfer between two charted accounts.
        assert_eq!(rows[0].route, "Card → Card interest");
        assert_eq!(
            (rows[0].amount_text.as_str(), rows[0].tone),
            ("-12.34", Tone::Out)
        );
        assert_eq!(rows[1].route, "Current → Card");
        assert_eq!(
            (rows[1].amount_text.as_str(), rows[1].tone),
            ("50.00", Tone::Plain)
        );
        // A rule's legs are not a recurring payment's slot.
        assert!(!rows[0].editable && !rows[1].editable);
    }

    #[test]
    fn a_rows_key_is_written_as_the_qml_writes_it() {
        // shell.qml:222-225.
        let slot = day(2026, 12, 12);
        assert_eq!(RowKey::Payment(31).text(), "t31");
        assert_eq!(RowKey::Wave { chain_id: 2, slot }.text(), "c2:2026-12-12");
        let made = |kind: &str, series_id| RowKey::Made {
            kind: kind.into(),
            series_id,
            slot,
        };
        assert_eq!(made("series", 4).text(), "series:4:2026-12-12");
        assert_eq!(made("interest", -3).text(), "interest:-3:2026-12-12");
        // A payment in the book is its own row whatever slot or chain it
        // fills; a chain's hop is its wave's.
        let mut paid = leg(1, "Current", -1);
        paid.txn_id = Some(31);
        paid.chain_id = Some(2);
        assert_eq!(RowKey::of(&paid), RowKey::Payment(31));
        paid.txn_id = None;
        assert_eq!(RowKey::of(&paid), RowKey::Wave { chain_id: 2, slot });
        paid.chain_id = None;
        assert_eq!(RowKey::of(&paid), made("series", 4));
    }

    #[test]
    fn a_payment_in_the_book_is_a_row_to_itself_and_marked_recorded() {
        // shell.qml:222, :270, :283, :1103-1108.
        let paid = |txn, account_id, account: &str, amount| Occurrence {
            kind: "real".into(),
            series_id: 0,
            txn_id: Some(txn),
            description: "Weekly shop".into(),
            ..leg(account_id, account, amount)
        };
        let legs = [
            paid(31, 1, "Current", -4_500),
            paid(31, 6, "Groceries", 4_500),
            paid(32, 1, "Current", -1_200),
            paid(32, 6, "Groceries", 1_200),
        ];
        let rows = rows(&legs, &[1]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].key, RowKey::Payment(31));
        assert_eq!(rows[1].key, RowKey::Payment(32));
        let row = &rows[0];
        assert!(row.recorded);
        assert!(
            !row.editable,
            "a payment in the book is not a slot to change"
        );
        assert_eq!(row.tag(), Some(("recorded", TEXT_FAINT)));
        assert_eq!(row.amount_text, "-45.00");
        // Only a slot can be due or moved (shell.qml:284, :287): a payment
        // in the book is counted on its day. The core writes one here only
        // when it is dated after the day it is asked as of (forecast.rs:103,
        // :1232), with `occurrence_on` the slot it fills and `value_on` the
        // day it is dated (:339-340): here one recorded for rent's slot of
        // the 12th (series 4) and dated the 8th, which is not moved. Nor is
        // it due once the date has turned past the 8th, before the book has
        // been asked again.
        let mut early = legs.clone();
        for leg in &mut early {
            leg.series_id = 4;
            leg.value_on = day(2026, 12, 8);
        }
        for on in [today(), day(2026, 12, 9)] {
            assert!(
                super::group_upcoming(&early, &[1], on, &Scales::default())
                    .iter()
                    .all(|row| !row.due && !row.moved),
                "{on}"
            );
        }
    }

    #[test]
    fn a_wave_of_a_chain_is_one_row_with_its_whole_route() {
        // Three hops, given out of order, with hop numbers that are in a
        // different order as text: the hops go by number (shell.qml:245).
        let hop = |seq, from: (i64, &str), to: (i64, &str)| {
            let mut legs = [leg(from.0, from.1, -10_000), leg(to.0, to.1, 10_000)];
            for leg in &mut legs {
                leg.description = "Move".into();
                leg.chain_id = Some(2);
                leg.chain_seq = Some(seq);
                leg.chain_len = Some(3);
                leg.series_id = 10 + seq;
            }
            legs
        };
        let mut legs = Vec::new();
        legs.extend(hop(10, (12, "Revolut"), (7, "Card")));
        legs.extend(hop(0, (1, "Current"), (11, "Wise")));
        legs.extend(hop(2, (11, "Wise"), (12, "Revolut")));
        let rows = rows(&legs, &[1, 7]);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.key.text(), "c2:2026-12-12");
        assert_eq!(row.route, "Current → Wise → Revolut → Card");
        assert_eq!(row.chain_len, 3);
        // The first hop speaks for the row.
        assert_eq!(row.rep.account, "Current");
        // Out of the current account and into the card: both charted, so
        // nothing is gained or lost, and the row shows the size.
        assert_eq!(
            (row.amount_text.as_str(), row.tone),
            ("100.00", Tone::Plain)
        );
        assert_eq!(
            row.text(),
            "Move  ⛓ 3 hops   Current → Wise → Revolut → Card"
        );
    }

    #[test]
    fn two_waves_of_one_chain_are_two_rows() {
        // shell.qml:223-224: a chain's key has its slot in it.
        let wave = |slot: NaiveDate| {
            let mut legs = rent();
            for leg in &mut legs {
                leg.chain_id = Some(2);
                leg.chain_seq = Some(0);
                leg.occurrence_on = slot;
                leg.value_on = slot;
            }
            legs
        };
        let mut legs = wave(day(2026, 12, 12)).to_vec();
        legs.extend(wave(day(2027, 1, 12)));
        let keys: Vec<String> = rows(&legs, &[1]).iter().map(|row| row.key.text()).collect();
        assert_eq!(keys, ["c2:2026-12-12", "c2:2027-01-12"]);
    }

    #[test]
    fn a_payment_with_no_leg_on_a_charted_account_is_left_out() {
        // shell.qml:235-236.
        let legs = [leg(2, "Salary", -250_000), leg(5, "Savings", 250_000)];
        assert_eq!(rows(&legs, &[1]), []);
        assert_eq!(rows(&legs, &[]), []);
        assert_eq!(rows(&legs, &[5]).len(), 1);
    }

    #[test]
    fn money_arriving_is_green_and_leaving_red() {
        // The net across charted accounts, in the leaving leg's currency
        // (shell.qml:260-263, :278, :1112-1113).
        let salary = [leg(2, "Salary", -250_000), leg(1, "Current", 250_000)];
        let found = rows(&salary, &[1]);
        let row = &found[0];
        assert_eq!(
            row.rep.account, "Salary",
            "the leg money leaves speaks for the row"
        );
        assert_eq!((row.amount_text.as_str(), row.tone), ("2500.00", Tone::In));
        assert_eq!(row.tone.colour(), OK_GREEN);
        let found = rows(&rent(), &[1]);
        let row = &found[0];
        assert_eq!(row.tone, Tone::Out);
        assert_eq!(row.tone.colour(), RED);
        assert_eq!(Tone::Plain.colour(), TEXT);
    }

    #[test]
    fn a_transfer_between_two_charted_accounts_shows_its_size_plainly() {
        // shell.qml:260-263, :268, :278.
        let legs = [leg(1, "Current", -5_000), leg(5, "Savings", 5_000)];
        let found = rows(&legs, &[1, 5]);
        let row = &found[0];
        assert_eq!((row.amount_text.as_str(), row.tone), ("50.00", Tone::Plain));
        // Charted on one side only, it is money leaving.
        assert_eq!(rows(&legs, &[1])[0].amount_text, "-50.00");
        assert_eq!(rows(&legs, &[5])[0].amount_text, "50.00");
        assert_eq!(rows(&legs, &[5])[0].tone, Tone::In);
    }

    #[test]
    fn across_a_conversion_the_row_shows_what_left_and_what_arrived() {
        // shell.qml:246-254, :257-259, :265-267, :278. As the core writes a
        // conversion: four legs of one payment, in the order of their
        // accounts' ids.
        let paid = |account_id, account: &str, currency: &str, amount| Occurrence {
            kind: "real".into(),
            series_id: 0,
            txn_id: Some(40),
            currency: currency.into(),
            description: "To euros".into(),
            ..leg(account_id, account, amount)
        };
        let legs = [
            paid(1, "Current", "GBP", -10_000),
            paid(3, "Conversion:GBP", "GBP", 10_000),
            paid(4, "Conversion:EUR", "EUR", -11_500),
            paid(9, "Travel card", "EUR", 11_500),
        ];
        let scales = scales(&[("GBP", 2), ("EUR", 2)]);
        let rows = group_upcoming(&legs, &[1, 9], today(), &scales);
        let row = &rows[0];
        assert_eq!(row.amount_text, "100.00 GBP → 115.00 EUR");
        assert_eq!(row.tone, Tone::Plain);
        // Every leaving and every arriving account of the hop is named.
        assert_eq!(
            row.route,
            "Current + Conversion:EUR → Conversion:GBP + Travel card"
        );
    }

    #[test]
    fn the_amount_adds_only_the_legs_in_the_currency_of_the_one_that_speaks_for_the_row() {
        // shell.qml:259-263, :268, :278. A chain whose first hop moves
        // pounds to Wise and whose second converts them onto the travel
        // card: the first hop arrives in pounds, so the row shows the net,
        // and the euros arriving on the charted card are not added to the
        // pounds that left.
        fn hop(seq: i64, legs: &[(i64, &str, &str, Minor)]) -> Vec<Occurrence> {
            legs.iter()
                .map(|&(account_id, account, currency, amount)| Occurrence {
                    description: "To Lisbon".into(),
                    currency: currency.into(),
                    series_id: 20 + seq,
                    chain_id: Some(3),
                    chain_seq: Some(seq),
                    chain_len: Some(2),
                    ..leg(account_id, account, amount)
                })
                .collect()
        }
        let mut legs = hop(
            0,
            &[(1, "Current", "GBP", -10_000), (11, "Wise", "GBP", 10_000)],
        );
        legs.extend(hop(
            1,
            &[
                (3, "Conversion:GBP", "GBP", 10_000),
                (4, "Conversion:EUR", "EUR", -11_500),
                (9, "Travel card", "EUR", 11_500),
                (11, "Wise", "GBP", -10_000),
            ],
        ));
        let scales = scales(&[("GBP", 2), ("EUR", 2)]);
        let found = group_upcoming(&legs, &[1, 9], today(), &scales);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].route,
            "Current → Wise → Conversion:GBP + Travel card"
        );
        assert_eq!(
            (found[0].amount_text.as_str(), found[0].tone),
            ("-100.00", Tone::Out)
        );
    }

    #[test]
    fn the_size_of_i64s_lowest_amount_is_written_to_the_unit() {
        // shell.qml:266, :268 write `Math.abs` of the amount that speaks
        // for the row. No i64 holds the size of i64's lowest, so the
        // amount is written and its sign left off. The QML could not hold
        // that amount at all.
        let scales = scales(&[("GBP", 2), ("EUR", 2)]);
        // Out of one charted account and into two others: nothing is
        // gained or lost, and the row shows the size.
        let legs = [
            leg(1, "Current", i64::MIN),
            leg(5, "Savings", i64::MAX),
            leg(6, "ISA", 1),
        ];
        let found = group_upcoming(&legs, &[1, 5, 6], today(), &scales);
        assert_eq!(
            (found[0].amount_text.as_str(), found[0].tone),
            ("92233720368547758.08", Tone::Plain)
        );
        // Across a conversion, what left.
        let mut legs = [leg(1, "Current", i64::MIN), leg(9, "Travel card", 100)];
        legs[1].currency = "EUR".into();
        assert_eq!(
            group_upcoming(&legs, &[1, 9], today(), &scales)[0].amount_text,
            "92233720368547758.08 GBP → 1.00 EUR"
        );
    }

    #[test]
    fn an_amount_is_written_at_its_currencys_scale_and_at_2_digits_before_the_scales_are_known() {
        let mut legs = rent();
        for leg in &mut legs {
            leg.currency = "JPY".into();
        }
        let yen = scales(&[("JPY", 0)]);
        assert_eq!(
            group_upcoming(&legs, &[1], today(), &yen)[0].amount_text,
            "-90000"
        );
        // Money.qml:44-47: a code it was not told of is written at 2 digits.
        assert_eq!(rows(&legs, &[1])[0].amount_text, "-900.00");
    }

    #[test]
    fn rows_are_in_date_order_and_a_days_rows_in_the_order_of_their_keys_as_text() {
        // shell.qml:292-293. As text "t10" comes before "t9", and "series:"
        // before both.
        let on = day(2026, 12, 12);
        let paid = |txn, amount| Occurrence {
            kind: "real".into(),
            series_id: 0,
            txn_id: Some(txn),
            ..leg(1, "Current", amount)
        };
        let earlier = Occurrence {
            value_on: day(2026, 12, 10),
            occurrence_on: day(2026, 12, 10),
            series_id: 8,
            ..leg(1, "Current", -1)
        };
        let legs = [paid(9, -2), paid(10, -3), leg(1, "Current", -4), earlier];
        let rows = rows(&legs, &[1]);
        assert_eq!(
            rows.iter().map(|row| row.key.text()).collect::<Vec<_>>(),
            ["series:8:2026-12-10", "series:4:2026-12-12", "t10", "t9"]
        );
        assert!(rows[1..].iter().all(|row| row.value_on == on));
    }

    #[test]
    fn a_rows_date_is_its_earliest_legs() {
        // shell.qml:269, :273.
        let mut legs = rent();
        legs[0].value_on = day(2026, 12, 14);
        legs[1].value_on = day(2026, 12, 13);
        assert_eq!(rows(&legs, &[1])[0].value_on, day(2026, 12, 13));
    }

    #[test]
    fn a_slot_a_weekend_moved_says_where_it_was_moved_from() {
        // shell.qml:284, :1091-1092.
        let mut legs = rent();
        for leg in &mut legs {
            leg.value_on = day(2026, 12, 14);
        }
        let found = rows(&legs, &[1]);
        let row = &found[0];
        assert!(row.moved);
        assert!(!row.due);
        assert_eq!(row.text(), "Rent  (moved from 12/12/2026)   Current → Rent");
    }

    #[test]
    fn a_slot_owed_before_today_is_due_and_the_turn_of_the_date_makes_one_due() {
        // shell.qml:287, :1083, :1091.
        let mut legs = rent();
        for leg in &mut legs {
            leg.occurrence_on = day(2026, 12, 6);
            leg.value_on = day(2026, 12, 4);
        }
        let found = rows(&legs, &[1]);
        let row = &found[0];
        assert!(row.due && row.moved);
        assert_eq!(row.text(), "Rent  (due, not yet recorded)   Current → Rent");
        assert_eq!(row.date_colour(), WARN_AMBER);

        // A slot owed today is not due today, and is the day after.
        let mut legs = rent();
        for leg in &mut legs {
            leg.occurrence_on = day(2026, 12, 5);
            leg.value_on = day(2026, 12, 5);
        }
        let on = |today| group_upcoming(&legs, &[1], today, &Scales::default())[0].due;
        assert!(!on(day(2026, 12, 5)));
        assert!(on(day(2026, 12, 6)));
    }

    #[test]
    fn only_a_slot_of_a_recurring_payment_can_be_changed() {
        // shell.qml:281-283.
        assert!(rows(&rent(), &[1])[0].editable);
        let mut legs = rent();
        for leg in &mut legs {
            leg.kind = "interest".into();
            leg.series_id = -3;
        }
        assert!(!rows(&legs, &[1])[0].editable);
        for leg in &mut legs {
            leg.kind = "real".into();
            leg.series_id = 4;
            leg.txn_id = Some(50);
        }
        assert!(!rows(&legs, &[1])[0].editable);
    }

    #[test]
    fn a_what_ifs_row_says_what_if_in_purple() {
        // shell.qml:288, :1103-1108.
        let mut legs = rent();
        for leg in &mut legs {
            leg.scenario_id = Some(5);
        }
        let found = rows(&legs, &[1]);
        let row = &found[0];
        assert!(row.hypothetical);
        assert!(
            row.editable,
            "it is a slot; recording it is refused elsewhere"
        );
        assert_eq!(row.tag(), Some(("what-if", PURPLE)));
    }

    #[test]
    fn a_hop_that_pays_two_accounts_names_both() {
        // shell.qml:248-253.
        let legs = [
            leg(1, "Current", -10_000),
            leg(3, "Rent", 6_000),
            leg(13, "Bills", 4_000),
        ];
        assert_eq!(rows(&legs, &[1])[0].route, "Current → Rent + Bills");
    }

    #[test]
    fn with_no_leg_that_money_leaves_the_first_leg_speaks_for_the_row() {
        // shell.qml:256: `first.find(l => l.amount_minor < 0) || first[0]`.
        let legs = [leg(5, "Savings", 1_200), leg(14, "Cashback", 300)];
        let found = rows(&legs, &[5]);
        let row = &found[0];
        assert_eq!(row.rep.account, "Savings");
        assert_eq!(row.route, "Savings + Cashback");
        assert_eq!((row.amount_text.as_str(), row.tone), ("12.00", Tone::In));
    }

    #[test]
    fn nothing_coming_is_no_rows() {
        // shell.qml:217-233, :294.
        assert_eq!(rows(&[], &[1, 2]), []);
    }
}
