//! UPCOMING (shell.qml:1031-1117): what is coming on the accounts the chart
//! draws, a row to a payment, in date order (`upcomingRows`,
//! shell.qml:206-216, the model's `group_upcoming`).
//!
//! A row reads as the QML's (shell.qml:1077-1117): the day the money moves
//! in monospace, `textFaint`, or `warnAmber` while it is due, written as the
//! window shows a date and set at the right of a column as wide as the
//! widest date, so the years line up; what it is,
//! with a chain's hops, that it is due or where a weekend moved it from, and
//! its route, cut with "…" at the end when the row has no room for all of
//! it; "recorded" or "what-if" after that; and the amount in monospace,
//! `red` out, `okGreen` in.
//!
//! A click on the row of a recurring payment's slot that is not in the
//! book yet opens that occurrence in its editor (`occurrence`), and the
//! pointer is a hand over such a row; any other row keeps the arrow and
//! opens nothing (`UpcomingRow::editable`, shell.qml:1068-1076). So does
//! every row while the rows are of the book as it was before its last
//! write (`occurrence::rows_are_current`).

use super::{INSIDE, Read, Shown, UPCOMING_H, boxed, fault, faults, list, occurrence};
use crate::model::dates::{WIDEST, dmy};
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;

/// Between UPCOMING's name and its rows (shell.qml:1043), and between the
/// parts of a row (shell.qml:1080).
const SPACING: f32 = 4.0;
const ROW_SPACING: f32 = 10.0;

/// UPCOMING's box, as wide as the window inside its margins: 150 high, or
/// while the occurrence editor is open as high as that leaves room for,
/// with the chart at its least height (`CHART_LEAST_H`), and no less than
/// its name and a row.
pub(super) fn upcoming(state: AppState, read: Read, shown: Shown) -> Div {
    let row_h = row_height();
    let least = 2.0 * INSIDE + name_height() + SPACING + row_h;
    boxed(SPACING)
        .h(UPCOMING_H)
        .flex_none()
        .dyn_style(move |s| {
            if state.editing.is_open() {
                s.flex_shrink(1.0_f32).min_h(least)
            } else {
                s
            }
        })
        .child(section_label("UPCOMING").flex_none())
        .child(faults(move || {
            vec![
                read.balances.with(fault),
                read.projection.with(fault),
                read.currencies.with(fault),
            ]
        }))
        .child(list(
            move || shown.upcoming.with(Vec::len),
            row_h,
            move |i| row(state, shown, i),
        ))
}

/// How high a row is: as high as the tallest of its texts, as a QML row is
/// as high as what is in it (shell.qml:1067), each a line of its font at its
/// size: the date and the amount in 12 px monospace, the text in 12 px
/// Roboto Flex and the tag in 10 px. To the whole pixel above.
pub fn row_height() -> f32 {
    let line = |family: &str, size: f32| {
        let style = Style::default()
            .font_family(family)
            .text_size(size)
            .line_height(LineHeight::Normal);
        svg::measure_text("5/12/2026 Rent -900.00", &style).1
    };
    line(MONO_FAMILY, FONT_SIZE - 1.0)
        .max(line(FONT_FAMILY, FONT_SIZE - 1.0))
        .max(line(FONT_FAMILY, FONT_SIZE - 3.0))
        .ceil()
}

/// How high UPCOMING's name is: a line of its font at its size
/// (`section_label`), to the whole pixel above.
fn name_height() -> f32 {
    let style = Style::default()
        .font_family(FONT_FAMILY)
        .text_size(FONT_SIZE - 2.0)
        .line_height(LineHeight::Normal);
    svg::measure_text("UPCOMING", &style).1.ceil()
}

/// How wide the column of dates is: the widest date, "00/00/0000", in
/// 12 px monospace, to the whole pixel above. A date is set at its right,
/// so a day or a month of one digit does not move the year.
pub fn date_width() -> f32 {
    let style = Style::default()
        .font_family(MONO_FAMILY)
        .text_size(FONT_SIZE - 1.0)
        .line_height(LineHeight::Normal);
    svg::measure_text(WIDEST, &style).0.ceil()
}

/// The `i`th row.
fn row(state: AppState, shown: Shown, i: usize) -> Div {
    let of = move |f: fn(&crate::model::upcoming::UpcomingRow) -> String| {
        move || {
            shown
                .upcoming
                .with(|rows| rows.get(i).map(f))
                .unwrap_or_default()
        }
    };
    let tag = move || shown.upcoming.with(|rows| rows.get(i).and_then(|row| row.tag()));
    // The leg that speaks for the row, while it is a slot that can be
    // changed (shell.qml:1071-1076).
    let editable = move || {
        shown.upcoming.with(|rows| {
            rows.get(i)
                .filter(|row| row.editable)
                .map(|row| row.rep.clone())
        })
    };
    let date_w = date_width();
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_SPACING)
        .whitespace_nowrap()
        .dyn_style(move |s| {
            if shown
                .upcoming
                .with(|rows| rows.get(i).is_some_and(|row| row.editable))
                && occurrence::rows_are_current(state)
            {
                s.cursor(CursorIcon::Pointer)
            } else {
                s
            }
        })
        .on_click(move |_| {
            if let Some(rep) = untrack(editable) {
                occurrence::open(state, rep);
            }
        })
        .child(
            div()
                .flex_none()
                .w(date_w)
                .flex()
                .flex_row()
                .justify_end()
                .child(
                    mono_text(of(|row| dmy(row.value_on)), FONT_SIZE - 1.0, TEXT_FAINT)
                        .flex_none()
                        .dyn_style(move |s| {
                            let hex = shown.upcoming.with(|rows| {
                                rows.get(i).map_or(TEXT_FAINT, |row| row.date_colour())
                            });
                            s.text_color(color(hex))
                        }),
                ),
        )
        .child(
            ui_text(of(|row| row.text()), FONT_SIZE - 1.0, TEXT)
                .flex_1()
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(
            ui_text(
                move || tag().map(|(said, _)| said).unwrap_or_default(),
                FONT_SIZE - 3.0,
                TEXT_FAINT,
            )
            .flex_none()
            .dyn_style(move |s| match tag() {
                Some((_, hex)) => s.text_color(color(hex)),
                None => s.hidden(),
            }),
        )
        .child(
            mono_text(of(|row| row.amount_text.clone()), FONT_SIZE - 1.0, TEXT)
                .flex_none()
                .dyn_style(move |s| {
                    let hex = shown
                        .upcoming
                        .with(|rows| rows.get(i).map_or(TEXT, |row| row.tone.colour()));
                    s.text_color(color(hex))
                }),
        )
}
