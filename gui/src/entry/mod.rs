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
//! the payment twice (:60-64). When the core stops before it answers, the
//! form is kept and its status line says to check whether the payment was
//! recorded before recording it again (:592-604).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! EntryForm.qml.

mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box;
use crate::kit::buttons;
use crate::kit::date::{HINT, date_field_hinting};
use crate::kit::focus::{give_the_keys, has_the_keys, within};
use crate::kit::messages::{Said, Write, status_line, write_once};
use crate::kit::money::{Amount, labelled, labelled_money_field};
use crate::kit::pickers::{Choice, Suggesting, account_picker_telling, asking, description_picker};
use crate::model::dates::dmy;
use crate::model::reply::Balance;
use crate::model::{Kind, Scales};
use crate::state::{AppState, Loaded, Panel};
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

/// Between the fields of a row and between the buttons (EntryForm.qml:343,
/// :376, :409, :498, :543), and between "+ stop" and what it says (:449).
const FIELD_GAP: f32 = 8.0;
const CHAIN_GAP: f32 = 12.0;
/// Between the lines beside "+ stop", and beside what arrives (:458, :515).
const LINE_GAP: f32 = 1.0;
/// How wide what arrives is (:501).
const ARRIVES_W: f32 = 150.0;
/// What a stop's date and amount hint at while empty: the leg above's
/// (:420, :428).
const SAME_DAY: &str = "same day";
const SAME_AMOUNT: &str = "same amount";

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
    /// Whether the date is the form's own, today's, and so moves with it.
    following: Signal<bool>,
    /// The date the form wrote while it followed today.
    written: Signal<String>,
    /// The key of the next stop added.
    next_key: Signal<u64>,
}

impl Payment {
    /// The form as it first opens, as of `today`. Make it in the window's
    /// root: what it holds is the window's.
    pub fn new(today: NaiveDate) -> Payment {
        let date = dmy(today);
        Payment {
            date: signal(date.clone()),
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
            following: signal(true),
            written: signal(date),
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
        self.following.get_untracked()
    }

    /// The form emptied, its date `today`'s and following it again
    /// (`reset`, EntryForm.qml:171-189). Not while a write is in flight:
    /// what that answers decides.
    pub fn reset(self, today: NaiveDate) {
        batch(|| {
            self.following.set(true);
            self.follow(today);
            self.amount.set(String::new());
            self.description.set(String::new());
            self.from.set(None);
            self.to.set(None);
            self.stops.set(Vec::new());
            self.arrives.set(String::new());
            self.said.set(None);
        });
    }

    /// The date is `today`'s, while it follows today.
    fn follow(self, today: NaiveDate) {
        if self.following.get_untracked() {
            let date = dmy(today);
            self.written.set(date.clone());
            self.date.set_if_changed(date);
        }
    }

    /// A stop more, after the others, with what is typed in it
    /// (`addStop`, EntryForm.qml:102-106): blank, from "+ stop".
    pub fn add_stop(self, account: Option<i64>, date: &str, amount: &str) {
        let key = self.next_key.get_untracked();
        self.next_key.set(key + 1);
        self.stops.update(|stops| {
            stops.push(Stop {
                key,
                account,
                date: date.to_owned(),
                amount: amount.to_owned(),
                untaken: false,
            })
        });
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

    /// What a stop's row typed, written into the stop: only a change, so
    /// what reads the stops runs again only then.
    fn edit_stop(self, key: u64, change: impl FnOnce(&mut Stop)) {
        let next = self.stops.with_untracked(|stops| {
            let mut next = stops.clone();
            if let Some(stop) = next.iter_mut().find(|stop| stop.key == key) {
                change(stop);
            }
            next
        });
        self.stops.set_if_changed(next);
    }
}

/// The open accounts (`accounts`, EntryForm.qml:24, shell.qml:907).
fn open_accounts(state: AppState) -> Memo<Vec<Balance>> {
    memo(move || state.loaded.with(Loaded::open_accounts))
}

/// Each currency's scale, as `currency.list` answered.
fn scales(state: AppState) -> Memo<Scales> {
    memo(move || state.loaded.with(Loaded::scales))
}

/// What a picker offers: every open account, or for a stop only those
/// money can sit in, assets and liabilities (`passThroughAccounts`,
/// EntryForm.qml:91-93).
fn choices(accounts: Memo<Vec<Balance>>, passing: bool) -> impl Fn() -> Vec<Choice> + 'static {
    move || {
        accounts.with(|all| {
            Choice::of(all)
                .into_iter()
                .filter(|account| !passing || Kind::of(&account.kind).is_some_and(Kind::holds))
                .collect()
        })
    }
}

/// The payment form, for the window's state: built once, as the window
/// opens, in a box as high as what it holds, which scrolls in a window too
/// short for it.
pub fn panel(state: AppState) -> Div {
    let p = state.payment;
    let accounts = open_accounts(state);
    let scales = scales(state);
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
        .child(stops(state, accounts, checked))
        .child(chain_row(state, checked))
        .child(conversion(state, checked))
        .child(status_line(move || p.said.get()))
        .child(record_and_clear(state, checked, record, suggesting));
    follow_today(state);
    clear_said_when_an_amount_changes(state);
    focus_on_opening(state);
    div()
        .flex_1()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .child(form)
}

/// A row of fields, `FIELD_GAP` apart, their tops in line: a field that
/// says what is wrong under it is higher than the rest.
fn row() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(FIELD_GAP)
}

/// A field in a row, `share` of the row's width among the others'
/// (EntryForm.qml:347, :355, :380, :387, :411, :418, :426).
fn cell(share: f32, field: impl IntoView) -> Div {
    div()
        .flex_grow(share)
        .flex_shrink(1.0_f32)
        .flex_basis(0.0_f32)
        .min_w(0.0_f32)
        .child(field)
}

/// The date: today's until one is typed or picked (EntryForm.qml:345-352).
fn date(state: AppState) -> Div {
    let p = state.payment;
    date_field_hinting(p.date, state.today, HINT, move || {
        TextFieldStyle::new()
            .label("date")
            .input_ref(p.inputs.date)
            .on_input(move |_| p.following.set(false))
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
        choices(accounts, false),
        chosen,
        untaken,
        input,
        TextFieldStyle::new().label(label),
    )
    .w_full()
}

/// A row to each stop, between FROM and TO, in their order
/// (EntryForm.qml:394-444). A stop's row lasts while the stop does: one
/// taken out takes its row, and the others keep theirs, with what is
/// typed in them and the keys.
fn stops(state: AppState, accounts: Memo<Vec<Balance>>, checked: Memo<Checked>) -> Div {
    let p = state.payment;
    let keys = move || {
        p.stops
            .with(|stops| stops.iter().map(|stop| stop.key).collect::<Vec<u64>>())
    };
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(FIELD_GAP)
        .dyn_style(move |s| {
            if p.stops.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(for_each(
            keys,
            |key| *key,
            move |key| stop_row(state, accounts, checked, key),
        ))
}

/// A stop's row: where the money passes through, and when and how much
/// leaves it, each blank for the same as the leg above; and "remove"
/// (EntryForm.qml:400-443). Its fields hold what is typed, which they
/// write into the stop.
fn stop_row(
    state: AppState,
    accounts: Memo<Vec<Balance>>,
    checked: Memo<Checked>,
    key: u64,
) -> Div {
    let p = state.payment;
    let stop = p
        .stops
        .with_untracked(|stops| stops.iter().find(|stop| stop.key == key).cloned())
        .unwrap_or_default();
    let (account, date, amount) = (signal(stop.account), signal(stop.date), signal(stop.amount));
    let untaken = signal(stop.untaken);
    effect(move || {
        let chosen = account.get();
        untrack(|| p.edit_stop(key, |stop| stop.account = chosen));
    });
    effect(move || {
        let searching = untaken.get();
        untrack(|| p.edit_stop(key, |stop| stop.untaken = searching));
    });
    effect(move || {
        let typed = date.get();
        untrack(|| p.edit_stop(key, |stop| stop.date = typed));
    });
    effect(move || {
        let typed = amount.get();
        untrack(|| p.edit_stop(key, |stop| stop.amount = typed));
    });
    let read = memo(move || {
        let at = p
            .stops
            .with(|stops| stops.iter().position(|stop| stop.key == key));
        checked
            .with(|c| at.and_then(|at| c.stops.get(at).cloned()))
            .unwrap_or(Amount::Blank)
    });
    let sends = labelled_money_field(
        amount,
        read,
        move || checked.with(|c| labelled("then sends", c.from_currency.as_deref())),
        |label| TextFieldStyle::new().label(label).placeholder(SAME_AMOUNT),
    )
    .w_full();
    row()
        .child(cell(
            40.0,
            account_picker_telling(
                choices(accounts, true),
                account,
                untaken,
                node_ref(),
                TextFieldStyle::new().label("via"),
            )
            .w_full(),
        ))
        .child(cell(
            22.0,
            date_field_hinting(date, state.today, SAME_DAY, || {
                TextFieldStyle::new().label("then on (d/M/yyyy)")
            })
            .w_full(),
        ))
        .child(cell(22.0, sends))
        // In the middle of the fields beside it (:439).
        .child(
            div()
                .flex_none()
                .h(FIELD_H)
                .flex()
                .flex_row()
                .items_center()
                .child(
                    buttons::outlined(state.keys, "remove", || false)
                        .on_click(move |_| p.remove_stop(key)),
                ),
        )
        // What the QML's row left at its end (:411, :418, :426).
        .child(div().flex_grow(16.0_f32).flex_basis(0.0_f32))
}

/// "+ stop", and beside it what Record will do: the route and how many
/// payments it makes, and that it comes back where it started, or, with
/// no stop, what a chain is (EntryForm.qml:446-489). Each line is cut with
/// "…" at its end when the form is too narrow for it.
fn chain_row(state: AppState, checked: Memo<Checked>) -> Div {
    let p = state.payment;
    let chain = move || p.stops.with(|stops| !stops.is_empty());
    // Each line in a box of its own, which takes no room while it says
    // nothing, as a status line does.
    let shown = |text: Text, shows: Box<dyn Fn() -> bool>| {
        div()
            .flex_none()
            .flex()
            .flex_row()
            .min_w(0.0_f32)
            .dyn_style(move |s| if shows() { s } else { s.hidden() })
            .child(text.min_w(0.0_f32).text_ellipsis())
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(CHAIN_GAP)
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, "+ stop", || false)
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
                .child(shown(
                    ui_text(
                        move || checked.with(|c| c.route_text.clone()),
                        FONT_SIZE - 2.0,
                        TEXT,
                    ),
                    Box::new(chain),
                ))
                .child(shown(
                    ui_text(CHAIN_HINT, FONT_SIZE - 4.0, TEXT_FAINT),
                    Box::new(move || !chain()),
                ))
                .child(shown(
                    ui_text(
                        move || payments_line(p.stops.with(Vec::len)),
                        FONT_SIZE - 4.0,
                        TEXT_FAINT,
                    ),
                    Box::new(chain),
                ))
                .child(shown(
                    ui_text(
                        move || checked.with(|c| c.round_trip.clone().unwrap_or_default()),
                        FONT_SIZE - 4.0,
                        TEXT_FAINT,
                    ),
                    Box::new(move || checked.with(|c| c.round_trip.is_some())),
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
    // Whether the press of a click on Record found it off: a press gives
    // Record the keys while it is on, and the window's box otherwise. A
    // press that leaves a picker holding a search puts the account's name
    // back in it, and so lights Record, before it is let go: that click
    // records nothing, for the field showed no account when it was pressed
    // (Sophie's pick, 7/12/2026). A click by the keys has no press.
    let (button, pressed_off) = (node_ref(), signal(false));
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .child(
            div()
                .flex_none()
                .on_pointer_down(move |_| pressed_off.set(!within(button)))
                .child(
                    buttons::filled(
                        state.keys,
                        move || record_label(p.saving.get(), p.stops.with(Vec::len)),
                        off,
                    )
                    .node_ref(button)
                    .on_click(move |click| {
                        if click.button.is_none() || !pressed_off.get_untracked() {
                            record();
                        }
                    }),
                ),
        )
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
            if state.panel.get_untracked() == Panel::Entry {
                if within(p.inputs.form) {
                    state.keys.focus();
                }
                state.close();
            }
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
    let Key::Named(named) = &key.key else {
        return;
    };
    let (m, p) = (key.modifiers, state.payment);
    match named {
        NamedKey::Enter if m.primary() && !m.alt => {
            key.prevent_default();
            key.stop_propagation();
            if state.panel.get_untracked() == Panel::Entry {
                record();
            }
        }
        NamedKey::Tab if !m.ctrl && !m.alt && !m.logo => {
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
        _ => {}
    }
}

/// The date follows today while it is the form's own: it moves when the
/// date turns, and a date typed or picked, any that is not the one the
/// form wrote, ends that until the form is emptied.
fn follow_today(state: AppState) {
    let p = state.payment;
    effect(move || {
        let today = state.today.get();
        untrack(|| p.follow(today));
    });
    effect(move || {
        let date = p.date.get();
        untrack(|| {
            if p.following.get() && p.written.with(|written| *written != date) {
                p.following.set(false);
            }
        });
    });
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

/// When the form shows, from another panel, the amount has the keys,
/// unless a field of the form has them already (Sophie's pick, 7/12/2026).
fn focus_on_opening(state: AppState) {
    let p = state.payment;
    effect_with(move |was: Option<Panel>| {
        let now = state.panel.get();
        if now == Panel::Entry && was != Some(Panel::Entry) {
            untrack(|| {
                if !within(p.inputs.form) {
                    give_the_keys(p.inputs.amount, p.amount);
                }
            });
        }
        now
    });
}
