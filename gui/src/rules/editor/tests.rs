//! The rules' editor: what it makes of a rule and of what is typed
//! (`model`), what it says a change does over what a throwaway book
//! answers through `minka_ledger::Book` (`impact`), and the editor itself
//! in a window with no GPU over such a book, which writes down what it is
//! asked, and over the fake core process.

use super::impact::*;
use super::model::*;
use super::{PREVIEW, dry_ran, load as load_form};
use crate::core::Core;
use crate::core::tests::{
    Scratch, book as named_book, fake_program, holding, quoted, scratch, scripted,
};
use crate::frame::tests::{NONE, Open, Throwaway, token};
use crate::frame::{WIDTH, root};
use crate::kit::buttons::SAVING;
use crate::kit::messages::{Said, Write};
use crate::model::reply::{self, REVISE, Revised, Revision, Rule, UNDO, Undo};
use crate::model::rule::{Ends, Preset, Weekday, Weekend, YEARLY_LEAP_DAY, slots};
use crate::model::tests::scales as scales_of;
use crate::rules::model::EDIT;
use crate::rules::open_editor;
use crate::rules::tests::{Booked, booked, read, review_of, rule, scales, today};
use crate::state::tests::{answered, heard_all};
use crate::state::{AppState, Panel};
use crate::manager::tests::filled_under;
use crate::theme::{GROUND, LINE, RED, WARN_AMBER, install};
use crate::today::iso;
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::prelude::*;
use chrono::NaiveDate;
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How high the window is in the tests that press the editor's buttons,
/// so that the whole form shows without scrolling.
const HIGH: i32 = 2000;

/// The editor as it opens on `rule`, as of 5/12/2026.
fn opened(rule: &Rule) -> Typed {
    load(rule, None, today(), &scales())
}

/// What the editor would ask for `typed`.
fn asked(rule: &Rule, typed: &Typed) -> Value {
    check(rule, typed, today(), &scales())
        .params
        .expect("the form is complete")
}

/// `params`, asked as a dry run.
fn dry_run(params: &Value) -> Value {
    let mut asked = params.clone();
    asked["dry_run"] = json!(true);
    asked
}

/// What `t` answers to `params` as a dry run.
fn answer(t: &Throwaway, params: &Value) -> Value {
    t.book
        .borrow_mut()
        .call(REVISE, dry_run(params))
        .unwrap_or_else(|e| panic!("{}: {}", e.code, e.message))
}

/// The same, read.
fn dry(t: &Throwaway, params: &Value) -> Revision {
    reply::revision(&answer(t, params)).unwrap()
}

/// The account named `name`'s id in `t`.
fn account(t: &Throwaway, name: &str) -> i64 {
    t.call("account.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["name"] == name)
        .unwrap_or_else(|| panic!("no account {name}"))["id"]
        .as_i64()
        .unwrap()
}

/// The salary with a payment skipped on 5/2/2027 and one moved from
/// 5/3/2027 to 8/3/2027 at 2,500.00, which a new day drops and a new amount
/// reprices.
fn adjusted_salary(t: &Throwaway) -> Rule {
    let id = rule(&read(t), "Salary").current.ids[0];
    t.call(
        "series.override",
        json!({ "series_id": id, "occurrence_on": "2027-02-05", "action": "skip" }),
    );
    t.call(
        "series.override",
        json!({ "series_id": id, "occurrence_on": "2027-03-05", "action": "amend",
                "moved_to": "2027-03-08", "amount_minor": 250_000 }),
    );
    rule(&read(t), "Salary").clone()
}

// ---- what the editor makes of a rule and of what is typed ----

#[test]
fn the_editor_opens_on_the_rules_current_terms() {
    // :145-189.
    let (t, _) = booked("editor-load");
    let review = read(&t);
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let picked = |account| Picked {
        account: Some(account),
        untaken: false,
    };
    // A rule changed before, so a change from a date, from the first date
    // of its current terms.
    let phone = rule(&review, "Phone");
    assert_eq!(
        opened(phone),
        Typed {
            mode: Mode::From,
            from: "20/3/2027".into(),
            description: "Phone".into(),
            route: vec![picked(current), picked(groceries)],
            amounts: vec!["30.00".into()],
            preset: Preset::MonthlyDay,
            day: "20".into(),
            weekday: Weekday::Mon,
            custom: "FREQ=MONTHLY;BYMONTHDAY=20".into(),
            weekend: Weekend::Leave,
            start: "20/3/2027".into(),
            ends: Ends::Never,
            end_on: String::new(),
            follow: true,
        }
    );
    // Opened from a payment of its current terms, from that payment; from
    // one of the terms before, from the first of the current ones.
    let from = |on| load(phone, Some(on), today(), &scales()).from;
    assert_eq!(from(day(2027, 4, 20)), "20/4/2027");
    assert_eq!(from(day(2027, 1, 20)), "20/3/2027");
    // An ended rule is changed whole, its end on a date.
    let gym = opened(rule(&review, "Gym"));
    assert_eq!(
        (gym.mode, gym.ends, gym.end_on.as_str()),
        (Mode::Whole, Ends::OnDate, "5/10/2026")
    );
    // A rule with nothing behind it yet is changed whole; a chain has a
    // place for each stop and an amount for each hop.
    let top_up = opened(rule(&review, "Card top-up"));
    assert_eq!(top_up.mode, Mode::Whole);
    assert_eq!((top_up.route.len(), top_up.amounts), (3, vec!["100.00".into(), "99.50".into()]));
    // The salary's weekends move earlier.
    assert_eq!(opened(rule(&review, "Salary")).weekend, Weekend::Earlier);
}

#[test]
fn what_is_asked_is_what_the_form_shows_and_nothing_until_it_is_complete() {
    // :296-325.
    let (t, _) = booked("editor-params");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let id = phone.current.ids[0];
    let mut typed = opened(phone);
    typed.mode = Mode::Whole;
    typed.description = " Mobile ".into();
    assert_eq!(
        asked(phone, &typed),
        json!({ "id": id, "as_of": "2026-12-05", "mode": "whole", "description": "Mobile",
                "rrule": "FREQ=MONTHLY;BYMONTHDAY=20", "weekend_rule": "none",
                "until_on": null, "amends": "follow",
                "route": [current, groceries], "amounts": [3_000] })
    );
    // From a date, with a new amount, an end and the adjustments kept.
    typed.mode = Mode::From;
    typed.from = "2027-05-20".into();
    typed.amounts = vec!["35".into()];
    typed.ends = Ends::OnDate;
    typed.end_on = "31/12/2027".into();
    typed.follow = false;
    assert_eq!(
        asked(phone, &typed),
        json!({ "id": id, "as_of": "2026-12-05", "mode": "from", "description": "Mobile",
                "rrule": "FREQ=MONTHLY;BYMONTHDAY=20", "weekend_rule": "none",
                "until_on": "2027-12-31", "amends": "keep", "from_on": "2027-05-20",
                "route": [current, groceries], "amounts": [3_500] })
    );
    // Nothing is asked while anything is missing or wrong.
    let none = |change: &dyn Fn(&mut Typed)| {
        let mut wrong = typed.clone();
        change(&mut wrong);
        check(phone, &wrong, today(), &scales()).params
    };
    assert_eq!(none(&|t| t.description = "  ".into()), None);
    assert_eq!(none(&|t| t.from = "31/2/2027".into()), None);
    assert_eq!(none(&|t| t.end_on = "soon".into()), None);
    assert_eq!(none(&|t| t.amounts[0] = "3x".into()), None);
    assert_eq!(none(&|t| t.route[1].untaken = true), None);
    assert_eq!(none(&|t| t.route[1].account = None), None);
    assert_eq!(none(&|t| t.route[1] = t.route[0]), None);
    assert_eq!(none(&|t| t.day = "32".into()), None);
    let wrong_day = {
        let mut wrong = typed.clone();
        wrong.day = "32".into();
        check(phone, &wrong, today(), &scales())
    };
    assert_eq!(
        (wrong_day.rrule.as_str(), wrong_day.day_refusal),
        ("", Some(crate::kit::schedule::NOT_A_DAY))
    );
    // Nor while the rule's box says the core refused the rule.
    let checked = check(phone, &typed, today(), &scales());
    let refused: Previewed = Err("bad rule".into());
    assert_eq!(sendable(&checked, Some(&refused)), None);
    let none_yet: Previewed = Ok(Vec::new());
    assert_eq!(sendable(&checked, Some(&none_yet)), checked.params);
    assert_eq!(sendable(&checked, None), checked.params);
    // An amount is read at a scale told: before currency.list has told the
    // yen's, "1500" is not sent at all, where the 2 of a scale not told
    // would send 150000.
    let mut yen = phone.clone();
    yen.currency = Some("JPY".into());
    let mut in_yen = typed.clone();
    in_yen.amounts = vec!["1500".into()];
    assert_eq!(check(&yen, &in_yen, today(), &scales()).params, None);
    let told = scales_of(&[("GBP", 2), ("JPY", 0)]);
    assert_eq!(
        check(&yen, &in_yen, today(), &told)
            .params
            .map(|p| p["amounts"].clone()),
        Some(json!([1_500]))
    );
    // A new day is the preset's rule; the day the rule has is its own text.
    let mut moved = typed.clone();
    moved.day = "6".into();
    assert_eq!(asked(phone, &moved)["rrule"], "FREQ=MONTHLY;BYMONTHDAY=6");
    // A rule with legs of its own sends no route and no amounts, and its
    // whole rule's start when it may move.
    let (current, groceries, savings) = (current, groceries, account(&t, "Savings"));
    t.call(
        "series.create",
        json!({
            "description": "Split bill", "rrule": "FREQ=MONTHLY;BYMONTHDAY=10",
            "dtstart": "2026-12-10",
            "postings": [
                { "account_id": current, "amount_minor": -6_000, "role": "primary" },
                { "account_id": groceries, "amount_minor": 4_000, "role": "balancing" },
                { "account_id": savings, "amount_minor": 2_000, "role": "other" },
            ],
        }),
    );
    let review = read(&t);
    let bill = rule(&review, "Split bill");
    let mut typed = opened(bill);
    assert!(!bill.two_leg && bill.editable.start);
    assert_eq!(
        legs_line(bill, &scales()),
        "Current −60.00 (primary),  Groceries +40.00 (balancing),  Savings +20.00 (other)"
    );
    typed.description = "Split bills".into();
    assert_eq!(
        asked(bill, &typed),
        json!({ "id": bill.current.ids[0], "as_of": "2026-12-05", "mode": "whole",
                "description": "Split bills", "rrule": "FREQ=MONTHLY;BYMONTHDAY=10",
                "weekend_rule": "none", "until_on": null, "amends": "follow",
                "dtstart": "2026-12-10" })
    );
    typed.start = String::new();
    assert_eq!(check(bill, &typed, today(), &scales()).params, None);
}

// ---- what a change does, as the core says ----

#[test]
fn the_impact_of_a_correction_and_of_nothing() {
    // RuleImpact.qml:53-197, :324-358; RuleEditor.qml:402-431, :891-895.
    let (t, _) = booked("editor-correction");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let s = scales();
    let mut typed = opened(phone);
    typed.mode = Mode::Whole;
    // Nothing changes.
    let params = asked(phone, &typed);
    let same = dry(&t, &params);
    assert_eq!(same.mode, Revised::Unchanged);
    assert_eq!(mode_line(&same, phone, today(), Mode::Whole), "Nothing changes");
    assert!(change_lines(&same, phone, &s).is_empty() && impact_rows(&same, phone, &s).is_empty());
    assert_eq!(seam_line(&same, phone, &s), None);
    assert_eq!(save_label(false, false, Some(&same)), NOTHING_TO_SAVE);
    let checked = Dry {
        params: params.clone(),
        revision: same,
    };
    assert!(!can_save(Some(&params), Some(&checked), false, false));
    // A new name, corrected in place.
    typed.description = "Mobile".into();
    let renamed = dry(&t, &asked(phone, &typed));
    assert_eq!(
        mode_line(&renamed, phone, today(), Mode::Whole),
        "Corrects the terms from 20/3/2027 in place — payments before then keep the earlier terms"
    );
    assert_eq!(change_lines(&renamed, phone, &s), ["name: Phone → Mobile"]);
    assert_eq!(
        seam_line(&renamed, phone, &s).as_deref(),
        Some(
            "around the change:  20/11/2026 ✓ recorded   ·   20/12/2026  25.00 +30 d   ·   \
             20/2/2027  28.00 +62 d   ·   20/3/2027  30.00 +28 d   ·   20/4/2027  30.00 +31 d"
        )
    );
    assert!(!needs_arm(&renamed, true));
    assert_eq!(save_label(false, false, Some(&renamed)), "Save");
    assert_eq!(note_from(&renamed), "Mobile: corrected (description)");
    // A new amount reprices what is ahead.
    typed.description = "Phone".into();
    typed.amounts[0] = "32".into();
    let repriced = dry(&t, &asked(phone, &typed));
    assert_eq!(change_lines(&repriced, phone, &s), ["amount: 30.00 → 32.00"]);
    let rows = impact_rows(&repriced, phone, &s);
    assert_eq!(rows.len(), 9);
    assert_eq!(rows[0], (Sign::Changed, "~ 20/3/2027  30.00 → 32.00".into()));
    assert_eq!(note_from(&repriced), "Phone: corrected (amounts)");
    // Nothing in the way of it.
    for line in [
        refusal_line(&repriced),
        recorded_line(&repriced),
        dropped_line(&repriced),
        due_line(&repriced),
        carried_line(&repriced),
        follow_label(&repriced),
        dormant_line(&repriced),
        before_error_line(&repriced),
    ] {
        assert_eq!(line, None);
    }
}

#[test]
fn the_impact_of_a_change_from_a_date_that_splits_the_rule() {
    // RuleImpact.qml:53-77, :188-197; RuleEditor.qml:406-431.
    let (t, _) = booked("editor-split");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let s = scales();
    let mut typed = opened(phone);
    typed.from = "20/5/2027".into();
    typed.amounts[0] = "35".into();
    let split = dry(&t, &asked(phone, &typed));
    assert_eq!(split.mode, Revised::Split);
    assert_eq!(
        mode_line(&split, phone, today(), Mode::From),
        "Ends the current terms on 19/5/2027 and starts the new ones on 20/5/2027"
    );
    assert_eq!(change_lines(&split, phone, &s), ["amount: 30.00 → 35.00"]);
    assert_eq!(
        seam_line(&split, phone, &s).as_deref(),
        Some(
            "around the change:  20/11/2026 ✓ recorded   ·   20/12/2026 old 25.00 +30 d   ·   \
             20/2/2027 old 28.00 +62 d   ·   20/3/2027 old 30.00 +28 d   ·   \
             20/4/2027 old 30.00 +31 d   ·   20/5/2027 new 35.00 +30 d   ·   \
             20/6/2027 new 35.00 +31 d   ·   20/7/2027 new 35.00 +30 d   ·   \
             20/8/2027 new 35.00 +31 d"
        )
    );
    assert!(needs_arm(&split, true));
    assert_eq!(
        arm_sentence(&split, true),
        "ends the current terms on 19/5/2027 and starts the new ones on 20/5/2027"
    );
    assert_eq!(save_label(false, false, Some(&split)), "Save from 20/5/2027");
    assert_eq!(save_label(false, true, Some(&split)), CONFIRM);
    assert_eq!(
        note_from(&split),
        "Phone: new terms from 20/5/2027 · the earlier terms end 19/5/2027"
    );
    // A day between payments starts on the next, which keeps the rhythm.
    typed.from = "7/5/2027".into();
    let anchored = dry(&t, &asked(phone, &typed));
    assert_eq!(
        mode_line(&anchored, phone, today(), Mode::From),
        "Ends the current terms on 6/5/2027 and starts the new ones on 20/5/2027 — the first \
         payment on or after 7/5/2027, so it keeps its rhythm"
    );
    // A day the earlier terms cover is refused, in the core's words.
    typed.from = "20/1/2027".into();
    let refused = t
        .book
        .borrow_mut()
        .call(REVISE, dry_run(&asked(phone, &typed)))
        .unwrap_err();
    assert_eq!(refused.code, "overlaps_part");
}

#[test]
fn the_impact_of_a_change_that_drops_adjustments_and_makes_a_payment_fall_due() {
    // RuleImpact.qml:199-249; RuleEditor.qml:400-425, :440-443.
    let (t, _) = booked("editor-drop");
    let salary = adjusted_salary(&t);
    let s = scales();
    let mut typed = opened(&salary);
    typed.mode = Mode::Whole;
    typed.day = "6".into();
    let params = asked(&salary, &typed);
    let dropping = dry(&t, &params);
    assert_eq!(
        change_lines(&dropping, &salary, &s),
        ["schedule: monthly on the 5th → monthly on the 6th"]
    );
    assert_eq!(
        dropped_line(&dropping).as_deref(),
        Some(
            "no longer on the new schedule, so saving removes these adjustments: skipped \
             5/2/2027 · moved and amended 5/3/2027 → 8/3/2027"
        )
    );
    assert_eq!(
        due_line(&dropping).as_deref(),
        Some("would fall due now: 6/12/2026 (money moves 4/12/2026) — make sure it isn't already paid")
    );
    assert_eq!((drops(&dropping), dues(&dropping)), (2, vec![day(2026, 12, 6)]));
    assert!(needs_arm(&dropping, true));
    assert_eq!(
        arm_sentence(&dropping, true),
        "removes 2 adjustments · 6/12/2026 falls due now"
    );
    // What it would drop and make due is not in the way of a save, which
    // confirms both.
    let checked = Dry {
        params: params.clone(),
        revision: dropping.clone(),
    };
    assert!(can_save(Some(&params), Some(&checked), false, false));
    let mut sent = params.clone();
    sent["drop_overrides"] = json!(true);
    sent["acknowledge_due"] = json!(true);
    assert_eq!(save_params(&checked), sent);
    // Not while it is checked again, or written, or the form shows another
    // change.
    assert!(!can_save(Some(&params), Some(&checked), true, false));
    assert!(!can_save(Some(&params), Some(&checked), false, true));
    let mut other = params.clone();
    other["description"] = json!("Wages");
    assert!(!can_save(Some(&other), Some(&checked), false, false));
    assert!(!can_save(None, Some(&checked), false, false));
    // The next twelve months: twelve new dates and thirteen gone, eight
    // shown until "+17 more".
    let rows = impact_rows(&dropping, &salary, &s);
    assert_eq!(rows.len(), 24);
    assert_eq!(rows[0], (Sign::New, "+ 4/12/2026  2500.00".into()));
    assert_eq!(rows[12], (Sign::Gone, "− 4/12/2026  2500.00".into()));
    assert_eq!(more(rows.len() - SHOWN), "+16 more");
}

#[test]
fn the_impact_of_a_change_the_recorded_payments_stand_in_the_way_of() {
    // RuleImpact.qml:199-235.
    let (t, _) = booked("editor-recorded");
    let review = read(&t);
    let gym = rule(&review, "Gym");
    let mut typed = opened(gym);
    typed.day = "6".into();
    typed.end_on = "31/10/2026".into();
    let params = asked(gym, &typed);
    let refused = dry(&t, &params);
    assert_eq!(
        refusal_line(&refused).as_deref(),
        Some(
            "Gym's schedule can't change for the whole rule: 5/8/2026, 5/9/2026 and 5/10/2026 \
             are recorded as paid under it — change it from 6/10/2026 instead"
        )
    );
    assert_eq!(
        recorded_line(&refused).as_deref(),
        Some(
            "recorded as paid under the current schedule: 5/8/2026 (paid 5/8/2026), 5/9/2026 \
             (paid 5/9/2026), 5/10/2026 (paid 5/10/2026)"
        )
    );
    assert_eq!(
        suggestion(&refused),
        Some((day(2026, 10, 6), "change it from 6/10/2026 instead".into()))
    );
    let checked = Dry {
        params: params.clone(),
        revision: refused,
    };
    assert!(!can_save(Some(&params), Some(&checked), false, false));
    // A new end alone makes a payment fall due.
    let mut typed = opened(gym);
    typed.end_on = "31/1/2027".into();
    let extended = dry(&t, &asked(gym, &typed));
    assert_eq!(change_lines(&extended, gym, &scales()), ["end: 5/10/2026 → 31/1/2027"]);
    assert_eq!(arm_sentence(&extended, true), "5/12/2026 falls due now");
}

#[test]
fn the_impact_says_where_adjustments_go_and_what_they_are_paid() {
    // RuleImpact.qml:251-322; RuleEditor.qml:406-425.
    let (t, _) = booked("editor-amends");
    let salary = adjusted_salary(&t);
    let s = scales();
    let mut typed = opened(&salary);
    typed.mode = Mode::Whole;
    typed.amounts[0] = "2600".into();
    let following = dry(&t, &asked(&salary, &typed));
    assert_eq!(
        follow_label(&following).as_deref(),
        Some("1 adjusted date take the new amount")
    );
    assert_eq!(
        follow_dates(&following).as_deref(),
        Some("5/3/2027 carried the old amount only because the date was moved")
    );
    // Asked twice while they follow; not when they keep the old amount.
    assert!(needs_arm(&following, true) && !needs_arm(&following, false));
    assert_eq!(arm_sentence(&following, true), "1 adjusted date take the new amount");
    // From a date, the adjustments after it go to the new terms.
    typed.mode = Mode::From;
    typed.from = "5/1/2027".into();
    let carried = dry(&t, &asked(&salary, &typed));
    assert_eq!(
        carried_line(&carried).as_deref(),
        Some("carried to the new terms: skipped 5/2/2027 · moved and amended 5/3/2027")
    );
    assert_eq!(
        arm_sentence(&carried, true),
        "ends the current terms on 4/1/2027 and starts the new ones on 5/1/2027 · 1 adjusted \
         date take the new amount"
    );
    // An end before them leaves them unpaid.
    let mut typed = opened(&salary);
    typed.mode = Mode::Whole;
    typed.ends = Ends::OnDate;
    typed.end_on = "31/1/2027".into();
    let ended = dry(&t, &asked(&salary, &typed));
    assert_eq!(change_lines(&ended, &salary, &s), ["end: none → 31/1/2027"]);
    assert_eq!(
        dormant_line(&ended).as_deref(),
        Some(
            "after the new end, so no longer paid: skipped 5/2/2027, moved and amended 5/3/2027 \
             (records stay as they are)"
        )
    );
    assert_eq!(arm_sentence(&ended, true), "2 dates fall after the new end");
    assert!(impact_rows(&ended, &salary, &s).iter().all(|(sign, _)| *sign == Sign::Gone));
}

#[test]
fn undoing_says_what_it_goes_back_to_and_confirms_what_falls_due() {
    // RuleEditor.qml:457-501.
    let (t, _) = booked("editor-undo");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let id = phone.current.ids[0];
    assert!(changed_before(phone));
    assert_eq!(undo_label(phone), "undo change from 20/3/2027");
    let asked = undo_params(phone, today(), None);
    assert_eq!(asked, json!({ "id": id, "as_of": "2026-12-05", "dry_run": true }));
    let answer = t.book.borrow_mut().call(UNDO, asked).unwrap();
    let undo: Undo = reply::undo(&answer).unwrap();
    assert_eq!(
        undo_sentence(&undo, phone, &scales()),
        "goes back to 25.00, monthly on the 20th, Current → Groceries, weekends left as they \
         are, no end"
    );
    assert_eq!(
        undo_params(phone, today(), Some(&undo)),
        json!({ "id": id, "as_of": "2026-12-05", "acknowledge_due": false })
    );
    assert_eq!(undone_note(phone), "Phone: the change from 20/3/2027 is undone");
    // What falls due when it is undone is confirmed.
    let due = Undo {
        blockers: dry(&t, &{
            let gym = rule(&review, "Gym");
            let mut typed = opened(gym);
            typed.end_on = "31/1/2027".into();
            check(gym, &typed, today(), &scales()).params.unwrap()
        })
        .blockers,
        ..undo.clone()
    };
    assert_eq!(
        undo_params(phone, today(), Some(&due)),
        json!({ "id": id, "as_of": "2026-12-05", "acknowledge_due": true })
    );
    assert!(undo_sentence(&due, phone, &scales()).ends_with(" · 5/12/2026 falls due now"));
    // The head says what the rule has done, and the terms it had before.
    assert_eq!(
        head_line(phone, today()),
        "Phone  ·  started 20/10/2026  ·  2 recorded, last 20/11/2026  ·  2 adjustments ahead"
    );
    assert_eq!(
        earlier_lines(phone, &scales()),
        ["earlier: 20/10/2026 → 19/3/2027  ·  25.00  ·  monthly on the 20th  ·  Current → \
          Groceries  ·  2 recorded"]
    );
}

/// A yearly rule made in `t`: `name`, 180.00 from Current to Groceries,
/// on `rrule` from `start`, as the book reads it back.
fn yearly_rule(t: &Throwaway, name: &str, rrule: &str, start: NaiveDate) -> Rule {
    let (current, groceries) = (account(t, "Current"), account(t, "Groceries"));
    t.call(
        "series.create",
        json!({
            "description": name, "rrule": rrule, "dtstart": iso(start),
            "postings": [
                { "account_id": current, "amount_minor": -18_000, "role": "primary" },
                { "account_id": groceries, "amount_minor": 18_000, "role": "balancing" },
            ],
        }),
    );
    rule(&read(t), name).clone()
}

/// The days `t` says the rule's box's question lands on.
fn days_of(t: &Throwaway, asked: &Value) -> Vec<NaiveDate> {
    slots(&t.call(PREVIEW, asked.clone()))
        .unwrap()
        .into_iter()
        .map(|slot| slot.occurrence_on)
        .collect()
}

/// What the editor makes of `rule` opened, with the whole rule's start
/// typed as `start`.
fn started(rule: &Rule, start: &str) -> super::model::Checked {
    let mut typed = opened(rule);
    typed.start = start.into();
    check(rule, &typed, today(), &scales())
}

#[test]
fn a_yearly_rule_is_made_again_from_the_whole_rules_new_start() {
    // Sophie's pick, 9/12/2026: as the form for a new one makes it.
    let (t, _) = booked("editor-yearly");
    let car = yearly_rule(&t, "Car tax", "FREQ=YEARLY", day(2027, 3, 15));
    let typed = opened(&car);
    assert_eq!(
        (typed.mode, typed.preset, typed.start.as_str()),
        (Mode::Whole, Preset::Yearly, "15/3/2027")
    );
    // Moved to 29 February: the last day of every February, in the rule's
    // box, in the check and in what is saved.
    let leap = started(&car, "29/2/2028");
    assert_eq!(leap.rrule, YEARLY_LEAP_DAY);
    assert!(!leap.rule_unchanged);
    let asked = leap.preview.clone().unwrap();
    assert_eq!(asked["rrule"], YEARLY_LEAP_DAY);
    assert_eq!(
        days_of(&t, &asked),
        [
            day(2028, 2, 29),
            day(2029, 2, 28),
            day(2030, 2, 28),
            day(2031, 2, 28),
            day(2032, 2, 29),
            day(2033, 2, 28)
        ]
    );
    let params = leap.params.clone().unwrap();
    assert_eq!(
        (params["rrule"].as_str(), params["dtstart"].as_str()),
        (Some(YEARLY_LEAP_DAY), Some("2028-02-29"))
    );
    let after = dry(&t, &params).after;
    assert_eq!(
        (after.rrule.as_str(), after.dtstart),
        (YEARLY_LEAP_DAY, day(2028, 2, 29))
    );
    // Where it stays, or moves to another day, the preset's text from
    // there is the one it has.
    assert_eq!(started(&car, "15/3/2027").rrule, "FREQ=YEARLY");
    assert_eq!(started(&car, "20/5/2027").rrule, "FREQ=YEARLY");
    // From 29 February, moved off it: paid on the new day.
    let road = yearly_rule(&t, "Road tax", YEARLY_LEAP_DAY, day(2028, 2, 29));
    assert_eq!(opened(&road).preset, Preset::Yearly);
    let off = started(&road, "15/3/2028");
    assert_eq!(off.rrule, "FREQ=YEARLY");
    assert_eq!(
        days_of(&t, &off.preview.unwrap()),
        (2028..2034).map(|year| day(year, 3, 15)).collect::<Vec<_>>()
    );
    // A text the preset did not make from the current start is kept letter
    // for letter: yearly from 29 February as the QML wrote it, paid in
    // leap years only, and the last day of February from 28/2/2027.
    let old = yearly_rule(&t, "Licence", "FREQ=YEARLY", day(2028, 2, 29));
    assert_eq!(started(&old, "29/2/2032").rrule, "FREQ=YEARLY");
    let late = yearly_rule(&t, "Insurance", YEARLY_LEAP_DAY, day(2027, 2, 28));
    assert_eq!(started(&late, "15/3/2027").rrule, YEARLY_LEAP_DAY);
    // A change from a date moves no start: the text stays.
    let mut from = opened(&car);
    from.mode = Mode::From;
    from.from = "29/2/2028".into();
    from.start = "29/2/2028".into();
    assert_eq!(check(&car, &from, today(), &scales()).rrule, "FREQ=YEARLY");
}

#[test]
fn a_yearly_rule_changed_from_a_date_keeps_its_day_and_its_preset() {
    // The core starts unchanged terms from their own rhythm
    // (src/series_edit.rs, `revise`, step 9): the new terms of a yearly
    // rule from 15/3 changed from 20/5/2027 are paid on 15/3, and read
    // back as yearly.
    let (t, _) = booked("editor-yearly-from");
    let car = yearly_rule(&t, "Car tax", "FREQ=YEARLY", day(2027, 3, 15));
    let mut typed = opened(&car);
    typed.mode = Mode::From;
    typed.from = "20/5/2027".into();
    typed.amounts = vec!["200".into()];
    let checked = check(&car, &typed, today(), &scales());
    assert_eq!(checked.rrule, "FREQ=YEARLY");
    // The rule's box: the current terms' dates from 20/5/2027.
    let asked = checked.preview.clone().unwrap();
    assert_eq!(
        (asked["dtstart"].as_str(), asked["from_on"].as_str()),
        (Some("2027-03-15"), Some("2027-05-20"))
    );
    let yearly_on_15_march = (2028..2034).map(|year| day(year, 3, 15)).collect::<Vec<_>>();
    assert_eq!(days_of(&t, &asked), yearly_on_15_march);
    // The core's dry run: split, the current terms ending on 19/5/2027
    // and the new ones from 15/3/2028, on the rule they had.
    let params = checked.params.unwrap();
    let revision = dry(&t, &params);
    assert_eq!(revision.mode, Revised::Split);
    assert_eq!(
        (revision.ended, revision.created),
        (Some(day(2027, 5, 19)), Some(day(2028, 3, 15)))
    );
    assert_eq!(
        (revision.after.rrule.as_str(), revision.after.dtstart),
        ("FREQ=YEARLY", day(2028, 3, 15))
    );
    assert_eq!(revision.after.phrase, "yearly on 15 March");
    // Saved, the book's new terms are paid on 15/3 each year, and the
    // presets read them as yearly.
    t.book
        .borrow_mut()
        .call(REVISE, save_params(&Dry { params, revision }))
        .unwrap();
    let saved = rule(&read(&t), "Car tax").clone();
    assert_eq!(saved.parts.len(), 2);
    assert_eq!(
        (saved.current.rrule.as_str(), saved.current.dtstart),
        ("FREQ=YEARLY", day(2028, 3, 15))
    );
    assert_eq!(opened(&saved).preset, Preset::Yearly);
    let preview = json!({
        "rrule": saved.current.rrule, "dtstart": "2028-03-15", "count": 6,
        "weekend_rule": "none", "from_on": "2026-12-05",
    });
    assert_eq!(days_of(&t, &preview), yearly_on_15_march);
}

// ---- the editor, in a window over a throwaway book ----

/// The window `HIGH` high on the rules, with the editor open on the rule
/// named `name` from its row, and what was asked so far forgotten.
fn editing(name: &str, test: &str) -> Booked {
    let mut b = Booked::high(test, Panel::Rules, HIGH);
    b.press(name, EDIT);
    assert!(b.r().editor.get_untracked().is_some());
    b
}

impl Booked {
    /// Lets the pause after the last change run out, `start` being before
    /// it: not yet at 349 ms, at 351 ms.
    fn paused(&mut self, start: Instant) {
        self.o.ui.tick(start + PAUSE - Duration::from_millis(1));
        self.o.sync();
        assert_eq!(self.taken(REVISE), [Value::Null; 0], "not before the pause");
        self.o.ui.tick(Instant::now() + PAUSE + Duration::from_millis(1));
        self.o.sync();
    }
}

#[test]
fn a_change_is_checked_once_the_typing_pauses_and_only_the_latest_is_kept() {
    // :327-372: the check's Timer, 350 ms.
    assert_eq!(PAUSE, Duration::from_millis(350));
    let mut b = Booked::high("editor-pause", Panel::Rules, HIGH);
    let start = Instant::now();
    b.press("Phone", EDIT);
    let (state, f) = (b.o.state, b.r().form);
    let phone = rule(&read(&b.t), "Phone").clone();
    let first = asked(&phone, &opened(&phone));
    assert!(f.checking.get_untracked() && b.o.says(CHECKING));
    b.paused(start);
    assert_eq!(b.taken(REVISE), [dry_run(&first)]);
    assert!(!f.checking.get_untracked() && !b.o.says(CHECKING));
    assert_eq!(f.check.get_untracked().map(|dry| dry.params), Some(first.clone()));
    assert!(b.o.says(NOTHING_TO_SAVE));
    // Typed into the name, twice, quickly: one check, of the second.
    let start = Instant::now();
    f.inputs.description.focus();
    b.o.sync();
    b.o.type_in("s");
    b.o.ui.tick(start + Duration::from_millis(200));
    b.o.type_in("!");
    assert_ne!(f.description.get_untracked(), "Phone");
    let mut typed = opened(&phone);
    typed.description = f.description.get_untracked();
    let latest = asked(&phone, &typed);
    // Until it is checked, nothing can be saved.
    assert!(f.checking.get_untracked() && b.o.says(CHECKING));
    let changes = f.changes.get_untracked();
    b.paused(start);
    assert_eq!(b.taken(REVISE), [dry_run(&latest)]);
    let kept = f.check.get_untracked().expect("checked");
    assert_eq!(kept.params, latest);
    // An answer to a change before the latest is let go; one to the latest
    // is kept.
    let stale = answer(&b.t, &first);
    dry_ran(state, changes - 1, first.clone(), Ok(stale.clone()));
    assert_eq!(f.check.get_untracked(), Some(kept.clone()));
    dry_ran(state, changes, first.clone(), Ok(stale));
    assert_eq!(f.check.get_untracked().map(|dry| dry.params), Some(first));
    // A refusal of the latest is said in amber, where the check was.
    dry_ran(
        state,
        changes,
        latest,
        Err(crate::core::Failed::Refused {
            code: "bad_rule".into(),
            message: "no rule like that".into(),
        }),
    );
    assert_eq!(f.check.get_untracked(), None);
    let line = b.o.in_the_panel("no rule like that");
    assert_eq!(b.o.drawn_in(line), token(WARN_AMBER));
}

#[test]
fn save_sends_what_its_dry_run_checked_and_the_book_has_the_correction() {
    // :433-455.
    let start = Instant::now();
    let mut b = editing("Phone", "editor-save");
    let f = b.r().form;
    let phone = rule(&read(&b.t), "Phone").clone();
    b.o.click_on(&whole_label(&phone, today()));
    f.description.set("Mobile phone".into());
    // Before its check, Save is off, and sends nothing.
    b.o.click_on("Save");
    assert!(b.r().editor.get_untracked().is_some());
    b.paused(start);
    assert_eq!(b.taken(REVISE).len(), 1);
    // Changed again once checked: until the change is checked, Save sends
    // nothing, not even what was checked before.
    let start = Instant::now();
    f.description.set("Mobile".into());
    b.o.sync();
    b.o.click_on("Save");
    assert!(b.r().editor.get_untracked().is_some());
    b.paused(start);
    let checked = b.taken(REVISE);
    let [dry] = &checked[..] else {
        panic!("one check: {checked:?}")
    };
    assert_eq!(dry["dry_run"], true);
    assert_eq!((dry["mode"].as_str(), dry["description"].as_str()), (Some("whole"), Some("Mobile")));
    b.o.click_on("Save");
    let mut sent = dry.clone();
    sent.as_object_mut().unwrap().remove("dry_run");
    sent["drop_overrides"] = json!(false);
    sent["acknowledge_due"] = json!(false);
    assert_eq!(b.taken(REVISE), [sent]);
    // Back on the list, which says what was done.
    assert_eq!(b.r().editor.get_untracked(), None);
    assert!(b.o.says("Mobile: corrected (description)"));
    let review = read(&b.t);
    assert!(review.rules.iter().all(|rule| rule.description != "Phone"));
    let mobile = rule(&review, "Mobile");
    assert_eq!((mobile.parts.len(), mobile.current.dtstart), (2, day(2027, 3, 20)));
}

#[test]
fn a_save_that_splits_the_rule_asks_twice_and_the_book_has_the_new_terms() {
    // :406-455.
    let start = Instant::now();
    let mut b = editing("Phone", "editor-armed");
    let f = b.r().form;
    b.o.click_on(&quick_label(2, day(2027, 5, 20)));
    assert_eq!(f.from.get_untracked(), "20/5/2027");
    f.amounts.set(vec!["35".into()]);
    b.paused(start);
    assert_eq!(b.taken(REVISE).len(), 1);
    // Once: armed, with what it will do said, and nothing written.
    b.o.click_on("Save from 20/5/2027");
    assert!(f.armed.get_untracked());
    assert!(b.o.says(
        "Confirm: ends the current terms on 19/5/2027 and starts the new ones on 20/5/2027"
    ));
    assert_eq!(b.taken(REVISE), [Value::Null; 0]);
    // A change lets it go, and is checked again.
    let start = Instant::now();
    f.amounts.set(vec!["36".into()]);
    b.o.sync();
    assert!(!f.armed.get_untracked() && !b.o.says(CONFIRM));
    f.amounts.set(vec!["35".into()]);
    b.paused(start);
    let checked = b.taken(REVISE);
    assert_eq!(checked.len(), 1);
    // Twice: written.
    b.o.click_on("Save from 20/5/2027");
    assert_eq!(b.taken(REVISE), [Value::Null; 0]);
    b.o.click_on(CONFIRM);
    let mut sent = checked[0].clone();
    sent.as_object_mut().unwrap().remove("dry_run");
    sent["drop_overrides"] = json!(false);
    sent["acknowledge_due"] = json!(false);
    assert_eq!(sent["from_on"], "2027-05-20");
    assert_eq!(b.taken(REVISE), [sent]);
    assert_eq!(b.r().editor.get_untracked(), None);
    assert!(b.o.says("Phone: new terms from 20/5/2027 · the earlier terms end 19/5/2027"));
    let phone = rule(&read(&b.t), "Phone").clone();
    assert_eq!(phone.parts.len(), 3);
    assert_eq!(phone.current.dtstart, day(2027, 5, 20));
    assert_eq!(phone.current.hops[0].amount_minor, Some(3_500));
    assert_eq!(phone.parts[1].until_on, Some(day(2027, 5, 19)));
}

#[test]
fn save_stays_the_filled_button_while_it_asks_twice() {
    // Sophie's pick, 9/12/2026; the QML's stayed primary (:891-898).
    let start = Instant::now();
    let mut b = editing("Phone", "editor-armed-filled");
    let f = b.r().form;
    b.o.click_on(&quick_label(2, day(2027, 5, 20)));
    f.amounts.set(vec!["35".into()]);
    b.paused(start);
    b.taken(REVISE);
    // At rest and armed: filled `red`, its words `ground`.
    let save = b.o.text("Save from 20/5/2027");
    assert!(filled_under(&mut b.o, save, RED));
    assert_eq!(b.o.drawn_in(save), token(GROUND));
    b.o.click(save);
    b.o.sync();
    assert!(f.armed.get_untracked());
    let confirm = b.o.text(CONFIRM);
    assert!(filled_under(&mut b.o, confirm, RED));
    assert_eq!(b.o.drawn_in(confirm), token(GROUND));
    assert!(b.o.says(
        "Confirm: ends the current terms on 19/5/2027 and starts the new ones on 20/5/2027"
    ));
    // Undo beside it is the tonal button pressed twice, on `line`.
    let undo = b.o.text("undo change from 20/3/2027");
    assert!(filled_under(&mut b.o, undo, LINE));
    assert!(!filled_under(&mut b.o, undo, RED));
    assert_eq!(b.taken(REVISE), [Value::Null; 0]);
    // A change disarms it, and it is Save again, still filled.
    let again = Instant::now();
    f.amounts.set(vec!["36".into()]);
    b.o.sync();
    assert!(!f.armed.get_untracked() && !b.o.says(CONFIRM));
    b.paused(again);
    assert_eq!(b.taken(REVISE).len(), 1, "the check of the change");
    let save = b.o.text("Save from 20/5/2027");
    assert!(filled_under(&mut b.o, save, RED));
    assert_eq!(b.o.drawn_in(save), token(GROUND));
}

#[test]
fn undo_asks_its_dry_run_says_what_it_does_then_writes() {
    // :457-501.
    let mut b = editing("Phone", "editor-undone");
    let f = b.r().form;
    let id = rule(&read(&b.t), "Phone").current.ids[0];
    b.o.click_on("undo change from 20/3/2027");
    assert_eq!(
        b.taken(UNDO),
        [json!({ "id": id, "as_of": "2026-12-05", "dry_run": true })]
    );
    assert!(f.undo_armed.get_untracked() && b.o.says(SURE));
    assert!(b.o.says(
        "Undo the change: goes back to 25.00, monthly on the 20th, Current → Groceries, \
         weekends left as they are, no end?"
    ));
    b.o.click_on(SURE);
    assert_eq!(
        b.taken(UNDO),
        [json!({ "id": id, "as_of": "2026-12-05", "acknowledge_due": false })]
    );
    assert_eq!(b.r().editor.get_untracked(), None);
    assert!(b.o.says("Phone: the change from 20/3/2027 is undone"));
    let phone = rule(&read(&b.t), "Phone").clone();
    assert_eq!(phone.parts.len(), 1);
    assert_eq!(phone.current.hops[0].amount_minor, Some(2_500));
    assert_eq!(b.taken(REVISE).iter().filter(|p| p["dry_run"] != true).count(), 0);
}

#[test]
fn the_recorded_payments_offer_a_change_from_the_day_after_them() {
    // RuleImpact.qml:213-235; RuleEditor.qml:332-338.
    // The gym has ended, so it is under the list's "ended".
    let start = Instant::now();
    let mut b = Booked::high("editor-suggest", Panel::Rules, HIGH);
    let f = b.r().form;
    open_editor(b.o.state, rule(&read(&b.t), "Gym").clone(), None);
    b.o.sync();
    assert_eq!(f.mode.get_untracked(), Mode::Whole);
    f.schedule.day.set("6".into());
    b.paused(start);
    b.taken(REVISE);
    assert!(b.o.says("Save"));
    let start = Instant::now();
    b.o.click_on("change it from 6/10/2026 instead");
    assert_eq!(
        (f.mode.get_untracked(), f.from.get_untracked().as_str()),
        (Mode::From, "6/10/2026")
    );
    b.paused(start);
    let checked = b.taken(REVISE);
    assert_eq!(checked.len(), 1);
    assert_eq!(
        (checked[0]["mode"].as_str(), checked[0]["from_on"].as_str()),
        (Some("from"), Some("2026-10-06"))
    );
}

#[test]
fn a_rule_with_legs_of_its_own_says_so_and_a_chain_keeps_its_stops() {
    // :20-23, :598-671.
    let mut b = editing("Card top-up", "editor-shapes");
    assert!(b.o.says(CHAIN_NOTE));
    assert!(b.o.says("from") && b.o.says("via") && b.o.says("to"));
    b.o.click_on(CANCEL);
    assert_eq!(b.r().editor.get_untracked(), None);
    let (current, groceries, savings) =
        (account(&b.t, "Current"), account(&b.t, "Groceries"), account(&b.t, "Savings"));
    let state = b.o.state;
    state.write(
        "series.create",
        json!({
            "description": "Split bill", "rrule": "FREQ=MONTHLY;BYMONTHDAY=10",
            "dtstart": "2026-12-10",
            "postings": [
                { "account_id": current, "amount_minor": -6_000, "role": "primary" },
                { "account_id": groceries, "amount_minor": 4_000, "role": "balancing" },
                { "account_id": savings, "amount_minor": 2_000, "role": "other" },
            ],
        }),
        |_| {},
    );
    b.o.sync();
    b.press("Split bill", EDIT);
    assert!(b.o.says(
        "this rule has 3 legs of its own; its amounts and accounts can't be edited here"
    ));
    assert!(b.o.says(
        "Current −60.00 (primary),  Groceries +40.00 (balancing),  Savings +20.00 (other)"
    ));
    assert!(!b.o.says(CHAIN_NOTE));
}

// ---- over the fake core process ----

/// The window `HIGH` high over the fake core `program`, given the
/// throwaway book `t`'s accounts, currencies and rules by hand, with the
/// editor open on the phone.
fn fake_window(t: &Throwaway, program: std::process::Command) -> Open {
    let mut o = Open::built(1.0, WIDTH, HIGH, move || {
        install();
        let state = AppState::new(Some(named_book()), today());
        state.attach(Core::start_from(state.core, &named_book(), program));
        state.follow_book();
        state.open(Panel::Rules);
        (state, root(state))
    });
    let state = o.state;
    until("the first answers", || {
        pump();
        state.loaded.with_untracked(answered)
    });
    heard_all(state);
    state.loaded.update(|loaded| {
        loaded.balances = Some(t.call("account.balances", json!({ "as_of": "2026-12-05" })));
        loaded.currencies = Some(t.call("currency.list", json!({})));
    });
    state.rules.review.set(Some(review_of(t)));
    o.sync();
    open_editor(state, rule(&read(t), "Phone").clone(), None);
    o.sync();
    heard_all(state);
    o
}

/// The same over a book of its own, with the phone renamed and changed
/// whole, and its check made from what the book answers.
fn over_the_fake(program: std::process::Command) -> (Open, Throwaway) {
    let (t, _) = booked("editor-fake-book");
    let mut o = fake_window(&t, program);
    let (state, f) = (o.state, o.state.rules.form);
    let phone = rule(&read(&t), "Phone").clone();
    batch(|| {
        f.previewed.set(Some(Ok(Vec::new())));
        f.mode.set(Mode::Whole);
        f.description.set("Mobile".into());
    });
    o.sync();
    let typed = f.typed();
    let params = check(&phone, &typed, today(), &scales()).params.unwrap();
    dry_ran(state, f.changes.get_untracked(), params.clone(), Ok(answer(&t, &params)));
    o.sync();
    assert!(o.says("Save"));
    (o, t)
}

#[test]
fn two_quick_presses_make_one_write() {
    // The fake core, whose answers come only when this thread lets them in.
    let scratch: Scratch = scratch("editor-twice");
    let (mut o, _t) = over_the_fake(fake_program(&scratch));
    let (state, f) = (o.state, o.state.rules.form);
    let save = o.text("Save");
    o.click(save);
    assert!(f.saving.get_untracked() && o.says(SAVING));
    o.click(save);
    heard_all(state);
    assert_eq!(scratch.methods(|m| m == REVISE), [REVISE]);
    assert_eq!(state.rules.editor.get_untracked(), None);
}

#[test]
fn a_save_that_asks_twice_is_one_write_however_quickly_confirm_is_pressed() {
    let scratch: Scratch = scratch("editor-armed-twice");
    let (mut o, t) = over_the_fake(scripted(&scratch, NO_DATES));
    let (state, f) = (o.state, o.state.rules.form);
    let phone = rule(&read(&t), "Phone").clone();
    batch(|| {
        f.mode.set(Mode::From);
        f.from.set("20/5/2027".into());
        f.amounts.set(vec!["35".into()]);
    });
    o.sync();
    let params = check(&phone, &f.typed(), today(), &scales()).params.unwrap();
    dry_ran(state, f.changes.get_untracked(), params.clone(), Ok(answer(&t, &params)));
    o.sync();
    let save = o.text("Save from 20/5/2027");
    o.click(save);
    assert!(f.armed.get_untracked() && o.says(CONFIRM));
    heard_all(state);
    assert!(scratch.asked(REVISE).is_empty(), "armed, nothing written");
    let confirm = o.text(CONFIRM);
    o.click(confirm);
    assert!(f.saving.get_untracked() && o.says(SAVING));
    o.click(confirm);
    o.click(confirm);
    heard_all(state);
    let written = scratch.asked(REVISE);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(
        (written[0].get("dry_run"), written[0]["from_on"].as_str()),
        (None, Some("2027-05-20"))
    );
}

#[test]
fn while_a_write_waits_escape_stays_and_a_core_that_stops_is_said() {
    let scratch: Scratch = scratch("editor-stopped");
    let (mut o, _t) = over_the_fake(holding(&scratch, REVISE));
    let (state, f) = (o.state, o.state.rules.form);
    o.click_on("Save");
    assert!(f.saving.get_untracked());
    state.keys.focus();
    o.sync();
    o.key(NamedKey::Escape, NONE);
    o.click_on(ALL_RULES);
    assert!(state.rules.editor.get_untracked().is_some());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !f.saving.get_untracked()
    });
    assert_eq!(f.said.get_untracked(), Some(Said::error(Write::Change.stopped())));
    assert!(state.rules.editor.get_untracked().is_some());
    let line = o.in_the_panel(Write::Change.stopped());
    assert_eq!(o.drawn_in(line), token(WARN_AMBER));
}

#[test]
fn opening_the_editor_again_lets_go_of_what_was_checked_and_said() {
    let start = Instant::now();
    let mut b = editing("Phone", "editor-again");
    let (state, f) = (b.o.state, b.r().form);
    b.paused(start);
    f.said.set(Some(Said::error("refused")));
    f.armed.set(true);
    b.o.click_on(CANCEL);
    let phone = rule(&read(&b.t), "Phone").clone();
    batch(|| {
        load_form(state, &phone, None);
        state.rules.editor.set(None);
    });
    assert_eq!(
        (f.check.get_untracked(), f.said.get_untracked(), f.armed.get_untracked()),
        (None, None, false)
    );
}

/// What a [`scripted`] core answers the rule's box: no dates.
const NO_DATES: &str = r#"        series.preview) answer "$line" '{"dates":[]}' ;;"#;

/// The rule the editor is open on.
fn open_on(state: AppState) -> Option<String> {
    state
        .rules
        .editor
        .get_untracked()
        .map(|opened| opened.rule.description)
}

/// The pause after the last change, run out.
fn pause_over(o: &mut Open) {
    o.ui.tick(Instant::now() + PAUSE + Duration::from_millis(1));
    o.sync();
}

/// The core's answers let in until `done`.
fn until_answered(what: &str, mut done: impl FnMut() -> bool) {
    until(what, || {
        pump();
        done()
    });
}

#[test]
fn over_a_core_that_answers_later_the_dates_are_asked_again_after_a_half_typed_day() {
    // As the window runs: the core answers once this thread lets it in.
    let scratch: Scratch = scratch("editor-dates-later");
    let (t, _) = booked("editor-dates-later-book");
    let mut o = fake_window(&t, scripted(&scratch, NO_DATES));
    let (state, f) = (o.state, o.state.rules.form);
    let before = scratch.asked(PREVIEW).len();
    assert_eq!(before, 1, "the dates as the editor opened");
    for day in ["21", "", "22"] {
        f.schedule.day.set(day.into());
        o.sync();
        heard_all(state);
        o.sync();
    }
    let rules: Vec<Value> = scratch.asked(PREVIEW)[before..]
        .iter()
        .map(|asked| asked["rrule"].clone())
        .collect();
    assert_eq!(
        rules,
        [
            json!("FREQ=MONTHLY;BYMONTHDAY=21"),
            json!("FREQ=MONTHLY;BYMONTHDAY=22")
        ]
    );
}

#[test]
fn the_rules_dates_are_asked_again_at_each_change_of_day_from_and_start() {
    // :257-273, :374-377. The book here answers before the call returns,
    // inside the effect that asks, and the dates still follow each change.
    let mut b = editing("Phone", "editor-dates");
    let f = b.r().form;
    let first = || {
        f.previewed
            .get_untracked()
            .and_then(Result::ok)
            .and_then(|dates| dates.first().map(|slot| slot.occurrence_on))
    };
    let asked = |rrule: &str, dtstart: &str, from_on: &str, weekend: &str| {
        json!({ "rrule": rrule, "dtstart": dtstart, "count": PREVIEW_COUNT,
                "weekend_rule": weekend, "from_on": from_on })
    };
    assert_eq!(first(), Some(day(2027, 3, 20)));
    b.taken(PREVIEW);
    f.schedule.day.set("21".into());
    b.o.sync();
    let on_the_21st = asked(
        "FREQ=MONTHLY;BYMONTHDAY=21",
        "2027-03-20",
        "2027-03-20",
        "none",
    );
    assert_eq!(b.taken(PREVIEW), [on_the_21st]);
    assert_eq!(first(), Some(day(2027, 3, 21)));
    // A day half typed is no rule: nothing is asked, and no dates show
    // until the next day is.
    f.schedule.day.set(String::new());
    b.o.sync();
    assert_eq!(b.taken(PREVIEW), [Value::Null; 0]);
    assert_eq!(f.previewed.get_untracked(), None);
    f.schedule.day.set("22".into());
    b.o.sync();
    let on_the_22nd = asked(
        "FREQ=MONTHLY;BYMONTHDAY=22",
        "2027-03-20",
        "2027-03-20",
        "none",
    );
    assert_eq!(b.taken(PREVIEW), [on_the_22nd]);
    assert_eq!(first(), Some(day(2027, 3, 22)));
    // From another day, the dates from it.
    f.from.set("20/5/2027".into());
    b.o.sync();
    let from_may = asked(
        "FREQ=MONTHLY;BYMONTHDAY=22",
        "2027-05-20",
        "2027-05-20",
        "none",
    );
    assert_eq!(b.taken(PREVIEW), [from_may]);
    assert_eq!(first(), Some(day(2027, 5, 22)));
    assert!(b.o.says(
        "from 20/5/2027: 22/5/2027   22/6/2027   22/7/2027   22/8/2027   22/9/2027   22/10/2027"
    ));
    // The whole salary from another start.
    let salary = rule(&read(&b.t), "Salary").clone();
    assert!(salary.editable.start);
    open_editor(b.o.state, salary.clone(), None);
    b.o.sync();
    b.o.click_on(&whole_label(&salary, today()));
    b.taken(PREVIEW);
    f.start.set("5/1/2027".into());
    b.o.sync();
    let from_january = asked(
        "FREQ=MONTHLY;BYMONTHDAY=5",
        "2027-01-05",
        "2026-12-05",
        "before",
    );
    assert_eq!(b.taken(PREVIEW), [from_january]);
    assert_eq!(first(), Some(day(2027, 1, 5)));
}

#[test]
fn an_answer_to_the_check_of_a_change_before_the_latest_is_let_go_as_it_comes() {
    // The guard's own test is the first of these; here the answer comes as
    // the window's do, to the check it was asked for.
    let (t, _) = booked("editor-stale-book");
    let phone = rule(&read(&t), "Phone").clone();
    let first = asked(&phone, &opened(&phone));
    let mut renamed = opened(&phone);
    renamed.description = "Mobile".into();
    let latest = asked(&phone, &renamed);
    let scratch: Scratch = scratch("editor-stale");
    let arms = format!(
        r#"{NO_DATES}
        series.revise) if [ -z "$held" ]; then held=$line; else answer "$line" {}; fi ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&answer(&t, &latest)),
        quoted(&answer(&t, &first)),
    );
    let mut o = fake_window(&t, scripted(&scratch, &arms));
    let (state, f) = (o.state, o.state.rules.form);
    // The phone's check as it opened is asked, and held.
    pause_over(&mut o);
    until("the first check is asked", || {
        scratch.asked(REVISE).len() == 1
    });
    assert_eq!(scratch.asked(REVISE), [dry_run(&first)]);
    // Renamed while it is held: its answer, let in now, is not kept.
    f.description.set("Mobile".into());
    o.sync();
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(f.check.get_untracked(), None);
    assert!(f.checking.get_untracked() && o.says(CHECKING));
    // The latest's is.
    pause_over(&mut o);
    until_answered("the latest check", || {
        f.check.with_untracked(Option::is_some)
    });
    assert_eq!(scratch.asked(REVISE), [dry_run(&first), dry_run(&latest)]);
    assert_eq!(f.check.get_untracked().map(|dry| dry.params), Some(latest));
    assert!(!f.checking.get_untracked());
}

#[test]
fn undos_check_answered_once_the_editor_opened_again_arms_nothing_there() {
    let (t, _) = booked("editor-undo-later-book");
    let review = read(&t);
    let (phone, rent) = (rule(&review, "Phone"), rule(&review, "Rent").clone());
    let undoing = t.call(
        UNDO,
        json!({ "id": phone.current.ids[0], "as_of": "2026-12-05", "dry_run": true }),
    );
    let scratch: Scratch = scratch("editor-undo-later");
    let arms = format!(
        r#"{NO_DATES}
        series.undo_change) held=$line ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&undoing),
    );
    let mut o = fake_window(&t, scripted(&scratch, &arms));
    let (state, f) = (o.state, o.state.rules.form);
    // Undo pressed on the phone: its dry run is held.
    o.click_on("undo change from 20/3/2027");
    assert!(f.saving.get_untracked());
    // The panel left, and the editor opened on the rent from UPCOMING.
    state.open(Panel::Overview);
    o.sync();
    state.open(Panel::Rules);
    o.sync();
    open_editor(state, rent, Some(day(2027, 4, 1)));
    o.sync();
    // The phone's answer comes: on the rent, nothing is armed or said.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(open_on(state).as_deref(), Some("Rent"));
    assert!(!f.saving.get_untracked() && !f.undo_armed.get_untracked());
    assert_eq!(
        (f.undo_check.get_untracked(), f.said.get_untracked()),
        (None, None)
    );
    assert!(!o.says(SURE));
}

#[test]
fn an_undo_answered_once_the_editor_opened_again_leaves_it_open_and_says_what_was_undone() {
    let (t, _) = booked("editor-undone-later-book");
    let review = read(&t);
    let (phone, rent) = (rule(&review, "Phone"), rule(&review, "Rent").clone());
    let undoing = t.call(
        UNDO,
        json!({ "id": phone.current.ids[0], "as_of": "2026-12-05", "dry_run": true }),
    );
    let scratch: Scratch = scratch("editor-undone-later");
    // Its dry run is answered, and the undo itself held.
    let arms = format!(
        r#"{NO_DATES}
        series.undo_change) case $line in
            *'"dry_run":true'*) answer "$line" {} ;;
            *) held=$line ;;
        esac ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
        quoted(&undoing),
    );
    let mut o = fake_window(&t, scripted(&scratch, &arms));
    let (state, f) = (o.state, o.state.rules.form);
    o.click_on("undo change from 20/3/2027");
    heard_all(state);
    o.sync();
    o.click_on(SURE);
    assert!(f.saving.get_untracked());
    state.open(Panel::Overview);
    o.sync();
    state.open(Panel::Rules);
    o.sync();
    open_editor(state, rent, None);
    o.sync();
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(open_on(state).as_deref(), Some("Rent"));
    assert!(o.says("Phone: the change from 20/3/2027 is undone"));
    assert!(!f.saving.get_untracked() && f.checking.get_untracked());
}

#[test]
fn a_save_answered_once_the_editor_opened_again_leaves_it_open_and_says_what_was_saved() {
    let scratch: Scratch = scratch("editor-save-later");
    let arms = format!(
        r#"{NO_DATES}
        series.revise) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#
    );
    let (mut o, t) = over_the_fake(scripted(&scratch, &arms));
    let (state, f) = (o.state, o.state.rules.form);
    let rent = rule(&read(&t), "Rent").clone();
    o.click_on("Save");
    assert!(f.saving.get_untracked());
    state.open(Panel::Overview);
    o.sync();
    state.open(Panel::Rules);
    o.sync();
    open_editor(state, rent, None);
    o.sync();
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    // Still open on the rent, which checks itself again against the book
    // the save wrote to, and the snackbar says what was saved.
    assert_eq!(open_on(state).as_deref(), Some("Rent"));
    assert!(o.says("Mobile: saved"));
    assert!(!f.saving.get_untracked() && f.checking.get_untracked());
}

#[test]
fn a_save_the_core_refuses_is_said_and_what_the_form_shows_is_checked_again() {
    // :448-450.
    let scratch: Scratch = scratch("editor-save-refused");
    let arms = format!(
        r#"{NO_DATES}
        series.revise) printf '{{"id":%s,"error":{{"code":"stale","message":"Mobile changed since"}}}}\n' "$(id_of "$line")" ;;"#
    );
    let (mut o, _t) = over_the_fake(scripted(&scratch, &arms));
    let (state, f) = (o.state, o.state.rules.form);
    assert!(!f.checking.get_untracked());
    o.click_on("Save");
    heard_all(state);
    o.sync();
    assert_eq!(
        f.said.get_untracked(),
        Some(Said::error("Mobile changed since"))
    );
    assert!(state.rules.editor.get_untracked().is_some());
    assert!(f.checking.get_untracked() && !f.armed.get_untracked());
    pause_over(&mut o);
    until("the check is asked again", || {
        scratch.asked(REVISE).len() == 2
    });
    let asked = scratch.asked(REVISE);
    assert_eq!(
        (asked[0].get("dry_run"), &asked[1]["dry_run"]),
        (None, &json!(true))
    );
}

#[test]
fn escape_closes_an_open_list_first_and_then_the_editor() {
    let mut b = editing("Phone", "editor-escape");
    let f = b.r().form;
    // From the name, Tab goes to where the money leaves from, and Down
    // opens its list.
    f.inputs.description.focus();
    b.o.sync();
    b.o.key(NamedKey::Tab, NONE);
    b.o.key(NamedKey::ArrowDown, NONE);
    b.o.key(NamedKey::Escape, NONE);
    assert!(
        b.r().editor.get_untracked().is_some(),
        "the list closed, not the editor"
    );
    b.o.key(NamedKey::Escape, NONE);
    assert_eq!(b.r().editor.get_untracked(), None);
}

#[test]
fn the_rules_box_its_check_and_save_take_a_yearly_rule_made_again_from_its_new_start() {
    // Sophie's pick, 9/12/2026.
    let start = Instant::now();
    let mut b = Booked::high("editor-yearly-save", Panel::Rules, HIGH);
    let f = b.r().form;
    let car = yearly_rule(&b.t, "Car tax", "FREQ=YEARLY", day(2027, 3, 15));
    open_editor(b.o.state, car.clone(), None);
    b.o.sync();
    assert_eq!(f.mode.get_untracked(), Mode::Whole);
    f.start.set("29/2/2028".into());
    b.o.sync();
    b.paused(start);
    assert!(b.o.says(&format!(
        "{YEARLY_LEAP_DAY}   (was {})",
        car.current.phrase
    )));
    assert!(b.o.says(
        "from 29/2/2028: 29/2/2028   28/2/2029   28/2/2030   28/2/2031   29/2/2032   28/2/2033"
    ));
    let checked = b.taken(REVISE);
    let [dry] = &checked[..] else {
        panic!("one check: {checked:?}")
    };
    assert_eq!(
        (dry["rrule"].as_str(), dry["dtstart"].as_str()),
        (Some(YEARLY_LEAP_DAY), Some("2028-02-29"))
    );
    b.o.click_on("Save");
    let sent = b.taken(REVISE);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["rrule"], YEARLY_LEAP_DAY);
    let saved = rule(&read(&b.t), "Car tax").clone();
    assert_eq!(
        (saved.current.rrule.as_str(), saved.current.dtstart),
        (YEARLY_LEAP_DAY, day(2028, 2, 29))
    );
}
