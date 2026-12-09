//! Where the keys are, for a form: whether an input has them, whether
//! anything inside a box has them, giving them to an input as Tab does,
//! and giving them back to the window when a button that is turned off
//! loses them to nothing. The payment form, the new account form and the
//! occurrence editor each give the keys back to the window's box
//! (`AppState::keys`) when they close with the keys inside them, so that
//! what is typed next never goes to a field that is hidden. And what the
//! forms that are panels of their own, the payment form and the form for
//! a new recurring payment, do alike with the keys: where they are when
//! the form opens ([`focus_on_opening`]), Ctrl+Enter ([`ctrl_enter`]), and
//! where they go when it is done with ([`done_with`]).

use crate::state::{AppState, Panel};
use anti_webui::core::reactive::effect_with;
use anti_webui::core::tree::with_doc;
use anti_webui::prelude::*;

/// Whether the input `input` has the keys.
pub fn has_the_keys(input: NodeRef) -> bool {
    let id = untrack(|| input.get());
    with_doc(|d| id.is_some() && d.state.focused == id)
}

/// Whether a menu is open in the window: one of md3e's, or a date field's
/// calendar. The toolkit closes the top one on an Escape that nothing took
/// before it, so a panel that does something of its own on Escape leaves
/// it alone while one is open.
pub fn a_menu_is_open() -> bool {
    with_doc(|d| {
        d.popups.iter().any(|&id| {
            d.get(id)
                .and_then(|node| node.popup())
                .is_some_and(|popup| {
                    popup.kind == PopupKind::Menu && popup.sent.is_some() && !popup.dismissed
                })
        })
    })
}

/// Whether what has the keys is inside `form`.
pub fn within(form: NodeRef) -> bool {
    let root = untrack(|| form.get());
    with_doc(|d| match (root, d.state.focused) {
        (Some(root), Some(focused)) => d.is_ancestor(root, focused),
        _ => false,
    })
}

/// What a button that can be turned off while it has the keys does when it
/// loses them to nothing: it gives them to the window's box, `keys`
/// (`AppState::keys`). The toolkit takes the keys from a control that is
/// turned off while it has them and gives them to nothing, even when
/// another was asked to take them in the same turn (anti-webui-core's
/// view.rs:548-557): so a click on Create, which turns Create off while it
/// has the keys, would leave nothing with them once the form had handed
/// them back to the window, and Escape would reach no handler. Give it to
/// the button's `on_focus_change`.
pub fn back_to_the_window(keys: NodeRef) -> impl Fn(bool) + 'static {
    move |on| {
        if !on {
            to_the_window_if_lost(keys);
        }
    }
}

/// The keys go to the window's box, `keys`, if nothing has them: what had
/// them was turned off, or has gone.
pub fn to_the_window_if_lost(keys: NodeRef) {
    if with_doc(|d| d.state.focused.is_none()) {
        keys.focus();
    }
}

/// When a form shows, from another panel, `input` has the keys, with what
/// it holds, `text`, chosen, unless a field of the form, inside `form`,
/// has them already (Sophie's pick, 7/12/2026). `shows` says which panels
/// are the form.
pub fn focus_on_opening(
    state: AppState,
    shows: impl Fn(Panel) -> bool + 'static,
    form: NodeRef,
    input: NodeRef,
    text: Signal<String>,
) {
    effect_with(move |was: Option<bool>| {
        let now = shows(state.panel.get());
        if now && was != Some(true) {
            untrack(|| {
                if !within(form) {
                    give_the_keys(input, text);
                }
            });
        }
        now
    });
}

/// Whether `key` is Ctrl+Enter, which a form keeps for the button it is
/// for: it is then the form's alone, so the field it is pressed in does
/// nothing with it, and a one-row field enters nothing.
pub fn ctrl_enter(key: &KeyboardEvent) -> bool {
    let m = key.modifiers;
    let pressed = key.key == Key::Named(NamedKey::Enter) && m.primary() && !m.alt;
    if pressed {
        key.prevent_default();
        key.stop_propagation();
    }
    pressed
}

/// A form that is a panel of its own is done with, by what it is for or by
/// Cancel: if it still shows (`shows`), the keys go back to the window's
/// box, if they were inside it, `form`, and what it goes back to shows
/// (`Panel::closes_to`).
pub fn done_with(state: AppState, form: NodeRef, shows: impl Fn(Panel) -> bool) {
    if shows(state.panel.get_untracked()) {
        if within(form) {
            state.keys.focus();
        }
        state.close();
    }
}

/// Gives the keys to `input`, with all it holds, `text`, chosen, as Tab
/// does.
pub fn give_the_keys(input: NodeRef, text: Signal<String>) {
    input.focus();
    let text = text.get_untracked();
    input.set_text(&text, (0, text.len()));
}
