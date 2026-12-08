//! Emptying the book, EMPTY THIS BOOK (`Panel::Danger`): the port of
//! modules/DangerZone.qml, reached only from "empty this book…" in the
//! account manager (`manager`). The point of it is friction that informs:
//! it says what will go, and "Empty the book" stays off until the word is
//! typed in full, which a stray click cannot do (DangerZone.qml:5-10). And
//! what it does can be undone: the core copies the book beside it before it
//! clears anything, and refuses to go on if it cannot (:12-15, src/lib.rs,
//! "book.reset"); the copy's path is said once it is done.
//!
//! Each time the panel shows, the field and what the last emptying came to
//! are cleared and the book is asked what it holds (`analysis.query`, the
//! QML's question, :33-60), and asked again whenever it is written to while
//! the panel shows. A book with no account and no payment is already empty,
//! and the panel says so and has only Close (:118-134, :171-176).
//!
//! What differs from the QML, each Sophie's pick or a default told to her
//! (8/12/2026):
//! - it is an amber warning: its line, its title and "Empty the book",
//!   which is md3e's filled button, are `warnAmber`, where the QML's were
//!   `red` and its "Empty the book" a plain button (:22-25, :111-116,
//!   :156-161); Cancel, and Close, are md3e's outlined buttons, where the
//!   QML's Cancel was its primary one (:162-168);
//! - Cancel and Close go back to the account manager, as the QML's did,
//!   whose accounts were still being edited under it (shell.qml:935);
//! - a question the core refuses, or whose answer does not read, is said in
//!   `warnAmber`, where the QML said "reading the book…" for ever (:51-59);
//!   so is emptying that failed, where the QML's result line was in `text`
//!   (:80-83);
//! - when the core stops before it answered, the panel says the QML's words
//!   (`kit::messages::Write::Emptying`, :94-104).
//!
//! One write is in flight at a time (`saving`, :31): while it is, "Empty
//! the book" says "Emptying…" and is off, and so is Cancel.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! DangerZone.qml.

pub mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box_headed;
use crate::kit::buttons;
use crate::kit::focus::done_with;
use crate::kit::messages::{Said, Write, status_line, write_once_or};
use crate::kit::rows::FIELD_GAP;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};
use model::*;

/// How wide the field is (:152).
const FIELD_W: f32 = 200.0;

/// The panel's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The panel's box.
    pub panel: NodeRef,
    pub field: NodeRef,
}

/// What the book holds, as far as the panel knows: asked, or answered, or
/// not, in the words to say in `warnAmber`.
pub type Holds = Option<Result<Counts, String>>;

/// What the panel holds while it shows (`AppState::emptying`). Signals, so
/// it is `Copy`.
#[derive(Clone, Copy)]
pub struct Emptying {
    /// What is typed in the field (`confirmField`, :150-155).
    pub typed: Signal<String>,
    /// What the book holds (`counts`, :28): none while it is asked.
    pub holds: Signal<Holds>,
    /// A write is in flight (`saving`, :31).
    pub saving: Signal<bool>,
    /// Why the book was not emptied, in `warnAmber` (`result`, :29, when it
    /// is an error).
    pub said: Signal<Option<Said>>,
    /// What emptying the book came to (`result`, `backup`, :29-30).
    pub emptied: Signal<Option<Emptied>>,
    pub inputs: Inputs,
}

impl Emptying {
    /// The panel as it first is. Make it in the window's root.
    pub fn new() -> Emptying {
        Emptying {
            typed: signal(String::new()),
            holds: signal(None),
            saving: signal(false),
            said: signal(None),
            emptied: signal(None),
            inputs: Inputs {
                panel: node_ref(),
                field: node_ref(),
            },
        }
    }
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let e = state.emptying;
    let empty = memo(move || {
        e.holds
            .with(|holds| matches!(holds, Some(Ok(counts)) if counts.is_empty()))
    });
    let shown_unless = move |hidden: bool| move |s: Style| if hidden { s.hidden() } else { s };
    asked_as_it_shows(state);
    panel_box_headed(ui_text(Panel::Danger.title(), FONT_SIZE - 2.0, WARN_AMBER))
        .border_color(color(WARN_AMBER))
        .node_ref(e.inputs.panel)
        .flex_none()
        .child(holds_line(state))
        .child(
            div()
                .flex_none()
                .dyn_style(move |s| shown_unless(empty.get())(s))
                .child(ui_text(COPY, FONT_SIZE - 3.0, OK_GREEN)),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(FIELD_GAP)
                .dyn_style(move |s| shown_unless(empty.get())(s))
                .child(
                    div().flex_none().w(FIELD_W).child(
                        outlined_text_field(
                            e.typed,
                            TextFieldStyle::new()
                                .label(FIELD_LABEL)
                                .placeholder(TOKEN)
                                .input_ref(e.inputs.field),
                        )
                        .w_full(),
                    ),
                )
                .child(
                    div().flex_none().child(
                        buttons::warning(
                            state.keys,
                            move || button_label(e.saving.get()),
                            move || !e.typed.with(|typed| armed(typed)) || e.saving.get(),
                        )
                        .on_click(move |_| empty_it(state)),
                    ),
                )
                .child(
                    div().flex_none().child(
                        buttons::outlined(state.keys, "Cancel", move || e.saving.get())
                            .on_click(move |_| back(state)),
                    ),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .dyn_style(move |s| shown_unless(!empty.get())(s))
                .child(
                    buttons::outlined(state.keys, "Close", || false)
                        .on_click(move |_| back(state)),
                ),
        )
        .child(status_line(move || e.said.get()))
        .child(emptied_lines(state))
}

/// What the book holds, what it is asked, or why that was not answered:
/// in `text`, faint for a book already empty, `warnAmber` for a failure
/// (:118-134).
fn holds_line(state: AppState) -> Text {
    let e = state.emptying;
    ui_text(
        move || {
            e.holds.with(|holds| match holds {
                None => READING.to_owned(),
                Some(Ok(counts)) => removes(counts),
                Some(Err(words)) => words.clone(),
            })
        },
        FONT_SIZE - 1.0,
        TEXT,
    )
    .flex_none()
    .dyn_style(move |s| {
        let hex = e.holds.with(|holds| match holds {
            Some(Ok(counts)) if counts.is_empty() => TEXT_FAINT,
            Some(Err(_)) => WARN_AMBER,
            _ => TEXT,
        });
        s.text_color(color(hex))
    })
}

/// What emptying the book came to: how many tables were cleared, in
/// `text`, and where the copy of the book as it was is, in `okGreen`
/// monospace (:178-197). Nothing, taking no room, before.
fn emptied_lines(state: AppState) -> Div {
    let e = state.emptying;
    let said = move |of: fn(&Emptied) -> String| {
        move || e.emptied.with(|emptied| emptied.as_ref().map(of).unwrap_or_default())
    };
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(FIELD_GAP)
        .dyn_style(move |s| {
            if e.emptied.with(Option::is_some) {
                s
            } else {
                s.hidden()
            }
        })
        .child(ui_text(said(|e| result_line(e.tables)), FONT_SIZE - 1.0, TEXT).flex_none())
        .child(mono_text(said(|e| backup_line(&e.backup)), FONT_SIZE - 3.0, OK_GREEN).flex_none())
}

/// Each time the panel shows, the field and what the last emptying came to
/// are cleared and the book is asked what it holds (:33-43); while it
/// shows, the book is asked again whenever it is written to, as after it is
/// emptied (:89).
fn asked_as_it_shows(state: AppState) {
    let e = state.emptying;
    let opened = move || {
        batch(|| {
            e.typed.set(String::new());
            e.said.set(None);
            e.emptied.set(None);
            e.holds.set(None);
        })
    };
    state.ask_while_shown(Panel::Danger, opened, move || ask(state));
}

/// Asks the book what it holds (`load`, :45-60).
fn ask(state: AppState) {
    let e = state.emptying;
    state.request(QUERY, counts_params(), move |answer| {
        let holds = answer.map_err(|failed| failed.to_string()).and_then(|answer| {
            counts(&answer).map_err(|why| format!("could not read {why}"))
        });
        e.holds.set(Some(holds));
    });
}

/// "Empty the book", while the word is typed (`reset`, :74-92): once the
/// core has emptied it, the field is cleared and the panel says how many
/// tables were and where the copy is; the book is asked again by itself,
/// for the write moves the core's revision.
fn empty_it(state: AppState) {
    let e = state.emptying;
    if !e.typed.with_untracked(|typed| armed(typed)) {
        return;
    }
    write_once_or(
        state,
        e.saving,
        e.said,
        RESET,
        reset_params(),
        move |answer| {
            e.typed.set(String::new());
            match emptied(&answer) {
                Ok(done) => e.emptied.set(Some(done)),
                Err(why) => e.said.set(Some(Said::error(format!("could not read {why}")))),
            }
        },
        move |failed| e.said.set(Some(Said::error(Write::Emptying.failed(&failed)))),
    );
}

/// Cancel or Close: back to the account manager (`done`, :167, :175).
fn back(state: AppState) {
    done_with(state, state.emptying.inputs.panel, |panel| {
        panel == Panel::Danger
    });
}
