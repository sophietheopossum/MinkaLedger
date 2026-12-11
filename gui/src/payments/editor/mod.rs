//! The payments' editor (modules/PaymentsPanel.qml:209-399, :748-956): a
//! payment, opened by its row's ✎ in the pane beside the list, to correct
//! its date, its words, its accounts and its amounts, or to delete. What
//! it makes of the payment and of what is typed is `model`'s.
//!
//! As it opens the fields are filled from the row the list holds (`edit`,
//! :255-286), and from nothing else, so a payment opened while another is
//! half typed takes its place (:210-211). What it holds is the window's
//! (`Payments::edit`), and stays while another tab shows, as the pane
//! does. A payment of the payment form's shape, one leg out and one in
//! besides a conversion's own, has every field; another, a split say, has
//! only its date and words, and the editor says why (:877-887). Across two
//! currencies what arrived is asked for, with the rate the two amounts
//! make beside it (:838-875). A money field whose currency changes is
//! emptied, so that it is typed again before Save: the amount when FROM
//! changes currency, what arrives when TO does (Sophie's answer,
//! 10/12/2026; `model::empties`). As FROM's change makes a payment in one
//! currency a conversion, what arrives takes the amount, which in one
//! currency is what arrived (`model::emptied`); and while either field
//! holds no amount, it is the one named beside what arrives, in the
//! rate's place (`model::to_enter`). Save sends `txn.update` with what is
//! changed and the legs restated, or none for another shape (`model`),
//! and Enter in the date, the amount, the description and what arrives
//! saves (:794, :805, :814, :852), and so does Ctrl+Enter anywhere in the
//! pane, where the QML had no such key. Once saved the pane closes, a
//! payment the search no longer finds is kept where it was in the list
//! (`payments::saved`, :384-399), and a snackbar says so. Delete is the
//! kit's button pressed twice (`kit::arm`), and says while armed what
//! deleting does, the links it breaks counted (:912-954); once the core
//! has deleted the payment the pane closes and a snackbar says so.
//!
//! What differs from the QML, each a default told to Sophie (10/12/2026),
//! or for the reason given:
//! - the fields are the kit's: the date field, d/M/yyyy, which the core is
//!   handed as 2026-12-07 (`kit::date`), where the QML's took ISO typed
//!   (:788-795); the money fields, read in this process at their account's
//!   scale, with what is wrong under the field once it is entered
//!   (`kit::money`), where the QML asked the core at each keystroke and
//!   put its words in the pane in `red` (:318-361, :889-897); the
//!   description and account pickers (`kit::pickers`);
//! - FROM and TO offer the payment's own accounts too when one is hidden
//!   (`model::accounts_offered`);
//! - Save waits for the scale of FROM's and TO's currencies, for the date
//!   to be a date and the words to be more than spaces (`model::check`);
//! - Delete is in the error colours, `warnAmber`: outlined, filled once
//!   armed (`Arming::warning`), where the QML's was a plain button whose
//!   words alone changed (:912-924); it is disarmed by closing, by another
//!   payment or the thread opened, and by Save as it is sent, where the
//!   QML's Save disarmed it only by closing the editor once saved (:387);
//! - what the core refuses, and what the kit says when the core stops
//!   before it answers (`kit::messages::Write::Change`), are on the
//!   panel's status line in `warnAmber`, where the QML put a refusal in
//!   the pane in `red` (:306, :386, :889-897) and the core stopping on its
//!   own status line (:105-110); and a snackbar says what was saved or
//!   deleted, where the QML said nothing;
//! - a new date the core refuses because it would turn one of the
//!   payment's links round, so that it ran backwards in time, is said in
//!   the window's words, naming the link and both days d/M/yyyy, and not
//!   in the header as well (`kit::redate`; Sophie's answer, 11/12/2026),
//!   where the QML shows the core's own words in the pane, its days
//!   2026-12-10 (:384-386);
//! - the pane scrolls when it is too short for what it holds.
//!
//! One write is in flight at a time (`Payments::saving`, shared with "Link
//! N" and the thread's unlink): a second Save or Delete before the first is
//! answered does nothing, and neither does Cancel, nor closing the pane.
//! Nor do Save, Delete, Enter and Ctrl+Enter while a look at the book is
//! checking the payment open (`payments::look`), which closes the pane if
//! the book's payment of that id is no longer the one opened, nor while a
//! write another tab sent is in flight (`Payments::elsewhere`).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! PaymentsPanel.qml.

pub mod model;
#[cfg(test)]
mod tests;

use super::model::Pane;
use super::pane::{edit_title, head};
use super::{close_pane, deleted, keeping, saved, write_own, write_own_or};
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons;
use crate::kit::date::{DATE_W, date_field};
use crate::kit::focus::ctrl_enter;
use crate::kit::money::{labelled, labelled_money_field};
use crate::kit::pickers::{
    Suggesting, account_picker_telling, asking, description_picker, offered,
};
use crate::kit::redate;
use crate::kit::rows::{FIELD_GAP, FLOATED_LABEL, cell, line, row, shown_while};
use crate::model::Scales;
use crate::model::reply::{self, Balance, Txn};
use crate::state::{AppState, Loaded};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;
use model::Checked;
use model::*;
use serde_json::json;
use std::rc::Rc;

/// Between the editor's lines (:764), between the two lines beside what
/// arrives (:857), and between the buttons' lines when they wrap.
const SPACING: f32 = 6.0;
const RATE_GAP: f32 = 1.0;
const WRAPPED_GAP: f32 = 4.0;
/// How wide what arrives is: room for "arrives as (EUR)", as the payment
/// form's, where the QML's was 118 (:847).
const ARRIVES_W: f32 = 150.0;

/// The editor's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    pub date: NodeRef,
    pub amount: NodeRef,
    pub description: NodeRef,
    pub from: NodeRef,
    pub to: NodeRef,
    pub arrives: NodeRef,
}

/// What the editor holds (`Payments::edit`), which the window keeps while
/// it is open: the payment as the list had it when it was opened, what is
/// typed, each as its field holds it, the accounts chosen, and whether
/// Delete is armed. Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Edit {
    /// The payment opened, as its row was (`edit(row)`, :257).
    pub held: Signal<Option<Txn>>,
    pub date: Signal<String>,
    pub amount: Signal<String>,
    pub description: Signal<String>,
    pub from: Signal<Option<i64>>,
    pub to: Signal<Option<i64>>,
    pub arrives: Signal<String>,
    /// FROM's and TO's fields hold a search no row was taken for
    /// (`kit::pickers::account_picker_telling`).
    pub from_untaken: Signal<bool>,
    pub to_untaken: Signal<bool>,
    /// Delete is armed (`deleteArmed`, :43-46).
    pub armed: Signal<bool>,
    pub inputs: Inputs,
}

impl Edit {
    /// Nothing open. Made with the register, in the window's root.
    pub fn new() -> Edit {
        Edit {
            held: signal(None),
            date: signal(String::new()),
            amount: signal(String::new()),
            description: signal(String::new()),
            from: signal(None),
            to: signal(None),
            arrives: signal(String::new()),
            from_untaken: signal(false),
            to_untaken: signal(false),
            armed: signal(false),
            inputs: Inputs {
                date: node_ref(),
                amount: node_ref(),
                description: node_ref(),
                from: node_ref(),
                to: node_ref(),
                arrives: node_ref(),
            },
        }
    }

    /// What is typed. Tracked.
    pub fn typed(self) -> Typed {
        Typed {
            date: self.date.get(),
            amount: self.amount.get(),
            description: self.description.get(),
            from: self.from.get(),
            to: self.to.get(),
            arrives: self.arrives.get(),
            from_untaken: self.from_untaken.get(),
            to_untaken: self.to_untaken.get(),
        }
    }

    /// The payment open's shape; none of its legs while none is. Tracked.
    pub fn shape(self) -> Shape {
        self.held.with(|txn| {
            txn.as_ref()
                .map_or(Shape::Legs(0), |txn| Shape::of(&txn.postings))
        })
    }
}

/// Fills the editor from `txn`, the row the list holds, in place of what
/// it held, with Delete disarmed (`edit`, :257-286). The register opens
/// the pane (`payments::open_pane`).
pub fn load(state: AppState, txn: Txn) {
    let e = state.payments.edit;
    let filled = prefill(&txn, &state.loaded.with_untracked(Loaded::scales));
    batch(|| {
        e.date.set(filled.date);
        e.description.set(filled.description);
        e.from.set(filled.from);
        e.to.set(filled.to);
        e.amount.set(filled.amount);
        e.arrives.set(filled.arrives);
        e.from_untaken.set(false);
        e.to_untaken.set(false);
        e.armed.set(false);
        e.held.set(Some(txn));
    });
}

/// Delete is disarmed whenever the pane changes: closed, another payment
/// opened or the thread followed (`closeEditor`, `edit`, :264, :292). The
/// amounts not typed in are filled again whenever the currencies' scales
/// change (`model::refilled`). Call it once, as the register is built.
pub fn follow(state: AppState) {
    let p = state.payments;
    effect_with(move |before: Option<Option<Pane>>| {
        let now = p.pane.get();
        if before.is_some_and(|before| before != now) {
            untrack(|| p.edit.armed.set(false));
        }
        now
    });
    let scales = state.scales();
    effect_with(move |before: Option<Scales>| {
        let now = scales.get();
        if let Some(before) = before.filter(|before| *before != now) {
            untrack(|| refill(state, &before, &now));
        }
        now
    });
}

/// The amounts of the payment open filled again at the scales `now`, where
/// they hold what they were filled with at `before`.
fn refill(state: AppState, before: &Scales, now: &Scales) {
    let e = state.payments.edit;
    let Some(txn) = e.held.get_untracked() else {
        return;
    };
    let (amount, arrives) = e.amount.with_untracked(|amount| {
        e.arrives
            .with_untracked(|arrives| refilled(&txn, (amount, arrives), before, now))
    });
    batch(|| {
        if let Some(amount) = amount {
            e.amount.set(amount);
        }
        if let Some(arrives) = arrives {
            e.arrives.set(arrives);
        }
    });
}

/// How many links the payment open has, as the list has it now, or as it
/// had it when the payment was opened when the list no longer shows it
/// (`editLinks`, :265). Tracked.
fn links(state: AppState) -> i64 {
    let p = state.payments;
    let Some((id, links)) = p
        .edit
        .held
        .with(|txn| txn.as_ref().map(|txn| (txn.id, txn.links)))
    else {
        return 0;
    };
    p.rows
        .with(|rows| rows.iter().find(|row| row.id == id).map(|row| row.links))
        .or_else(|| {
            p.kept.with(|kept| {
                kept.as_ref()
                    .filter(|kept| kept.id == id)
                    .map(|kept| kept.row.links)
            })
        })
        .unwrap_or(links)
}

/// Saves payment `id` as `checked` says, if Save may be pressed: one write,
/// while none is in flight (`saveEdit`, :369-399; `payments::write_own`).
/// Once the core has saved it, the payment is kept where the list showed
/// it if the search no longer finds it (`payments::keeping`,
/// `payments::saved`), the pane closes and a snackbar says what was saved;
/// the list is asked for again by the write itself. A refusal, or the core
/// stopping first, is said on the panel's status line, and the editor stays
/// as it was: a new date refused for turning one of the payment's links
/// round in the window's words, naming the link, and not in the header as
/// well, while the editor is still on the payment (`kit::redate`). Not
/// while a look at the book is checking the payment, nor while another
/// tab's write is in flight (`Payments::held`).
pub fn save(state: AppState, id: i64, checked: Memo<Checked>) {
    let p = state.payments;
    if untrack(|| p.held()) || p.pane.get_untracked() != Some(Pane::Edit(id)) {
        return;
    }
    let Some(params) = untrack(|| checked.with(|c| c.params.clone())) else {
        return;
    };
    p.edit.armed.set(false);
    let place = keeping(state, id);
    let typed = p.edit.description.get_untracked().trim().to_owned();
    let sent = params.clone();
    let still = move || p.pane.get_untracked() == Some(Pane::Edit(id));
    write_own_or(
        state,
        Some(redate::BACKWARDS_LINK),
        reply::UPDATE,
        params,
        move |answer| {
            let description = reply::stored(&answer).map_or(typed, |stored| stored.description);
            saved(state, place, &answer);
            close_pane(state);
            state.confirm(saved_words(&description));
        },
        move |failed| redate::said_of(state, p.saving, p.said, still, id, &sent, failed),
    );
}

/// Deletes payment `id`: one write, while none is in flight
/// (`deletePayment`, :298-314; `payments::write_own`). Once the core has
/// deleted it, it is no longer kept, ticked or open (`payments::deleted`),
/// and a snackbar says what was deleted. A refusal, or the core stopping
/// first, is said on the panel's status line. Not while a look at the book
/// is checking the payment, nor while another tab's write is in flight
/// (`Payments::held`).
pub fn delete(state: AppState, id: i64) {
    let p = state.payments;
    if untrack(|| p.held()) || p.pane.get_untracked() != Some(Pane::Edit(id)) {
        return;
    }
    let description = p
        .edit
        .held
        .with_untracked(|txn| txn.as_ref().map(|txn| txn.description.clone()))
        .unwrap_or_default();
    write_own(
        state,
        DELETE_METHOD,
        json!({ "id": id }),
        move |_| {
            deleted(state, id);
            state.confirm(deleted_words(&description));
        },
    );
}

/// The editor on payment `id`, in the pane (:748-956): its head, then the
/// date and the amount, the description, FROM and TO, what arrives across
/// two currencies, why only the date and the words may be changed for
/// another shape, the buttons, and what an armed Delete does. Built as the
/// payment is opened.
pub fn view(state: AppState, id: i64) -> Div {
    let e = state.payments.edit;
    let shape = memo(move || e.shape());
    let open = state.open_accounts();
    let accounts =
        memo(move || shape.with(|shape| open.with(|open| accounts_offered(shape, open))));
    let scales = state.scales();
    let checked = memo(move || {
        let typed = e.typed();
        shape.with(|shape| {
            accounts.with(|accounts| scales.with(|scales| check(id, shape, &typed, accounts, scales)))
        })
    });
    // A money field whose currency changes is emptied: the amount with
    // FROM's, what arrives with TO's, but for what arrives as FROM's change
    // makes a payment in one currency a conversion, which takes the amount
    // (`emptied`). Known afresh for each payment the editor holds. It reads
    // the accounts chosen, and not `checked`, which what it empties feeds:
    // the toolkit leaves an effect unrun from then on once it writes what a
    // memo it reads is made of.
    let chosen = memo(move || {
        let ends = (e.from.get(), e.to.get());
        shape.with(|shape| accounts.with(|accounts| Currencies::chosen(shape, ends, accounts)))
    });
    effect_with(move |before: Option<(Option<i64>, Currencies)>| {
        let held = e.held.with(|txn| txn.as_ref().map(|txn| txn.id));
        let known = before
            .filter(|(was, _)| *was == held)
            .map(|(_, known)| known)
            .unwrap_or_default();
        let now = known.then(chosen.get());
        untrack(|| {
            let (amount, arrives) = e
                .amount
                .with(|typed| scales.with(|scales| emptied(&known, &now, typed, scales)));
            batch(|| {
                if let Some(amount) = amount {
                    e.amount.set(amount);
                }
                if let Some(arrives) = arrives {
                    e.arrives.set(arrives);
                }
            })
        });
        (held, now)
    });
    let plain = memo(move || shape.with(Shape::is_plain));
    let enter: Rc<dyn Fn()> = Rc::new(move || save(state, id, checked));
    let keyed = enter.clone();
    div()
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(SPACING)
        .on_key_down(move |key| {
            if ctrl_enter(key) {
                keyed();
            }
        })
        .child(head(state, edit_title(id)))
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .pt(FLOATED_LABEL)
                .flex()
                .flex_col()
                .gap(SPACING)
                .child(date_and_amount(state, plain, checked, &enter))
                .child(
                    description_picker(
                        e.description,
                        Suggesting::new(asking(state)),
                        TextFieldStyle::new()
                            .label(DESCRIPTION)
                            .placeholder(DESCRIPTION_HINT)
                            .input_ref(e.inputs.description)
                            .on_submit(entered(&enter)),
                    )
                    .w_full(),
                )
                .child(from_and_to(state, accounts).dyn_style(shown_while(move || plain.get())))
                .child(arriving(state, checked, &enter))
                .child(
                    div()
                        .flex_none()
                        .dyn_style(shown_while(move || !plain.get()))
                        .child(ui_text(
                            move || {
                                shape.with(|shape| match shape {
                                    Shape::Legs(legs) => split_note(*legs),
                                    Shape::Plain { .. } => String::new(),
                                })
                            },
                            FONT_SIZE - 3.0,
                            TEXT_FAINT,
                        )),
                )
                .child(buttons_row(state, id, checked, enter))
                .child(
                    div()
                        .flex_none()
                        .dyn_style(shown_while(move || e.armed.get()))
                        .child(ui_text(
                            move || armed_line(links(state)),
                            FONT_SIZE - 3.0,
                            WARN_AMBER,
                        )),
                ),
        )
}

/// What a field's Enter does: saves.
fn entered(enter: &Rc<dyn Fn()>) -> impl Fn(&str) + 'static {
    let enter = enter.clone();
    move |_| enter()
}

/// The date, and the amount at FROM's scale, named for FROM's currency
/// (:800-801), for the form's shape only (:784-807).
fn date_and_amount(
    state: AppState,
    plain: Memo<bool>,
    checked: Memo<Checked>,
    enter: &Rc<dyn Fn()>,
) -> Div {
    let e = state.payments.edit;
    let on_date = enter.clone();
    let date = date_field(e.date, state.today, move || {
        TextFieldStyle::new()
            .label(DATE)
            .input_ref(e.inputs.date)
            .on_submit(entered(&on_date))
    })
    .w(DATE_W);
    let read = memo(move || checked.with(|c| c.amount.clone()));
    let on_amount = enter.clone();
    let amount = labelled_money_field(
        e.amount,
        read,
        move || checked.with(|c| labelled(AMOUNT, c.from_currency.as_deref())),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .placeholder(ZERO)
                .input_ref(e.inputs.amount)
                .on_submit(entered(&on_amount))
        },
    )
    .w_full();
    row()
        .child(div().flex_none().child(date))
        .child(cell(1.0, amount).dyn_style(shown_while(move || plain.get())))
}

/// FROM and TO, side by side (:817-835), over the accounts `accounts`.
fn from_and_to(state: AppState, accounts: Memo<Vec<Balance>>) -> Div {
    let e = state.payments.edit;
    let picker = |chosen, untaken, input, label: &'static str| {
        account_picker_telling(
            offered(accounts, false),
            chosen,
            untaken,
            input,
            TextFieldStyle::new().label(label),
        )
        .w_full()
    };
    row()
        .child(cell(
            1.0,
            picker(e.from, e.from_untaken, e.inputs.from, FROM),
        ))
        .child(cell(1.0, picker(e.to, e.to_untaken, e.inputs.to, TO)))
}

/// Across two currencies: what arrived, at TO's scale, and beside it the
/// rate the two amounts make, which is shown and never stored (:838-875),
/// or, until they make one, the field to fill (`model::to_enter`).
fn arriving(state: AppState, checked: Memo<Checked>, enter: &Rc<dyn Fn()>) -> Div {
    let e = state.payments.edit;
    let read = memo(move || checked.with(|c| c.arrives.clone()));
    let rate = memo(move || checked.with(|c| c.implied_rate.clone()));
    let to_fill = memo(move || checked.with(|c| to_enter(&c.amount, &c.arrives)));
    let on_arrives = enter.clone();
    let field = labelled_money_field(
        e.arrives,
        read,
        move || checked.with(|c| labelled(ARRIVES, c.to_currency.as_deref())),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .placeholder(ZERO)
                .input_ref(e.inputs.arrives)
                .on_submit(entered(&on_arrives))
        },
    )
    .w(ARRIVES_W);
    let said = mono_text(
        move || rate.get().unwrap_or_else(|| to_fill.get().to_owned()),
        FONT_SIZE - 3.0,
        TEXT,
    )
    .dyn_style(move |s| {
        let hex = if rate.with(Option::is_some) {
            TEXT
        } else {
            TEXT_FAINT
        };
        s.text_color(color(hex))
    });
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .dyn_style(shown_while(move || checked.with(|c| c.cross)))
        .child(div().flex_none().child(field))
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(RATE_GAP)
                .child(line(said.whitespace_nowrap(), || true))
                .child(ui_text(TWO_AMOUNTS, FONT_SIZE - 4.0, TEXT_FAINT)),
        )
}

/// Save, filled, Cancel, Delete pressed twice, and "from and to must
/// differ" while they do not (:899-933). The line wraps where the pane is
/// too narrow for all four. Save and Delete are off while a write is in
/// flight, another tab's included, or a look at the book is checking the
/// payment, Cancel only while the register's own write is.
fn buttons_row(state: AppState, id: i64, checked: Memo<Checked>, enter: Rc<dyn Fn()>) -> Div {
    let p = state.payments;
    let saving = move || p.saving.get();
    // A click on Save whose press found it off saves nothing
    // (`buttons::submit`).
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .column_gap(FIELD_GAP)
        .row_gap(WRAPPED_GAP)
        .child(buttons::submit(
            state.keys,
            move || buttons::save_label(p.saving.get()),
            move || checked.with(|c| c.params.is_none()) || p.held(),
            move || enter(),
        ))
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, CANCEL, saving).on_click(move |_| close_pane(state)),
            ),
        )
        .child(div().flex_none().child(arming_button(
            Arming::new(DELETE, DELETE_ARMED)
                .warning(state.keys)
                .disabled_when(move || p.held()),
            p.edit.armed,
            move || delete(state, id),
        )))
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || checked.with(|c| c.differ.is_some())))
                .child(ui_text(
                    move || checked.with(|c| c.differ.unwrap_or_default().to_owned()),
                    FONT_SIZE - 3.0,
                    WARN_AMBER,
                )),
        )
}
