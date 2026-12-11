//! The forms' buttons: md3e's, the compact size's smallest, 28 high, as
//! the QML's `PushButton`s were small (modules/PushButton.qml). The one a
//! form is for, Record or Create, is md3e's filled button, `red` with
//! `ground` on it, where the QML's primary button was `purpleDim`
//! (PushButton.qml:19-23); the rest are md3e's outlined button, and not its
//! text button, whose label is `red`, which marks what is chosen.
//!
//! A button for what cannot be taken back, emptying the book, and the way
//! to it, are md3e's filled and text buttons in the scheme's error colours,
//! `warnAmber` (the fork's `ButtonStyle::error`): a warning is amber in her
//! scheme, and red marks what is chosen ([`warning`], [`warning_link`]). A
//! row's own buttons, the account manager's but its delete, which is in
//! the error colours too ([`outlined_warning`]), are md3e's tonal buttons,
//! and one that opens something under its row is a tonal toggle, `red` with
//! `ground` on it while what it opens is open ([`tonal`], [`toggle`]), as
//! the kit's button pressed twice is (`arm`). A toggle whose words say
//! what it opens has md3e's close icon in its place while that is open
//! ([`close_toggle`]), in the same colours.
//!
//! A dense list's rows, the payments register's, have md3e's standard
//! icon buttons at the compact size, an icon with no fill, `textMuted`
//! ([`icon`], [`icon_toggle`], whose icon is `red` and filled while it is
//! on), and md3e's checkbox, which a click anywhere on the row flips
//! ([`row_tick`]).
//!
//! Each gives the keys back to the window when it is turned off while it
//! has them ([`back_to_the_window`]).

use super::focus::{back_to_the_window, within};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    ButtonSize, ButtonStyle, CheckboxStyle, IconButtonStyle, icon_toggle_button, styled_button,
    styled_checkbox, styled_icon_button, styled_toggle_button,
};
use anti_webui_md3e::icons::{self, Symbol};
use anti_webui_md3e::typography::TextStyle;

/// What md3e keeps either side of the label of its smallest compact
/// button, in md3e's medium label (anti-webui-md3e's
/// components/button.rs:115-121).
pub const SIDE: f32 = 12.0;
/// The line round md3e's outlined button, which it adds either side
/// (anti-webui-md3e's components/button.rs:120).
pub const OUTLINE: f32 = 1.0;

/// How wide one of these buttons is with the widest of `labels` on it,
/// an outlined one's line aside ([`OUTLINE`]). A button whose words
/// change, given this as its width at least, does not move what is beside
/// it as they do.
pub fn wide_enough(labels: &[&str]) -> f32 {
    let style = TextStyle::LABEL_MEDIUM.apply(Style::default());
    let widest = labels
        .iter()
        .map(|label| svg::measure_text(label, &style).0.ceil())
        .fold(0.0, f32::max);
    widest + 2.0 * SIDE
}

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

/// The button a panel is for while `primary` says so, [`filled`], and
/// [`outlined`] otherwise, in a box of its own: the rules' "+ new" while
/// the book has no rule, "Link N" while two or more payments are ticked.
/// It is built again only as `primary` changes. A click does `act`. Off
/// while `off` says so.
pub fn filled_while(
    keys: NodeRef,
    primary: impl Fn() -> bool + 'static,
    label: impl IntoTextSource + Clone + 'static,
    off: impl Fn() -> bool + Clone + 'static,
    act: impl Fn() + Clone + 'static,
) -> Div {
    filled_while_wide(keys, primary, label, off, act, None)
}

/// [`filled_while`], `wide` wide at least, its words in the middle: a
/// button whose words change, and that should not move what is beside it
/// as they do (`choose::button`, with [`wide_enough`]).
pub fn filled_while_at_least(
    keys: NodeRef,
    primary: impl Fn() -> bool + 'static,
    label: impl IntoTextSource + Clone + 'static,
    off: impl Fn() -> bool + Clone + 'static,
    act: impl Fn() + Clone + 'static,
    wide: f32,
) -> Div {
    filled_while_wide(keys, primary, label, off, act, Some(wide))
}

fn filled_while_wide(
    keys: NodeRef,
    primary: impl Fn() -> bool + 'static,
    label: impl IntoTextSource + Clone + 'static,
    off: impl Fn() -> bool + Clone + 'static,
    act: impl Fn() + Clone + 'static,
    wide: Option<f32>,
) -> Div {
    let primary = memo(primary);
    div().flex_none().child(dyn_view(move || {
        let primary = primary.get();
        let (label, off, act) = (label.clone(), off.clone(), act.clone());
        untrack(|| {
            let button = if primary {
                filled(keys, label, off)
            } else {
                outlined(keys, label, off)
            };
            let button = match wide {
                Some(wide) => button.min_w(wide),
                None => button,
            };
            button.on_click(move |_| act())
        })
    }))
}

/// What Create says, and while its write is in flight, in every form that
/// creates (shell.qml:663, modules/SeriesForm.qml:653-654,
/// modules/ScenarioPanel.qml:178).
pub fn create_label(creating: bool) -> &'static str {
    if creating { "Creating…" } else { "Create" }
}

/// What a button that saves says while its write is in flight
/// (modules/CurrencyPanel.qml:211).
pub const SAVING: &str = "Saving…";

/// What Save says, and while its write is in flight, where the QML's
/// account editors said "save" and "…" (modules/AccountAdmin.qml:345,
/// :390).
pub fn save_label(saving: bool) -> &'static str {
    if saving { SAVING } else { "Save" }
}

/// Any other button of a form, off while `off` says so.
pub fn outlined(
    keys: NodeRef,
    label: impl IntoTextSource,
    off: impl Fn() -> bool + 'static,
) -> Div {
    small(keys, label, ButtonStyle::outlined(), off)
}

/// The button for what cannot be taken back, filled `warnAmber` with
/// `ground` on it, off while `off` says so: "Empty the book" (Sophie's pick,
/// 8/12/2026).
pub fn warning(keys: NodeRef, label: impl IntoTextSource, off: impl Fn() -> bool + 'static) -> Div {
    small(keys, label, ButtonStyle::filled().error(), off)
}

/// The same before it is armed, md3e's outlined button with its label in
/// `warnAmber`, off while `off` says so: the payments' editor's Delete and
/// the account manager's "delete" (`arm::Arming::warning`).
pub fn outlined_warning(
    keys: NodeRef,
    label: impl IntoTextSource,
    off: impl Fn() -> bool + 'static,
) -> Div {
    small(keys, label, ButtonStyle::outlined().error(), off)
}

/// The way to such a button, its label in `warnAmber` on nothing: "empty
/// this book…", which only opens a panel.
pub fn warning_link(keys: NodeRef, label: impl IntoTextSource) -> Div {
    small(keys, label, ButtonStyle::text().error(), || false)
}

/// A row's own button, `line` with `text` on it, off while `off` says so.
pub fn tonal(keys: NodeRef, label: impl IntoTextSource, off: impl Fn() -> bool + 'static) -> Div {
    small(keys, label, ButtonStyle::tonal(), off)
}

/// A row's button that opens something under the row, and closes it again:
/// md3e's tonal toggle, `red` with `ground` on it while `open` says it is
/// open, as what is on is. A click flips `open`. Off while `off` says so.
pub fn toggle(
    keys: NodeRef,
    label: impl IntoTextSource,
    open: impl Into<Binding<bool>>,
    off: impl Fn() -> bool + 'static,
) -> Div {
    styled_toggle_button(
        label,
        open,
        ButtonStyle::tonal()
            .size(ButtonSize::ExtraSmall)
            .disabled_when(off),
    )
    .on_focus_change(back_to_the_window(keys))
}

/// What shows in a row's [`toggle`]'s place while what it opened is open,
/// to close it: md3e's close icon, a tonal icon toggle at the compact
/// size, 28 square as the toggle is high, `red` with `ground` on it while
/// `open` says it is open, as the toggle is. It is called `label` for
/// assistive technology, which an icon alone says nothing to. A click
/// flips `open`. Off while `off` says so.
pub fn close_toggle(
    keys: NodeRef,
    label: &'static str,
    open: impl Into<Binding<bool>>,
    off: impl Fn() -> bool + 'static,
) -> Div {
    icon_toggle_button(
        icons::CLOSE,
        open,
        IconButtonStyle::tonal()
            .size(ButtonSize::ExtraSmall)
            .disabled_when(off),
    )
    .access(move |a| a.label(label))
    .on_focus_change(back_to_the_window(keys))
}

/// A row's own action as an icon: md3e's standard icon button at the
/// compact size, 28 high, `symbol` in `textMuted` on nothing, called `label`
/// for assistive technology. Off while `off` says so.
pub fn icon(
    keys: NodeRef,
    symbol: &'static Symbol,
    label: &'static str,
    off: impl Fn() -> bool + 'static,
) -> Div {
    styled_icon_button(
        symbol,
        IconButtonStyle::standard()
            .size(ButtonSize::ExtraSmall)
            .disabled_when(off),
    )
    .access(move |a| a.label(label))
    .on_focus_change(back_to_the_window(keys))
}

/// The same that stays on or off: its icon `red` and filled while `on`
/// says it is on, as what is on is. A click flips `on`.
pub fn icon_toggle(
    keys: NodeRef,
    symbol: &'static Symbol,
    label: &'static str,
    on: impl Into<Binding<bool>>,
    off: impl Fn() -> bool + 'static,
) -> Div {
    icon_toggle_button(
        symbol,
        on,
        IconButtonStyle::standard()
            .size(ButtonSize::ExtraSmall)
            .disabled_when(off),
    )
    .access(move |a| a.label(label))
    .on_focus_change(back_to_the_window(keys))
}

/// What a row of a dense list is ticked by: md3e's checkbox, at the compact
/// size a 28 square round its 20 mark, filled `red` with a `ground` mark
/// while `ticked` says so. A click on the row, the square included, is the
/// row's, which flips it: the square lets the pointer through, so the row
/// is one target with one hover, its own, as a Material list item with a
/// checkbox is toggled by its row and its box only shows the state. The
/// keys reach the square as Tab does, and Space flips it with `flip`; that
/// click is the square's own and goes no further, or the row would flip it
/// back. Off while `off` says so.
pub fn row_tick(
    keys: NodeRef,
    ticked: impl Fn() -> bool + 'static,
    flip: impl Fn() + 'static,
    off: impl Fn() -> bool + 'static,
) -> Div {
    styled_checkbox(
        Binding::new(ticked, move |_| flip()),
        CheckboxStyle::new().disabled_when(off),
    )
    .flex_none()
    .pointer_events_none()
    .on_click(|click| click.stop_propagation())
    .on_focus_change(back_to_the_window(keys))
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
