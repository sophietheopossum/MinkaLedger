//! The new account form, in ACCOUNTS under its name's row, which
//! "+ account" shows and hides (shell.qml:558-563, :572-705): the name,
//! what kind of account it is, its currency, and for an account that holds
//! money the balance it starts with. What it makes of what is typed is
//! `model`'s.
//!
//! What it holds is the window's ([`NewAccount`], `AppState::account`), as
//! the QML's lasted while it was hidden: Cancel hides it and keeps what is
//! typed (:700), and so does another panel. Once an account is made the
//! name and the opening balance are emptied and the form hides, and the
//! kind and the currency stay chosen for the next one (:122-131).
//!
//! What differs from the QML:
//! - the name is sent with the spaces at its ends dropped, and a name of
//!   nothing but spaces leaves Create off (`model`);
//! - the opening balance is read as it is typed, at the currency's scale,
//!   and what is wrong with it is said under its field once it is entered
//!   (`kit::money`), where the QML only drew the field red (:683-686);
//!   Create is off while it is refused, and while currency.list has not
//!   said that scale (`model`);
//! - what the core refuses is said in the form, in `warnAmber`, as well as
//!   in the header, which was the only place the QML said it (:122-131); a
//!   refusal of the name, a name the book keeps for itself or one that is
//!   taken, under the name's field, and a name taken in the window's words,
//!   "there is already an account named Current", where the core's are its
//!   database's and stay the header's (`model::refusal`); and so is the core
//!   stopping before it answered, of which the QML's form said nothing
//!   (:179-184);
//! - a snackbar says that the account was made (`AppState::confirm`);
//! - "+ account" gives the name the keys as it shows the form;
//! - the kinds and the currencies are md3e's filter chips, as in every
//!   Minka app's row that picks one of a few values (her pick, 28/11/2026),
//!   the one chosen filled `red` with `ground` on it, where the QML's was a
//!   button filled `purpleDim`; "+ account", "+ currency…" and Cancel are
//!   md3e's outlined buttons, and Create its filled one;
//! - it is denser than the QML's ([`INSIDE`]), and its status line is under
//!   its buttons, or under the name for a refusal of the name; in a window
//!   too short for it, it scrolls inside ACCOUNTS, where the QML's ran over
//!   the list under it, and what a status line says is scrolled into view,
//!   with the name for a refusal of the name.
//!
//! One write is in flight at a time (`creatingAccount`, shell.qml:109):
//! while it is, Create says "Creating…" and nothing in the form but its
//! fields and "+ currency…" can be pressed (:560, :612, :630, :663-665, :700).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! shell.qml.

mod model;
#[cfg(test)]
mod tests;

use super::{Read, Shown, listed};
use crate::kit::buttons;
use crate::kit::focus::{back_to_the_window, within};
use crate::kit::messages::{Said, status_line, write_once_or};
use crate::kit::money::labelled_money_field;
pub use crate::model::Kind;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    ChipStyle, TextFieldStyle, outlined_text_field, styled_filter_chip,
};
use model::{
    Checked, FIRST_CURRENCY, FIRST_KIND, NAME_HINT, Refusal, Typed, check, create_label, created,
    refusal,
};

/// Inside the form's box, and between what it holds and between its
/// buttons: 6 and 4, where the QML's were 8 and 6 (shell.qml:592-593,
/// :605, :622, :661), so that the form takes as little of ACCOUNTS as it
/// can, with md3e's fields and buttons, which are 36 and 28 high where the
/// QML's were 46 and 30, and its chips, 32 high, md3e having no smaller
/// chip. At the window's first size the form for an asset or a liability
/// is still a little taller than ACCOUNTS has room for, and scrolls.
const INSIDE: f32 = 6.0;
const SPACING: f32 = 4.0;
/// Between two chips side by side, as between MinkaConf's
/// (MinkaConf/src/kit.rs:82) and the QML's buttons (shell.qml:605).
const CHIP_GAP: f32 = 6.0;

/// The inputs of the form, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The form's box: a field in it has the keys while it is an ancestor
    /// of what has them.
    pub form: NodeRef,
    pub name: NodeRef,
    pub opening: NodeRef,
}

/// What the new account form holds, which the window keeps while it is
/// open (`AppState::account`): whether it shows, what is typed and chosen,
/// whether a write is in flight and what its status line says. Signals, so
/// it is `Copy`.
#[derive(Clone, Copy)]
pub struct NewAccount {
    /// Whether the form shows (`newAccount.visible`, shell.qml:576).
    pub shown: Signal<bool>,
    pub name: Signal<String>,
    pub kind: Signal<Kind>,
    /// The currency's code.
    pub currency: Signal<String>,
    pub opening: Signal<String>,
    /// A write is in flight (`creatingAccount`, shell.qml:109).
    pub creating: Signal<bool>,
    /// What the status line says.
    pub said: Signal<Option<Said>>,
    /// Whether what it says is of the name: a refusal of the name, which is
    /// said under the name's field, so the name stays in view with it.
    /// Anything else is said under the buttons.
    pub of_the_name: Signal<bool>,
    pub inputs: Inputs,
}

impl NewAccount {
    /// The form as it first is: hidden, empty, for an expense account in
    /// pounds. Make it in the window's root: what it holds is the window's.
    pub fn new() -> NewAccount {
        NewAccount {
            shown: signal(false),
            name: signal(String::new()),
            kind: signal(FIRST_KIND),
            currency: signal(FIRST_CURRENCY.to_owned()),
            opening: signal(String::new()),
            creating: signal(false),
            said: signal(None),
            of_the_name: signal(false),
            inputs: Inputs {
                form: node_ref(),
                name: node_ref(),
                opening: node_ref(),
            },
        }
    }

    /// What is typed and chosen. Tracked.
    pub fn typed(self) -> Typed {
        Typed {
            name: self.name.get(),
            kind: self.kind.get(),
            currency: self.currency.get(),
            opening: self.opening.get(),
        }
    }
}

/// Shows the form, with the keys in its name, or hides it, keeping what is
/// typed and giving the keys back to the window if they were in it. What
/// its status line said is over either way.
fn show(state: AppState, on: bool) {
    let a = state.account;
    if !on && within(a.inputs.form) {
        state.keys.focus();
    }
    batch(|| {
        a.said.set(None);
        a.shown.set(on);
    });
    if on {
        a.inputs.name.focus();
    }
}

/// "+ account", at the right of ACCOUNTS' name: shows the form, or hides it
/// when it shows; off while an account is being made (shell.qml:558-563).
/// The QML's "edit" beside it comes with the accounts' editor, after it.
pub fn add_button(state: AppState) -> Div {
    let a = state.account;
    div().flex_none().child(
        buttons::outlined(state.keys, "+ account", move || a.creating.get())
            .on_click(move |_| show(state, !a.shown.get_untracked())),
    )
}

/// The form, for ACCOUNTS: md3e's outlined card, filled `surfaceRaised` as
/// the QML's box was (shell.qml:581-585), as high as what it holds, which
/// scrolls when ACCOUNTS is shorter than that.
pub fn form(state: AppState, read: Read, shown: Shown) -> Div {
    let a = state.account;
    let checked = memo(move || {
        let typed = a.typed();
        let today = state.today.get();
        shown.scales.with(|scales| check(&typed, scales, today))
    });
    clear_said_when_typed_changes(state);
    // What the status line says is scrolled into view when the form is
    // taller than ACCOUNTS has room for: a refusal of the name with the
    // name above it.
    let (name_and_line, said_line) = (node_ref(), node_ref());
    effect(move || {
        if a.said.with(Option::is_some) {
            untrack(|| {
                if a.of_the_name.get() {
                    name_and_line.scroll_into_view();
                } else {
                    said_line.scroll_into_view();
                }
            });
        }
    });
    raised_card()
        .node_ref(a.inputs.form)
        .flex_shrink(1.0_f32)
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .p(INSIDE - 1.0)
        .gap(SPACING)
        .dyn_style(move |s| if a.shown.get() { s } else { s.hidden() })
        .child(
            div()
                .node_ref(name_and_line)
                .flex_none()
                .w_full()
                .flex()
                .flex_col()
                .gap(SPACING)
                .child(
                    outlined_text_field(
                        a.name,
                        TextFieldStyle::new()
                            .label("name")
                            .placeholder(NAME_HINT)
                            .input_ref(a.inputs.name),
                    )
                    .w_full()
                    .flex_none(),
                )
                // A refusal of the name, under it.
                .child(status_line(move || {
                    a.said.get().filter(|_| a.of_the_name.get())
                })),
        )
        .child(kinds(state))
        .child(currencies(state, read))
        .child(opening(state, checked))
        .child(create_or_cancel(state, checked))
        // Anything else, under the buttons, so that what it says moves
        // none of them.
        .child(
            status_line(move || a.said.get().filter(|_| !a.of_the_name.get())).node_ref(said_line),
        )
}

/// A row of chips that wraps, [`CHIP_GAP`] apart across and `SPACING` down:
/// four kinds are wider than the column (shell.qml:600-602). Their middles
/// in line, as "+ currency…", a button, is lower than a chip.
fn wrapping() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .column_gap(CHIP_GAP)
        .row_gap(SPACING)
}

/// One of a few values: md3e's filter chip, as MinkaConf's rows that pick
/// one of a few values are (her pick, 28/11/2026; MinkaConf/src/kit.rs,
/// `choice_row`), 32 high, md3e having no smaller chip. The one chosen is
/// filled `red` with `ground` on it, md3e's `selected_container`, and has
/// md3e's check before its label; the others are outlined in `line`. Its
/// label is in Roboto Flex, as the QML's buttons' were
/// (modules/PushButton.qml:28) and as the scenarios' chips are, where
/// MinkaConf's are in monospace, as its QML's were. Off while an account is
/// being made. A click on it chooses it, and a click on the one chosen
/// leaves it chosen.
fn choice(
    state: AppState,
    label: impl IntoTextSource,
    chosen: impl Fn() -> bool + 'static,
    choose: impl Fn() + 'static,
) -> Div {
    let a = state.account;
    styled_filter_chip(
        label,
        Binding::new(chosen, move |on: bool| {
            if on {
                choose();
            }
        }),
        ChipStyle::new().disabled_when(move || a.creating.get()),
    )
    .on_focus_change(back_to_the_window(state.keys))
}

/// The four kinds, expense chosen at first (shell.qml:600-616).
fn kinds(state: AppState) -> Div {
    let a = state.account;
    wrapping().children(Kind::ALL.map(|kind| {
        choice(
            state,
            kind.word(),
            move || a.kind.get() == kind,
            move || a.kind.set(kind),
        )
    }))
}

/// A button to each currency the book has, in the core's order, pounds
/// chosen at first, and "+ currency…", which opens the book's currencies
/// (shell.qml:617-644). An account's currency is fixed once the account
/// has a posting, so it is chosen here (:617-619).
fn currencies(state: AppState, read: Read) -> Div {
    let a = state.account;
    let codes = memo(move || {
        read.currencies.with(|answer| {
            listed(answer)
                .iter()
                .map(|currency| currency.code.clone())
                .collect::<Vec<String>>()
        })
    });
    wrapping()
        .child(dyn_view(move || {
            let codes = codes.get();
            untrack(|| {
                fragment(codes.into_iter().map(|code| {
                    let (mine, chosen) = (code.clone(), code.clone());
                    choice(
                        state,
                        code,
                        move || a.currency.with(|currency| *currency == mine),
                        move || a.currency.set(chosen.clone()),
                    )
                }))
            })
        }))
        .child(
            buttons::outlined(state.keys, "+ currency…", || false)
                .on_click(move |_| state.open(Panel::Currencies)),
        )
}

/// The balance the account starts with, for a kind that holds money: what
/// is owed on a liability, an asset's as typed, at the currency's scale
/// (shell.qml:645-659). Its field is built again when the kind changes its
/// label (`labelled_money_field`).
fn opening(state: AppState, checked: Memo<Checked>) -> Div {
    let a = state.account;
    let read = memo(move || checked.with(|c| c.opening.clone()));
    div()
        .flex_none()
        .dyn_style(move |s| if a.kind.get().holds() { s } else { s.hidden() })
        .child(
            labelled_money_field(
                a.opening,
                read,
                move || a.kind.get().opening_label().to_owned(),
                move |label| {
                    TextFieldStyle::new()
                        .label(label)
                        .placeholder("0.00")
                        .input_ref(a.inputs.opening)
                },
            )
            .w_full(),
        )
}

/// Create, filled, and Cancel, outlined (shell.qml:660-701,
/// `kit::buttons`).
fn create_or_cancel(state: AppState, checked: Memo<Checked>) -> Div {
    let a = state.account;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(SPACING)
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || create_label(a.creating.get()),
                    move || !checked.with(|c| c.complete) || a.creating.get(),
                )
                .on_click(move |_| create(state, checked)),
            ),
        )
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, "Cancel", move || a.creating.get())
                    .on_click(move |_| show(state, false)),
            ),
        )
}

/// Makes the account, if it may be made: one write, while none is in
/// flight (shell.qml:666-697, `createAccount` :122-131, `write_once`). Once
/// the core has made it, the form hides, emptied but for its kind and
/// currency, with the keys given back to the window if they were in it,
/// and a snackbar says so; the book is asked again, so ACCOUNTS shows the
/// account. A refusal, or the core stopping first, is said on the status
/// line, and what is typed stays: a refusal of the name under the name, a
/// name taken in the window's words (`model::refusal`).
fn create(state: AppState, checked: Memo<Checked>) {
    let a = state.account;
    let Some(params) = untrack(|| checked.with(|c| c.request.clone())) else {
        return;
    };
    let name = params["name"].as_str().unwrap_or_default().to_owned();
    let sent = name.clone();
    write_once_or(
        state,
        a.creating,
        a.said,
        "account.create",
        params,
        move |_| {
            if within(a.inputs.form) {
                state.keys.focus();
            }
            a.name.set(String::new());
            a.opening.set(String::new());
            a.shown.set(false);
            a.said.set(None);
            state.confirm(created(&name));
        },
        move |failed| {
            let Refusal { words, of_the_name } = refusal(&failed, &sent);
            a.of_the_name.set(of_the_name);
            a.said.set(Some(Said::error(words)));
        },
    );
}

/// The status line says nothing more once anything in the form changes:
/// what it said was of what was sent.
fn clear_said_when_typed_changes(state: AppState) {
    let a = state.account;
    effect_with(move |before: Option<Typed>| {
        let now = a.typed();
        if before.is_some_and(|before| before != now) {
            untrack(|| a.said.set(None));
        }
        now
    });
}
