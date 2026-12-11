//! What the BACK UP tab names, asks and says (modules/ExportPanel.qml):
//! where the backup goes and what it is called, the next name after each
//! write and after each "already exists", the three requests, and every
//! line the panel shows, in the QML's words. Nothing here draws or asks the
//! core.

use crate::kit::choose::JSON_FILES;
use crate::model::reply::{BUNDLE, EXPORT_CSV};
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Map, Value, json};

/// How many times the backup's own name is taken again on "already
/// exists" before it stops: not a real limit, a guard against trying for
/// ever if the refusal stopped meaning what it means here (:236-238).
pub const ATTEMPTS_AT_MOST: u32 = 99;

/// What the backup's file is called before a name is chosen: the day it
/// is written, ISO so that the files sort (:32-33, :113).
pub fn dated_stem(today: NaiveDate) -> String {
    format!("minka-ledger-{}", iso(today))
}

/// Where the backup goes and what it is called (:74-84): a folder, a stem,
/// a counter and an extension, held apart and never read back out of a
/// path. Reading the counter out of a name is what breaks: a greedy
/// "-(digits) at the end" reads the 02 of minka-ledger-2026-09-02 as one
/// and makes 2026-09-3 (:74-76).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Naming {
    /// `folder` (:66): empty until the panel first shows.
    pub folder: String,
    /// `stem` (:77).
    pub stem: String,
    /// `ext` (:78).
    pub ext: String,
    /// `attempt` (:79): 1 is no counter in the name.
    pub attempt: u32,
    /// `chosen` (:80-81): the name came from the file chooser, and is
    /// never renamed behind her back.
    pub chosen: bool,
    /// `dateStamp` (:72): the day the stem was dated.
    pub day: Option<NaiveDate>,
}

/// What follows the core's "already exists" for the backup's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// Its own dated name: the next is tried at once (:238-242).
    TryNext,
    /// A name she chose, or the 99th: said, with the next name offered
    /// (:243-255).
    Said,
}

impl Default for Naming {
    fn default() -> Naming {
        Naming {
            folder: String::new(),
            stem: String::new(),
            ext: ".db".into(),
            attempt: 1,
            chosen: false,
            day: None,
        }
    }
}

impl Naming {
    /// The day is `today`: on another day than the stem was dated the name
    /// is today's again, its counter 1, and nothing chosen. A window left
    /// open across midnight would otherwise keep yesterday's stem and start
    /// its counter where that day's ended (:108-117). The folder stays.
    pub fn roll_to(&mut self, today: NaiveDate) {
        if self.day == Some(today) {
            return;
        }
        self.day = Some(today);
        self.stem = dated_stem(today);
        self.ext = ".db".into();
        self.attempt = 1;
        self.chosen = false;
    }

    /// The file's name: the stem, "-N" from the second, the extension
    /// (`suggestedFor("snapshot")`, :171-172).
    pub fn name(&self) -> String {
        let counter = if self.attempt > 1 {
            format!("-{}", self.attempt)
        } else {
            String::new()
        };
        format!("{}{counter}{}", self.stem, self.ext)
    }

    /// The path written to: none while there is no folder (`target`,
    /// :83-84).
    pub fn target(&self) -> String {
        if self.folder.is_empty() {
            String::new()
        } else {
            format!("{}/{}", self.folder.trim_end_matches('/'), self.name())
        }
    }

    /// A path she chose, split once, here, so that the counter still works
    /// on it: its folder, its name up to its last dot, and the rest, or
    /// ".db" when the name has no dot; counted from 1 and chosen
    /// (`adopt`, :176-187). A path with its only slash first is in "/",
    /// where the QML's kept the folder there was and wrote the file there,
    /// not where it was chosen (:180); one with none keeps it, as the
    /// chooser gives none such.
    pub fn adopt(&mut self, path: &str) {
        let slash = path.rfind('/');
        let dot = path.rfind('.');
        let after = slash.map_or(0, |s| s + 1);
        match slash {
            Some(0) => self.folder = "/".to_owned(),
            Some(slash) => self.folder = path[..slash].to_owned(),
            None => {}
        }
        match dot.filter(|d| slash.is_none_or(|s| *d > s)) {
            Some(dot) => {
                self.stem = path[after..dot].to_owned();
                self.ext = path[dot..].to_owned();
            }
            None => {
                self.stem = path[after..].to_owned();
                self.ext = ".db".into();
            }
        }
        self.attempt = 1;
        self.chosen = true;
    }

    /// The backup was written: the next does not open on a name just taken
    /// (:228-229).
    pub fn written(&mut self) {
        self.attempt += 1;
    }

    /// The core said the file is there already. Its own dated name is
    /// taken again with the next counter, up to the 99th; a chosen name is
    /// never, and the next is offered instead (:235-255).
    pub fn taken(&mut self) -> Taken {
        let next = if !self.chosen && self.attempt < ATTEMPTS_AT_MOST {
            Taken::TryNext
        } else {
            Taken::Said
        };
        self.attempt += 1;
        next
    }
}

/// Whether the core refused the snapshot because its file is there: its
/// `io` error that says "already exists" (:235, the core's
/// `export::snapshot_db`).
pub fn already_exists(code: &str, message: &str) -> bool {
    code == "io" && message.contains("already exists")
}

/// What the backup sends: the path (:222).
pub fn snapshot_params(target: &str) -> Value {
    json!({ "path": target })
}

/// One of the two readable copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readable {
    /// The JSON archive (`bundle`).
    Json,
    Csv,
}

impl Readable {
    pub fn method(self) -> &'static str {
        match self {
            Readable::Json => BUNDLE,
            Readable::Csv => EXPORT_CSV,
        }
    }

    /// What its answer counts (:301).
    pub fn count(self) -> &'static str {
        match self {
            Readable::Json => "lines",
            Readable::Csv => "rows",
        }
    }

    /// Its chooser's title and filter (:349-359).
    pub fn title(self) -> &'static str {
        match self {
            Readable::Json => JSON_TITLE,
            Readable::Csv => CSV_TITLE,
        }
    }

    pub fn filter(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Readable::Json => JSON_FILES,
            Readable::Csv => CSV_FILTER,
        }
    }

    /// Its dated name, made again each time (`suggestedFor`, :169-174).
    pub fn name(self, today: NaiveDate) -> String {
        let ext = match self {
            Readable::Json => "json",
            Readable::Csv => "csv",
        };
        format!("{}.{ext}", dated_stem(today))
    }
}

/// What a readable copy is asked with (`optionsFor`, :264-276): where it
/// goes, from and to when either is given, as the core takes a day,
/// `redact` only when it is on, and `forecast_to`, the window's horizon,
/// for the JSON archive alone with the forecast on: the core leaves the
/// forecast out of the CSV whatever it is sent.
pub fn copy_params(
    copy: Readable,
    path: &str,
    (from, to): (Option<String>, Option<String>),
    redact: bool,
    forecast_to: Option<NaiveDate>,
) -> Value {
    let mut params = Map::new();
    params.insert("path".into(), json!(path));
    if let Some(from) = from {
        params.insert("from".into(), json!(from));
    }
    if let Some(to) = to {
        params.insert("to".into(), json!(to));
    }
    if redact {
        params.insert("redact".into(), json!(true));
    }
    if let (Readable::Json, Some(horizon)) = (copy, forecast_to) {
        params.insert("forecast_to".into(), json!(iso(horizon)));
    }
    Value::Object(params)
}

/// The panel's words, the QML's: what the backup is (:413-422).
pub const DESCRIPTION: &str = "A complete, consistent copy of the whole book, taken with SQLite's \
     own VACUUM INTO — safe to make while the app is running. This is the one export you can \
     restore from.";
/// The restore is a procedure with an order to it, not a promise: copying
/// a snapshot over a book with its -wal still beside it corrupts it, and
/// every sign the app has says it worked (:16-26, :424-438).
pub const RESTORE: &str = "TO RESTORE, THE ORDER MATTERS. Quit MinkaLedger first. If files ending \
     -wal and -shm are still sitting beside your book, it did not exit cleanly — delete those two \
     BEFORE copying, or SQLite replays them onto the fresh copy and corrupts it, and this app will \
     still open it and still call it healthy. Simpler and safer: point MINKA_LEDGER_DB at the \
     backup and open it where it is. A snapshot has no -wal beside it, so there is nothing to \
     replay.";
/// Over the readable copies (:499-507).
pub const READABLE: &str = "READABLE COPIES — neither of these can be restored into the app, and \
     each replaces a same-day file of the same name rather than refusing.";

/// The buttons (:447, :456, :547, :552, :557, :562) and the toggles
/// (:528, :536).
pub const BACK_UP_NOW: &str = "Back up now";
pub const BACKING_UP: &str = "Backing up…";
pub const BACK_UP_AS: &str = "Back up as…";
pub const WRITE_JSON: &str = "Write JSON archive";
pub const WRITE_CSV: &str = "Write CSV";
pub const WRITING: &str = "Writing…";
pub const JSON_TO: &str = "Write JSON to…";
pub const CSV_TO: &str = "Write CSV to…";
pub const REDACT: &str = "redact text";
/// Named for the copy it reaches: the CSV never carries the forecast
/// (:533-536).
pub const FORECAST: &str = "include forecast (JSON)";
/// The date fields' labels (:516, :523).
pub const FROM: &str = "from (optional)";
pub const TO: &str = "to (optional)";

/// What "Back up now" says (:447).
pub fn back_up_label(backing_up: bool) -> &'static str {
    if backing_up { BACKING_UP } else { BACK_UP_NOW }
}

/// What the way out of "already exists" says: the name it writes, not
/// "try again" (:483-491).
pub fn instead(name: &str) -> String {
    format!("Write {name} instead")
}

/// Where the readable copies go, the folder alone (:568-577).
pub fn into(folder: &str) -> String {
    format!("into {folder}/")
}

/// What a backup that was written says, its path as she would call it
/// (:230-232).
pub fn backed_up(shown: &str) -> String {
    format!(
        "Backed up to {shown} — a real book. To restore it later: quit the app, delete any -wal \
         and -shm files beside your book, then copy this over it."
    )
}

/// What a backup refused because its file is there says (:248-255): no
/// rename behind her back, and why, even when the file chooser offered to
/// replace the file, an offer that was the system's, not this app's.
pub fn already_there(shown: &str) -> String {
    format!(
        "{shown} is already there. A backup never overwrites one that exists — that is \
         deliberate, so an accidental second backup cannot destroy the first, even if the file \
         chooser offered to replace it."
    )
}

/// What a readable copy that was written says: its path, and how many
/// ledger lines or rows went into it (:301-306).
pub fn wrote(copy: Readable, shown: &str, count: i64) -> String {
    let (one, many) = match copy {
        Readable::Json => ("ledger line", "ledger lines"),
        Readable::Csv => ("row", "rows"),
    };
    let what = if count == 1 { one } else { many };
    format!("Wrote {shown} — {count} {what}.")
}

/// The choosers' titles (:349-351) and filters, each a name and its
/// globs, named as the QML named them (:355-359; the JSON archive's and
/// "All files" are the kit's, `kit::choose`). The QML's dialog added its
/// suffix to a name typed without one (:353-354); the portal's does not,
/// so the name each suggests carries it.
pub const BACKUP_TITLE: &str = "Where to write the backup";
pub const JSON_TITLE: &str = "Where to write the JSON archive";
pub const CSV_TITLE: &str = "Where to write the CSV";
pub const BACKUP_FILTER: (&str, &[&str]) = ("SQLite book (*.db)", &["*.db"]);
pub const CSV_FILTER: (&str, &[&str]) = ("CSV (*.csv)", &["*.csv"]);

/// What a readable copy chosen in the chooser says when from or to holds
/// what is not a date by the time it is chosen: the chooser said Save, and
/// nothing was written (:360-361).
pub const NOT_DATES: &str = "From or to is not a date — nothing was written.";

/// What still works while no chooser can be used.
pub const WITHOUT_A_CHOOSER: &str = "\"Back up now\" still writes the name beside it, and \
     \"Write JSON archive\" and \"Write CSV\" the folder under them.";
