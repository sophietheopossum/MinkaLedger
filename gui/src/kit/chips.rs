//! A choice of one of a few values, as md3e's filter chips: the kinds and
//! the currencies of a new account, and a recurring payment's preset, its
//! weekday, its end and what it does on a weekend. Every Minka app's row
//! that picks one of a few values is one (Sophie's pick, 28/11/2026;
//! MinkaConf/src/kit.rs, `choice_row`), where the QML's was a row of its
//! buttons with the chosen one primary (shell.qml:600-616,
//! modules/SeriesForm.qml:353-374).

use super::focus::back_to_the_window;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ChipStyle, styled_filter_chip};

/// Between two chips side by side, as between MinkaConf's
/// (MinkaConf/src/kit.rs:82) and the QML's buttons (shell.qml:605,
/// SeriesForm.qml:355).
pub const CHIP_GAP: f32 = 6.0;

/// A row of chips that wraps, [`CHIP_GAP`] apart across and `down` apart
/// down, their middles in line: a button or a word beside them is lower
/// than a chip.
pub fn chip_row(down: f32) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .column_gap(CHIP_GAP)
        .row_gap(down)
}

/// One of a few values: md3e's filter chip, 32 high, md3e having no
/// smaller chip. The one chosen is filled `red` with `ground` on it, md3e's
/// `selected_container`, and has md3e's check before its label; the others
/// are outlined in `line`. Its label is in Roboto Flex, as the QML's
/// buttons' were (modules/PushButton.qml:28) and as the scenarios' chips
/// are, where MinkaConf's are in monospace, as its QML's were. Off while
/// `off` says so. A click on it chooses it, and a click on the one chosen
/// leaves it chosen. `keys` is the window's box (`AppState::keys`), which
/// has the keys again if the chip had them when it was turned off.
pub fn choice(
    keys: NodeRef,
    label: impl IntoTextSource,
    chosen: impl Fn() -> bool + 'static,
    choose: impl Fn() + 'static,
    off: impl Fn() -> bool + 'static,
) -> Div {
    styled_filter_chip(
        label,
        Binding::new(chosen, move |on: bool| {
            if on {
                choose();
            }
        }),
        ChipStyle::new().disabled_when(off),
    )
    .on_focus_change(back_to_the_window(keys))
}
