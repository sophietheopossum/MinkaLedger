//! How a form's fields are laid out in rows: side by side, each its share
//! of the row's width, `FIELD_GAP` apart, as the QML's forms set theirs
//! (modules/EntryForm.qml:343, :376, :409; modules/SeriesForm.qml:329,
//! :416, :459). And a panel's search, in its head, what in a list's row
//! takes its own clicks, and when a list's rows are of the book as it is.

use crate::state::AppState;
use crate::theme::FIELD_H;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};

/// How wide a panel's search is (modules/RulesPanel.qml:402,
/// modules/PaymentsPanel.qml:540), and what it is called.
const SEARCH_W: f32 = 190.0;
pub const SEARCH_LABEL: &str = "search";

/// A panel's search, in its head: md3e's outlined field, 190 wide, called
/// "search", hinting at `hint` while it is empty. What is typed is `text`,
/// and `input` is its input, to give the keys to.
pub fn search_field(text: Signal<String>, hint: &'static str, input: NodeRef) -> Div {
    div().flex_none().w(SEARCH_W).child(
        outlined_text_field(
            text,
            TextFieldStyle::new()
                .label(SEARCH_LABEL)
                .placeholder(hint)
                .input_ref(input),
        )
        .w_full(),
    )
}

/// Between the fields of a row and between a form's buttons
/// (EntryForm.qml:343, :376, :409, :498, :543; SeriesForm.qml:329, :651).
pub const FIELD_GAP: f32 = 8.0;

/// How far above its field a field's label stands once it has floated,
/// half its line (anti-webui-md3e's components/text_field.rs,
/// `-small_line / 2.0`): room a box that scrolls keeps over its first
/// fields, which it would clip.
pub const FLOATED_LABEL: f32 = 8.0;

/// A row of fields, `FIELD_GAP` apart, their tops in line: a field that
/// says what is wrong under it is higher than the rest.
pub fn row() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(FIELD_GAP)
}

/// What sits beside the fields of a row, a button or a few words, in the
/// middle of their height (EntryForm.qml:439, SeriesForm.qml:444).
pub fn beside(view: impl IntoView) -> Div {
    div()
        .flex_none()
        .h(FIELD_H)
        .flex()
        .flex_row()
        .items_center()
        .child(view)
}

/// A style that shows what it is given while `shows` says so, and
/// otherwise takes no room.
pub fn shown_while(shows: impl Fn() -> bool + 'static) -> impl Fn(Style) -> Style + 'static {
    move |s| if shows() { s } else { s.hidden() }
}

/// A line under a form's fields, in a box of its own, cut with "…" at its
/// end when the form is too narrow for it, and taking no room while
/// `shows` says it is not shown, as a status line takes none while it says
/// nothing: what Record or Create will do (EntryForm.qml:446-489,
/// SeriesForm.qml:486-516).
pub fn line(text: Text, shows: impl Fn() -> bool + 'static) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .min_w(0.0_f32)
        .dyn_style(shown_while(shows))
        .child(text.min_w(0.0_f32).text_ellipsis())
}

/// What sits in a list's row and takes its own clicks, a row's own
/// buttons: a click on it does not reach the row, which a click acts on
/// (ticks a payment, opens a rule's editor, chooses a scenario).
pub fn its_own(view: impl IntoView) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .on_click(|click| click.stop_propagation())
        .child(view)
}

/// Whether a list's rows, asked for at the book's revision `asked_at`, are
/// of the book as it is: nothing was written to it since. While they are
/// not, a row opens nothing and acts on nothing, and its buttons are off:
/// ids are reused in the book, so a row asked for before its last write
/// may stand for another payment, or another rule, by then (Sophie's pick,
/// 7/12/2026, for UPCOMING's rows, `overview::occurrence::rows_are_current`).
/// Tracked.
pub fn current(state: AppState, asked_at: u64) -> bool {
    state.core.revision.get() == asked_at
}

/// A field in a row, `share` of the row's width among the others'
/// (EntryForm.qml:347, :355, :380, :387, :411, :418, :426).
pub fn cell(share: f32, field: impl IntoView) -> Div {
    div()
        .flex_grow(share)
        .flex_shrink(1.0_f32)
        .flex_basis(0.0_f32)
        .min_w(0.0_f32)
        .child(field)
}
