//! The book's currencies, CURRENCIES (`Panel::Currencies`): the port of
//! modules/CurrencyPanel.qml, reached from the new account form's
//! "+ currency…" (shell.qml:634-643). A currency is added by its code, and
//! a code the ISO table knows brings its name and its scale with it, so
//! that the scale, which divides every amount ever recorded in it, is not
//! typed and so not typed wrong (CurrencyPanel.qml:5-15); only a code the
//! table does not know asks for a name and how many decimal places
//! (`model`). Under that are the book's currencies, each with its scale,
//! and a × on those that can go.
//!
//! Each time the panel shows, what is typed and what its line said are
//! cleared and the book is asked for its currencies (:60-73), which the
//! window keeps (`Loaded::currencies`), so the new account form's chips
//! have them too. Close goes back to the overview, where the new account
//! form is as it was (shell.qml:927).
//!
//! What differs from the QML, each a default told to Sophie (8/12/2026),
//! or for the reason given:
//! - it is md3e's: the code and the name are its text fields, the decimal
//!   places its filter chips, as every Minka row that picks one of a few
//!   values is (her pick, 28/11/2026; `kit::chips`), where the QML's were
//!   its buttons with the one chosen primary (:191-204); "Add currency" is
//!   its filled button, and Close its outlined one, where both were the
//!   QML's primary (:137, :210-215): the one a form is for is the filled
//!   one;
//! - the book's currencies are md3e's input chips, each its code and
//!   scale in monospace and what it is used as after them, faint, where
//!   the QML's were boxes of its own with the scale smaller than the code
//!   (:240-300): an md3e chip has one label, which md3e sets at its own
//!   size in the scheme's `on_surface_variant`, `textMuted`, where the
//!   QML's code was `text` at `fontSize - 1` and its scale `textFaint` at
//!   `fontSize - 4` (:258-273); the × is the chip's own trailing icon;
//! - what was added or removed is said in a snackbar (`AppState::confirm`),
//!   and a refusal in `warnAmber` on the panel's line, where the QML's line
//!   took its colour from the words, so that a refusal with "removed" or
//!   "added" in it was green (:221-222);
//! - the code field has the keys as the panel shows, as the forms that are
//!   panels of their own have (`kit::focus::focus_on_opening`), and Enter
//!   adds the currency, as Save is Enter in the account manager: in the
//!   code for a code the table knows, and in the name for one it does not,
//!   where Enter in the code gives the name the keys, so that the decimal
//!   places are in view before such a code is added; the QML's fields had
//!   neither.
//!
//! One write is in flight at a time (`saving`, :29): while it is, "Add
//! currency" says "Saving…" and is off, the decimal places' chips are off,
//! and a × sends nothing. When the core stops before it answered, the line
//! says the QML's words (`kit::messages::Write::Change`, :111-119).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! CurrencyPanel.qml.

pub mod model;
#[cfg(test)]
mod tests;

use crate::frame::{panel_box_headed, panel_head};
use crate::kit::buttons;
use crate::kit::chips::{self, chip_row};
use crate::kit::focus::{
    back_to_the_window, done_with, focus_on_opening, give_the_keys, has_the_keys,
    to_the_window_if_lost,
};
use crate::kit::messages::{Said, Write, fault, faults, status_line, write_once};
use crate::model::reply::{self, Currency};
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ChipStyle, TextFieldStyle, input_chip, outlined_text_field};
use anti_webui_md3e::icons;
use model::*;
use serde_json::{Value, json};

/// How wide the code's field and the name's are (:145, :178).
const CODE_W: f32 = 90.0;
const NAME_W: f32 = 170.0;
/// Between the parts of a row (:142, :175), and between the lines beside
/// the code (:151) and those over the chips (:184).
const ROW_GAP: f32 = 6.0;
const VERDICT_GAP: f32 = 1.0;
const DIGITS_GAP: f32 = 2.0;
/// Between a chip's label and what it is used as (:257).
const USED_GAP: f32 = 6.0;
/// Between the rows of the book's chips when they wrap (:237).
const CHIPS_DOWN: f32 = 6.0;

/// The panel's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The panel's box.
    pub panel: NodeRef,
    pub code: NodeRef,
    pub name: NodeRef,
}

/// What the currencies panel holds (`AppState::currencies`). Signals, so
/// it is `Copy`.
#[derive(Clone, Copy)]
pub struct Currencies {
    /// The code as it is typed (`codeField`, :143-148).
    pub code: Signal<String>,
    /// The name typed for a code the table does not know (`nameField`,
    /// :176-181).
    pub name: Signal<String>,
    /// The decimal places chosen for such a code (`manualDigits`, :30).
    pub digits: Signal<u32>,
    /// A write is in flight (`saving`, :29).
    pub saving: Signal<bool>,
    /// What the panel's line says: a refusal (`note`, :28).
    pub said: Signal<Option<Said>>,
    pub inputs: Inputs,
}

impl Currencies {
    /// The panel as it first is. Make it in the window's root.
    pub fn new() -> Currencies {
        Currencies {
            code: signal(String::new()),
            name: signal(String::new()),
            digits: signal(FIRST_DIGITS),
            saving: signal(false),
            said: signal(None),
            inputs: Inputs {
                panel: node_ref(),
                code: node_ref(),
                name: node_ref(),
            },
        }
    }
}

/// The panel, for the window's state: built once, as the window opens. As
/// high as what it holds, which scrolls under its head in a window too
/// short for it.
pub fn panel(state: AppState) -> Div {
    let c = state.currencies;
    let listed = memo(move || {
        state
            .loaded
            .with(|loaded| loaded.currencies.as_ref().map(reply::currencies))
    });
    let book = memo(move || {
        listed.with(|answer| match answer {
            Some(Ok(currencies)) => currencies.clone(),
            _ => Vec::new(),
        })
    });
    let verdict = memo(move || {
        let code = c.code.with(|typed| code_of(typed));
        book.with(|book| {
            let codes: Vec<String> = book.iter().map(|currency| currency.code.clone()).collect();
            verdict(&code, &codes)
        })
    });
    let params = memo(move || {
        let code = c.code.with(|typed| code_of(typed));
        c.name
            .with(|name| create_params(&code, verdict.get(), name, c.digits.get()))
    });
    asked_as_it_shows(state);
    focus_on_opening(
        state,
        |panel| panel == Panel::Currencies,
        c.inputs.panel,
        c.inputs.code,
        c.code,
    );
    panel_box_headed(head(state))
        .node_ref(c.inputs.panel)
        .flex_shrink(1.0_f32)
        .min_h(0.0_f32)
        .child(faults(move || vec![listed.with(fault)]))
        .child(
            div()
                .flex_shrink(1.0_f32)
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .pt(FLOATED_LABEL)
                .pr(SCROLLBAR_ZONE)
                .flex()
                .flex_col()
                .gap(PANEL_GAP)
                .child(code_row(state, verdict, params))
                .child(asked_row(state, verdict, params))
                .child(add_row(state, verdict, params))
                .child(section_label(IN_THIS_BOOK).text_size(FONT_SIZE - 3.0).flex_none())
                .child(in_this_book(state, book)),
        )
}

/// Between what the panel holds, as in every QML panel (:124).
const PANEL_GAP: f32 = 8.0;
/// How far above its field the label of the code stands once it has
/// floated, half its line (anti-webui-md3e's components/text_field.rs,
/// `-small_line / 2.0`): room the body keeps over the field, which it
/// would clip as it scrolls.
const FLOATED_LABEL: f32 = 8.0;

/// The head: CURRENCIES, and Close, which goes back to the overview
/// (:126-138).
fn head(state: AppState) -> Div {
    panel_head(
        Panel::Currencies.title(),
        buttons::outlined(state.keys, "Close", || false).on_click(move |_| {
            done_with(state, state.currencies.inputs.panel, |panel| {
                panel == Panel::Currencies
            })
        }),
    )
}

/// The code, and what is said of it beside it: its name in `okGreen` with
/// its scale under it for a code the table knows, `warnAmber` for one the
/// book has, faint otherwise (:141-170). Enter adds a code the table knows,
/// and takes one it does not know to its name ([`code_entered`]).
fn code_row(state: AppState, verdict: Memo<Verdict>, params: Memo<Option<Value>>) -> Div {
    let c = state.currencies;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .child(
            div().flex_none().w(CODE_W).child(
                outlined_text_field(
                    c.code,
                    TextFieldStyle::new()
                        .label(CODE_LABEL)
                        .placeholder(CODE_HINT)
                        .input_ref(c.inputs.code)
                        .on_submit(move |_| code_entered(state, verdict, params)),
                )
                .w_full(),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(VERDICT_GAP)
                .child(
                    ui_text(move || verdict.get().words(), FONT_SIZE - 2.0, TEXT_FAINT)
                        .dyn_style(move |s| s.text_color(color(verdict.get().colour()))),
                )
                .child(
                    div()
                        .flex_none()
                        .dyn_style(move |s| {
                            if verdict.get().scale_line().is_some() {
                                s
                            } else {
                                s.hidden()
                            }
                        })
                        .child(mono_text(
                            move || verdict.get().scale_line().unwrap_or_default(),
                            FONT_SIZE - 4.0,
                            TEXT_FAINT,
                        )),
                ),
        )
}

/// For a code the table does not know: its name, the code where none is
/// typed, and how many decimal places it has, as md3e's filter chips
/// (:172-206). Enter in the name adds it.
fn asked_row(state: AppState, verdict: Memo<Verdict>, params: Memo<Option<Value>>) -> Div {
    let c = state.currencies;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .dyn_style(move |s| if verdict.get().asks() { s } else { s.hidden() })
        .child(
            div().flex_none().w(NAME_W).child(dyn_view(move || {
                // Built again when the code changes: it is the name's hint.
                let hint = c.code.with(|typed| code_of(typed));
                untrack(|| {
                    outlined_text_field(
                        c.name,
                        TextFieldStyle::new()
                            .label(NAME_LABEL)
                            .placeholder(hint)
                            .input_ref(c.inputs.name)
                            .on_submit(move |_| add(state, params)),
                    )
                    .w_full()
                })
            })),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(DIGITS_GAP)
                .child(ui_text(DIGITS_LABEL, FONT_SIZE - 4.0, TEXT_FAINT).flex_none())
                .child(chip_row(CHIPS_DOWN).children(DIGITS.map(|digits| {
                    chips::choice(
                        state.keys,
                        digits.to_string(),
                        move || c.digits.get() == digits,
                        move || c.digits.set(digits),
                        move || c.saving.get(),
                    )
                }))),
        )
}

/// "Add currency", on while what is typed can be added and no write is in
/// flight, and the panel's line beside it (:208-226).
fn add_row(state: AppState, verdict: Memo<Verdict>, params: Memo<Option<Value>>) -> Div {
    let c = state.currencies;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(PANEL_GAP)
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || add_label(c.saving.get()),
                    move || !verdict.get().may_add() || c.saving.get(),
                )
                .on_click(move |_| add(state, params)),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .child(status_line(move || c.said.get())),
        )
}

/// The book's currencies, in the core's order, each an md3e input chip: its
/// code and scale in monospace, then, for one that cannot go, what it is
/// used as, faint, at `fontSize - 4` (:274-282); one that can go has a ×
/// (:228-302).
fn in_this_book(state: AppState, book: Memo<Vec<Currency>>) -> Div {
    chip_row(CHIPS_DOWN).child(dyn_view(move || {
        let book = book.get();
        untrack(|| fragment(book.into_iter().map(|currency| chip(state, currency))))
    }))
}

fn chip(state: AppState, currency: Currency) -> Div {
    let style = ChipStyle::new().font_family(MONO_FAMILY);
    let label = chip_label(&currency);
    let chip = match used_as(&currency) {
        None => {
            let code = currency.code.clone();
            input_chip(label, style.trailing(icons::CLOSE, move || remove(state, code.clone())))
        }
        Some(used) => input_chip(label, style)
            .child(ui_text(used, FONT_SIZE - 4.0, TEXT_FAINT).flex_none().ml(USED_GAP)),
    };
    chip.on_focus_change(back_to_the_window(state.keys))
}

/// Each time the panel shows, what is typed and what its line said are
/// cleared, and the book is asked for its currencies, which the window
/// keeps (:60-73). A refusal shows in the header, as the window's own
/// requests' do.
fn asked_as_it_shows(state: AppState) {
    let c = state.currencies;
    effect_with(move |shown: Option<bool>| {
        let now = state.panel.get() == Panel::Currencies;
        if now && shown != Some(true) {
            untrack(|| {
                batch(|| {
                    c.code.set(String::new());
                    c.name.set(String::new());
                    c.said.set(None);
                });
                let loaded = state.loaded;
                state.request(LIST, json!({}), move |reply| {
                    if let Ok(answer) = reply {
                        loaded.update(|loaded| loaded.currencies = Some(answer));
                    }
                });
            });
        }
        now
    });
}

/// Enter in the code: a code the table knows is added with its own scale;
/// for one it does not know, the keys go to its name, with the decimal
/// places in view beside it, for its scale is never taken from a press
/// made before they showed (CurrencyPanel.qml:7-15). Enter in the name adds
/// it then.
fn code_entered(state: AppState, verdict: Memo<Verdict>, params: Memo<Option<Value>>) {
    let c = state.currencies;
    match untrack(|| verdict.get()) {
        Verdict::Unknown => give_the_keys(c.inputs.name, c.name),
        _ => add(state, params),
    }
}

/// "Add currency", or Enter in the code or the name, while what is typed
/// can be added (`add`, :81-98): one write, while none is in flight. Once
/// the core has made it, what is typed is cleared, with the keys in the
/// code if they were in the name, which then hides, and a snackbar says
/// what was added; the book is asked again by itself, for the write moves
/// the core's revision.
fn add(state: AppState, params: Memo<Option<Value>>) {
    let c = state.currencies;
    let Some(params) = untrack(|| params.get()) else {
        return;
    };
    let sent = params.clone();
    write_once(state, c.saving, c.said, Write::Change, CREATE, params, move |answer| {
        if has_the_keys(c.inputs.name) {
            c.inputs.code.focus();
        }
        c.code.set(String::new());
        c.name.set(String::new());
        state.confirm(added(&answer, &sent));
    });
}

/// A currency's ×: it goes at once, and a snackbar says so (`remove`,
/// :100-109); what the core refuses is said on the panel's line.
fn remove(state: AppState, code: String) {
    let c = state.currencies;
    write_once(
        state,
        c.saving,
        c.said,
        Write::Change,
        DELETE,
        delete_params(&code),
        move |_| {
            to_the_window_if_lost(state.keys);
            state.confirm(removed(&code));
        },
    );
}
