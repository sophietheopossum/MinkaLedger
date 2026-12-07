//! The overview: what shows while no panel is open (`!panelOpen`,
//! shell.qml:74-78, :533, :1035). ACCOUNTS at the left, 260 wide
//! ([`accounts`]), BALANCE beside it ([`balance`], its chart [`plot`]), and
//! UPCOMING under both, 150 high ([`upcoming`]): three boxes of `surface`
//! with a line of `line` around them, 12 apart (shell.qml:421, :534), each
//! with what it holds 10 inside its edge (shell.qml:546, :777, :1042).
//!
//! A click chooses which accounts the chart draws, a shift-click adds one
//! or takes it away, and Escape goes back to the totals ([`escape`]); a
//! right-click on an account copies its balance; a scenario's chip switches
//! it on or off, which asks the book again with it counted in the
//! projection and writes nothing (shell.qml:111-121).
//!
//! Two things in it write to the book. ACCOUNTS' "+ account" shows the new
//! account form under ACCOUNTS' name ([`new_account`], shell.qml:558-705).
//! A click on the row of a recurring payment's slot in UPCOMING opens that
//! occurrence in its editor, a card between the chart and UPCOMING
//! ([`occurrence`], shell.qml:1014-1021, :1068-1076), and while it is open
//! the chart is never shorter than [`CHART_LEAST_H`]: UPCOMING gives way.
//! The QML's "edit" in ACCOUNTS comes with the accounts' editor
//! (shell.qml:564-569).
//!
//! Every figure, colour and order shown is the model's (`crate::model`),
//! worked out from the core's replies, each read on its own ([`Read`]). A
//! reply that has not come is no rows, as the QML's start values are
//! (shell.qml:32, :70, :79, :87, :96). One that came and does not read is
//! said in `red` in each part that needs it, and the part draws what it can
//! from the others: the QML had no such answer to show.
//!
//! Sizes are logical pixels, and a size or a word that is the QML's has
//! its line in `shell.qml`, `modules/ForecastChart.qml` or
//! `modules/OccurrenceEditor.qml`.

mod accounts;
mod balance;
pub mod new_account;
pub mod occurrence;
mod plot;
#[cfg(test)]
mod tests;
mod upcoming;

use crate::model::Scales;
use crate::model::lines::{
    LegendChip, Line, SidebarRow, Sources, chart_account_ids, legend, sidebar,
};
use crate::model::reply::{self, Balance, Currency, History, Projection, Scenario, Unreadable};
use crate::model::upcoming::{UpcomingRow, group_upcoming};
use crate::state::{AppState, Panel};
use crate::theme::*;
use crate::today::AsOf;
use anti_webui::core::tree::with_doc;
use anti_webui::prelude::*;

/// Between the overview's boxes, across and down (shell.qml:421, :534).
pub const GAP: f32 = 12.0;
/// How far in from a box's edge what it holds starts (shell.qml:546, :777,
/// :1042). The box's line is the first pixel of it.
pub const INSIDE: f32 = 10.0;
/// ACCOUNTS' width (shell.qml:538) and UPCOMING's height (shell.qml:1034),
/// each its box's, line and all.
pub const ACCOUNTS_W: f32 = 260.0;
pub const UPCOMING_H: f32 = 150.0;
/// Between the parts of a row the QML lays out with a `RowLayout` it tells
/// no spacing (shell.qml:549, :780).
pub const ROW_SPACING: f32 = 5.0;
/// What the toolkit keeps at the right of a list that scrolls for its
/// scrollbar: the thumb is drawn in it, and a press in it takes the bar
/// (anti-webui-core's paint.rs, `scrollbars`, and ui.rs, `scrollbar_hit`).
pub const SCROLLBAR_ZONE: f32 = 12.0;
/// How high the balance chart's box is at least while the occurrence editor
/// is open: 60 for its lines (Sophie's pick, 7/12/2026), and the room the
/// chart keeps above them and for the dates under them
/// (`model::chart::PAD_TOP`, `PAD_BOTTOM`). UPCOMING gives way to it,
/// showing fewer rows, down to its name and one row (`upcoming`), and so
/// does ACCOUNTS beside it; the chart does not. The QML's chart had no least
/// height, and the editor's refusal, said in the card and in the header,
/// flattened it to a line at the window's first size.
pub const CHART_LEAST_H: f32 =
    60.0 + (crate::model::chart::PAD_TOP + crate::model::chart::PAD_BOTTOM) as f32;

/// A reply as the overview has it: not come yet, read, or not readable.
pub type Answer<T> = Option<Result<T, Unreadable>>;

/// The five replies the overview shows, each read from what the core
/// answered on its own. The sixth, `account.list`, is the accounts'
/// editor's (shell.qml:707-710).
#[derive(Clone, Copy)]
pub struct Read {
    pub balances: Memo<Answer<Vec<Balance>>>,
    pub history: Memo<Answer<Vec<History>>>,
    pub scenarios: Memo<Answer<Vec<Scenario>>>,
    pub currencies: Memo<Answer<Vec<Currency>>>,
    pub projection: Memo<Answer<Projection>>,
}

impl Read {
    pub fn of(state: AppState) -> Read {
        let loaded = state.loaded;
        Read {
            balances: memo(move || loaded.with(|l| l.balances.as_ref().map(reply::balances))),
            history: memo(move || loaded.with(|l| l.history.as_ref().map(reply::history))),
            scenarios: memo(move || loaded.with(|l| l.scenarios.as_ref().map(reply::scenarios))),
            currencies: memo(move || {
                loaded.with(|l| l.currencies.as_ref().map(reply::currencies))
            }),
            projection: memo(move || {
                loaded.with(|l| l.projection.as_ref().map(reply::projection))
            }),
        }
    }
}

/// What a list reply holds: nothing while it has not come or does not
/// read.
pub fn listed<T>(answer: &Answer<Vec<T>>) -> &[T] {
    match answer {
        Some(Ok(list)) => list,
        _ => &[],
    }
}

/// Why a reply did not read, if it did not.
fn fault<T>(answer: &Answer<T>) -> Option<Unreadable> {
    match answer {
        Some(Err(why)) => Some(why.clone()),
        _ => None,
    }
}

/// What the overview shows, worked out by the model from the replies, the
/// selection and the date, each again only when what it is made from
/// changes.
#[derive(Clone, Copy)]
pub struct Shown {
    /// Each currency's scale, or 2 for all before currency.list has
    /// answered (services/Money.qml:42-47).
    pub scales: Memo<Scales>,
    /// ACCOUNTS' rows (shell.qml:722-763).
    pub sidebar: Memo<Vec<SidebarRow>>,
    /// The chart's lines (`chartLines`, shell.qml:375-390).
    pub lines: Memo<Vec<Line>>,
    /// The legend over the chart (shell.qml:805-847).
    pub legend: Memo<Vec<LegendChip>>,
    /// UPCOMING's rows (`upcomingRows`, shell.qml:215-216).
    pub upcoming: Memo<Vec<UpcomingRow>>,
}

impl Shown {
    pub fn of(state: AppState, read: Read) -> Shown {
        let scales = memo(move || {
            read.currencies
                .with(|answer| Scales::of(listed(answer)))
        });
        let sidebar = memo(move || {
            let scales = scales.get();
            read.balances.with(|answer| sidebar(listed(answer), &scales))
        });
        let lines = memo(move || {
            let selected = state.selected.get();
            let window = AsOf::of(state.today.get());
            read.balances.with(|balances| {
                read.history.with(|history| {
                    read.projection.with(|projection| {
                        Sources {
                            window,
                            balances: listed(balances),
                            history: listed(history),
                            projected: projected(projection),
                        }
                        .chart_lines(&selected)
                    })
                })
            })
        });
        let legend = memo(move || {
            let selected = state.selected.get();
            let scales = scales.get();
            lines.with(|lines| legend(lines, &selected, &scales))
        });
        let upcoming = memo(move || {
            let selected = state.selected.get();
            let today = state.today.get();
            let scales = scales.get();
            read.balances.with(|balances| {
                read.projection.with(|projection| {
                    let charted = chart_account_ids(&selected, listed(balances));
                    let occurrences = match projection {
                        Some(Ok(projection)) => projection.occurrences.as_slice(),
                        _ => &[],
                    };
                    group_upcoming(occurrences, &charted, today, &scales)
                })
            })
        });
        Shown {
            scales,
            sidebar,
            lines,
            legend,
            upcoming,
        }
    }
}

/// The projection's balances, or none.
fn projected(answer: &Answer<Projection>) -> &[reply::BalancePoint] {
    match answer {
        Some(Ok(projection)) => &projection.balances,
        _ => &[],
    }
}

/// The overview, for the window's state. Its parts are built once, as the
/// window opens, and follow the state from then on. The occurrence editor
/// is under ACCOUNTS and BALANCE and over UPCOMING, across the window, and
/// takes no room while nothing is open in it.
pub fn overview(state: AppState) -> Div {
    let read = Read::of(state);
    let shown = Shown::of(state, read);
    // The chart's size and the height of the row it is in, once laid out,
    // in logical pixels: the row is the chart and what BALANCE holds besides.
    let (chart, row) = (signal(None::<(f32, f32)>), signal(None::<f32>));
    div()
        .flex_1()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .gap(GAP)
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_row()
                .gap(GAP)
                .on_resized(move |_, height| row.set_if_changed(Some(height)))
                // While the editor is open, never so short that the chart
                // is under its least height: as high as what BALANCE holds
                // besides the chart, which the chart's height does not
                // change, and that least height.
                .dyn_style(
                    move |s| match (state.editing.is_open(), row.get(), chart.get()) {
                        (true, Some(row), Some((_, chart))) => s.min_h(row - chart + CHART_LEAST_H),
                        _ => s,
                    },
                )
                .child(accounts::accounts(state, read, shown))
                .child(balance::balance(state, read, shown, chart)),
        )
        .child(occurrence::card(state, shown))
        .child(upcoming::upcoming(state, read, shown))
}

/// A box of the overview (shell.qml:537-547, :772-778, :1031-1043):
/// `surface`, with a line of `line` around it as its edge and what it holds
/// in a column 10 in from that edge, `spacing` apart. No corners are
/// rounded: the QML's are not.
fn boxed(spacing: f32) -> Div {
    div()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .gap(spacing)
        .p(INSIDE - 1.0)
        .bg(color(SURFACE))
        .border(1.0_f32)
        .border_color(color(LINE))
}

/// A list of `count()` rows `row_h` high, of which only those that show are
/// built (`virtual_list`). While it has more rows than room, and so a
/// scrollbar, its rows keep clear of the bar, or the figures at their right
/// end would be under its thumb. While every row fits there is no bar, and
/// the rows are as wide as the QML's, whose lists showed none
/// (shell.qml:722-727, :1052-1055). With room for less than one row it
/// shows none, where it would show a sliver of the first: ACCOUNTS under
/// the new account form, at the window's first size.
fn list(
    count: impl Fn() -> usize + Copy + 'static,
    row_h: f32,
    row: impl Fn(usize) -> Div + 'static,
) -> Div {
    // The list's height, once laid out, in logical pixels. It is the room
    // the list is given, whatever it shows.
    let height = signal(None::<f32>);
    let shown = move || {
        let scale = window_scale();
        let short = height.get().is_some_and(|h| scale.px(h) < scale.px(row_h));
        if short { 0 } else { count() }
    };
    virtual_list(shown, row_h, row)
        .on_resized(move |_, h| height.set_if_changed(Some(h)))
        .dyn_style(move |s| {
            // As the toolkit has it: the rows a whole number of pixels
            // apart (anti-webui-widgets' long.rs), against the room.
            let scale = window_scale();
            let overflows = height.get().is_some_and(|h| {
                i64::from(scale.px(row_h)) * shown() as i64 > i64::from(scale.px(h))
            });
            if overflows {
                s.pr(SCROLLBAR_ZONE)
            } else {
                s
            }
        })
}

/// What a box says of the replies it needs that did not read: a line each,
/// in `warnAmber` monospace as the header's error line is, and nothing,
/// taking no room, while every one reads.
fn faults(of: impl Fn() -> Vec<Option<Unreadable>> + 'static) -> Div {
    let said = memo(move || {
        of().into_iter()
            .flatten()
            .map(|why| format!("could not read {why}"))
            .collect::<Vec<String>>()
    });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .dyn_style(move |s| {
            if said.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(dyn_view(move || {
            let lines = said.get();
            untrack(|| fragment(lines.into_iter().map(|line| small_mono(line, WARN_AMBER))))
        }))
}

/// What Escape does in the window: on the overview, with accounts chosen,
/// it chooses none, so the chart draws the totals again (shell.qml:393-415).
/// Not while a field that is shown is being typed in, where Escape is the
/// field's; a field under a panel that is hidden keeps the focus it had,
/// and is not typed in (shell.qml:401-412). The key is the window's, and
/// nothing else has it.
pub fn escape(state: AppState, key: &KeyboardEvent) {
    if key.key != Key::Named(NamedKey::Escape) || key.is_default_prevented() {
        return;
    }
    if state.panel.get_untracked() != Panel::Overview
        || state.selected.with_untracked(Vec::is_empty)
        || typing()
    {
        return;
    }
    key.prevent_default();
    state.clear_selection();
}

/// Whether what has the focus is a field that is shown.
fn typing() -> bool {
    with_doc(|d| {
        d.state
            .focused
            .and_then(|id| d.get(id))
            .is_some_and(|node| node.visible && (node.is_edit() || node.is_editor()))
    })
}
