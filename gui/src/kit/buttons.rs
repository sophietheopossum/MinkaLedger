//! The forms' buttons: md3e's, the compact size's smallest, 28 high, as
//! the QML's `PushButton`s were small (modules/PushButton.qml). The one a
//! form is for, Record or Create, is md3e's filled button, `red` with
//! `ground` on it, where the QML's primary button was `purpleDim`
//! (PushButton.qml:19-23); the rest are md3e's outlined button, and not its
//! text button, whose label is `red`, which marks what is chosen.
//!
//! Each gives the keys back to the window when it is turned off while it
//! has them ([`back_to_the_window`]).

use super::focus::{back_to_the_window, within};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ButtonSize, ButtonStyle, styled_button};

/// The button a form is for, off while `off` says so. `keys` is the
/// window's box (`AppState::keys`).
pub fn filled(keys: NodeRef, label: impl IntoTextSource, off: impl Fn() -> bool + 'static) -> Div {
    small(keys, label, ButtonStyle::filled(), off)
}

/// The button a form is for, which does `act` when it is clicked, or
/// pressed by the keys, while it is on: [`filled`], in a box of its own
/// that hears where a press lands first. A press gives the button the keys
/// while it is on, and the window's box otherwise. A press that leaves a
/// picker holding a search puts the account's name back in it, and so can
/// turn the button on before it is let go: that click does nothing, for the
/// form showed no account when the button was pressed (Sophie's pick,
/// 7/12/2026, for Record). A click by the keys has no press.
pub fn submit(
    keys: NodeRef,
    label: impl IntoTextSource,
    off: impl Fn() -> bool + 'static,
    act: impl Fn() + 'static,
) -> Div {
    // Whether the press of a click found the button off.
    let (button, pressed_off) = (node_ref(), signal(false));
    div()
        .flex_none()
        .on_pointer_down(move |_| pressed_off.set(!within(button)))
        .child(
            filled(keys, label, off)
                .node_ref(button)
                .on_click(move |click| {
                    if click.button.is_none() || !pressed_off.get_untracked() {
                        act();
                    }
                }),
        )
}

/// What Create says, and while its write is in flight, in every form that
/// creates (shell.qml:663, modules/SeriesForm.qml:653-654,
/// modules/ScenarioPanel.qml:178).
pub fn create_label(creating: bool) -> &'static str {
    if creating { "Creating…" } else { "Create" }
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
