//! The rules' editor: the port of modules/RuleEditor.qml and its
//! RuleImpact.qml, with the head RulesPanel.qml gave it (:850-946). It
//! opens on a rule that already has a history, in the rules panel in place
//! of the list (`super::open_editor`), and asks what the form for a new
//! recurring payment does not: whether a change corrects the rule for good
//! or applies from a date, so that the months behind it keep what they
//! were, and what happens to the payments recorded, to the adjustments
//! made, and to what the forecast says next (RuleEditor.qml:5-23).
//!
//! The core decides, the form asks. Each change is sent to
//! `series.revise` as a dry run once the typing has paused for 350 ms
//! ([`PAUSE`]), and what it answers is shown under the form (`impact`):
//! the core makes the change, reads the book as it would be, and rolls it
//! back, so what is shown is what a save does, and what stands in its way.
//! Save sends what that dry run was asked, and nothing else: a change
//! after it waits for its own (:13-18, :327-372). A save that ends the
//! current terms, removes adjustments, makes a payment fall due, gives
//! adjusted dates the new amount or leaves dates after a new end asks
//! twice, with what it will do said in `warnAmber` (:406-425). The latest
//! change from a date can be undone: a dry run first, which says what the
//! undoing will do, then the write (:457-501).
//!
//! Only the shape the forms make has its amounts and accounts edited: a
//! payment, or a chain whose hops pass the money along. A rule with legs
//! of its own is edited in its name, schedule, weekend rule and end only,
//! and says so; a chain keeps its number of stops (:20-23). The rule is
//! chosen with the kit's presets, day, weekday and custom rule, which the
//! form for a new recurring payment uses too (`kit::schedule`).
//!
//! What differs from the QML, each a default told to Sophie (8/12/2026),
//! or for the reason given:
//! - "the whole rule" and "from a date" are md3e's filter chips, and so are
//!   the next dates beside "changes from", the presets, the weekdays (Mon
//!   to Sun, where the QML wrote MO to SU), the end and the weekend rule;
//!   the adjusted dates that take the new amount are a filter chip that
//!   turns on and off, with md3e's check where the QML wrote "✓ "
//!   (RuleImpact.qml:289);
//! - the dates are the kit's date fields, shown and typed d/M/yyyy, and
//!   sent as the core writes them; a change waits until each is a date;
//! - a day of the month that is none is said under its field once it is
//!   entered, and the rule is then none, where the QML marked the field and
//!   kept the last day that was one (:227-235); monthly on the 29th, 30th
//!   or 31st is that day or the month's last, and a new yearly rule from 29
//!   February is that day or 28 February, as in the form for a new one
//!   (`model::rule`); a rule the presets read back is kept letter for
//!   letter, but for a yearly rule the preset made from the current start,
//!   which a new start for the whole rule makes again from that start, as
//!   the form for a new one would (Sophie's pick, 9/12/2026), where the
//!   QML kept `FREQ=YEARLY` (:113-124): moved to 29 February it is paid on
//!   the last day of every February, and moved from it, on the new day;
//! - an answer to a dry run asked before the latest change is not kept:
//!   the QML kept one that came after the change and before its own check
//!   was asked (:353-371), and Save could then send what was never
//!   checked. Save is also off until the check is of what the form shows;
//! - a refusal is said in `warnAmber`, where the QML's status line was
//!   `red` (:865), and so is a rule that does not expand
//!   (RuleImpact.qml:364); a write's failure starts a check again, as in
//!   the QML, and stays until the next write, where the QML's was cleared
//!   by that check (:448-450, :368), and a dry run's is said on a line of
//!   its own;
//! - Save is the filled button at all times, as the QML's stayed its
//!   primary one (:891-898): when it asks twice, it is the kit's button
//!   pressed twice in its filled form, which the first press arms and
//!   turns to "Confirm" (Sophie's pick, 9/12/2026); undo is the kit's
//!   button pressed twice, tonal and `red` while armed;
//! - the whole rule's start is a date before the form may be sent;
//! - "← all rules", Cancel and Escape are off while a write is in flight,
//!   where the QML's "← all rules" was not (RulesPanel.qml:862-866): the
//!   write's answer would land on a closed editor;
//! - the form is the panel's own box, where the QML drew one of its own
//!   inside the panel (:35-39), and the panel's box scrolls;
//! - the next dates the rule's box shows are said from the day they are
//!   from, as the QML's were, and until the core has answered for the
//!   rule as the editor opens, the box says there are none yet;
//! - an answer to Save, to undo or to undo's dry run that comes once the
//!   panel was left and the editor opened again arms nothing and closes
//!   nothing there: what was written is said in the snackbar, and the
//!   editor checks again.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! RuleEditor.qml.

pub mod impact;
pub mod model;
#[cfg(test)]
mod tests;

use super::back_to_list;
use crate::core::Reply;
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons::{self, SAVING};
use crate::kit::chips::{CHIP_GAP, chip_row, choice};
use crate::kit::date::{DATE_W, date_field};
use crate::kit::focus::back_to_the_window;
use crate::kit::messages::{RULES_NOTE, Said, Write, status_line, write_once_or};
use crate::kit::money::{Amount, labelled, labelled_money_field};
use crate::kit::pickers::{DESCRIPTION_HINT, account_picker_telling};
use crate::kit::rows::{FIELD_GAP, beside, cell, row, shown_while};
use crate::kit::schedule::{self, Off, Schedule};
use crate::model::reply::{self, Balance, REVISE, Revised, Rule, UNDO, Undo};
use crate::model::rule::{Ends, Preset, Weekday, Weekend, slots};
use crate::model::Scales;
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Loaded};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    ChipStyle, TextFieldStyle, outlined_text_field, styled_filter_chip,
};
use chrono::NaiveDate;
use impact::*;
use model::Checked;
use model::*;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;

/// What the rule's box asks.
const PREVIEW: &str = "series.preview";

/// Between the head's lines (RulesPanel.qml:858), between the button and
/// the line beside it (:861), and between the head and the form (:853).
const HEAD_LINES_GAP: f32 = 2.0;
const HEAD_GAP: f32 = 10.0;
const PARTS_GAP: f32 = 6.0;
/// Between the form's parts (RuleEditor.qml:509), between the chips of a
/// row (:526, :541), and between the impact's lines (RuleImpact.qml:27)
/// and its rows (:334).
const FORM_GAP: f32 = 8.0;
const ROW_GAP: f32 = 6.0;
const IMPACT_GAP: f32 = 4.0;
const ROWS_GAP: f32 = 12.0;

/// The editor's inputs and its box, to give the keys to and to scroll.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The form's box, which scrolls.
    pub form: NodeRef,
    pub from: NodeRef,
    pub description: NodeRef,
    pub start: NodeRef,
    pub end_on: NodeRef,
}

/// What the editor holds (`RuleEditor`'s properties, :52-74), which the
/// rules panel keeps (`Rules::form`). Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Form {
    pub mode: Signal<Mode>,
    pub from: Signal<String>,
    pub description: Signal<String>,
    pub route: Signal<Vec<Picked>>,
    pub amounts: Signal<Vec<String>>,
    /// The preset, its day or weekday, the custom rule and the weekend rule.
    pub schedule: Schedule,
    pub start: Signal<String>,
    pub ends: Signal<Ends>,
    pub end_on: Signal<String>,
    pub follow: Signal<bool>,
    /// What the rule's box was last answered (`previewDates`,
    /// `previewError`, :60-61); none while nothing is asked.
    pub previewed: Signal<Option<Previewed>>,
    /// The last dry run that is of the latest change (`check`, :64).
    pub check: Signal<Option<Dry>>,
    /// A change waits for its dry run, or the core is checking it
    /// (`checking`, :66).
    pub checking: Signal<bool>,
    /// Save, and undo, were pressed once (`armed`, `undoArmed`, :67, :70).
    pub armed: Signal<bool>,
    pub undo_armed: Signal<bool>,
    /// What undoing would do, as its dry run said (`undoCheck`, :71).
    pub undo_check: Signal<Option<Undo>>,
    /// A save or an undo, its dry run included, is in flight (`saving`,
    /// :72-74).
    pub saving: Signal<bool>,
    /// What a write, or undo's dry run, met; and what the dry run of a
    /// change met (`status`, :860-868).
    pub said: Signal<Option<Said>>,
    pub refused: Signal<Option<String>>,
    /// Every row of the impact shows (`showAllImpact`, RuleImpact.qml:30).
    pub show_all: Signal<bool>,
    pub inputs: Inputs,
    /// Bumped by each change to what the form would send: a dry run is
    /// asked for the latest only, and only its answer is kept.
    pub changes: Signal<u64>,
    /// Bumped to check again what the form would send, and to ask again for
    /// the rule's dates, when nothing in the form changed.
    nudged: Signal<u64>,
    dates_nudged: Signal<u64>,
    /// Bumped each time the rule's dates are asked: an answer to what was
    /// asked before is not kept (`previewSeq`, :62).
    dates_asked: Signal<u64>,
    /// Bumped each time the editor is filled for a rule (`load`): what a
    /// write, or undo's dry run, asked before is not this rule's to arm,
    /// to say or to close, should it answer after the panel was left and
    /// the editor opened again.
    opening: Signal<u64>,
}

impl Form {
    /// The editor as it first is, open on nothing.
    pub fn new() -> Form {
        Form {
            mode: signal(Mode::Whole),
            from: signal(String::new()),
            description: signal(String::new()),
            route: signal(Vec::new()),
            amounts: signal(Vec::new()),
            schedule: Schedule {
                preset: signal(Preset::Custom),
                day: signal(String::new()),
                weekday: signal(Weekday::Mon),
                custom: signal(String::new()),
                weekend: signal(Weekend::Leave),
                day_input: node_ref(),
                custom_input: node_ref(),
            },
            start: signal(String::new()),
            ends: signal(Ends::Never),
            end_on: signal(String::new()),
            follow: signal(true),
            previewed: signal(None),
            check: signal(None),
            checking: signal(false),
            armed: signal(false),
            undo_armed: signal(false),
            undo_check: signal(None),
            saving: signal(false),
            said: signal(None),
            refused: signal(None),
            show_all: signal(false),
            inputs: Inputs {
                form: node_ref(),
                from: node_ref(),
                description: node_ref(),
                start: node_ref(),
                end_on: node_ref(),
            },
            changes: signal(0),
            nudged: signal(0),
            dates_nudged: signal(0),
            dates_asked: signal(0),
            opening: signal(0),
        }
    }

    /// What is typed and chosen in it now, tracked.
    pub fn typed(self) -> Typed {
        let s = self.schedule;
        Typed {
            mode: self.mode.get(),
            from: self.from.get(),
            description: self.description.get(),
            route: self.route.get(),
            amounts: self.amounts.get(),
            preset: s.preset.get(),
            day: s.day.get(),
            weekday: s.weekday.get(),
            custom: s.custom.get(),
            weekend: s.weekend.get(),
            start: self.start.get(),
            ends: self.ends.get(),
            end_on: self.end_on.get(),
            follow: self.follow.get(),
        }
    }

    fn set_typed(self, typed: Typed) {
        let s = self.schedule;
        self.mode.set(typed.mode);
        self.from.set(typed.from);
        self.description.set(typed.description);
        self.route.set(typed.route);
        self.amounts.set(typed.amounts);
        s.preset.set(typed.preset);
        s.day.set(typed.day);
        s.weekday.set(typed.weekday);
        s.custom.set(typed.custom);
        s.weekend.set(typed.weekend);
        self.start.set(typed.start);
        self.ends.set(typed.ends);
        self.end_on.set(typed.end_on);
        self.follow.set(typed.follow);
    }
}

impl Default for Form {
    fn default() -> Form {
        Form::new()
    }
}

/// Fills the editor for `rule`, as a change from `on` when it was opened
/// from a payment (`load`, :145-189): what was checked, armed and said is
/// let go, and the rule's dates and the dry run are asked for afresh. Call
/// it in the batch that opens the editor.
pub fn load(state: AppState, rule: &Rule, on: Option<NaiveDate>) {
    let f = state.rules.form;
    let today = state.today.get_untracked();
    let scales = state.loaded.with_untracked(Loaded::scales);
    let typed = model::load(rule, on, today, &scales);
    batch(|| {
        f.set_typed(typed);
        f.previewed.set(None);
        f.check.set(None);
        f.armed.set(false);
        f.undo_armed.set(false);
        f.undo_check.set(None);
        f.said.set(None);
        f.refused.set(None);
        f.show_all.set(false);
        f.opening.update(|n| *n += 1);
        f.nudged.update(|n| *n += 1);
        f.dates_nudged.update(|n| *n += 1);
    });
}

/// Back to the list, from Cancel, "← all rules" or Escape, unless a write
/// is in flight (:900-908).
pub fn cancel(state: AppState) {
    let f = state.rules.form;
    if f.saving.get_untracked() {
        return;
    }
    batch(|| {
        f.armed.set(false);
        f.undo_armed.set(false);
    });
    back_to_list(state, None);
}

/// The editor, in the rules panel in place of the list while it is open:
/// built once, with the panel.
pub fn editor(state: AppState) -> Div {
    let r = state.rules;
    let f = r.form;
    let scales = state.scales();
    // What is typed, read without the rule's box's answer: the dates are
    // asked from it, and their answer is written by the effect that asks
    // (`ask_dates`), which would otherwise not hear the next change.
    let checked: Memo<Option<Checked>> = memo(move || {
        let typed = f.typed();
        let today = state.today.get();
        r.editor.with(|opened| {
            opened
                .as_ref()
                .map(|opened| scales.with(|scales| check(&opened.rule, &typed, today, scales)))
        })
    });
    let params = memo(move || {
        checked.with(|c| {
            f.previewed
                .with(|previewed| c.as_ref().and_then(|c| sendable(c, previewed.as_ref())))
        })
    });
    follows(state, checked, params);
    let open_accounts = state.open_accounts();
    div()
        .node_ref(r.inputs.editor)
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(PARTS_GAP)
        .dyn_style(move |s| {
            if r.editor.with(Option::is_some) {
                s
            } else {
                s.hidden()
            }
        })
        .child(dyn_view(move || {
            let opened = r.editor.get();
            untrack(|| match opened {
                Some(opened) => {
                    let parts = Parts {
                        state,
                        rule: Rc::new(opened.rule),
                        checked,
                        params,
                        scales,
                        open_accounts,
                    };
                    fragment(vec![head(&parts).into_view(), form(&parts).into_view()])
                }
                None => fragment(Vec::<View>::new()),
            })
        }))
}

/// What the dry runs, the rule's dates and the book written to elsewhere
/// set going (:327-398).
fn follows(state: AppState, checked: Memo<Option<Checked>>, params: Memo<Option<Value>>) {
    let f = state.rules.form;
    // The rule's dates, asked as the rule, its start, its end or its
    // weekend rule change (`refreshPreview`, :257-273, :374-377).
    let asked_dates = memo(move || checked.with(|c| c.as_ref().and_then(|c| c.preview.clone())));
    effect(move || {
        let asked = asked_dates.get();
        f.dates_nudged.get();
        untrack(|| ask_dates(state, asked));
    });
    // A dry run for each change, once the typing pauses (`scheduleCheck`,
    // :339-346): the wait for it starts over at each change.
    let waiting: Rc<Cell<Option<Timeout>>> = Rc::default();
    effect(move || {
        params.with(|_| ());
        f.nudged.get();
        untrack(|| schedule(state, &waiting, params));
    });
    // Something else wrote to the book while the editor is open: the last
    // check is of a book that is gone, so it is asked again, and so are the
    // dates; an undo armed is let go (:380-398).
    effect_with(move |before: Option<u64>| {
        let now = state.core.revision.get();
        if before.is_some_and(|before| before != now) {
            untrack(|| book_changed(state));
        }
        now
    });
    // A new check shows the first rows of its impact (RuleImpact.qml:31).
    effect(move || {
        f.check.with(|_| ());
        untrack(|| f.show_all.set(false));
    });
}

/// Asks the core for the rule's dates (`refreshPreview`, :257-273), or
/// lets the last answer go when there is nothing to ask. Only the answer
/// to the last question is kept, and a refusal is the rule's box's to say,
/// not the header's (:270-276).
fn ask_dates(state: AppState, asked: Option<Value>) {
    let f = state.rules.form;
    let ticket = f.dates_asked.get_untracked() + 1;
    f.dates_asked.set(ticket);
    let Some(asked) = asked else {
        f.previewed.set(None);
        return;
    };
    if state.rules.editor.with_untracked(Option::is_none) {
        return;
    }
    state.quiet(PREVIEW, asked, move |answer| {
        if f.dates_asked.get_untracked() != ticket {
            return;
        }
        let previewed = match answer {
            Ok(answer) => {
                slots(&answer).ok_or_else(|| format!("{PREVIEW}: the answer does not read"))
            }
            Err(failed) => Err(failed.to_string()),
        };
        f.previewed.set(Some(previewed));
    });
}

/// A change to what the form would send, or a reason to check it again
/// (`scheduleCheck`, :339-346): Save and undo are disarmed, and the dry
/// run waits [`PAUSE`] for the next change before it is asked. While the
/// editor is closed nothing waits.
fn schedule(state: AppState, waiting: &Rc<Cell<Option<Timeout>>>, params: Memo<Option<Value>>) {
    let f = state.rules.form;
    if let Some(running) = waiting.take() {
        running.cancel();
    }
    let open = state.rules.editor.with_untracked(Option::is_some);
    let change = f.changes.get_untracked() + 1;
    batch(|| {
        f.changes.set(change);
        f.armed.set(false);
        f.undo_armed.set(false);
        f.checking.set(open);
    });
    if open {
        waiting.set(Some(set_timeout(PAUSE, move || {
            run_check(state, change, params)
        })));
    }
}

/// The pause after `change` is over (`runCheck`, :347-372): the core is
/// asked, as a dry run and quietly, what the form would send, once it is
/// complete; until then there is no check.
fn run_check(state: AppState, change: u64, params: Memo<Option<Value>>) {
    let f = state.rules.form;
    if f.changes.get_untracked() != change {
        return;
    }
    match untrack(|| params.get()) {
        None => batch(|| {
            f.check.set(None);
            f.refused.set(None);
            f.checking.set(false);
        }),
        Some(params) => {
            let mut asked = params.clone();
            asked["dry_run"] = json!(true);
            state.quiet(REVISE, asked, move |answer| {
                dry_ran(state, change, params, answer)
            });
        }
    }
}

/// The core answered the dry run of `change`, which asked `params`. An
/// answer to a change that is not the latest is let go: the latest has a
/// dry run of its own to come. A refusal of what is typed is the form's
/// to say, not the header's (:356-358).
pub(crate) fn dry_ran(state: AppState, change: u64, params: Value, answer: Reply) {
    let f = state.rules.form;
    if f.changes.get_untracked() != change {
        return;
    }
    let read = answer
        .map_err(|failed| failed.to_string())
        .and_then(|answer| reply::revision(&answer).map_err(|why| why.to_string()));
    batch(|| {
        f.checking.set(false);
        match read {
            Ok(revision) => {
                f.refused.set(None);
                f.check.set(Some(Dry { params, revision }));
            }
            Err(words) => {
                f.refused.set(Some(words));
                f.check.set(None);
            }
        }
    });
}

/// The book was written to while the editor is open, by something else
/// (`onRevisionChanged`, :390-397).
fn book_changed(state: AppState) {
    let f = state.rules.form;
    if state.rules.editor.with_untracked(Option::is_none) || f.saving.get_untracked() {
        return;
    }
    batch(|| {
        f.undo_armed.set(false);
        f.undo_check.set(None);
        f.dates_nudged.update(|n| *n += 1);
        f.nudged.update(|n| *n += 1);
    });
}

/// A write's answer came after the editor was opened again, on another
/// rule or the same: what was done is said in the snackbar, and the
/// editor, open on the book as it was, checks again.
fn answered_elsewhere(state: AppState, note: String) {
    state.confirm_for(note, RULES_NOTE);
    book_changed(state);
}

/// Saves what the last dry run checked (`save`, :433-455), when Save may
/// be pressed: one write, with the confirmations Save pressed twice gave.
/// Once it is written the editor goes back to the list and a snackbar says
/// what was done; a refusal, or the core stopping first, is said, the
/// editor stays, and what it shows is checked again (:448-450).
fn save(state: AppState, params: Memo<Option<Value>>) {
    let f = state.rules.form;
    let Some(dry) = f.check.get_untracked() else {
        return;
    };
    let ready = untrack(|| params.with(|params| {
        can_save(
            params.as_ref(),
            Some(&dry),
            f.checking.get_untracked(),
            f.saving.get_untracked(),
        )
    }));
    if !ready {
        return;
    }
    let description = dry.revision.after.description.clone();
    let opening = f.opening.get_untracked();
    write_once_or(
        state,
        f.saving,
        f.said,
        REVISE,
        save_params(&dry),
        move |answer| {
            let note = reply::revision(&answer)
                .map(|revision| note_from(&revision))
                .unwrap_or_else(|_| format!("{description}: saved"));
            if f.opening.get_untracked() != opening {
                return answered_elsewhere(state, note);
            }
            f.armed.set(false);
            back_to_list(state, Some(note));
        },
        move |failed| {
            if f.opening.get_untracked() != opening {
                return;
            }
            f.armed.set(false);
            f.said.set(Some(Said::error(Write::Change.failed(&failed))));
            f.nudged.update(|n| *n += 1);
        },
    );
}

/// Undo pressed the first time (`undo`, :457-471): the core is asked what
/// undoing the latest change would do, and undo is armed once it has said.
fn undo_check(state: AppState, rule: &Rule) {
    let f = state.rules.form;
    if f.saving.get_untracked() {
        return;
    }
    let today = state.today.get_untracked();
    let opening = f.opening.get_untracked();
    batch(|| {
        f.saving.set(true);
        f.said.set(None);
    });
    state.request(UNDO, undo_params(rule, today, None), move |answer| {
        let read = answer
            .map_err(|failed| failed.to_string())
            .and_then(|answer| reply::undo(&answer).map_err(|why| why.to_string()));
        batch(|| {
            f.saving.set(false);
            if f.opening.get_untracked() != opening {
                return;
            }
            match read {
                Ok(undo) => {
                    f.undo_check.set(Some(undo));
                    f.undo_armed.set(true);
                }
                Err(words) => f.said.set(Some(Said::error(words))),
            }
        });
    });
}

/// Undo pressed again (:472-483): the latest change is undone, confirming
/// what falls due if the dry run said something would.
fn undo_write(state: AppState, rule: Rc<Rule>) {
    let f = state.rules.form;
    let Some(undo) = f.undo_check.get_untracked() else {
        return;
    };
    let today = state.today.get_untracked();
    let note = undone_note(&rule);
    let opening = f.opening.get_untracked();
    write_once_or(
        state,
        f.saving,
        f.said,
        UNDO,
        undo_params(&rule, today, Some(&undo)),
        move |_| {
            if f.opening.get_untracked() != opening {
                return answered_elsewhere(state, note);
            }
            back_to_list(state, Some(note));
        },
        move |failed| {
            if f.opening.get_untracked() != opening {
                return;
            }
            f.undo_armed.set(false);
            f.said.set(Some(Said::error(Write::Change.failed(&failed))));
        },
    );
}

/// A change from `from`, which the core offered where the whole rule
/// cannot change (`changeFrom`, :332-338).
fn change_from(state: AppState, from: NaiveDate) {
    let f = state.rules.form;
    batch(|| {
        f.from.set(crate::model::dates::dmy(from));
        f.mode.set(Mode::From);
    });
}

/// What the editor's parts are built from, for the rule it is open on.
struct Parts {
    state: AppState,
    rule: Rc<Rule>,
    checked: Memo<Option<Checked>>,
    params: Memo<Option<Value>>,
    scales: Memo<Scales>,
    open_accounts: Memo<Vec<Balance>>,
}

impl Parts {
    /// What `of` makes of what the editor makes of what is typed, tracked.
    fn of<T: Default>(&self, of: impl Fn(&Checked) -> T + 'static) -> impl Fn() -> T + 'static {
        let checked = self.checked;
        move || checked.with(|c| c.as_ref().map(&of).unwrap_or_default())
    }
}

/// The head (RulesPanel.qml:856-907): "← all rules", the rule's name and
/// what it has done, and the terms it had before each change, which the
/// form does not show.
fn head(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let rule = p.rule.clone();
    let earlier = untrack(|| p.scales.with(|scales| earlier_lines(&p.rule, scales)));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(HEAD_LINES_GAP)
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(HEAD_GAP)
                .child(
                    div().flex_none().child(
                        buttons::outlined(state.keys, ALL_RULES, move || f.saving.get())
                            .on_click(move |_| cancel(state)),
                    ),
                )
                .child(
                    ui_text(
                        move || head_line(&rule, state.today.get()),
                        FONT_SIZE - 3.0,
                        TEXT_FAINT,
                    )
                    .flex_1()
                    .min_w(0.0_f32),
                ),
        )
        .children(
            earlier
                .into_iter()
                .map(|line| mono_text(line, FONT_SIZE - 4.0, TEXT_FAINT)),
        )
}

/// The form, in a box that scrolls (:503-916).
fn form(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let rule = p.rule.clone();
    let what_if = what_if(&rule);
    div()
        .node_ref(f.inputs.form)
        .flex_1()
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .pr(SCROLLBAR_ZONE)
        .flex()
        .flex_col()
        .gap(FORM_GAP)
        .child(
            ui_text(title(&rule), FONT_SIZE - 2.0, if what_if { PURPLE } else { TEXT_MUTED })
                .whitespace_nowrap()
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(modes(p))
        .child(from_row(p))
        .child(ui_text(
            {
                let rule = rule.clone();
                let checked = p.checked;
                move || {
                    let typed = f.typed();
                    let today = state.today.get();
                    checked.with(|c| {
                        c.as_ref()
                            .map(|c| explanation(&rule, &typed, c, today))
                            .unwrap_or_default()
                    })
                }
            },
            FONT_SIZE - 4.0,
            TEXT_FAINT,
        ))
        .child(
            outlined_text_field(
                f.description,
                TextFieldStyle::new()
                    .label(description_label(&rule))
                    .placeholder(DESCRIPTION_HINT)
                    .input_ref(f.inputs.description),
            )
            .w_full(),
        )
        .child(money(p))
        .child(schedule::presets(state.keys, f.schedule, &off(f)))
        .child(schedule::day_or_weekday(
            state.keys,
            f.schedule,
            memo(p.of(|c| c.day_refusal)),
            &off(f),
        ))
        .child(schedule::custom(f.schedule))
        .child(start_and_end(p))
        .child(schedule::weekend_row(state.keys, f.schedule.weekend, &off(f)))
        .child(rule_box(p))
        .child(impact(p))
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || f.checking.get()))
                .child(ui_text(CHECKING, FONT_SIZE - 4.0, TEXT_FAINT)),
        )
        .child(status_line(move || f.refused.get().map(Said::error)))
        .child(status_line(move || f.said.get()))
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || f.armed.get()))
                .child(warning_text(move || {
                    let sentence = f.check.with(|check| {
                        check
                            .as_ref()
                            .map(|dry| arm_sentence(&dry.revision, f.follow.get()))
                            .unwrap_or_default()
                    });
                    format!("Confirm: {sentence}")
                })),
        )
        .child({
            let rule = rule.clone();
            let scales = p.scales;
            div()
                .flex_none()
                .dyn_style(shown_while(move || f.undo_armed.get()))
                .child(warning_text(move || {
                    let sentence = f.undo_check.with(|undo| {
                        undo.as_ref()
                            .map(|undo| scales.with(|scales| undo_sentence(undo, &rule, scales)))
                            .unwrap_or_default()
                    });
                    format!("Undo the change: {sentence}?")
                }))
        })
        .child(buttons_row(p))
}

/// While a write is in flight the chips are off.
fn off(f: Form) -> Off {
    Rc::new(move || f.saving.get())
}

/// A line said in `warnAmber`, `fontSize - 2`, as Save's and undo's
/// confirmations are (:869-886).
fn warning_text(text: impl Fn() -> String + 'static) -> Text {
    ui_text(text, FONT_SIZE - 2.0, WARN_AMBER)
}

/// The two ways a change is made, for a rule of the book's own (:523-539).
fn modes(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let off = off(f);
    let pick = |label: String, mode: Mode| {
        let off = off.clone();
        choice(
            state.keys,
            label,
            move || f.mode.get() == mode,
            move || f.mode.set(mode),
            move || off(),
        )
    };
    let whole = whole_label(&p.rule, state.today.get_untracked());
    chip_row(ROW_GAP)
        .dyn_style({
            let what_if = what_if(&p.rule);
            move |s| if what_if { s.hidden() } else { s }
        })
        .child(pick(whole, Mode::Whole))
        .child(pick(FROM_LABEL.to_owned(), Mode::From))
}

/// The day a change starts from, and the next three dates the current
/// terms make, the first "(next)" (:540-568).
fn from_row(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let off = off(f);
    let field = date_field(f.from, state.today, move || {
        TextFieldStyle::new()
            .label(CHANGES_FROM)
            .input_ref(f.inputs.from)
    })
    .w(DATE_W);
    let quick = dates_ahead(&p.rule)
        .into_iter()
        .take(QUICK_DATES)
        .enumerate()
        .map(|(at, on)| {
            let off = off.clone();
            beside(choice(
                state.keys,
                quick_label(at, on),
                move || f.from.with(|from| crate::model::dates::typed(from) == Some(on)),
                move || f.from.set(crate::model::dates::dmy(on)),
                move || off(),
            ))
        })
        .collect::<Vec<_>>();
    schedule::wrapping_row()
        .column_gap(CHIP_GAP)
        .dyn_style(shown_while(move || f.mode.get() == Mode::From))
        .child(field)
        .children(quick)
}

/// The money (:598-671): for a rule of two legs a hop, a row to each hop,
/// with where it leaves from, "from" or "via", and how much it sends; then
/// where it ends up, "to", beside which a chain says it keeps its stops,
/// and a chain's route by name. For a rule with legs of its own, why they
/// cannot be edited here, in `warnAmber`, and its legs, in monospace.
fn money(p: &Parts) -> Div {
    let f = p.state.rules.form;
    let rule = p.rule.clone();
    let column = div().flex_none().flex().flex_col().gap(FIELD_GAP);
    if !rule.two_leg {
        let legs = untrack(|| p.scales.with(|scales| legs_line(&rule, scales)));
        return column
            .children(
                rule.editable
                    .reason
                    .clone()
                    .map(|reason| ui_text(reason, FONT_SIZE - 3.0, WARN_AMBER)),
            )
            .child(mono_text(legs, FONT_SIZE - 3.0, TEXT_MUTED));
    }
    let hops = rule.current.hops.len();
    let chained = hops > 1;
    let rows = (0..hops).map(|at| {
        let word = if at == 0 { "from" } else { "via" };
        row()
            .child(cell(60.0, picker(p, at, word, at > 0)))
            .child(cell(40.0, amount_field(p, at)))
    });
    let to = row()
        .child(cell(60.0, picker(p, hops, "to", false)))
        .child(cell(
            40.0,
            beside(if chained {
                ui_text(CHAIN_NOTE, FONT_SIZE - 4.0, TEXT_FAINT)
            } else {
                ui_text("", FONT_SIZE - 4.0, TEXT_FAINT)
            }),
        ));
    let open = p.open_accounts;
    let route = div()
        .flex_none()
        .dyn_style({
            move |s| if chained { s } else { s.hidden() }
        })
        .child(
            ui_text(
                move || {
                    let choices = open.with(|open| choices(open, &rule, false));
                    f.route.with(|route| route_names(route, &choices))
                },
                FONT_SIZE - 3.0,
                TEXT,
            )
            .whitespace_nowrap()
            .min_w(0.0_f32)
            .text_ellipsis(),
        );
    column.children(rows).child(to).child(route)
}

/// The picker of the account at `at` on the route, `word` its label,
/// offering for a stop on the way, `passing`, those money can sit in
/// (:625-631, :646-652). It writes what is chosen into the form, and
/// shows what the form holds.
fn picker(p: &Parts, at: usize, word: &'static str, passing: bool) -> Div {
    let f = p.state.rules.form;
    let start = f
        .route
        .with_untracked(|route| route.get(at).copied().unwrap_or_default());
    let (account, untaken) = (signal(start.account), signal(start.untaken));
    let edit = move |change: &dyn Fn(&mut Picked)| {
        let next = f.route.with_untracked(|route| {
            let mut next = route.clone();
            if let Some(picked) = next.get_mut(at) {
                change(picked);
            }
            next
        });
        f.route.set_if_changed(next);
    };
    effect(move || {
        let held = f.route.with(|route| route.get(at).and_then(|picked| picked.account));
        untrack(|| account.set_if_changed(held));
    });
    effect(move || {
        let chosen = account.get();
        untrack(|| edit(&|picked: &mut Picked| picked.account = chosen));
    });
    effect(move || {
        let searching = untaken.get();
        untrack(|| edit(&|picked: &mut Picked| picked.untaken = searching));
    });
    let (rule, open) = (p.rule.clone(), p.open_accounts);
    account_picker_telling(
        move || open.with(|open| choices(open, &rule, passing)),
        account,
        untaken,
        node_ref(),
        TextFieldStyle::new().label(word),
    )
    .w_full()
}

/// The amount hop `at` sends, "amount (GBP)" for the first and "then sends
/// (GBP)" for the rest (:632-639). It writes what is typed into the form,
/// and shows what the form holds.
fn amount_field(p: &Parts, at: usize) -> Div {
    let f = p.state.rules.form;
    let typed = signal(
        f.amounts
            .with_untracked(|amounts| amounts.get(at).cloned().unwrap_or_default()),
    );
    effect(move || {
        let held = f.amounts.with(|amounts| amounts.get(at).cloned().unwrap_or_default());
        untrack(|| typed.set_if_changed(held));
    });
    effect(move || {
        let text = typed.get();
        untrack(|| {
            let next = f.amounts.with_untracked(|amounts| {
                let mut next = amounts.clone();
                if let Some(amount) = next.get_mut(at) {
                    *amount = text;
                }
                next
            });
            f.amounts.set_if_changed(next);
        });
    });
    let checked = p.checked;
    let read = memo(move || {
        checked.with(|c| {
            c.as_ref()
                .and_then(|c| c.amounts.get(at).cloned())
                .unwrap_or(Amount::Blank)
        })
    });
    let currency = p.rule.currency.clone();
    let word = if at == 0 { "amount" } else { "then sends" };
    labelled_money_field(
        typed,
        read,
        move || labelled(word, currency.as_deref()),
        |label| TextFieldStyle::new().label(label),
    )
    .w_full()
}

/// The whole rule's start, the end and its last payment (:734-778): the
/// start shows for a change to the whole rule, and is off where a change
/// from a date fixed it; a rule ends never or on a date.
fn start_and_end(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let movable = p.rule.editable.start;
    let start_label = start_label(&p.rule, state.today.get_untracked());
    let start = div()
        .flex_none()
        .dyn_style(shown_while(move || f.mode.get() == Mode::Whole))
        .child(
            date_field(f.start, state.today, move || {
                TextFieldStyle::new()
                    .label(start_label.clone())
                    .input_ref(f.inputs.start)
                    .disabled_when(move || !movable)
            })
            .w(DATE_W),
        );
    let end_on = div()
        .flex_none()
        .dyn_style(shown_while(move || f.ends.get() == Ends::OnDate))
        .child(
            date_field(f.end_on, state.today, move || {
                TextFieldStyle::new()
                    .label(schedule::LAST_PAYMENT)
                    .input_ref(f.inputs.end_on)
            })
            .w(DATE_W),
        );
    schedule::wrapping_row()
        .child(start)
        .children(schedule::end_choices(
            state.keys,
            f.ends,
            &[Ends::Never, Ends::OnDate],
            &off(f),
        ))
        .child(end_on)
}

/// The rule as it is written, the current terms' words for theirs, and its
/// next dates (:805-840).
fn rule_box(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let rule = p.rule.clone();
    let checked = p.checked;
    let dates = memo(move || {
        let today = state.today.get();
        checked.with(|c| {
            c.as_ref().map(|c| f.previewed.with(|previewed| dates_line(c, previewed.as_ref(), today)))
        })
    });
    schedule::rule_box(
        move || {
            checked.with(|c| c.as_ref().map(|c| rule_line(&rule, c)).unwrap_or_default())
        },
        move || dates.with(|dates| dates.as_ref().map(|(line, _)| line.clone()).unwrap_or_default()),
        move || dates.with(|dates| dates.as_ref().is_some_and(|(_, warned)| *warned)),
    )
}

/// What the last dry run says the change does (RuleImpact.qml), while
/// there is one.
fn impact(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let (rule, scales) = (p.rule.clone(), p.scales);
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(IMPACT_GAP)
        .dyn_style(shown_while(move || f.check.with(Option::is_some)))
        .child(dyn_view(move || {
            let check = f.check.get();
            let (mode, all, today) = (f.mode.get(), f.show_all.get(), state.today.get());
            let rule = rule.clone();
            untrack(move || match check {
                Some(dry) => scales.with(|scales| {
                    let seen = Seen {
                        state,
                        rule: &rule,
                        scales,
                        today,
                        mode,
                        all,
                    };
                    fragment(impact_lines(&seen, &dry.revision))
                }),
                None => fragment(Vec::<View>::new()),
            })
        }))
}

/// What the impact is drawn for.
struct Seen<'a> {
    state: AppState,
    rule: &'a Rule,
    scales: &'a Scales,
    today: NaiveDate,
    mode: Mode,
    all: bool,
}

/// The impact's lines, each where RuleImpact.qml put it.
fn impact_lines(seen: &Seen<'_>, c: &reply::Revision) -> Vec<View> {
    let (state, f) = (seen.state, seen.state.rules.form);
    let (rule, scales) = (seen.rule, seen.scales);
    let small = |text: String, hex: u32| ui_text(text, FONT_SIZE - 3.0, hex).into_view();
    let mut lines: Vec<View> = Vec::new();
    // The mode, `purple` for a change that splits the rule (:164-172).
    let split = c.mode == Revised::Split;
    lines.push(
        ui_text(
            mode_line(c, rule, seen.today, seen.mode),
            FONT_SIZE - 2.0,
            if split { PURPLE } else { TEXT },
        )
        .into_view(),
    );
    // Before and after (:174-186), and the seam (:188-197).
    lines.extend(
        change_lines(c, rule, scales)
            .into_iter()
            .map(|line| mono_text(line, FONT_SIZE - 3.0, TEXT_MUTED).into_view()),
    );
    if let Some(seam) = seam_line(c, rule, scales) {
        lines.push(mono_text(seam, FONT_SIZE - 3.0, TEXT_FAINT).into_view());
    }
    // What stands in the way (:199-249).
    if let Some(refused) = refusal_line(c) {
        lines.push(ui_text(refused, FONT_SIZE - 2.0, WARN_AMBER).into_view());
    }
    if let Some(recorded) = recorded_line(c) {
        let mut line = div()
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .gap(FIELD_GAP)
            .child(
                ui_text(recorded, FONT_SIZE - 3.0, WARN_AMBER)
                    .whitespace_nowrap()
                    .min_w(0.0_f32)
                    .text_ellipsis(),
            );
        if let Some((from, label)) = suggestion(c) {
            line = line.child(
                div().flex_none().child(
                    buttons::outlined(state.keys, label, move || f.saving.get())
                        .on_click(move |_| change_from(state, from)),
                ),
            );
        }
        lines.push(line.into_view());
    }
    for warned in [dropped_line(c), due_line(c)].into_iter().flatten() {
        lines.push(small(warned, WARN_AMBER));
    }
    // Where adjustments go (:251-280).
    if let Some(carried) = carried_line(c) {
        lines.push(small(carried, TEXT_MUTED));
    }
    for faint in [left_behind_line(c), left_on_old_dates_line(c)]
        .into_iter()
        .flatten()
    {
        lines.push(small(faint, TEXT_FAINT));
    }
    // Amends saved at the old price (:282-322).
    if let (Some(label), Some(dates)) = (follow_label(c), follow_dates(c)) {
        let chip = styled_filter_chip(
            label,
            Binding::new(move || f.follow.get(), move |on: bool| f.follow.set(on)),
            ChipStyle::new().disabled_when(move || f.saving.get()),
        )
        .on_focus_change(back_to_the_window(state.keys));
        lines.push(
            chip_row(ROW_GAP)
                .child(chip)
                .child(ui_text(dates, FONT_SIZE - 3.0, TEXT_FAINT))
                .into_view(),
        );
    }
    for faint in [keep_line(c, rule, scales), dormant_line(c)]
        .into_iter()
        .flatten()
    {
        lines.push(small(faint, TEXT_FAINT));
    }
    // The next twelve months (:324-358): the first rows, and "+N more".
    let rows = impact_rows(c, rule, scales);
    if !rows.is_empty() {
        lines.push(ui_text(IMPACT_HEAD, FONT_SIZE - 4.0, TEXT_MUTED).into_view());
        let shown = if seen.all { rows.len() } else { rows.len().min(SHOWN) };
        let hidden = rows.len() - shown;
        let mut flow = div()
            .flex_none()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .column_gap(ROWS_GAP)
            .row_gap(IMPACT_GAP)
            .children(rows.into_iter().take(shown).map(|(sign, text)| {
                let hex = match sign {
                    Sign::New => OK_GREEN,
                    Sign::Gone => WARN_AMBER,
                    Sign::Changed => TEXT,
                };
                mono_text(text, FONT_SIZE - 3.0, hex).whitespace_nowrap()
            }));
        if hidden > 0 {
            flow = flow.child(
                div()
                    .flex_none()
                    .cursor(CursorIcon::Pointer)
                    .on_click(move |_| f.show_all.set(true))
                    .child(ui_text(more(hidden), FONT_SIZE - 3.0, PURPLE)),
            );
        }
        lines.push(flow.into_view());
    }
    // A stored rule that does not expand (:359-367).
    if let Some(broken) = before_error_line(c) {
        lines.push(small(broken, WARN_AMBER));
    }
    lines
}

/// Save, Cancel and, for a rule changed before, undo (:888-915).
fn buttons_row(p: &Parts) -> Div {
    let (state, f) = (p.state, p.state.rules.form);
    let params = p.params;
    let can = memo(move || {
        let (checking, saving) = (f.checking.get(), f.saving.get());
        f.check.with(|check| {
            params.with(|params| can_save(params.as_ref(), check.as_ref(), checking, saving))
        })
    });
    let idle = memo(move || {
        f.check
            .with(|check| save_label(false, false, check.as_ref().map(|dry| &dry.revision)))
    });
    let arming = memo(move || {
        let follow = f.follow.get();
        f.check.with(|check| {
            check
                .as_ref()
                .is_some_and(|dry| needs_arm(&dry.revision, follow))
        })
    });
    let save_button = div().flex_none().child(dyn_view(move || {
        let (saving, arming, idle) = (f.saving.get(), arming.get(), idle.get());
        untrack(|| {
            if saving {
                buttons::filled(state.keys, SAVING, || true)
            } else if arming {
                arming_button(
                    Arming::new(idle, CONFIRM)
                        .filled(state.keys)
                        .disabled_when(move || !can.get()),
                    f.armed,
                    move || save(state, params),
                )
            } else {
                buttons::submit(
                    state.keys,
                    idle,
                    move || !can.get(),
                    move || save(state, params),
                )
            }
        })
    }));
    let cancel_button = div().flex_none().child(
        buttons::outlined(state.keys, CANCEL, move || f.saving.get())
            .on_click(move |_| cancel(state)),
    );
    let mut row = div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .child(save_button)
        .child(cancel_button);
    if changed_before(&p.rule) && !what_if(&p.rule) {
        let (checked_rule, written_rule) = (p.rule.clone(), p.rule.clone());
        let flip = Binding::new(
            move || f.undo_armed.get(),
            move |arm: bool| {
                if arm {
                    undo_check(state, &checked_rule);
                } else {
                    f.undo_armed.set(false);
                }
            },
        );
        row = row.child(div().flex_none().child(arming_button(
            Arming::new(undo_label(&p.rule), SURE).disabled_when(move || f.saving.get()),
            flip,
            move || undo_write(state, written_rule.clone()),
        )));
    }
    row
}
