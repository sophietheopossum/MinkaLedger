//! The thread a payment is in (modules/PaymentsPanel.qml:446-464,
//! :958-1166), opened by its row's ⛓ in the pane beside the list: every
//! payment linked to it, however far, by date, where the money they moved
//! ended up, and the links between them, each of which can be taken away.
//! What it makes of `link.chain`'s answer is `model`'s.
//!
//! The core is asked as the pane opens on a payment (`follow`, :446-453),
//! and again whenever the book is written to while it shows (:104,
//! :115-119), but while "Link N" is sending its links, once after the last,
//! and while a look at the book is checking the payment followed, once it
//! has found it the same (`payments::look`).
//! Until the first answer the title is THREAD, and the pane holds nothing
//! else; an answer to an older question is dropped. A payment with nothing
//! linked to it says how to link it (:994-1003). WHERE IT ENDED UP lists
//! what the thread left on each account that is not zero, red below zero
//! and `okGreen` above (:1005-1065). Each link's "unlink" sends
//! `link.delete` (:455-464, :1136-1163), and the thread and the list are
//! asked for again by the write itself.
//!
//! What differs from the QML, each a default told to Sophie (10/12/2026),
//! or for the reason given:
//! - "unlink" is the kit's button pressed twice, "unlink" then "unlink?",
//!   tonal and `red` while armed, one link armed at a time, where the QML
//!   unlinked at the first click on words that turned `red` under the
//!   pointer (:1149-1161); it is disarmed when the pane changes;
//! - the root's mark is md3e's radio symbols, ◉ and ○ drawn from the
//!   symbols font, where the QML wrote the two characters (:1084);
//! - the dates are d/M/yyyy, where the QML showed ISO (:1090);
//! - a refusal is said on the panel's status line, as the QML's note
//!   (:451), and an answer that does not read above the list; either takes
//!   the thread shown away, as the QML's refusal did (:450);
//! - the thread asks again when the tab shows from another, if the book
//!   was written to meanwhile, where the QML asked only while it showed
//!   (:104); another payment's thread starts from THREAD and nothing else,
//!   where the QML kept the last one's until the answer came (:446-452);
//! - the pane scrolls when it is too short for what it holds, where the
//!   QML's cut it off at the panel's foot (:968-971).
//!
//! The core's `truncated`, set when a thread has more than its 200
//! payments, is not shown, as it was not in the QML.

pub mod model;
#[cfg(test)]
mod tests;

use super::model::{Known, Pane, money, route};
use super::pane::head;
use super::write_own;
use crate::kit::arm::{Arming, arming_button};
use crate::kit::messages::Said;
use crate::kit::rows::shown_while;
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{self, Chain, Edge, Member, Residual, Unreadable};
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::sized_icon;
use anti_webui_md3e::icons;
use model::*;
use serde_json::json;

/// Between the pane's lines (:971), between the parts of a line (:1081,
/// :1141), between the lines of the box of what the thread left (:1023),
/// and how far in from its edge they are (:1022), and its corners (:1013).
const LINES_GAP: f32 = 4.0;
const PARTS_GAP: f32 = 6.0;
const LEFT_GAP: f32 = 1.0;
const LEFT_INSIDE: f32 = 5.0;
const LEFT_RADIUS: f32 = 4.0;
/// How wide what the thread left on an account is (:1038), a payment's
/// mark, its date and what it moved (:1083, :1089, :1119).
const LEFT_W: f32 = 78.0;
const MARK_W: f32 = 12.0;
const MEMBER_DATE_W: f32 = 66.0;
const MONEY_W: f32 = 62.0;

/// What the thread pane holds (`Payments::thread`), which the window keeps
/// while it is open. Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Thread {
    /// What `link.chain` last answered (`chain`, :48), for the payment its
    /// `root` names.
    pub chain: Signal<Option<Chain>>,
    /// The payment the core was last asked for, and the book's revision
    /// then.
    asked: Signal<Option<(i64, u64)>>,
    /// Bumped by every question: an answer to an older one is dropped.
    question: Signal<u64>,
    /// The link whose "unlink" is armed, as (from, to).
    pub armed: Signal<Option<(i64, i64)>>,
    /// An answer that came and does not read.
    pub fault: Signal<Option<Unreadable>>,
    /// The payment followed, as the list had it when the pane opened on
    /// it, which a look at the book compares (`payments::look`).
    pub was: Signal<Option<Known>>,
}

impl Thread {
    /// Nothing followed. Made with the register, in the window's root.
    pub fn new() -> Thread {
        Thread {
            chain: signal(None),
            asked: signal(None),
            question: signal(0),
            armed: signal(None),
            fault: signal(None),
            was: signal(None),
        }
    }

    /// The thread payment `id` is in, once the core has said. Tracked.
    pub fn of(self, id: i64) -> Option<Chain> {
        self.chain
            .with(|chain| chain.as_ref().filter(|chain| chain.root == id).cloned())
    }
}

/// The thread follows the pane and the book: it is asked for as the pane
/// opens on a payment's thread, and again when the register has followed
/// the book to a newer revision while the tab shows, once "Link N" has
/// sent its last link, and once a look at the book has found the payment
/// the same. "unlink" is disarmed whenever the pane changes. Call it once,
/// as the register is built.
pub fn follow(state: AppState) {
    let p = state.payments;
    let t = p.thread;
    effect_with(move |before: Option<Option<Pane>>| {
        let pane = p.pane.get();
        let shown = state.panel.get() == Panel::Payments;
        let revision = p.followed.get();
        let held = p.linking.get() || p.checking.get();
        untrack(|| {
            if before.is_some_and(|before| before != pane) {
                t.armed.set(None);
            }
            if let (Some(Pane::Thread(id)), true, false) = (pane, shown, held)
                && t.asked.get() != Some((id, revision))
            {
                ask(state, id, revision);
            }
        });
        pane
    });
}

/// Asks the core for the thread payment `id` is in, at the book's
/// `revision` as the register last followed it. Another payment's thread
/// than the one shown is dropped first, so its title is THREAD until the
/// core answers.
fn ask(state: AppState, id: i64, revision: u64) {
    let p = state.payments;
    let t = p.thread;
    let question = t.question.get_untracked() + 1;
    batch(|| {
        t.question.set(question);
        t.asked.set(Some((id, revision)));
        if t.chain.with_untracked(|chain| chain.as_ref().is_some_and(|chain| chain.root != id)) {
            t.chain.set(None);
            t.fault.set(None);
        }
    });
    state.request(reply::CHAIN, json!({ "txn_id": id }), move |answer| {
        if t.question.get_untracked() != question {
            return;
        }
        batch(|| match answer.map(|answer| reply::chain(&answer)) {
            Ok(Ok(chain)) => {
                t.fault.set(None);
                t.chain.set(Some(chain));
            }
            Ok(Err(why)) => {
                t.chain.set(None);
                t.fault.set(Some(why));
            }
            Err(refused) => {
                t.chain.set(None);
                p.said.set(Some(Said::error(refused.to_string())));
            }
        });
    });
}

/// Takes the link from payment `from` to payment `to` away: one write,
/// while none is in flight, the register's own or another tab's (`unlink`,
/// :455-464; `payments::write_own`, `Payments::held`), and not while a
/// look at the book is checking the payment followed. The thread and the
/// list are asked for again by the write itself. A refusal, or the core
/// stopping first, is said on the panel's status line.
pub fn unlink(state: AppState, (from, to): (i64, i64)) {
    let p = state.payments;
    if untrack(|| p.held()) {
        return;
    }
    write_own(
        state,
        UNLINK_METHOD,
        json!({ "from_txn": from, "to_txn": to }),
        |_| {},
    );
}

/// The thread payment `id` is in, in the pane (:958-1166): its head, then
/// what it says of a payment with nothing linked, where the money ended
/// up, the payments by date, and the links. Built as the pane opens on it.
pub fn view(state: AppState, id: i64) -> Div {
    let t = state.payments.thread;
    let chain = memo(move || t.of(id));
    let scales = state.scales();
    div()
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(LINES_GAP)
        .child(head(state, move || chain.with(|chain| title(chain.as_ref()))))
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(LINES_GAP)
                .child(
                    div()
                        .flex_none()
                        .dyn_style(shown_while(move || {
                            chain.with(|chain| chain.as_ref().is_some_and(|c| c.nodes.len() == 1))
                        }))
                        .child(ui_text(NOTHING_LINKED, FONT_SIZE - 3.0, TEXT_FAINT)),
                )
                .child(dyn_view(move || {
                    let (chain, scales) = (chain.get(), scales.get());
                    untrack(|| match chain {
                        Some(chain) => thread(state, &chain, &scales),
                        None => div(),
                    })
                })),
        )
}

/// What the core answered of a thread: where the money ended up, the
/// payments, and the links.
fn thread(state: AppState, chain: &Chain, scales: &Scales) -> Div {
    let shown = div().flex_none().flex().flex_col().gap(LINES_GAP);
    let shown = if chain.residual.is_empty() {
        shown
    } else {
        shown.child(ended_up(&chain.residual, scales))
    };
    let shown = shown.children(
        in_order(chain)
            .into_iter()
            .map(|member| payment(member, scales)),
    );
    if chain.edges.is_empty() {
        return shown;
    }
    shown
        .child(ui_text(LINKS, FONT_SIZE - 4.0, TEXT_MUTED))
        .children(chain.edges.iter().map(|edge| link(state, edge)))
}

/// WHERE IT ENDED UP: what the thread left on each account, where it is
/// not zero, in a raised box (:1005-1065).
fn ended_up(left: &[Residual], scales: &Scales) -> Div {
    let lines = left.iter().map(|residual| {
        let hex = if residual.amount_minor < 0 {
            RED
        } else {
            OK_GREEN
        };
        let (amount, account) = left_on(residual, scales);
        div()
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .gap(PARTS_GAP)
            .whitespace_nowrap()
            .child(
                div()
                    .flex_none()
                    .min_w(LEFT_W)
                    .flex()
                    .flex_row()
                    .justify_end()
                    .child(mono_text(amount, FONT_SIZE - 3.0, hex)),
            )
            .child(
                ui_text(account, FONT_SIZE - 3.0, TEXT)
                    .min_w(0.0_f32)
                    .text_ellipsis(),
            )
    });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(LEFT_GAP)
        .p(LEFT_INSIDE - 1.0)
        .bg(color(SURFACE_RAISED))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(LEFT_RADIUS)
        .child(ui_text(ENDED_UP, FONT_SIZE - 4.0, TEXT_MUTED))
        .children(lines)
        .child(ui_text(THROUGH, FONT_SIZE - 5.0, TEXT_FAINT))
}

/// A payment of the thread (:1076-1126): the followed one's mark ◉ in
/// `purple`, which only informs, and ○ for the rest; its date; its words
/// over where the money went; and what it moved.
fn payment(member: &Member, scales: &Scales) -> Div {
    let txn = &member.txn;
    let (mark, mark_hex, words_hex) = if member.is_root {
        (icons::RADIO_BUTTON_CHECKED, PURPLE, TEXT)
    } else {
        (icons::RADIO_BUTTON_UNCHECKED, TEXT_FAINT, TEXT_MUTED)
    };
    let moved = money(&txn.postings, scales);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(PARTS_GAP)
        .whitespace_nowrap()
        .child(
            div()
                .flex_none()
                .w(MARK_W)
                .child(sized_icon(mark, FONT_SIZE - 2.0).text_color(color(mark_hex))),
        )
        .child(
            div()
                .flex_none()
                .w(MEMBER_DATE_W)
                .child(mono_text(dmy(txn.occurred_on), FONT_SIZE - 4.0, TEXT_FAINT)),
        )
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .child(
                    ui_text(txn.description.clone(), FONT_SIZE - 3.0, words_hex)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                )
                .child(
                    ui_text(route(&txn.postings), FONT_SIZE - 5.0, TEXT_FAINT)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                ),
        )
        .child(
            div()
                .flex_none()
                .min_w(MONEY_W)
                .flex()
                .flex_row()
                .justify_end()
                .child(mono_text(moved, FONT_SIZE - 4.0, TEXT_FAINT)),
        )
}

/// A link of the thread (:1136-1163): "#3 → #5" and its note, and the
/// button that takes it away, pressed twice, off while a write is in
/// flight or a look at the book is checking the payment followed.
fn link(state: AppState, edge: &Edge) -> Div {
    let p = state.payments;
    let t = p.thread;
    let pair = (edge.from, edge.to);
    let armed = Binding::new(
        move || t.armed.get() == Some(pair),
        move |on: bool| {
            if on {
                t.armed.set(Some(pair));
            } else if t.armed.get_untracked() == Some(pair) {
                t.armed.set(None);
            }
        },
    );
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(PARTS_GAP)
        .whitespace_nowrap()
        .child(
            mono_text(edge_words(edge), FONT_SIZE - 4.0, TEXT_FAINT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(
            div().flex_none().child(arming_button(
                Arming::new(UNLINK, UNLINK_ARMED).disabled_when(move || p.held()),
                armed,
                move || unlink(state, pair),
            )),
        )
}
