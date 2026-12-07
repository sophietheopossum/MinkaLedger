//! The forms' buttons: md3e's, the compact size's smallest, 28 high, as
//! the QML's `PushButton`s were small (modules/PushButton.qml). The one a
//! form is for, Record or Create, is md3e's filled button, `red` with
//! `ground` on it, where the QML's primary button was `purpleDim`
//! (PushButton.qml:19-23); the rest are md3e's outlined button, and not its
//! text button, whose label is `red`, which marks what is chosen.
//!
//! Each gives the keys back to the window when it is turned off while it
//! has them ([`back_to_the_window`]).

use super::focus::back_to_the_window;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ButtonSize, ButtonStyle, styled_button};

/// The button a form is for, off while `off` says so. `keys` is the
/// window's box (`AppState::keys`).
pub fn filled(keys: NodeRef, label: impl IntoTextSource, off: impl Fn() -> bool + 'static) -> Div {
    small(keys, label, ButtonStyle::filled(), off)
}

/// Any other button of a form, off while `off` says so.
pub fn outlined(
    keys: NodeRef,
    label: impl IntoTextSource,
    off: impl Fn() -> bool + 'static,
) -> Div {
    small(keys, label, ButtonStyle::outlined(), off)
}

fn small(
    keys: NodeRef,
    label: impl IntoTextSource,
    style: ButtonStyle,
    off: impl Fn() -> bool + 'static,
) -> Div {
    styled_button(label, style.size(ButtonSize::ExtraSmall).disabled_when(off))
        .on_focus_change(back_to_the_window(keys))
}
