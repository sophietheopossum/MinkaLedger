//! The occurrence editor (modules/OccurrenceEditor.qml): one occurrence of
//! a recurring payment, opened by a click on its row in UPCOMING, to record
//! as paid, to move or change, to skip, or to put back as its rule makes it
//! (:4-19). What it makes of what is typed is `model`'s.
//!
//! Where it is is Sophie's pick (7/12/2026): a card in the overview,
//! between the balance chart and UPCOMING, across the window as the QML's
//! was (shell.qml:1014-1021), so that the chart and ACCOUNTS are shorter
//! while it is open, the chart never shorter than `CHART_LEAST_H`, for
//! which UPCOMING gives way (`overview`). What it holds is the window's
//! ([`Editing`], `AppState::editing`), and it closes:
//! - after its own write, as the QML's did (:59-65);
//! - with Close (:245-250), and with "Edit rule…", which opens the rules
//!   panel on the occurrence's rule (`AppState::asked_rule`,
//!   shell.qml:158-166);
//! - when another tab or panel is opened, where the QML's stayed open under
//!   most of them (shell.qml:459);
//! - when the book is written to, whatever wrote it (her pick, 7/12/2026):
//!   ids are reused in the book, so after a write the occurrence it holds
//!   could be another rule's. A write is never sent for an occurrence held
//!   from before the book's last write.
//!
//! Only the row of a recurring payment's slot that is not in the book yet
//! opens it (`UpcomingRow::editable`, shell.qml:281-288, :1068-1076), and
//! the pointer is a hand over such a row only. A click on another such row
//! while it is open shows that occurrence; a click on the one open keeps
//! what is typed in it. For the same reason as above, a row opens nothing
//! while UPCOMING shows a projection asked for before the book's last
//! write ([`rows_are_current`]): from the write's answer until the
//! projection asked again is answered, or for as long as that is refused.
//!
//! What differs from the QML besides where it is and when it closes:
//! - the date is the kit's date field, d/M/yyyy, and is checked before
//!   Apply as before Record: the QML's Apply sent whatever was typed as
//!   `moved_to` (:110-113), which the core stores unread;
//! - the amount is the kit's money field, read as it is typed at the
//!   occurrence's scale, which its label names ("amount (GBP)"); what is
//!   wrong with it is said under it once it is entered, where the QML put
//!   the core's words on the status line at each keystroke (:78-94); Record
//!   and Apply wait until currency.list has said that scale, where the QML
//!   read the amount at 2 places until it had (services/Money.qml:44-47);
//! - errors are `warnAmber`, where the QML's status line was `red`
//!   (:206-213), and a snackbar says what was done (`AppState::confirm`);
//! - the notes of a what-if and of a chain are beside the fields, where
//!   they were under them (:187-204), so the card takes less of the chart's
//!   room;
//! - while a write is in flight a click on a row opens nothing and "Edit
//!   rule…" is off: the write's answer moves the book on, which would close
//!   the occurrence clicked, or leave the rule asked for stale;
//! - the card is md3e's outlined card, filled `surfaceRaised` as the QML's
//!   was (:46), with md3e's `line` outline where the QML's was `purple`,
//!   and its buttons are md3e's, in a button group.
//!
//! One write is in flight at a time (`saving`, :54-57): a second press
//! before the first is answered does nothing. When the core stops first,
//! the card stays open and says to check whether the change was made
//! (:254-265).
//!
//! Sizes are logical pixels; one that is the QML's has its line in
//! OccurrenceEditor.qml.

mod model;
#[cfg(test)]
mod tests;

use super::Shown;
use crate::kit::buttons;
use crate::kit::date::{DATE_W, date_field};
use crate::kit::focus::within;
use crate::kit::messages::{Said, Write, status_line, write_once};
use crate::kit::money::{Amount, labelled, labelled_money_field};
use crate::kit::rows;
use crate::model::dates::dmy;
use crate::model::reply::Occurrence;
use crate::state::{AppState, Loaded, Panel, RuleAsked};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, button_group};
pub use model::Act;
use model::{
    CHAIN, Checked, Typed, WHAT_IF, check, done, prefill, record_label, request, same_slot,
    skip_label, slot_line, what_if,
};

/// Inside the card, from its edge, and between its parts (:145-146).
const INSIDE: f32 = 12.0;
const SPACING: f32 = 8.0;
/// Between the description and the line under it.
const LINE_GAP: f32 = 2.0;
/// Between the two fields and the notes beside them (:169).
const FIELD_GAP: f32 = 8.0;
/// How wide the amount is: room for "amount (GBP)". The date is the
/// kit's date width.
const AMOUNT_W: f32 = 160.0;

/// The occurrence held, and the core's revision when it was opened.
#[derive(Clone, Debug, PartialEq)]
struct Held {
    occurrence: Occurrence,
    revision: u64,
}

/// The inputs of the editor, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The card: a field in it has the keys while it is an ancestor of what
    /// has them.
    pub card: NodeRef,
    pub date: NodeRef,
    pub amount: NodeRef,
}

/// What the occurrence editor holds, which the window keeps
/// (`AppState::editing`, the QML's `win.editing`, shell.qml:98): the
/// occurrence open, if one is, what is typed, whether a write is in flight
/// and what the status line says. Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Editing {
    held: Signal<Option<Held>>,
    /// The day the money moves, as typed.
    pub date: Signal<String>,
    /// The amount's size, as typed.
    pub amount: Signal<String>,
    /// A write is in flight (`saving`, :57).
    pub saving: Signal<bool>,
    /// What the status line says (`status`, :206-213).
    pub said: Signal<Option<Said>>,
    pub inputs: Inputs,
}

impl Editing {
    /// The editor with nothing open. Make it in the window's root.
    pub fn new() -> Editing {
        Editing {
            held: signal(None),
            date: signal(String::new()),
            amount: signal(String::new()),
            saving: signal(false),
            said: signal(None),
            inputs: Inputs {
                card: node_ref(),
                date: node_ref(),
                amount: node_ref(),
            },
        }
    }

    /// The occurrence open, if one is. Tracked.
    pub fn occurrence(self) -> Option<Occurrence> {
        self.held
            .with(|held| held.as_ref().map(|held| held.occurrence.clone()))
    }

    /// Whether an occurrence is open. Tracked.
    pub fn is_open(self) -> bool {
        self.held.with(Option::is_some)
    }
}

/// Whether UPCOMING's rows are of the book as it is: the projection they
/// come from was asked for after the book's last write (`kit::rows::current`,
/// which the payments' and the rules' lists keep too). Tracked.
pub fn rows_are_current(state: AppState) -> bool {
    rows::current(state, state.loaded.with(|loaded| loaded.projection_at))
}

/// Opens the editor on `occurrence`, the leg that speaks for a row of
/// UPCOMING, with its date and its amount's size in the fields
/// (`onOccurrenceChanged`, :67-76): the occurrence open goes, unless it is
/// this one, which keeps what is typed. Not while a write is in flight, nor
/// while the rows are of the book as it was before its last write
/// ([`rows_are_current`]).
pub fn open(state: AppState, occurrence: Occurrence) {
    let e = state.editing;
    if e.saving.get_untracked() || !untrack(|| rows_are_current(state)) {
        return;
    }
    let open_already = e.held.with_untracked(|held| {
        held.as_ref()
            .is_some_and(|held| same_slot(&held.occurrence, &occurrence))
    });
    if open_already {
        return;
    }
    let scales = state.loaded.with_untracked(Loaded::scales);
    batch(|| {
        e.date.set(dmy(occurrence.value_on));
        e.amount.set(prefill(&occurrence, &scales));
        e.said.set(None);
        e.held.set(Some(Held {
            occurrence,
            revision: state.core.revision.get_untracked(),
        }));
    });
}

/// Closes the editor, with the keys given back to the window if they were
/// in it (`dismissed`, `changed`, :39-40).
pub fn close(state: AppState) {
    let e = state.editing;
    if e.held.with_untracked(Option::is_none) {
        return;
    }
    if within(e.inputs.card) {
        state.keys.focus();
    }
    batch(|| {
        e.held.set(None);
        e.said.set(None);
    });
}

/// What the editor holds, if the book has not been written to since it was
/// opened; otherwise the editor is closed, and nothing is held.
fn current(state: AppState) -> Option<Held> {
    let held = state.editing.held.get_untracked()?;
    if held.revision == state.core.revision.get_untracked() {
        Some(held)
    } else {
        close(state);
        None
    }
}

/// Does `act` to the occurrence held, if it may be done: one write, while
/// none is in flight (`apply`, `record`, `clearOverride`, :102-141;
/// `write_once`). Once the core has done it the editor closes and a
/// snackbar says what was done; the book is asked again, so UPCOMING and
/// the chart show it. A refusal, or the core stopping first, is said on the
/// status line, and the editor stays.
pub fn act(state: AppState, act: Act) {
    let e = state.editing;
    let Some(held) = current(state) else {
        return;
    };
    let scales = state.loaded.with_untracked(Loaded::scales);
    let typed = Typed {
        date: e.date.get_untracked(),
        amount: e.amount.get_untracked(),
    };
    let checked = check(&typed, scales.known(&held.occurrence.currency));
    let Some((method, params)) = request(&held.occurrence, act, &checked) else {
        return;
    };
    let words = done(&held.occurrence, act);
    write_once(
        state,
        e.saving,
        e.said,
        Write::Change,
        method,
        params,
        move |_| {
            // The write's answer moves the book on, which closes the
            // editor first.
            if e.held.with_untracked(|now| now.as_ref() == Some(&held)) {
                close(state);
            }
            state.confirm(words);
        },
    );
}

/// "Edit rule…": the rules panel opens on the occurrence's rule, as a
/// change from its slot, and the editor closes (`openRule`,
/// shell.qml:158-166).
fn edit_rule(state: AppState) {
    if state.editing.saving.get_untracked() {
        return;
    }
    let Some(held) = current(state) else {
        return;
    };
    state.asked_rule.set(Some(RuleAsked {
        series_id: held.occurrence.series_id,
        occurrence_on: held.occurrence.occurrence_on,
        revision: held.revision,
    }));
    close(state);
    state.open(Panel::Rules);
}

/// The editor closes when another panel shows, or when the book is written
/// to.
fn close_when_left(state: AppState) {
    effect_with(move |was: Option<Panel>| {
        let now = state.panel.get();
        if was.is_some_and(|was| was != now) {
            untrack(|| close(state));
        }
        now
    });
    effect_with(move |was: Option<u64>| {
        let now = state.core.revision.get();
        if was.is_some_and(|was| was != now) {
            untrack(|| close(state));
        }
        now
    });
}

/// The editor, for the overview: md3e's outlined card, filled
/// `surfaceRaised` (:46-49), as high as what it holds, which takes no room
/// while nothing is open. Built once, as the window opens.
pub fn card(state: AppState, shown: Shown) -> Div {
    let e = state.editing;
    let held = memo(move || e.occurrence());
    let checked = memo(move || {
        held.with(|occurrence| {
            occurrence.as_ref().map(|occurrence| {
                let typed = Typed {
                    date: e.date.get(),
                    amount: e.amount.get(),
                };
                let digits = shown
                    .scales
                    .with(|scales| scales.known(&occurrence.currency));
                check(&typed, digits)
            })
        })
    });
    close_when_left(state);
    raised_card()
        .flex_none()
        .node_ref(e.inputs.card)
        .p(INSIDE - 1.0)
        .gap(SPACING)
        .dyn_style(move |s| {
            if held.with(Option::is_some) {
                s
            } else {
                s.hidden()
            }
        })
        .child(head(held))
        .child(fields(state, held, checked))
        .child(status_line(move || e.said.get()))
        .child(actions(state, held, checked))
}

/// The occurrence's description, cut with "…" when it is longer than the
/// card is wide, and under it which slot it is and what a change reaches
/// (:148-165).
fn head(held: Memo<Option<Occurrence>>) -> Div {
    let of = move |f: fn(&Occurrence) -> String| {
        move || held.with(|o| o.as_ref().map(f)).unwrap_or_default()
    };
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(LINE_GAP)
        .whitespace_nowrap()
        .child(
            ui_text(of(|o| o.description.clone()), FONT_SIZE, TEXT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(mono_text(of(slot_line), FONT_SIZE - 3.0, TEXT_FAINT))
}

/// The date the money moves and the amount's size (:167-185), and beside
/// them what a what-if's and a chain's change means (:187-204).
fn fields(state: AppState, held: Memo<Option<Occurrence>>, checked: Memo<Option<Checked>>) -> Div {
    let e = state.editing;
    let read =
        memo(move || checked.with(|c| c.as_ref().map_or(Amount::Blank, |c| c.amount.clone())));
    // Named for the occurrence's currency, and built again for one in
    // another.
    let amount = labelled_money_field(
        e.amount,
        read,
        move || held.with(|o| labelled("amount", o.as_ref().map(|o| o.currency.as_str()))),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .input_ref(e.inputs.amount)
        },
    )
    .w(AMOUNT_W);
    let note = |text: &'static str, shows: Box<dyn Fn() -> bool>| {
        div()
            .flex_none()
            .dyn_style(move |s| if shows() { s } else { s.hidden() })
            .child(ui_text(text, FONT_SIZE - 4.0, TEXT_FAINT))
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(FIELD_GAP)
        .child(
            date_field(e.date, state.today, move || {
                TextFieldStyle::new().label("date").input_ref(e.inputs.date)
            })
            .w(DATE_W),
        )
        .child(div().flex_none().child(amount))
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .min_h(FIELD_H)
                .flex()
                .flex_col()
                .justify_center()
                .gap(LINE_GAP)
                .child(note(
                    WHAT_IF,
                    Box::new(move || held.with(|o| o.as_ref().is_some_and(what_if))),
                ))
                .child(note(
                    CHAIN,
                    Box::new(move || {
                        held.with(|o| o.as_ref().is_some_and(|o| o.chain_len.is_some()))
                    }),
                )),
        )
}

/// The six buttons, in md3e's button group, in one row (:215-251): "Record
/// as paid" filled, and not there for a what-if; the rest outlined
/// (`kit::buttons`).
fn actions(state: AppState, held: Memo<Option<Occurrence>>, checked: Memo<Option<Checked>>) -> Div {
    let (e, keys) = (state.editing, state.keys);
    let is_what_if = memo(move || held.with(|o| o.as_ref().is_some_and(what_if)));
    let ready = move || checked.with(|c| c.as_ref().and_then(Checked::ready).is_some());
    let saving = move || e.saving.get();
    div().flex_none().flex().flex_row().child(dyn_view(move || {
        let what_if = is_what_if.get();
        untrack(|| {
            let mut items = Vec::new();
            if !what_if {
                items.push(
                    buttons::filled(
                        keys,
                        move || {
                            held.with(|o| o.as_ref().map(|o| record_label(e.saving.get(), o)))
                                .unwrap_or_default()
                        },
                        move || !ready() || saving(),
                    )
                    .on_click(move |_| act(state, Act::Record)),
                );
            }
            items.push(
                buttons::outlined(keys, "Apply", move || !ready() || saving())
                    .on_click(move |_| act(state, Act::Apply)),
            );
            items.push(
                buttons::outlined(
                    keys,
                    move || {
                        held.with(|o| o.as_ref().map(skip_label))
                            .unwrap_or_default()
                    },
                    saving,
                )
                .on_click(move |_| act(state, Act::Skip)),
            );
            items.push(
                buttons::outlined(keys, "Reset", saving).on_click(move |_| act(state, Act::Reset)),
            );
            items.push(
                buttons::outlined(keys, "Edit rule…", saving).on_click(move |_| edit_rule(state)),
            );
            items.push(buttons::outlined(keys, "Close", || false).on_click(move |_| close(state)));
            button_group(items)
        })
    }))
}
