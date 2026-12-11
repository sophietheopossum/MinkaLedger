//! What the import tab makes of a file, the book's profiles and a batch's
//! rows, and what it says: modules/ImportPanel.qml's functions, apart from
//! the panel, which `super` is.

use crate::core::Failed;
use crate::kit::choose::base_name;
use crate::kit::messages::n;
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{ImportCommitted, ImportProfile, ImportRow, Staged};
use crate::theme::*;
use serde_json::{Value, json};

/// The button that opens the chooser (:177), what the chooser is headed
/// and the filter it lists first (:157-158); the second is the kit's
/// `ALL_FILES` (`kit::choose`).
pub const CHOOSE_FILE: &str = "Choose file…";
pub const CHOOSER_TITLE: &str = "Choose a bank export";
pub const CSV_FILES: (&str, &[&str]) = ("CSV files (*.csv)", &["*.csv"]);

/// What still works while no chooser can be used.
pub const WITHOUT_A_CHOOSER: &str = "A CSV file dropped on this tab is still read.";

/// Under "Choose file…": a file can be dropped on the tab instead
/// (Sophie's pick, 11/12/2026).
pub const OR_DROP: &str = "or drop a CSV here";

/// What a drop of more than one file says, on a line of its own.
pub const ONE_FILE: &str = "one file at a time";

/// What held a drop the tab did not take: a write of the tab's own in
/// flight, a tick queued, or the tab's own chooser showing, whose answer
/// would follow it.
pub const HELD_SAVING: &str = "a profile was being saved";
pub const HELD_READING: &str = "a file was being read";
pub const HELD_COMMITTING: &str = "the batch was being committed";
pub const HELD_REVERTING: &str = "the batch was being reverted";
pub const HELD_TICKING: &str = "ticks were being saved";
pub const HELD_CHOOSING: &str = "this tab's file chooser was open";

/// What a drop the tab did not take says, in `textFaint`: the files
/// dropped, by their names, were not read, and what held them.
pub fn not_taken(names: &[&str], why: &str) -> String {
    match names {
        [one] => format!("{one} was not read: {why}"),
        many => format!("{} files were not read: {why}", many.len()),
    }
}

/// What a file dropped whose path is not UTF-8 says: it cannot be put in
/// a request to the core (`kit::choose::not_utf8`, for a chosen one).
pub fn not_utf8_dropped(path: &str) -> String {
    format!("{path} was dropped, and its name is not UTF-8, which the core cannot be given")
}

/// Over the mapping, while no profile fits the file (:194).
pub const NO_PROFILE: &str = "no saved profile fits this file — say which column is which";

/// Over the profiles that fit a file, when `fits` of them do: none is
/// taken by itself, for each reads into an account of its own, and two
/// accounts at one bank write the same columns (migrations/0001_init.sql:
/// 370-371).
pub fn which_account(fits: usize) -> String {
    format!("{fits} saved profiles fit this file — which account is it?")
}

/// A profile as its chip names it: its name and the account it reads
/// into, as the book has it, or its name alone while that is not known.
pub fn profile_label(name: &str, account: Option<&str>) -> String {
    match account {
        Some(account) => format!("{name} → {account}"),
        None => name.to_owned(),
    }
}
/// The account picker's label (:242), and the button that saves the
/// mapping as a profile, which says the kit's "Saving…" while it does
/// (:248).
pub const INTO_LABEL: &str = "these rows belong to";
pub const SAVE_PROFILE: &str = "Save profile";
/// What the note says once the profile is saved (:89).
pub const PROFILE_SAVED: &str = "profile saved — it will be matched automatically next time";
/// The date format a profile made here reads its file's dates with
/// (:81); the core tries ISO and d/m/Y besides (`importer::parse_date`).
pub const DATE_FORMAT: &str = "%d/%m/%Y";

/// The button that stages the file, what it says while it does, and the
/// words beside it (:259, :262).
pub const READ_FILE: &str = "Read the file";
pub const READING_FILE: &str = "Reading…";
pub const NOTHING_WRITTEN: &str = "nothing is written until you commit";

/// The review's buttons (:391-394), and what Revert says once it is
/// pressed once.
pub const COMMIT: &str = "Commit";
pub const WORKING: &str = "Working…";

/// The code of the core's refusal of a batch committed already
/// (minka_ledger's `From<ImportError> for Error`), after which Commit is
/// off.
pub const ALREADY_COMMITTED: &str = "already_committed";
pub const REVERT: &str = "Revert";
pub const REVERT_ARMED: &str = "Revert — sure?";
pub const START_AGAIN: &str = "Start again";

/// A row's far account when it has none (:349), and its date when it has
/// none (:322).
pub const UNCLASSIFIED: &str = "unclassified";
pub const NO_DATE: &str = "—";

/// How many names a profile saved here tries, "NAME" to "NAME (99)",
/// before the core's refusal is said.
pub const NAMES_AT_MOST: u32 = 99;

/// The three fields a file's columns are mapped to, in the QML's order,
/// each with its caption (:200-205).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Date,
    Amount,
    Description,
}

impl Field {
    pub const ALL: [Field; 3] = [Field::Date, Field::Amount, Field::Description];

    pub fn caption(self) -> &'static str {
        match self {
            Field::Date => "date",
            Field::Amount => "amount",
            Field::Description => "description",
        }
    }
}

/// The mapping being built (`map`, :44): the header chosen for each
/// field, if one is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mapping {
    pub date: Option<String>,
    pub amount: Option<String>,
    pub description: Option<String>,
}

impl Mapping {
    pub fn get(&self, field: Field) -> Option<&str> {
        match field {
            Field::Date => self.date.as_deref(),
            Field::Amount => self.amount.as_deref(),
            Field::Description => self.description.as_deref(),
        }
    }

    pub fn set(&mut self, field: Field, header: &str) {
        let header = Some(header.to_owned());
        match field {
            Field::Date => self.date = header,
            Field::Amount => self.amount = header,
            Field::Description => self.description = header,
        }
    }

    /// Whether a profile can be made of it: a date and an amount are
    /// chosen (:250).
    pub fn complete(&self) -> bool {
        self.date.is_some() && self.amount.is_some()
    }

    /// As `import.create_profile` takes it (:82-83): a field not chosen is
    /// "", as the QML's was.
    pub fn to_json(&self) -> Value {
        let header = |field: Field| self.get(field).unwrap_or_default();
        json!({
            "date": header(Field::Date),
            "amount": header(Field::Amount),
            "description": header(Field::Description),
        })
    }
}

/// The name a profile saved for the file at `path` is given: its file's
/// name without ".csv" at its end, in any case (:251, where the QML took
/// out the first ".csv" anywhere in it). A name that would be empty keeps
/// it.
pub fn profile_name(path: &str) -> String {
    let name = base_name(path);
    let cut = name.len().saturating_sub(4);
    match name.get(cut..) {
        Some(end) if cut > 0 && end.eq_ignore_ascii_case(".csv") => name[..cut].to_owned(),
        _ => name.to_owned(),
    }
}

/// The `n`th name tried for a profile named `name`: the name itself
/// first, then "NAME (2)", "NAME (3)" and on.
pub fn numbered(name: &str, n: u32) -> String {
    if n <= 1 {
        name.to_owned()
    } else {
        format!("{name} ({n})")
    }
}

/// The first number from `from` whose name ([`numbered`]) none of
/// `profiles` has, as the book compares names, letter for letter; past
/// [`NAMES_AT_MOST`], that one.
pub fn free_number(name: &str, profiles: &[ImportProfile], from: u32) -> u32 {
    (from.max(1)..=NAMES_AT_MOST)
        .find(|n| {
            let tried = numbered(name, *n);
            profiles.iter().all(|profile| profile.name != tried)
        })
        .unwrap_or(NAMES_AT_MOST)
}

/// Whether the core refused a profile for its name is another's
/// (`import_profile.name` is UNIQUE, migrations/0001_init.sql:374).
pub fn name_taken(failed: &Failed) -> bool {
    matches!(
        failed,
        Failed::Refused { code, message }
            if code == "sql" && message.contains("UNIQUE constraint failed: import_profile.name")
    )
}

/// The profiles a file with `headers` can be read with (:62-71): each, in
/// the book's order, which is by name, whose mapping's date column is one
/// of them, and its amount column or its money-in column. Headers are
/// compared letter for letter, as the QML compared them. One is taken; of
/// two or more, the QML took the first, and the tab asks which.
pub fn fitting<'a>(profiles: &'a [ImportProfile], headers: &[String]) -> Vec<&'a ImportProfile> {
    let has = |column: &Option<String>| {
        column
            .as_ref()
            .is_some_and(|column| headers.iter().any(|header| header == column))
    };
    profiles
        .iter()
        .filter(|profile| {
            profile
                .mapping
                .as_ref()
                .is_some_and(|m| has(&m.date) && (has(&m.amount) || has(&m.money_in)))
        })
        .collect()
}

/// What the note says once a file is peeked (:61, :68): how many rows it
/// has, and the profile it matched, if one alone fits, with the account it
/// reads into, when the book's is known.
pub fn peeked_note(total_lines: i64, matched: Option<(&str, Option<&str>)>) -> String {
    let rows = format!("{} in the file", n(total_lines, "row", "rows"));
    match matched {
        Some((name, Some(account))) => format!("{rows} · matched profile “{name}” → {account}"),
        Some((name, None)) => format!("{rows} · matched profile “{name}”"),
        None => rows,
    }
}

/// What the note says once the file is staged (:105-106), and how many
/// rows the import rules filed, when they filed any.
pub fn staged_note(staged: &Staged, filed: i64) -> String {
    let read = format!(
        "{} read · {} new · {} already imported · {} unreadable",
        staged.rows, staged.new, staged.duplicates, staged.errors
    );
    if filed > 0 {
        format!("{read} · {filed} filed by the import rules")
    } else {
        read
    }
}

/// What the note says once the batch is committed (:128), and the rows
/// the core found in the book as it wrote, which it left out.
pub fn committed_note(committed: &ImportCommitted) -> String {
    let created = format!(
        "{} created",
        n(committed.created, "transaction", "transactions")
    );
    if committed.duplicates > 0 {
        format!(
            "{created} · {} already in the book, left out",
            n(committed.duplicates, "row was", "rows were")
        )
    } else {
        created
    }
}

/// What the note says once the batch is reverted (:139).
pub fn reverted_note(removed: i64) -> String {
    format!(
        "{} removed — the ledger is as it was",
        n(removed, "transaction", "transactions")
    )
}

/// The line over the review that says which currency its amounts are
/// in: the profile's, which the core read them at (`importer::stage`),
/// and the account the profile reads into, when the book's is known.
pub fn amounts_in(currency: &str, profile: &str, account: Option<&str>) -> String {
    match account {
        Some(account) => {
            format!("amounts in {currency}, as the profile “{profile}” → {account} reads the file")
        }
        None => format!("amounts in {currency}, as the profile “{profile}” reads the file"),
    }
}

/// Whether a row's tick can be changed (:360, :363): not a duplicate's,
/// an unreadable row's or a committed one's.
pub fn toggles(row: &ImportRow) -> bool {
    !matches!(row.state.as_str(), "duplicate" | "error" | "committed")
}

/// Adds a row's tick to the queue of ticks to send, which holds each the
/// tick it is to be, in the order they were clicked. A row is in it once
/// at most: false when `id` is in it already, and it is not added again.
pub fn enqueue(queue: &mut Vec<(i64, bool)>, id: i64, accepted: bool) -> bool {
    if queue.iter().any(|(queued, _)| *queued == id) {
        return false;
    }
    queue.push((id, accepted));
    true
}

/// One row of the review as it is drawn (:293-354).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: i64,
    /// Its mark and its colour: "!" unreadable, `warnAmber`; "=" a
    /// duplicate, `textFaint`; "✓" ticked, `okGreen`; "·" not,
    /// `textFaint` (:311-315). A tick on its way to the core is the tick
    /// it will be with "…" after it, `textFaint`.
    pub mark: String,
    pub mark_hex: u32,
    /// d/M/yyyy, or "—" (:322).
    pub date: String,
    /// What went wrong reading it, `warnAmber`, or its description,
    /// `text` (:331-332).
    pub words: String,
    pub words_hex: u32,
    /// At its profile's scale, `red` below nothing and `okGreen` otherwise
    /// (:340-343); none when it could not be read.
    pub amount: String,
    pub amount_hex: u32,
    /// The account the other side goes to, `textMuted`, or "unclassified",
    /// `warnAmber` (:349-350).
    pub far: String,
    pub far_hex: u32,
    /// Whether a click changes its tick ([`toggles`]).
    pub toggles: bool,
    /// The tick it is on its way to, while it is.
    pub pending: Option<bool>,
}

/// The review's rows as they are drawn: `rows`, each with its tick on its
/// way to the core from `queue`, and its amount at the scale of
/// `currency`, as `scales` has it.
pub fn lines(
    rows: &[ImportRow],
    queue: &[(i64, bool)],
    currency: &str,
    scales: &Scales,
) -> Vec<Line> {
    rows.iter()
        .map(|row| {
            let pending = queue
                .iter()
                .find(|(id, _)| *id == row.id)
                .map(|(_, accepted)| *accepted);
            let (mark, mark_hex) = match (row.state.as_str(), pending) {
                ("error", _) => ("!".to_owned(), WARN_AMBER),
                ("duplicate", _) => ("=".to_owned(), TEXT_FAINT),
                (_, Some(true)) => ("✓…".to_owned(), TEXT_FAINT),
                (_, Some(false)) => ("·…".to_owned(), TEXT_FAINT),
                _ if row.accepted => ("✓".to_owned(), OK_GREEN),
                _ => ("·".to_owned(), TEXT_FAINT),
            };
            let (words, words_hex) = match &row.error {
                Some(error) if !error.is_empty() => (error.clone(), WARN_AMBER),
                _ if row.state == "error" => (row.description.clone(), WARN_AMBER),
                _ => (row.description.clone(), TEXT),
            };
            let (far, far_hex) = match &row.far_account {
                Some(name) if !name.is_empty() => (name.clone(), TEXT_MUTED),
                _ => (UNCLASSIFIED.to_owned(), WARN_AMBER),
            };
            Line {
                id: row.id,
                mark,
                mark_hex,
                date: row.occurred_on.map_or_else(|| NO_DATE.to_owned(), dmy),
                words,
                words_hex,
                amount: row
                    .amount_minor
                    .map(|minor| scales.format(minor, currency))
                    .unwrap_or_default(),
                amount_hex: if row.amount_minor.unwrap_or(0) < 0 {
                    RED
                } else {
                    OK_GREEN
                },
                far,
                far_hex,
                toggles: toggles(row),
                pending,
            }
        })
        .collect()
}

/// The values the file's first rows have under `header`, as `import.peek`
/// gave them, which show under a field it is chosen for: a wrong column
/// shows before a profile is saved with it.
pub fn sample_of(headers: &[String], sample: &[Vec<String>], header: &str) -> Vec<String> {
    let Some(at) = headers.iter().position(|h| h == header) else {
        return Vec::new();
    };
    sample
        .iter()
        .filter_map(|row| row.get(at).map(|cell| cell.trim().to_owned()))
        .collect()
}
