//! The backups: how the backup is named and named again, what is asked
//! and said (`model`), and the panel in a window with no GPU, over a
//! throwaway book, made in a test's own directory, through
//! `minka_ledger::Book`, with a stand-in for the file chooser
//! (`kit::choose::tests::Shown`), or over a fake core that holds what it
//! is asked to write. No test reaches the desktop's chooser.

use super::model::*;
use super::*;
use crate::core::tests::{Scratch, book as named_book, quoted, scratch, scripted};
use crate::core::{Core, answered_by};
use crate::frame::tests::{Open, Throwaway, is_off, token};
use crate::kit::choose::tests::{HOME, Shown, folder};
use crate::kit::choose::{Answer, Places};
use crate::state::tests::heard_all;
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use minka_ipc::fake::until;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

/// Her folder for documents, where nothing is written: a fake core holds
/// what it is asked.
const DOCUMENTS: &str = "/home/someone/Documents";

fn on(y: i32, m: u32, d: u32) -> Naming {
    let mut naming = Naming {
        folder: DOCUMENTS.to_owned(),
        ..Naming::default()
    };
    naming.roll_to(day(y, m, d));
    naming
}

#[test]
fn a_name_is_dated_and_counted_from_the_second_backup() {
    let mut naming = on(2026, 12, 11);
    assert_eq!(naming.name(), "minka-ledger-2026-12-11.db");
    assert_eq!(
        naming.target(),
        "/home/someone/Documents/minka-ledger-2026-12-11.db"
    );
    // Each backup moves the counter on: the next does not open on the name
    // just taken (:228-229).
    naming.written();
    assert_eq!(naming.name(), "minka-ledger-2026-12-11-2.db");
    naming.written();
    assert_eq!(naming.name(), "minka-ledger-2026-12-11-3.db");
    // No folder, no target (:83).
    assert_eq!(Naming::default().target(), "");
}

#[test]
fn the_name_rolls_over_with_the_day_and_keeps_its_folder() {
    let mut naming = on(2026, 12, 11);
    naming.adopt("/media/stick/books/mine.sqlite");
    naming.written();
    // The same day changes nothing.
    let kept = naming.clone();
    naming.roll_to(day(2026, 12, 11));
    assert_eq!(naming, kept);
    // The next is today's name, counted from 1 and not chosen; the folder
    // she chose stays (:104-117).
    naming.roll_to(day(2026, 12, 12));
    assert_eq!(
        (naming.target(), naming.attempt, naming.chosen),
        ("/media/stick/books/minka-ledger-2026-12-12.db".to_owned(), 1, false)
    );
}

#[test]
fn its_own_name_is_tried_again_up_to_the_99th_and_no_further() {
    let mut naming = on(2026, 12, 11);
    for attempt in 1..ATTEMPTS_AT_MOST {
        assert_eq!(naming.attempt, attempt);
        assert_eq!(naming.taken(), Taken::TryNext, "at {attempt}");
    }
    // The 99th is refused too: said, with the 100th offered (:236-255).
    assert_eq!(naming.attempt, 99);
    assert_eq!(naming.taken(), Taken::Said);
    assert_eq!(naming.name(), "minka-ledger-2026-12-11-100.db");
}

#[test]
fn a_chosen_name_is_never_renamed_behind_her_back() {
    let mut naming = on(2026, 12, 11);
    naming.adopt("/home/someone/Backups/before the move.sqlite");
    assert_eq!(
        (naming.folder.as_str(), naming.stem.as_str(), naming.ext.as_str()),
        ("/home/someone/Backups", "before the move", ".sqlite")
    );
    assert_eq!(naming.target(), "/home/someone/Backups/before the move.sqlite");
    // Refused at once, and the next name offered, not tried (:238, :246-251).
    assert_eq!(naming.taken(), Taken::Said);
    assert_eq!(naming.name(), "before the move-2.sqlite");
    assert_eq!(naming.taken(), Taken::Said);
    assert_eq!(naming.name(), "before the move-3.sqlite");
}

#[test]
fn a_date_at_the_end_of_a_name_is_not_taken_for_a_counter() {
    // A greedy "-(digits)" at the end would read the 02 as a counter and
    // make 2026-09-3 (:74-76).
    let mut naming = on(2026, 12, 11);
    naming.adopt("/home/someone/minka-ledger-2026-09-02.db");
    assert_eq!(naming.stem, "minka-ledger-2026-09-02");
    assert_eq!(naming.attempt, 1);
    naming.written();
    assert_eq!(naming.name(), "minka-ledger-2026-09-02-2.db");
}

#[test]
fn a_chosen_path_is_split_once_as_the_qml_split_it() {
    let adopted = |path: &str| {
        let mut naming = on(2026, 12, 11);
        naming.adopt(path);
        (naming.folder, naming.stem, naming.ext)
    };
    let three = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    // No extension: ".db" (:184).
    assert_eq!(adopted("/srv/book"), three("/srv", "book", ".db"));
    // A dot in a folder is not an extension (:182).
    assert_eq!(adopted("/srv/v1.2/book"), three("/srv/v1.2", "book", ".db"));
    // The last dot is.
    assert_eq!(adopted("/srv/a.b.db"), three("/srv", "a.b", ".db"));
    // No slash: the folder there was stays (:180).
    assert_eq!(adopted("plain.db"), three(DOCUMENTS, "plain", ".db"));
    // Its only slash first: in "/", and written there, where the QML kept
    // the folder there was (:180).
    assert_eq!(adopted("/root.db"), three("/", "root", ".db"));
    let mut naming = on(2026, 12, 11);
    naming.adopt("/root.db");
    assert_eq!(naming.target(), "/root.db");
    naming.taken();
    assert_eq!(naming.target(), "/root-2.db");
}

#[test]
fn the_readable_copies_send_only_what_is_set() {
    let today = day(2026, 12, 11);
    let horizon = AsOf::of(today).horizon;
    let dates = (Some("2026-11-01".to_owned()), Some("2026-11-30".to_owned()));
    assert_eq!(
        copy_params(Readable::Json, "/d/a.json", dates.clone(), true, Some(horizon)),
        json!({ "path": "/d/a.json", "from": "2026-11-01", "to": "2026-11-30",
                "redact": true, "forecast_to": "2027-12-11" })
    );
    // The CSV never carries the forecast (:270-275).
    assert_eq!(
        copy_params(Readable::Csv, "/d/a.csv", dates, true, Some(horizon)),
        json!({ "path": "/d/a.csv", "from": "2026-11-01", "to": "2026-11-30", "redact": true })
    );
    // Redact off and no dates: none of them.
    assert_eq!(
        copy_params(Readable::Json, "/d/a.json", (None, None), false, None),
        json!({ "path": "/d/a.json" })
    );
    assert_eq!(snapshot_params("/d/b.db"), json!({ "path": "/d/b.db" }));
    assert_eq!(Readable::Json.name(today), "minka-ledger-2026-12-11.json");
    assert_eq!(Readable::Csv.name(today), "minka-ledger-2026-12-11.csv");
}

#[test]
fn what_is_said_is_the_qmls() {
    assert!(already_exists("io", "/d/b.db already exists"));
    assert!(!already_exists("io", "/d: Permission denied"));
    assert!(!already_exists("bad_param", "already exists"));
    assert_eq!(
        wrote(Readable::Json, "~/a.json", 1),
        "Wrote ~/a.json — 1 ledger line."
    );
    assert_eq!(wrote(Readable::Csv, "~/a.csv", 2), "Wrote ~/a.csv — 2 rows.");
    assert_eq!(wrote(Readable::Csv, "~/a.csv", 1), "Wrote ~/a.csv — 1 row.");
    assert_eq!(model::instead("b-2.db"), "Write b-2.db instead");
    assert_eq!(into("~/Documents"), "into ~/Documents/");
    assert!(model::backed_up("~/b.db").starts_with("Backed up to ~/b.db — a real book."));
    assert!(already_there("~/b.db").starts_with("~/b.db is already there. A backup never"));
}

impl Shown {
    fn b(&self) -> Backup {
        self.o.state.backup
    }
}

/// The account names in the book at `path`, opened as a book.
fn accounts_in(path: &Path) -> Vec<String> {
    let mut book = Book::open(path.to_str().unwrap()).unwrap();
    let list = book.call("account.list", json!({})).unwrap();
    list.as_array()
        .unwrap()
        .iter()
        .map(|account| account["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_backup_opens_as_the_book_and_the_core_refuses_a_second_at_its_path() {
    let t = Throwaway::seeded("backup-book");
    let (docs, documents) = folder(&t, "Documents");
    let mut s = Shown::over(&t, Panel::Export, &documents);
    let target = docs.join("minka-ledger-2026-12-05.db");
    assert!(s.o.says(DESCRIPTION) && s.o.says(RESTORE) && s.o.says(READABLE));
    s.o.click_on(BACK_UP_NOW);
    assert_eq!(
        s.sent(reply::SNAPSHOT),
        vec![json!({ "path": target.to_str().unwrap() })]
    );
    // A book: it opens, and has the seeded book's accounts.
    let mut accounts = accounts_in(&target);
    let mut seeded: Vec<String> = t
        .call("account.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .map(|account| account["name"].as_str().unwrap().to_owned())
        .collect();
    accounts.sort();
    seeded.sort();
    assert!(!accounts.is_empty());
    assert_eq!(accounts, seeded);
    // The core's own refusal of a second at that path.
    let again = t
        .book
        .borrow_mut()
        .call(reply::SNAPSHOT, snapshot_params(target.to_str().unwrap()))
        .unwrap_err();
    assert_eq!(again.code, "io");
    assert!(already_exists(again.code, &again.message), "{}", again.message);
    // What the panel says, in `okGreen`, and the next name.
    let said = model::backed_up(target.to_str().unwrap());
    let at = s.o.text(&said);
    assert_eq!(s.o.drawn_in(at), token(OK_GREEN));
    assert_eq!(s.b().naming.with_untracked(Naming::name), "minka-ledger-2026-12-05-2.db");
    // And the next backup goes there.
    s.o.click_on(BACK_UP_NOW);
    assert!(docs.join("minka-ledger-2026-12-05-2.db").is_file());
}

#[test]
fn on_its_own_name_the_next_is_taken_until_one_is_free() {
    let t = Throwaway::seeded("backup-next");
    let (docs, documents) = folder(&t, "Documents");
    for taken in ["minka-ledger-2026-12-05.db", "minka-ledger-2026-12-05-2.db"] {
        std::fs::write(docs.join(taken), "not a book").unwrap();
    }
    let mut s = Shown::over(&t, Panel::Export, &documents);
    s.o.click_on(BACK_UP_NOW);
    let tried: Vec<String> = s
        .sent(reply::SNAPSHOT)
        .iter()
        .map(|sent| sent["path"].as_str().unwrap().rsplit('/').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        tried,
        [
            "minka-ledger-2026-12-05.db",
            "minka-ledger-2026-12-05-2.db",
            "minka-ledger-2026-12-05-3.db"
        ]
    );
    // What was there is as it was.
    assert_eq!(std::fs::read_to_string(docs.join("minka-ledger-2026-12-05.db")).unwrap(), "not a book");
    assert!(!accounts_in(&docs.join("minka-ledger-2026-12-05-3.db")).is_empty());
    assert!(!s.b().collided.get_untracked());
    assert_eq!(s.b().naming.with_untracked(Naming::name), "minka-ledger-2026-12-05-4.db");
}

#[test]
fn a_chosen_path_that_is_there_is_said_and_the_next_name_offered() {
    let t = Throwaway::seeded("backup-chosen");
    let (docs, documents) = folder(&t, "Documents");
    let (elsewhere, _) = folder(&t, "Elsewhere");
    let mine = elsewhere.join("mine.db");
    std::fs::write(&mine, "the first backup").unwrap();
    let mut s = Shown::over(&t, Panel::Export, &documents);
    s.o.click_on(BACK_UP_AS);
    // The chooser is asked on the backup's folder and name (:312-320).
    let asked = s.chooser.asked.borrow()[0].clone();
    assert_eq!(asked.title, BACKUP_TITLE);
    assert_eq!(
        asked.filters,
        vec![
            ("SQLite book (*.db)".to_owned(), vec!["*.db".to_owned()]),
            ("All files (*)".to_owned(), vec!["*".to_owned()]),
        ]
    );
    assert_eq!(asked.name.as_deref(), Some("minka-ledger-2026-12-05.db"));
    assert_eq!(asked.folder.as_deref(), docs.to_str());
    s.chooser
        .answer(Answer::Chosen(mine.to_str().unwrap().to_owned()));
    s.o.sync();
    // Tried once, refused, never renamed: the file is as it was.
    assert_eq!(s.sent(reply::SNAPSHOT), vec![json!({ "path": mine.to_str().unwrap() })]);
    assert_eq!(std::fs::read_to_string(&mine).unwrap(), "the first backup");
    let said = already_there(mine.to_str().unwrap());
    let at = s.o.text(&said);
    assert_eq!(s.o.drawn_in(at), token(WARN_AMBER));
    // One button is filled: the way out, and "Back up now" is outlined
    // while it shows.
    let way_out = s.o.text("Write mine-2.db instead");
    assert_eq!(s.o.drawn_in(way_out), token(GROUND));
    let now = s.o.text(BACK_UP_NOW);
    assert_ne!(s.o.drawn_in(now), token(GROUND), "Back up now is filled too");
    assert!(!is_off(BACK_UP_NOW));
    // The way out names the file it writes.
    s.o.click_on("Write mine-2.db instead");
    assert_eq!(s.sent(reply::SNAPSHOT).len(), 2);
    assert!(!accounts_in(&elsewhere.join("mine-2.db")).is_empty());
    assert!(!s.o.says("Write mine-3.db instead"));
    assert!(!s.b().collided.get_untracked());
    // Gone, "Back up now" is filled again.
    let now = s.o.text(BACK_UP_NOW);
    assert_eq!(s.o.drawn_in(now), token(GROUND));
}

#[test]
fn the_readable_copies_are_asked_with_exactly_what_is_set_and_written() {
    let t = Throwaway::seeded("backup-copies");
    let (docs, documents) = folder(&t, "Documents");
    let mut s = Shown::over(&t, Panel::Export, &documents);
    let json_path = docs.join("minka-ledger-2026-12-05.json");
    let csv_path = docs.join("minka-ledger-2026-12-05.csv");
    // Nothing set: the path alone.
    s.o.click_on(WRITE_CSV);
    assert_eq!(s.sent(reply::EXPORT_CSV), vec![json!({ "path": csv_path.to_str().unwrap() })]);
    let rows = std::fs::read_to_string(&csv_path).unwrap().lines().count() - 1;
    let said = wrote(Readable::Csv, csv_path.to_str().unwrap(), rows as i64);
    let at = s.o.text(&said);
    assert_eq!(s.o.drawn_in(at), token(OK_GREEN));
    // From typed as she types a date, to as the core writes one, and both
    // toggles on.
    let b = s.b();
    b.from.set("1/11/2026".into());
    b.to.set("2026-11-30".into());
    s.o.click_on(REDACT);
    s.o.click_on(FORECAST);
    assert!(b.redact.get_untracked() && b.forecast.get_untracked());
    s.o.click_on(WRITE_JSON);
    s.o.click_on(WRITE_CSV);
    let horizon = crate::today::iso(AsOf::of(day(2026, 12, 5)).horizon);
    assert_eq!(
        s.sent(reply::BUNDLE),
        vec![json!({ "path": json_path.to_str().unwrap(), "from": "2026-11-01",
                     "to": "2026-11-30", "redact": true, "forecast_to": horizon })]
    );
    assert_eq!(
        s.sent(reply::EXPORT_CSV)[1],
        json!({ "path": csv_path.to_str().unwrap(), "from": "2026-11-01",
                "to": "2026-11-30", "redact": true })
    );
    let bundle: Value = serde_json::from_str(&std::fs::read_to_string(&json_path).unwrap()).unwrap();
    assert!(bundle["lines"].is_array());
    // What is not a date turns the four off, and nothing is sent.
    b.to.set("31/11/2026".into());
    s.o.sync();
    for label in [WRITE_JSON, WRITE_CSV, JSON_TO, CSV_TO] {
        assert!(is_off(label), "{label:?}");
        s.o.click_on(label);
    }
    assert_eq!((s.sent(reply::BUNDLE).len(), s.sent(reply::EXPORT_CSV).len()), (1, 2));
    assert_eq!(s.chooser.waiting(), 0);
}

#[test]
fn a_copy_chosen_once_from_or_to_is_not_a_date_says_nothing_was_written() {
    // To is typed as no date while the chooser shows: the chooser said
    // Save, and nothing is written, which is said in amber.
    let t = Throwaway::seeded("backup-not-dates");
    let (docs, documents) = folder(&t, "Documents");
    let mut s = Shown::over(&t, Panel::Export, &documents);
    s.o.click_on(CSV_TO);
    s.b().to.set("31/11/2026".into());
    let chosen = docs.join("for the accountant.csv");
    s.chooser
        .answer(Answer::Chosen(chosen.to_str().unwrap().to_owned()));
    s.o.sync();
    assert!(s.sent(reply::EXPORT_CSV).is_empty());
    assert!(!chosen.exists());
    let at = s.o.text(NOT_DATES);
    assert_eq!(s.o.drawn_in(at), token(WARN_AMBER));
    // A date again, and it is written by the button.
    s.b().to.set("30/11/2026".into());
    s.o.click_on(WRITE_CSV);
    assert_eq!(s.sent(reply::EXPORT_CSV).len(), 1);
    assert!(!s.o.says(NOT_DATES));
}

#[test]
fn a_copy_written_to_a_chosen_file_keeps_its_folder_for_the_next() {
    let t = Throwaway::seeded("backup-copy-as");
    let (docs, documents) = folder(&t, "Documents");
    let (away, _) = folder(&t, "Away");
    let mut s = Shown::over(&t, Panel::Export, &documents);
    s.o.click_on(JSON_TO);
    let asked = s.chooser.asked.borrow()[0].clone();
    assert_eq!(asked.title, JSON_TITLE);
    assert_eq!(asked.filters[0], ("JSON (*.json)".to_owned(), vec!["*.json".to_owned()]));
    assert_eq!(asked.name.as_deref(), Some("minka-ledger-2026-12-05.json"));
    assert_eq!(asked.folder.as_deref(), docs.to_str());
    // Written by the name she confirmed, with no suffix added.
    let chosen = away.join("for the accountant");
    s.chooser
        .answer(Answer::Chosen(chosen.to_str().unwrap().to_owned()));
    s.o.sync();
    assert_eq!(s.sent(reply::BUNDLE), vec![json!({ "path": chosen.to_str().unwrap() })]);
    assert!(chosen.is_file());
    assert_eq!(s.b().side_folder.get_untracked(), away.to_str().unwrap());
    // The backup's folder is not moved by it (:67-71).
    assert_eq!(s.b().naming.with_untracked(|n| n.folder.clone()), docs.to_str().unwrap());
}

// ---- over a fake core that holds the writes ----

/// The panel over a fake core that holds the backup it is asked for until
/// it is told `release`, and then answers it as written to today's name in
/// [`DOCUMENTS`], and holds each readable copy for good; any other method
/// it answers with an empty list. Her home is [`HOME`].
fn held(scratch: &Scratch) -> Open {
    let written = quoted(&json!({ "written": format!("{DOCUMENTS}/minka-ledger-2026-12-05.db") }));
    let arms = format!(
        "        {snapshot}) snap=$line ;;\n        {bundle}|{csv}) ;;\n        \
         release) answer \"$snap\" {written}; answer \"$line\" '[]' ;;",
        snapshot = reply::SNAPSHOT,
        bundle = reply::BUNDLE,
        csv = reply::EXPORT_CSV,
    );
    let mut o = Open::over_the_fake(scripted(scratch, &arms), Panel::Overview);
    o.state.places.set(Places {
        home: HOME.into(),
        documents: DOCUMENTS.into(),
    });
    o.state.open(Panel::Export);
    o.sync();
    o
}

/// Asks the core to answer the backup it holds, and waits until it has.
fn release(state: AppState) {
    let done = Rc::new(Cell::new(false));
    let told = done.clone();
    state.request("release", json!({}), move |_| told.set(true));
    until("the backup is answered", || {
        pump();
        done.get()
    });
}

#[test]
fn a_backup_in_flight_is_off_is_sent_once_and_keeps_its_name_as_the_date_turns() {
    let scratch = scratch("backup-held");
    let mut o = held(&scratch);
    let (state, b) = (o.state, o.state.backup);
    o.click_on(BACK_UP_NOW);
    heard_all(state);
    o.sync();
    // In flight: it says so, and both its buttons are off; the readable
    // copies are not.
    assert!(b.backing_up.get_untracked());
    assert!(is_off(BACKING_UP) && is_off(BACK_UP_AS));
    assert!(!is_off(WRITE_JSON) && !is_off(WRITE_CSV) && !is_off(JSON_TO));
    o.click_on(BACKING_UP);
    heard_all(state);
    assert_eq!(scratch.asked(reply::SNAPSHOT).len(), 1);
    // The date turns while it is in flight: its name stays.
    state.today.set(day(2026, 12, 6));
    o.sync();
    assert_eq!(b.naming.with_untracked(Naming::name), "minka-ledger-2026-12-05.db");
    // Answered: said, and the next is today's.
    release(state);
    o.sync();
    assert!(!b.backing_up.get_untracked());
    assert!(o.says(&model::backed_up("~/Documents/minka-ledger-2026-12-05.db")));
    assert_eq!(b.naming.with_untracked(Naming::name), "minka-ledger-2026-12-06.db");
    assert!(!is_off(BACK_UP_NOW));
}

#[test]
fn a_readable_copy_in_flight_is_off_and_sent_once_and_the_other_is_not() {
    let scratch = scratch("copy-held");
    let mut o = held(&scratch);
    let state = o.state;
    o.click_on(WRITE_CSV);
    heard_all(state);
    o.sync();
    assert!(state.backup.writing_csv.get_untracked());
    assert!(is_off(WRITING) && is_off(CSV_TO));
    assert!(!is_off(WRITE_JSON) && !is_off(JSON_TO) && !is_off(BACK_UP_NOW));
    o.click_on(WRITING);
    heard_all(state);
    assert_eq!(scratch.asked(reply::EXPORT_CSV).len(), 1);
    // The other is written meanwhile, and then both are in flight.
    o.click_on(WRITE_JSON);
    heard_all(state);
    assert_eq!(scratch.asked(reply::BUNDLE).len(), 1);
    assert!(state.backup.writing_json.get_untracked());
}

// ---- what is said ----

#[test]
fn when_the_core_stops_mid_write_each_panel_says_the_qmls_words() {
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    state.places.set(Places {
        home: HOME.into(),
        documents: DOCUMENTS.into(),
    });
    shows(state, day(2026, 12, 5));
    let b = state.backup;
    b.backing_up.set(true);
    super::backed_up(
        state,
        b.naming.with_untracked(Naming::target),
        Err(crate::core::Failed::Stopped),
    );
    assert_eq!(b.result.get_untracked(), Some(Said::error(Write::Backup.stopped())));
    assert!(!b.backing_up.get_untracked());
    // The name is not moved on: whether the file is whole is not known.
    assert_eq!(b.naming.with_untracked(Naming::name), "minka-ledger-2026-12-05.db");
    b.writing_csv.set(true);
    copied(state, Readable::Csv, Err(crate::core::Failed::Stopped));
    assert_eq!(b.side.get_untracked(), Some(Said::error(Write::Export.stopped())));
    assert!(!b.writing_csv.get_untracked());
    crate::brief::saved(state, Err(crate::core::Failed::Stopped));
    assert_eq!(
        state.brief.saved.get_untracked(),
        Some(Said::error(Write::Brief.stopped()))
    );
    // And with no core at all, the backup's own words (:209, :283).
    super::backed_up(state, String::new(), Err(crate::core::Failed::NotRunning));
    assert_eq!(
        b.result.get_untracked().unwrap().text,
        "The ledger core is not running — no backup can be taken."
    );
}

#[test]
fn at_the_windows_size_every_line_is_under_the_one_before_and_in_the_window() {
    // The window's own height, with what the panel says at most said:
    // the chooser's line, a backup's result with its way out, and a copy's.
    let t = Throwaway::seeded("backup-layout");
    let (docs, documents) = folder(&t, "Documents");
    std::fs::write(docs.join("minka-ledger-2026-12-05.db"), "there").unwrap();
    let answering = t.book.clone();
    let (mut o, ()) = Open::over(crate::frame::HEIGHT, move || {
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| {
            answered_by(&mut answering.borrow_mut(), method, params)
        }));
        state.places.set(Places {
            home: HOME.into(),
            documents,
        });
        state.follow_book();
        state.open(Panel::Export);
        (state, ())
    });
    let b = o.state.backup;
    b.naming.update(|naming| naming.chosen = true);
    o.click_on(BACK_UP_NOW);
    b.side.set(Some(Said::done("Wrote ~/Documents/a.csv — 12 rows.")));
    o.state.chooser.failed.set(Some("gone".into()));
    o.sync();
    let texts = o.texts();
    let top = |starts: &str| {
        texts
            .iter()
            .find(|(text, _)| text.starts_with(starts))
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("{starts:?} does not show"))
    };
    let lines = [
        top(Panel::Export.title()),
        top("The file chooser could not be used"),
        top(DESCRIPTION),
        top(RESTORE),
        top(BACK_UP_NOW),
        top(&format!("{}/minka-ledger-2026-12-05.db is already there", docs.display())),
        top("Write minka-ledger-2026-12-05-2.db instead"),
        top(READABLE),
        top(REDACT),
        top(WRITE_JSON),
        top("into "),
        top("Wrote ~/Documents/a.csv"),
    ];
    for pair in lines.windows(2) {
        let (above, below) = (pair[0], pair[1]);
        let gap = below.y - (above.y + above.height);
        // 8 between lines, more where a button or a field is higher than
        // its label, and never a line over another or far below it.
        assert!((0..=32).contains(&gap), "{above:?} then {below:?}");
    }
    let last = lines[lines.len() - 1];
    assert!(last.y + last.height <= crate::frame::HEIGHT - 26, "{last:?}");
}

#[test]
fn the_panel_has_no_close_and_its_words_are_the_qmls() {
    let t = Throwaway::seeded("backup-words");
    let (_, documents) = folder(&t, "Documents");
    let mut s = Shown::over(&t, Panel::Export, &documents);
    assert!(s.o.says(Panel::Export.title()));
    assert!(!s.o.says("Close"));
    for words in [DESCRIPTION, RESTORE, READABLE, BACK_UP_NOW, BACK_UP_AS, WRITE_JSON, WRITE_CSV,
                  JSON_TO, CSV_TO, REDACT, FORECAST] {
        assert!(s.o.says(words), "{words:?}");
    }
    assert!(s.o.says("/minka-ledger-2026-12-05.db"));
    let restore = s.o.text(RESTORE);
    assert_eq!(s.o.drawn_in(restore), token(TEXT_MUTED));
}
