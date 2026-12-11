//! The pane beside the payments list (modules/PaymentsPanel.qml:748-1166):
//! the editor, which ✎ opens (:748-956), or the thread a payment is in,
//! which ⛓ opens (:958-1166), one at a time, on the payment
//! `Payments::pane` names. It takes 44 in a hundred of the panel's width,
//! the list the rest (:590, :753), 10 apart (:586).
//!
//! Each has a head of its title and the close icon, which gives the list
//! the whole width again ([`head`]); what is under it is the editor's
//! (`editor`) or the thread's (`thread`).
//!
//! The pane's box is the list's (`kit::register::boxed`), `ground` with a
//! line of `line` round it, where the QML's line was `purple` (:758,
//! :966), and its title `textMuted`, as a panel's heading is, where the
//! QML's was `purple` (:772, :982).

use super::model::{CLOSE, Pane};
use super::{PANE_SHARE, close_pane, editor, thread};
use crate::kit::buttons;
use crate::kit::register::boxed;
use crate::kit::rows::shown_while;
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;

/// How far in from its edge what it holds is (:763), and between its
/// lines (:764) and the parts of its head (:768).
const INSIDE: f32 = 8.0;
const LINES_GAP: f32 = 6.0;
const HEAD_GAP: f32 = 6.0;

/// The editor's title, for payment `id` (:771).
pub fn edit_title(id: i64) -> String {
    format!("EDIT PAYMENT #{id}")
}

/// The pane, while one is open: built again as another opens, or the same
/// for another payment.
pub fn pane(state: AppState) -> Div {
    let p = state.payments;
    let open = memo(move || p.pane.get());
    boxed()
        .node_ref(p.inputs.pane)
        .flex_grow(PANE_SHARE)
        .flex_shrink(1.0_f32)
        .flex_basis(0.0_f32)
        .min_w(0.0_f32)
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(LINES_GAP)
        .p(INSIDE - 1.0)
        .dyn_style(shown_while(move || open.with(Option::is_some)))
        .child(dyn_view(move || {
            let open = open.get();
            untrack(|| match open {
                Some(Pane::Edit(id)) => editor::view(state, id),
                Some(Pane::Thread(id)) => thread::view(state, id),
                None => div(),
            })
        }))
}

/// A pane's head (:766-782, :973-992): its title, as `title` gives it,
/// and at its right the close icon, which is on while the pane is open,
/// and closes it, not while a write is in flight.
pub fn head(state: AppState, title: impl IntoTextSource) -> Div {
    let p = state.payments;
    let open = Binding::new(move || p.pane.with(Option::is_some), move |on: bool| {
        if !on {
            close_pane(state);
        }
    });
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(
            section_label(title)
                .flex_1()
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(
            div()
                .flex_none()
                .child(buttons::close_toggle(state.keys, CLOSE, open, move || {
                    p.saving.get()
                })),
        )
}
