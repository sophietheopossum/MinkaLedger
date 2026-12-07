//! What the occurrence editor makes of the occurrence it holds and of what
//! is typed in it (modules/OccurrenceEditor.qml): what it says, which of its
//! buttons may be pressed, and the request each sends. Nothing here draws
//! or asks the core.
//!
//! The slot is not the date (:10-13): `occurrence_on` says which occurrence
//! it is and is sent as it is with every request, and the date typed is
//! when the money moves, which an amend sends as `moved_to` and a record as
//! `occurred_on`. The amount typed is a size: its direction is the
//! series', so a rent stays money that leaves whatever is typed (:96-100).
//! A chain's occurrence, one with a `chain_len`, is edited as the chain,
//! end to end (`chained`, :25-28).

use crate::kit::money::{Amount, OCCURRENCE, amount};
use crate::model::dates::{dmy, typed};
use crate::model::reply::Occurrence;
use crate::model::{FALLBACK_DIGITS, Scales};
use crate::today::iso;
use chrono::NaiveDate;
use minka_ledger::money::Minor;
use serde_json::{Value, json};

/// What a what-if's occurrence says under its fields (:191).
pub const WHAT_IF: &str = "a what-if: it can be moved or skipped here, but not recorded as paid";
/// What a chain's says (:200).
pub const CHAIN: &str =
    "the amount change carries through every leg as a difference, so a fee stays a fee";

/// What the buttons that write do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// "Record as paid": the payment written from the fields, claiming the
    /// slot (`record`, :119-131).
    Record,
    /// "Apply": the date and the amount typed, for this slot only
    /// (`apply("amend")`, :102-117).
    Apply,
    /// "Skip this one" (`apply("skip")`).
    Skip,
    /// "Reset": the slot as its rule makes it (`clearOverride`, :133-141).
    Reset,
}

/// What is typed in the editor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub date: String,
    pub amount: String,
}

/// What the editor makes of what is typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The amount's size, at the occurrence's scale.
    pub amount: Amount,
    /// The day typed, if it is one.
    pub on: Option<NaiveDate>,
    /// Whether currency.list has said the scale of the occurrence's
    /// currency (`Scales::known`): until it has, the amount is read at 2
    /// places, and is not sent.
    pub scaled: bool,
}

impl Checked {
    /// The size and the day, while both read at a scale that was told: what
    /// Record and Apply need.
    pub fn ready(&self) -> Option<(Minor, NaiveDate)> {
        match (&self.amount, self.on) {
            (Amount::Ready(size), Some(on)) if self.scaled => Some((*size, on)),
            _ => None,
        }
    }
}

/// Whether it is a what-if's, which can be moved or skipped but is no money
/// that moved (`hypothetical`, :29-32).
pub fn what_if(occurrence: &Occurrence) -> bool {
    occurrence.scenario_id.is_some()
}

/// What `typed` comes to for `occurrence`, whose currency has `digits`
/// places, or none while currency.list has not said. The amount may be
/// zero (`kit::money::OCCURRENCE`); the date is one typed d/M/yyyy or as
/// the core writes one.
pub fn check(typed_in: &Typed, digits: Option<u32>) -> Checked {
    Checked {
        amount: amount(
            &typed_in.amount,
            digits.unwrap_or(FALLBACK_DIGITS),
            OCCURRENCE,
        ),
        on: typed(&typed_in.date),
        scaled: digits.is_some(),
    }
}

/// The size typed, signed as the series has it (`signedAmount`, :98-100).
pub fn signed(occurrence: &Occurrence, size: Minor) -> Minor {
    if occurrence.amount_minor < 0 {
        -size
    } else {
        size
    }
}

/// What `act` sends for `occurrence`, given what is typed, if it may be
/// sent: Record and Apply need an amount and a date that read, and Record
/// is no what-if's (:102-141, :218, :223, :228). Apply checks the date
/// too, where the QML sent whatever was typed as `moved_to`, which the core
/// stores unread.
pub fn request(
    occurrence: &Occurrence,
    act: Act,
    checked: &Checked,
) -> Option<(&'static str, Value)> {
    let mut params = json!({
        "series_id": occurrence.series_id,
        "occurrence_on": iso(occurrence.occurrence_on),
    });
    match act {
        Act::Record => {
            if what_if(occurrence) {
                return None;
            }
            let (size, on) = checked.ready()?;
            params["occurred_on"] = json!(iso(on));
            params["amount_minor"] = json!(signed(occurrence, size));
            params["whole_chain"] = json!(occurrence.chain_len.is_some());
            Some(("series.record", params))
        }
        Act::Apply => {
            let (size, on) = checked.ready()?;
            params["action"] = json!("amend");
            // Moved only when the day typed is not the slot's (:111-112).
            if on != occurrence.occurrence_on {
                params["moved_to"] = json!(iso(on));
            }
            params["amount_minor"] = json!(signed(occurrence, size));
            Some(("series.override", params))
        }
        Act::Skip => {
            params["action"] = json!("skip");
            Some(("series.override", params))
        }
        Act::Reset => Some(("series.clear_override", params)),
    }
}

/// The line under the description: which occurrence it is, by its slot,
/// and whether a change is to it alone or to every leg of its chain
/// (:156-165). The slot is written as the window shows a date, where the
/// QML wrote it as the core sends it.
pub fn slot_line(occurrence: &Occurrence) -> String {
    let reach = match occurrence.chain_len {
        Some(legs) => format!("all {legs} legs of this chain"),
        None => "one instance only".to_owned(),
    };
    format!("occurrence {} · {reach}", dmy(occurrence.occurrence_on))
}

/// What "Record as paid" says (:219-221).
pub fn record_label(saving: bool, occurrence: &Occurrence) -> String {
    match (saving, occurrence.chain_len) {
        (true, _) => "Recording…".to_owned(),
        (false, Some(legs)) => format!("Record all {legs} legs as paid"),
        (false, None) => "Record as paid".to_owned(),
    }
}

/// What "Skip this one" says (:232).
pub fn skip_label(occurrence: &Occurrence) -> String {
    match occurrence.chain_len {
        Some(legs) => format!("Skip all {legs} legs"),
        None => "Skip this one".to_owned(),
    }
}

/// The amount the field holds as the editor opens: the occurrence's size,
/// written at its currency's scale (:71-73).
pub fn prefill(occurrence: &Occurrence, scales: &Scales) -> String {
    let written = scales.format(occurrence.amount_minor, &occurrence.currency);
    match written.strip_prefix('-') {
        Some(size) => size.to_owned(),
        None => written,
    }
}

/// What the snackbar says once `act` was done to `occurrence`: the QML
/// said nothing, and only closed the editor (:59-65).
pub fn done(occurrence: &Occurrence, act: Act) -> String {
    let description = &occurrence.description;
    let slot = dmy(occurrence.occurrence_on);
    match (act, occurrence.chain_len) {
        (Act::Record, None) => format!("{description}: recorded as paid"),
        (Act::Record, Some(legs)) => format!("{description}: {legs} legs recorded as paid"),
        (Act::Apply, _) => format!("{description} of {slot}: changed"),
        (Act::Skip, None) => format!("{description} of {slot}: skipped"),
        (Act::Skip, Some(legs)) => format!("{description} of {slot}: all {legs} legs skipped"),
        (Act::Reset, _) => format!("{description} of {slot}: back to its rule"),
    }
}

/// Whether two occurrences are the same slot of the same recurring
/// payment: a click on the row already open keeps what is typed in it.
pub fn same_slot(a: &Occurrence, b: &Occurrence) -> bool {
    (a.series_id, a.occurrence_on, a.scenario_id) == (b.series_id, b.occurrence_on, b.scenario_id)
}
