//! BALANCE (shell.qml:767-889): the chart of the accounts chosen, or of the
//! totals, over a year back and a year on, with what to click beside its
//! name and the two dates the window asks with at the right
//! (shell.qml:780-803); the legend over the chart (shell.qml:805-847), the
//! chart itself (`plot`) and, under it, a chip to each scenario
//! (shell.qml:857-886).
//!
//! The chips are md3e's filter chips, 32 high, where the QML's were 22:
//! md3e has no smaller chip. One that is on is filled `red` with `ground`
//! on it and a check, where the QML's was `purpleDim`: red marks what is
//! chosen. A click switches its scenario on or off, which asks the book
//! again and writes nothing (`toggleScenario`, shell.qml:111-121).

use super::{Read, Shown, boxed, fault, faults, listed, plot};
use crate::model::lines::{LegendChip, balance_hint, range_text};
use crate::state::AppState;
use crate::theme::*;
use crate::today::AsOf;
use anti_webui::prelude::*;
use anti_webui_md3e::components as md3e;

/// Between BALANCE's parts (shell.qml:778), between the legend's chips
/// across and down (shell.qml:808), between the parts of one
/// (shell.qml:815), and between the scenarios' chips (shell.qml:860).
const SPACING: f32 = 6.0;
const LEGEND_SPACING: f32 = 10.0;
const CHIP_SPACING: f32 = 5.0;
const SCENARIO_SPACING: f32 = 6.0;
/// A legend's swatch (shell.qml:822-824).
const SWATCH_W: f32 = 10.0;
const SWATCH_H: f32 = 3.0;
const SWATCH_RADIUS: f32 = 1.0;

/// BALANCE's box, as wide as the room ACCOUNTS leaves. The chart's size is
/// kept in `chart`.
pub(super) fn balance(
    state: AppState,
    read: Read,
    shown: Shown,
    chart: Signal<Option<(f32, f32)>>,
) -> Div {
    boxed(SPACING)
        .flex_1()
        .child(head(state))
        .child(faults(move || {
            vec![
                read.balances.with(fault),
                read.history.with(fault),
                read.projection.with(fault),
                read.currencies.with(fault),
                read.scenarios.with(fault),
            ]
        }))
        .child(legend(shown))
        .child(plot::chart(state, shown, chart))
        .child(scenarios(state, read))
}

/// BALANCE's first row (shell.qml:780-803): its name in `textMuted`
/// (`fontSize - 2`), what clicking does in `textFaint` (`fontSize - 4`), and
/// at the right the dates from a year back to a year on, in `textFaint`
/// monospace (`fontSize - 2`), written as the window shows a date where the
/// QML wrote them as the core sends them. The words in the middle give way
/// to the dates in a window too narrow for all three, and end in "…".
fn head(state: AppState) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(super::ROW_SPACING)
        .whitespace_nowrap()
        .child(section_label("BALANCE").flex_none())
        .child(
            ui_text(
                move || state.selected.with(|chosen| balance_hint(chosen)),
                FONT_SIZE - 4.0,
                TEXT_FAINT,
            )
            .min_w(0.0_f32)
            .text_ellipsis(),
        )
        .child(div().flex_1())
        .child(
            mono_text(
                move || range_text(&AsOf::of(state.today.get())),
                FONT_SIZE - 2.0,
                TEXT_FAINT,
            )
            .flex_none(),
        )
}

/// The legend (shell.qml:805-847): a chip to each of the chart's lines, in
/// rows that wrap.
fn legend(shown: Shown) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(LEGEND_SPACING)
        .child(dyn_view(move || {
            let chips = shown.legend.get();
            untrack(|| fragment(chips.iter().map(legend_chip)))
        }))
}

/// A chip of the legend (shell.qml:811-845): the line's swatch, its name in
/// `textMuted` and where it ends in monospace, both 10 px (`fontSize - 3`).
fn legend_chip(chip: &LegendChip) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(CHIP_SPACING)
        .whitespace_nowrap()
        .child(
            div()
                .flex_none()
                .w(SWATCH_W)
                .h(SWATCH_H)
                .rounded(SWATCH_RADIUS)
                .bg(color(chip.swatch)),
        )
        .child(ui_text(chip.label.clone(), FONT_SIZE - 3.0, TEXT_MUTED))
        .child(mono_text(chip.end.clone(), FONT_SIZE - 3.0, chip.end_colour))
}

/// A chip to each scenario, in rows that wrap, under the chart; nothing,
/// taking no room, while the book has none (shell.qml:857-862).
fn scenarios(state: AppState, read: Read) -> Div {
    let named = memo(move || {
        read.scenarios.with(|answer| {
            listed(answer)
                .iter()
                .map(|scenario| (scenario.id, scenario.name.clone()))
                .collect::<Vec<(i64, String)>>()
        })
    });
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(SCENARIO_SPACING)
        .dyn_style(move |s| {
            if named.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(dyn_view(move || {
            let named = named.get();
            untrack(|| {
                fragment(
                    named
                        .into_iter()
                        .map(|(id, name)| scenario_chip(state, id, name)),
                )
            })
        }))
}

/// A scenario's chip: on while the projection counts it.
fn scenario_chip(state: AppState, id: i64, name: String) -> Div {
    let on = move || state.scenarios_on.with(|on| on.contains(&id));
    md3e::filter_chip(
        name,
        Binding::new(on, move |wanted: bool| {
            if wanted != untrack(on) {
                state.toggle_scenario(id);
            }
        }),
    )
}
