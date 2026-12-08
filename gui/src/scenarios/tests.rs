//! The scenarios panel: what it makes of what the core answers (`model`),
//! the panel in a window with no GPU over a stand-in core that writes down
//! what it is asked, over the fake core process, and over a throwaway book
//! through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::tests::{Scratch, book as named_book, fake_program, holding, scratch};
use crate::core::{Core, Failed};
use crate::frame::tests::{Open, quads, runs, token};
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::focus::has_the_keys;
use crate::model::Scales;
use crate::model::reply::{Scenario, SeriesRow};
use crate::model::tests::scales as scales_of;
use crate::shot::seed;
use crate::state::tests::{Asked, heard_all, nothing_coming};
use crate::state::{Destination, SeriesFrom};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::event::Modifiers;
use anti_webui::core::geometry::RectI;
use anti_webui::core::tree::{NodeKind, with_doc};
use minka_ipc::fake::until;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("JPY", 0)])
}

/// A row of series.list, with what a test changes laid over it.
fn series_row(over: Value) -> Value {
    let mut row = json!({
        "id": 1, "description": "Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
        "dtstart": "2027-01-01", "until_on": null, "weekend_rule": "none",
        "scenario_id": null, "postings": 2, "supersedes_id": null, "supersedes": null,
        "amount_minor": -90_000, "currency": "GBP", "chain_id": null, "chain_seq": null,
        "chain_len": null, "head_id": null, "latest": true,
    });
    for (name, value) in over.as_object().unwrap() {
        row[name] = value.clone();
    }
    row
}

/// The stand-in's scenarios: "A cheaper flat", with three changes, and
/// "Join a gym", with none.
fn scenarios_answer() -> Value {
    json!([
        { "id": 1, "name": "A cheaper flat", "note": null, "series_count": 3,
          "supersedes_count": 1 },
        { "id": 2, "name": "Join a gym", "note": null, "series_count": 0,
          "supersedes_count": 0 },
    ])
}

/// The stand-in's recurring payments: of the book's own, the rent, an
/// earlier part of it, a chain of two legs and a saving in yen; in "A
/// cheaper flat", a cheaper rent in the rent's place, a gym and a chain.
fn series_answer() -> Value {
    json!([
        series_row(json!({ "id": 1 })),
        series_row(json!({ "id": 2, "dtstart": "2026-01-01", "latest": false })),
        series_row(json!({
            "id": 3, "description": "Card top-up", "amount_minor": -10_000,
            "chain_id": 3, "chain_seq": 0,
        })),
        series_row(json!({
            "id": 4, "description": "Card top-up", "amount_minor": -9_950,
            "chain_id": 3, "chain_seq": 1,
        })),
        series_row(json!({
            "id": 5, "description": "Yen savings", "amount_minor": -5_000, "currency": "JPY",
        })),
        series_row(json!({
            "id": 10, "description": "Cheaper rent", "amount_minor": -70_000,
            "scenario_id": 1, "supersedes_id": 1, "supersedes": "Rent",
        })),
        series_row(json!({
            "id": 11, "description": "Gym", "amount_minor": -3_000, "scenario_id": 1,
        })),
        series_row(json!({
            "id": 12, "description": "Bike via savings", "amount_minor": -1_500,
            "scenario_id": 1, "chain_id": 12, "chain_seq": 0,
        })),
        series_row(json!({
            "id": 13, "description": "Bike via savings", "amount_minor": -1_500,
            "scenario_id": 1, "chain_id": 12, "chain_seq": 1,
        })),
    ])
}

fn read_scenarios() -> Vec<Scenario> {
    reply::scenarios(&scenarios_answer()).unwrap()
}

fn read_series() -> Vec<SeriesRow> {
    reply::series_list(&series_answer()).unwrap()
}

#[test]
fn each_scenario_lists_its_changes_by_their_first_leg_at_their_currencys_scale() {
    // ScenarioPanel.qml:61-68, :233-276.
    let rows = rows(&read_scenarios(), &read_series(), &scales());
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].id, rows[0].name.as_str(), rows[0].series_count),
        (1, "A cheaper flat", 3)
    );
    // The cheaper rent replaces the rent: it moves money of its own, and is
    // named by its own description, where the QML said "cancels Rent".
    assert_eq!(
        rows[0].changes,
        [
            Change {
                series_id: 10,
                cancels: true,
                words: "Cheaper rent, in place of Rent".into(),
                name: "Cheaper rent".into(),
                amount: Some("-700.00".into()),
            },
            Change {
                series_id: 11,
                cancels: false,
                words: "Gym".into(),
                name: "Gym".into(),
                amount: Some("-30.00".into()),
            },
            Change {
                series_id: 12,
                cancels: false,
                words: "Bike via savings".into(),
                name: "Bike via savings".into(),
                amount: Some("-15.00".into()),
            },
        ]
    );
    assert_eq!(rows[1].changes, []);
    // A cancel moves no money: it says what it cancels, and has no amount.
    let cancel = reply::series_list(&json!([series_row(json!({
        "id": 9, "description": "cancelled: Rent", "scenario_id": 2, "supersedes_id": 1,
        "supersedes": "Rent", "postings": 0, "amount_minor": null, "currency": null,
    }))]))
    .unwrap();
    assert_eq!(
        change(&cancel[0], &scales()),
        Change {
            series_id: 9,
            cancels: true,
            words: "cancels Rent".into(),
            name: "cancels Rent".into(),
            amount: None,
        }
    );
    // Where the core did not say how many postings a row has, its amount
    // tells.
    let unsaid = reply::series_list(&json!([
        { "id": 9, "description": "cancelled: Rent", "rrule": "FREQ=DAILY",
          "dtstart": "2027-01-01", "scenario_id": 2, "supersedes_id": 1, "supersedes": "Rent" },
        { "id": 10, "description": "Cheaper rent", "rrule": "FREQ=DAILY",
          "dtstart": "2027-01-01", "scenario_id": 2, "supersedes_id": 1, "supersedes": "Rent",
          "amount_minor": -70_000, "currency": "GBP" },
    ]))
    .unwrap();
    let words = |row: &SeriesRow| change(row, &scales()).words;
    assert_eq!(words(&unsaid[0]), "cancels Rent");
    assert_eq!(words(&unsaid[1]), "Cheaper rent, in place of Rent");
    assert_eq!(count_line(0), "no changes yet — it will do nothing");
    assert_eq!(count_line(1), "1 change");
    assert_eq!(count_line(3), "3 changes");
}

#[test]
fn the_payments_a_scenario_can_cancel_are_the_books_own_each_by_its_first_leg_and_newest_part() {
    // ScenarioPanel.qml:69-76, :115-126. "Join a gym" changes nothing.
    let payments = cancellable(&read_series(), 2, &scales());
    assert_eq!(
        payments
            .iter()
            .map(|p| (p.id, p.description.as_str(), p.amount.as_deref()))
            .collect::<Vec<_>>(),
        [
            (1, "Rent", Some("-900.00")),
            (3, "Card top-up", Some("-100.00")),
            (5, "Yen savings", Some("-5000")),
        ]
    );
    // "A cheaper flat" has the cheaper rent in the rent's place: the rent
    // is not offered to it again.
    let ids = |payments: Vec<Cancellable>| payments.iter().map(|p| p.id).collect::<Vec<i64>>();
    assert_eq!(ids(cancellable(&read_series(), 1, &scales())), [3, 5]);
    assert_eq!(
        cancel_params(&payments[0], 7),
        json!({
            "description": "cancelled: Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
            "dtstart": "2027-01-01", "scenario_id": 7, "supersedes_id": 1, "postings": [],
        })
    );
    assert_eq!(
        take_out_params(11, 1),
        json!({ "series_id": 11, "scenario_id": 1 })
    );
    // A row the core said nothing of the newest part of is taken as the
    // newest, as the QML took it.
    let unsaid = reply::series_list(&json!([{
        "id": 1, "description": "Rent", "rrule": "FREQ=DAILY", "dtstart": "2027-01-01",
    }]))
    .unwrap();
    assert_eq!(cancellable(&unsaid, 1, &scales()).len(), 1);
}

#[test]
fn a_payment_a_scenario_cancels_by_any_part_or_leg_is_not_offered_to_it_again() {
    // The rule as the core counts it, its `lineage_id`: a rent changed from
    // a date, two parts of one rule, and a chain of two legs.
    let series = reply::series_list(&json!([
        series_row(json!({ "id": 1, "dtstart": "2026-01-01", "lineage_id": 1, "latest": false })),
        series_row(json!({ "id": 2, "head_id": 1, "lineage_id": 1 })),
        series_row(json!({
            "id": 3, "description": "Card top-up", "chain_id": 3, "chain_seq": 0,
            "lineage_id": 3,
        })),
        series_row(json!({
            "id": 4, "description": "Card top-up", "chain_id": 3, "chain_seq": 1,
            "lineage_id": 3,
        })),
        // In scenario 1: the rent's first part replaced, and the chain
        // cancelled by its second leg; in scenario 2, the rent cancelled by
        // its newest part.
        series_row(json!({
            "id": 10, "description": "Cheaper rent", "scenario_id": 1, "supersedes_id": 1,
            "lineage_id": 10,
        })),
        series_row(json!({
            "id": 11, "description": "cancelled: Card top-up", "scenario_id": 1,
            "supersedes_id": 4, "postings": 0, "amount_minor": null, "currency": null,
            "lineage_id": 11,
        })),
        series_row(json!({
            "id": 12, "description": "cancelled: Rent", "scenario_id": 2, "supersedes_id": 2,
            "postings": 0, "amount_minor": null, "currency": null, "lineage_id": 12,
        })),
    ]))
    .unwrap();
    let offered = |scenario: i64| {
        cancellable(&series, scenario, &scales())
            .iter()
            .map(|p| p.id)
            .collect::<Vec<i64>>()
    };
    assert_eq!(offered(1), [0_i64; 0]);
    assert_eq!(offered(2), [3]);
    assert_eq!(offered(3), [2, 3]);
    // A name taken in the window's words; the rest as the core said it.
    let taken = Failed::Refused {
        code: TAKEN.0.into(),
        message: TAKEN.1.into(),
    };
    assert_eq!(
        not_made(&taken, "Move flat"),
        "there is already a scenario named Move flat"
    );
    let other = Failed::Refused {
        code: "sql".into(),
        message: "UNIQUE constraint failed: account.name".into(),
    };
    assert_eq!(
        not_made(&other, "Move flat"),
        "UNIQUE constraint failed: account.name"
    );
    assert_eq!(
        not_made(&Failed::Stopped, "Move flat"),
        Write::Change.stopped()
    );
    assert_eq!(created("Move flat"), "Move flat: scenario created");
    assert_eq!(deleted("Move flat"), "Move flat: scenario deleted");
    assert_eq!(
        cancelled("Rent", "Move flat"),
        "Rent: cancelled in “Move flat”"
    );
    assert_eq!(
        taken_out("cancels Rent", "Move flat"),
        "cancels Rent: taken out of “Move flat”"
    );
    assert_eq!(
        taken_out("Cheaper rent", "Move flat"),
        "Cheaper rent: taken out of “Move flat”"
    );
}

// ---- in a window, over a stand-in ----

/// The stand-in's open accounts and currencies, for the form a scenario's
/// "Add a payment" opens.
fn balances_answer() -> Value {
    json!([
        { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
          "balance_minor": 0 },
        { "account_id": 7, "name": "Groceries", "kind": "expense", "currency": "GBP",
          "balance_minor": 0 },
    ])
}

fn currencies_answer() -> Value {
    json!([
        { "code": "GBP", "minor_digits": 2, "name": "Pound", "accounts": 2, "postings": 0,
          "is_display": true },
        { "code": "JPY", "minor_digits": 0, "name": "Yen", "accounts": 0, "postings": 0,
          "is_display": false },
    ])
}

/// What the stand-in answers with, which a test may change: the scenarios
/// and the recurring payments.
#[derive(Clone)]
struct Lists {
    scenarios: Rc<RefCell<Value>>,
    series: Rc<RefCell<Value>>,
}

/// A state over a stand-in core that writes down what it is asked and
/// answers scenario.list and series.list from `lists`, a rule's dates
/// through a throwaway book's own series.preview, and every write as the
/// core does, but scenario.create for a name that is taken.
fn stand_in(lists: Lists, scratch: &Scratch) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    let asked = Asked::default();
    let kept = asked.clone();
    let mut book = Book::open(scratch.0.join("preview.db").to_str().unwrap()).unwrap();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            "account.balances" => Ok(balances_answer()),
            "currency.list" => Ok(currencies_answer()),
            "forecast.project" => Ok(nothing_coming(&params)),
            "scenario.list" => Ok(lists.scenarios.borrow().clone()),
            "series.list" => Ok(lists.series.borrow().clone()),
            "series.preview" => book
                .call(method, params)
                .map_err(|e| json!({ "code": e.code, "message": e.message })),
            "scenario.create" if params["name"] == "A cheaper flat" => Err(json!({
                "code": "sql", "message": "UNIQUE constraint failed: scenario.name",
            })),
            "scenario.create" => Ok(json!({ "id": 9 })),
            "scenario.delete" => Ok(json!({ "deleted": params["id"] })),
            "series.create" => Ok(json!({ "id": 20 })),
            "scenario.remove_change" => Ok(json!({
                "removed": [params["series_id"]], "scenario_id": params["scenario_id"],
            })),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

const NONE: Modifiers = Modifiers {
    shift: false,
    ctrl: false,
    alt: false,
    logo: false,
};
const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };

/// The writes the panel and the form make.
const WRITES: [&str; 5] = [
    "scenario.create",
    "scenario.delete",
    "scenario.remove_change",
    "series.create",
    "series.create_chain",
];

/// The window over the stand-in, showing `panel`.
struct Shown {
    o: Open,
    asked: Asked,
    lists: Lists,
    _scratch: Scratch,
}

impl Shown {
    fn new(panel: Panel) -> Shown {
        Shown::with(panel, scenarios_answer(), series_answer())
    }

    fn with(panel: Panel, scenarios: Value, series: Value) -> Shown {
        let lists = Lists {
            scenarios: Rc::new(RefCell::new(scenarios)),
            series: Rc::new(RefCell::new(series)),
        };
        let given = lists.clone();
        let (o, (asked, dir)) = Open::over(HEIGHT, move || {
            let dir = scratch("scenarios-panel");
            let (state, asked) = stand_in(given, &dir);
            state.open(panel);
            (state, (asked, dir))
        });
        Shown {
            o,
            asked,
            lists,
            _scratch: dir,
        }
    }

    fn w(&self) -> WhatIf {
        self.o.state.what_if
    }

    /// The writes the stand-in was asked for, in order.
    fn writes(&self) -> Vec<(String, Value)> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| WRITES.contains(&method.as_str()))
            .cloned()
            .collect()
    }

    /// How many times `method` was asked.
    fn asked_for(&self, method: &str) -> usize {
        self.asked
            .borrow()
            .iter()
            .filter(|(asked, _)| asked == method)
            .count()
    }

    fn click(&mut self, label: &str) {
        self.o.click_on(label);
    }

    /// The "×" on the line of `anchor`, the one text that says that.
    fn x_of(&mut self, anchor: &str) -> RectI {
        on_the_line_of(&mut self.o, anchor, "×")
    }

    /// Lets the snackbars shown and waiting go, each after its time.
    fn snackbars_go(&mut self) {
        for _ in 0..6 {
            self.o.ui.tick(Instant::now() + Duration::from_secs(5));
            self.o.settled();
        }
    }
}

/// Where the text `text` is that is on the line of the one text `anchor`:
/// their middles at one height, give or take a pixel or two.
fn on_the_line_of(o: &mut Open, anchor: &str, text: &str) -> RectI {
    let at = o.text(anchor);
    let middle = |r: &RectI| r.y + r.height / 2;
    let found: Vec<RectI> = o
        .texts()
        .into_iter()
        .filter(|(said, r)| said == text && (middle(r) - middle(&at)).abs() <= 3)
        .map(|(_, r)| r)
        .collect();
    assert_eq!(found.len(), 1, "{text:?} beside {anchor:?}: {found:?}");
    found[0]
}

/// The track of the switch on the line of `anchor`: md3e's compact one,
/// 40 by 24 (anti-webui-md3e's components/switch.rs:31-33), and whether it
/// is `red`, which it is while on.
fn switch_of(o: &mut Open, anchor: &str) -> (RectI, bool) {
    let at = o.text(anchor);
    let middle = at.y + at.height / 2;
    let scene = o.settled();
    let tracks: Vec<(RectI, bool)> = quads(&scene)
        .into_iter()
        .filter(|q| q.rect.width == 40 && q.rect.height == 24)
        .filter(|q| (q.rect.y + 12 - middle).abs() <= 3)
        .map(|q| (q.rect, q.background == token(RED)))
        .collect();
    assert_eq!(tracks.len(), 1, "the switch beside {anchor:?}: {tracks:?}");
    tracks[0]
}

#[test]
fn the_panel_lists_each_scenario_with_its_changes_and_asks_for_the_series_as_it_shows() {
    let mut p = Shown::new(Panel::Overview);
    // Nothing asked of the series while the panel is hidden.
    assert_eq!(p.asked_for("series.list"), 0);
    p.click("what if");
    assert_eq!(p.o.state.panel.get_untracked(), Panel::Scenarios);
    assert_eq!(p.asked_for("series.list"), 1);
    // The head (ScenarioPanel.qml:141-164).
    for line in ["SCENARIOS", SUBTITLE, "+ scenario"] {
        assert!(p.o.says(line), "{line}");
    }
    // Each scenario, with how many changes it makes, or in amber that it
    // makes none (:229-241), and the first's changes by their first leg.
    for line in [
        "A cheaper flat",
        "3 changes",
        "Join a gym",
        "Cheaper rent, in place of Rent",
        "-700.00",
        "Gym",
        "-30.00",
        "Bike via savings",
        "-15.00",
    ] {
        assert!(p.o.says(line), "{line}: {:?}", p.o.texts());
    }
    let empty = p.o.text(EMPTY);
    assert_eq!(p.o.drawn_in(empty), token(WARN_AMBER));
    let three = p.o.text("3 changes");
    assert_eq!(p.o.drawn_in(three), token(TEXT_FAINT));
    // "−" in red for a cancel, "+" in green for a payment added (:251-257).
    let minus = on_the_line_of(&mut p.o, "Cheaper rent, in place of Rent", CANCELS);
    assert_eq!(p.o.drawn_in(minus), token(RED));
    let plus = on_the_line_of(&mut p.o, "Gym", ADDS);
    assert_eq!(p.o.drawn_in(plus), token(OK_GREEN));
    // A × to each scenario and each change: two scenarios, three changes.
    assert_eq!(p.o.texts().iter().filter(|(t, _)| t == "×").count(), 5);
    // Nothing chosen: nothing to do to one.
    assert!(!p.o.says("Add a payment"));
    assert!(!p.o.says(APPLIES));

    // Asked again whenever the book is written to while it shows.
    p.o.state
        .write("account.create", json!({ "name": "x" }), |_| {});
    p.o.sync();
    assert_eq!(p.asked_for("series.list"), 2);
    // Not while it is hidden, and again as it shows.
    p.click("overview");
    p.o.state
        .write("account.create", json!({ "name": "y" }), |_| {});
    assert_eq!(p.asked_for("series.list"), 2);
    p.click("what if");
    assert_eq!(p.asked_for("series.list"), 3);
    // A change the stand-in has taken out is gone once it is asked again.
    p.lists
        .series
        .borrow_mut()
        .as_array_mut()
        .unwrap()
        .retain(|row| row["id"] != 11);
    p.o.state
        .write("account.create", json!({ "name": "z" }), |_| {});
    p.o.sync();
    assert!(!p.o.says("Gym"));
    assert!(p.o.says("Cheaper rent, in place of Rent"));
}

#[test]
fn a_click_on_a_scenario_chooses_it_as_an_account_is_chosen_and_again_unchooses_it() {
    let mut p = Shown::new(Panel::Scenarios);
    let w = p.w();
    p.click("Join a gym");
    assert_eq!(w.chosen.get_untracked(), Some(2));
    // Filled `surfaceRaised` and outlined in `red`, as a chosen account is.
    let name = p.o.text("Join a gym");
    let scene = p.o.settled();
    let chosen: Vec<RectI> = quads(&scene)
        .into_iter()
        .filter(|q| q.background == token(SURFACE_RAISED) && q.border_color == token(RED))
        .map(|q| q.rect)
        .collect();
    assert_eq!(chosen.len(), 1, "{chosen:?}");
    assert!(chosen[0].y < name.y && name.y < chosen[0].y + chosen[0].height);
    assert_eq!(
        quads(&scene)
            .iter()
            .filter(|q| q.border_color == token(PURPLE))
            .count(),
        0,
        "no purple line"
    );
    // What may be done to it (:306-331).
    for line in ["Add a payment", "Cancel a payment", APPLIES] {
        assert!(p.o.says(line), "{line}");
    }
    // Another chooses that one; the same again chooses none.
    p.click("A cheaper flat");
    assert_eq!(w.chosen.get_untracked(), Some(1));
    p.click("A cheaper flat");
    assert_eq!(w.chosen.get_untracked(), None);
    assert!(!p.o.says("Add a payment"));
    // A click on one of its changes is a click on it too, as in the QML,
    // whose row was clickable all over (:201-209).
    p.click("Gym");
    assert_eq!(w.chosen.get_untracked(), Some(1));
    assert!(p.writes().is_empty());
}

#[test]
fn the_switch_and_the_chips_under_balance_are_one_set_and_a_switch_chooses_nothing() {
    let mut p = Shown::new(Panel::Scenarios);
    let state = p.o.state;
    let (track, on) = switch_of(&mut p.o, "A cheaper flat");
    assert!(!on);
    p.o.click(track);
    // On, in the window's one set, and the projection asked with it; the
    // row is not chosen by a click on its switch.
    assert_eq!(state.scenarios_on.get_untracked(), [1]);
    assert_eq!(state.what_if.chosen.get_untracked(), None);
    let last = p
        .asked
        .borrow()
        .iter()
        .rev()
        .find(|(method, _)| method == "forecast.project")
        .map(|(_, params)| params.clone())
        .unwrap();
    assert_eq!(last["scenarios"], json!([1]));
    assert!(switch_of(&mut p.o, "A cheaper flat").1, "red while on");
    assert!(!switch_of(&mut p.o, "Join a gym").1);
    // The overview's chip is on: filled `red`, its label `ground`.
    p.click("overview");
    let chip = p.o.text("A cheaper flat");
    assert_eq!(p.o.drawn_in(chip), token(GROUND));
    // Off by its chip, and the switch is off with it; on by the other
    // scenario's chip, and its switch is on.
    p.o.click(chip);
    p.click("Join a gym");
    assert_eq!(state.scenarios_on.get_untracked(), [2]);
    p.click("what if");
    assert!(!switch_of(&mut p.o, "A cheaper flat").1);
    assert!(switch_of(&mut p.o, "Join a gym").1);
    // Nothing was written.
    assert!(p.writes().is_empty());
}

#[test]
fn each_x_arms_first_one_at_a_time_and_a_click_elsewhere_disarms_it() {
    let mut p = Shown::new(Panel::Scenarios);
    let (state, w) = (p.o.state, p.w());
    // The scenario's ×: "delete?" first, nothing written (:290-300).
    let x = p.x_of("A cheaper flat");
    p.o.click(x);
    assert_eq!(w.armed.get_untracked(), Some(Armed::Scenario(1)));
    assert!(p.o.says("delete?"));
    assert!(p.writes().is_empty());
    // A click on its row disarms it, and chooses it (:204-208).
    p.click("A cheaper flat");
    assert_eq!(w.armed.get_untracked(), None);
    assert!(!p.o.says("delete?"));
    assert_eq!(w.chosen.get_untracked(), Some(1));
    // A change's ×: "take out?"; arming another disarms it.
    let x = p.x_of("Gym");
    p.o.click(x);
    assert_eq!(w.armed.get_untracked(), Some(Armed::Change(11)));
    assert!(p.o.says("take out?"));
    let x = p.x_of("Bike via savings");
    p.o.click(x);
    assert_eq!(w.armed.get_untracked(), Some(Armed::Change(12)));
    assert_eq!(
        p.o.texts().iter().filter(|(t, _)| t == "take out?").count(),
        1
    );
    // So does a switch (:287).
    let (track, _) = switch_of(&mut p.o, "Join a gym");
    p.o.click(track);
    assert_eq!(w.armed.get_untracked(), None);
    assert!(p.writes().is_empty());
    // Pressed twice: the change goes, by its first leg, named with its
    // scenario, and a snackbar says so.
    let x = p.x_of("Bike via savings");
    p.o.click(x);
    let armed = on_the_line_of(&mut p.o, "Bike via savings", "take out?");
    p.o.click(armed);
    assert_eq!(
        p.writes(),
        [(
            "scenario.remove_change".to_owned(),
            json!({ "series_id": 12, "scenario_id": 1 })
        )]
    );
    assert!(p.o.says("Bike via savings: taken out of “A cheaper flat”"));
    assert!(has_the_keys(state.keys), "the keys are the window's");
    p.snackbars_go();
    // A scenario pressed twice: deleted, switched off and unchosen
    // (:101-113).
    assert_eq!(state.scenarios_on.get_untracked(), [2]);
    p.click("Join a gym");
    assert_eq!(w.chosen.get_untracked(), Some(2));
    let x = p.x_of("Join a gym");
    p.o.click(x);
    let armed = on_the_line_of(&mut p.o, "Join a gym", "delete?");
    p.o.click(armed);
    assert_eq!(
        p.writes()[1],
        ("scenario.delete".to_owned(), json!({ "id": 2 }))
    );
    assert_eq!(state.scenarios_on.get_untracked(), [0_i64; 0]);
    assert_eq!(w.chosen.get_untracked(), None);
    let last = p
        .asked
        .borrow()
        .iter()
        .rev()
        .find(|(method, _)| method == "forecast.project")
        .map(|(_, params)| params.clone())
        .unwrap();
    assert_eq!(last["scenarios"], json!([]));
    assert!(p.o.says("Join a gym: scenario deleted"));
}

/// Whether the text at `rect` is drawn, in a settled frame: a change's ×
/// that is hidden is in the window, where Tab reaches it, but not drawn.
fn drawn(o: &mut Open, rect: RectI) -> bool {
    let scene = o.settled();
    runs(&scene).into_iter().any(|(_, x, y)| {
        x >= rect.x as f32 - 1.0
            && x < (rect.x + rect.width) as f32
            && y >= rect.y as f32
            && y <= (rect.y + rect.height) as f32
    })
}

/// Whether what has the keys is a button whose one text is at `rect`.
fn keys_on(o: &mut Open, rect: RectI) -> bool {
    o.ui.update();
    with_doc(|d| {
        let Some(focused) = d.state.focused else {
            return false;
        };
        let inside: Vec<Option<RectI>> = d
            .nodes
            .iter()
            .filter(|(id, node)| {
                matches!(node.kind, NodeKind::Text(_)) && d.is_ancestor(focused, *id)
            })
            .map(|(id, _)| d.window_rect(id))
            .collect();
        inside == [Some(rect)]
    })
}

#[test]
fn a_changes_x_shows_under_the_pointer_with_the_keys_or_armed_and_otherwise_hides() {
    let mut p = Shown::new(Panel::Scenarios);
    let (state, w) = (p.o.state, p.w());
    let (gym, bike) = (p.x_of("Gym"), p.x_of("Bike via savings"));
    // At rest no change's × shows; a scenario's does.
    assert!(!drawn(&mut p.o, gym));
    assert!(!drawn(&mut p.o, bike));
    let flat = p.x_of("A cheaper flat");
    assert!(drawn(&mut p.o, flat));
    // The pointer over a line shows its ×, and no other.
    let line = p.o.text("Gym");
    p.o.point_at(line);
    assert!(drawn(&mut p.o, gym));
    assert!(!drawn(&mut p.o, bike));
    // Over the × itself, which is over the line's right end, still.
    p.o.point_at(gym);
    assert!(drawn(&mut p.o, gym));
    // Gone from the line, it hides.
    p.o.point_away();
    assert!(!drawn(&mut p.o, gym));
    // Armed by a click, it shows wherever the pointer is, and with the keys
    // elsewhere, until it is disarmed.
    p.o.click(gym);
    assert_eq!(w.armed.get_untracked(), Some(Armed::Change(11)));
    state.keys.focus();
    p.o.point_away();
    let armed = on_the_line_of(&mut p.o, "Gym", "take out?");
    assert!(drawn(&mut p.o, armed));
    p.click("Join a gym");
    assert_eq!(w.armed.get_untracked(), None);
    let gym = p.x_of("Gym");
    assert!(!drawn(&mut p.o, gym));
    // Tab reaches it, hidden, and with the keys it shows; Enter arms it,
    // and again takes the change out.
    state.keys.focus();
    for _ in 0..40 {
        if keys_on(&mut p.o, gym) {
            break;
        }
        p.o.key(NamedKey::Tab, NONE);
    }
    assert!(keys_on(&mut p.o, gym), "Tab reaches the ×");
    p.o.point_away();
    assert!(drawn(&mut p.o, gym));
    p.o.key(NamedKey::Enter, NONE);
    assert_eq!(w.armed.get_untracked(), Some(Armed::Change(11)));
    p.o.key(NamedKey::Space, NONE);
    assert_eq!(
        p.writes(),
        [(
            "scenario.remove_change".to_owned(),
            json!({ "series_id": 11, "scenario_id": 1 })
        )]
    );
    assert!(p.o.says("Gym: taken out of “A cheaper flat”"));
}

#[test]
fn each_change_line_is_as_high_as_its_text_and_its_x_takes_no_room() {
    let mut p = Shown::new(Panel::Scenarios);
    p.click("A cheaper flat");
    // Two lines of one kind, one under the other: as far apart as the
    // tallest text in a line and the gap between lines (:217).
    let line_h = ["+", "Gym", "-30.00"]
        .map(|text| on_the_line_of(&mut p.o, "Gym", text).height)
        .into_iter()
        .max()
        .unwrap();
    let gym = on_the_line_of(&mut p.o, "Gym", ADDS);
    let bike = on_the_line_of(&mut p.o, "Bike via savings", ADDS);
    assert_eq!(bike.y - gym.y, line_h + ROW_LINES_GAP as i32);
    // md3e's compact button, 28 high (anti-webui-md3e's
    // components/button.rs), is higher than the line: it is over it.
    const BUTTON_H: i32 = 28;
    assert!(line_h < BUTTON_H, "{line_h}");
    // At the line's right end: where the scenario's own × is.
    let (x, own) = (p.x_of("Gym"), p.x_of("A cheaper flat"));
    assert_eq!(x.x + x.width, own.x + own.width);
    // The chosen row: its line, edge and inside, its first line, as high
    // as its switch and ×, the room over its first change, and three
    // changes.
    let scene = p.o.settled();
    let row: Vec<RectI> = quads(&scene)
        .into_iter()
        .filter(|q| q.background == token(SURFACE_RAISED) && q.border_color == token(RED))
        .map(|q| q.rect)
        .collect();
    assert_eq!(row.len(), 1, "{row:?}");
    let inside = 2 * (1 + ROW_INSIDE as i32);
    assert_eq!(
        row[0].height,
        inside + BUTTON_H + FIRST_CHANGE_TOP as i32 + 3 * (ROW_LINES_GAP as i32 + line_h)
    );
    // The first change's ×, shown, is under the scenario's own, not over
    // it.
    let first = p.o.text("Cheaper rent, in place of Rent");
    p.o.point_at(first);
    let x = p.x_of("Cheaper rent, in place of Rent");
    let scene = p.o.settled();
    let button = |text: RectI| {
        let (cx, cy) = (text.x + text.width / 2, text.y + text.height / 2);
        let found: Vec<RectI> = quads(&scene)
            .into_iter()
            .filter(|q| q.background == token(LINE) && q.rect.height == BUTTON_H)
            .map(|q| q.rect)
            .filter(|r| r.x <= cx && cx < r.x + r.width && r.y <= cy && cy < r.y + r.height)
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        found[0]
    };
    let (change, scenario) = (button(x), button(own));
    assert!(
        change.y >= scenario.y + scenario.height,
        "{change:?} {scenario:?}"
    );
    println!(
        "a change's line: {line_h} high; the row of three: {}; the ×s: {scenario:?} {change:?}",
        row[0].height
    );
}

#[test]
fn a_replacement_is_named_by_its_own_description_and_a_cancel_by_what_it_cancels() {
    let mut series = series_answer();
    series.as_array_mut().unwrap().push(series_row(json!({
        "id": 14, "description": "cancelled: Yen savings", "scenario_id": 2,
        "supersedes_id": 5, "supersedes": "Yen savings", "postings": 0,
        "amount_minor": null, "currency": null,
    })));
    let mut p = Shown::with(Panel::Scenarios, scenarios_answer(), series);
    // "−" in red, its own description, the payment it replaces and its own
    // amount.
    let replacing = "Cheaper rent, in place of Rent";
    let minus = on_the_line_of(&mut p.o, replacing, CANCELS);
    assert_eq!(p.o.drawn_in(minus), token(RED));
    on_the_line_of(&mut p.o, replacing, "-700.00");
    // A cancel says what it cancels, with no amount; a payment added, its
    // description.
    let cancel = p.o.text("cancels Yen savings");
    let middle = |r: &RectI| r.y + r.height / 2;
    let mut on_its_line: Vec<String> =
        p.o.texts()
            .into_iter()
            .filter(|(text, r)| text != "×" && (middle(r) - middle(&cancel)).abs() <= 3)
            .map(|(text, _)| text)
            .collect();
    on_its_line.sort();
    assert_eq!(on_its_line, ["cancels Yen savings", CANCELS]);
    on_the_line_of(&mut p.o, "Gym", ADDS);
    // Taken out: the replacement by its description, the cancel by what
    // its line says.
    let x = p.x_of(replacing);
    p.o.click(x);
    let armed = on_the_line_of(&mut p.o, replacing, "take out?");
    p.o.click(armed);
    assert_eq!(
        p.writes()[0],
        (
            "scenario.remove_change".to_owned(),
            json!({ "series_id": 10, "scenario_id": 1 })
        )
    );
    assert!(p.o.says("Cheaper rent: taken out of “A cheaper flat”"));
    p.snackbars_go();
    let x = p.x_of("cancels Yen savings");
    p.o.click(x);
    let armed = on_the_line_of(&mut p.o, "cancels Yen savings", "take out?");
    p.o.click(armed);
    assert_eq!(
        p.writes()[1],
        (
            "scenario.remove_change".to_owned(),
            json!({ "series_id": 14, "scenario_id": 2 })
        )
    );
    assert!(p.o.says("cancels Yen savings: taken out of “Join a gym”"));
}

#[test]
fn plus_scenario_asks_for_a_name_and_create_makes_it_and_chooses_it() {
    let mut p = Shown::new(Panel::Scenarios);
    let (state, w) = (p.o.state, p.w());
    // Outlined while the book has scenarios.
    assert!(!p.o.says("name"));
    p.click("+ scenario");
    assert!(p.o.says("Cancel"));
    assert!(p.o.says("name"));
    p.o.sync();
    assert!(has_the_keys(w.inputs.name), "the keys are in the name");
    // Create is off with no name, or one of spaces, and so is Enter.
    p.o.key(NamedKey::Enter, NONE);
    p.o.type_in("   ");
    p.o.key(NamedKey::Enter, NONE);
    p.click("Create");
    assert!(p.writes().is_empty());
    // A name taken: said on the note line in the window's words, in amber,
    // the core's staying the header's, and the name still there to change.
    w.name.set("A cheaper flat".into());
    p.o.sync();
    p.click("Create");
    assert_eq!(
        p.writes(),
        [(
            "scenario.create".to_owned(),
            json!({ "name": "A cheaper flat" })
        )]
    );
    let note = p.o.text("there is already a scenario named A cheaper flat");
    assert!(note.y > p.o.text("SCENARIOS").y);
    assert_eq!(p.o.drawn_in(note), token(WARN_AMBER));
    let header = p.o.text("UNIQUE constraint failed: scenario.name");
    assert!(header.y < p.o.text("what if").y);
    assert_eq!(w.name.get_untracked(), "A cheaper flat");
    assert!(w.naming.get_untracked());
    // Typed with spaces at its ends, Enter: made without them, chosen, the
    // name no longer asked for and emptied, and a snackbar says so.
    w.name.set(String::new());
    w.inputs.name.focus();
    p.o.sync();
    p.o.type_in(" Move flat ");
    p.o.key(NamedKey::Enter, NONE);
    assert_eq!(
        p.writes()[1],
        ("scenario.create".to_owned(), json!({ "name": "Move flat" }))
    );
    assert_eq!(w.chosen.get_untracked(), Some(9));
    assert!(!w.naming.get_untracked());
    assert_eq!(w.name.get_untracked(), "");
    assert!(!p.o.says("UNIQUE constraint failed: scenario.name"));
    assert!(!p.o.says("there is already a scenario named A cheaper flat"));
    assert!(p.o.says("Move flat: scenario created"));
    assert!(has_the_keys(state.keys), "the keys are the window's");
    // "Cancel" closes the name, which keeps what was typed (:159-162).
    p.click("+ scenario");
    p.o.type_in("Half");
    p.click("Cancel");
    assert!(!p.o.says("name"));
    p.click("+ scenario");
    assert_eq!(w.name.get_untracked(), "Half");
}

#[test]
fn with_no_scenario_plus_scenario_is_the_filled_button() {
    let mut p = Shown::with(Panel::Scenarios, json!([]), json!([]));
    let label = p.o.text("+ scenario");
    assert_eq!(
        p.o.drawn_in(label),
        token(GROUND),
        "filled red, ground on it"
    );
    // Outlined while the name is asked for (:160).
    p.click("+ scenario");
    let label = p.o.text("Cancel");
    assert!(p.o.drawn_in(label) != token(GROUND));
    // Of a book with scenarios, outlined.
    let mut q = Shown::new(Panel::Scenarios);
    let label = q.o.text("+ scenario");
    assert!(q.o.drawn_in(label) != token(GROUND));
}

#[test]
fn cancel_a_payment_lists_the_books_own_and_a_click_cancels_it_in_the_scenario_chosen() {
    let mut p = Shown::new(Panel::Scenarios);
    let w = p.w();
    p.click("Join a gym");
    p.click("Cancel a payment");
    assert!(p.o.says("Close"));
    let which = p.o.text(WHICH);
    assert_eq!(p.o.drawn_in(which), token(WARN_AMBER));
    // The book's own, each once: the rent by its newest part, the chain by
    // its first leg, the yen at its scale.
    for line in [
        "Rent",
        "-900.00",
        "Card top-up",
        "-100.00",
        "Yen savings",
        "-5000",
    ] {
        assert!(p.o.says(line), "{line}");
    }
    assert!(!p.o.says("-99.50"));
    assert!(!p.o.says(NONE_TO_CANCEL));
    // A click on one writes the scenario's cancel of it, and the list
    // closes (:115-134).
    p.click("Rent");
    assert_eq!(
        p.writes(),
        [(
            "series.create".to_owned(),
            json!({
                "description": "cancelled: Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
                "dtstart": "2027-01-01", "scenario_id": 2, "supersedes_id": 1, "postings": [],
            })
        )]
    );
    assert!(!w.cancelling.get_untracked());
    assert!(!p.o.says(WHICH));
    assert!(p.o.says("Rent: cancelled in “Join a gym”"));
    // A payment a scenario already cancels or replaces is not offered to
    // it again: "A cheaper flat" has the cheaper rent in the rent's place.
    p.click("A cheaper flat");
    p.click("Cancel a payment");
    assert!(p.o.says("Card top-up"));
    assert!(!p.o.says("Rent"));
    p.click("Close");
    // With nothing of the book's own to cancel, it says so.
    p.lists.series.replace(json!([]));
    p.o.state
        .write("account.create", json!({ "name": "x" }), |_| {});
    p.click("Cancel a payment");
    assert!(p.o.says(NONE_TO_CANCEL));
}

/// Fills in the form for a new recurring payment with a gym, 30.00 from
/// Current to Groceries each month, and gives the description the keys.
fn fill_the_form(o: &mut Open) {
    let s = o.state.series;
    batch(|| {
        s.description.set("Gym".into());
        s.amount.set("30".into());
        s.from.set(Some(1));
        s.to.set(Some(7));
    });
    o.sync();
    s.inputs.description.focus();
    o.sync();
}

#[test]
fn add_a_payment_opens_the_form_for_the_scenario_with_what_if_lit_and_comes_back_to_it() {
    let mut p = Shown::new(Panel::Scenarios);
    let (state, w) = (p.o.state, p.w());
    p.click("Join a gym");
    p.click("Cancel a payment");
    p.click("Add a payment");
    // The form, for a payment only in that scenario, with "what if" lit.
    assert_eq!(
        state.panel.get_untracked(),
        Panel::Series(SeriesFrom::Scenario)
    );
    assert_eq!(state.lit(), Destination::Scenarios);
    let tab = p.o.text("what if");
    assert_eq!(p.o.drawn_in(tab), token(RED));
    let header = p.o.text("HYPOTHETICAL PAYMENT — only in “Join a gym”");
    assert_eq!(p.o.drawn_in(header), token(PURPLE));
    assert!(
        !w.cancelling.get_untracked(),
        "the list to cancel from closed"
    );
    // Cancel: back at the scenarios, that one chosen, though another was
    // chosen meanwhile.
    w.chosen.set(Some(1));
    p.click("Cancel");
    assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
    assert_eq!(w.chosen.get_untracked(), Some(2));
    // Create: made in that scenario, back at the scenarios, that one
    // chosen, and the series asked for again, so it shows under it.
    p.click("Add a payment");
    fill_the_form(&mut p.o);
    let asked = p.asked_for("series.list");
    p.o.key(NamedKey::Enter, CTRL);
    let (method, params) = p.writes().last().cloned().unwrap();
    assert_eq!(method, "series.create");
    assert_eq!(params["scenario_id"], 2);
    assert_eq!(params["description"], "Gym");
    assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
    assert_eq!(w.chosen.get_untracked(), Some(2));
    assert!(p.asked_for("series.list") > asked);
    assert!(p.o.says("Gym: added to “Join a gym”"));
    // The lit tab leads back from the form too.
    p.click("Add a payment");
    p.click("what if");
    assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
}

#[test]
fn a_write_in_flight_turns_the_xs_and_the_buttons_off() {
    let mut p = Shown::new(Panel::Scenarios);
    let w = p.w();
    p.click("A cheaper flat");
    w.saving.set(true);
    p.o.sync();
    // A click on a × does not arm it; "+ scenario" and "Cancel a payment"
    // do nothing.
    let x = p.x_of("Gym");
    p.o.click(x);
    assert_eq!(w.armed.get_untracked(), None);
    p.click("+ scenario");
    assert!(!w.naming.get_untracked());
    p.click("Cancel a payment");
    assert!(!w.cancelling.get_untracked());
    assert!(p.writes().is_empty());
}

// ---- over the fake core process ----

/// The window over the fake core process `program` on the scenarios, the
/// stand-in's scenarios and payments given by hand, for the fake answers
/// none.
fn over_the_fake(program: std::process::Command) -> Open {
    let mut o = Open::over_the_fake(program, Panel::Scenarios);
    given_by_hand(&mut o);
    o
}

fn given_by_hand(o: &mut Open) {
    let state = o.state;
    heard_all(state);
    state.loaded.update(|loaded| {
        loaded.scenarios = Some(scenarios_answer());
        loaded.currencies = Some(currencies_answer());
    });
    state.what_if.series.set(Some(series_answer()));
    o.sync();
}

#[test]
fn two_quick_presses_make_one_write() {
    // The fake core, whose answers come only when this thread lets them in.
    let scratch = scratch("scenarios-twice");
    let mut o = over_the_fake(fake_program(&scratch));
    let (state, w) = (o.state, o.state.what_if);
    let made = |s: &Scratch, method: &str| s.methods(|m| m == method).len();
    // Create, twice, before any answer.
    o.click_on("+ scenario");
    o.type_in("Move flat");
    let create = o.text("Create");
    o.click(create);
    assert!(w.saving.get_untracked());
    assert!(o.says("Creating…"));
    let creating = o.text("Creating…");
    o.click(creating);
    w.inputs.name.focus();
    o.key(NamedKey::Enter, NONE);
    heard_all(state);
    assert_eq!(made(&scratch, "scenario.create"), 1);
    // A payment to cancel, clicked twice.
    given_by_hand(&mut o);
    o.click_on("A cheaper flat");
    o.click_on("Cancel a payment");
    let top_up = o.text("Card top-up");
    o.click(top_up);
    o.click(top_up);
    heard_all(state);
    assert_eq!(made(&scratch, "series.create"), 1);
    // A × pressed twice, then twice again.
    given_by_hand(&mut o);
    let x = on_the_line_of(&mut o, "Gym", "×");
    o.click(x);
    let armed = on_the_line_of(&mut o, "Gym", "take out?");
    o.click(armed);
    o.click(armed);
    o.click(armed);
    heard_all(state);
    assert_eq!(made(&scratch, "scenario.remove_change"), 1);
}

#[test]
fn when_the_core_stops_mid_write_the_note_says_to_check() {
    // A core that holds a scenario's deletion unanswered, and ends at
    // `die`.
    let scratch = scratch("scenarios-stopped");
    let mut o = over_the_fake(holding(&scratch, "scenario.delete"));
    let (state, w) = (o.state, o.state.what_if);
    let x = on_the_line_of(&mut o, "Join a gym", "×");
    o.click(x);
    let armed = on_the_line_of(&mut o, "Join a gym", "delete?");
    o.click(armed);
    assert!(w.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !w.saving.get_untracked()
    });
    assert_eq!(
        w.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
    let note = o.text(Write::Change.stopped());
    assert_eq!(o.drawn_in(note), token(WARN_AMBER));
    // Nothing was taken for done: the scenario is still there, and chosen
    // or not as it was.
    assert!(o.says("Join a gym"));
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, on the
/// scenarios, as of 5/12/2026.
struct Booked {
    o: Open,
    book: Rc<RefCell<Book>>,
    _scratch: Scratch,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let scratch = scratch(name);
        let file = scratch.0.join("book.db");
        let mut book = Book::open(file.to_str().unwrap()).unwrap();
        seed(&mut book).unwrap();
        let book = Rc::new(RefCell::new(book));
        let answering = book.clone();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            install();
            let state = AppState::new(Some(named_book()), day(2026, 12, 5));
            state.attach(Core::local(state.core, move |method, params| {
                answering
                    .borrow_mut()
                    .call(method, params)
                    .map_err(|e| json!({ "code": e.code, "message": e.message }))
            }));
            state.follow_book();
            state.open(Panel::Scenarios);
            (state, root(state))
        });
        o.sync();
        Booked {
            o,
            book,
            _scratch: scratch,
        }
    }

    fn call(&self, method: &str, params: Value) -> Value {
        self.book.borrow_mut().call(method, params).unwrap()
    }

    fn id(&self, name: &str) -> i64 {
        self.call("account.balances", json!({ "as_of": "2026-12-05" }))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .and_then(|account| account["account_id"].as_i64())
            .unwrap_or_else(|| panic!("no account {name}"))
    }

    /// The descriptions of what the window's own projection counts, each
    /// once.
    fn projected(&self) -> Vec<String> {
        let projection = self.o.state.loaded.get_untracked().projection.unwrap();
        let mut said: Vec<String> = projection["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["description"].as_str().unwrap().to_owned())
            .collect();
        said.sort();
        said.dedup();
        said
    }

    /// The book's recurring payments, by their descriptions, each once.
    fn series(&self) -> Vec<String> {
        let mut said: Vec<String> = self
            .call("series.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["description"].as_str().unwrap().to_owned())
            .collect();
        said.sort();
        said.dedup();
        said
    }

    fn switch(&mut self, scenario: &str) {
        let (track, _) = switch_of(&mut self.o, scenario);
        self.o.click(track);
    }

    /// Arms the × on the line of `anchor` and presses it again.
    fn twice(&mut self, anchor: &str, armed: &str) {
        let x = on_the_line_of(&mut self.o, anchor, "×");
        self.o.click(x);
        let armed = on_the_line_of(&mut self.o, anchor, armed);
        self.o.click(armed);
    }
}

#[test]
fn over_a_book_each_change_counts_only_while_its_scenario_is_on_and_goes_as_it_is_taken_out() {
    let mut b = Booked::new("scenarios-book");
    let state = b.o.state;
    let (current, groceries) = (b.id("Current"), b.id("Groceries"));
    // The seeded scenario: the cheaper rent in the rent's place.
    assert!(b.o.says("A cheaper flat"));
    assert!(b.o.says("Cheaper rent, in place of Rent"));
    assert!(b.projected().contains(&"Rent".to_owned()));
    assert!(!b.projected().contains(&"Cheaper rent".to_owned()));

    // A payment added to it, by its "Add a payment": back here, it shows
    // under the scenario, which is chosen.
    b.o.click_on("A cheaper flat");
    b.o.click_on("Add a payment");
    let s = state.series;
    batch(|| {
        s.description.set("Bus pass".into());
        s.amount.set("45".into());
        s.day.set("3".into());
        s.from.set(Some(current));
        s.to.set(Some(groceries));
    });
    b.o.sync();
    s.inputs.description.focus();
    b.o.key(NamedKey::Enter, CTRL);
    assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
    assert!(b.o.says("Bus pass"));
    assert!(b.o.says("-45.00"));
    assert!(b.o.says("2 changes"));
    // Counted only while the scenario is on, and the rent cancelled only
    // then.
    assert!(!b.projected().contains(&"Bus pass".to_owned()));
    b.switch("A cheaper flat");
    let on = b.projected();
    assert!(on.contains(&"Bus pass".to_owned()), "{on:?}");
    assert!(on.contains(&"Cheaper rent".to_owned()));
    assert!(!on.contains(&"Rent".to_owned()));
    b.switch("A cheaper flat");
    assert!(!b.projected().contains(&"Bus pass".to_owned()));
    assert!(b.projected().contains(&"Rent".to_owned()));

    // A new scenario, in which the rent is cancelled outright.
    b.o.click_on("+ scenario");
    b.o.type_in("Live with family");
    b.o.key(NamedKey::Enter, NONE);
    assert!(b.o.says("Live with family"));
    assert!(b.o.says(EMPTY));
    b.o.click_on("Cancel a payment");
    b.o.click_on("Rent");
    assert!(b.series().contains(&"cancelled: Rent".to_owned()));
    assert!(!b.o.says(EMPTY));
    // Not offered to it again, and so not to be cancelled twice.
    b.o.click_on("Cancel a payment");
    assert!(b.o.says(NONE_TO_CANCEL));
    assert!(!b.o.says("Rent"));
    b.o.click_on("Close");
    b.switch("Live with family");
    assert!(!b.projected().contains(&"Rent".to_owned()));
    b.switch("Live with family");
    assert!(b.projected().contains(&"Rent".to_owned()));

    // One change taken out of the cheaper flat: the bus pass goes, and the
    // cheaper rent stays, and counts while the scenario is on.
    b.twice("Bus pass", "take out?");
    assert!(!b.series().contains(&"Bus pass".to_owned()));
    assert!(b.series().contains(&"Cheaper rent".to_owned()));
    assert!(!b.o.says("Bus pass"));
    b.switch("A cheaper flat");
    assert!(b.projected().contains(&"Cheaper rent".to_owned()));
    b.switch("A cheaper flat");

    // A scenario deleted while it is on: switched off, and its change gone
    // with it, so the rent counts again.
    b.switch("Live with family");
    assert!(!b.projected().contains(&"Rent".to_owned()));
    b.twice("Live with family", "delete?");
    assert!(!b.o.says("Live with family"));
    assert_eq!(state.scenarios_on.get_untracked(), [0_i64; 0]);
    assert!(!b.series().contains(&"cancelled: Rent".to_owned()));
    assert!(b.projected().contains(&"Rent".to_owned()));
    let names: Vec<Value> = b
        .call("scenario.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].clone())
        .collect();
    assert_eq!(names, [json!("A cheaper flat")]);
    assert_eq!(b.call("db.check", json!({}))["ok"], true);
}

/// Where the panel's parts are at the window's first size, at scales 1 and
/// 1.25, with a scenario chosen and the payments to cancel listed: nothing
/// past its box's right edge. The numbers are printed for whoever runs this
/// test with `--nocapture`.
#[test]
fn the_panel_fits_the_window_at_its_first_size() {
    for scale in [1.0, 1.25] {
        // The stand-in's book, kept as long as the window, and removed
        // after it.
        let dir = Rc::new(scratch("scenarios-fits"));
        let kept = dir.clone();
        let mut o = Open::built(scale, WIDTH, HEIGHT, move || {
            install();
            let lists = Lists {
                scenarios: Rc::new(RefCell::new(scenarios_answer())),
                series: Rc::new(RefCell::new(series_answer())),
            };
            let (state, _) = stand_in(lists, &kept);
            state.open(Panel::Scenarios);
            state.what_if.chosen.set(Some(1));
            state.what_if.cancelling.set(true);
            (state, root(state))
        });
        let px = |logical: f64| (logical * scale).round() as i32;
        let edge = px(f64::from(WIDTH)) - px(14.0);
        let foot = px(f64::from(HEIGHT)) - px(14.0);
        for (text, at) in o.texts() {
            assert!(at.x + at.width <= edge, "at {scale}: {text:?} at {at:?}");
        }
        let title = o.text("SCENARIOS");
        let last = o.text("Yen savings");
        println!(
            "scenarios at {scale}: title at {}, the last payment to cancel at {}..{}, the \
             window's foot at {foot}",
            title.y,
            last.y,
            last.y + last.height
        );
    }
}

/// A panel taller than the window scrolls: the wheel over it brings what
/// was under the window's foot into it.
#[test]
fn a_panel_taller_than_the_window_scrolls() {
    let many: Vec<Value> = (1..=20)
        .map(|id| {
            json!({ "id": id, "name": format!("Scenario {id}"), "note": null,
                    "series_count": 0, "supersedes_count": 0 })
        })
        .collect();
    let mut p = Shown::with(Panel::Scenarios, json!(many), json!([]));
    let foot = HEIGHT - 14;
    let last = p.o.text("Scenario 20");
    assert!(last.y > foot, "{last:?}");
    let first = p.o.text("Scenario 1");
    p.o.wheel(first, 20.0);
    let last = p.o.text("Scenario 20");
    assert!(last.y + last.height <= foot, "scrolled: {last:?}");
}
