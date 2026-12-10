//! A box drawn over a panel by the pointer, which a panel places as it
//! goes: the chart's readout (`overview::plot`, ForecastChart.qml:344-362),
//! the rules' card (`rules`, RulesPanel.qml:776-849) and the payments' card
//! (`payments`, PaymentsPanel.qml:1180-1240). It is
//! `surfaceRaised` with a line of `line` round it and corners of 4, and
//! lets the pointer through to what is under it.
//!
//! The two cards are placed alike ([`card`], [`card_at`]): hung from a
//! point, the pointer or a row's corner, inside their panel, and over that
//! point where there is no room under it (RulesPanel.qml:780-783,
//! PaymentsPanel.qml:1186-1187).

use crate::theme::{LINE, SURFACE_RAISED, color};
use anti_webui::prelude::*;

/// Its line, which what it holds is measured from, and its corners.
pub const EDGE: f32 = 1.0;
const RADIUS: f32 = 4.0;

/// The box, its lines `gap` apart, which keeps its own size in `own` once
/// it is laid out, for its panel to place it by.
pub fn tip_box(gap: f32, own: Signal<(f32, f32)>) -> Div {
    div()
        .absolute()
        .pointer_events_none()
        .flex()
        .flex_col()
        .gap(gap)
        .bg(color(SURFACE_RAISED))
        .border(EDGE)
        .border_color(color(LINE))
        .rounded(RADIUS)
        .on_resized(move |width, height| own.set_if_changed((width, height)))
}

/// How far a card keeps inside its panel (RulesPanel.qml:780-783,
/// PaymentsPanel.qml:1186-1187).
pub const INSET: f64 = 4.0;
/// Round a card's lines, its edge included, and between them
/// (RulesPanel.qml:791-793, PaymentsPanel.qml:1189-1190, :1199-1200).
const SIDE: f32 = 8.0;
const TOP: f32 = 6.0;
const GAP: f32 = 2.0;
/// The edge of the panel a card is placed in.
const PANEL_EDGE: f32 = 1.0;

/// How a card hangs from the point it is about: `right` of it and `down`
/// from it; where that would take it within [`INSET`] of its panel's foot,
/// `up` from there instead, less its own height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hang {
    pub right: f64,
    pub down: f64,
    pub up: f64,
}

/// Where the corner of a card of `size` goes in a panel of `room`, hung
/// `hang` from `at`, all from the panel's corner: [`INSET`] inside the
/// panel's right and left, and over `at` when under it would come within
/// [`INSET`] of the panel's foot, and then [`INSET`] inside its top.
pub fn card_at(at: (f64, f64), hang: Hang, size: (f64, f64), room: (f64, f64)) -> (f64, f64) {
    let (x, y) = (at.0 + hang.right, at.1 + hang.down);
    let left = x.min(room.0 - size.0 - INSET).max(INSET);
    let top = if y + size.1 > room.1 - INSET {
        (y - size.1 - hang.up).max(INSET)
    } else {
        y
    };
    (left, top)
}

/// A card in a panel whose box is `relative` with an edge of 1: a
/// [`tip_box`] 8 and 6 round its lines, which are 2 apart, hung `hang` from
/// where `at` says, in logical pixels from the panel's corner, inside
/// `room`, the panel's size once laid out ([`card_at`]), and no wider than
/// the panel less [`INSET`] each side; hidden while `at` says nothing.
pub fn card(
    at: impl Fn() -> Option<(f64, f64)> + 'static,
    hang: Hang,
    room: impl Fn() -> (f32, f32) + 'static,
) -> Div {
    // The card's own size, once laid out.
    let own = signal((0.0_f32, 0.0_f32));
    let inset = INSET as f32;
    tip_box(GAP, own)
        .left(inset - PANEL_EDGE)
        .px(SIDE - EDGE)
        .py(TOP - EDGE)
        .dyn_style(move |s| {
            let Some(at) = at() else {
                return s.hidden();
            };
            let (room, size) = (room(), own.get());
            let (x, y) = card_at(
                at,
                hang,
                (f64::from(size.0), f64::from(size.1)),
                (f64::from(room.0), f64::from(room.1)),
            );
            // `left` and `top` are from inside the panel's edge; the card
            // is placed across by moving it, so that where it is does not
            // change how wide it is laid out.
            s.max_w((room.0 - 2.0 * inset).max(0.0))
                .top(y as f32 - PANEL_EDGE)
                .translate_x(x as f32 - inset)
        })
}
