//! The kit on one page, every input in its states, for the pictures
//! `--shot kit` draws (`shot.rs`) and for the kit's tests. The window does
//! not show it: the forms that use the kit come with their panels.
//!
//! Over the seeded book (`shot::seed`), whose accounts the pickers offer
//! and whose descriptions the description picker suggests. A row to each
//! kind of input: the pickers, chosen and empty; the date field, empty,
//! with a date in it and with what is no date; the money field, empty
//! until a picture types in it (`--shot kit` types "1,2", which says
//! nothing until it is entered), with an amount, and, as entered, with a
//! comma that separates no thousands and with an amount below zero, under
//! the entry form's rule; the arming button,
//! before it is armed and armed, in the words of the accounts' "×" and of
//! the rule editor's "Save"; a status line in each tone. And a snackbar,
//! the rules panel's note, when the page is asked for one.

use super::arm::{Arming, arming_button};
use super::date::date_field;
use super::messages::{RULES_NOTE, Said, Write, status_line};
use super::money::{PAYMENT, money_field, reading};
use super::pickers::{Choice, Suggesting, account_picker, asking, description_picker};
use crate::frame::window_box;
use crate::model::Scales;
use crate::model::reply;
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;

/// What the pictures act on: the inputs of the account picker that holds
/// an account, of the empty one and of the description picker, the date
/// field that holds a date, whose calendar a picture opens, and the input
/// of the money field that is empty, which a picture types in.
#[derive(Clone, Copy)]
pub struct Refs {
    pub from: NodeRef,
    pub to: NodeRef,
    pub description: NodeRef,
    pub dated: NodeRef,
    pub typed: NodeRef,
}

impl Refs {
    pub fn new() -> Refs {
        Refs {
            from: node_ref(),
            to: node_ref(),
            description: node_ref(),
            dated: node_ref(),
            typed: node_ref(),
        }
    }
}

/// Inside the page's box, as inside a panel's.
const INSIDE: f32 = 12.0;
const RADIUS: f32 = 8.0;
/// Between the rows, between the inputs of a row, and between an input
/// and what is said over it, which clears an md3e field's label.
const ROW_GAP: f32 = 14.0;
const CELL_GAP: f32 = 10.0;
const CAPTION_GAP: f32 = 8.0;
/// How wide an input is here, and the column of the rows' names.
const CELL_W: f32 = 180.0;
const HEAD_W: f32 = 64.0;

/// What the rules panel says once a rule is corrected
/// (modules/RuleEditor.qml:426-431), for the snackbar.
const NOTE: &str = "Rent: corrected (amount)";
/// What the backups' panel says once the book is backed up
/// (modules/ExportPanel.qml:230-232), for a long note.
const BACKED_UP: &str = "Backed up to ~/Documents/minka-ledger-2026-12-05.db — a real book. To \
                         restore it later: quit the app, delete any -wal and -shm files beside \
                         your book, then copy this over it.";

/// The page, over `state`'s book, as of its today, in the window's own box
/// (`frame::window_box`); with the rules panel's note shown as a snackbar
/// when `confirming`.
pub fn gallery(state: AppState, refs: Refs, confirming: bool) -> Div {
    if confirming {
        state.confirm_for(NOTE, RULES_NOTE);
    }
    window_box(state)
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_col()
                .gap(ROW_GAP)
                .p(INSIDE)
                .bg(color(SURFACE))
                .border(1.0_f32)
                .border_color(color(LINE))
                .rounded(RADIUS)
                .child(section_label("INPUTS"))
                .child(pickers(state, refs))
                .child(dates(state, refs))
                .child(money(state, refs))
                .child(buttons())
                .child(messages()),
        )
        .child(state.snackbars.view())
}

/// A row: its name, then its inputs.
fn row(name: &'static str, cells: Vec<Div>) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(CELL_GAP)
        .child(div().flex_none().w(HEAD_W).child(section_label(name)))
        .children(cells)
}

/// An input with what state it is in over it, in `textFaint`.
fn cell(caption: impl IntoTextSource, input: impl IntoView) -> Div {
    div()
        .flex_none()
        .w(CELL_W)
        .flex()
        .flex_col()
        .gap(CAPTION_GAP)
        .child(ui_text(caption, FONT_SIZE - 3.0, TEXT_FAINT))
        .child(input)
}

/// The book's open accounts, as the pickers offer them.
fn accounts(state: AppState) -> Vec<Choice> {
    state.loaded.with(|loaded| {
        loaded
            .balances
            .as_ref()
            .and_then(|answer| reply::balances(answer).ok())
            .map(|balances| Choice::of(&balances))
            .unwrap_or_default()
    })
}

fn pickers(state: AppState, refs: Refs) -> Div {
    // Card, the last account the list offers, so that `kit-tab` shows the
    // list opened on it, scrolled to it.
    let card = untrack(|| accounts(state))
        .into_iter()
        .find(|account| account.name == "Card")
        .map(|account| account.account_id);
    let (from, to) = (signal(card), signal(None));
    let description = signal(String::new());
    row(
        "PICKERS",
        vec![
            cell(
                "chosen",
                account_picker(
                    move || accounts(state),
                    from,
                    refs.from,
                    TextFieldStyle::new().label("from"),
                )
                .w_full(),
            ),
            cell(
                "nothing chosen",
                account_picker(
                    move || accounts(state),
                    to,
                    refs.to,
                    TextFieldStyle::new().label("to"),
                )
                .w_full(),
            ),
            cell(
                "suggests what the book has",
                description_picker(
                    description,
                    Suggesting::new(asking(state)),
                    TextFieldStyle::new()
                        .label("description")
                        .input_ref(refs.description),
                )
                .w_full(),
            ),
        ],
    )
}

fn dates(state: AppState, refs: Refs) -> Div {
    let field = || TextFieldStyle::new().label("date");
    let date = |typed: &str| date_field(signal(typed.to_owned()), state.today, field).w_full();
    row(
        "DATES",
        vec![
            cell("empty", date("")),
            cell(
                "a date",
                div().node_ref(refs.dated).child(date("24/12/2026")),
            ),
            cell("no such day", date("31/2/2026")),
        ],
    )
}

fn money(state: AppState, refs: Refs) -> Div {
    let scales = memo(move || {
        state.loaded.with(|loaded| {
            loaded
                .currencies
                .as_ref()
                .and_then(|answer| reply::currencies(answer).ok())
                .map(|currencies| Scales::of(&currencies))
                .unwrap_or_default()
        })
    });
    let field = || TextFieldStyle::new().label("amount (GBP)");
    let amount = move |text: Signal<String>, style: TextFieldStyle| {
        let read = reading(
            text,
            move || scales.with(|scales| scales.digits("GBP")),
            PAYMENT,
        );
        money_field(text, read, style).w_full()
    };
    let holding = move |typed: &str| amount(signal(typed.to_owned()), field());
    // The first is empty until `--shot kit` types in it, and that picture
    // neither presses Enter nor leaves it, so what is typed is not entered.
    let typing = signal(String::new());
    let caption = move || {
        if typing.with(String::is_empty) {
            "empty"
        } else {
            "typing, not entered"
        }
    };
    row(
        "MONEY",
        vec![
            cell(caption, amount(typing, field().input_ref(refs.typed))),
            cell("an amount", holding("1,234.50")),
            cell("a comma, entered", holding("1,50")),
            cell("below zero, entered", holding("-5")),
        ],
    )
}

fn buttons() -> Div {
    // Each as wide as its words, as md3e's buttons are.
    let arming = |idle: &'static str, armed: &'static str, on: bool| {
        div()
            .flex()
            .flex_row()
            .child(arming_button(Arming::new(idle, armed), signal(on), || {}))
    };
    row(
        "BUTTONS",
        vec![
            cell("before", arming("×", "sure?", false)),
            cell("armed", arming("×", "sure?", true)),
            cell("before", arming("Save", "Confirm", false)),
            cell("armed", arming("Save", "Confirm", true)),
        ],
    )
}

fn messages() -> Div {
    let line = |said: Said| status_line(move || Some(said.clone()));
    row(
        "MESSAGES",
        vec![
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(6.0_f32)
                .child(line(Said::error(Write::Change.stopped())))
                .child(line(Said::done(BACKED_UP)))
                .child(line(Said::hint("from and to must differ"))),
        ],
    )
}
