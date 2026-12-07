//! Where the keys are, for a form: whether an input has them, whether
//! anything inside a box has them, giving them to an input as Tab does,
//! and giving them back to the window when a button that is turned off
//! loses them to nothing. The payment form, the new account form and the
//! occurrence editor each give the keys back to the window's box
//! (`AppState::keys`) when they close with the keys inside them, so that
//! what is typed next never goes to a field that is hidden.

use anti_webui::core::tree::with_doc;
use anti_webui::prelude::*;

/// Whether the input `input` has the keys.
pub fn has_the_keys(input: NodeRef) -> bool {
    let id = untrack(|| input.get());
    with_doc(|d| id.is_some() && d.state.focused == id)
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
        if !on && with_doc(|d| d.state.focused.is_none()) {
            keys.focus();
        }
    }
}

/// Gives the keys to `input`, with all it holds, `text`, chosen, as Tab
/// does.
pub fn give_the_keys(input: NodeRef, text: Signal<String>) {
    input.focus();
    let text = text.get_untracked();
    input.set_text(&text, (0, text.len()));
}
