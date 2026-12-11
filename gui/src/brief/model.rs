//! What the brief asks and what it makes of the answer
//! (modules/AnalysisPanel.qml): the question, the accounts that moved
//! against their usual month, the account whose projected balance goes
//! lowest, and each line the panel shows, in its words and colours.
//! Nothing here draws or asks the core.
//!
//! The core does the arithmetic (AnalysisPanel.qml:7-17): the figures are
//! its own, as it wrote them, so that what Sophie reads here and what a
//! model is handed on the clipboard are the same numbers. Only what the
//! panel shows of them is chosen here, and their dates are written as the
//! window writes a date, 7/12/2026, where the clipboard keeps the core's.

use crate::kit::messages::n;
use crate::model::dates::{dmy, shown_in};
use crate::model::reply::{Committed, HistoryWindow, Lowest, Usual};
use crate::theme::*;
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// How many complete months the brief looks back over (:52).
pub const MONTHS: u32 = 6;

/// What a change against the usual month has to be, in minor units, for
/// an account to be listed, and how many are listed at most: a list of
/// everything that stayed the same is a list nobody reads (:65-72).
pub const SMALLEST_CHANGE: u64 = 500;
pub const CHANGES_AT_MOST: usize = 6;

/// Fewer months than this behind a usual month are said, as no baseline
/// (:296-297).
pub const FEW_MONTHS: i64 = 3;

/// The head's buttons (:128-137).
pub const REFRESH: &str = "Refresh";
pub const COPY: &str = "Copy for a model";
/// What the snackbar says once the brief is on the clipboard (:135).
pub const COPIED: &str = "the brief is on the clipboard — paste it into a chat";

/// The tiles' titles, and what they say of nothing (:163, :170, :180,
/// :200, :208).
pub const COMMITTED: &str = "COMMITTED EACH MONTH";
pub const NOTHING_RECURRING: &str = "nothing recurring recorded";
pub const NO_SERIES: &str =
    "a 4-weekly payment is not a monthly one — the core expands the real rule";
pub const LOWEST: &str = "LOWEST PROJECTED BALANCE";
pub const NOTHING_SCHEDULED: &str = "nothing scheduled in the window";
/// The two lists' titles (:234, :309).
pub const AGAINST_THE_USUAL: &str = "AGAINST THE USUAL MONTH";
pub const CANNOT_TELL: &str = "WHAT THIS CANNOT TELL YOU";

/// What the brief asks, as of `today` (:52).
pub fn params(today: NaiveDate) -> Value {
    json!({ "as_of": iso(today), "months": MONTHS })
}

/// The head's third button (:138-142), which says the kit's "Saving…"
/// while the brief is written.
pub const SAVE: &str = "Save…";

/// The chooser's title (:84); its filter is the kit's JSON one (:87).
pub const SAVE_TITLE: &str = "Save the brief";

/// The name the chooser suggests, as of `today`. The QML's suggested none,
/// and added ".json" to a name typed without it (:85); the portal's adds
/// nothing, so the name it starts with carries it.
pub fn save_name(today: NaiveDate) -> String {
    format!("minka-ledger-brief-{}.json", iso(today))
}

/// What saving sends: the brief as of `today`, over [`MONTHS`], for the
/// core to write to `path` itself, so that the file is what a model is
/// given (:93-97).
pub fn save_params(today: NaiveDate, path: &str) -> Value {
    json!({ "as_of": iso(today), "months": MONTHS, "path": path })
}

/// What saving says once the core wrote the file (:98).
pub fn written_to(path: &str) -> String {
    format!("written to {path}")
}

/// What still works while no chooser can be used.
pub const WITHOUT_A_CHOOSER: &str = "\"Copy for a model\" still puts the brief on the clipboard.";

/// The expense accounts whose latest month is at least
/// [`SMALLEST_CHANGE`] from their usual one, either way, in the core's
/// order, which is the largest change first, [`CHANGES_AT_MOST`] at most
/// (:65-72).
pub fn changes(usual: &[Usual]) -> Vec<Usual> {
    usual
        .iter()
        .filter(|account| {
            account.kind == "expense" && account.deviation_minor.unsigned_abs() >= SMALLEST_CHANGE
        })
        .take(CHANGES_AT_MOST)
        .cloned()
        .collect()
}

/// The account whose projected balance goes lowest, in minor units, the
/// first of those that go equally low; none when nothing moves before the
/// horizon (:73-80).
pub fn lowest(accounts: &[Lowest]) -> Option<&Lowest> {
    accounts.iter().fold(None, |worst: Option<&Lowest>, account| match worst {
        Some(worst) if worst.lowest_minor <= account.lowest_minor => Some(worst),
        _ => Some(account),
    })
}

/// The window looked back over, in the head: "1/6/2026 to 30/11/2026  ·
/// 6 complete months" (:117-127). The QML wrote "1 complete months".
pub fn window_line(window: &HistoryWindow) -> String {
    format!(
        "{} to {}  ·  {}",
        dmy(window.from),
        dmy(window.to),
        n(window.complete_months_with_data, "complete month", "complete months")
    )
}

/// What recurs each month, each currency's amount and code three spaces
/// apart, in `text`, or that nothing is, in `warnAmber` (:168-175).
pub fn committed_line(committed: &[Committed]) -> (String, u32) {
    if committed.is_empty() {
        return (NOTHING_RECURRING.to_owned(), WARN_AMBER);
    }
    let amounts: Vec<String> = committed
        .iter()
        .map(|c| format!("{} {}", c.amount_decimal, c.currency))
        .collect();
    (amounts.join("   "), TEXT)
}

/// Under it, how many recurring payments that is, or why a monthly figure
/// is not a guess (:176-184).
pub fn series_line(series: usize) -> String {
    if series > 0 {
        format!("{series} series, expanded over the next 12 months")
    } else {
        NO_SERIES.to_owned()
    }
}

/// How low the lowest goes, and on which day, `red` below zero as money
/// below zero is, `text` otherwise; or that nothing moves before the
/// horizon (:205-213).
pub fn lowest_line(lowest: Option<&Lowest>) -> (String, u32) {
    match lowest {
        Some(lowest) => (
            format!("{}  on {}", lowest.lowest_decimal, dmy(lowest.lowest_on)),
            if lowest.lowest_minor < 0 { RED } else { TEXT },
        ),
        None => (NOTHING_SCHEDULED.to_owned(), TEXT),
    }
}

/// Under it, the day that account goes below zero, `red`, or that it stays
/// above to the horizon, faint; nothing when nothing moves (:214-226).
pub fn outlook_line(lowest: Option<&Lowest>, horizon: NaiveDate) -> (String, u32) {
    match lowest {
        Some(Lowest {
            account,
            first_negative_on: Some(on),
            ..
        }) => (format!("{account} goes under on {}", dmy(*on)), RED),
        Some(lowest) => (
            format!("{} stays positive to {}", lowest.account, dmy(horizon)),
            TEXT_FAINT,
        ),
        None => (String::new(), TEXT_FAINT),
    }
}

/// A change against the usual month, with its sign: an overspend is
/// `red`, for on an expense account more is more gone out, and less is
/// `okGreen` (:278-288).
pub fn change(account: &Usual) -> (String, u32) {
    if account.deviation_minor > 0 {
        (format!("+{}", account.deviation_decimal), RED)
    } else {
        (account.deviation_decimal.clone(), OK_GREEN)
    }
}

/// A percentage with its sign; nothing where there is none (`pct`, :61).
pub fn percent(pct: Option<i64>) -> String {
    match pct {
        Some(pct) if pct > 0 => format!("+{pct}%"),
        Some(pct) => format!("{pct}%"),
        None => String::new(),
    }
}

/// How few months a usual month is of, when that is fewer than
/// [`FEW_MONTHS`], in `warnAmber` (:295-301). The QML wrote "(only 1
/// months)".
pub fn few_months(months: i64) -> Option<String> {
    (months < FEW_MONTHS).then(|| format!("(only {})", n(months, "month", "months")))
}

/// A limit's severity's colour: `warnAmber` for "fatal" and "high", for a
/// warning is amber in her scheme, where the QML's were `red`; `textMuted`
/// for "medium", where the QML's was `warnAmber`; faint for the rest
/// (:324-332).
pub fn severity_colour(severity: &str) -> u32 {
    match severity {
        "fatal" | "high" => WARN_AMBER,
        "medium" => TEXT_MUTED,
        _ => TEXT_FAINT,
    }
}

/// A limit's detail as the panel shows it: with each date the core wrote
/// in it written as the window writes a date (:333-340).
pub fn detail(detail: &str) -> String {
    shown_in(detail)
}

/// What "Copy for a model" puts on the clipboard: the answer as the core
/// gave it, every field of it, written out with two spaces to a level, as
/// the QML's `JSON.stringify(brief, null, 2)` did (:134) and as the core
/// writes the brief to a file (src/lib.rs, "analysis.brief").
pub fn for_a_model(answer: &Value) -> String {
    serde_json::to_string_pretty(answer).unwrap_or_default()
}
