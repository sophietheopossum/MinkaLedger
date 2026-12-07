//! The balance chart (modules/ForecastChart.qml), drawn as vectors from
//! the model's placing of it (`model::chart`), in the room BALANCE leaves
//! it.
//!
//! What it draws, in the QML's order (ForecastChart.qml:234-331): the zero
//! axis across the plot in `line`; the first and the last date under it in
//! `textFaint`; today's vertical line in `line`, with "today" at its top,
//! while today is inside the chart; then each line, its history solid and
//! its projection faded, with a dot where it ends. No figure is written on
//! an axis: the currencies are scaled apart, so a height is no amount, and
//! the amounts are read under the pointer.
//!
//! Under the pointer (ForecastChart.qml:145-196, :309-331, :333-401): the
//! day it is on, held to the days drawn, a dashed line on that day's x with
//! a dot on each line at the balance it held, and the readout: the day and
//! each line's balance on it, in its own currency. The pointer's place is
//! taken in logical pixels, as the QML's `MouseArea` gives it.
//!
//! Its dates, under it and in the readout, are written as the window shows
//! a date (`model::dates`), where the QML wrote them as the core sends
//! them.

use super::Shown;
use crate::model::chart::{Chart, PAD_LEFT, PAD_TOP, Plot, TODAY_BELOW, readout_at, strokes};
use crate::model::dates::dmy;
use crate::model::lines::Line;
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;
use chrono::NaiveDate;

/// How the chart draws (ForecastChart.qml): a line 1.6 wide (:221), its
/// projection in its colour at 0.55 (:133-136, :300), the axes and the
/// crosshair 1 wide (:247, :313), the crosshair dashed 2 on and 3 off
/// (:314), the dot where a line ends 2.5 from its middle (:305) and those on
/// the crosshair 3 (:326), and its words, the two dates and "today", in
/// 10 px monospace (:254).
const STROKE_WIDTH: f32 = 1.6;
pub(super) const FADED: f32 = 0.55;
const AXIS_WIDTH: f32 = 1.0;
const DASHES: [f32; 2] = [2.0, 3.0];
pub(super) const END_DOT: f64 = 2.5;
const MARK_DOT: f64 = 3.0;
const LABEL_SIZE: f32 = 10.0;

/// The readout's box (ForecastChart.qml:344-362): what it holds 6 in from
/// its left and top edges, 10 from its right and 6 from its bottom, its line
/// the first pixel of each; corners of 4; 2 between its lines.
const TIP_LEFT: f32 = 6.0;
const TIP_RIGHT: f32 = 10.0;
const TIP_TOP: f32 = 6.0;
const TIP_BOTTOM: f32 = 6.0;
const TIP_RADIUS: f32 = 4.0;
const TIP_SPACING: f32 = 2.0;
/// A row of the readout (ForecastChart.qml:372-398): a dot 6 across, the
/// line's name in a column 110 wide, its balance, 8 apart.
const TIP_DOT: f32 = 6.0;
const TIP_NAME_W: f32 = 110.0;
const TIP_ROW_SPACING: f32 = 8.0;

/// The chart, filling what it is given, its size kept in `size` once it is
/// laid out, in logical pixels.
pub(super) fn chart(state: AppState, shown: Shown, size: Signal<Option<(f32, f32)>>) -> Div {
    // The pointer's place in it, in logical pixels.
    let pointer = signal(None::<(f64, f64)>);
    let plot = move || size.get().map(plot_of);
    // The day under the pointer: it moves only when the pointer crosses
    // into another day.
    let day = memo(move || {
        let (plot, (x, _)) = (plot()?, pointer.get()?);
        let today = state.today.get();
        shown
            .lines
            .with(|lines| Chart::of(lines, today).date_under(x, plot))
    });
    div()
        .relative()
        .flex_1()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .on_resized(move |width, height| size.set_if_changed(Some((width, height))))
        .on_pointer_move(move |e| {
            let scale = untrack(window_scale).as_f64();
            let (x, y) = (f64::from(e.local.x) / scale, f64::from(e.local.y) / scale);
            pointer.set_if_changed(Some((x, y)));
        })
        .on_hover(move |inside| {
            if !inside {
                pointer.set_if_changed(None);
            }
        })
        .child(dyn_view(move || {
            let plot = plot();
            let today = state.today.get();
            shown.lines.with(|lines| untrack(|| drawn(lines, today, plot)))
        }))
        .child(dyn_view(move || {
            let (plot, day) = (plot(), day.get());
            let today = state.today.get();
            shown
                .lines
                .with(|lines| untrack(|| crosshair(lines, today, plot, day)))
        }))
        .child(readout(state, shown, size, pointer, day))
}

/// The plot of a chart of `width` by `height`.
fn plot_of((width, height): (f32, f32)) -> Plot {
    Plot {
        width: f64::from(width),
        height: f64::from(height),
    }
}

/// The chart's box for vectors: as big as the chart, over it, and blind to
/// the pointer, which the chart takes.
fn canvas(plot: Plot) -> Svg {
    svg()
        .absolute()
        .left(0.0_f32)
        .top(0.0_f32)
        .w(plot.width as f32)
        .h(plot.height as f32)
        .pointer_events_none()
}

/// The chart's words: the two dates and "today", in `textFaint` 10 px
/// monospace (ForecastChart.qml:253-254), `x` and `baseline` placing the
/// part of them `anchor` says.
fn label(said: String, x: f64, baseline: f64, anchor: svg::TextAnchor) -> View {
    svg::text(said)
        .at(x as f32, baseline as f32)
        .anchor(anchor)
        .font_family(MONO_FAMILY)
        .text_size(LABEL_SIZE)
        .fill(color(TEXT_FAINT))
        .into_view()
}

/// A straight line of the chart's own, 1 wide.
fn rule(from: (f64, f64), to: (f64, f64), hex: u32) -> svg::Shape {
    svg::line(from.0, from.1, to.0, to.1)
        .fill_none()
        .stroke(color(hex))
        .stroke_width(AXIS_WIDTH)
}

/// What the chart draws of `lines`, as of `today`, at `plot`: nothing
/// while it has not been laid out, or has no room inside its margins
/// (ForecastChart.qml:237-238).
fn drawn(lines: &[Line], today: NaiveDate, plot: Option<Plot>) -> View {
    let Some(plot) = plot.filter(|plot| plot.w() > 0.0 && plot.h() > 0.0) else {
        return fragment(Vec::<View>::new());
    };
    let chart = Chart::of(lines, today);
    let zero = chart.zero_y(plot);
    let mut drawn = canvas(plot).child(rule((PAD_LEFT, zero), (plot.right(), zero), LINE));
    if let Some((first, last)) = chart.ends() {
        let baseline = plot.date_baseline();
        drawn = drawn
            .child(label(dmy(first), PAD_LEFT, baseline, svg::TextAnchor::Start))
            .child(label(dmy(last), plot.right(), baseline, svg::TextAnchor::End));
    }
    if let Some(x) = chart.today_x(plot) {
        drawn = drawn
            .child(rule((x, PAD_TOP), (x, plot.floor()), LINE))
            .child(label(
                "today".to_owned(),
                x,
                PAD_TOP + TODAY_BELOW,
                svg::TextAnchor::Middle,
            ));
    }
    for (i, line) in lines.iter().enumerate() {
        let Some(hex) = chart.stroke_colour(i) else {
            continue;
        };
        let (past, future) = chart.halves(line);
        for (points, paint) in [
            (past, color(hex)),
            (future, color_alpha(hex, FADED)),
        ] {
            if strokes(&points) {
                drawn = drawn.child(
                    svg::polyline(chart.placed(line, &points, plot))
                        .fill_none()
                        .stroke(paint)
                        .stroke_width(STROKE_WIDTH),
                );
            }
        }
        if let Some((x, y, hex)) = chart.end_dot(i, plot) {
            drawn = drawn.child(svg::circle(x, y, END_DOT).fill(color(hex)));
        }
    }
    drawn.into_view()
}

/// The crosshair on `day`: a line dashed 2 and 3 in `textFaint` down the
/// plot, and a dot on each line that had begun by then
/// (ForecastChart.qml:309-331). Nothing while the pointer is not over a
/// chart with a date drawn.
fn crosshair(lines: &[Line], today: NaiveDate, plot: Option<Plot>, day: Option<NaiveDate>) -> View {
    let (Some(plot), Some(day)) = (plot.filter(|plot| plot.w() > 0.0 && plot.h() > 0.0), day)
    else {
        return fragment(Vec::<View>::new());
    };
    let chart = Chart::of(lines, today);
    let x = chart.x(day, plot);
    canvas(plot)
        .child(rule((x, PAD_TOP), (x, plot.floor()), TEXT_FAINT).dash_array(DASHES))
        .children(
            chart
                .marks(day, plot)
                .into_iter()
                .map(|(x, y, hex)| svg::circle(x, y, MARK_DOT).fill(color(hex))),
        )
        .into_view()
}

/// The readout (ForecastChart.qml:337-401): a box of `surfaceRaised` with
/// a line of `line` around it, 12 past the pointer and kept 4 inside the
/// chart, with the day in `textMuted` 9 px monospace and, under it, a row
/// to each line that had begun: its dot, its name in `text` (10 px), cut
/// with "…" past 110, and its balance and currency in monospace, `red`
/// below zero. It shows while the pointer is over the chart and some line
/// had begun on the day under it, and lets the pointer through to the
/// chart.
fn readout(
    state: AppState,
    shown: Shown,
    size: Signal<Option<(f32, f32)>>,
    pointer: Signal<Option<(f64, f64)>>,
    day: Memo<Option<NaiveDate>>,
) -> Div {
    let rows = memo(move || {
        let day = day.get()?;
        let today = state.today.get();
        let rows = shown
            .lines
            .with(|lines| Chart::of(lines, today).readout(day));
        (!rows.is_empty()).then_some((day, rows))
    });
    // The box's own size, once laid out.
    let own = signal((0.0_f32, 0.0_f32));
    div()
        .absolute()
        .pointer_events_none()
        .flex()
        .flex_col()
        .gap(TIP_SPACING)
        .pl(TIP_LEFT - 1.0)
        .pr(TIP_RIGHT - 1.0)
        .pt(TIP_TOP - 1.0)
        .pb(TIP_BOTTOM - 1.0)
        .bg(color(SURFACE_RAISED))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(TIP_RADIUS)
        .whitespace_nowrap()
        .on_resized(move |width, height| own.set_if_changed((width, height)))
        .dyn_style(move |s| {
            let placed = rows.with(Option::is_some).then(|| {
                let (at, room) = (pointer.get()?, size.get()?);
                let (width, height) = own.get();
                Some(readout_at(
                    at,
                    (f64::from(width), f64::from(height)),
                    (f64::from(room.0), f64::from(room.1)),
                ))
            });
            match placed.flatten() {
                Some((x, y)) => s.left(x as f32).top(y as f32),
                None => s.hidden(),
            }
        })
        .child(dyn_view(move || {
            let Some((day, rows)) = rows.get() else {
                return fragment(Vec::<View>::new());
            };
            let scales = shown.scales.get();
            untrack(|| {
                fragment(
                    std::iter::once(small_tip_date(day).into_view()).chain(rows.iter().map(|row| {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(TIP_ROW_SPACING)
                            .child(
                                div()
                                    .flex_none()
                                    .w(TIP_DOT)
                                    .h(TIP_DOT)
                                    .rounded(TIP_DOT / 2.0)
                                    .bg(color(row.colour)),
                            )
                            .child(
                                ui_text(row.label.clone(), FONT_SIZE - 3.0, TEXT)
                                    .flex_none()
                                    .w(TIP_NAME_W)
                                    .text_ellipsis(),
                            )
                            .child(mono_text(
                                row.figure(&scales),
                                FONT_SIZE - 3.0,
                                row.figure_colour(),
                            ))
                            .into_view()
                    })),
                )
            })
        }))
}

/// The readout's day, in `textMuted` 9 px monospace (`fontSize - 4`,
/// ForecastChart.qml:364-369), as the window shows a date.
fn small_tip_date(day: NaiveDate) -> Text {
    mono_text(dmy(day), FONT_SIZE - 4.0, TEXT_MUTED)
}
