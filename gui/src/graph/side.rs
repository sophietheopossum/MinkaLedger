//! The side box (GraphPanel.qml:1134-1323): what is chosen, beside the
//! picture, 260 wide, while something is.
//!
//! A circle: its account and what it is, the payments through it, each
//! with the way it went, its day, words, amount and route, and for a visit
//! the links that hold it together, each with "unlink", the kit's button
//! pressed twice, where the QML's unlinked at one click (:1243-1268); a
//! visit no link holds says how one is made. An arrow: its payment, as the
//! payments register shows one, its words, its day, its amount in
//! monospace, its route and how many links it has, and how to make it
//! part of a chain.
//!
//! As the payments register's pane is, the box is `ground` with a line of
//! `line` round it, and its title is `textMuted`, as a panel's heading is,
//! where the QML's line and title were `purple` (:1135, :1159). The way a
//! payment went is md3e's arrow, `redDim` out of the circle and `okGreen`
//! into it, as the payments' card says what a payment moved, where the
//! QML's was a glyph and its out `warnAmber` (:1201-1206), which is now
//! what is wrong. An arrow's day, amount, route and links are each a line
//! of their own, the amount in `text`, for it is what moved and never
//! below zero, and the links in `purple` with md3e's link, as the payments
//! register shows a payment, where the QML had the four in one block of
//! `textMuted` (:1300-1313).

use super::model::{
    EACH_END, Through, amount, holding, link_words, links_words, node_line, one_visit, route,
    through,
};
use super::picture::Picture;
use super::tab::{SIDE_W, unlink};
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons;
use crate::kit::rows::shown_while;
use crate::kit::register::boxed;
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::payments::model::CLOSE;
use crate::payments::thread::model::{UNLINK, UNLINK_ARMED};
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;
use anti_webui_md3e::components as md3e;
use anti_webui_md3e::icons;
use chrono::NaiveDate;

/// How far in from its edge what it holds is (:1138), between its lines
/// (:1146) and between the parts of a line (:1150).
const INSIDE: f32 = 8.0;
const LINES_GAP: f32 = 4.0;
const PARTS_GAP: f32 = 6.0;
/// How far a payment's second line is in from its first (:1228).
const INDENT: f32 = 16.0;

/// The words over a circle's payments (:1188) and its links (:1238).
pub const PAYMENTS: &str = "PAYMENTS";
pub const LINKS_THROUGH: &str = "LINKS THROUGH THIS VISIT";

/// What the side box describes.
#[derive(Clone, Debug, PartialEq)]
pub enum Described {
    Node {
        title: String,
        line: String,
        through: Vec<Through>,
        /// The links holding a visit together: its two payments and how
        /// it reads.
        links: Vec<((i64, i64), String)>,
        /// What a visit no link holds says.
        alone: Option<String>,
    },
    Arrow {
        title: String,
        description: String,
        on: NaiveDate,
        amount: String,
        route: String,
        links: i64,
    },
}

/// What is chosen in `picture`, as the side box says it (:1152-1320).
pub fn described(picture: &Picture, scales: &Scales) -> Option<Described> {
    let drawn = picture.drawn();
    if let Some(i) = picture.chosen_node() {
        let node = &drawn.nodes[i];
        let links: Vec<((i64, i64), String)> = holding(drawn, i)
            .into_iter()
            .map(|link| ((link.from_txn, link.to_txn), link_words(link)))
            .collect();
        let alone = (!node.shared && links.is_empty()).then(|| one_visit(node));
        return Some(Described::Node {
            title: node.account.to_uppercase(),
            line: node_line(node),
            through: through(drawn, i, scales),
            links,
            alone,
        });
    }
    let k = picture.chosen_arrow()?;
    let arrow = &drawn.arrows[k];
    Some(Described::Arrow {
        title: format!("PAYMENT #{}", arrow.txn_id()),
        description: arrow.raw.description.clone(),
        on: arrow.raw.occurred_on,
        amount: amount(arrow, scales),
        route: route(drawn, arrow),
        links: arrow.raw.links,
    })
}

/// The box, while something is chosen.
pub fn side(state: AppState) -> Div {
    let t = state.graph;
    let scales = state.scales();
    let key = memo(move || {
        t.picture
            .with(|p| (p.generation(), p.chosen_node(), p.chosen_arrow()))
    });
    let shown = memo(move || {
        key.with(|_| ());
        let scales = scales.get();
        untrack(|| t.picture.with(|p| described(p, &scales)))
    });
    let open = Binding::new(
        move || shown.with(Option::is_some),
        move |on: bool| {
            if !on {
                t.picture.update(Picture::close_side);
            }
        },
    );
    let title = move || {
        shown.with(|d| match d {
            Some(Described::Node { title, .. } | Described::Arrow { title, .. }) => title.clone(),
            None => String::new(),
        })
    };
    boxed()
        .flex_none()
        .w(SIDE_W)
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(LINES_GAP)
        .p(INSIDE - 1.0)
        .dyn_style(shown_while(move || shown.with(Option::is_some)))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(PARTS_GAP)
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
                        .child(buttons::close_toggle(state.keys, CLOSE, open, || false)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(LINES_GAP)
                .child(dyn_view(move || {
                    let described = shown.get();
                    untrack(|| match described {
                        Some(described) => what(state, described),
                        None => div(),
                    })
                })),
        )
}

/// What is under the box's head.
fn what(state: AppState, described: Described) -> Div {
    let lines = div().flex_none().flex().flex_col().gap(LINES_GAP);
    match described {
        Described::Node {
            line,
            through,
            links,
            alone,
            ..
        } => {
            let mut lines = lines.child(ui_text(line, FONT_SIZE - 3.0, TEXT_MUTED));
            if !through.is_empty() {
                lines = lines.child(ui_text(PAYMENTS, FONT_SIZE - 4.0, TEXT_MUTED));
                for payment in through {
                    lines = lines.child(payment_row(payment));
                }
            }
            if !links.is_empty() {
                lines = lines.child(ui_text(LINKS_THROUGH, FONT_SIZE - 4.0, TEXT_MUTED));
                for (pair, words) in links {
                    lines = lines.child(link_row(state, pair, words));
                }
            }
            if let Some(alone) = alone {
                lines = lines.child(ui_text(alone, FONT_SIZE - 4.0, TEXT_FAINT));
            }
            lines
        }
        Described::Arrow {
            description,
            on,
            amount,
            route,
            links,
            ..
        } => {
            let mut lines = lines
                .child(ui_text(description, FONT_SIZE - 2.0, TEXT))
                .child(mono_text(dmy(on), FONT_SIZE - 4.0, TEXT_FAINT))
                .child(mono_text(amount, FONT_SIZE - 2.0, TEXT))
                .child(ui_text(route, FONT_SIZE - 4.0, TEXT_FAINT));
            if links > 0 {
                lines = lines.child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(PARTS_GAP)
                        .text_color(color(PURPLE))
                        .child(md3e::sized_icon(icons::INSERT_LINK, FONT_SIZE - 2.0))
                        .child(mono_text(links_words(links), FONT_SIZE - 4.0, PURPLE)),
                );
            }
            lines.child(ui_text(EACH_END, FONT_SIZE - 4.0, TEXT_FAINT))
        }
    }
}

/// A payment through a circle (:1189-1234): the way it went, its day, its
/// words; under them its amount and its route, in `textFaint`.
fn payment_row(payment: Through) -> Div {
    let leaves = payment.leaves;
    let way = if leaves { RED_DIM } else { OK_GREEN };
    let symbol = if leaves {
        icons::NORTH_EAST
    } else {
        icons::SOUTH_EAST
    };
    div()
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(PARTS_GAP)
                .whitespace_nowrap()
                .child(
                    md3e::sized_icon(symbol, FONT_SIZE - 3.0)
                        .text_color(color(way))
                        .access(move |a| a.label(if leaves { "out" } else { "in" })),
                )
                .child(mono_text(dmy(payment.occurred_on), FONT_SIZE - 4.0, TEXT_FAINT).flex_none())
                .child(
                    ui_text(payment.description, FONT_SIZE - 3.0, TEXT)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                ),
        )
        .child(
            div()
                .flex_none()
                .pl(INDENT)
                .whitespace_nowrap()
                .child(
                    mono_text(
                        format!("{}   {}", payment.amount, payment.route),
                        FONT_SIZE - 5.0,
                        TEXT_FAINT,
                    )
                    .text_ellipsis(),
                ),
        )
}

/// A link holding a visit together (:1243-1268): its two payments and its
/// note, and "unlink", pressed twice, off while a write is in flight, the
/// tab's or another's.
fn link_row(state: AppState, pair: (i64, i64), words: String) -> Div {
    let t = state.graph;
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
            mono_text(words, FONT_SIZE - 4.0, TEXT_FAINT)
                .flex_1()
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(div().flex_none().child(arming_button(
            Arming::new(UNLINK, UNLINK_ARMED).disabled_when(move || t.held()),
            armed,
            move || unlink(state, pair),
        )))
}
