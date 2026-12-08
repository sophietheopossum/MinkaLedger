//! What the panel that empties the book asks, sends and says
//! (modules/DangerZone.qml): what the book holds, the word that has to be
//! typed, and what emptying it came to. Nothing here draws.

use crate::kit::messages::n;
use crate::model::reply::Unreadable;
use serde_json::{Value, json};

/// The word typed to turn "Empty the book" on, and the one the core asks
/// for (DangerZone.qml:27; src/lib.rs, "book.reset").
pub const TOKEN: &str = "DELETE";
/// The method that asks what the book holds, and its question, the QML's
/// to the letter (DangerZone.qml:46-50).
pub const QUERY: &str = "analysis.query";
pub const COUNTS_SQL: &str = "SELECT (SELECT COUNT(*) FROM account) accounts, (SELECT COUNT(*) \
                              FROM txn) txns, (SELECT COUNT(*) FROM posting) postings, (SELECT \
                              COUNT(*) FROM series) series, (SELECT COUNT(*) FROM scenario) \
                              scenarios, (SELECT COUNT(*) FROM import_batch) batches";
/// The method that empties it (DangerZone.qml:78).
pub const RESET: &str = "book.reset";

/// What the panel says while it asks, of a book with nothing in it, and of
/// the copy the core makes first (DangerZone.qml:122-124, :140-141).
pub use crate::kit::messages::READING;
pub const ALREADY_EMPTY: &str = "This book is already empty — there is nothing to remove.";
pub const COPY: &str = "A complete copy is written next to the book first, and the wipe is \
                        abandoned if that copy cannot be made. Nothing here is unrecoverable.";
/// The field's label (DangerZone.qml:153).
pub const FIELD_LABEL: &str = "type DELETE to enable";

/// What the book holds, as the question counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub accounts: i64,
    pub txns: i64,
    pub postings: i64,
    pub series: i64,
    pub scenarios: i64,
    pub batches: i64,
}

impl Counts {
    /// A book with no account and no payment: there is nothing to empty
    /// (DangerZone.qml:68-69).
    pub fn is_empty(&self) -> bool {
        self.accounts == 0 && self.txns == 0
    }
}

/// What asks the book what it holds.
pub fn counts_params() -> Value {
    json!({ "sql": COUNTS_SQL })
}

/// Reads what `analysis.query` answered to [`COUNTS_SQL`]: its columns
/// named, and one row of whole numbers under them (DangerZone.qml:51-58).
pub fn counts(reply: &Value) -> Result<Counts, Unreadable> {
    let wrong = |why: String| Unreadable { method: QUERY, why };
    let columns = reply
        .get("columns")
        .and_then(Value::as_array)
        .ok_or_else(|| wrong("columns is not a list".to_owned()))?;
    let row = reply
        .get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_array)
        .ok_or_else(|| wrong("rows[0] is not a list".to_owned()))?;
    let count = |name: &str| -> Result<i64, Unreadable> {
        let at = columns
            .iter()
            .position(|column| column.as_str() == Some(name))
            .ok_or_else(|| wrong(format!("there is no column {name}")))?;
        row.get(at)
            .and_then(Value::as_i64)
            .ok_or_else(|| wrong(format!("rows[0].{name} is not a whole number")))
    };
    Ok(Counts {
        accounts: count("accounts")?,
        txns: count("txns")?,
        postings: count("postings")?,
        series: count("series")?,
        scenarios: count("scenarios")?,
        batches: count("batches")?,
    })
}

/// What emptying the book removes (DangerZone.qml:125-130), or that there
/// is nothing to.
pub fn removes(counts: &Counts) -> String {
    if counts.is_empty() {
        return ALREADY_EMPTY.to_owned();
    }
    format!(
        "This removes {}, {} ({}), {}, {} and {}.",
        n(counts.accounts, "account", "accounts"),
        n(counts.txns, "transaction", "transactions"),
        n(counts.postings, "posting", "postings"),
        n(counts.series, "recurring payment", "recurring payments"),
        n(counts.scenarios, "scenario", "scenarios"),
        n(counts.batches, "import batch", "import batches"),
    )
}

/// Whether "Empty the book" is on: the word typed exactly, not trimmed and
/// not folded to one case, for this is the one place where being strict
/// about what was typed is the whole of it (DangerZone.qml:70-72).
pub fn armed(typed: &str) -> bool {
    typed == TOKEN
}

/// What emptying the book sends (DangerZone.qml:78).
pub fn reset_params() -> Value {
    json!({ "confirm": TOKEN })
}

/// What "Empty the book" says, and while its write is in flight
/// (DangerZone.qml:158).
pub fn button_label(saving: bool) -> &'static str {
    if saving { "Emptying…" } else { "Empty the book" }
}

/// What the book was emptied into: how many of its tables had something in
/// them, and the copy of it as it was before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emptied {
    pub tables: usize,
    pub backup: String,
}

/// Reads what `book.reset` answered: the copy's path and each table that
/// was cleared with how many rows it lost (src/lib.rs, "book.reset").
pub fn emptied(reply: &Value) -> Result<Emptied, Unreadable> {
    let wrong = |why: &str| Unreadable {
        method: RESET,
        why: why.to_owned(),
    };
    let backup = reply
        .get("backup")
        .and_then(Value::as_str)
        .ok_or_else(|| wrong("backup is not text"))?;
    let cleared = reply
        .get("cleared")
        .and_then(Value::as_object)
        .ok_or_else(|| wrong("cleared is not an object"))?;
    Ok(Emptied {
        tables: cleared.len(),
        backup: backup.to_owned(),
    })
}

/// What the panel says once the book is emptied (DangerZone.qml:85-87).
pub fn result_line(tables: usize) -> String {
    let (word, was) = if tables == 1 {
        ("table", "was")
    } else {
        ("tables", "were")
    };
    format!("The book is empty. {tables} {word} {was} cleared.")
}

/// Where the copy is, after (DangerZone.qml:193).
pub fn backup_line(path: &str) -> String {
    format!("The previous book is saved at {path}")
}
