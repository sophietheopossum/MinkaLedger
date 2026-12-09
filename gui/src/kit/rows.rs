//! How a form's fields are laid out in rows: side by side, each its share
//! of the row's width, `FIELD_GAP` apart, as the QML's forms set theirs
//! (modules/EntryForm.qml:343, :376, :409; modules/SeriesForm.qml:329,
//! :416, :459).

use crate::theme::FIELD_H;
use anti_webui::prelude::*;

/// Between the fields of a row and between a form's buttons
/// (EntryForm.qml:343, :376, :409, :498, :543; SeriesForm.qml:329, :651).
pub const FIELD_GAP: f32 = 8.0;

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
