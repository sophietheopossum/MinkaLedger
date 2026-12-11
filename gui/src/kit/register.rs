//! A dense register's list, which the payments register and the import
//! tab's review share (modules/PaymentsPanel.qml:588-746,
//! modules/ImportPanel.qml:279-386): a box of `ground` with a line of
//! `line` round it, its rows 34 high, as the payments register's are (the
//! import tab's QML rows were 22, ImportPanel.qml:297), a row's date in a
//! column as wide as the longest date, and its amount in one 84 wide, each
//! set at its right. What else a row holds is its panel's.

use super::date::column_w;
use crate::theme::*;
use anti_webui::prelude::*;

/// The box's corners, and how far in from its edge the rows are
/// (PaymentsPanel.qml:593, :600; ImportPanel.qml:283-290).
pub const BOX_RADIUS: f32 = 5.0;
pub const LIST_INSIDE: f32 = 4.0;
/// A row: its height (PaymentsPanel.qml:619), its corners (:620), how far
/// its parts are in from its ends (:644-645), and its amount's column
/// (:698; ImportPanel.qml:337).
pub const ROW_H: f32 = 34.0;
pub const ROW_RADIUS: f32 = 3.0;
pub const ROW_SIDE: f32 = 6.0;
pub const AMOUNT_W: f32 = 84.0;

/// The box (PaymentsPanel.qml:588-600, :748-763): `ground`, with a line of
/// `line` round it and corners of 5. The payments register's pane is in
/// one too.
pub fn boxed() -> Div {
    div()
        .bg(color(GROUND))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(BOX_RADIUS)
}

/// A row's date, d/M/yyyy, in faint monospace, set at the right of a
/// column as wide as the longest (PaymentsPanel.qml:654-661,
/// ImportPanel.qml:319-325).
pub fn date_cell(date: impl IntoTextSource) -> Div {
    div()
        .flex_none()
        .w(column_w(FONT_SIZE - 3.0))
        .flex()
        .flex_row()
        .justify_end()
        .child(mono_text(date, FONT_SIZE - 3.0, TEXT_FAINT))
}

/// A row's amount, `amount`, set at the right of its column
/// (PaymentsPanel.qml:697-704, ImportPanel.qml:335-345).
pub fn amount_cell(amount: Text) -> Div {
    div()
        .flex_none()
        .w(AMOUNT_W)
        .flex()
        .flex_row()
        .justify_end()
        .child(amount)
}
