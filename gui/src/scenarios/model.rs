//! What the scenarios panel makes of what the core answered, and what it
//! sends: each scenario with its changes, the payments of the book's own
//! that a scenario can cancel, the words the panel says, and the requests.
//! Nothing here draws.

use crate::core::Failed;
use crate::kit::messages::Write;
use crate::model::Scales;
use crate::model::reply::{Scenario, SeriesRow};
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// What the panel is headed with besides its title
/// (modules/ScenarioPanel.qml:153).
pub const SUBTITLE: &str = "switch one on and the forecast changes; nothing is written";
/// What the name field holds until something is typed (:174).
pub const NAME_HINT: &str = "Cancel Netflix, Move flat…";
/// What a scenario with no change says in place of how many it has: it is
/// on or off to no effect (:229-238).
pub const EMPTY: &str = "no changes yet — it will do nothing";
/// Beside the chosen scenario's buttons (:326).
pub const APPLIES: &str = "changes apply only while this scenario is on";
/// Over the payments a scenario can cancel, and when there are none
/// (:342, :388).
pub const WHICH: &str = "which recurring payment goes away entirely?";
pub const NONE_TO_CANCEL: &str = "no recurring payments to cancel yet";
/// The signs before a change: one that adds a payment, and one that cancels
/// one (:253), U+2212 for the minus as there.
pub const ADDS: &str = "+";
pub const CANCELS: &str = "−";

/// Which × is armed, of the scenarios' and their changes': one at a time,
/// as in the QML (`armedForDelete`, :42).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Armed {
    /// A scenario's own, which deletes it: by its id.
    Scenario(i64),
    /// A change's, which takes it out of its scenario: by the change's
    /// series id.
    Change(i64),
}

/// How many changes a scenario makes, or that it makes none
/// (:233-238).
pub fn count_line(series_count: i64) -> String {
    match series_count {
        0 => EMPTY.to_owned(),
        1 => "1 change".to_owned(),
        n => format!("{n} changes"),
    }
}

/// A change in a scenario as its line says it (:245-276).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The change's series, its first leg for a chain: what taking it out
    /// names.
    pub series_id: i64,
    /// Whether it cancels a payment of the book's own, or replaces one;
    /// otherwise it adds one.
    pub cancels: bool,
    /// "cancels Rent", "Cheaper rent, in place of Rent", or the payment's
    /// description.
    pub words: String,
    /// What it is called once it is taken out: "cancels Rent", or the
    /// payment's description, a replacement's its own.
    pub name: String,
    /// Its primary leg's amount at its currency's scale, for one that moves
    /// money.
    pub amount: Option<String>,
}

/// A scenario as its row shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: i64,
    pub name: String,
    /// How many changes it makes, as the core counts them, a chain once.
    pub series_count: i64,
    pub changes: Vec<Change>,
}

/// Whether a row of series.list is how a recurring payment is listed: one
/// that is no chain's leg, or a chain's first leg, which stands for the
/// chain (`firstLeg`, :61-65).
pub fn first_leg(row: &SeriesRow) -> bool {
    row.chain_id.is_none() || row.chain_seq == Some(0)
}

/// An amount at its currency's scale, with no code after it
/// (`Money.format`, :269-270).
fn amount(row: &SeriesRow, scales: &Scales) -> Option<String> {
    row.amount_minor
        .map(|minor| scales.format(minor, row.currency.as_deref().unwrap_or_default()))
}

/// Whether `row` moves money: it has postings, as the core counts them,
/// or, where the core did not say, its primary leg's amount.
fn moves_money(row: &SeriesRow) -> bool {
    row.postings
        .map_or(row.amount_minor.is_some(), |postings| postings > 0)
}

/// The change `row` makes, as its line says it: a payment it adds, by its
/// description; a payment of the book's own it cancels, a row of the
/// scenario's that moves no money, "cancels Rent"; or one it replaces, a
/// row that cancels one and moves money of its own, by its own
/// description, "Cheaper rent, in place of Rent", where the QML said
/// "cancels Rent" of it too (:258-261).
pub fn change(row: &SeriesRow, scales: &Scales) -> Change {
    let cancels = row.supersedes_id.is_some();
    let replaced = row.supersedes.as_deref().unwrap_or_default();
    let (words, name) = match (cancels, moves_money(row)) {
        (true, false) => {
            let words = format!("cancels {replaced}");
            (words.clone(), words)
        }
        (true, true) => (
            format!("{}, in place of {replaced}", row.description),
            row.description.clone(),
        ),
        (false, _) => (row.description.clone(), row.description.clone()),
    };
    Change {
        series_id: row.id,
        cancels,
        words,
        name,
        amount: amount(row, scales),
    }
}

/// Each scenario, in the core's order, with its changes, each listed by its
/// first leg (`changesIn`, :66-68).
pub fn rows(scenarios: &[Scenario], series: &[SeriesRow], scales: &Scales) -> Vec<Row> {
    scenarios
        .iter()
        .map(|scenario| Row {
            id: scenario.id,
            name: scenario.name.clone(),
            series_count: scenario.series_count,
            changes: series
                .iter()
                .filter(|row| row.scenario_id == Some(scenario.id) && first_leg(row))
                .map(|row| change(row, scales))
                .collect(),
        })
        .collect()
}

/// A recurring payment of the book's own that a scenario can cancel, as
/// the list of them shows it (:347-385).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cancellable {
    pub id: i64,
    pub description: String,
    pub rrule: String,
    pub dtstart: NaiveDate,
    pub amount: Option<String>,
}

/// The rule a row of series.list is part of, as the projection counts it:
/// the core's `lineage_id`; where the core did not say it, the chain's,
/// which is its first leg's id, or the row's own.
fn rule_of(row: &SeriesRow) -> i64 {
    row.lineage_id.or(row.chain_id).unwrap_or(row.id)
}

/// The recurring payments the scenario `scenario_id` can cancel: the
/// book's own, each by its first leg and, for a rule changed from a date,
/// by its newest part, a cancel of which cancels every part
/// (`baselineSeries`, :69-76). A scenario's own change is no such payment:
/// a change to a change is nothing the projection knows. Nor is one the
/// scenario already cancels or replaces, where the QML listed it again: a
/// second cancel of it would change nothing, and taking one of the two out
/// would leave it cancelled, for the projection leaves out a rule a
/// scenario cancels however many times it does (src/forecast.rs:228-234).
pub fn cancellable(series: &[SeriesRow], scenario_id: i64, scales: &Scales) -> Vec<Cancellable> {
    let rule_of_id = |id: i64| series.iter().find(|row| row.id == id).map_or(id, rule_of);
    let cancelled: Vec<i64> = series
        .iter()
        .filter(|row| row.scenario_id == Some(scenario_id))
        .filter_map(|row| row.supersedes_id)
        .map(rule_of_id)
        .collect();
    series
        .iter()
        .filter(|row| row.scenario_id.is_none() && first_leg(row) && row.latest != Some(false))
        .filter(|row| !cancelled.contains(&rule_of(row)))
        .map(|row| Cancellable {
            id: row.id,
            description: row.description.clone(),
            rrule: row.rrule.clone(),
            dtstart: row.dtstart,
            amount: amount(row, scales),
        })
        .collect()
}

/// What cancelling `payment` in the scenario `scenario_id` sends with
/// `series.create`: a row of the scenario's that names it and moves no
/// money (`cancelSeries`, :115-126).
pub fn cancel_params(payment: &Cancellable, scenario_id: i64) -> Value {
    json!({
        "description": format!("cancelled: {}", payment.description),
        "rrule": payment.rrule,
        "dtstart": iso(payment.dtstart),
        "scenario_id": scenario_id,
        "supersedes_id": payment.id,
        "postings": [],
    })
}

/// What taking the change `series_id` out of the scenario `scenario_id`
/// sends with `scenario.remove_change`. The scenario is named too, so that
/// an id the book has given to another row since the list was read is
/// refused, not taken out of another scenario.
pub fn take_out_params(series_id: i64, scenario_id: i64) -> Value {
    json!({ "series_id": series_id, "scenario_id": scenario_id })
}

/// The core's refusal of a name another scenario has: its database's words
/// (`scenario.name` is UNIQUE, migrations/0001_init.sql).
pub const TAKEN: (&str, &str) = ("sql", "UNIQUE constraint failed: scenario.name");

/// What the note line says when the scenario named `name` was not made: a
/// name taken in the window's words, as the new account form says one
/// (`overview::new_account`), the core's staying the header's; anything
/// else as the core said it, or in the window's words when it stopped or
/// was not running (`Write::Change`).
pub fn not_made(failed: &Failed, name: &str) -> String {
    match failed {
        Failed::Refused { code, message } if (code.as_str(), message.as_str()) == TAKEN => {
            format!("there is already a scenario named {name}")
        }
        _ => Write::Change.failed(failed),
    }
}

/// What the snackbars say once the core has done it.
pub fn created(name: &str) -> String {
    format!("{name}: scenario created")
}

pub fn deleted(name: &str) -> String {
    format!("{name}: scenario deleted")
}

pub fn cancelled(description: &str, scenario: &str) -> String {
    format!("{description}: cancelled in “{scenario}”")
}

/// A change taken out, by its name ([`Change::name`]): "Gym", "Cheaper
/// rent", or "cancels Rent".
pub fn taken_out(name: &str, scenario: &str) -> String {
    format!("{name}: taken out of “{scenario}”")
}
