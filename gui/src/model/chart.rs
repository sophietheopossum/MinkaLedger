//! How the balance chart places, colours and reads its lines
//! (modules/ForecastChart.qml): where a date and a balance are drawn,
//! where today is, which colour a line is, and what the readout says at
//! the pointer.
//!
//! Each scale group, a currency and a kind of account, is divided by its
//! own peak, so the highest point of every group draws at the same height
//! and a line is read for its shape (ForecastChart.qml:14-23). Dividing by
//! a peak above zero keeps zero at zero, so zero is one horizontal axis for
//! every group; with nothing drawn below zero the axis is the plot's floor
//! and none of the height is spent below it (ForecastChart.qml:25-28).
//! Today is the vertical axis: history to its left, projection to its
//! right. The x axis is time: a point sits at its date's distance along the
//! window (ForecastChart.qml:30-37).
//!
//! Balances stay whole numbers here, and so do a group's extremes and its
//! scale. A float enters where a balance becomes a height, as a fraction
//! of its group's scale ([`unit`]); the QML divided the same two numbers.

use super::Scales;
use super::lines::{Line, chart_currency};
use super::reply::Point;
use crate::theme::{RED, SERIES_PALETTE, TEXT, TEXT_FAINT};
use chrono::{Duration, NaiveDate};
use minka_ledger::money::Minor;
use std::collections::{BTreeMap, BTreeSet};

/// The margins around the plot, in pixels (ForecastChart.qml:48-51). The
/// two dates are written in the bottom one.
pub const PAD_LEFT: f64 = 10.0;
pub const PAD_RIGHT: f64 = 10.0;
pub const PAD_BOTTOM: f64 = 20.0;
pub const PAD_TOP: f64 = 10.0;

/// How far the scale reaches, so the tallest peak does not touch the top
/// (`unitTop`, ForecastChart.qml:101-102).
pub const UNIT_TOP: f64 = 1.06;

/// The two dates' baseline is this far above the chart's bottom
/// (ForecastChart.qml:258, :260), and "today"'s this far under the plot's
/// top (:274).
pub const DATE_ABOVE: f64 = 6.0;
pub const TODAY_BELOW: f64 = 9.0;

/// The chart's size, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    pub width: f64,
    pub height: f64,
}

impl Plot {
    /// The width inside the margins (`plotW`, ForecastChart.qml:53).
    pub fn w(self) -> f64 {
        self.width - PAD_LEFT - PAD_RIGHT
    }

    /// The height inside the margins (`plotH`, ForecastChart.qml:54).
    pub fn h(self) -> f64 {
        self.height - PAD_TOP - PAD_BOTTOM
    }

    /// The plot's floor: where zero is drawn when nothing is below it.
    pub fn floor(self) -> f64 {
        PAD_TOP + self.h()
    }

    /// The plot's right end, where the zero axis stops and the last date
    /// ends (`right`, ForecastChart.qml:241).
    pub fn right(self) -> f64 {
        PAD_LEFT + self.w()
    }

    /// The baseline the two dates are written on (ForecastChart.qml:258,
    /// :260).
    pub fn date_baseline(self) -> f64 {
        self.height - DATE_ABOVE
    }
}

/// A balance as it is drawn (`plotValue`, ForecastChart.qml:124-126): a
/// liability's turned over, so paying a debt off lowers its line. The
/// readouts keep the signed balance. In i128, where turning over i64's
/// lowest does not overflow.
pub fn plot_value(line: &Line, balance: Minor) -> i128 {
    let value = i128::from(balance);
    if line.kind == "liability" {
        -value
    } else {
        value
    }
}

/// The one place an amount becomes a float: a value drawn, as a fraction
/// of its group's scale (ForecastChart.qml:98, :128). Up to here both are
/// exact; the QML divided the same two numbers in doubles, as this does.
fn unit(value: i128, scale: i128) -> f64 {
    value as f64 / scale as f64
}

/// A date's distance along a window of `span` days, `days` from its start.
fn fraction(days: i64, span: i64) -> f64 {
    days as f64 / span as f64
}

/// One scale group's extremes, as drawn, and the value that reaches the
/// top (ForecastChart.qml:73-91).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    /// What draws at full height: the group's peak. A group never above
    /// zero has no peak to line up, so its deepest point's size is its
    /// scale and it hangs the full height below the axis; a group at zero
    /// throughout has 1. Never zero, so nothing divides by zero.
    pub scale: i128,
    pub lo: i128,
    pub hi: i128,
}

/// The scale group of a line: its currency, or the chart's for a line that
/// has none, and its kind (`_groupOf`, ForecastChart.qml:104-106).
fn group_of<'a>(line: &'a Line, fallback: &'a str) -> (&'a str, &'a str) {
    let currency = if line.currency.is_empty() {
        fallback
    } else {
        line.currency.as_str()
    };
    (currency, line.kind.as_str())
}

/// The balance a line held on `day` (`balanceOn`, ForecastChart.qml:166-178):
/// its last point on or before it, carried forward, since a balance is a
/// step and reading the slope would invent a figure the account never
/// held. None before its first point, so a line that had not started reads
/// as absent and not as zero.
pub fn balance_on(line: &Line, day: NaiveDate) -> Option<Minor> {
    let mut held = None;
    for point in &line.points {
        if point.on > day {
            break;
        }
        held = Some(point.balance_minor);
    }
    held
}

/// Whether points make a stroke: a lone point is not a line, and draws
/// nothing (ForecastChart.qml:215-219).
pub fn strokes(points: &[Point]) -> bool {
    points.len() >= 2
}

/// A row of the readout at the pointer (ForecastChart.qml:190-193, drawn
/// :370-398): a line's name, its currency, the balance it held on the day
/// under the pointer, and its colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadoutRow {
    pub label: String,
    pub currency: String,
    pub minor: Minor,
    pub colour: u32,
}

impl ReadoutRow {
    /// The balance and its currency (ForecastChart.qml:392-393).
    pub fn figure(&self, scales: &Scales) -> String {
        scales.format_with(self.minor, &self.currency)
    }

    /// Red below zero (ForecastChart.qml:394).
    pub fn figure_colour(&self) -> u32 {
        if self.minor < 0 { RED } else { TEXT }
    }
}

/// The balance chart over its lines, as of today: the QML's ForecastChart
/// with `lines`, `currency` and `todayIso` set as shell.qml:849-855 sets
/// them.
#[derive(Clone, Debug)]
pub struct Chart<'a> {
    lines: &'a [Line],
    /// The currency of a line that has none (`currency`,
    /// ForecastChart.qml:45-46): the first line's (shell.qml:391).
    fallback: &'a str,
    today: NaiveDate,
    /// Every date a line has a point on, ascending, each once
    /// (ForecastChart.qml:56-63).
    dates: Vec<NaiveDate>,
    scales: BTreeMap<(&'a str, &'a str), Scale>,
    /// How far below zero the deepest group reaches, in scaled units: 0
    /// when nothing drawn is below zero (ForecastChart.qml:93-100).
    unit_lo: f64,
}

impl<'a> Chart<'a> {
    pub fn of(lines: &'a [Line], today: NaiveDate) -> Chart<'a> {
        let fallback = chart_currency(lines);
        let dates: BTreeSet<NaiveDate> = lines
            .iter()
            .flat_map(|line| line.points.iter().map(|point| point.on))
            .collect();
        let mut extremes: BTreeMap<(&str, &str), (i128, i128)> = BTreeMap::new();
        for line in lines {
            for point in &line.points {
                let value = plot_value(line, point.balance_minor);
                extremes
                    .entry(group_of(line, fallback))
                    .and_modify(|(lo, hi)| {
                        *lo = (*lo).min(value);
                        *hi = (*hi).max(value);
                    })
                    .or_insert((value, value));
            }
        }
        let scales: BTreeMap<(&str, &str), Scale> = extremes
            .into_iter()
            .map(|(group, (lo, hi))| {
                let scale = if hi > 0 { hi } else { lo.abs().max(1) };
                (group, Scale { scale, lo, hi })
            })
            .collect();
        let unit_lo = scales
            .values()
            .map(|s| unit(s.lo, s.scale))
            .fold(0.0, f64::min);
        Chart {
            lines,
            fallback,
            today,
            dates: dates.into_iter().collect(),
            scales,
            unit_lo,
        }
    }

    // Only the tests read this and `unit_lo`: the chart draws through the
    // places they give.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dates(&self) -> &[NaiveDate] {
        &self.dates
    }

    /// The two dates written under the plot, the first and the last any
    /// line has (ForecastChart.qml:256-261). The right edge is the last day
    /// the projection moves an account, not the horizon.
    pub fn ends(&self) -> Option<(NaiveDate, NaiveDate)> {
        Some((*self.dates.first()?, *self.dates.last()?))
    }

    /// The scale of a line's group, if it has a point.
    pub fn scale(&self, line: &Line) -> Option<Scale> {
        self.scales.get(&group_of(line, self.fallback)).copied()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn unit_lo(&self) -> f64 {
        self.unit_lo
    }

    /// A balance's height in scaled units (ForecastChart.qml:127-129): 1 at
    /// its group's scale. A line whose group has no scale is scaled by 1
    /// (`_scaleOf`, ForecastChart.qml:107-110).
    pub fn unit_of(&self, line: &Line, balance: Minor) -> f64 {
        let scale = self.scale(line).map_or(1, |s| s.scale);
        unit(plot_value(line, balance), scale)
    }

    /// A date's distance along the window, from 0 to 1 (`_at`,
    /// ForecastChart.qml:112-116). With fewer than two dates the window has
    /// no length, and every date is at its start.
    pub fn at(&self, day: NaiveDate) -> f64 {
        let Some((first, last)) = self.ends() else {
            return 0.0;
        };
        let span = (last - first).num_days();
        if span <= 0 {
            return 0.0;
        }
        fraction((day - first).num_days(), span)
    }

    /// Where a date is drawn (`xOf`, ForecastChart.qml:117-119).
    pub fn x(&self, day: NaiveDate, plot: Plot) -> f64 {
        PAD_LEFT + self.at(day) * plot.w()
    }

    /// Where a height in scaled units is drawn (`yOfUnit`,
    /// ForecastChart.qml:120-123): `UNIT_TOP` at the top and the deepest
    /// point at the floor.
    pub fn y_of_unit(&self, unit: f64, plot: Plot) -> f64 {
        let span = UNIT_TOP - self.unit_lo;
        PAD_TOP + plot.h() * (UNIT_TOP - unit) / if span <= 0.0 { 1.0 } else { span }
    }

    /// Where a line's balance is drawn (`yOf`, ForecastChart.qml:127-129).
    pub fn y(&self, line: &Line, balance: Minor, plot: Plot) -> f64 {
        self.y_of_unit(self.unit_of(line, balance), plot)
    }

    /// The horizontal axis: zero (ForecastChart.qml:243-251).
    pub fn zero_y(&self, plot: Plot) -> f64 {
        self.y_of_unit(0.0, plot)
    }

    /// Where the vertical line of today is drawn, with the word "today"
    /// (ForecastChart.qml:263-275): only while today is strictly between
    /// the first date drawn and the last, so not on a chart with nothing
    /// projected, whose last date is today.
    pub fn today_x(&self, plot: Plot) -> Option<f64> {
        let (first, last) = self.ends()?;
        (self.dates.len() > 1 && self.today > first && self.today < last)
            .then(|| self.x(self.today, plot))
    }

    /// A line's two strokes (ForecastChart.qml:294-300): the history, to
    /// today and with it, drawn solid; the projection, from today, drawn
    /// faded, from the history's last point when it has none on that day,
    /// so the two join. The QML's chart split nothing when it was given no
    /// today, which shell.qml never does.
    pub fn halves(&self, line: &Line) -> (Vec<Point>, Vec<Point>) {
        let today = self.today;
        let past: Vec<Point> = line
            .points
            .iter()
            .copied()
            .filter(|p| p.on <= today)
            .collect();
        let mut future: Vec<Point> = line
            .points
            .iter()
            .copied()
            .filter(|p| p.on >= today)
            .collect();
        let join = past
            .last()
            .copied()
            .filter(|last| future.first().is_some_and(|next| next.on != last.on));
        if let Some(last) = join {
            future.insert(0, last);
        }
        (past, future)
    }

    /// A stroke's points where they are drawn (`stroke`,
    /// ForecastChart.qml:215-229): each at its date's x and at the height
    /// of its balance on `line`.
    pub fn placed(&self, line: &Line, points: &[Point], plot: Plot) -> Vec<(f64, f64)> {
        points
            .iter()
            .map(|point| (self.x(point.on, plot), self.y(line, point.balance_minor, plot)))
            .collect()
    }

    /// Where the `i`th line ends, and its dot's colour there
    /// (ForecastChart.qml:301-306). None for a line with no points.
    pub fn end_dot(&self, i: usize, plot: Plot) -> Option<(f64, f64, u32)> {
        let line = self.lines.get(i)?;
        let end = line.points.last()?;
        Some((
            self.x(end.on, plot),
            self.y(line, end.balance_minor, plot),
            self.end_colour(i)?,
        ))
    }

    /// The dots on the crosshair on `day` (ForecastChart.qml:320-330): on
    /// the day's x, one on each line that had begun by then, at the balance
    /// it held, in the line's own colour.
    pub fn marks(&self, day: NaiveDate, plot: Plot) -> Vec<(f64, f64, u32)> {
        let x = self.x(day, plot);
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                let held = balance_on(line, day)?;
                Some((x, self.y(line, held, plot), self.colour(i)))
            })
            .collect()
    }

    /// The `i`th line's own colour: the palette's, by its place, round
    /// again after six; the faint text colour for no line
    /// (`colourOf`, ForecastChart.qml:138-143).
    pub fn colour(&self, i: usize) -> u32 {
        if i < self.lines.len() {
            SERIES_PALETTE[i % SERIES_PALETTE.len()]
        } else {
            TEXT_FAINT
        }
    }

    /// The colour the `i`th line is stroked in (ForecastChart.qml:282-293):
    /// red when it is the only line and ends below zero; with several, the
    /// palette carries which is which. None for a line with no points,
    /// which draws nothing.
    pub fn stroke_colour(&self, i: usize) -> Option<u32> {
        let end = self.lines.get(i)?.end()?;
        Some(if self.lines.len() == 1 && end < 0 {
            RED
        } else {
            self.colour(i)
        })
    }

    /// The colour of the dot where the `i`th line ends
    /// (ForecastChart.qml:301-306): red for any line ending below zero. It
    /// is the signed balance that is tested, so a debt ends red though its
    /// line is drawn above the axis.
    pub fn end_colour(&self, i: usize) -> Option<u32> {
        let end = self.lines.get(i)?.end()?;
        if end < 0 {
            Some(RED)
        } else {
            self.stroke_colour(i)
        }
    }

    /// The date under the pointer at `x` (`hoverIso`,
    /// ForecastChart.qml:155-164), held to the dates drawn: the last day
    /// drawn at or left of the pointer, so a pointer on a day's own x reads
    /// that day. None with no date drawn.
    ///
    /// The dates are whole days from UTC midnight (ForecastChart.qml:112-113),
    /// and this counts whole days. The QML took the instant that far along
    /// and wrote its date in local time. Where the window runs, in
    /// Europe/London, that is the same day in winter; in summer time, an
    /// hour ahead of UTC, the last hour of each day's width read as the
    /// next day. And on a day's own x it could read the day before, its
    /// fraction of the window coming out just under the day.
    pub fn date_under(&self, x: f64, plot: Plot) -> Option<NaiveDate> {
        let (first, last) = self.ends()?;
        let span = (last - first).num_days();
        if span <= 0 || plot.w() <= 0.0 {
            return Some(first);
        }
        // The day nearest the pointer, or the day before it when the
        // pointer is short of where that day is drawn: compared with `x`
        // itself, so the rounding of the division cannot put a day's own x
        // in the day before.
        let x = x.clamp(PAD_LEFT, PAD_LEFT + plot.w());
        let along = (x - PAD_LEFT) / plot.w() * span as f64;
        let near = first + Duration::days(along.round() as i64);
        Some(if x < self.x(near, plot) {
            near - Duration::days(1)
        } else {
            near
        })
    }

    /// The readout on `day` (`hoverRows`, ForecastChart.qml:180-196): a row
    /// to each line that had begun by then, with the balance it held.
    pub fn readout(&self, day: NaiveDate) -> Vec<ReadoutRow> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                Some(ReadoutRow {
                    label: line.label.clone(),
                    currency: group_of(line, self.fallback).0.to_owned(),
                    minor: balance_on(line, day)?,
                    colour: self.colour(i),
                })
            })
            .collect()
    }
}

/// Where the readout's box goes, as `(x, y)` in the chart, for the pointer
/// at `pointer` and a box of `size`, in a chart of `room`
/// (ForecastChart.qml:347-348): 12 to the right of the pointer and 12
/// under it, and never less than 4 inside the chart's edges.
pub fn readout_at(pointer: (f64, f64), size: (f64, f64), room: (f64, f64)) -> (f64, f64) {
    let along = |pointer: f64, size: f64, room: f64| (pointer + 12.0).min(room - size - 4.0).max(4.0);
    (
        along(pointer.0, size.0, room.0),
        along(pointer.1, size.1, room.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::lines::tests::point;
    use crate::model::tests::scales;
    use crate::theme::{OK_GREEN, PURPLE, WARN_AMBER};
    use crate::today::tests::day;

    /// The size the scaling was first checked at: a plot 170 px high, its
    /// floor at 180.
    const PLOT: Plot = Plot {
        width: 400.0,
        height: 200.0,
    };

    fn line(label: &str, kind: &str, currency: &str, points: &[(NaiveDate, Minor)]) -> Line {
        Line {
            label: label.into(),
            kind: kind.into(),
            currency: currency.into(),
            points: points.iter().map(|&(on, minor)| point(on, minor)).collect(),
        }
    }

    /// Pounds in the thousands.
    fn gbp() -> Line {
        line(
            "all assets",
            "",
            "GBP",
            &[
                (day(2026, 8, 1), 500_000),
                (day(2026, 8, 20), 812_345),
                (day(2026, 9, 6), 733_300),
            ],
        )
    }

    /// Euros in the tens: two orders of magnitude below.
    fn eur() -> Line {
        line(
            "all assets",
            "",
            "EUR",
            &[
                (day(2026, 8, 10), 1_500),
                (day(2026, 8, 25), 4_012),
                (day(2026, 9, 6), 3_900),
            ],
        )
    }

    /// The euros, then below zero.
    fn eur_negative() -> Line {
        let mut eur = eur();
        eur.points.push(point(day(2026, 9, 20), -2_006));
        eur
    }

    fn today() -> NaiveDate {
        day(2026, 9, 6)
    }

    // Sophie's seventeen checks of the scaling, made on 6/9/2026 when each
    // currency was given its own peak, each a test here with the check's
    // data and its plot: the memory note minkaledger-balance-chart.md, and
    // the check itself (chart-maths.mjs, 17 PASS lines) in Claude Code's
    // session c843e9a2 of that day. They are A1 to A6, B1 to B4, C1, C2, D1
    // and E1 to E4, in the check's order. The QML lines cited are
    // ForecastChart.qml's as it is now; the lines here have no kind, so
    // each group is a currency alone, as it was on 6/9.
    //
    // A: two currencies orders of magnitude apart, neither below zero.

    #[test]
    fn two_currencies_orders_of_magnitude_apart_peak_at_the_same_height() {
        // A1: each group divided by its own peak (ForecastChart.qml:88,
        // :127-129).
        let lines = [gbp(), eur()];
        let chart = Chart::of(&lines, today());
        let (gbp_peak, eur_peak) = (
            chart.y(&lines[0], 812_345, PLOT),
            chart.y(&lines[1], 4_012, PLOT),
        );
        assert!((gbp_peak - eur_peak).abs() < 1e-9, "{gbp_peak} {eur_peak}");
    }

    #[test]
    fn zero_is_drawn_at_one_height_for_every_currency() {
        // A2: zero over any peak is zero (ForecastChart.qml:120-123, :128).
        let lines = [gbp(), eur()];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.y(&lines[0], 0, PLOT), chart.y(&lines[1], 0, PLOT));
    }

    #[test]
    fn with_nothing_below_zero_there_is_no_negative_region() {
        // A3 (ForecastChart.qml:93-100).
        let lines = [gbp(), eur()];
        assert_eq!(Chart::of(&lines, today()).unit_lo(), 0.0);
    }

    #[test]
    fn with_nothing_below_zero_zero_sits_on_the_plots_floor() {
        // A4 (ForecastChart.qml:120-123, :243-245).
        let lines = [gbp(), eur()];
        let zero = Chart::of(&lines, today()).zero_y(PLOT);
        assert!((zero - PLOT.floor()).abs() < 1e-9, "{zero}");
        assert_eq!(PLOT.floor(), 180.0);
    }

    #[test]
    fn the_peak_is_inside_the_plot_and_not_on_its_edge() {
        // A5: the air over the peak (ForecastChart.qml:101-102, :120-123).
        let lines = [gbp(), eur()];
        assert!(Chart::of(&lines, today()).y(&lines[0], 812_345, PLOT) > PAD_TOP);
    }

    #[test]
    fn the_smaller_currency_is_not_flattened_to_the_floor() {
        // A6 (ForecastChart.qml:14-18, :88).
        let lines = [gbp(), eur()];
        let eur_peak = Chart::of(&lines, today()).y(&lines[1], 4_012, PLOT);
        assert!(PLOT.floor() - eur_peak > PLOT.h() * 0.9, "{eur_peak}");
    }

    // B: one currency dips below zero.

    #[test]
    fn a_currency_below_zero_takes_the_scale_below_zero() {
        // B1 (ForecastChart.qml:93-100). The check asked only that it go
        // below zero.
        let lines = [gbp(), eur_negative()];
        // -2006 against a peak of 4012.
        assert_eq!(Chart::of(&lines, today()).unit_lo(), -0.5);
    }

    #[test]
    fn with_a_currency_below_zero_zero_is_above_the_floor() {
        // B2 (ForecastChart.qml:120-123).
        let lines = [gbp(), eur_negative()];
        assert!(Chart::of(&lines, today()).zero_y(PLOT) < PLOT.floor());
    }

    #[test]
    fn the_deepest_point_reaches_the_floor() {
        // B3 (ForecastChart.qml:120-123).
        let lines = [gbp(), eur_negative()];
        let deepest = Chart::of(&lines, today()).y(&lines[1], -2_006, PLOT);
        assert!((deepest - PLOT.floor()).abs() < 1e-9, "{deepest}");
    }

    #[test]
    fn with_a_currency_below_zero_the_peaks_still_land_at_the_same_height() {
        // B4 (ForecastChart.qml:88, :127-129).
        let lines = [gbp(), eur_negative()];
        let chart = Chart::of(&lines, today());
        let (gbp_peak, eur_peak) = (
            chart.y(&lines[0], 812_345, PLOT),
            chart.y(&lines[1], 4_012, PLOT),
        );
        assert!((gbp_peak - eur_peak).abs() < 1e-9, "{gbp_peak} {eur_peak}");
    }

    // C: a currency never above zero, whose peak would be a division by
    // zero or less.

    fn owed() -> [Line; 1] {
        [line(
            "card",
            "",
            "USD",
            &[(day(2026, 8, 1), -500), (day(2026, 9, 1), -9_000)],
        )]
    }

    #[test]
    fn a_currency_never_above_zero_is_scaled_by_its_deepest_point_and_not_by_zero() {
        // C1 (ForecastChart.qml:69-72, :88). The check asked for a scale
        // above zero and a finite height, not for 9000 or the full height.
        let lines = owed();
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.scale(&lines[0]).map(|s| s.scale), Some(9_000));
        assert!(chart.y(&lines[0], -9_000, PLOT).is_finite());
        // It hangs the full height below the axis.
        assert_eq!(chart.unit_lo(), -1.0);
        assert!((chart.y(&lines[0], -9_000, PLOT) - PLOT.floor()).abs() < 1e-9);
    }

    #[test]
    fn a_currency_never_above_zero_is_drawn_at_finite_heights() {
        // C2 (ForecastChart.qml:88, :120-123).
        let lines = owed();
        assert!(
            Chart::of(&lines, today())
                .y(&lines[0], -500, PLOT)
                .is_finite()
        );
    }

    // D: a currency at zero throughout.

    #[test]
    fn a_currency_at_zero_throughout_is_scaled_by_1() {
        // D1 (ForecastChart.qml:88).
        let lines = [line(
            "z",
            "",
            "GBP",
            &[(day(2026, 8, 1), 0), (day(2026, 9, 1), 0)],
        )];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.scale(&lines[0]).map(|s| s.scale), Some(1));
        assert!(chart.y(&lines[0], 0, PLOT).is_finite());
        assert_eq!(chart.zero_y(PLOT), PLOT.floor());
    }

    // E: the readout carries a balance forward (`balanceOn`,
    // ForecastChart.qml:166-178).

    #[test]
    fn the_readout_has_nothing_for_a_line_before_it_starts() {
        // E1.
        assert_eq!(balance_on(&eur(), day(2026, 8, 1)), None);
    }

    #[test]
    fn between_points_the_readout_is_the_earlier_balance() {
        // E2.
        assert_eq!(balance_on(&eur(), day(2026, 8, 20)), Some(1_500));
    }

    #[test]
    fn on_a_point_the_readout_is_its_balance() {
        // E3.
        assert_eq!(balance_on(&eur(), day(2026, 8, 25)), Some(4_012));
    }

    #[test]
    fn after_a_lines_last_point_the_readout_is_its_last_balance() {
        // E4.
        assert_eq!(balance_on(&eur(), day(2026, 12, 1)), Some(3_900));
    }

    // The rest of the chart.

    #[test]
    fn a_liability_is_turned_over_and_scaled_apart_from_its_currencys_assets() {
        // ForecastChart.qml:20-23, :104-106, :124-126: £600 of debt beside
        // £2,600 held still reaches full height.
        let lines = [
            line("all assets", "asset", "GBP", &[(day(2026, 8, 1), 260_000)]),
            line(
                "total liabilities",
                "liability",
                "GBP",
                &[(day(2026, 8, 1), -60_000), (day(2026, 9, 1), -20_000)],
            ),
        ];
        let chart = Chart::of(&lines, today());
        assert_eq!(
            chart.scale(&lines[1]),
            Some(Scale {
                scale: 60_000,
                lo: 20_000,
                hi: 60_000
            })
        );
        assert_eq!(chart.unit_lo(), 0.0, "debt is drawn above the axis");
        let (held, owed) = (
            chart.y(&lines[0], 260_000, PLOT),
            chart.y(&lines[1], -60_000, PLOT),
        );
        assert!((held - owed).abs() < 1e-9);
        // Paying it down lowers the line.
        assert!(chart.y(&lines[1], -20_000, PLOT) > owed);
        // An asset below zero is drawn below the axis.
        assert_eq!(plot_value(&lines[0], -5), -5);
        assert_eq!(plot_value(&lines[1], -5), 5);
        assert_eq!(plot_value(&lines[1], i64::MIN), -i128::from(i64::MIN));
    }

    #[test]
    fn lines_of_one_currency_and_kind_share_a_peak() {
        // ForecastChart.qml:20-23, :104-106.
        let lines = [
            line("Current", "asset", "GBP", &[(day(2026, 8, 1), 1_000)]),
            line("Savings", "asset", "GBP", &[(day(2026, 8, 1), 500)]),
        ];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.scale(&lines[0]), chart.scale(&lines[1]));
        assert_eq!(chart.unit_of(&lines[1], 500), 0.5);
    }

    #[test]
    fn a_line_with_no_currency_is_scaled_with_the_charts() {
        // ForecastChart.qml:45-46, :105; shell.qml:391.
        let lines = [
            line("a", "asset", "EUR", &[(day(2026, 8, 1), 1_000)]),
            line("b", "asset", "", &[(day(2026, 8, 1), 4_000)]),
        ];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.scale(&lines[0]).unwrap().scale, 4_000);
        assert_eq!(chart.readout(day(2026, 8, 1))[1].currency, "EUR");
    }

    #[test]
    fn a_window_of_no_length_puts_every_date_at_its_start() {
        // ForecastChart.qml:65-67, :114-116: one date, or none, is no
        // window to divide by.
        let lines = [line(
            "a",
            "asset",
            "GBP",
            &[(day(2026, 8, 1), 10), (day(2026, 8, 1), 20)],
        )];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.at(day(2026, 8, 1)), 0.0);
        assert_eq!(chart.x(day(2026, 8, 1), PLOT), PAD_LEFT);
        assert_eq!(
            chart.at(day(2027, 1, 1)),
            0.0,
            "even a date that is not drawn"
        );
        assert_eq!(chart.date_under(300.0, PLOT), Some(day(2026, 8, 1)));
        let none = Chart::of(&[], today());
        assert_eq!(none.at(day(2026, 8, 1)), 0.0);
        assert_eq!(none.ends(), None);
        assert_eq!(none.date_under(50.0, PLOT), None);
    }

    #[test]
    fn a_date_is_drawn_at_its_days_along_the_window() {
        // ForecastChart.qml:30-37, :112-119: time, not a slot per point.
        let lines = [
            line(
                "a",
                "asset",
                "GBP",
                &[(day(2026, 1, 1), 1), (day(2026, 1, 21), 1)],
            ),
            line("b", "asset", "GBP", &[(day(2026, 1, 11), 1)]),
        ];
        let chart = Chart::of(&lines, today());
        assert_eq!(
            chart.dates(),
            [day(2026, 1, 1), day(2026, 1, 11), day(2026, 1, 21)]
        );
        assert_eq!(chart.ends(), Some((day(2026, 1, 1), day(2026, 1, 21))));
        assert_eq!(chart.at(day(2026, 1, 11)), 0.5);
        assert_eq!(chart.x(day(2026, 1, 11), PLOT), PAD_LEFT + 0.5 * PLOT.w());
        assert_eq!(chart.x(day(2026, 1, 21), PLOT), PLOT.width - PAD_RIGHT);
        assert_eq!(chart.at(day(2026, 1, 6)), 0.25);
    }

    #[test]
    fn the_today_line_is_drawn_only_strictly_between_the_first_date_and_the_last() {
        // ForecastChart.qml:264-265.
        let lines = [line(
            "a",
            "asset",
            "GBP",
            &[(day(2026, 1, 1), 1), (day(2026, 1, 21), 1)],
        )];
        let on = |today| Chart::of(&lines, today).today_x(PLOT);
        assert_eq!(on(day(2026, 1, 11)), Some(PAD_LEFT + 0.5 * PLOT.w()));
        assert_eq!(on(day(2026, 1, 1)), None);
        assert_eq!(on(day(2026, 1, 21)), None, "nothing projected past today");
        assert_eq!(on(day(2026, 2, 1)), None);
        let one = [line("a", "asset", "GBP", &[(day(2026, 1, 1), 1)])];
        assert_eq!(Chart::of(&one, day(2026, 1, 1)).today_x(PLOT), None);
    }

    #[test]
    fn a_line_is_cut_at_today_and_its_projection_starts_where_its_history_ends() {
        // ForecastChart.qml:294-298.
        let lines = [line(
            "a",
            "asset",
            "GBP",
            &[
                (day(2026, 1, 1), 1),
                (day(2026, 1, 4), 2),
                (day(2026, 1, 9), 3),
            ],
        )];
        let (past, future) = Chart::of(&lines, day(2026, 1, 5)).halves(&lines[0]);
        assert_eq!(past, [point(day(2026, 1, 1), 1), point(day(2026, 1, 4), 2)]);
        assert_eq!(
            future,
            [point(day(2026, 1, 4), 2), point(day(2026, 1, 9), 3)]
        );
        // A point on today is in both, and nothing is added.
        let (past, future) = Chart::of(&lines, day(2026, 1, 4)).halves(&lines[0]);
        assert_eq!(past, [point(day(2026, 1, 1), 1), point(day(2026, 1, 4), 2)]);
        assert_eq!(
            future,
            [point(day(2026, 1, 4), 2), point(day(2026, 1, 9), 3)]
        );
        // All history: no projection to stroke.
        let (past, future) = Chart::of(&lines, day(2026, 2, 1)).halves(&lines[0]);
        assert_eq!(past.len(), 3);
        assert_eq!(future, []);
    }

    #[test]
    fn a_lone_point_draws_nothing() {
        // ForecastChart.qml:215-219.
        assert!(!strokes(&[]));
        assert!(!strokes(&[point(day(2026, 1, 1), 1)]));
        assert!(strokes(&[
            point(day(2026, 1, 1), 1),
            point(day(2026, 1, 2), 1)
        ]));
    }

    #[test]
    fn a_lines_colour_is_the_palettes_by_its_place() {
        // ForecastChart.qml:138-143; services/Theme.qml:27-30.
        let lines: Vec<Line> = (0..7)
            .map(|_| line("x", "asset", "GBP", &[(day(2026, 1, 1), 1)]))
            .collect();
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.colour(0), OK_GREEN);
        assert_eq!(chart.colour(1), PURPLE);
        assert_eq!(chart.colour(2), WARN_AMBER);
        assert_eq!(chart.colour(6), OK_GREEN, "round again after six");
        assert_eq!(chart.colour(7), TEXT_FAINT, "no such line");
    }

    #[test]
    fn a_lone_line_that_ends_below_zero_is_red_and_with_others_only_its_end_is() {
        // ForecastChart.qml:282-306.
        let falling = line(
            "Current",
            "asset",
            "GBP",
            &[(day(2026, 1, 1), 5), (day(2026, 2, 1), -1)],
        );
        let steady = line("Savings", "asset", "GBP", &[(day(2026, 1, 1), 5)]);
        let alone = [falling.clone()];
        let chart = Chart::of(&alone, today());
        assert_eq!(
            (chart.stroke_colour(0), chart.end_colour(0)),
            (Some(RED), Some(RED))
        );
        let both = [steady, falling];
        let chart = Chart::of(&both, today());
        assert_eq!(
            (chart.stroke_colour(0), chart.end_colour(0)),
            (Some(OK_GREEN), Some(OK_GREEN))
        );
        assert_eq!(
            (chart.stroke_colour(1), chart.end_colour(1)),
            (Some(PURPLE), Some(RED))
        );
        // A line below zero on the way that ends above it is not red.
        let recovered = [line(
            "Current",
            "asset",
            "GBP",
            &[(day(2026, 1, 1), -5), (day(2026, 2, 1), 1)],
        )];
        let chart = Chart::of(&recovered, today());
        assert_eq!(
            (chart.stroke_colour(0), chart.end_colour(0)),
            (Some(OK_GREEN), Some(OK_GREEN))
        );
    }

    #[test]
    fn a_debt_ends_red_though_its_line_is_drawn_above_the_axis() {
        // ForecastChart.qml:288, :303 test the signed balance.
        let lines = [line(
            "Card",
            "liability",
            "GBP",
            &[(day(2026, 1, 1), -12_000), (day(2026, 2, 1), -7_000)],
        )];
        let chart = Chart::of(&lines, today());
        assert!(chart.y(&lines[0], -7_000, PLOT) < chart.zero_y(PLOT));
        assert_eq!(chart.end_colour(0), Some(RED));
        assert_eq!(chart.stroke_colour(0), Some(RED));
    }

    #[test]
    fn a_lone_line_ending_at_zero_is_not_red_and_neither_is_a_readout_of_zero() {
        // ForecastChart.qml:293, :303 and :394 test below zero, and zero is
        // not below it.
        let lines = [line(
            "Current",
            "asset",
            "GBP",
            &[(day(2026, 1, 1), 5), (day(2026, 2, 1), 0)],
        )];
        let chart = Chart::of(&lines, today());
        assert_eq!(
            (chart.stroke_colour(0), chart.end_colour(0)),
            (Some(SERIES_PALETTE[0]), Some(SERIES_PALETTE[0]))
        );
        let rows = chart.readout(day(2026, 2, 1));
        assert_eq!((rows[0].minor, rows[0].figure_colour()), (0, TEXT));
    }

    #[test]
    fn a_line_with_no_points_is_not_drawn() {
        // ForecastChart.qml:285-287, and :104-106 for its group.
        let lines = [
            line("New", "asset", "GBP", &[]),
            line("Current", "asset", "GBP", &[(day(2026, 1, 1), 1)]),
        ];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.stroke_colour(0), None);
        assert_eq!(chart.end_colour(0), None);
        assert_eq!(chart.stroke_colour(5), None);
        assert_eq!(
            chart.scale(&lines[0]),
            chart.scale(&lines[1]),
            "it shares the group of its kind"
        );
    }

    #[test]
    fn the_readout_lists_each_line_that_had_begun_with_its_currency_and_colour() {
        // ForecastChart.qml:180-196, :391-395.
        let lines = [
            line(
                "Current",
                "asset",
                "GBP",
                &[(day(2026, 1, 1), 12_345), (day(2026, 3, 1), -500)],
            ),
            line("Later", "asset", "GBP", &[(day(2026, 2, 1), 7)]),
            line("Yen", "asset", "JPY", &[(day(2026, 1, 1), 900)]),
        ];
        let chart = Chart::of(&lines, today());
        let rows = chart.readout(day(2026, 1, 15));
        assert_eq!(
            rows.iter()
                .map(|r| (r.label.as_str(), r.minor, r.colour))
                .collect::<Vec<_>>(),
            [("Current", 12_345, OK_GREEN), ("Yen", 900, WARN_AMBER)]
        );
        let scales = scales(&[("GBP", 2), ("JPY", 0)]);
        assert_eq!(rows[0].figure(&scales), "123.45 GBP");
        assert_eq!(rows[1].figure(&scales), "900 JPY");
        assert_eq!(rows[0].figure_colour(), TEXT);
        let later = chart.readout(day(2026, 3, 1));
        assert_eq!(later[0].figure(&scales), "-5.00 GBP");
        assert_eq!(later[0].figure_colour(), RED);
        assert_eq!(later.len(), 3);
    }

    #[test]
    fn the_date_under_the_pointer_is_held_to_the_dates_drawn() {
        // ForecastChart.qml:156-164: a window of 20 days over 380 px.
        let lines = [line(
            "a",
            "asset",
            "GBP",
            &[(day(2026, 1, 1), 1), (day(2026, 1, 21), 1)],
        )];
        let chart = Chart::of(&lines, today());
        assert_eq!(chart.date_under(0.0, PLOT), Some(day(2026, 1, 1)));
        assert_eq!(chart.date_under(PAD_LEFT, PLOT), Some(day(2026, 1, 1)));
        assert_eq!(
            chart.date_under(PAD_LEFT + 0.5 * PLOT.w(), PLOT),
            Some(day(2026, 1, 11))
        );
        // Short of the 11th by a pixel: still the 10th.
        assert_eq!(
            chart.date_under(PAD_LEFT + 0.5 * PLOT.w() - 1.0, PLOT),
            Some(day(2026, 1, 10))
        );
        assert_eq!(chart.date_under(PLOT.width, PLOT), Some(day(2026, 1, 21)));
        assert_eq!(chart.date_under(5_000.0, PLOT), Some(day(2026, 1, 21)));
        // A plot with no width has only its first date.
        let narrow = Plot {
            width: 20.0,
            height: 200.0,
        };
        assert_eq!(chart.date_under(15.0, narrow), Some(day(2026, 1, 1)));
    }

    #[test]
    fn a_pointer_on_a_days_own_x_reads_that_day_in_every_window_at_every_width() {
        // ForecastChart.qml:117-119 places a day, and :156-164 reads one
        // back under the pointer. For every day of windows from one day to
        // two years, at widths from a pixel inside the margins up: on the
        // day's own x it is that day, a hair short of it the day before,
        // and most of the way to the next still that day.
        let first = day(2025, 12, 5);
        for span in [1, 2, 3, 7, 28, 29, 30, 31, 59, 90, 365, 366, 400, 730, 731] {
            let last = first + Duration::days(span);
            let lines = [line("a", "asset", "GBP", &[(first, 1), (last, 1)])];
            let chart = Chart::of(&lines, first);
            for width in [
                21.0, 37.5, 100.0, 333.0, 400.0, 599.0, 777.7, 1280.0, 2560.0,
            ] {
                let plot = Plot {
                    width,
                    height: 200.0,
                };
                for d in 0..=span {
                    let on = first + Duration::days(d);
                    let x = chart.x(on, plot);
                    let at = format!("day {d} of {span}, {width} px wide");
                    assert_eq!(chart.date_under(x, plot), Some(on), "{at}");
                    if d > 0 {
                        assert_eq!(
                            chart.date_under(x.next_down(), plot),
                            Some(on - Duration::days(1)),
                            "{at}"
                        );
                    }
                    if d < span {
                        let next = chart.x(on + Duration::days(1), plot);
                        assert_eq!(
                            chart.date_under(x + 0.9 * (next - x), plot),
                            Some(on),
                            "{at}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_stroke_and_the_dot_at_its_end_are_where_its_dates_and_balances_place_them() {
        // ForecastChart.qml:215-229, :301-306.
        let lines = [gbp(), eur_negative()];
        let chart = Chart::of(&lines, today());
        let placed = chart.placed(&lines[0], &lines[0].points, PLOT);
        assert_eq!(placed.len(), 3);
        for (at, p) in placed.iter().zip(&lines[0].points) {
            assert_eq!(*at, (chart.x(p.on, PLOT), chart.y(&lines[0], p.balance_minor, PLOT)));
        }
        // The pounds end on 6/9 at their own colour; the euros end below
        // zero, so their dot is red though their line is purple.
        let last = chart.end_dot(0, PLOT).unwrap();
        assert_eq!(last, (placed[2].0, placed[2].1, OK_GREEN));
        let (x, y, colour) = chart.end_dot(1, PLOT).unwrap();
        assert_eq!(x, chart.x(day(2026, 9, 20), PLOT));
        assert_eq!(y, chart.y(&lines[1], -2_006, PLOT));
        assert_eq!(colour, RED);
        assert_eq!(chart.end_dot(2, PLOT), None);
        let empty = [line("New", "asset", "GBP", &[])];
        assert_eq!(Chart::of(&empty, today()).end_dot(0, PLOT), None);
    }

    #[test]
    fn the_crosshairs_dots_are_on_the_days_x_at_each_lines_held_balance() {
        // ForecastChart.qml:310-330: the euros have not begun on 5/8, so
        // only the pounds have a dot; on 22/8 both, each at what it held.
        let lines = [gbp(), eur()];
        let chart = Chart::of(&lines, today());
        let early = day(2026, 8, 5);
        assert_eq!(
            chart.marks(early, PLOT),
            [(
                chart.x(early, PLOT),
                chart.y(&lines[0], 500_000, PLOT),
                OK_GREEN
            )]
        );
        let later = day(2026, 8, 22);
        assert_eq!(
            chart.marks(later, PLOT),
            [
                (
                    chart.x(later, PLOT),
                    chart.y(&lines[0], 812_345, PLOT),
                    OK_GREEN
                ),
                (chart.x(later, PLOT), chart.y(&lines[1], 1_500, PLOT), PURPLE),
            ]
        );
    }

    #[test]
    fn the_readout_is_12_past_the_pointer_and_4_inside_the_chart() {
        // ForecastChart.qml:347-348.
        let room = (400.0, 200.0);
        assert_eq!(readout_at((100.0, 50.0), (150.0, 60.0), room), (112.0, 62.0));
        // Near the right and the bottom it turns back inside.
        assert_eq!(readout_at((350.0, 180.0), (150.0, 60.0), room), (246.0, 136.0));
        // Bigger than the chart, it starts 4 in.
        assert_eq!(readout_at((10.0, 10.0), (500.0, 300.0), room), (4.0, 4.0));
    }

    #[test]
    fn the_dates_are_written_6_above_the_bottom_at_the_plots_two_ends() {
        // ForecastChart.qml:241, :258-260.
        assert_eq!(PLOT.right(), 390.0);
        assert_eq!(PLOT.date_baseline(), 194.0);
    }

    #[test]
    fn the_plot_keeps_the_qmls_margins() {
        // ForecastChart.qml:48-54.
        assert_eq!((PLOT.w(), PLOT.h(), PLOT.floor()), (380.0, 170.0, 180.0));
        let chart = Chart::of(&[], today());
        assert_eq!(chart.unit_lo(), 0.0);
        assert_eq!(chart.zero_y(PLOT), PLOT.floor());
        // The top of the scale is the top margin.
        assert_eq!(chart.y_of_unit(UNIT_TOP, PLOT), PAD_TOP);
    }
}
