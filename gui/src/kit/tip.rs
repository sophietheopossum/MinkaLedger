//! A box drawn over a panel by the pointer, which a panel places as it
//! goes: the chart's readout (`overview::plot`, ForecastChart.qml:344-362)
//! and the rules' card (`rules`, RulesPanel.qml:776-849). It is
//! `surfaceRaised` with a line of `line` round it and corners of 4, and
//! lets the pointer through to what is under it.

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
