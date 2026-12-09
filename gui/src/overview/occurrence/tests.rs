//! The occurrence editor: what it makes of an occurrence and of what is
//! typed (`model`), and the editor in a window with no GPU, over a
//! stand-in core that projects one of each kind of row and writes down what
//! it is asked, over the fake core process, and over a throwaway book
//! through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book, fake_program, holding};
use crate::frame::HEIGHT;
use crate::frame::tests::Open;
use crate::kit::focus::{give_the_keys, has_the_keys};
use crate::kit::messages::Tone;
use crate::model::Scales;
use crate::model::reply::{self, projection};
use crate::model::tests::scales as scales_of;
use crate::overview::tests::{boxes, call, chart_box, seeded};
use crate::overview::{CHART_LEAST_H, GAP};
use crate::state::tests::{Asked, heard_all};
use crate::today::iso;
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use anti_webui::core::tree::{NodeKind, with_doc};
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;

/// A leg of what the stand-in projects: the slot `on.0` of recurring
/// payment `series_id`, its money moving on `on.1`, in which `account` (its
/// id, name and currency) moves by `minor`.
fn leg(
    series_id: i64,
    description: &str,
    on: (&str, &str),
    account: (i64, &str, &str),
    minor: i64,
) -> Value {
    json!({ "kind": "series", "series_id": series_id, "occurrence_on": on.0, "value_on": on.1,
            "description": description, "account_id": account.0, "account": account.1,
            "currency": account.2, "amount_minor": minor, "chain_id": null, "chain_seq": null,
            "chain_len": null, "txn_id": null, "scenario_id": null, "amended": false })
}

const CURRENT: (i64, &str, &str) = (1, "Current", "GBP");
const SAVINGS: (i64, &str, &str) = (2, "Savings", "GBP");
const CARD: (i64, &str, &str) = (3, "Card", "GBP");
const GROCERIES: (i64, &str, &str) = (4, "Groceries", "GBP");
const RENT: (i64, &str, &str) = (5, "Rent", "GBP");
const YEN: (i64, &str, &str) = (7, "Yen", "JPY");
const YEN_POT: (i64, &str, &str) = (8, "Yen pot", "JPY");
const CARD_INTEREST: (i64, &str, &str) = (9, "Card interest", "GBP");

/// What the stand-in projects: a row of each kind, in date order.
fn projected() -> Value {
    let mut legs = vec![
        // Saturday's rent, paid on the Monday.
        leg(4, "Rent", ("2026-12-12", "2026-12-14"), CURRENT, -90_000),
        leg(4, "Rent", ("2026-12-12", "2026-12-14"), RENT, 90_000),
        // Yen, which have no places.
        leg(9, "Yen saver", ("2026-12-20", "2026-12-20"), YEN, -1_000),
        leg(9, "Yen saver", ("2026-12-20", "2026-12-20"), YEN_POT, 1_000),
        // A what-if's.
        leg(
            10,
            "Cheaper rent",
            ("2026-12-28", "2026-12-28"),
            CURRENT,
            -70_000,
        ),
        leg(
            10,
            "Cheaper rent",
            ("2026-12-28", "2026-12-28"),
            RENT,
            70_000,
        ),
    ];
    for what_if in &mut legs[4..] {
        what_if["scenario_id"] = json!(1);
    }
    // Two hops of a chain through Savings to the card, a fee on the way.
    for (seq, (from, into, minor)) in [(CURRENT, SAVINGS, 10_000), (SAVINGS, CARD, 9_950)]
        .into_iter()
        .enumerate()
    {
        for (account, minor) in [(from, -minor), (into, minor)] {
            let mut hop = leg(
                11 + seq as i64,
                "Card top-up",
                ("2026-12-15", "2026-12-15"),
                account,
                minor,
            );
            hop["chain_id"] = json!(11);
            hop["chain_seq"] = json!(seq);
            hop["chain_len"] = json!(2);
            legs.push(hop);
        }
    }
    // A payment in the book, dated ahead, and a card's interest.
    for (account, minor) in [(CURRENT, -4_500), (GROCERIES, 4_500)] {
        let mut paid = leg(
            0,
            "Weekly shop",
            ("2026-12-09", "2026-12-09"),
            account,
            minor,
        );
        paid["kind"] = json!("real");
        paid["txn_id"] = json!(31);
        legs.push(paid);
    }
    for (account, minor) in [(CARD, -1_234), (CARD_INTEREST, 1_234)] {
        let mut interest = leg(-3, "Interest", ("2026-12-31", "2026-12-31"), account, minor);
        interest["kind"] = json!("interest");
        legs.push(interest);
    }
    json!(legs)
}

/// UPCOMING's rows as the stand-in's window writes them, in their order.
const RECORDED_ROW: &str = "Weekly shop   Current → Groceries";
const RENT_ROW: &str = "Rent  (moved from 12/12/2026)   Current → Rent";
const CHAIN_ROW: &str = "Card top-up  ⛓ 2 hops   Current → Savings → Card";
const YEN_ROW: &str = "Yen saver   Yen → Yen pot";
const WHAT_IF_ROW: &str = "Cheaper rent   Current → Rent";
const INTEREST_ROW: &str = "Interest   Card → Card interest";

/// The occurrences the stand-in projects, read as the window reads them.
fn occurrences() -> Vec<Occurrence> {
    let answer = json!({ "occurrences": projected(), "balances": [], "as_of": "2026-12-05",
                         "horizon": "2027-12-05" });
    projection(&answer).unwrap().occurrences
}

/// The leg that speaks for the row of recurring payment `series_id`.
fn rep(series_id: i64) -> Occurrence {
    occurrences()
        .into_iter()
        .find(|o| o.series_id == series_id && o.amount_minor < 0)
        .unwrap()
}

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("JPY", 0)])
}

fn checked(date: &str, amount: &str, currency_digits: u32) -> Checked {
    check(
        &Typed {
            date: date.into(),
            amount: amount.into(),
        },
        Some(currency_digits),
    )
}

#[test]
fn the_editor_says_what_the_qml_said_with_its_dates_as_the_window_writes_them() {
    // OccurrenceEditor.qml:156-165, :191, :200, :219-221, :232.
    let rent = rep(4);
    assert_eq!(
        slot_line(&rent),
        "occurrence 12/12/2026 · one instance only"
    );
    assert_eq!(record_label(false, &rent), "Record as paid");
    assert_eq!(record_label(true, &rent), "Recording…");
    assert_eq!(skip_label(&rent), "Skip this one");
    let chain = rep(11);
    assert_eq!(chain.chain_len, Some(2));
    assert_eq!(
        slot_line(&chain),
        "occurrence 15/12/2026 · all 2 legs of this chain"
    );
    assert_eq!(record_label(false, &chain), "Record all 2 legs as paid");
    assert_eq!(skip_label(&chain), "Skip all 2 legs");
    assert!(what_if(&rep(10)) && !what_if(&rent));
    assert_eq!(
        WHAT_IF,
        "a what-if: it can be moved or skipped here, but not recorded as paid"
    );
    assert_eq!(
        CHAIN,
        "the amount change carries through every leg as a difference, so a fee stays a fee"
    );
    // The size, at the occurrence's own scale (:71-73).
    assert_eq!(prefill(&rent, &scales()), "900.00");
    assert_eq!(prefill(&rep(9), &scales()), "1000");
    // And what the snackbar says once it is done.
    assert_eq!(done(&rent, Act::Record), "Rent: recorded as paid");
    assert_eq!(
        done(&chain, Act::Record),
        "Card top-up: 2 legs recorded as paid"
    );
    assert_eq!(done(&rent, Act::Apply), "Rent of 12/12/2026: changed");
    assert_eq!(done(&rent, Act::Skip), "Rent of 12/12/2026: skipped");
    assert_eq!(
        done(&chain, Act::Skip),
        "Card top-up of 15/12/2026: all 2 legs skipped"
    );
    assert_eq!(
        done(&rent, Act::Reset),
        "Rent of 12/12/2026: back to its rule"
    );
}

#[test]
fn each_button_sends_what_the_qml_sent_with_the_slot_and_the_series_sign() {
    let rent = rep(4);
    let typed = checked("15/12/2026", "905", 2);
    // series.record: the slot, the day typed and the size with the series'
    // sign (:124-130).
    assert_eq!(
        request(&rent, Act::Record, &typed),
        Some((
            "series.record",
            json!({ "series_id": 4, "occurrence_on": "2026-12-12", "occurred_on": "2026-12-15",
                    "amount_minor": -90_500, "whole_chain": false })
        ))
    );
    // A chain's is recorded whole.
    let chain = rep(11);
    assert_eq!(
        request(&chain, Act::Record, &checked("15/12/2026", "100", 2))
            .unwrap()
            .1,
        json!({ "series_id": 11, "occurrence_on": "2026-12-15", "occurred_on": "2026-12-15",
                "amount_minor": -10_000, "whole_chain": true })
    );
    // Apply: moved to the day typed when it is not the slot's (:110-114).
    assert_eq!(
        request(&rent, Act::Apply, &typed),
        Some((
            "series.override",
            json!({ "series_id": 4, "occurrence_on": "2026-12-12", "action": "amend",
                    "moved_to": "2026-12-15", "amount_minor": -90_500 })
        ))
    );
    for slot_day in ["12/12/2026", "2026-12-12"] {
        assert_eq!(
            request(&rent, Act::Apply, &checked(slot_day, "900", 2))
                .unwrap()
                .1,
            json!({ "series_id": 4, "occurrence_on": "2026-12-12", "action": "amend",
                    "amount_minor": -90_000 }),
            "{slot_day}"
        );
    }
    // Skip and Reset name the slot alone (:102-109, :133-141).
    assert_eq!(
        request(&chain, Act::Skip, &typed),
        Some((
            "series.override",
            json!({ "series_id": 11, "occurrence_on": "2026-12-15", "action": "skip" })
        ))
    );
    assert_eq!(
        request(&rent, Act::Reset, &checked("", "", 2)),
        Some((
            "series.clear_override",
            json!({ "series_id": 4, "occurrence_on": "2026-12-12" })
        ))
    );
    // Money that arrives stays money that arrives, whatever is typed.
    let mut arriving = rent.clone();
    arriving.amount_minor = 250_000;
    assert_eq!(signed(&arriving, 1_000), 1_000);
    assert_eq!(signed(&rent, 1_000), -1_000);
    assert_eq!(
        request(&arriving, Act::Apply, &checked("12/12/2026", "-12", 2))
            .unwrap()
            .1["amount_minor"],
        json!(1_200)
    );
    // Zero may be sent (OccurrenceEditor.qml:78-95).
    assert_eq!(
        request(&rent, Act::Apply, &checked("12/12/2026", "0", 2))
            .unwrap()
            .1["amount_minor"],
        json!(0)
    );
}

#[test]
fn record_and_apply_need_an_amount_and_a_date_that_read_and_a_what_if_is_never_recorded() {
    let rent = rep(4);
    for (case, typed) in [
        ("no date", checked("", "900", 2)),
        ("no such day", checked("31/2/2026", "900", 2)),
        ("half a date", checked("12/12", "900", 2)),
        ("no amount", checked("12/12/2026", "", 2)),
        ("too many places", checked("12/12/2026", "1.005", 2)),
        ("a comma", checked("12/12/2026", "1,5", 2)),
        ("places in yen", checked("12/12/2026", "1.5", 0)),
    ] {
        assert_eq!(request(&rent, Act::Record, &typed), None, "{case}");
        assert_eq!(request(&rent, Act::Apply, &typed), None, "{case}");
        // Skip and Reset need neither.
        assert!(request(&rent, Act::Skip, &typed).is_some(), "{case}");
        assert!(request(&rent, Act::Reset, &typed).is_some(), "{case}");
    }
    let what_if = rep(10);
    let typed = checked("28/12/2026", "700", 2);
    assert_eq!(request(&what_if, Act::Record, &typed), None);
    assert!(request(&what_if, Act::Apply, &typed).is_some());
    // Before currency.list has said the occurrence's scale: read at 2
    // places, and sent by neither.
    let untold = check(
        &Typed {
            date: "12/12/2026".into(),
            amount: "900".into(),
        },
        None,
    );
    assert_eq!(untold.amount, Amount::Ready(90_000));
    assert_eq!(request(&rent, Act::Record, &untold), None);
    assert_eq!(request(&rent, Act::Apply, &untold), None);
    assert!(request(&rent, Act::Skip, &untold).is_some());
}

// ---- the editor in a window ----

/// A stand-in core that projects [`projected`], writes down what it is
/// asked, and does every change to a slot, or refuses each while
/// `refusing` says so; it refuses to project while `unprojected` says so.
fn stand_in(refusing: Rc<Cell<bool>>, unprojected: Rc<Cell<bool>>) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            "account.balances" => Ok(Value::Array(
                [CURRENT, SAVINGS, CARD, YEN]
                    .iter()
                    .map(|(id, name, currency)| {
                        let kind = if *id == CARD.0 { "liability" } else { "asset" };
                        json!({ "account_id": id, "name": name, "kind": kind,
                                "currency": currency, "balance_minor": 0 })
                    })
                    .collect(),
            )),
            "currency.list" => Ok(json!([
                { "code": "GBP", "minor_digits": 2, "name": "GBP", "accounts": 1,
                  "postings": 0, "is_display": true },
                { "code": "JPY", "minor_digits": 0, "name": "JPY", "accounts": 1,
                  "postings": 0, "is_display": false },
            ])),
            "forecast.project" if unprojected.get() => {
                Err(json!({ "code": "sql", "message": "disk I/O error" }))
            }
            "forecast.project" => Ok(json!({ "occurrences": projected(), "balances": [],
                                             "as_of": params["as_of"],
                                             "horizon": params["horizon"] })),
            "series.record" | "series.override" | "series.clear_override" if refusing.get() => {
                Err(json!({ "code": "bad_params",
                            "message": "that would take leg 2 of the chain below zero" }))
            }
            "series.record" => Ok(json!({ "txn_ids": [40] })),
            "series.override" | "series.clear_override" => Ok(json!({ "applied_to": [4] })),
            "account.create" => Ok(json!({ "id": 20 })),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

/// The window over the stand-in, on the overview.
struct Editor {
    o: Open,
    asked: Asked,
    refusing: Rc<Cell<bool>>,
    unprojected: Rc<Cell<bool>>,
}

impl Editor {
    fn new() -> Editor {
        Editor::high(HEIGHT)
    }

    /// The same in a window `height` logical pixels high.
    fn high(height: i32) -> Editor {
        let (refusing, unprojected) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
        let (refuses, unprojects) = (refusing.clone(), unprojected.clone());
        let (o, asked) = Open::over(height, move || stand_in(refuses, unprojects));
        Editor {
            o,
            asked,
            refusing,
            unprojected,
        }
    }

    fn e(&self) -> Editing {
        self.o.state.editing
    }

    /// The occurrence open, if one is.
    fn open(&self) -> Option<Occurrence> {
        untrack(|| self.e().occurrence())
    }

    /// The writes to a slot the stand-in was asked for.
    fn writes(&self) -> Vec<(String, Value)> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| method.starts_with("series."))
            .cloned()
            .collect()
    }

    /// Replaces what a field holds with `text`, typed, as after a Tab into
    /// it.
    fn retype(&mut self, input: NodeRef, text: Signal<String>, typed: &str) {
        give_the_keys(input, text);
        self.o.sync();
        self.o.type_in(typed);
    }
}

/// The text node that says exactly `line`, and what its row's pointer is.
fn pointer_over(line: &str) -> Option<CursorIcon> {
    with_doc(|d| {
        d.nodes
            .iter()
            .find(|(_, node)| {
                node.visible && matches!(&node.kind, NodeKind::Text(text) if text.text == line)
            })
            .and_then(|(_, node)| node.computed.cursor)
    })
}

#[test]
fn only_a_slot_not_in_the_book_opens_the_editor_and_only_its_row_shows_a_hand() {
    let mut ed = Editor::new();
    for row in [RENT_ROW, CHAIN_ROW, YEN_ROW, WHAT_IF_ROW] {
        assert!(ed.o.says(row), "{row}");
        assert_eq!(pointer_over(row), Some(CursorIcon::Pointer), "{row}");
    }
    // A payment in the book and a rule's leg keep the arrow, and open
    // nothing (shell.qml:281-288, :1071-1076).
    for row in [RECORDED_ROW, INTEREST_ROW] {
        assert!(ed.o.says(row), "{row}");
        assert_eq!(pointer_over(row), None, "{row}");
        ed.o.click_on(row);
        assert_eq!(ed.open(), None, "{row}");
    }
    assert!(!ed.o.says("Record as paid"));
    ed.o.click_on(RENT_ROW);
    assert_eq!(ed.open(), Some(rep(4)));
}

#[test]
fn a_click_opens_the_occurrence_with_its_day_and_size_and_a_click_on_another_shows_that_one() {
    let mut ed = Editor::new();
    let e = ed.e();
    ed.o.click_on(RENT_ROW);
    // Between the chart and UPCOMING, across the window.
    let description = ed.o.text("Rent");
    let upcoming = ed.o.text("UPCOMING");
    let balance = ed.o.text("BALANCE");
    assert!(balance.y < description.y && description.y < upcoming.y);
    assert!(ed.o.says("occurrence 12/12/2026 · one instance only"));
    // The day the money moves, and the size, at the occurrence's scale
    // (:67-76).
    assert_eq!(e.date.get_untracked(), "14/12/2026");
    assert_eq!(e.amount.get_untracked(), "900.00");
    assert!(ed.o.says("amount (GBP)"));
    for button in [
        "Record as paid",
        "Apply",
        "Skip this one",
        "Reset",
        "Edit rule…",
        "Close",
    ] {
        assert!(ed.o.says(button), "{button}");
    }
    assert!(!ed.o.says(WHAT_IF) && !ed.o.says(CHAIN));
    // What is typed stays while the same row is clicked again.
    ed.retype(e.inputs.amount, e.amount, "905");
    ed.o.click_on(RENT_ROW);
    assert_eq!(e.amount.get_untracked(), "905");
    // Another row shows its occurrence, afresh.
    ed.o.click_on(CHAIN_ROW);
    assert_eq!(ed.open(), Some(rep(11)));
    assert_eq!(e.amount.get_untracked(), "100.00");
    assert!(ed.o.says("Card top-up"));
    assert!(ed.o.says("occurrence 15/12/2026 · all 2 legs of this chain"));
    assert!(ed.o.says("Record all 2 legs as paid"));
    assert!(ed.o.says("Skip all 2 legs"));
    assert!(ed.o.says(CHAIN));
    // Yen at their scale.
    ed.o.click_on(YEN_ROW);
    assert_eq!(e.amount.get_untracked(), "1000");
    assert!(ed.o.says("amount (JPY)"));
    assert!(ed.writes().is_empty());
}

#[test]
fn record_as_paid_sends_the_slot_the_day_and_the_size_and_then_the_editor_closes() {
    let mut ed = Editor::new();
    let e = ed.e();
    ed.o.click_on(RENT_ROW);
    ed.retype(e.inputs.date, e.date, "15/12/2026");
    ed.retype(e.inputs.amount, e.amount, "905");
    ed.o.click_on("Record as paid");
    assert_eq!(
        ed.writes(),
        [(
            "series.record".to_owned(),
            json!({ "series_id": 4, "occurrence_on": "2026-12-12", "occurred_on": "2026-12-15",
                    "amount_minor": -90_500, "whole_chain": false })
        )]
    );
    assert_eq!(ed.open(), None);
    assert!(!ed.o.says("Record as paid"));
    assert!(ed.o.says("Rent: recorded as paid"));
    // The keys were in the amount: they are the window's now.
    ed.o.sync();
    assert!(has_the_keys(ed.o.state.keys));
}

#[test]
fn apply_moves_only_to_another_day_and_skip_and_reset_name_the_slot() {
    let mut ed = Editor::new();
    let e = ed.e();
    // The day the money moves already, which is not the slot's.
    ed.o.click_on(RENT_ROW);
    ed.o.click_on("Apply");
    // The slot's own day: no move (:111-112).
    ed.o.click_on(RENT_ROW);
    ed.retype(e.inputs.date, e.date, "2026-12-12");
    ed.o.click_on("Apply");
    ed.o.click_on(CHAIN_ROW);
    ed.o.click_on("Skip all 2 legs");
    ed.o.click_on(RENT_ROW);
    ed.o.click_on("Reset");
    assert_eq!(
        ed.writes(),
        [
            (
                "series.override".to_owned(),
                json!({ "series_id": 4, "occurrence_on": "2026-12-12", "action": "amend",
                        "moved_to": "2026-12-14", "amount_minor": -90_000 })
            ),
            (
                "series.override".to_owned(),
                json!({ "series_id": 4, "occurrence_on": "2026-12-12", "action": "amend",
                        "amount_minor": -90_000 })
            ),
            (
                "series.override".to_owned(),
                json!({ "series_id": 11, "occurrence_on": "2026-12-15", "action": "skip" })
            ),
            (
                "series.clear_override".to_owned(),
                json!({ "series_id": 4, "occurrence_on": "2026-12-12" })
            ),
        ]
    );
    // A date that is no date: Apply sends nothing, where the QML sent it.
    ed.o.click_on(RENT_ROW);
    ed.retype(e.inputs.date, e.date, "32/12/2026");
    ed.o.click_on("Apply");
    ed.o.click_on("Record as paid");
    assert_eq!(ed.writes().len(), 4);
    assert!(ed.open().is_some());
}

#[test]
fn a_what_if_can_be_moved_or_skipped_and_not_recorded() {
    let mut ed = Editor::new();
    ed.o.click_on(WHAT_IF_ROW);
    assert!(ed.o.says(WHAT_IF));
    assert!(!ed.o.says("Record as paid"));
    for button in ["Apply", "Skip this one", "Reset", "Edit rule…", "Close"] {
        assert!(ed.o.says(button), "{button}");
    }
    // The form's own way in sends nothing either.
    act(ed.o.state, Act::Record);
    assert!(ed.writes().is_empty());
    ed.o.click_on("Skip this one");
    assert_eq!(
        ed.writes(),
        [(
            "series.override".to_owned(),
            json!({ "series_id": 10, "occurrence_on": "2026-12-28", "action": "skip" })
        )]
    );
    // And a row of the book's own has its button back.
    ed.o.click_on(RENT_ROW);
    assert!(ed.o.says("Record as paid"));
}

#[test]
fn a_refusal_is_said_in_amber_in_the_editor_and_the_header_and_the_editor_stays() {
    let mut ed = Editor::new();
    let e = ed.e();
    ed.refusing.set(true);
    ed.o.click_on(CHAIN_ROW);
    ed.retype(e.inputs.amount, e.amount, "0.20");
    let revision = ed.o.state.core.revision.get_untracked();
    ed.o.click_on("Apply");
    let said = "that would take leg 2 of the chain below zero";
    assert_eq!(e.said.get_untracked(), Some(Said::error(said)));
    let shown: Vec<RectI> =
        ed.o.texts()
            .into_iter()
            .filter(|(text, _)| text == said)
            .map(|(_, at)| at)
            .collect();
    assert_eq!(shown.len(), 2, "in the editor and in the header: {shown:?}");
    for at in shown {
        assert_eq!(ed.o.drawn_in(at), color(WARN_AMBER).snapped());
    }
    assert_eq!(ed.open(), Some(rep(11)));
    assert_eq!(e.amount.get_untracked(), "0.20");
    assert_eq!(ed.o.state.core.revision.get_untracked(), revision);
    assert!(!e.saving.get_untracked());
    // Another occurrence: the line is of the one before, so it goes.
    ed.o.click_on(RENT_ROW);
    assert_eq!(e.said.get_untracked(), None);
}

#[test]
fn the_editor_closes_on_another_tab_and_is_closed_on_the_way_back() {
    let mut ed = Editor::new();
    ed.o.click_on(RENT_ROW);
    ed.retype(ed.e().inputs.amount, ed.e().amount, "905");
    ed.o.click_on("graph");
    assert_eq!(ed.open(), None);
    ed.o.click_on("overview");
    assert_eq!(ed.o.state.panel.get_untracked(), Panel::Overview);
    assert_eq!(ed.open(), None);
    assert!(!ed.o.says("Record as paid"));
    // And it opens afresh.
    ed.o.click_on(RENT_ROW);
    assert_eq!(ed.e().amount.get_untracked(), "900.00");
    // Any panel: the currencies, which light the overview's tab.
    ed.o.state.open(Panel::Currencies);
    ed.o.sync();
    assert_eq!(ed.open(), None);
}

#[test]
fn the_editor_closes_when_anything_else_writes_to_the_book() {
    // High enough for the new account form beside the editor without
    // scrolling it.
    let mut ed = Editor::high(900);
    ed.o.click_on(RENT_ROW);
    // The new account form, under ACCOUNTS, writes.
    ed.o.click_on("+ account");
    ed.o.type_in("Savings two");
    ed.o.click_on("Create");
    assert!(ed.o.says("Savings two: account created"));
    assert_eq!(ed.open(), None);
    assert!(!ed.o.says("Record as paid"));
    // And a write from anywhere.
    ed.o.click_on(CHAIN_ROW);
    ed.o.state
        .write("account.create", json!({ "name": "Elsewhere" }), |_| {});
    ed.o.sync();
    assert_eq!(ed.open(), None);
    assert!(ed.writes().is_empty());
}

#[test]
fn an_occurrence_held_from_before_the_books_last_write_is_never_sent() {
    let mut ed = Editor::new();
    let state = ed.o.state;
    ed.o.click_on(RENT_ROW);
    state.write("account.create", json!({ "name": "Elsewhere" }), |_| {});
    // Whatever closed it, nothing is sent for it now.
    for each in [Act::Record, Act::Apply, Act::Skip, Act::Reset] {
        act(state, each);
    }
    edit_rule(state);
    assert!(ed.writes().is_empty());
    assert_eq!(state.take_rule_to_open(), None);
    // Held as it would be had nothing closed it: the book was written to
    // since, so it closes and sends nothing.
    ed.o.click_on(RENT_ROW);
    let e = ed.e();
    e.held.update(|held| {
        if let Some(held) = held {
            held.revision -= 1;
        }
    });
    for each in [Act::Record, Act::Apply, Act::Skip, Act::Reset] {
        act(state, each);
    }
    assert!(ed.writes().is_empty());
    assert_eq!(ed.open(), None);
    e.held.set(Some(Held {
        occurrence: rep(4),
        revision: state.core.revision.get_untracked() - 1,
    }));
    edit_rule(state);
    assert_eq!(state.panel.get_untracked(), Panel::Overview);
    assert_eq!(state.take_rule_to_open(), None);
    assert_eq!(ed.open(), None);
}

#[test]
fn no_row_opens_the_editor_while_upcoming_is_of_the_book_before_its_last_write() {
    let mut ed = Editor::new();
    let state = ed.o.state;
    // A write is answered, and the projection asked again is refused:
    // UPCOMING still shows the rows of the book as it was, whose ids may be
    // another rule's since.
    ed.unprojected.set(true);
    state.write("account.create", json!({ "name": "Elsewhere" }), |_| {});
    ed.o.sync();
    assert!(ed.o.says(RENT_ROW));
    assert_eq!(
        pointer_over(RENT_ROW),
        None,
        "the arrow, over a row of before"
    );
    ed.o.click_on(RENT_ROW);
    open(state, rep(11));
    assert_eq!(ed.open(), None);
    // Once it is answered again, the rows are the book's, and open it.
    ed.unprojected.set(false);
    state.refresh();
    ed.o.sync();
    assert_eq!(pointer_over(RENT_ROW), Some(CursorIcon::Pointer));
    ed.o.click_on(RENT_ROW);
    assert_eq!(ed.open(), Some(rep(4)));
    assert!(ed.writes().is_empty());
}

#[test]
fn edit_rule_opens_the_rules_panel_with_the_rule_and_its_slot_held() {
    let mut ed = Editor::new();
    let state = ed.o.state;
    ed.o.click_on(CHAIN_ROW);
    ed.o.click_on("Edit rule…");
    assert_eq!(state.panel.get_untracked(), Panel::Rules);
    assert_eq!(ed.open(), None);
    // The rules took it as they showed, and hold it until the book has
    // answered what its rules are, which this one's stand-in never does
    // in words the rules read.
    let revision = state.core.revision.get_untracked();
    assert_eq!(
        state.rules.pending.get_untracked(),
        Some(RuleAsked {
            series_id: 11,
            occurrence_on: day(2026, 12, 15),
            revision,
        })
    );
    // Given once: the rules shown again later open no rule asked for
    // before.
    assert_eq!(state.take_rule_to_open(), None);
    // Asked again, and the book written to before the rules have it
    // answered: its id may be another rule's, so it is let go.
    ed.o.click_on("overview");
    assert_eq!(state.rules.pending.get_untracked(), None);
    ed.o.click_on(CHAIN_ROW);
    ed.o.click_on("Edit rule…");
    assert!(state.rules.pending.get_untracked().is_some());
    state.write("account.create", json!({ "name": "Elsewhere" }), |_| {});
    ed.o.sync();
    assert_eq!(state.rules.pending.get_untracked(), None);
    assert_eq!(state.asked_rule.get_untracked(), None);
}

#[test]
fn close_closes_it_and_gives_the_keys_back_to_the_window() {
    let mut ed = Editor::new();
    ed.o.click_on(RENT_ROW);
    ed.e().inputs.amount.focus();
    ed.o.sync();
    assert!(has_the_keys(ed.e().inputs.amount));
    ed.o.click_on("Close");
    assert_eq!(ed.open(), None);
    ed.o.sync();
    assert!(has_the_keys(ed.o.state.keys));
    assert!(ed.writes().is_empty());
}

// ---- over the fake core process ----

/// The window over the fake core, on the overview, once the core has
/// answered the first requests, with pounds' scale.
fn over_the_fake(program: std::process::Command) -> Open {
    let mut o = Open::over_the_fake(program, Panel::Overview);
    let state = o.state;
    // The fake knows no currencies: pounds are given by hand, as
    // currency.list answers them, or no amount would be sent.
    state.loaded.update(|loaded| {
        loaded.currencies = Some(json!([{ "code": "GBP", "minor_digits": 2, "name": "GBP",
                                          "accounts": 1, "postings": 0, "is_display": true }]));
    });
    o.sync();
    o
}

/// What the fake core was asked, of the writes to a slot.
fn sent(scratch: &Scratch) -> Vec<String> {
    scratch.methods(|method| method.starts_with("series."))
}

#[test]
fn two_quick_presses_make_one_write_and_no_row_opens_while_it_waits() {
    let scratch = Scratch::new("occurrence-twice");
    let mut o = over_the_fake(fake_program(&scratch));
    let state = o.state;
    let e = state.editing;
    // The fake projects nothing: the occurrence is opened as a click would.
    open(state, rep(4));
    o.sync();
    o.click_on("Record as paid");
    assert!(e.saving.get_untracked());
    assert!(o.says("Recording…"));
    let button = o.text("Recording…");
    o.click(button);
    act(state, Act::Record);
    act(state, Act::Skip);
    // No other occurrence opens while it waits.
    open(state, rep(11));
    assert_eq!(untrack(|| e.occurrence()), Some(rep(4)));
    heard_all(state);
    assert!(!e.saving.get_untracked());
    assert_eq!(sent(&scratch), ["series.record"]);
    assert_eq!(untrack(|| e.occurrence()), None, "closed by its own write");
}

#[test]
fn when_the_core_stops_mid_write_the_editor_stays_and_says_to_check() {
    // A core that holds every write to a slot, and ends at `die`.
    let scratch = Scratch::new("occurrence-stopped");
    let mut o = over_the_fake(holding(&scratch, "series.*"));
    let state = o.state;
    let e = state.editing;
    open(state, rep(4));
    o.sync();
    o.click_on("Skip this one");
    assert!(e.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !e.saving.get_untracked()
    });
    assert_eq!(
        e.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
    o.sync();
    assert!(o.says(Write::Change.stopped()));
    assert_eq!(untrack(|| e.occurrence()), Some(rep(4)));
}

// ---- over a book ----

/// The topmost row of UPCOMING that says `line`: the seeded book's rent is
/// one each month.
fn first_row(o: &mut Open, line: &str) -> RectI {
    o.texts()
        .into_iter()
        .filter(|(text, _)| text == line)
        .map(|(_, at)| at)
        .min_by_key(|at| at.y)
        .unwrap_or_else(|| panic!("no row says {line:?}"))
}

/// The slots the window's projection holds of the recurring payment
/// `description`, each with the day its money moves, its first leg's
/// amount and whether it was changed.
fn slots(o: &Open, description: &str) -> Vec<(String, String, i64, bool)> {
    let projection = o
        .state
        .loaded
        .with_untracked(|loaded| reply::projection(loaded.projection.as_ref().unwrap()).unwrap());
    let mut found: Vec<(String, String, i64, bool)> = projection
        .occurrences
        .iter()
        .filter(|o| o.kind == "series" && o.description == description && o.amount_minor < 0)
        .map(|o| {
            (
                iso(o.occurrence_on),
                iso(o.value_on),
                o.amount_minor,
                o.amended,
            )
        })
        .collect();
    found.dedup();
    found
}

const SEEDED_RENT: &str = "Rent   Current → Rent";

#[test]
fn record_as_paid_claims_the_slot_so_it_leaves_upcoming_and_the_payment_is_in_the_book() {
    let mut s = seeded("occurrence-book-record", 1.0);
    s.o.sync();
    assert_eq!(
        slots(&s.o, "Rent")[0],
        (
            "2027-01-01".to_owned(),
            "2027-01-01".to_owned(),
            -90_000,
            false
        )
    );
    let row = first_row(&mut s.o, SEEDED_RENT);
    s.o.click(row);
    s.o.sync();
    assert_eq!(
        untrack(|| s.o.state.editing.occurrence())
            .unwrap()
            .occurrence_on,
        day(2027, 1, 1)
    );
    s.o.click_on("Record as paid");
    assert!(s.o.says("Rent: recorded as paid"));
    // The slot is claimed: the projection goes on from February, and the
    // payment is the book's, dated as the field said, for the rent.
    assert_eq!(slots(&s.o, "Rent")[0].0, "2027-02-01");
    let paid: Vec<Value> = call(&s.o, "txn.list", json!({ "limit": 1000 }))
        .as_array()
        .unwrap()
        .iter()
        .filter(|txn| txn["description"] == "Rent" && txn["occurred_on"] == "2027-01-01")
        .cloned()
        .collect();
    assert_eq!(paid.len(), 1, "{paid:?}");
    let txn = call(&s.o, "txn.get", json!({ "id": paid[0]["id"] }));
    let moved: Vec<(&str, i64)> = txn["postings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|leg| {
            (
                leg["account"].as_str().unwrap(),
                leg["amount_minor"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(moved, [("Current", -90_000), ("Rent", 90_000)], "{txn}");
}

#[test]
fn apply_moves_the_day_and_changes_the_amount_and_reset_puts_them_back() {
    let mut s = seeded("occurrence-book-apply", 1.0);
    s.o.sync();
    let e = s.o.state.editing;
    let row = first_row(&mut s.o, SEEDED_RENT);
    s.o.click(row);
    s.o.sync();
    give_the_keys(e.inputs.date, e.date);
    s.o.sync();
    s.o.type_in("4/1/2027");
    give_the_keys(e.inputs.amount, e.amount);
    s.o.sync();
    s.o.type_in("950");
    s.o.click_on("Apply");
    assert_eq!(untrack(|| e.occurrence()), None);
    assert_eq!(
        slots(&s.o, "Rent")[0],
        (
            "2027-01-01".to_owned(),
            "2027-01-04".to_owned(),
            -95_000,
            true
        )
    );
    // The row says where it was moved from; Reset puts it back.
    let moved = "Rent  (moved from 1/1/2027)   Current → Rent";
    s.o.sync();
    s.o.click_on(moved);
    assert_eq!(s.o.state.editing.date.get_untracked(), "4/1/2027");
    assert_eq!(s.o.state.editing.amount.get_untracked(), "950.00");
    s.o.click_on("Reset");
    assert_eq!(
        slots(&s.o, "Rent")[0],
        (
            "2027-01-01".to_owned(),
            "2027-01-01".to_owned(),
            -90_000,
            false
        )
    );
}

#[test]
fn skip_takes_the_occurrence_out_of_what_is_coming() {
    let mut s = seeded("occurrence-book-skip", 1.0);
    s.o.sync();
    let row = first_row(&mut s.o, SEEDED_RENT);
    s.o.click(row);
    s.o.sync();
    s.o.click_on("Skip this one");
    assert!(s.o.says("Rent of 1/1/2027: skipped"));
    let left = slots(&s.o, "Rent");
    assert_eq!(left[0].0, "2027-02-01");
    assert!(left.iter().all(|slot| slot.0 != "2027-01-01"));
}

/// The chain the pictures of a chain's occurrence are drawn over: from
/// Current through Savings to the card each month from 15/12/2026, a fee of
/// 0.50 on the way (`shot::card_top_up`).
fn a_chain(o: &Open) {
    crate::shot::card_top_up(o.state).unwrap();
}

#[test]
fn a_chains_occurrence_is_recorded_whole_and_its_legs_linked() {
    let mut s = seeded("occurrence-book-chain", 1.0);
    a_chain(&s.o);
    s.o.sync();
    let row = "Card top-up  ⛓ 2 hops   Current → Savings → Card";
    let at = first_row(&mut s.o, row);
    s.o.click(at);
    s.o.sync();
    assert!(s.o.says("Record all 2 legs as paid"));
    // A change that would take the second leg below zero is refused, and
    // said.
    let e = s.o.state.editing;
    give_the_keys(e.inputs.amount, e.amount);
    s.o.sync();
    s.o.type_in("0.20");
    s.o.click_on("Apply");
    let said = e.said.get_untracked().unwrap();
    assert_eq!(said.tone, Tone::Error);
    assert_eq!(said.text, "that would take leg 2 of the chain below zero");
    assert!(untrack(|| e.occurrence()).is_some());
    // Recorded as it is.
    give_the_keys(e.inputs.amount, e.amount);
    s.o.sync();
    s.o.type_in("100");
    s.o.click_on("Record all 2 legs as paid");
    let paid: Vec<Value> = call(&s.o, "txn.list", json!({ "limit": 1000 }))
        .as_array()
        .unwrap()
        .iter()
        .filter(|txn| txn["description"] == "Card top-up")
        .cloned()
        .collect();
    assert_eq!(paid.len(), 2, "{paid:?}");
    assert!(paid.iter().all(|txn| txn["occurred_on"] == "2026-12-15"));
    let chain = call(&s.o, "link.chain", json!({ "txn_id": paid[0]["id"] }));
    assert_eq!(chain["edges"].as_array().unwrap().len(), 1, "{chain}");
    assert!(s.o.says("Card top-up: 2 legs recorded as paid"));
}

/// The chart's box, UPCOMING's and the editor's, in physical pixels, as
/// laid out now, and UPCOMING's rows that show.
struct Laid {
    chart: RectI,
    balance: RectI,
    card: Option<RectI>,
    upcoming: RectI,
    rows: usize,
}

fn laid(o: &mut Open) -> Laid {
    o.sync();
    let scene = o.settled();
    let found = boxes(&scene);
    assert_eq!(found.len(), 3, "{found:?}");
    let upcoming = found[2];
    let rows = o
        .texts()
        .into_iter()
        .filter(|(text, at)| {
            text.contains(" → ")
                && at.y >= upcoming.y
                && at.y + at.height <= upcoming.y + upcoming.height
        })
        .count();
    Laid {
        chart: chart_box(o),
        balance: found[1],
        card: o
            .state
            .editing
            .inputs
            .card
            .rect()
            .filter(|_| untrack(|| o.state.editing.is_open())),
        upcoming,
        rows,
    }
}

#[test]
fn while_the_editor_is_open_the_chart_keeps_its_least_height_and_upcoming_gives_way() {
    // Sophie's pick, 7/12/2026: lines about 60 high at least, at the
    // window's first size, with the editor's refusal said in it and in the
    // header, for a plain series and for a chain.
    for scale in [1.0, 1.25] {
        let px = |logical: f32| (f64::from(logical) * scale).round() as i32;
        for chain in [false, true] {
            let at = format!("at {scale}, {}", if chain { "a chain" } else { "the rent" });
            let mut s = seeded(&format!("occurrence-least-{scale}-{chain}"), scale);
            if chain {
                a_chain(&s.o);
            }
            let closed = laid(&mut s.o);
            assert!(
                (closed.upcoming.height - px(crate::overview::UPCOMING_H)).abs() <= 1,
                "{at}"
            );
            let row = if chain {
                "Card top-up  ⛓ 2 hops   Current → Savings → Card"
            } else {
                SEEDED_RENT
            };
            let row = first_row(&mut s.o, row);
            s.o.click(row);
            let opened = laid(&mut s.o);
            assert!(opened.card.is_some(), "{at}");
            // Refused: said in the card, and in the header, a line more.
            let e = s.o.state.editing;
            if chain {
                give_the_keys(e.inputs.amount, e.amount);
                s.o.sync();
                s.o.type_in("0.20");
                s.o.click_on("Apply");
            } else {
                let rent = untrack(|| e.occurrence()).unwrap();
                call(
                    &s.o,
                    "series.record",
                    json!({ "series_id": rent.series_id, "occurrence_on": iso(rent.occurrence_on) }),
                );
                s.o.click_on("Record as paid");
            }
            let said = e.said.get_untracked().expect("refused");
            assert_eq!(said.tone, Tone::Error, "{at}");
            assert_eq!(s.o.state.core.error.get_untracked(), said.text, "{at}");
            let refused = laid(&mut s.o);
            for (when, laid) in [("open", &opened), ("refused", &refused)] {
                let at = format!("{at}, {when}");
                let card = laid.card.expect("open");
                // The chart at its least height, or higher.
                assert!(
                    laid.chart.height >= px(CHART_LEAST_H) - 1,
                    "{at}: {:?}",
                    laid.chart
                );
                // BALANCE, the card and UPCOMING one under the other, GAP
                // apart, UPCOMING to the window's foot, none over another.
                let near = |a: i32, b: i32| (a - b).abs() <= 1;
                assert!(
                    near(card.y, laid.balance.y + laid.balance.height + px(GAP)),
                    "{at}: {card:?}"
                );
                assert!(
                    near(laid.upcoming.y, card.y + card.height + px(GAP)),
                    "{at}: {card:?}"
                );
                assert!(
                    near(
                        laid.upcoming.y + laid.upcoming.height,
                        px(crate::frame::HEIGHT as f32 - 14.0)
                    ),
                    "{at}: {:?}",
                    laid.upcoming
                );
                // UPCOMING gives way: shorter, but its name and a row show.
                assert!(laid.upcoming.height <= closed.upcoming.height, "{at}");
                assert!(laid.rows >= 1, "{at}: {} rows", laid.rows);
            }
            assert!(refused.upcoming.height < closed.upcoming.height, "{at}");
            assert!(
                refused.rows < closed.rows,
                "{at}: {} of {}",
                refused.rows,
                closed.rows
            );
            // Closed, and the header's line cleared by the next answer, all
            // is as it was.
            s.o.click_on("Close");
            s.o.state.request("account.list", json!({}), |_| {});
            assert_eq!(s.o.state.core.error.get_untracked(), "", "{at}");
            let again = laid(&mut s.o);
            assert_eq!(again.chart, closed.chart, "{at}");
            assert_eq!(again.upcoming, closed.upcoming, "{at}");
        }
    }
}
