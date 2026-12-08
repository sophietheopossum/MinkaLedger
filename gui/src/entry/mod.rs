//! The payment form, on the "+ payment" tab (`Panel::Entry`): the port of
//! modules/EntryForm.qml, the daily action and so the one form that must be
//! quick (EntryForm.qml:5). A payment is two postings, money leaving FROM
//! and arriving at TO (:7-9); one that passes through somewhere on the way
//! is a chain of stops, a payment to each (:11-16); one between two
//! currencies is a conversion, of the two amounts that really moved
//! (:72-79, :491-493). What it makes of what is typed is `model`'s.
//!
//! What it holds is the window's ([`Payment`], `AppState::payment`), so a
//! half-typed payment is there again when the tab is opened again, as in
//! the QML, whose "+ payment" only hid the form (shell.qml:439-444).
//!
//! Its inputs are the kit's (`kit`), its stops among them: the kit's stops
//! editor (`kit::stops`), which the form for a new recurring payment
//! shares.
//!
//! What differs from the QML, each Sophie's pick or a default told to her
//! (7/12/2026):
//! - after Record the window goes back to the overview, a snackbar says
//!   what was recorded (`AppState::confirm`), and the form is empty the
//!   next time it opens, as the QML's was (:275-283, shell.qml:899);
//! - its date is today's, and follows the date as it turns, until a date
//!   is typed or picked, and again after a save or Clear: the QML's
//!   stopped following after its first save or Clear (:172 against :351);
//! - when the tab opens the cursor is in the amount, unless a field of the
//!   form has it already; Tab walks on to the description, FROM and TO,
//!   and Shift+Tab goes back from the amount to the date, past the date
//!   field's calendar button (and Tab from the date to the amount);
//! - Ctrl+Enter records from anywhere in the form while Record may be
//!   pressed, and does nothing else: no Enter of the field it is pressed
//!   in, so no suggestion is taken and no field's words are shown;
//! - what is recorded is what the fields show: while FROM's, TO's or a
//!   stop's field holds what was typed in it and is not its account's name,
//!   that account counts as not chosen, so Record is off and Ctrl+Enter
//!   does nothing, until a row is taken, or the name is put back, by Escape
//!   or by leaving the field (`model`);
//! - a description of nothing but spaces leaves Record off, as no
//!   description does (`model`);
//! - every amount is read again at its account's scale when that account
//!   changes, and Record waits until that scale is known (`model`);
//! - the "use today's rate" button is not here (:507-512): across two
//!   currencies what arrived is typed;
//! - errors are `warnAmber` (`kit::messages`), and a money field's words
//!   are under it (`kit::money`), where the QML put them on the status
//!   line in `red`, which keeps the core's refusals of a write.
//!
//! One write is in flight at a time ([`Payment::saving`]): a second Record
//! while the first is unanswered does nothing, since the core would record
//! the payment twice (:60-64). While it is, "+ stop" and each stop's
//! "remove" are off, where the QML's were not (:438-442, :452-453). When
//! the core stops before it answers, the form is kept and its status line
//! says to check whether the payment was recorded before recording it again
//! (:592-604).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! EntryForm.qml.

mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box;
use crate::kit::buttons;
use crate::kit::date::{Following, HINT, date_field_hinting};
use crate::kit::focus::{ctrl_enter, done_with, focus_on_opening, give_the_keys, has_the_keys};
use crate::kit::messages::{Said, Write, status_line, write_once};
use crate::kit::money::{Amount, labelled, labelled_money_field};
use crate::kit::pickers::{
    Suggesting, account_picker_telling, asking, description_picker, offered,
};
use crate::kit::rows::{FIELD_GAP, cell, line, row};
use crate::kit::stops;
use crate::model::dates::dmy;
use crate::model::reply::Balance;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;
use chrono::NaiveDate;
use model::{
    CHAIN_HINT, CHAIN_TITLE, Checked, ENTER_ARRIVED, PAYMENT_TITLE, Request, TWO_AMOUNTS, check,
    payments_line, record_label, recorded,
};
pub use model::{Stop, Typed};
use std::rc::Rc;

/// Between "+ stop" and what it says (:449).
const CHAIN_GAP: f32 = 12.0;
/// Between the lines beside "+ stop", and beside what arrives (:458, :515).
const LINE_GAP: f32 = 1.0;
/// How wide what arrives is (:501).
const ARRIVES_W: f32 = 150.0;

/// The inputs of the form, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The form's box: a field in it has the keys while it is an ancestor
    /// of what has them.
    pub form: NodeRef,
    pub date: NodeRef,
    pub amount: NodeRef,
    pub description: NodeRef,
    pub from: NodeRef,
    pub to: NodeRef,
    pub arrives: NodeRef,
}

impl Inputs {
    fn new() -> Inputs {
        Inputs {
            form: node_ref(),
            date: node_ref(),
            amount: node_ref(),
            description: node_ref(),
            from: node_ref(),
            to: node_ref(),
            arrives: node_ref(),
        }
    }
}

/// What the payment form holds, which the window keeps while it is open
/// (`AppState::payment`): what is typed, each as the field holds it, the
/// accounts chosen, the stops, whether a write is in flight and what the
/// status line says. Signals, so it is `Copy`.
///
/// A stop's row writes what is typed in it into [`Payment::stops`]; code
/// adds and removes whole stops ([`Payment::add_stop`]), and never changes
/// one a row shows.
#[derive(Clone, Copy)]
pub struct Payment {
    pub date: Signal<String>,
    pub amount: Signal<String>,
    pub description: Signal<String>,
    pub from: Signal<Option<i64>>,
    pub to: Signal<Option<i64>>,
    pub stops: Signal<Vec<Stop>>,
    pub arrives: Signal<String>,
    /// FROM's and TO's fields hold a search no row was taken for, as their
    /// pickers keep it (`kit::pickers::account_picker_telling`).
    pub from_untaken: Signal<bool>,
    pub to_untaken: Signal<bool>,
    /// A write is in flight (`saving`, EntryForm.qml:60-64).
    pub saving: Signal<bool>,
    /// What the status line says (`status`, EntryForm.qml:533-540).
    pub said: Signal<Option<Said>>,
    pub inputs: Inputs,
    /// The date is today's, and moves with it, until one is typed or
    /// picked.
    dated: Following,
    /// The key of the next stop added.
    next_key: Signal<u64>,
}

impl Payment {
    /// The form as it first opens, as of `today`. Make it in the window's
    /// root: what it holds is the window's.
    pub fn new(today: NaiveDate) -> Payment {
        let date = signal(dmy(today));
        Payment {
            date,
            amount: signal(String::new()),
            description: signal(String::new()),
            from: signal(None),
            to: signal(None),
            stops: signal(Vec::new()),
            arrives: signal(String::new()),
            from_untaken: signal(false),
            to_untaken: signal(false),
            saving: signal(false),
            said: signal(None),
            inputs: Inputs::new(),
            dated: Following::new(date, today),
            next_key: signal(0),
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
            stops: self.stops.get(),
            arrives: self.arrives.get(),
            from_untaken: self.from_untaken.get(),
            to_untaken: self.to_untaken.get(),
        }
    }

    /// Whether the date is today's and moves with it.
    #[cfg(test)]
    pub fn follows_today(self) -> bool {
        self.dated.follows()
    }

    /// The form emptied, its date `today`'s and following it again
    /// (`reset`, EntryForm.qml:171-189). Not while a write is in flight:
    /// what that answers decides.
    pub fn reset(self, today: NaiveDate) {
        batch(|| {
            self.dated.restart(today);
            self.amount.set(String::new());
            self.description.set(String::new());
            self.from.set(None);
            self.to.set(None);
            self.stops.set(Vec::new());
            self.arrives.set(String::new());
            self.said.set(None);
        });
    }

    /// A stop more, after the others, with what is typed in it
    /// (`addStop`, EntryForm.qml:102-106): blank, from "+ stop".
    pub fn add_stop(self, account: Option<i64>, date: &str, amount: &str) {
        stops::push(self.stops, self.next_key, account, date, amount);
    }

    /// A stop taken out, and the status line cleared (`removeStop`,
    /// EntryForm.qml:112-120).
    pub fn remove_stop(self, key: u64) {
        batch(|| {
            self.stops
                .update(|stops| stops.retain(|stop| stop.key != key));
            self.said.set(None);
        });
    }
}

/// The payment form, for the window's state: built once, as the window
/// opens, in a box as high as what it holds, which scrolls in a window too
/// short for it.
pub fn panel(state: AppState) -> Div {
    let p = state.payment;
    // The open accounts (`accounts`, EntryForm.qml:24, shell.qml:907).
    let (accounts, scales) = (state.open_accounts(), state.scales());
    let checked = memo(move || {
        let typed = p.typed();
        accounts.with(|accounts| scales.with(|scales| check(&typed, accounts, scales)))
    });
    let suggesting = Suggesting::new(asking(state));
    let record: Rc<dyn Fn()> = {
        let suggesting = suggesting.clone();
        Rc::new(move || record(state, checked, suggesting.clone()))
    };
    let chain = memo(move || p.stops.with(|stops| !stops.is_empty()));
    let title = move || {
        if chain.get() {
            CHAIN_TITLE
        } else {
            PAYMENT_TITLE
        }
    };
    let keyed = record.clone();
    let form = panel_box(title)
        .node_ref(p.inputs.form)
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .on_key_down(move |key| keys(state, key, &keyed))
        .child(
            row()
                .child(cell(35.0, date(state)))
                .child(cell(65.0, headline(state, checked))),
        )
        .child(
            description_picker(
                p.description,
                suggesting.clone(),
                TextFieldStyle::new()
                    .label("description")
                    .placeholder("what was it?")
                    .input_ref(p.inputs.description),
            )
            .w_full(),
        )
        .child(
            row()
                .child(cell(
                    1.0,
                    picker(accounts, p.from, p.from_untaken, p.inputs.from, "from"),
                ))
                .child(cell(
                    1.0,
                    picker(accounts, p.to, p.to_untaken, p.inputs.to, "to"),
                )),
        )
        .child(stops::editor(stops::Editor {
            stops: p.stops,
            accounts,
            read: Rc::new(move |at| {
                checked
                    .with(|c| c.stops.get(at).cloned())
                    .unwrap_or(Amount::Blank)
            }),
            currency: Rc::new(move || checked.with(|c| c.from_currency.clone())),
            dated: Some(state.today),
            remove: Rc::new(move |key| p.remove_stop(key)),
            // Off while a payment is recorded, as in the form for a new
            // recurring payment, where the QML's was on
            // (EntryForm.qml:438-442).
            off: Rc::new(move || p.saving.get()),
            keys: state.keys,
        }))
        .child(chain_row(state, checked))
        .child(conversion(state, checked))
        .child(status_line(move || p.said.get()))
        .child(record_and_clear(state, checked, record, suggesting));
    follow_today(state);
    clear_said_when_an_amount_changes(state);
    // When the form opens the amount has the keys.
    focus_on_opening(state, shown, p.inputs.form, p.inputs.amount, p.amount);
    div()
        .flex_1()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .child(form)
}

/// The date: today's until one is typed or picked (EntryForm.qml:345-352).
fn date(state: AppState) -> Div {
    let p = state.payment;
    date_field_hinting(p.date, state.today, HINT, move || {
        TextFieldStyle::new()
            .label("date")
            .input_ref(p.inputs.date)
            .on_input(move |_| p.dated.stop())
    })
    .w_full()
}

/// The amount, at FROM's scale, and named for its currency once FROM is
/// chosen (EntryForm.qml:353-360). Its field is built again when the
/// currency changes (`labelled_money_field`), which only a choice in FROM
/// or the form's reset does, with the keys elsewhere.
fn headline(state: AppState, checked: Memo<Checked>) -> Div {
    let p = state.payment;
    let read = memo(move || checked.with(|c| c.amount.clone()));
    labelled_money_field(
        p.amount,
        read,
        move || checked.with(|c| labelled("amount", c.from_currency.as_deref())),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .placeholder("0.00")
                .input_ref(p.inputs.amount)
        },
    )
    .w_full()
}

/// FROM or TO (EntryForm.qml:378-391), which keeps `untaken` set while it
/// holds a search no row was taken for.
fn picker(
    accounts: Memo<Vec<Balance>>,
    chosen: Signal<Option<i64>>,
    untaken: Signal<bool>,
    input: NodeRef,
    label: &'static str,
) -> Div {
    account_picker_telling(
        offered(accounts, false),
        chosen,
        untaken,
        input,
        TextFieldStyle::new().label(label),
    )
    .w_full()
}

/// "+ stop", and beside it what Record will do: the route and how many
/// payments it makes, and that it comes back where it started, or, with
/// no stop, what a chain is (EntryForm.qml:446-489). Each line is cut with
/// "…" at its end when the form is too narrow for it.
fn chain_row(state: AppState, checked: Memo<Checked>) -> Div {
    let p = state.payment;
    let chain = move || p.stops.with(|stops| !stops.is_empty());
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(CHAIN_GAP)
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, "+ stop", move || p.saving.get())
                    .on_click(move |_| p.add_stop(None, "", "")),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(LINE_GAP)
                .whitespace_nowrap()
                .child(line(
                    ui_text(
                        move || checked.with(|c| c.route_text.clone()),
                        FONT_SIZE - 2.0,
                        TEXT,
                    ),
                    chain,
                ))
                .child(line(
                    ui_text(CHAIN_HINT, FONT_SIZE - 4.0, TEXT_FAINT),
                    move || !chain(),
                ))
                .child(line(
                    ui_text(
                        move || payments_line(p.stops.with(Vec::len)),
                        FONT_SIZE - 4.0,
                        TEXT_FAINT,
                    ),
                    chain,
                ))
                .child(line(
                    ui_text(
                        move || checked.with(|c| c.round_trip.clone().unwrap_or_default()),
                        FONT_SIZE - 4.0,
                        TEXT_FAINT,
                    ),
                    move || checked.with(|c| c.round_trip.is_some()),
                )),
        )
}

/// Across two currencies, with no stop: what arrives, at TO's scale, and
/// the rate the two amounts make, which is shown and never stored
/// (EntryForm.qml:491-531). The QML's "use today's rate" is not here
/// (Sophie's pick, 7/12/2026).
fn conversion(state: AppState, checked: Memo<Checked>) -> Div {
    let p = state.payment;
    let read = memo(move || checked.with(|c| c.arrives.clone()));
    let rate = memo(move || checked.with(|c| c.implied_rate.clone()));
    let field = labelled_money_field(
        p.arrives,
        read,
        move || checked.with(|c| labelled("arrives as", c.to_currency.as_deref())),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .placeholder("0.00")
                .input_ref(p.inputs.arrives)
        },
    )
    .w(ARRIVES_W);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .dyn_style(move |s| {
            if checked.with(|c| c.cross) {
                s
            } else {
                s.hidden()
            }
        })
        .child(div().flex_none().child(field))
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(LINE_GAP)
                .whitespace_nowrap()
                .child(
                    mono_text(
                        move || rate.get().unwrap_or_else(|| ENTER_ARRIVED.to_owned()),
                        FONT_SIZE - 2.0,
                        TEXT,
                    )
                    .flex_none()
                    .dyn_style(move |s| {
                        let hex = if rate.with(Option::is_some) {
                            TEXT
                        } else {
                            TEXT_FAINT
                        };
                        s.text_color(color(hex))
                    }),
                )
                .child(ui_text(TWO_AMOUNTS, FONT_SIZE - 4.0, TEXT_FAINT).flex_none()),
        )
}

/// Record, Clear and the hint, if one applies (EntryForm.qml:542-589):
/// Record is filled, and Clear outlined (`kit::buttons`).
fn record_and_clear(
    state: AppState,
    checked: Memo<Checked>,
    record: Rc<dyn Fn()>,
    suggesting: Suggesting,
) -> Div {
    let p = state.payment;
    let off = move || !checked.with(|c| c.complete) || p.saving.get();
    // A click on Record whose press found it off records nothing
    // (`buttons::submit`).
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .child(buttons::submit(
            state.keys,
            move || record_label(p.saving.get(), p.stops.with(Vec::len)),
            off,
            move || record(),
        ))
        .child(div().flex_none().child(
            buttons::outlined(state.keys, "Clear", move || p.saving.get()).on_click(move |_| {
                p.reset(state.today.get_untracked());
                suggesting.clear();
            }),
        ))
        .child(status_line(move || {
            checked.with(|c| c.hint.map(Said::hint))
        }))
}

/// Records what the form holds, if it may: one write, while none is in
/// flight (`save`, EntryForm.qml:285-324; `write_once`). Once the core has
/// written it, the window goes back to the overview, if the form still
/// shows, with the keys on the window's box, a snackbar says what was
/// recorded, and the form is emptied (Sophie's pick, 7/12/2026). A refusal,
/// or the core stopping first, is said on the status line, and what is
/// typed stays (`saveDone`, :275-283, :596-604).
fn record(state: AppState, checked: Memo<Checked>, suggesting: Suggesting) {
    let p = state.payment;
    let Some(Request {
        method,
        params,
        payments,
    }) = untrack(|| checked.with(|c| c.request.clone()))
    else {
        return;
    };
    let description = p.description.get_untracked();
    write_once(
        state,
        p.saving,
        p.said,
        Write::Payment,
        method,
        params,
        move |_| {
            p.reset(state.today.get_untracked());
            suggesting.clear();
            done_with(state, p.inputs.form, shown);
            state.confirm(recorded(&description, payments));
        },
    );
}

/// What the form does with a key its fields leave to it: Ctrl+Enter
/// records, while the form shows and may, and is the form's alone, so the
/// field it is pressed in does nothing with it; Shift+Tab from the amount
/// goes to the date, and Tab from the date to the amount (Sophie's pick,
/// 7/12/2026).
fn keys(state: AppState, key: &KeyboardEvent, record: &Rc<dyn Fn()>) {
    if ctrl_enter(key) {
        if shown(state.panel.get_untracked()) {
            record();
        }
        return;
    }
    let (m, p) = (key.modifiers, state.payment);
    if key.key == Key::Named(NamedKey::Tab) && !m.ctrl && !m.alt && !m.logo {
        let (from, to, text) = if m.shift {
            (p.inputs.amount, p.inputs.date, p.date)
        } else {
            (p.inputs.date, p.inputs.amount, p.amount)
        };
        if has_the_keys(from) {
            key.prevent_default();
            give_the_keys(to, text);
        }
    }
}

/// The date follows today while it is the form's own: it moves when the
/// date turns, and a date typed or picked, any that is not the one the
/// form wrote, ends that until the form is emptied (`kit::date::Following`).
fn follow_today(state: AppState) {
    state.payment.dated.watch(state.today);
}

/// The status line says nothing more once an amount is typed again, as the
/// QML's did when it read the new amount (EntryForm.qml:126, :135-138,
/// :205-212, :228-233).
fn clear_said_when_an_amount_changes(state: AppState) {
    let p = state.payment;
    effect_with(move |before: Option<Vec<String>>| {
        let now: Vec<String> = [p.amount.get(), p.arrives.get()]
            .into_iter()
            .chain(p.stops.with(|stops| {
                stops
                    .iter()
                    .map(|stop| stop.amount.clone())
                    .collect::<Vec<String>>()
            }))
            .collect();
        if before.is_some_and(|before| before != now) {
            untrack(|| p.said.set(None));
        }
        now
    });
}

/// Whether `panel` is the form.
fn shown(panel: Panel) -> bool {
    panel == Panel::Entry
}
