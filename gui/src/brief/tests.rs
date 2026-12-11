//! The brief: what it makes of the core's answer (`model`), read from the
//! core's real answer for the seeded book, saved beside these tests
//! (`seeded-brief.json`), and the panel in a window with no GPU, over a
//! stand-in core that writes down what it is asked, over a fake core
//! process that holds the brief until it is told, and over a throwaway
//! book, made in a test's own directory, through `minka_ledger::Book`,
//! with a stand-in for the file chooser (`kit::choose::tests::Fake`). No
//! test reaches the desktop's chooser.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{book as named_book, quoted, scratch, scripted};
use crate::frame::HEIGHT;
use crate::frame::tests::{Open, Throwaway, is_off, quads, token};
use crate::kit::choose::tests::{Fake, Shown as Choosing, folder};
use crate::kit::choose::{Answer, CHOOSING, Places};
use crate::model::reply::{Committed, HistoryWindow, Lowest};
use crate::state::Destination;
use crate::state::tests::{Asked, asked_for, heard_all, nothing_coming};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::platform::PlatformRequest;
use minka_ipc::fake::{self, until};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The core's answer to the brief's question for the seeded book as of
/// 5/12/2026, as it came.
const FIXTURE: &str = include_str!("seeded-brief.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}

#[test]
fn the_fixture_is_the_cores_answer_for_the_seeded_book() {
    let t = Throwaway::seeded("brief-fixture");
    let answer = t.call(reply::BRIEF, params(day(2026, 12, 5)));
    assert!(
        answer == fixture(),
        "the core answers otherwise now:\n{}",
        for_a_model(&answer)
    );
    // And it is saved as the clipboard has it, as the core writes it to a
    // file.
    assert_eq!(FIXTURE.trim_end(), for_a_model(&answer));
}

#[test]
fn the_question_is_the_qmls() {
    // AnalysisPanel.qml:52.
    assert_eq!(params(day(2026, 12, 8)), json!({ "as_of": "2026-12-08", "months": 6 }));
    assert_eq!(reply::BRIEF, "analysis.brief");
}

#[test]
fn the_seeded_books_brief_reads_as_every_line_the_panel_shows() {
    let brief = reply::brief(&fixture()).unwrap();
    assert_eq!(
        brief.window,
        HistoryWindow {
            from: day(2026, 6, 1),
            to: day(2026, 11, 30),
            complete_months_with_data: 3,
        }
    );
    assert_eq!(window_line(&brief.window), "1/6/2026 to 30/11/2026  ·  3 complete months");
    // COMMITTED EACH MONTH: the rent, one series.
    assert_eq!(
        brief.committed,
        [Committed {
            currency: "GBP".into(),
            amount_minor: -90_000,
            amount_decimal: "-900.00".into(),
        }]
    );
    assert_eq!(committed_line(&brief.committed), ("-900.00 GBP".to_owned(), TEXT));
    assert_eq!(brief.series, 1);
    assert_eq!(series_line(brief.series), "1 series, expanded over the next 12 months");
    // LOWEST PROJECTED BALANCE: Current, below the card, goes under in
    // April.
    assert_eq!(brief.outlook.horizon, day(2027, 6, 5));
    assert!(brief.outlook.goes_negative);
    assert_eq!(brief.outlook.accounts.len(), 2);
    let worst = lowest(&brief.outlook.accounts).unwrap();
    assert_eq!(
        *worst,
        Lowest {
            account: "Current".into(),
            currency: "GBP".into(),
            lowest_minor: -245_649,
            lowest_decimal: "-2456.49".into(),
            lowest_on: day(2027, 6, 1),
            first_negative_on: Some(day(2027, 4, 1)),
        }
    );
    assert_eq!(lowest_line(Some(worst)), ("-2456.49  on 1/6/2027".to_owned(), RED));
    assert_eq!(
        outlook_line(Some(worst), brief.outlook.horizon),
        ("Current goes under on 1/4/2027".to_owned(), RED)
    );
    // AGAINST THE USUAL MONTH: only the salary moved, and it is income.
    assert_eq!(brief.usual.len(), 1);
    assert_eq!(brief.usual[0].account, "Salary");
    assert_eq!(brief.usual[0].kind, "income");
    assert_eq!(brief.usual[0].deviation_pct, Some(-900));
    assert!(changes(&brief.usual).is_empty());
    // WHAT THIS CANNOT TELL YOU: three, in the core's order.
    let limits: Vec<(&str, u32, String)> = brief
        .limits
        .iter()
        .map(|l| (l.severity.as_str(), severity_colour(&l.severity), detail(&l.detail)))
        .collect();
    assert_eq!(
        limits,
        [
            (
                "always",
                TEXT_FAINT,
                "The earliest transaction is 1/6/2025 and the latest is 20/12/2026. \"Never\" \
                 and \"first time\" can only mean \"not since 1/6/2025\". 14 transactions in \
                 total."
                    .to_owned()
            ),
            (
                "medium",
                TEXT_MUTED,
                "EUR is held in this book but its most recent stored rate is absent. Any figure \
                 converted into the display currency is that stale, and no conversion appears \
                 in this brief at all."
                    .to_owned()
            ),
            (
                "always",
                TEXT_FAINT,
                brief.limits[2].detail.clone()
            ),
        ]
    );
    assert_eq!(brief.limits[1].limit, "a foreign currency has no fresh rate");
}

#[test]
fn a_brief_that_does_not_read_says_where() {
    let wrong = |path: &[&str], value: Value| {
        let mut answer = fixture();
        let mut at = &mut answer;
        for (i, key) in path.iter().enumerate() {
            if i + 1 == path.len() {
                at[*key] = value.clone();
            } else if let Ok(n) = key.parse::<usize>() {
                at = &mut at[n];
            } else {
                at = &mut at[*key];
            }
        }
        reply::brief(&answer).unwrap_err().to_string()
    };
    assert_eq!(
        reply::brief(&json!([])).unwrap_err().to_string(),
        "analysis.brief: the answer is not an object"
    );
    assert_eq!(
        wrong(&["outlook", "horizon"], json!("5/6/2027")),
        "analysis.brief: outlook.horizon is not a date written YYYY-MM-DD"
    );
    assert_eq!(
        wrong(&["outlook", "accounts", "1", "first_negative_on"], json!(3)),
        "analysis.brief: outlook.accounts[1].first_negative_on is not a date written YYYY-MM-DD"
    );
    assert_eq!(
        wrong(&["typical", "accounts", "0", "deviation_pct"], json!("12%")),
        "analysis.brief: typical.accounts[0].deviation_pct is not a whole number in i64's range"
    );
    assert_eq!(
        wrong(&["history_window"], json!(null)),
        "analysis.brief: history_window is not an object"
    );
    assert_eq!(
        wrong(&["commitments", "series"], json!({})),
        "analysis.brief: commitments.series is not a list"
    );
    assert_eq!(
        wrong(&["limits"], json!([{ "severity": "high" }])),
        "analysis.brief: limits[0].limit is missing"
    );
    // A day that is null or not there is none; a percentage likewise.
    let mut answer = fixture();
    answer["outlook"]["accounts"][1]["first_negative_on"] = json!(null);
    answer["typical"]["accounts"][0]
        .as_object_mut()
        .unwrap()
        .remove("deviation_pct");
    let read = reply::brief(&answer).unwrap();
    assert_eq!(read.outlook.accounts[1].first_negative_on, None);
    assert_eq!(read.usual[0].deviation_pct, None);
}

/// An account's months, as `typical.accounts` has one, changed by
/// `deviation`.
fn usual(account: &str, kind: &str, deviation: i64, months: i64) -> Usual {
    Usual {
        account: account.into(),
        kind: kind.into(),
        currency: "GBP".into(),
        months_observed: months,
        median_monthly_minor: 4_050,
        median_monthly_decimal: "40.50".into(),
        latest_month_minor: 4_050 + deviation,
        latest_month_decimal: "?".into(),
        deviation_minor: deviation,
        deviation_decimal: format!("{}.{:02}", deviation / 100, (deviation % 100).abs()),
        deviation_pct: None,
    }
}

#[test]
fn only_expenses_that_moved_by_five_pounds_or_more_are_listed_six_at_most() {
    // AnalysisPanel.qml:65-72: 500 minor units either way, in the core's
    // order.
    let listed = |rows: &[Usual]| -> Vec<String> {
        changes(rows).iter().map(|row| row.account.clone()).collect()
    };
    let rows = [
        usual("Salary", "income", -225_000, 3),
        usual("Rent", "expense", 500, 6),
        usual("Fuel", "expense", -500, 6),
        usual("Bakery", "expense", 499, 6),
        usual("Books", "expense", -499, 6),
        usual("Bonus", "income", 9_000, 6),
        usual("Zero", "expense", 0, 6),
    ];
    assert_eq!(listed(&rows), ["Rent", "Fuel"]);
    let many: Vec<Usual> = (0..9)
        .map(|i| usual(&format!("E{i}"), "expense", 10_000 - i, 6))
        .collect();
    assert_eq!(listed(&many), ["E0", "E1", "E2", "E3", "E4", "E5"]);
    // An overspend is red, less okGreen, with its sign (:278-288).
    assert_eq!(change(&rows[1]), ("+5.00".to_owned(), RED));
    assert_eq!(change(&rows[2]), ("-5.00".to_owned(), OK_GREEN));
    assert_eq!((percent(Some(135)), percent(Some(0)), percent(Some(-71)), percent(None)),
               ("+135%".to_owned(), "0%".to_owned(), "-71%".to_owned(), String::new()));
    assert_eq!(few_months(2).as_deref(), Some("(only 2 months)"));
    assert_eq!(few_months(1).as_deref(), Some("(only 1 month)"));
    assert_eq!(few_months(3), None);
}

/// An account's low point, as `outlook.accounts` has one.
fn low(account: &str, minor: i64, negative: Option<NaiveDate>) -> Lowest {
    Lowest {
        account: account.into(),
        currency: "GBP".into(),
        lowest_minor: minor,
        lowest_decimal: format!("{}.00", minor / 100),
        lowest_on: day(2027, 1, 1),
        first_negative_on: negative,
    }
}

#[test]
fn the_lowest_is_the_first_of_those_that_go_lowest() {
    // AnalysisPanel.qml:73-80.
    assert_eq!(lowest(&[]), None);
    let accounts = [
        low("Savings", 50_000, None),
        low("Current", -200, Some(day(2027, 1, 1))),
        low("Card", -200, Some(day(2026, 12, 20))),
        low("Joint", 0, None),
    ];
    assert_eq!(lowest(&accounts).unwrap().account, "Current");
    assert_eq!(lowest(&accounts[..1]).unwrap().account, "Savings");
    // What its lines say, and in which colour (:205-226).
    let savings = &accounts[0];
    assert_eq!(lowest_line(Some(savings)), ("500.00  on 1/1/2027".to_owned(), TEXT));
    assert_eq!(
        outlook_line(Some(savings), day(2027, 6, 5)),
        ("Savings stays positive to 5/6/2027".to_owned(), TEXT_FAINT)
    );
    assert_eq!(lowest_line(None), (NOTHING_SCHEDULED.to_owned(), TEXT));
    assert_eq!(outlook_line(None, day(2027, 6, 5)), (String::new(), TEXT_FAINT));
    // What recurs, currencies three spaces apart; or nothing, in amber.
    let committed = [
        Committed { currency: "EUR".into(), amount_minor: 2_000, amount_decimal: "20.00".into() },
        Committed {
            currency: "GBP".into(),
            amount_minor: -90_000,
            amount_decimal: "-900.00".into(),
        },
    ];
    assert_eq!(committed_line(&committed), ("20.00 EUR   -900.00 GBP".to_owned(), TEXT));
    assert_eq!(committed_line(&[]), (NOTHING_RECURRING.to_owned(), WARN_AMBER));
    assert_eq!(series_line(0), NO_SERIES);
    assert_eq!(
        window_line(&HistoryWindow {
            from: day(2026, 11, 1),
            to: day(2026, 11, 30),
            complete_months_with_data: 1,
        }),
        "1/11/2026 to 30/11/2026  ·  1 complete month"
    );
    // The severities: a warning amber, medium muted, the rest faint.
    for (severity, hex) in [
        ("fatal", WARN_AMBER),
        ("high", WARN_AMBER),
        ("medium", TEXT_MUTED),
        ("always", TEXT_FAINT),
        ("low", TEXT_FAINT),
    ] {
        assert_eq!(severity_colour(severity), hex, "{severity}");
    }
}

// ---- the panel in a window ----

/// A stand-in core that answers the brief's question with what `brief`
/// holds, or refuses it while `refuses` says so, and writes down what it
/// is asked.
fn stand_in(brief: Rc<RefCell<Value>>, refuses: Rc<Cell<bool>>) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 8));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            reply::BRIEF if refuses.get() => {
                Err(json!({ "code": "sql", "message": "database is locked" }))
            }
            reply::BRIEF => Ok(brief.borrow().clone()),
            "forecast.project" => Ok(nothing_coming(&params)),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

struct Shown {
    o: Open,
    asked: Asked,
    brief: Rc<RefCell<Value>>,
    refuses: Rc<Cell<bool>>,
}

impl Shown {
    /// The window over the stand-in, on the overview, `height` high.
    fn new(height: i32) -> Shown {
        let brief = Rc::new(RefCell::new(fixture()));
        let refuses = Rc::new(Cell::new(false));
        let (given, refusing) = (brief.clone(), refuses.clone());
        let (o, asked) = Open::over(height, move || stand_in(given, refusing));
        Shown { o, asked, brief, refuses }
    }

    fn asked_for(&self) -> Vec<Value> {
        asked_for(&self.asked, reply::BRIEF)
    }

    fn b(&self) -> Briefing {
        self.o.state.brief
    }

    /// A write the window makes, which the stand-in answers.
    fn write(&mut self) {
        self.o.state.write("account.close", json!({ "id": 1, "closed": true }), |_| {});
        self.o.sync();
    }
}

#[test]
fn it_is_asked_as_it_shows_again_on_a_write_while_shown_and_let_go_on_one_while_hidden() {
    let mut s = Shown::new(HEIGHT);
    let state = s.o.state;
    assert!(s.asked_for().is_empty(), "not asked while hidden");
    s.o.click_on("brief");
    assert_eq!(state.panel.get_untracked(), Panel::Brief);
    assert_eq!(state.lit(), Destination::Brief);
    assert_eq!(s.asked_for(), [json!({ "as_of": "2026-12-08", "months": 6 })]);
    assert_eq!(s.b().answer.get_untracked(), Some(fixture()));
    // Shown again with nothing written: what it had, not asked again
    // (:35).
    s.o.click_on("overview");
    s.o.click_on("brief");
    assert_eq!(s.asked_for().len(), 1);
    // A write while it shows: asked again (:39).
    s.write();
    assert_eq!(s.asked_for().len(), 2);
    // A write while it is hidden: let go, and not asked (:40) ...
    s.o.click_on("overview");
    s.write();
    assert_eq!(s.asked_for().len(), 2);
    assert_eq!(s.b().answer.get_untracked(), None);
    // ... until it shows.
    s.o.click_on("brief");
    assert_eq!(s.asked_for().len(), 3);
    // The date turns while it shows: asked as of the new day.
    state.today.set(day(2026, 12, 9));
    s.o.sync();
    assert_eq!(s.asked_for()[3], json!({ "as_of": "2026-12-09", "months": 6 }));
    // While it is hidden: let go.
    s.o.click_on("overview");
    state.today.set(day(2026, 12, 10));
    s.o.sync();
    assert_eq!(s.b().answer.get_untracked(), None);
    assert_eq!(s.asked_for().len(), 4);
    // Refresh asks again (:128).
    s.o.click_on("brief");
    s.o.click_on(REFRESH);
    assert_eq!(s.asked_for().len(), 6);
    assert_eq!(s.asked_for()[5], json!({ "as_of": "2026-12-10", "months": 6 }));
}

#[test]
fn the_seeded_books_brief_shows_every_figure_and_line_in_its_colour() {
    // Taller than the window's first size, so nothing is scrolled away.
    let mut s = Shown::new(HEIGHT + 200);
    s.o.click_on("brief");
    let o = &mut s.o;
    let head = o.text("1/6/2026 to 30/11/2026  ·  3 complete months");
    assert_eq!(o.drawn_in(head), token(TEXT_FAINT));
    assert!((head.y - o.text("BRIEF").y).abs() <= 4, "in the head");
    for title in [COMMITTED, LOWEST, CANNOT_TELL] {
        assert!(o.says(title), "{title}");
    }
    assert!(!o.says(AGAINST_THE_USUAL), "no expense moved");
    let committed = o.text("-900.00 GBP");
    assert_eq!(o.drawn_in(committed), token(TEXT));
    assert!(o.says("1 series, expanded over the next 12 months"));
    let lowest = o.text("-2456.49  on 1/6/2027");
    assert_eq!(o.drawn_in(lowest), token(RED));
    let under = o.text("Current goes under on 1/4/2027");
    assert_eq!(o.drawn_in(under), token(RED));
    // The tile of the lowest balance is outlined red; the other is not.
    let scene = o.settled();
    let outlined: Vec<_> = quads(&scene)
        .into_iter()
        .filter(|q| q.border_widths == [1; 4] && q.border_color == token(RED))
        .collect();
    assert_eq!(outlined.len(), 1, "{outlined:?}");
    assert!(outlined[0].rect.x > committed.x + committed.width);
    // The limits, each severity in its colour and its detail with the
    // window's dates.
    let medium = o.text("medium");
    assert_eq!(o.drawn_in(medium), token(TEXT_MUTED));
    let always: Vec<_> = o.texts().into_iter().filter(|(t, _)| t == "always").collect();
    assert_eq!(always.len(), 2);
    assert_eq!(o.drawn_in(always[0].1), token(TEXT_FAINT));
    assert!(o.says(&detail(&reply::brief(&fixture()).unwrap().limits[0].detail)));
    // Nothing is said on the line: the brief has come.
    assert!(!o.says(READING));
    assert!(!o.says(COPIED));
}

/// The seeded book's brief with the shopping and the cafés moved against
/// their usual month, no balance below zero, and two warnings.
fn moved() -> Value {
    let mut brief = fixture();
    let account = |name: &str, kind: &str, months: i64, median: (i64, &str), latest: (i64, &str),
                   deviation: (i64, &str), pct: i64| {
        json!({
            "account": name, "kind": kind, "currency": "GBP", "months_observed": months,
            "median_monthly_minor": median.0, "median_monthly_decimal": median.1,
            "latest_month_minor": latest.0, "latest_month_decimal": latest.1,
            "deviation_minor": deviation.0, "deviation_decimal": deviation.1,
            "deviation_pct": pct, "direction": "money out",
        })
    };
    brief["typical"]["accounts"] = json!([
        account("Salary", "income", 3, (-25_000, "-250.00"), (-250_000, "-2500.00"),
                (-225_000, "-2250.00"), -900),
        account("Groceries", "expense", 6, (4_050, "40.50"), (9_500, "95.00"),
                (5_450, "54.50"), 135),
        account("Cafés abroad", "expense", 2, (1_750, "17.50"), (500, "5.00"),
                (-1_250, "-12.50"), -71),
        account("Bakery", "expense", 6, (1_900, "19.00"), (2_000, "20.00"), (100, "1.00"), 5),
    ]);
    // The card paid off before the day: Current alone moves, and stays
    // above zero.
    let accounts = brief["outlook"]["accounts"].as_array_mut().unwrap();
    accounts.retain(|account| account["account"] == "Current");
    accounts[0]["first_negative_on"] = json!(null);
    accounts[0]["lowest_minor"] = json!(269_801);
    accounts[0]["lowest_decimal"] = json!("2698.01");
    accounts[0]["lowest_on"] = json!("2026-12-09");
    brief["outlook"]["goes_negative"] = json!(false);
    brief["limits"] = json!([
        { "severity": "fatal", "limit": "the book does not balance",
          "detail": "2 transaction(s) do not." },
        { "severity": "high", "limit": "no baseline yet",
          "detail": "Only 1 complete calendar month(s) sit in the window from 2026-06-01." },
    ]);
    brief
}

#[test]
fn what_moved_is_listed_and_a_balance_above_zero_is_not_alarmed() {
    let mut s = Shown::new(HEIGHT + 200);
    *s.brief.borrow_mut() = moved();
    s.o.click_on("brief");
    let o = &mut s.o;
    assert!(o.says(AGAINST_THE_USUAL));
    // Groceries and the cafés; not the salary, which is income, nor the
    // bakery, which moved by a pound.
    assert!(o.says("Groceries") && o.says("Cafés abroad"));
    assert!(!o.says("Salary") && !o.says("Bakery"));
    let groceries = o.text("Groceries");
    let cafes = o.text("Cafés abroad");
    assert!(groceries.y < cafes.y, "in the core's order");
    let more = o.text("+54.50");
    assert_eq!(o.drawn_in(more), token(RED));
    let less = o.text("-12.50");
    assert_eq!(o.drawn_in(less), token(OK_GREEN));
    for said in ["40.50", "95.00", "17.50", "5.00", "+135%", "-71%"] {
        assert!(o.says(said), "{said}");
    }
    let few = o.text("(only 2 months)");
    assert_eq!(o.drawn_in(few), token(WARN_AMBER));
    assert!((few.y - cafes.y).abs() <= 4, "on the cafés' line");
    // Above zero to the horizon: faint, and no tile outlined red.
    let low = o.text("2698.01  on 9/12/2026");
    assert_eq!(o.drawn_in(low), token(TEXT));
    let stays = o.text("Current stays positive to 5/6/2027");
    assert_eq!(o.drawn_in(stays), token(TEXT_FAINT));
    let scene = o.settled();
    assert!(
        !quads(&scene)
            .into_iter()
            .any(|q| q.border_widths == [1; 4] && q.border_color == token(RED))
    );
    // The warnings in amber, a day in a detail as the window writes one.
    for severity in ["fatal", "high"] {
        let at = o.text(severity);
        assert_eq!(o.drawn_in(at), token(WARN_AMBER), "{severity}");
    }
    assert!(o.says("Only 1 complete calendar month(s) sit in the window from 1/6/2026."));
}

#[test]
fn a_refusal_is_said_in_amber_and_copy_is_off_with_nothing_to_copy() {
    let mut s = Shown::new(HEIGHT);
    s.refuses.set(true);
    s.o.click_on("brief");
    let line = s.o.in_the_panel("database is locked");
    assert!(line.y > s.o.text("BRIEF").y);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    assert!(!s.o.says(COMMITTED));
    s.o.ui.take_requests();
    let copy = s.o.text(COPY);
    s.o.click(copy);
    let copied = s
        .o
        .ui
        .take_requests()
        .into_iter()
        .any(|r| matches!(r, PlatformRequest::SetClipboard { .. }));
    assert!(!copied);
    // An answer that does not read is said so, and the line is clear.
    s.refuses.set(false);
    *s.brief.borrow_mut() = json!({ "format": "minka-ledger brief v2" });
    s.o.click_on(REFRESH);
    assert!(s.o.says("could not read analysis.brief: history_window is missing"));
    assert!(!s.o.says("database is locked"), "nor the header, once a question is answered");
    assert_eq!(s.b().refused.get_untracked(), None);
}

// ---- over the fake core process ----

/// A core that holds every question for the brief, each numbered in the
/// order it came, until it is asked `release`, and then answers each with
/// `{"marker": its number}`, and `release` itself; it answers
/// `forecast.project` with nothing coming and any other method with an
/// empty list.
const HOLDING_BRIEFS: &str = r#"
n=0
m=0
while IFS= read -r line; do
    case $(method_of "$line") in
        analysis.brief)
            n=$((n + 1)); m=$((m + 1))
            eval "held_$n=\$line"
            eval "mark_$n=$m" ;;
        release)
            i=1
            while [ "$i" -le "$n" ]; do
                eval "h=\$held_$i"
                eval "k=\$mark_$i"
                answer "$h" "{\"marker\":$k}"
                i=$((i + 1))
            done
            n=0
            answer "$line" '[]' ;;
        forecast.project)
            answer "$line" '{"occurrences":[],"balances":[],"as_of":"2026-12-05","horizon":"2027-12-05"}' ;;
        *) answer "$line" '[]' ;;
    esac
done
"#;

/// Asks the core to give the briefs it holds, and waits until it has.
fn release(state: AppState) {
    let done = Rc::new(Cell::new(false));
    let told = done.clone();
    state.request("release", json!({}), move |_| told.set(true));
    until("the briefs are given", || {
        pump();
        done.get()
    });
}

#[test]
fn an_answer_to_a_question_asked_before_the_book_moved_or_asked_again_is_not_kept() {
    let dir = scratch("brief-held");
    let program = fake::sh(&fake::script(&dir.0, "briefs.sh", HOLDING_BRIEFS));
    let mut o = Open::over_the_fake(program, Panel::Brief);
    let (state, b) = (o.state, o.state.brief);
    // Asked as it shows: reading the book.
    assert!(b.reading.get_untracked());
    o.sync();
    let reading = o.text(READING);
    assert_eq!(o.drawn_in(reading), token(TEXT));
    // Hidden, and the book written to: let go. The answer to what was
    // asked comes after, and is not kept, for the book has moved.
    o.click_on("overview");
    let revision = state.core.revision.get_untracked();
    state.write("account.close", json!({ "id": 1, "closed": true }), |_| {});
    until("the write is done", || {
        pump();
        state.core.revision.get_untracked() > revision
    });
    assert_eq!(b.answer.get_untracked(), None);
    assert!(!b.reading.get_untracked());
    release(state);
    assert_eq!(b.answer.get_untracked(), None, "the brief of the book as it was");
    // Shown: asked again (the second); Refresh asks a third before the
    // second is answered. Only the third is kept.
    o.click_on("brief");
    assert!(b.reading.get_untracked());
    o.click_on(REFRESH);
    release(state);
    assert_eq!(b.answer.get_untracked(), Some(json!({ "marker": 3 })));
    assert!(!b.reading.get_untracked());
    o.sync();
    assert!(!o.says(READING));
    // It does not read, which is said in amber.
    let fault = o.text("could not read analysis.brief: history_window is missing");
    assert_eq!(o.drawn_in(fault), token(WARN_AMBER));
}

// ---- over a book ----

#[test]
fn copy_for_a_model_puts_the_cores_answer_on_the_clipboard_as_the_core_writes_it() {
    // A book of this test's own, in its own directory, which goes with it.
    let t = Throwaway::seeded("brief-book");
    let mut o = Open::over_a_book(&t, HEIGHT, Panel::Overview);
    o.click_on("brief");
    assert_eq!(o.state.brief.answer.get_untracked(), Some(fixture()));
    o.ui.take_requests();
    let copy = o.text(COPY);
    o.click(copy);
    let copied: Vec<String> = o
        .ui
        .take_requests()
        .into_iter()
        .filter_map(|r| match r {
            PlatformRequest::SetClipboard { kind, text } => {
                assert_eq!(kind, ClipboardKind::Clipboard);
                Some(text)
            }
            _ => None,
        })
        .collect();
    assert_eq!(copied.len(), 1);
    // The core's answer pretty-printed, every field of it, the same bytes
    // as the file the core writes when it is given a path for it.
    let file = t.dir.0.join("brief.json");
    let mut asked = params(day(2026, 12, 5));
    asked["path"] = json!(file.to_str().unwrap());
    t.call(reply::BRIEF, asked);
    assert_eq!(copied[0], std::fs::read_to_string(&file).unwrap());
    assert_eq!(copied[0], FIXTURE.trim_end());
    assert!(copied[0].contains("\"read_this_first\""), "what the panel does not show too");
    o.sync();
    assert!(o.says(COPIED));
}

#[test]
fn the_brief_is_written_by_the_core_where_it_is_chosen_and_said_from_her_home() {
    let t = Throwaway::seeded("brief-save");
    let (docs, documents) = folder(&t, "Documents");
    let mut s = Choosing::over(&t, Panel::Brief, &documents);
    // Her home is the test's directory, so that the file written is under
    // it.
    let home = t.dir.0.to_str().unwrap().to_owned();
    s.o.state.places.set(Places { home, documents });
    s.o.click_on(SAVE);
    let asked = s.chooser.asked.borrow()[0].clone();
    assert_eq!(asked.title, SAVE_TITLE);
    assert_eq!(asked.filters, vec![("JSON (*.json)".to_owned(), vec!["*.json".to_owned()])]);
    assert_eq!(asked.name.as_deref(), Some("minka-ledger-brief-2026-12-05.json"));
    assert!(s.o.says(CHOOSING));
    let path = docs.join("brief.json");
    s.chooser
        .answer(Answer::Chosen(path.to_str().unwrap().to_owned()));
    s.o.sync();
    let sent: Vec<Value> = s
        .sent(reply::BRIEF)
        .into_iter()
        .filter(|params| params.get("path").is_some())
        .collect();
    assert_eq!(
        sent,
        vec![json!({ "as_of": "2026-12-05", "months": 6, "path": path.to_str().unwrap() })]
    );
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(Some(&written), s.o.state.brief.answer.get_untracked().as_ref());
    // Said from her home, as the back up tab says a path, in `okGreen`.
    let line = written_to("~/Documents/brief.json");
    let at = s.o.text(&line);
    assert_eq!(s.o.drawn_in(at), token(OK_GREEN));
    // Saved again, into a folder that is not there: the core's words, in
    // `warnAmber`, and the header untouched.
    s.o.click_on(SAVE);
    let nowhere = docs.join("gone").join("brief.json");
    s.chooser
        .answer(Answer::Chosen(nowhere.to_str().unwrap().to_owned()));
    s.o.sync();
    let refused = s.o.state.brief.saved.get_untracked().unwrap();
    assert_eq!(refused.tone, crate::kit::messages::Tone::Error);
    assert!(refused.text.starts_with(nowhere.to_str().unwrap()), "{}", refused.text);
    assert_eq!(s.o.state.core.error.get_untracked(), "");
}

#[test]
fn a_brief_being_saved_is_off_and_sent_once() {
    // A core that answers the brief's question with the seeded book's
    // brief, and holds the brief it is asked to write to a file.
    let dir = scratch("brief-saving");
    let arms = format!(
        "        {brief}) case $line in *'\"path\"'*) ;; *) answer \"$line\" {answer} ;; esac ;;",
        brief = reply::BRIEF,
        answer = quoted(&fixture()),
    );
    let mut o = Open::over_the_fake(scripted(&dir, &arms), Panel::Brief);
    let (state, b) = (o.state, o.state.brief);
    until("the brief is read", || {
        pump();
        b.answer.with_untracked(Option::is_some)
    });
    let chooser = Fake::on(state);
    o.sync();
    o.click_on(SAVE);
    chooser.answer(Answer::Chosen("/home/someone/brief.json".into()));
    heard_all(state);
    o.sync();
    assert!(b.saving.get_untracked());
    assert!(is_off(SAVING));
    assert!(!is_off(COPY));
    o.click_on(SAVING);
    heard_all(state);
    let saves = dir
        .asked(reply::BRIEF)
        .into_iter()
        .filter(|params| params.get("path").is_some())
        .count();
    assert_eq!(saves, 1);
    assert_eq!(chooser.waiting(), 0);
}
