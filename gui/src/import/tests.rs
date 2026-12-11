//! The import tab: what the core answers, read; how a file is matched to a
//! profile and how a profile is named; what the review draws (`model`);
//! and the tab in a window with no GPU, over a throwaway book made in a
//! test's own directory through `minka_ledger::Book`, with the statements
//! it reads written there and a stand-in for the file chooser
//! (`kit::choose::tests::Fake`), or over a fake core whose answers a test
//! holds. No test reaches the desktop's chooser.

use super::model::*;
use super::*;
use crate::core::Failed;
use crate::core::tests::{quoted, scratch, scripted};
use crate::frame::tests::{Open, Throwaway, is_off, token};
use crate::kit::choose::tests::Shown;
use crate::kit::choose::{Answer, CHOOSING, Mode};
use crate::kit::messages::{Said, Tone, WAITING};
use crate::model::reply::{self, ColumnMap, ImportCommitted, ImportProfile, ImportRow, Staged};
use crate::model::tests::scales as scales_of;
use crate::shot::PICTURE_DOCUMENTS;
use crate::state::Panel;
use crate::state::tests::heard_all;
use crate::theme::*;
use crate::today::tests::day;
use anti_webui::core::event::{DragAction, Modifiers, WindowEvent};
use anti_webui::core::geometry::{PointF, RectI};
use serde_json::{Value, json};
use std::path::Path;
use std::rc::Rc;

/// A statement as Monzo writes one: two lines of October, five of
/// November, and a line whose amount is not one.
const MONZO: &str = "Date,Description,Amount,Balance
28/10/2026,SALARY ACME LTD,2500.00,3112.40
30/10/2026,TESCO STORES 3345,-42.15,3070.25
02/11/2026,NETFLIX.COM,-10.99,3059.26
04/11/2026,TESCO STORES 3345,-61.30,2997.96
09/11/2026,CAFE NERO 0112,-3.45,2994.51
11/11/2026,AMAZON MARKETPLACE,refund pending,2994.51
14/11/2026,PRET A MANGER,-6.20,2988.31
";

/// October's, which overlaps it by two lines.
const OCTOBER: &str = "Date,Description,Amount,Balance
28/10/2026,SALARY ACME LTD,2500.00,3112.40
30/10/2026,TESCO STORES 3345,-42.15,3070.25
";

/// A statement whose columns no profile of these tests has.
const STARLING: &str = "Date,Counter Party,Reference,Amount (GBP)
03/11/2026,Octopus Energy,OCTOPUS-1182,-84.20
06/11/2026,Waitrose,WAITROSE 0442,-27.35
";

/// What a profile for [`MONZO`] maps.
fn monzo_mapping() -> Value {
    json!({ "date": "Date", "amount": "Amount", "description": "Description" })
}

/// A statement written into the test's directory, `name`d, and its path.
fn statement(t: &Throwaway, name: &str, text: &str) -> String {
    let path = t.dir.0.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

fn id_of(made: &Value) -> i64 {
    made["id"].as_i64().unwrap()
}

/// The id of the seeded book's account named `name`.
fn account(t: &Throwaway, name: &str) -> i64 {
    t.call("account.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|account| account["name"] == name)
        .and_then(|account| account["id"].as_i64())
        .unwrap_or_else(|| panic!("no account {name}"))
}

/// The profile Monzo for Current, made behind the window's back.
fn monzo(t: &Throwaway) -> i64 {
    let current = account(t, "Current");
    id_of(&t.call(
        reply::CREATE_PROFILE,
        json!({ "name": "Monzo", "date_format": DATE_FORMAT, "account_id": current,
                "mapping": monzo_mapping() }),
    ))
}

/// The descriptions of the payments the book has that `search` finds.
fn payments_found(t: &Throwaway, search: &str) -> Vec<String> {
    let page = t.call(
        "txn.browse",
        json!({ "offset": 0, "limit": 60, "search": search }),
    );
    page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["description"].as_str().unwrap().to_owned())
        .collect()
}

/// The same, of the payments the account named `name` has.
fn payments_in(t: &Throwaway, name: &str, search: &str) -> Vec<String> {
    let page = t.call(
        "txn.browse",
        json!({ "offset": 0, "limit": 60, "search": search, "account_id": account(t, name) }),
    );
    page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["description"].as_str().unwrap().to_owned())
        .collect()
}

/// The profile "Monzo savings" for Savings, which reads the columns
/// [`monzo`]'s does, made behind the window's back.
fn monzo_savings(t: &Throwaway) -> i64 {
    let savings = account(t, "Savings");
    id_of(&t.call(
        reply::CREATE_PROFILE,
        json!({ "name": "Monzo savings", "date_format": DATE_FORMAT, "account_id": savings,
                "mapping": monzo_mapping() }),
    ))
}

#[test]
fn what_the_core_answers_for_a_statement_is_read_field_by_field() {
    let t = Throwaway::seeded("import-readers");
    let path = statement(&t, "monzo.csv", MONZO);
    let current = account(&t, "Current");
    // The peek: the headers, trimmed, the first three rows, and how many
    // lines follow the headers.
    let peeked = reply::peeked(&t.call(reply::PEEK, json!({ "path": path }))).unwrap();
    assert_eq!(peeked.headers, ["Date", "Description", "Amount", "Balance"]);
    assert_eq!(peeked.sample.len(), 3);
    assert_eq!(
        peeked.sample[2],
        ["02/11/2026", "NETFLIX.COM", "-10.99", "3059.26"]
    );
    assert_eq!(peeked.total_lines, 7);
    // A profile made, and listed with the account's currency.
    let made = t.call(
        reply::CREATE_PROFILE,
        json!({ "name": "Monzo", "date_format": DATE_FORMAT, "account_id": current,
                "mapping": monzo_mapping() }),
    );
    let profile = reply::profile_made(&made).unwrap();
    let profiles = reply::import_profiles(&t.call(reply::IMPORT_PROFILES, json!({}))).unwrap();
    assert_eq!(
        profiles,
        [ImportProfile {
            id: profile,
            name: "Monzo".into(),
            date_format: DATE_FORMAT.into(),
            mapping: Some(ColumnMap {
                date: Some("Date".into()),
                amount: Some("Amount".into()),
                money_in: None,
                description: Some("Description".into()),
            }),
            account_id: Some(current),
            currency: "GBP".into(),
        }]
    );
    // Staged, filed and listed.
    let staged = reply::staged(&t.call(
        reply::STAGE,
        json!({ "profile_id": profile, "path": path, "source_name": "monzo.csv" }),
    ))
    .unwrap();
    assert_eq!(
        staged,
        Staged {
            batch_id: staged.batch_id,
            rows: 7,
            new: 6,
            duplicates: 0,
            errors: 1
        }
    );
    let batch = json!({ "batch_id": staged.batch_id });
    assert_eq!(
        reply::categorised(&t.call(reply::CATEGORISE, batch.clone())).unwrap(),
        0
    );
    let rows = reply::import_rows(&t.call(reply::IMPORT_ROWS, batch.clone())).unwrap();
    assert_eq!(rows.len(), 7);
    let netflix = &rows[2];
    assert_eq!(
        *netflix,
        ImportRow {
            id: netflix.id,
            line_no: 3,
            occurred_on: Some(day(2026, 11, 2)),
            description: "NETFLIX.COM".into(),
            amount_minor: Some(-1099),
            state: "new".into(),
            accepted: true,
            far_account_id: None,
            far_account: None,
            error: None,
        }
    );
    let amazon = &rows[5];
    assert_eq!(
        (
            amazon.state.as_str(),
            amazon.amount_minor,
            amazon.error.as_deref()
        ),
        ("error", None, Some("unparseable amount"))
    );
    assert!(!amazon.accepted);
    // A tick, the commit and the revert.
    let set = t.call(
        reply::SET_ROW,
        json!({ "id": netflix.id, "accepted": false }),
    );
    assert_eq!(reply::row_set(&set).unwrap(), netflix.id);
    let committed = reply::import_committed(&t.call(reply::IMPORT_COMMIT, batch.clone())).unwrap();
    assert_eq!(
        committed,
        ImportCommitted {
            created: 5,
            duplicates: 0
        }
    );
    assert_eq!(
        reply::import_reverted(&t.call(reply::IMPORT_REVERT, batch)).unwrap(),
        5
    );
}

#[test]
fn an_answer_that_does_not_read_names_its_method_and_where() {
    let why = reply::import_rows(&json!([{ "id": 1 }])).unwrap_err();
    assert_eq!(why.to_string(), "import.rows: [0].line_no is missing");
    let why = reply::peeked(&json!({ "headers": ["a"], "sample": [["x", 2]], "total_lines": 1 }))
        .unwrap_err();
    assert_eq!(why.to_string(), "import.peek: sample[0][1] is not text");
    let why = reply::import_profiles(&json!([{ "id": 1, "name": "x", "date_format": "%d",
        "mapping": "no", "account_id": null, "currency": "GBP" }]))
    .unwrap_err();
    assert_eq!(
        why.to_string(),
        "import.profiles: [0].mapping is not an object"
    );
    // A mapping that is null, or has no column for a field, reads.
    let read = reply::import_profiles(&json!([{ "id": 1, "name": "x", "date_format": "%d",
        "mapping": null, "account_id": null, "currency": "GBP" }]))
    .unwrap();
    assert_eq!(read[0].mapping, None);
    assert!(reply::staged(&json!({ "batch_id": 1 })).is_err());
    assert!(reply::import_committed(&json!({ "created": 1 })).is_err());
}

/// A profile as the book lists one, reading `date` and `amount`.
fn profile(
    id: i64,
    name: &str,
    date: &str,
    amount: Option<&str>,
    money_in: Option<&str>,
) -> ImportProfile {
    ImportProfile {
        id,
        name: name.into(),
        date_format: DATE_FORMAT.into(),
        mapping: Some(ColumnMap {
            date: Some(date.into()),
            amount: amount.map(Into::into),
            money_in: money_in.map(Into::into),
            description: None,
        }),
        account_id: Some(1),
        currency: "GBP".into(),
    }
}

#[test]
fn a_file_fits_each_profile_whose_columns_it_has_letter_for_letter() {
    let headers: Vec<String> = ["Date", "Description", "Paid in", "Amount"]
        .map(String::from)
        .to_vec();
    let no_mapping = ImportProfile {
        mapping: None,
        ..profile(1, "A", "Date", Some("Amount"), None)
    };
    let profiles = [
        no_mapping,
        // Its date column is not there.
        profile(2, "B", "Posted", Some("Amount"), None),
        // Its amount is not, nor its money in.
        profile(3, "C", "Date", Some("Value"), None),
        // Case counts, as in the QML.
        profile(4, "D", "date", Some("Amount"), None),
        // Money in stands for the amount (:66).
        profile(5, "E", "Date", Some("Value"), Some("Paid in")),
        profile(6, "F", "Date", Some("Amount"), None),
    ];
    let ids = |fit: Vec<&ImportProfile>| fit.iter().map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(ids(fitting(&profiles, &headers)), [5, 6], "in the book's order");
    assert_eq!(ids(fitting(&profiles[..4], &headers)), [0; 0]);
    assert_eq!(ids(fitting(&profiles[5..], &headers)), [6]);
    assert_eq!(ids(fitting(&profiles, &[])), [0; 0]);
}

#[test]
fn a_profile_is_named_after_its_file_and_takes_the_next_free_name() {
    assert_eq!(
        profile_name("/home/someone/Downloads/monzo-2026-11.csv"),
        "monzo-2026-11"
    );
    assert_eq!(profile_name("/x/Statement.CSV"), "Statement");
    // Only at the end, where the QML took out the first anywhere (:251).
    assert_eq!(profile_name("/x/a.csv.backup.csv"), "a.csv.backup");
    assert_eq!(profile_name("/x/export.txt"), "export.txt");
    assert_eq!(profile_name("/x/.csv"), ".csv");
    assert_eq!(numbered("Monzo", 1), "Monzo");
    assert_eq!(numbered("Monzo", 2), "Monzo (2)");
    let taken = [
        profile(1, "Monzo", "Date", Some("Amount"), None),
        profile(2, "Monzo (2)", "Date", Some("Amount"), None),
        profile(3, "monzo (3)", "Date", Some("Amount"), None),
    ];
    assert_eq!(
        free_number("Monzo", &taken, 1),
        3,
        "letter for letter, as the book compares"
    );
    assert_eq!(free_number("Monzo", &taken, 4), 4);
    assert_eq!(free_number("Starling", &taken, 1), 1);
    assert_eq!(free_number("Monzo", &taken, 120), NAMES_AT_MOST);
    let unique = Failed::Refused {
        code: "sql".into(),
        message: "UNIQUE constraint failed: import_profile.name".into(),
    };
    assert!(name_taken(&unique));
    assert!(!name_taken(&Failed::Refused {
        code: "not_found".into(),
        message: "no such account: 9".into()
    }));
    assert!(!name_taken(&Failed::Stopped));
}

#[test]
fn the_notes_say_the_qmls_words_and_each_count_in_its_one_form_or_its_many() {
    assert_eq!(peeked_note(7, None), "7 rows in the file");
    assert_eq!(
        peeked_note(1, Some(("Monzo", Some("Current")))),
        "1 row in the file · matched profile “Monzo” → Current"
    );
    assert_eq!(
        peeked_note(2, Some(("Monzo", None))),
        "2 rows in the file · matched profile “Monzo”",
        "while the book has not listed its accounts"
    );
    assert_eq!(
        which_account(2),
        "2 saved profiles fit this file — which account is it?"
    );
    assert_eq!(profile_label("Monzo", Some("Current")), "Monzo → Current");
    assert_eq!(
        amounts_in("GBP", "Monzo", Some("Current")),
        "amounts in GBP, as the profile “Monzo” → Current reads the file"
    );
    assert_eq!(not_taken(&["a.csv"], HELD_READING), "a.csv was not read: a file was being read");
    assert_eq!(
        not_taken(&["a.csv", "b.csv"], HELD_CHOOSING),
        "2 files were not read: this tab's file chooser was open"
    );
    let staged = Staged {
        batch_id: 2,
        rows: 8,
        new: 5,
        duplicates: 2,
        errors: 1,
    };
    assert_eq!(
        staged_note(&staged, 0),
        "8 read · 5 new · 2 already imported · 1 unreadable"
    );
    assert_eq!(
        staged_note(&staged, 2),
        "8 read · 5 new · 2 already imported · 1 unreadable · 2 filed by the import rules"
    );
    assert_eq!(
        committed_note(&ImportCommitted {
            created: 5,
            duplicates: 0
        }),
        "5 transactions created"
    );
    assert_eq!(
        committed_note(&ImportCommitted {
            created: 1,
            duplicates: 1
        }),
        "1 transaction created · 1 row was already in the book, left out"
    );
    assert_eq!(
        reverted_note(5),
        "5 transactions removed — the ledger is as it was"
    );
    assert_eq!(
        reverted_note(1),
        "1 transaction removed — the ledger is as it was"
    );
}

/// A row as `import.rows` answers it, with what a test changes.
fn import_row(id: i64, state: &str, accepted: bool) -> ImportRow {
    ImportRow {
        id,
        line_no: id,
        occurred_on: Some(day(2026, 11, 2)),
        description: "NETFLIX.COM".into(),
        amount_minor: Some(-1099),
        state: state.into(),
        accepted,
        far_account_id: None,
        far_account: None,
        error: None,
    }
}

#[test]
fn a_rows_mark_says_its_state_and_a_tick_on_its_way_shows_at_once() {
    let scales = scales_of(&[("GBP", 2), ("JPY", 0)]);
    let rows = [
        import_row(1, "new", true),
        import_row(2, "new", false),
        import_row(3, "duplicate", false),
        ImportRow {
            error: Some("unparseable date".into()),
            occurred_on: None,
            amount_minor: None,
            ..import_row(4, "error", false)
        },
        ImportRow {
            far_account: Some("Groceries".into()),
            far_account_id: Some(9),
            amount_minor: Some(250_000),
            ..import_row(5, "committed", true)
        },
    ];
    let drawn = lines(&rows, &[(2, true)], "GBP", &scales);
    let marks: Vec<(&str, u32)> = drawn
        .iter()
        .map(|l| (l.mark.as_str(), l.mark_hex))
        .collect();
    assert_eq!(
        marks,
        [
            ("✓", OK_GREEN),
            ("✓…", TEXT_FAINT),
            ("=", TEXT_FAINT),
            ("!", WARN_AMBER),
            ("✓", OK_GREEN)
        ]
    );
    assert_eq!(drawn[1].pending, Some(true));
    assert_eq!(
        drawn.iter().map(|l| l.toggles).collect::<Vec<_>>(),
        [true, true, false, false, false]
    );
    // The date d/M/yyyy, or "—"; the error in amber in place of the words;
    // the far account, or "unclassified" in amber.
    assert_eq!(
        (drawn[0].date.as_str(), drawn[3].date.as_str()),
        ("2/11/2026", NO_DATE)
    );
    assert_eq!(
        (drawn[3].words.as_str(), drawn[3].words_hex),
        ("unparseable date", WARN_AMBER)
    );
    assert_eq!(
        (drawn[0].far.as_str(), drawn[0].far_hex),
        (UNCLASSIFIED, WARN_AMBER)
    );
    assert_eq!(
        (drawn[4].far.as_str(), drawn[4].far_hex),
        ("Groceries", TEXT_MUTED)
    );
    // The amount at the profile's currency's scale, red below nothing.
    assert_eq!(
        (drawn[0].amount.as_str(), drawn[0].amount_hex),
        ("-10.99", RED)
    );
    assert_eq!(
        (drawn[4].amount.as_str(), drawn[4].amount_hex),
        ("2500.00", OK_GREEN)
    );
    assert_eq!(drawn[3].amount, "");
    let yen = lines(&rows, &[], "JPY", &scales);
    assert_eq!(yen[0].amount, "-1099");
    // A row is queued once at most.
    let mut queue = vec![(2, true)];
    assert!(!enqueue(&mut queue, 2, false));
    assert!(enqueue(&mut queue, 1, false));
    assert_eq!(queue, [(2, true), (1, false)]);
}

/// The tab over a throwaway book, as of 5/12/2026, in a window tall
/// enough that nothing scrolls, with her home at `PICTURE_HOME` (the
/// kit's [`Shown`]): what the core is asked is written down, and the file
/// chooser is a stand-in.
fn shown(t: &Throwaway) -> Shown {
    Shown::over(t, Panel::Import, PICTURE_DOCUMENTS)
}

impl Shown {
    fn i(&self) -> Import {
        self.o.state.import
    }

    /// "Choose file…" pressed, and `path` chosen in the chooser.
    fn choose(&mut self, path: &str) {
        let label = if self.o.says(CHOOSE_FILE) {
            CHOOSE_FILE
        } else {
            CHOOSING
        };
        self.o.click_on(label);
        self.chooser.answer(Answer::Chosen(path.to_owned()));
        self.o.sync();
    }

    /// The chip of `header` in `field`'s row clicked.
    fn map(&mut self, field: Field, header: &str) {
        let chip = self.o.on_the_line_of(field.caption(), header);
        self.o.click(chip);
        self.o.sync();
    }

    /// What the note says, and in what tone.
    fn note(&self) -> Option<(String, Tone)> {
        self.i()
            .note
            .get_untracked()
            .map(|said| (said.text, said.tone))
    }
}

#[test]
fn a_file_chosen_is_peeked_and_read_with_the_profile_its_columns_fit() {
    let t = Throwaway::seeded("import-matched");
    let profile = monzo(&t);
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    assert_eq!(
        s.sent(reply::IMPORT_PROFILES).len(),
        1,
        "asked as the tab shows (:46)"
    );
    s.o.click_on(CHOOSE_FILE);
    // The chooser is asked for a file to open, a CSV or any (:155-160).
    let asked = s.chooser.asked.borrow()[0].clone();
    assert_eq!(asked.mode, Mode::Open);
    assert_eq!(asked.title, CHOOSER_TITLE);
    assert_eq!(
        asked.filters,
        [
            ("CSV files (*.csv)".to_owned(), vec!["*.csv".to_owned()]),
            ("All files (*)".to_owned(), vec!["*".to_owned()]),
        ]
    );
    assert_eq!((asked.name, asked.folder), (None, None));
    assert!(s.o.says(CHOOSING));
    s.chooser.answer(Answer::Chosen(path.clone()));
    s.o.sync();
    assert_eq!(s.sent(reply::PEEK), [json!({ "path": path })]);
    assert_eq!(s.i().profile.get_untracked(), Some(profile));
    // The profile is named with the account it reads into, as the book
    // has it.
    assert_eq!(
        s.note(),
        Some((
            "7 rows in the file · matched profile “Monzo” → Current".into(),
            Tone::Plain
        ))
    );
    assert!(!s.o.says(&which_account(1)) && !s.o.says("Monzo → Current"), "nothing to pick");
    assert!(s.o.says(READ_FILE));
    assert!(s.o.says(NOTHING_WRITTEN));
    assert!(!s.o.says(NO_PROFILE));
    // The file's name, whole; the next chooser opens in its folder.
    assert!(s.o.says("/monzo-2026-11.csv"));
    s.o.click_on(CHOOSE_FILE);
    let folder = Path::new(&path)
        .parent()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(s.chooser.asked.borrow()[1].folder, Some(folder));
    // A chooser cancelled changes nothing, and peeks nothing.
    s.chooser.answer(Answer::Cancelled);
    s.o.sync();
    assert_eq!(s.sent(reply::PEEK).len(), 1);
    assert_eq!(s.i().path.get_untracked(), path);
    assert_eq!(s.i().profile.get_untracked(), Some(profile));
    assert!(s.o.says(READ_FILE));
    assert_eq!(s.o.state.chooser.failed.get_untracked(), None);
}

#[test]
fn the_mapping_is_set_afresh_for_each_file() {
    let t = Throwaway::seeded("import-afresh");
    let first = statement(&t, "starling-1.csv", STARLING);
    let second = statement(&t, "starling-2.csv", STARLING);
    let mut s = shown(&t);
    s.choose(&first);
    assert!(s.o.says(NO_PROFILE));
    assert_eq!(s.note(), Some(("2 rows in the file".into(), Tone::Plain)));
    s.map(Field::Date, "Date");
    s.map(Field::Amount, "Amount (GBP)");
    s.map(Field::Description, "Counter Party");
    let chosen = Mapping {
        date: Some("Date".into()),
        amount: Some("Amount (GBP)".into()),
        description: Some("Counter Party".into()),
    };
    assert_eq!(s.i().map.get_untracked(), chosen);
    // What the first rows have in a column chosen shows under it.
    assert!(s.o.says("-84.20  ·  -27.35"));
    assert!(s.o.says("Octopus Energy  ·  Waitrose"));
    // The next file starts with nothing chosen, though its columns are the
    // same, where the QML kept the last file's (:44).
    s.choose(&second);
    assert_eq!(s.sent(reply::PEEK).len(), 2);
    assert_eq!(s.i().map.get_untracked(), Mapping::default());
    assert!(!s.o.says("-84.20  ·  -27.35"));
    let chip = s.o.on_the_line_of(Field::Date.caption(), "Date");
    assert_ne!(s.o.drawn_in(chip), token(GROUND), "no chip is chosen");
}

#[test]
fn a_second_profile_from_a_file_of_the_same_name_is_saved_as_name_2() {
    let t = Throwaway::seeded("import-name-2");
    let current = account(&t, "Current");
    let (first, second) = (t.dir.0.join("one"), t.dir.0.join("two"));
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    let mut s = shown(&t);
    // A file with columns of its own, then another of the same name with
    // others: each needs a profile.
    for (dir, text, amount) in [
        (&first, STARLING, "Amount (GBP)"),
        (
            &second,
            "Posted,Payee,Value\n03/11/2026,Octopus Energy,-84.20\n",
            "Value",
        ),
    ] {
        let path = dir.join("statement.csv");
        std::fs::write(&path, text).unwrap();
        s.choose(path.to_str().unwrap());
        assert!(s.o.says(NO_PROFILE));
        s.map(Field::Date, text.split(',').next().unwrap());
        s.map(Field::Amount, amount);
        s.i().into.set(Some(current));
        s.o.sync();
        s.o.click_on(SAVE_PROFILE);
        assert_eq!(s.note(), Some((PROFILE_SAVED.into(), Tone::Plain)));
    }
    let names: Vec<Value> = s
        .sent(reply::CREATE_PROFILE)
        .into_iter()
        .map(|params| params["name"].clone())
        .collect();
    assert_eq!(names, [json!("statement"), json!("statement (2)")]);
    let listed: Vec<String> = reply::import_profiles(&t.call(reply::IMPORT_PROFILES, json!({})))
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(listed, ["statement", "statement (2)"]);
}

#[test]
fn save_profile_takes_the_next_free_name_and_the_next_again_when_the_core_says_it_is_taken() {
    let t = Throwaway::seeded("import-names");
    let current = account(&t, "Current");
    // A profile of the file's name already, which these columns do not fit.
    t.call(
        reply::CREATE_PROFILE,
        json!({ "name": "statement", "date_format": DATE_FORMAT, "account_id": current,
                "mapping": { "date": "Posted", "amount": "Value" } }),
    );
    let path = statement(&t, "statement.csv", STARLING);
    let mut s = shown(&t);
    s.choose(&path);
    s.map(Field::Date, "Date");
    s.map(Field::Amount, "Amount (GBP)");
    assert!(s.o.says(SAVE_PROFILE));
    s.i().into.set(Some(current));
    // Taken behind the window's back, after the tab listed the profiles:
    // the core refuses it, and the next is sent.
    t.call(
        reply::CREATE_PROFILE,
        json!({ "name": "statement (2)", "date_format": DATE_FORMAT, "account_id": current,
                "mapping": { "date": "Posted", "amount": "Value" } }),
    );
    s.o.sync();
    s.o.click_on(SAVE_PROFILE);
    let sent = s.sent(reply::CREATE_PROFILE);
    let names: Vec<&str> = sent.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["statement (2)", "statement (3)"]);
    assert_eq!(
        sent[1],
        json!({ "name": "statement (3)", "date_format": "%d/%m/%Y", "account_id": current,
                "mapping": { "date": "Date", "amount": "Amount (GBP)", "description": "" } })
    );
    assert_eq!(s.note(), Some((PROFILE_SAVED.into(), Tone::Plain)));
    assert_eq!(
        s.o.state.core.error.get_untracked(),
        "",
        "the refusal is over"
    );
    let made = s.i().profile.get_untracked().unwrap();
    let names: Vec<String> = reply::import_profiles(&t.call(reply::IMPORT_PROFILES, json!({})))
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["statement", "statement (2)", "statement (3)"]);
    // The mapping goes, and the file is read with the profile saved.
    assert!(!s.o.says(NO_PROFILE));
    s.o.click_on(READ_FILE);
    assert_eq!(s.sent(reply::STAGE)[0]["profile_id"], made);
}

#[test]
fn read_the_file_stages_it_and_then_has_the_import_rules_file_it() {
    let t = Throwaway::seeded("import-read");
    let profile = monzo(&t);
    let groceries = account(&t, "Groceries");
    t.call(
        "import.create_rule",
        json!({ "name": "Tesco", "pattern": "TESCO", "sign": -1, "set_far_account_id": groceries }),
    );
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    s.choose(&path);
    let revision = s.o.state.core.revision.get_untracked();
    s.o.click_on(READ_FILE);
    let methods: Vec<String> = s
        .asked
        .borrow()
        .iter()
        .map(|(method, _)| method.clone())
        .filter(|method| method.starts_with("import.") && method != reply::IMPORT_PROFILES)
        .collect();
    assert_eq!(
        methods,
        [
            reply::PEEK,
            reply::STAGE,
            reply::CATEGORISE,
            reply::IMPORT_ROWS
        ]
    );
    assert_eq!(
        s.sent(reply::STAGE),
        [json!({ "profile_id": profile, "path": path, "source_name": "monzo-2026-11.csv" })]
    );
    let batch = s.i().batch.get_untracked().unwrap();
    assert_eq!(s.sent(reply::CATEGORISE), [json!({ "batch_id": batch })]);
    assert_eq!(s.sent(reply::IMPORT_ROWS), [json!({ "batch_id": batch })]);
    assert_eq!(s.o.state.core.revision.get_untracked(), revision + 2);
    assert_eq!(
        s.note(),
        Some((
            "7 read · 6 new · 0 already imported · 1 unreadable · 2 filed by the import rules"
                .into(),
            Tone::Plain
        ))
    );
    // The review: every row, the currency its amounts are in, and the
    // rules' account.
    assert_eq!(s.i().rows.with_untracked(Vec::len), 7);
    assert!(s.o.says(&amounts_in("GBP", "Monzo", Some("Current"))));
    assert!(s.o.says("-61.30"));
    assert!(s.o.says("unparseable amount"));
    let filed: Vec<_> =
        s.o.texts()
            .into_iter()
            .filter(|(text, _)| text == "Groceries")
            .map(|(_, rect)| rect)
            .collect();
    assert_eq!(filed.len(), 2, "both of Tesco's rows");
    for rect in filed {
        assert_eq!(s.o.drawn_in(rect), token(TEXT_MUTED));
    }
    assert!(!s.o.says(READ_FILE));
}

/// The review of [`MONZO`] read over `t` with the profile Monzo, in a
/// window, every row ticked but the unreadable one.
fn reviewing(t: &Throwaway) -> Shown {
    monzo(t);
    let path = statement(t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(t);
    s.choose(&path);
    s.o.click_on(READ_FILE);
    s
}

#[test]
fn commit_writes_the_payments_and_revert_takes_them_back_when_pressed_twice() {
    let t = Throwaway::seeded("import-commit");
    let mut s = reviewing(&t);
    // A click on a row unticks it, and its payment is not made.
    s.o.click_on("CAFE NERO 0112");
    let cafe = s.sent(reply::SET_ROW)[0]["id"].as_i64().unwrap();
    assert_eq!(
        s.sent(reply::SET_ROW),
        [json!({ "id": cafe, "accepted": false })]
    );
    let revision = s.o.state.core.revision.get_untracked();
    s.o.click_on(COMMIT);
    let batch = s.i().batch.get_untracked().unwrap();
    assert_eq!(s.sent(reply::IMPORT_COMMIT), [json!({ "batch_id": batch })]);
    assert_eq!(
        s.note(),
        Some(("5 transactions created".into(), Tone::Plain))
    );
    assert_eq!(s.o.state.core.revision.get_untracked(), revision + 1);
    // Read back from the book, in the account the profile reads into.
    assert_eq!(payments_found(&t, "NETFLIX"), ["NETFLIX.COM"]);
    assert_eq!(payments_found(&t, "TESCO").len(), 2);
    assert!(payments_found(&t, "CAFE NERO").is_empty());
    assert_eq!(payments_in(&t, "Current", "NETFLIX"), ["NETFLIX.COM"]);
    // Committed, Commit is off, and a click on it sends nothing: one
    // button is filled at a time.
    assert!(is_off(COMMIT));
    s.o.click_on(COMMIT);
    assert_eq!(s.sent(reply::IMPORT_COMMIT).len(), 1);
    // Committed rows tick no more: a click sends nothing.
    s.o.click_on("NETFLIX.COM");
    assert_eq!(s.sent(reply::SET_ROW).len(), 1);
    // Revert pressed once only arms it.
    s.o.click_on(REVERT);
    assert!(s.sent(reply::IMPORT_REVERT).is_empty());
    assert!(s.o.says(REVERT_ARMED));
    assert_eq!(payments_found(&t, "NETFLIX"), ["NETFLIX.COM"]);
    s.o.click_on(REVERT_ARMED);
    assert_eq!(s.sent(reply::IMPORT_REVERT), [json!({ "batch_id": batch })]);
    assert_eq!(
        s.note(),
        Some((
            "5 transactions removed — the ledger is as it was".into(),
            Tone::Plain
        ))
    );
    assert_eq!(s.o.state.core.revision.get_untracked(), revision + 2);
    assert!(payments_found(&t, "NETFLIX").is_empty());
    assert!(payments_found(&t, "TESCO").is_empty());
    assert!(s.o.says(REVERT));
    // Taken back, the batch can be committed again.
    assert!(!is_off(COMMIT));
}

#[test]
fn lines_of_a_statement_committed_before_are_marked_as_in_the_book_and_tick_nothing() {
    let t = Throwaway::seeded("import-overlap");
    let profile = monzo(&t);
    let october = t.call(
        reply::STAGE,
        json!({ "profile_id": profile, "csv": OCTOBER, "source_name": "monzo-2026-10.csv" }),
    );
    t.call(
        reply::IMPORT_COMMIT,
        json!({ "batch_id": october["batch_id"] }),
    );
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    s.choose(&path);
    s.o.click_on(READ_FILE);
    assert_eq!(
        s.note(),
        Some((
            "7 read · 4 new · 2 already imported · 1 unreadable".into(),
            Tone::Plain
        ))
    );
    let mut marks: Vec<(String, RectI)> =
        s.o.texts()
            .into_iter()
            .filter(|(text, _)| ["✓", "·", "=", "!"].contains(&text.as_str()))
            .collect();
    marks.sort_by_key(|(_, rect)| rect.y);
    let marks: Vec<&str> = marks.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(marks, ["=", "=", "✓", "✓", "✓", "!", "✓"]);
    s.o.click_on("SALARY ACME LTD");
    assert!(
        s.sent(reply::SET_ROW).is_empty(),
        "a line in the book already ticks nothing"
    );
}

#[test]
fn a_refusal_is_said_in_amber_and_start_again_lets_the_file_go() {
    let t = Throwaway::seeded("import-refused");
    let mut s = reviewing(&t);
    // Committed behind the window's back: the core refuses the window's.
    let batch = s.i().batch.get_untracked().unwrap();
    t.call(reply::IMPORT_COMMIT, json!({ "batch_id": batch }));
    s.o.click_on(COMMIT);
    let refused = format!("batch {batch} is already committed");
    assert_eq!(s.note(), Some((refused.clone(), Tone::Error)));
    let line = s.o.in_the_panel(&refused);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    // Refused as committed, Commit is off.
    assert!(is_off(COMMIT));
    // Start again: no file, no profile, nothing to read.
    s.o.click_on(START_AGAIN);
    assert_eq!(s.i().path.get_untracked(), "");
    assert_eq!(s.i().profile.get_untracked(), None);
    assert_eq!(s.i().batch.get_untracked(), None);
    assert!(!s.o.says(READ_FILE));
    assert!(!s.o.says(COMMIT));
    assert!(s.o.says(CHOOSE_FILE));
}

/// `uris`, dragged in from another program and dropped on the tab.
fn drop_on_the_tab(o: &mut Open, uris: &str) {
    let ui = &mut o.ui;
    let at = PointF::new(450.0, 400.0);
    ui.set_platform_drag(true);
    ui.handle_event(WindowEvent::DragEntered {
        position: at,
        mimes: vec!["text/uri-list".into()],
        modifiers: Modifiers::default(),
    });
    ui.update();
    ui.handle_event(WindowEvent::DragMoved {
        position: at,
        modifiers: Modifiers::default(),
    });
    ui.update();
    ui.handle_event(WindowEvent::DragDropped {
        position: at,
        action: DragAction::Copy,
    });
    ui.update();
    ui.handle_event(WindowEvent::DropData {
        mime: "text/uri-list".into(),
        bytes: uris.as_bytes().to_vec(),
    });
    o.sync();
}

#[test]
fn one_file_dropped_is_read_as_a_chosen_one_and_two_are_said() {
    let t = Throwaway::seeded("import-dropped");
    let profile = monzo(&t);
    let path = statement(&t, "monzo 2026-11.csv", MONZO);
    let mut s = shown(&t);
    let uri = format!("file://{}", path.replace(' ', "%20"));
    drop_on_the_tab(&mut s.o, &format!("{uri}\r\n"));
    assert_eq!(s.sent(reply::PEEK), [json!({ "path": path })]);
    assert_eq!(s.i().profile.get_untracked(), Some(profile));
    assert!(s.o.says(READ_FILE));
    let note = s.note();
    // Two: said in amber on a line of its own, and nothing read; what
    // shows stays, and the note says what it said.
    drop_on_the_tab(&mut s.o, &format!("{uri}\r\nfile:///elsewhere/b.csv\r\n"));
    assert_eq!(s.sent(reply::PEEK).len(), 1);
    assert_eq!(s.i().dropped.get_untracked(), Some(Said::error(ONE_FILE)));
    assert_eq!(s.note(), note);
    let line = s.o.in_the_panel(ONE_FILE);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    assert!(s.o.says(note.unwrap().0.as_str()));
    assert_eq!(s.i().path.get_untracked(), path);
    assert!(s.o.says(READ_FILE));
    assert!(s.chooser.asked.borrow().is_empty(), "no chooser");
    // The next file taken lets the line go.
    drop_on_the_tab(&mut s.o, &format!("{uri}\r\n"));
    assert_eq!(s.sent(reply::PEEK).len(), 2);
    assert!(!s.o.says(ONE_FILE));
}

#[test]
fn two_profiles_that_fit_a_file_are_asked_between_and_it_is_read_into_the_one_picked() {
    let t = Throwaway::seeded("import-which");
    let (current, savings) = (monzo(&t), monzo_savings(&t));
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    s.choose(&path);
    // Neither is taken: a line says why, in amber, over a chip for each, in
    // the book's order, named with the account it reads into.
    assert_eq!(s.i().profile.get_untracked(), None);
    assert_eq!(s.i().fits.get_untracked(), [current, savings]);
    assert_eq!(s.note(), Some(("7 rows in the file".into(), Tone::Plain)));
    let line = s.o.in_the_panel(&which_account(2));
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    let first = s.o.text("Monzo → Current");
    let second = s.o.text("Monzo savings → Savings");
    assert!(first.x < second.x && first.y == second.y, "{first:?} {second:?}");
    assert_ne!(s.o.drawn_in(first), token(GROUND), "no chip is chosen");
    assert_ne!(s.o.drawn_in(second), token(GROUND), "no chip is chosen");
    assert!(!s.o.says(NO_PROFILE), "no mapping");
    // Read the file is off, and nothing is staged until one is picked.
    assert!(is_off(READ_FILE));
    s.o.click_on(READ_FILE);
    read_file(s.o.state);
    s.o.sync();
    assert!(s.sent(reply::STAGE).is_empty());
    // Picked: its chip is chosen, red with ground on it, the line muted.
    s.o.click_on("Monzo savings → Savings");
    assert_eq!(s.i().profile.get_untracked(), Some(savings));
    let picked = s.o.text("Monzo savings → Savings");
    assert_eq!(s.o.drawn_in(picked), token(GROUND));
    assert_ne!(s.o.drawn_in(first), token(GROUND));
    let line = s.o.in_the_panel(&which_account(2));
    assert_eq!(s.o.drawn_in(line), token(TEXT_MUTED));
    assert!(!is_off(READ_FILE));
    s.o.click_on(READ_FILE);
    assert_eq!(s.sent(reply::STAGE)[0]["profile_id"], savings);
    assert!(s.o.says(&amounts_in("GBP", "Monzo savings", Some("Savings"))));
    assert!(!s.o.says(&which_account(2)), "read, there is nothing to pick");
    s.o.click_on(COMMIT);
    // Read back from the book: in the account picked, never the other.
    assert_eq!(payments_in(&t, "Savings", "NETFLIX"), ["NETFLIX.COM"]);
    assert!(payments_in(&t, "Current", "NETFLIX").is_empty());
}

#[test]
fn another_file_chosen_or_dropped_lets_the_profile_picked_go() {
    let t = Throwaway::seeded("import-which-again");
    let savings = (monzo(&t), monzo_savings(&t)).1;
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let october = statement(&t, "monzo-2026-10.csv", OCTOBER);
    let mut s = shown(&t);
    s.choose(&path);
    s.o.click_on("Monzo savings → Savings");
    assert_eq!(s.i().profile.get_untracked(), Some(savings));
    s.choose(&october);
    assert_eq!(s.i().profile.get_untracked(), None);
    assert!(is_off(READ_FILE));
    let chip = s.o.text("Monzo savings → Savings");
    assert_ne!(s.o.drawn_in(chip), token(GROUND), "no chip is chosen");
    s.o.click_on("Monzo savings → Savings");
    drop_on_the_tab(&mut s.o, &format!("file://{path}\r\n"));
    assert_eq!(s.sent(reply::PEEK).len(), 3);
    assert_eq!(s.i().profile.get_untracked(), None);
    assert!(is_off(READ_FILE));
    assert!(s.sent(reply::STAGE).is_empty());
}

#[test]
fn the_account_the_rows_belong_to_is_let_go_with_the_mapping() {
    let t = Throwaway::seeded("import-into-afresh");
    let current = account(&t, "Current");
    let first = statement(&t, "starling-1.csv", STARLING);
    let second = statement(&t, "starling-2.csv", STARLING);
    let mut s = shown(&t);
    s.choose(&first);
    s.i().into.set(Some(current));
    s.o.sync();
    s.choose(&second);
    assert_eq!(s.i().into.get_untracked(), None, "another file chosen");
    s.i().into.set(Some(current));
    s.o.sync();
    drop_on_the_tab(&mut s.o, &format!("file://{first}\r\n"));
    assert_eq!(s.sent(reply::PEEK).len(), 3);
    assert_eq!(s.i().into.get_untracked(), None, "another file dropped");
}

#[test]
fn or_drop_a_csv_here_is_under_choose_file_and_a_drop_held_says_what_held_it() {
    let t = Throwaway::seeded("import-or-drop");
    monzo(&t);
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    let (button, under) = (s.o.text(CHOOSE_FILE), s.o.text(OR_DROP));
    assert!(under.y >= button.y + button.height, "{button:?} {under:?}");
    assert!(under.x >= button.x - 16 && under.x < button.x + button.width);
    assert_eq!(s.o.drawn_in(under), token(TEXT_FAINT));
    // While the tab's own chooser shows, a drop is not taken, and a faint
    // line says what held it.
    s.o.click_on(CHOOSE_FILE);
    let uri = format!("file://{path}\r\n");
    drop_on_the_tab(&mut s.o, &uri);
    assert!(s.sent(reply::PEEK).is_empty());
    let held = not_taken(&["monzo-2026-11.csv"], HELD_CHOOSING);
    let line = s.o.in_the_panel(&held);
    assert_eq!(s.o.drawn_in(line), token(TEXT_FAINT));
    s.chooser.answer(Answer::Cancelled);
    s.o.sync();
    // Once it has closed, the same drop is taken, and the line goes.
    drop_on_the_tab(&mut s.o, &uri);
    assert_eq!(s.sent(reply::PEEK).len(), 1);
    assert!(!s.o.says(&held));
}

#[test]
fn another_tabs_chooser_holds_nothing_here_and_the_tabs_own_holds_its_writes() {
    let t = Throwaway::seeded("import-other-chooser");
    monzo(&t);
    let path = statement(&t, "monzo-2026-11.csv", MONZO);
    let mut s = shown(&t);
    // The brief's chooser shows: no second chooser opens, and a drop is
    // taken and the file read.
    s.o.state.chooser.ask(Asker::Brief, Ask::save("x"), |_| {});
    s.o.sync();
    assert!(is_off(CHOOSE_FILE));
    drop_on_the_tab(&mut s.o, &format!("file://{path}\r\n"));
    assert_eq!(s.sent(reply::PEEK).len(), 1);
    assert!(!is_off(READ_FILE));
    s.o.click_on(READ_FILE);
    assert_eq!(s.sent(reply::STAGE).len(), 1);
    s.chooser.answer(Answer::Cancelled);
    s.o.sync();
    // The tab's own shows: a row ticks nothing, and Commit is off.
    s.o.click_on(CHOOSE_FILE);
    assert_eq!(s.o.state.chooser.shows.get_untracked(), Some(Asker::Import));
    assert!(is_off(COMMIT));
    s.o.click_on("CAFE NERO 0112");
    s.o.click_on(COMMIT);
    assert!(s.sent(reply::SET_ROW).is_empty());
    assert!(s.sent(reply::IMPORT_COMMIT).is_empty());
    s.chooser.answer(Answer::Cancelled);
    s.o.sync();
    // The back up tab's shows: they go.
    s.o.state.chooser.ask(Asker::Backup, Ask::save("x"), |_| {});
    s.o.sync();
    s.o.click_on("CAFE NERO 0112");
    assert_eq!(s.sent(reply::SET_ROW).len(), 1);
    assert!(!is_off(COMMIT));
    s.o.click_on(COMMIT);
    assert_eq!(s.sent(reply::IMPORT_COMMIT).len(), 1);
    assert_eq!(payments_in(&t, "Current", "NETFLIX"), ["NETFLIX.COM"]);
    assert!(payments_found(&t, "CAFE NERO").is_empty());
}

#[test]
fn a_yen_statement_is_shown_at_the_yens_scale() {
    let t = Throwaway::seeded("import-yen");
    let yen = id_of(&t.call(
        "account.create",
        json!({ "name": "Yen wallet", "kind": "asset", "currency": "JPY",
                "opening_minor": 0, "opening_on": "2026-11-01" }),
    ));
    let path = statement(
        &t,
        "yen.csv",
        "Date,Description,Amount\n03/11/2026,KONBINI,-850\n05/11/2026,REFUND,1200\n07/11/2026,ODD,12.5\n",
    );
    let mut s = shown(&t);
    s.choose(&path);
    s.map(Field::Date, "Date");
    s.map(Field::Amount, "Amount");
    s.map(Field::Description, "Description");
    s.i().into.set(Some(yen));
    s.o.sync();
    s.o.click_on(SAVE_PROFILE);
    // The profile reads the file in the account's currency.
    let profiles = reply::import_profiles(&t.call(reply::IMPORT_PROFILES, json!({}))).unwrap();
    assert_eq!(profiles[0].currency, "JPY");
    s.o.click_on(READ_FILE);
    assert!(s.o.says(&amounts_in("JPY", "yen", Some("Yen wallet"))));
    assert!(s.o.says("-850"));
    assert!(s.o.says("1200"));
    assert!(!s.o.says("-8.50"));
    assert!(!s.o.says("12.00"));
    // A fraction of a yen is no amount.
    assert!(s.o.says("unparseable amount"));
}

/// What `import.rows` answers for [`MONZO`] staged with the profile
/// Monzo, made in a book of its own, and the batch's id.
fn monzo_rows(name: &str) -> (Value, i64) {
    let t = Throwaway::seeded(name);
    let profile = monzo(&t);
    let staged = t.call(
        reply::STAGE,
        json!({ "profile_id": profile, "csv": MONZO, "source_name": "monzo.csv" }),
    );
    let batch = staged["batch_id"].as_i64().unwrap();
    (
        t.call(reply::IMPORT_ROWS, json!({ "batch_id": batch })),
        batch,
    )
}

/// The id of the row of `rows` that says `description`.
fn row_id(rows: &Value, description: &str) -> i64 {
    rows.as_array()
        .unwrap()
        .iter()
        .find(|row| row["description"] == description)
        .and_then(|row| row["id"].as_i64())
        .unwrap()
}

/// The window over a fake core that answers `import.rows` with `rows`
/// and `arms` besides, its review open on `batch`.
fn over_the_fake(
    name: &str,
    rows: &Value,
    batch: i64,
    arms: &str,
) -> (Open, crate::core::tests::Scratch) {
    let scratch = scratch(name);
    let arms = format!(
        r#"        import.rows) answer "$line" {rows} ;;
{arms}"#,
        rows = quoted(rows),
    );
    let mut o = Open::over_the_fake(scripted(&scratch, &arms), Panel::Import);
    let state = o.state;
    heard_all(state);
    state.import.batch.set(Some(batch));
    heard_all(state);
    o.sync();
    (o, scratch)
}

#[test]
fn ticks_go_one_at_a_time_in_the_order_they_were_clicked_each_row_once() {
    let (rows, batch) = monzo_rows("import-ticks-book");
    let arms = r#"        import.set_row) held=$line ;;
        release) answer "$held" '{"id":0}'; answer "$line" '[]' ;;"#;
    let (mut o, scratch) = over_the_fake("import-ticks", &rows, batch, arms);
    let (state, i) = (o.state, o.state.import);
    let (netflix, pret, cafe) = (
        row_id(&rows, "NETFLIX.COM"),
        row_id(&rows, "PRET A MANGER"),
        row_id(&rows, "CAFE NERO 0112"),
    );
    let listed = scratch.asked(reply::IMPORT_ROWS).len();
    for name in [
        "NETFLIX.COM",
        "PRET A MANGER",
        "CAFE NERO 0112",
        "NETFLIX.COM",
        "PRET A MANGER",
    ] {
        o.click_on(name);
    }
    heard_all(state);
    // One on its way; each shows the tick it will have at once.
    assert_eq!(
        scratch.asked(reply::SET_ROW),
        [json!({ "id": netflix, "accepted": false })]
    );
    assert_eq!(
        i.queue.get_untracked(),
        [(netflix, false), (pret, false), (cafe, false)]
    );
    assert_eq!(o.texts().iter().filter(|(text, _)| text == "·…").count(), 3);
    // Commit, Revert and "Start again" wait for the queue.
    o.click_on(COMMIT);
    o.click_on(START_AGAIN);
    assert_eq!(i.batch.get_untracked(), Some(batch));
    // Each is sent once the last is answered: heard twice over.
    for sent in [2, 3] {
        state.request("release", json!({}), |_| {});
        heard_all(state);
        heard_all(state);
        o.sync();
        assert_eq!(scratch.asked(reply::SET_ROW).len(), sent);
        assert_eq!(
            scratch.asked(reply::IMPORT_ROWS).len(),
            listed,
            "no rows asked between"
        );
    }
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(
        scratch.asked(reply::SET_ROW),
        [
            json!({ "id": netflix, "accepted": false }),
            json!({ "id": pret, "accepted": false }),
            json!({ "id": cafe, "accepted": false }),
        ]
    );
    assert!(i.queue.get_untracked().is_empty());
    assert_eq!(
        scratch.asked(reply::IMPORT_ROWS).len(),
        listed + 1,
        "once after the last"
    );
    assert!(scratch.asked(reply::IMPORT_COMMIT).is_empty());
}

#[test]
fn while_another_panels_write_is_in_flight_nothing_here_is_sent_and_a_tick_queued_waits() {
    let (rows, batch) = monzo_rows("import-held-book");
    let arms = r#"        import.set_row) held=$line ;;
        anything) other=$line ;;
        release) answer "$held" '{"id":0}'; answer "$line" '[]' ;;
        free) answer "$other" '{}'; answer "$line" '[]' ;;"#;
    let (mut o, scratch) = over_the_fake("import-held", &rows, batch, arms);
    let (state, i) = (o.state, o.state.import);
    let (netflix, pret) = (row_id(&rows, "NETFLIX.COM"), row_id(&rows, "PRET A MANGER"));
    i.path.set("/home/someone/Downloads/monzo.csv".into());
    o.click_on("NETFLIX.COM");
    o.click_on("PRET A MANGER");
    heard_all(state);
    assert_eq!(scratch.asked(reply::SET_ROW).len(), 1);
    // Another panel writes; Netflix's tick is answered, and Pret's waits.
    state.write("anything", json!({}), |_| {});
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(reply::SET_ROW).len(), 1, "held");
    assert_eq!(i.queue.get_untracked(), [(pret, false)]);
    let line = o.in_the_panel(WAITING);
    assert_eq!(o.drawn_in(line), token(TEXT_FAINT));
    // Nothing else is sent: a click on a row, Commit, Revert.
    o.click_on("SALARY ACME LTD");
    o.click_on(COMMIT);
    o.click_on(REVERT);
    o.click_on(REVERT);
    heard_all(state);
    assert_eq!(i.queue.get_untracked(), [(pret, false)]);
    assert!(scratch.asked(reply::IMPORT_COMMIT).is_empty());
    assert!(scratch.asked(reply::IMPORT_REVERT).is_empty());
    // Answered: Pret's tick goes.
    state.request("free", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(
        scratch.asked(reply::SET_ROW),
        [
            json!({ "id": netflix, "accepted": false }),
            json!({ "id": pret, "accepted": false })
        ]
    );
    assert!(!o.says(WAITING));
}

#[test]
fn when_the_core_stops_mid_tick_the_queue_goes_and_the_qmls_words_are_said() {
    let (rows, batch) = monzo_rows("import-stops-book");
    let arms = r#"        import.set_row) held=$line ;;"#;
    let (mut o, scratch) = over_the_fake("import-stops", &rows, batch, arms);
    let (state, i) = (o.state, o.state.import);
    o.click_on("NETFLIX.COM");
    o.click_on("PRET A MANGER");
    heard_all(state);
    let stopped = Rc::new(std::cell::Cell::new(false));
    let told = stopped.clone();
    state.request("die", json!({}), move |_| told.set(true));
    minka_ipc::fake::until("the core's exit", || {
        anti_webui::core::channel::pump();
        stopped.get()
    });
    o.sync();
    assert_eq!(
        scratch.asked(reply::SET_ROW).len(),
        1,
        "the rest are not sent"
    );
    assert!(i.queue.get_untracked().is_empty());
    assert!(!i.sending.get_untracked());
    assert_eq!(
        i.note.get_untracked(),
        Some(Said::error(
            "the ledger core stopped before confirming — check whether the change was made \
             before trying again"
        ))
    );
    assert!(!o.says("·…"));
}
