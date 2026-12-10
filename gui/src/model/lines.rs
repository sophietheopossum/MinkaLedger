//! The balance chart's lines (shell.qml:308-391), with the figures beside
//! and over it: the sidebar's balances (shell.qml:722-763) and what its copy
//! menu offers (shell.qml:45-53), the dates over the chart (shell.qml:798)
//! and the legend (shell.qml:805-847). And which accounts it draws: the
//! selection a click and a shift-click make (shell.qml:297-306), and what
//! BALANCE says of it (shell.qml:786-789).
//!
//! A line is an account's balance over the window: its history up to
//! today, a point on today, then its projection. The sidebar, the history
//! and the projection all stop at today, so they agree. A point of the
//! projection dated today comes after the history's and wins wherever the
//! last point of a day counts, since it counts what is due today; so the
//! chart's today can differ from the sidebar's.

use super::dates::dmy;
use super::reply::{Balance, BalancePoint, History, Point, Scenario};
use super::{Scales, total};
use crate::theme::{RED, SERIES_PALETTE, TEXT, TEXT_FAINT};
use crate::today::AsOf;
use chrono::NaiveDate;
use minka_ledger::money::Minor;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The accounts the chart draws (`chartAccountIds`, shell.qml:92-95): the
/// selection, or with none every open asset and liability, in the core's
/// order. UPCOMING lists the payments that touch them.
pub fn chart_account_ids(selected: &[i64], balances: &[Balance]) -> Vec<i64> {
    if !selected.is_empty() {
        return selected.to_vec();
    }
    balances
        .iter()
        .filter(|account| account.kind == "asset" || account.kind == "liability")
        .map(|account| account.account_id)
        .collect()
}

/// A line of the chart: what it is called, the kind of account and the
/// currency it is of, and its points in date order (shell.qml:339-344,
/// :372). Its balances are signed, as the core keeps them; the chart turns
/// a liability's over only to draw it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub label: String,
    pub kind: String,
    pub currency: String,
    pub points: Vec<Point>,
}

impl Line {
    /// Where it ends: its last point's balance (shell.qml:818-819,
    /// ForecastChart.qml:288). None for a line with no points.
    pub fn end(&self) -> Option<Minor> {
        self.points.last().map(|point| point.balance_minor)
    }
}

/// What the chart's lines are made of: the window's dates, and the three
/// replies the QML reads for them (`accounts`, `history` and
/// `projection.balances`, shell.qml:316-345). A reply that has not come is
/// an empty list, as the QML's start values are (shell.qml:32, :79, :87).
#[derive(Clone, Copy, Debug)]
pub struct Sources<'a> {
    pub window: AsOf,
    pub balances: &'a [Balance],
    pub history: &'a [History],
    pub projected: &'a [BalancePoint],
}

impl Sources<'_> {
    /// One account's line (`lineFor`, shell.qml:316-345): what it carried
    /// into the window, on the window's first day; each day it moved, up
    /// to today; a point on today, from its last history, unless the
    /// history or the projection has one there already; then each day the
    /// projection moves it, from today on.
    ///
    /// An account the balances do not have is named by its id, and takes
    /// its kind and currency from its history, or has none.
    pub fn line_for(&self, account_id: i64) -> Line {
        let AsOf {
            today,
            history_from,
            ..
        } = self.window;
        let mut points = Vec::new();
        let history = self.history.iter().find(|h| h.account_id == account_id);
        let mut held = history.map_or(0, |h| h.opening_minor);
        if let Some(history) = history {
            // A movement on the window's first day is a point, not part of
            // what was carried in.
            if history
                .points
                .first()
                .is_none_or(|point| point.on != history_from)
            {
                points.push(Point {
                    on: history_from,
                    balance_minor: history.opening_minor,
                });
            }
            for point in &history.points {
                if point.on >= history_from && point.on <= today {
                    points.push(*point);
                    held = point.balance_minor;
                }
            }
        }
        let projected: Vec<&BalancePoint> = self
            .projected
            .iter()
            .filter(|b| b.account_id == account_id && b.on >= today)
            .collect();
        if projected.first().is_none_or(|b| b.on != today)
            && points.last().is_none_or(|point| point.on != today)
        {
            points.push(Point {
                on: today,
                balance_minor: held,
            });
        }
        points.extend(projected.iter().map(|b| Point {
            on: b.on,
            balance_minor: b.balance_minor,
        }));
        let account = self.balances.iter().find(|a| a.account_id == account_id);
        let (kind, currency) = match (account, history) {
            (Some(account), _) => (account.kind.clone(), account.currency.clone()),
            (None, Some(history)) => (history.kind.clone(), history.currency.clone()),
            (None, None) => (String::new(), String::new()),
        };
        Line {
            label: account.map_or_else(|| account_id.to_string(), |a| a.name.clone()),
            kind,
            currency,
            points,
        }
    }

    /// The chart's lines (`chartLines`, shell.qml:375-390). With accounts
    /// selected, a line to each, in the selection's order. With none, the
    /// totals: all assets, then total liabilities, each a line to a
    /// currency in the order of their codes, since amounts of two
    /// currencies never add up.
    pub fn chart_lines(&self, selected: &[i64]) -> Vec<Line> {
        if !selected.is_empty() {
            return selected.iter().map(|&id| self.line_for(id)).collect();
        }
        let mut lines = Vec::new();
        for (kind, label) in [("asset", "all assets"), ("liability", "total liabilities")] {
            let mut by_currency: BTreeMap<&str, Vec<Line>> = BTreeMap::new();
            for account in self.balances.iter().filter(|a| a.kind == kind) {
                by_currency
                    .entry(account.currency.as_str())
                    .or_default()
                    .push(self.line_for(account.account_id));
            }
            for (currency, members) in by_currency {
                lines.push(sum_lines(&members, label, currency, kind));
            }
        }
        lines
    }
}

/// Lines added up (`sumLines`, shell.qml:350-373): a point on every date any
/// of them has one, the sum of each one's latest balance. A balance carries
/// forward between its own points, so this is what all of them held that
/// day; a line counts as nothing before its first point, and of two points
/// a line has on one day, the later counts. The sum is [`total`]'s.
pub fn sum_lines(members: &[Line], label: &str, currency: &str, kind: &str) -> Line {
    let mut dates = BTreeSet::new();
    let by_date: Vec<HashMap<NaiveDate, Minor>> = members
        .iter()
        .map(|member| {
            let mut mine = HashMap::new();
            for point in &member.points {
                dates.insert(point.on);
                mine.insert(point.on, point.balance_minor);
            }
            mine
        })
        .collect();
    let mut latest: Vec<Minor> = vec![0; members.len()];
    let points = dates
        .into_iter()
        .map(|on| {
            for (held, mine) in latest.iter_mut().zip(&by_date) {
                if let Some(balance) = mine.get(&on) {
                    *held = *balance;
                }
            }
            Point {
                on,
                balance_minor: total(latest.iter().copied()),
            }
        })
        .collect();
    Line {
        label: label.to_owned(),
        kind: kind.to_owned(),
        currency: currency.to_owned(),
        points,
    }
}

/// The currency of a line that carries none (`chartCurrency`,
/// shell.qml:391): the first line's, or GBP with no lines.
pub fn chart_currency(lines: &[Line]) -> &str {
    lines.first().map_or("GBP", |line| line.currency.as_str())
}

/// The dates over the chart: where its history starts and where its
/// projection ends (shell.qml:798), as the window shows a date.
pub fn range_text(window: &AsOf) -> String {
    format!("{}  to  {}", dmy(window.history_from), dmy(window.horizon))
}

/// An account in the sidebar (shell.qml:739-752): its name, and its
/// balance as of today, written at its currency's scale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarRow {
    pub account_id: i64,
    pub name: String,
    pub figure: String,
    /// Red below zero, which an income or a liability usually is
    /// (shell.qml:749).
    pub figure_colour: u32,
}

/// The sidebar: every open account, in the core's order, by kind and then
/// name (shell.qml:722-763).
pub fn sidebar(balances: &[Balance], scales: &Scales) -> Vec<SidebarRow> {
    balances
        .iter()
        .map(|account| SidebarRow {
            account_id: account.account_id,
            name: account.name.clone(),
            figure: scales.format(account.balance_minor, &account.currency),
            figure_colour: if account.balance_minor < 0 { RED } else { TEXT },
        })
        .collect()
}

/// A chip of the legend over the chart (shell.qml:811-845): the line's
/// swatch, its name and where it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegendChip {
    /// The line's colour, by its place in the palette; red when it is the
    /// only line and ends below zero, as the chart draws it
    /// (shell.qml:825-829).
    pub swatch: u32,
    /// Its name, with its currency after it when there are several lines,
    /// or totals (shell.qml:832-834).
    pub label: String,
    /// Its last point's balance, or 0 for a line with none
    /// (shell.qml:818-819).
    pub end_minor: Minor,
    /// That, written at the currency's scale (shell.qml:840).
    pub end: String,
    /// Red below zero, faint otherwise (shell.qml:841).
    pub end_colour: u32,
}

/// The legend: a chip to a line (shell.qml:806-847). `selected` is the
/// selection the lines were made for.
pub fn legend(lines: &[Line], selected: &[i64], scales: &Scales) -> Vec<LegendChip> {
    let named = lines.len() > 1 || selected.is_empty();
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let end_minor = line.end().unwrap_or(0);
            LegendChip {
                swatch: if lines.len() == 1 && end_minor < 0 {
                    RED
                } else {
                    SERIES_PALETTE[i % SERIES_PALETTE.len()]
                },
                label: if named {
                    format!("{} · {}", line.label, line.currency)
                } else {
                    line.label.clone()
                },
                end_minor,
                end: scales.format(end_minor, &line.currency),
                end_colour: if end_minor < 0 { RED } else { TEXT_FAINT },
            }
        })
        .collect()
}

/// `list` with `id` taken out, or put at its end when it is not in it:
/// what a shift-click does to the selection (`pickAccount`,
/// shell.qml:300-305), and what a scenario's chip does to the scenarios
/// that are on (`toggleScenario`, shell.qml:114-119).
pub fn toggled(list: &[i64], id: i64) -> Vec<i64> {
    let mut next = list.to_vec();
    match next.iter().position(|&had| had == id) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(id),
    }
    next
}

/// The selection after a click on account `id` (`pickAccount`,
/// shell.qml:297-306): that account alone, or, for a shift-click
/// (`extend`), the selection with it added at the end or taken out.
pub fn picked(selected: &[i64], id: i64, extend: bool) -> Vec<i64> {
    if extend {
        toggled(selected, id)
    } else {
        vec![id]
    }
}

/// The selection once the balances have been read again: an account that
/// went away takes its selection with it (shell.qml:140-143).
pub fn kept(selected: &[i64], balances: &[Balance]) -> Vec<i64> {
    selected
        .iter()
        .copied()
        .filter(|id| balances.iter().any(|account| account.account_id == *id))
        .collect()
}

/// The scenarios on once `scenario.list` has been read again: one the
/// book no longer has goes, as an account that went takes its selection
/// with it ([`kept`]).
pub fn still_on(on: &[i64], scenarios: &[Scenario]) -> Vec<i64> {
    on.iter()
        .copied()
        .filter(|id| scenarios.iter().any(|scenario| scenario.id == *id))
        .collect()
}

/// What BALANCE says beside its name: how the selection is made, or how it
/// is changed and left (shell.qml:786-789).
pub fn balance_hint(selected: &[i64]) -> &'static str {
    if selected.is_empty() {
        "totals · click an account, shift-click for more"
    } else {
        "shift-click to add or remove, Esc for totals"
    }
}

/// What the copy menu of an account offers (`copyMenuForms`,
/// shell.qml:45-53): its balance as the sidebar writes it, for a
/// spreadsheet's cell; with its currency, for a chat; and after its name,
/// for notes. Each item shows the text it copies.
pub fn copy_forms(account: &Balance, scales: &Scales) -> [String; 3] {
    let amount = scales.format(account.balance_minor, &account.currency);
    let with_code = format!("{amount} {}", account.currency);
    let named = format!("{}  {with_code}", account.name);
    [amount, with_code, named]
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::tests::scales;
    use crate::theme::{OK_GREEN, PURPLE};
    use crate::today::tests::day;

    pub(crate) fn window() -> AsOf {
        AsOf::of(day(2026, 12, 5))
    }

    pub(crate) fn balance(
        id: i64,
        name: &str,
        kind: &str,
        currency: &str,
        minor: Minor,
    ) -> Balance {
        Balance {
            account_id: id,
            name: name.into(),
            kind: kind.into(),
            currency: currency.into(),
            balance_minor: minor,
        }
    }

    pub(crate) fn point(on: NaiveDate, minor: Minor) -> Point {
        Point {
            on,
            balance_minor: minor,
        }
    }

    fn history(id: i64, kind: &str, currency: &str, opening: Minor, points: &[Point]) -> History {
        History {
            account_id: id,
            name: format!("account {id}"),
            kind: kind.into(),
            currency: currency.into(),
            opening_minor: opening,
            points: points.to_vec(),
        }
    }

    fn projected(id: i64, on: NaiveDate, minor: Minor) -> BalancePoint {
        BalancePoint {
            account_id: id,
            account: format!("account {id}"),
            currency: "GBP".into(),
            on,
            balance_minor: minor,
        }
    }

    fn line(label: &str, kind: &str, currency: &str, points: &[Point]) -> Line {
        Line {
            label: label.into(),
            kind: kind.into(),
            currency: currency.into(),
            points: points.to_vec(),
        }
    }

    fn current() -> Balance {
        balance(1, "Current", "asset", "GBP", 149_101)
    }

    #[test]
    fn a_line_starts_on_the_windows_first_day_with_what_was_carried_in() {
        // shell.qml:318-329, :333-335: the opening on history_from, each
        // movement, then today from the last of them.
        let balances = [current()];
        let history = [history(
            1,
            "asset",
            "GBP",
            1_000,
            &[
                point(day(2026, 11, 1), 151_000),
                point(day(2026, 12, 4), 149_101),
            ],
        )];
        let sources = Sources {
            window: window(),
            balances: &balances,
            history: &history,
            projected: &[],
        };
        assert_eq!(
            sources.line_for(1),
            line(
                "Current",
                "asset",
                "GBP",
                &[
                    point(day(2025, 12, 5), 1_000),
                    point(day(2026, 11, 1), 151_000),
                    point(day(2026, 12, 4), 149_101),
                    point(day(2026, 12, 5), 149_101),
                ]
            )
        );
    }

    #[test]
    fn a_movement_on_the_windows_first_day_is_a_point_and_not_an_opening() {
        // shell.qml:321-323.
        let history = [history(
            1,
            "asset",
            "GBP",
            1_000,
            &[point(day(2025, 12, 5), 2_000)],
        )];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &history,
            projected: &[],
        };
        assert_eq!(
            sources.line_for(1).points,
            [
                point(day(2025, 12, 5), 2_000),
                point(day(2026, 12, 5), 2_000),
            ]
        );
    }

    #[test]
    fn the_projection_follows_today_and_what_of_it_is_before_today_is_left_out() {
        // shell.qml:331-337.
        let history = [history(
            1,
            "asset",
            "GBP",
            0,
            &[point(day(2026, 12, 4), 300)],
        )];
        let projected = [
            projected(1, day(2026, 12, 4), 999),
            projected(2, day(2026, 12, 9), 777),
            projected(1, day(2026, 12, 9), 250),
            projected(1, day(2027, 1, 1), 100),
        ];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &history,
            projected: &projected,
        };
        assert_eq!(
            sources.line_for(1).points,
            [
                point(day(2025, 12, 5), 0),
                point(day(2026, 12, 4), 300),
                point(day(2026, 12, 5), 300),
                point(day(2026, 12, 9), 250),
                point(day(2027, 1, 1), 100),
            ]
        );
    }

    #[test]
    fn a_projected_point_on_today_takes_the_place_of_todays_point() {
        // shell.qml:333-335: it counts what is due today.
        let history = [history(
            1,
            "asset",
            "GBP",
            0,
            &[point(day(2026, 12, 4), 300)],
        )];
        let projected = [projected(1, day(2026, 12, 5), 200)];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &history,
            projected: &projected,
        };
        assert_eq!(
            sources.line_for(1).points,
            [
                point(day(2025, 12, 5), 0),
                point(day(2026, 12, 4), 300),
                point(day(2026, 12, 5), 200),
            ]
        );
    }

    #[test]
    fn a_history_point_on_today_is_not_repeated_and_a_projected_one_comes_after_it() {
        // shell.qml:333-337: two points on today, the history's first.
        let history = [history(
            1,
            "asset",
            "GBP",
            0,
            &[point(day(2026, 12, 5), 300)],
        )];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &history,
            projected: &[],
        };
        assert_eq!(
            sources.line_for(1).points,
            [point(day(2025, 12, 5), 0), point(day(2026, 12, 5), 300),]
        );
        let projected = [projected(1, day(2026, 12, 5), 200)];
        let sources = Sources {
            projected: &projected,
            ..sources
        };
        assert_eq!(
            sources.line_for(1).points,
            [
                point(day(2025, 12, 5), 0),
                point(day(2026, 12, 5), 300),
                point(day(2026, 12, 5), 200),
            ]
        );
    }

    #[test]
    fn an_account_with_no_history_starts_today_at_zero() {
        // shell.qml:319, :333-335.
        let projected = [projected(1, day(2026, 12, 9), 500)];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &[],
            projected: &projected,
        };
        assert_eq!(
            sources.line_for(1).points,
            [point(day(2026, 12, 5), 0), point(day(2026, 12, 9), 500),]
        );
    }

    #[test]
    fn an_account_the_balances_do_not_have_is_named_by_its_id() {
        // shell.qml:338-343: the kind and currency from its history, else
        // none.
        let history = [history(7, "liability", "EUR", -50, &[])];
        let sources = Sources {
            window: window(),
            balances: &[current()],
            history: &history,
            projected: &[],
        };
        let hidden = sources.line_for(7);
        assert_eq!(
            (
                hidden.label.as_str(),
                hidden.kind.as_str(),
                hidden.currency.as_str()
            ),
            ("7", "liability", "EUR")
        );
        assert_eq!(
            hidden.points,
            [point(day(2025, 12, 5), -50), point(day(2026, 12, 5), -50)]
        );
        let unknown = sources.line_for(8);
        assert_eq!(
            (
                unknown.label.as_str(),
                unknown.kind.as_str(),
                unknown.currency.as_str()
            ),
            ("8", "", "")
        );
        assert_eq!(unknown.points, [point(day(2026, 12, 5), 0)]);
    }

    #[test]
    fn lines_added_up_carry_each_balance_forward_and_count_one_as_nothing_before_it_starts() {
        // shell.qml:350-373.
        let a = line(
            "a",
            "asset",
            "GBP",
            &[point(day(2026, 1, 1), 100), point(day(2026, 1, 3), 300)],
        );
        let b = line(
            "b",
            "asset",
            "GBP",
            &[point(day(2026, 1, 2), 20), point(day(2026, 1, 3), 40)],
        );
        assert_eq!(
            sum_lines(&[a, b], "all assets", "GBP", "asset"),
            line(
                "all assets",
                "asset",
                "GBP",
                &[
                    point(day(2026, 1, 1), 100),
                    point(day(2026, 1, 2), 120),
                    point(day(2026, 1, 3), 340),
                ]
            )
        );
    }

    #[test]
    fn of_two_points_a_line_has_on_one_day_the_sum_takes_the_later() {
        // shell.qml:357: `mine[p.on]` is written over, so the projection's
        // point on today wins.
        let a = line(
            "a",
            "asset",
            "GBP",
            &[point(day(2026, 12, 5), 300), point(day(2026, 12, 5), 200)],
        );
        assert_eq!(
            sum_lines(&[a], "t", "GBP", "asset").points,
            [point(day(2026, 12, 5), 200)]
        );
    }

    #[test]
    fn no_lines_add_up_to_a_line_with_no_points() {
        // shell.qml:350-373: no dates, no points.
        assert_eq!(
            sum_lines(&[], "all assets", "EUR", "asset"),
            line("all assets", "asset", "EUR", &[])
        );
    }

    #[test]
    fn a_sum_past_i64s_ends_stops_at_the_end() {
        // shell.qml:364-369 added in doubles. Far past 2^53, where those
        // had long lost the unit, the sum stops at i64's end (`total`).
        let big = line("a", "asset", "BTC", &[point(day(2026, 1, 1), i64::MAX)]);
        let more = line("b", "asset", "BTC", &[point(day(2026, 1, 1), 5)]);
        assert_eq!(
            sum_lines(&[big, more], "t", "BTC", "asset").points[0].balance_minor,
            i64::MAX
        );
    }

    #[test]
    fn the_selection_is_a_line_to_an_account_in_its_order() {
        // shell.qml:376-377.
        let balances = [current(), balance(7, "Card", "liability", "GBP", -12_000)];
        let sources = Sources {
            window: window(),
            balances: &balances,
            history: &[],
            projected: &[],
        };
        let lines = sources.chart_lines(&[7, 1]);
        assert_eq!(lines, [sources.line_for(7), sources.line_for(1)]);
        assert_eq!(lines[0].label, "Card");
    }

    #[test]
    fn the_totals_are_assets_then_liabilities_a_line_to_a_currency_in_the_order_of_their_codes() {
        // shell.qml:378-389: never across currencies, and only assets and
        // liabilities.
        let balances = [
            balance(1, "Current", "asset", "GBP", 300),
            balance(2, "Travel card", "asset", "EUR", 50),
            balance(3, "Savings", "asset", "GBP", 1_000),
            balance(4, "Card", "liability", "GBP", -120),
            balance(5, "Salary", "income", "GBP", -2_500),
            balance(6, "Opening balances (GBP)", "equity", "GBP", -1_300),
        ];
        let history = [
            history(1, "asset", "GBP", 0, &[point(day(2026, 11, 1), 300)]),
            history(3, "asset", "GBP", 0, &[point(day(2026, 11, 2), 1_000)]),
        ];
        let projected = [projected(1, day(2026, 12, 9), 250)];
        let sources = Sources {
            window: window(),
            balances: &balances,
            history: &history,
            projected: &projected,
        };
        let lines = sources.chart_lines(&[]);
        assert_eq!(
            lines
                .iter()
                .map(|l| (l.label.as_str(), l.kind.as_str(), l.currency.as_str()))
                .collect::<Vec<_>>(),
            [
                ("all assets", "asset", "EUR"),
                ("all assets", "asset", "GBP"),
                ("total liabilities", "liability", "GBP"),
            ]
        );
        assert_eq!(
            lines[1].points,
            [
                point(day(2025, 12, 5), 0),
                point(day(2026, 11, 1), 300),
                point(day(2026, 11, 2), 1_300),
                point(day(2026, 12, 5), 1_300),
                point(day(2026, 12, 9), 1_250),
            ]
        );
        assert_eq!(
            lines[1],
            sum_lines(
                &[sources.line_for(1), sources.line_for(3)],
                "all assets",
                "GBP",
                "asset"
            )
        );
        // With no history, a line from today.
        assert_eq!(lines[2].points, [point(day(2026, 12, 5), 0)]);
    }

    #[test]
    fn with_no_accounts_there_are_no_totals() {
        // shell.qml:380-389.
        let sources = Sources {
            window: window(),
            balances: &[],
            history: &[],
            projected: &[],
        };
        assert_eq!(sources.chart_lines(&[]), []);
    }

    #[test]
    fn the_charted_accounts_are_the_selection_or_every_asset_and_liability() {
        // shell.qml:92-95.
        let balances = [
            balance(4, "Card", "liability", "GBP", -120),
            balance(5, "Salary", "income", "GBP", -2_500),
            balance(1, "Current", "asset", "GBP", 300),
            balance(9, "Conversion:GBP", "conversion", "GBP", 0),
        ];
        assert_eq!(chart_account_ids(&[], &balances), [4, 1]);
        assert_eq!(chart_account_ids(&[5, 9], &balances), [5, 9]);
        assert_eq!(chart_account_ids(&[], &[]), [0_i64; 0]);
    }

    #[test]
    fn the_charts_currency_is_its_first_lines_or_gbp() {
        // shell.qml:391.
        assert_eq!(chart_currency(&[]), "GBP");
        let lines = [
            line("a", "asset", "EUR", &[]),
            line("b", "asset", "GBP", &[]),
        ];
        assert_eq!(chart_currency(&lines), "EUR");
    }

    #[test]
    fn the_dates_over_the_chart_are_a_year_back_to_a_year_on() {
        // shell.qml:798, with the dates of today.rs, written d/M/yyyy.
        assert_eq!(range_text(&window()), "5/12/2025  to  5/12/2027");
        assert_eq!(
            range_text(&AsOf::of(day(2028, 2, 29))),
            "1/3/2027  to  1/3/2029"
        );
    }

    #[test]
    fn a_sidebar_figure_is_written_at_its_scale_and_red_below_zero() {
        // shell.qml:748-749.
        let balances = [
            balance(1, "Current", "asset", "GBP", 303_851),
            balance(4, "Card", "liability", "GBP", -12_000),
            balance(8, "Yen", "asset", "JPY", 5_000),
            balance(9, "Empty", "asset", "GBP", 0),
        ];
        let rows = sidebar(&balances, &scales(&[("GBP", 2), ("JPY", 0)]));
        assert_eq!(
            rows.iter()
                .map(|r| (r.name.as_str(), r.figure.as_str(), r.figure_colour))
                .collect::<Vec<_>>(),
            [
                ("Current", "3038.51", TEXT),
                ("Card", "-120.00", RED),
                ("Yen", "5000", TEXT),
                ("Empty", "0.00", TEXT),
            ]
        );
        assert_eq!(rows[1].account_id, 4);
    }

    #[test]
    fn the_legend_names_the_currency_with_totals_and_with_several_lines() {
        // shell.qml:832-834.
        let one = [line(
            "Current",
            "asset",
            "GBP",
            &[point(day(2026, 12, 5), 1)],
        )];
        let two = [
            one[0].clone(),
            line("Card", "liability", "GBP", &[point(day(2026, 12, 5), -1)]),
        ];
        let labels = |lines: &[Line], selected: &[i64]| -> Vec<String> {
            legend(lines, selected, &Scales::default())
                .into_iter()
                .map(|chip| chip.label)
                .collect()
        };
        assert_eq!(labels(&one, &[]), ["Current · GBP"]);
        assert_eq!(labels(&one, &[1]), ["Current"]);
        assert_eq!(labels(&two, &[1, 4]), ["Current · GBP", "Card · GBP"]);
    }

    #[test]
    fn a_legend_swatch_is_red_only_for_a_lone_line_that_ends_below_zero() {
        // shell.qml:825-829.
        let owing = line("Card", "liability", "GBP", &[point(day(2026, 12, 5), -1)]);
        let holding = line("Current", "asset", "GBP", &[point(day(2026, 12, 5), 1)]);
        let swatches = |lines: &[Line]| -> Vec<u32> {
            legend(lines, &[1], &Scales::default())
                .into_iter()
                .map(|chip| chip.swatch)
                .collect()
        };
        assert_eq!(swatches(std::slice::from_ref(&owing)), [RED]);
        assert_eq!(swatches(std::slice::from_ref(&holding)), [OK_GREEN]);
        assert_eq!(swatches(&[holding, owing]), [OK_GREEN, PURPLE]);
        // Seven lines: the palette's six, then round again.
        let many: Vec<Line> = (0..7).map(|_| line("x", "asset", "GBP", &[])).collect();
        assert_eq!(swatches(&many)[5..], [SERIES_PALETTE[5], SERIES_PALETTE[0]]);
    }

    #[test]
    fn a_legend_says_where_a_line_ends_red_below_zero_and_0_for_a_line_with_no_points() {
        // shell.qml:818-819, :840-841.
        let lines = [
            line(
                "Card",
                "liability",
                "GBP",
                &[point(day(2026, 12, 5), -1), point(day(2027, 1, 1), -12_345)],
            ),
            line("Current", "asset", "JPY", &[point(day(2026, 12, 5), 7)]),
            line("New", "asset", "GBP", &[]),
        ];
        let chips = legend(&lines, &[], &scales(&[("GBP", 2), ("JPY", 0)]));
        assert_eq!(
            chips
                .iter()
                .map(|c| (c.end_minor, c.end.as_str(), c.end_colour))
                .collect::<Vec<_>>(),
            [
                (-12_345, "-123.45", RED),
                (7, "7", TEXT_FAINT),
                (0, "0.00", TEXT_FAINT)
            ]
        );
    }

    #[test]
    fn when_the_date_turns_todays_point_and_the_window_move_with_it() {
        // shell.qml:193-202, with today.rs's rule: everything is as of the
        // new day, the history still being the one asked the day before.
        let history = [history(
            1,
            "asset",
            "GBP",
            0,
            &[point(day(2026, 12, 4), 300)],
        )];
        let projected = [projected(1, day(2026, 12, 6), 280)];
        let on = |today| Sources {
            window: AsOf::of(today),
            balances: &[],
            history: &history,
            projected: &projected,
        };
        assert_eq!(
            on(day(2026, 12, 5)).line_for(1).points,
            [
                point(day(2025, 12, 5), 0),
                point(day(2026, 12, 4), 300),
                point(day(2026, 12, 5), 300),
                point(day(2026, 12, 6), 280),
            ]
        );
        // The next day: the window's first day moves on, and the projection
        // has a point on the new today, which takes today's place.
        assert_eq!(
            on(day(2026, 12, 6)).line_for(1).points,
            [
                point(day(2025, 12, 6), 0),
                point(day(2026, 12, 4), 300),
                point(day(2026, 12, 6), 280),
            ]
        );
    }

    #[test]
    fn a_click_picks_one_account_and_a_shift_click_adds_or_takes_one_away() {
        // shell.qml:297-306.
        assert_eq!(picked(&[], 4, false), [4]);
        assert_eq!(picked(&[1, 4], 7, false), [7]);
        assert_eq!(picked(&[1, 4], 4, false), [4]);
        // Added at the end, so the chart's lines are in the order picked.
        assert_eq!(picked(&[4], 1, true), [4, 1]);
        assert_eq!(picked(&[4, 1, 9], 1, true), [4, 9]);
        assert_eq!(picked(&[4], 4, true), [0_i64; 0]);
        assert_eq!(picked(&[], 4, true), [4]);
        // A chip does the same to the scenarios that are on
        // (shell.qml:114-119).
        assert_eq!(toggled(&[2], 5), [2, 5]);
        assert_eq!(toggled(&[2, 5], 2), [5]);
    }

    #[test]
    fn an_account_that_went_away_leaves_the_selection() {
        // shell.qml:140-143, in the selection's order.
        let balances = [current(), balance(7, "Card", "liability", "GBP", -12_000)];
        assert_eq!(kept(&[7, 3, 1], &balances), [7, 1]);
        assert_eq!(kept(&[3], &balances), [0_i64; 0]);
        assert_eq!(kept(&[1, 7], &[]), [0_i64; 0]);
    }

    #[test]
    fn balance_says_how_to_choose_and_how_to_go_back_to_the_totals() {
        // shell.qml:786-789.
        assert_eq!(
            balance_hint(&[]),
            "totals · click an account, shift-click for more"
        );
        assert_eq!(
            balance_hint(&[1]),
            "shift-click to add or remove, Esc for totals"
        );
    }

    #[test]
    fn the_copy_menu_offers_the_amount_with_its_code_and_named() {
        // shell.qml:45-53: Money.format, the same text with " " and the
        // code, and the name with two spaces before that.
        let scales = scales(&[("GBP", 2), ("JPY", 0)]);
        assert_eq!(
            copy_forms(&balance(1, "Current", "asset", "GBP", 303_851), &scales),
            ["3038.51", "3038.51 GBP", "Current  3038.51 GBP"]
        );
        assert_eq!(
            copy_forms(&balance(7, "Card", "liability", "GBP", -12_000), &scales),
            ["-120.00", "-120.00 GBP", "Card  -120.00 GBP"]
        );
        assert_eq!(
            copy_forms(&balance(8, "Yen", "asset", "JPY", 12_345), &scales),
            ["12345", "12345 JPY", "Yen  12345 JPY"]
        );
    }
}
