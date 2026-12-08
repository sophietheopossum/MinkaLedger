//! Emptying the book: what it asks and says (`model`), and the panel in a
//! window with no GPU, over a stand-in core that writes down what it is
//! asked, over the fake core process, and over a throwaway book, made in a
//! test's own directory, through `minka_ledger::Book`: the one kind of
//! book a test empties.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book, fake_program, holding, scratch};
use crate::frame::HEIGHT;
use crate::frame::tests::{Open, Throwaway, runs, token};
use crate::shot::SEED_TABLES;
use crate::state::Destination;
use crate::state::tests::{Asked, asked_for, heard_all, nothing_coming};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use minka_ipc::fake::until;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[test]
fn the_question_is_the_qmls_and_its_answer_is_read_by_column() {
    // DangerZone.qml:46-50, to the letter.
    let qml = "SELECT (SELECT COUNT(*) FROM account) accounts, (SELECT COUNT(*) FROM txn) txns,"
        .to_owned()
        + " (SELECT COUNT(*) FROM posting) postings, (SELECT COUNT(*) FROM series) series,"
        + " (SELECT COUNT(*) FROM scenario) scenarios,"
        + " (SELECT COUNT(*) FROM import_batch) batches";
    assert_eq!(COUNTS_SQL, qml);
    assert_eq!(counts_params(), json!({ "sql": qml }));
    let answer = json!({
        "columns": ["accounts", "txns", "postings", "series", "scenarios", "batches"],
        "rows": [[10, 13, 26, 2, 1, 0]], "row_count": 1, "truncated": false,
    });
    assert_eq!(
        counts(&answer),
        Ok(Counts {
            accounts: 10,
            txns: 13,
            postings: 26,
            series: 2,
            scenarios: 1,
            batches: 0,
        })
    );
    // By name, in any order.
    let turned = json!({
        "columns": ["batches", "scenarios", "series", "postings", "txns", "accounts"],
        "rows": [[0, 1, 2, 26, 13, 10]],
    });
    assert_eq!(counts(&turned), counts(&answer));
    for (wrong, why) in [
        (json!([]), "columns is not a list"),
        (json!({ "columns": ["accounts"], "rows": [] }), "rows[0] is not a list"),
        (
            json!({ "columns": ["accounts"], "rows": [[1]] }),
            "there is no column txns",
        ),
        (
            json!({ "columns": ["accounts", "txns", "postings", "series", "scenarios", "batches"],
                    "rows": [[1, "2", 3, 4, 5, 6]] }),
            "rows[0].txns is not a whole number",
        ),
    ] {
        let read = counts(&wrong).unwrap_err();
        assert_eq!((read.method, read.why.as_str()), (QUERY, why), "{wrong}");
    }
}

#[test]
fn what_goes_is_said_in_the_right_number_of_each() {
    // DangerZone.qml:62-66, :118-134.
    let all = |n| Counts {
        accounts: n,
        txns: n,
        postings: n,
        series: n,
        scenarios: n,
        batches: n,
    };
    assert_eq!(
        removes(&all(1)),
        "This removes 1 account, 1 transaction (1 posting), 1 recurring payment, 1 scenario \
         and 1 import batch."
    );
    assert_eq!(
        removes(&all(2)),
        "This removes 2 accounts, 2 transactions (2 postings), 2 recurring payments, 2 \
         scenarios and 2 import batches."
    );
    // Accounts and nothing else is not empty.
    assert_eq!(
        removes(&Counts {
            accounts: 3,
            ..Counts::default()
        }),
        "This removes 3 accounts, 0 transactions (0 postings), 0 recurring payments, 0 \
         scenarios and 0 import batches."
    );
    // No account and no payment is empty, whatever else (:68-69).
    let scenarios_only = Counts {
        scenarios: 2,
        ..Counts::default()
    };
    assert!(scenarios_only.is_empty());
    assert_eq!(removes(&Counts::default()), ALREADY_EMPTY);
    assert_eq!(
        ALREADY_EMPTY,
        "This book is already empty — there is nothing to remove."
    );
}

#[test]
fn only_delete_typed_exactly_turns_the_button_on() {
    // DangerZone.qml:70-72: not trimmed, not folded to one case.
    assert!(armed("DELETE"));
    for typed in ["", "delete", "Delete", " DELETE", "DELETE ", "DELET", "DELETED", "DELETE\n"] {
        assert!(!armed(typed), "{typed:?}");
    }
    assert_eq!(reset_params(), json!({ "confirm": "DELETE" }));
    assert_eq!(FIELD_LABEL, "type DELETE to enable");
    assert_eq!(
        (button_label(false), button_label(true)),
        ("Empty the book", "Emptying…")
    );
}

#[test]
fn what_emptying_came_to_is_how_many_tables_and_where_the_copy_is() {
    // src/lib.rs, "book.reset"; DangerZone.qml:84-87, :193.
    let answer = json!({ "backup": "/b/book-before-reset-20261208-101500.db",
                         "cleared": { "account": 10, "txn": 13, "posting": 26 } });
    assert_eq!(
        emptied(&answer),
        Ok(Emptied {
            tables: 3,
            backup: "/b/book-before-reset-20261208-101500.db".into(),
        })
    );
    assert_eq!(result_line(3), "The book is empty. 3 tables were cleared.");
    assert_eq!(result_line(1), "The book is empty. 1 table was cleared.");
    assert_eq!(
        backup_line("/b/x.db"),
        "The previous book is saved at /b/x.db"
    );
    assert!(emptied(&json!([])).is_err());
    assert!(emptied(&json!({ "backup": "/b" })).is_err());
}

// ---- the panel in a window ----

/// What the stand-in's book holds, whether its question is refused, and
/// whether it is answered with what does not read.
#[derive(Clone)]
struct Held {
    holds: Rc<RefCell<Counts>>,
    refuses: Rc<Cell<bool>>,
    unreadable: Rc<Cell<bool>>,
}

fn counts_answer(counts: &Counts) -> Value {
    json!({
        "columns": ["accounts", "txns", "postings", "series", "scenarios", "batches"],
        "rows": [[counts.accounts, counts.txns, counts.postings, counts.series,
                  counts.scenarios, counts.batches]],
    })
}

/// A stand-in core that writes down what it is asked, answers the question
/// with what `book` holds, or refuses it, or answers it with an empty
/// object, while `book` says so, and empties it at `book.reset`, answering
/// with a copy beside the book and three tables cleared.
fn stand_in(book: Held) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 8));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            QUERY if book.refuses.get() => {
                Err(json!({ "code": "sql", "message": "database is locked" }))
            }
            QUERY if book.unreadable.get() => Ok(json!({})),
            QUERY => Ok(counts_answer(&book.holds.borrow())),
            RESET => {
                *book.holds.borrow_mut() = Counts::default();
                Ok(json!({
                    "backup": "/try/minka-ledger/book-before-reset-20261208-101500.db",
                    "cleared": { "account": 10, "txn": 13, "posting": 26 },
                }))
            }
            "forecast.project" => Ok(nothing_coming(&params)),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

struct Shown {
    o: Open,
    asked: Asked,
    book: Held,
}

impl Shown {
    /// The window over the stand-in, on the account manager, its book
    /// holding `holds`.
    fn new(holds: Counts) -> Shown {
        let book = Held {
            holds: Rc::new(RefCell::new(holds)),
            refuses: Rc::new(Cell::new(false)),
            unreadable: Rc::new(Cell::new(false)),
        };
        let given = book.clone();
        let (o, asked) = Open::over(HEIGHT, move || {
            let (state, asked) = stand_in(given);
            state.open(Panel::Accounts);
            (state, asked)
        });
        Shown { o, asked, book }
    }

    fn e(&self) -> Emptying {
        self.o.state.emptying
    }

    /// "empty this book…" in the manager.
    fn open(&mut self) {
        self.o.click_on(crate::manager::model::EMPTY_THIS_BOOK);
    }

    /// What is typed in the field, the field given the keys first.
    fn type_in(&mut self, text: &str) {
        self.e().inputs.field.focus();
        self.o.sync();
        self.o.type_in(text);
    }

    /// A click on "Empty the book".
    fn press(&mut self) {
        let at = self.o.text(button_label(false));
        self.o.click(at);
        self.o.sync();
    }
}

fn seeded_counts() -> Counts {
    Counts {
        accounts: 10,
        txns: 14,
        postings: 28,
        series: 2,
        scenarios: 1,
        batches: 0,
    }
}

#[test]
fn it_says_what_goes_and_the_button_is_on_only_for_delete_typed_exactly() {
    let mut s = Shown::new(seeded_counts());
    s.open();
    let e = s.e();
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Danger);
    assert_eq!(s.o.state.lit(), Destination::Overview);
    // Asked as it opens, the QML's question exactly.
    assert_eq!(asked_for(&s.asked, QUERY), [json!({ "sql": COUNTS_SQL })]);
    let line = s.o.text(&removes(&seeded_counts()));
    assert_eq!(s.o.drawn_in(line), token(TEXT));
    let copy = s.o.text(COPY);
    assert_eq!(s.o.drawn_in(copy), token(OK_GREEN));
    // An amber warning: its title, its line and the button.
    let title = s.o.text("EMPTY THIS BOOK");
    assert_eq!(s.o.drawn_in(title), token(WARN_AMBER));
    let scene = s.o.settled();
    let amber_lined = crate::frame::tests::quads(&scene)
        .into_iter()
        .any(|q| q.border_color == token(WARN_AMBER) && q.border_widths == [1; 4]);
    assert!(amber_lined, "the box is lined in warnAmber");
    // Off while the word is not typed exactly.
    for typed in ["delete", " DELETE", "DELETE "] {
        e.typed.set(String::new());
        s.type_in(typed);
        assert_eq!(e.typed.get_untracked(), typed);
        s.press();
        assert!(asked_for(&s.asked, RESET).is_empty(), "{typed:?}");
    }
    // Off, it is filled as any button that is off; on, `warnAmber` with
    // `ground` on it (Sophie's pick, 8/12/2026).
    let amber_filled = |s: &mut Shown| {
        let scene = s.o.settled();
        crate::frame::tests::quads(&scene)
            .into_iter()
            .any(|q| q.background == token(WARN_AMBER))
    };
    assert!(!amber_filled(&mut s));
    e.typed.set(String::new());
    s.type_in("DELETE");
    assert!(amber_filled(&mut s));
    let label = s.o.text(button_label(false));
    assert_eq!(s.o.drawn_in(label), token(GROUND));
    s.press();
    assert_eq!(asked_for(&s.asked, RESET), [json!({ "confirm": "DELETE" })]);
    // The result, and the copy's path in okGreen monospace; the field
    // cleared; what the book holds asked again, and the window's book.
    let result = s.o.text("The book is empty. 3 tables were cleared.");
    assert_eq!(s.o.drawn_in(result), token(TEXT));
    let backup = s.o.text(
        "The previous book is saved at /try/minka-ledger/book-before-reset-20261208-101500.db",
    );
    assert_eq!(s.o.drawn_in(backup), token(OK_GREEN));
    let scene = s.o.settled();
    let run = runs(&scene)
        .into_iter()
        .find(|(_, x, y)| {
            *x >= backup.x as f32 - 1.0
                && *y >= backup.y as f32
                && *y <= (backup.y + backup.height) as f32
        })
        .unwrap()
        .0;
    assert!(anti_webui::app::headless::spread(&run) < 0.05, "monospace");
    assert_eq!(e.typed.get_untracked(), "");
    assert_eq!(asked_for(&s.asked, QUERY).len(), 2);
    let after: Vec<String> = s
        .asked
        .borrow()
        .iter()
        .skip_while(|(method, _)| method != RESET)
        .map(|(method, _)| method.clone())
        .collect();
    assert!(after.contains(&"account.balances".to_owned()), "{after:?}");
    // Now empty: said faint, and only Close.
    let empty = s.o.text(ALREADY_EMPTY);
    assert_eq!(s.o.drawn_in(empty), token(TEXT_FAINT));
    assert!(!s.o.says(COPY));
    assert!(!s.o.says("Cancel"));
    assert!(s.o.says("Close"));
    assert_eq!(*s.book.holds.borrow(), Counts::default());
}

#[test]
fn cancel_and_close_go_back_to_the_manager_and_it_starts_afresh_each_time() {
    let mut s = Shown::new(seeded_counts());
    let e = s.e();
    s.open();
    s.type_in("DELE");
    s.o.click_on("Cancel");
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Accounts);
    assert!(s.o.says("EDIT ACCOUNTS"));
    // Again: the field is cleared, and the book asked again.
    s.open();
    assert_eq!(e.typed.get_untracked(), "");
    assert_eq!(asked_for(&s.asked, QUERY).len(), 2);
    // Emptied, then left and opened again: what it came to is gone.
    s.type_in("DELETE");
    s.press();
    assert!(e.emptied.get_untracked().is_some());
    s.o.click_on("Close");
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Accounts);
    s.open();
    assert_eq!(e.emptied.get_untracked(), None);
    assert!(!s.o.says("The book is empty. 3 tables were cleared."));
    assert!(s.o.says(ALREADY_EMPTY));
    // The overview's tab leads back to the overview.
    let tab = s.o.text("overview");
    s.o.click(tab);
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Overview);
}

#[test]
fn a_question_refused_is_said_in_amber_and_not_reading_for_ever() {
    let mut s = Shown::new(seeded_counts());
    s.book.refuses.set(true);
    s.open();
    // The header says it too, as it says every refusal of a question.
    let line = s.o.in_the_panel("database is locked");
    assert!(line.y > s.o.text("EMPTY THIS BOOK").y);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    assert!(!s.o.says(READING));
    // An answer that does not read, the same: said so, in amber.
    s.book.refuses.set(false);
    s.book.unreadable.set(true);
    s.o.click_on("Cancel");
    s.open();
    let line = s.o.text("could not read analysis.query: columns is not a list");
    assert!(line.y > s.o.text("EMPTY THIS BOOK").y);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    assert!(!s.o.says(READING));
}

// ---- over the fake core process ----

#[test]
fn two_quick_presses_empty_it_once_and_a_core_that_stops_says_to_check() {
    let scratch = scratch("emptying-twice");
    let mut o = Open::over_the_fake(fake_program(&scratch), Panel::Danger);
    let (state, e) = (o.state, o.state.emptying);
    heard_all(state);
    e.inputs.field.focus();
    o.sync();
    o.type_in("DELETE");
    let button = o.text(button_label(false));
    o.click(button);
    assert!(e.saving.get_untracked());
    assert!(o.says(button_label(true)));
    o.click(button);
    o.click(button);
    heard_all(state);
    assert_eq!(scratch.methods(|m| m == RESET).len(), 1);
    // The fake answers with nothing that reads: said so, in amber.
    let said = e.said.get_untracked().unwrap();
    assert!(said.text.starts_with("could not read book.reset"), "{}", said.text);

    // A core that holds the emptying, and then ends.
    let scratch = scratch_two();
    let mut o = Open::over_the_fake(holding(&scratch, RESET), Panel::Danger);
    let (state, e) = (o.state, o.state.emptying);
    heard_all(state);
    e.inputs.field.focus();
    o.sync();
    o.type_in("DELETE");
    let button = o.text(button_label(false));
    o.click(button);
    assert!(e.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !e.saving.get_untracked()
    });
    let stopped = Write::Emptying.stopped();
    assert!(stopped.contains("check whether the book was emptied"));
    let line = o.text(stopped);
    assert_eq!(o.drawn_in(line), token(WARN_AMBER));
}

fn scratch_two() -> Scratch {
    scratch("emptying-stopped")
}

#[test]
fn emptying_asked_twice_before_the_core_answers_is_sent_once() {
    // The button is off while it is in flight; asked twice anyway, as two
    // presses taken in one frame would ask, it is still sent once
    // (`write_once_or`).
    let scratch = scratch("emptying-once");
    let mut o = Open::over_the_fake(fake_program(&scratch), Panel::Danger);
    let state = o.state;
    heard_all(state);
    state.emptying.typed.set(TOKEN.to_owned());
    o.sync();
    empty_it(state);
    empty_it(state);
    heard_all(state);
    assert_eq!(scratch.methods(|m| m == RESET).len(), 1);
}

// ---- over a book ----

#[test]
fn over_a_throwaway_book_it_is_emptied_beside_a_copy_and_says_so() {
    // A book of this test's own, in its own directory, which goes with it.
    let t = Throwaway::seeded("emptying-book");
    let mut o = Open::over_a_book(&t, HEIGHT, Panel::Accounts);
    let state = o.state;
    let e = state.emptying;
    // What the book holds, as the core counts it.
    let held = counts(&t.call(QUERY, counts_params())).unwrap();
    assert_eq!(held, seeded_counts());
    o.click_on(crate::manager::model::EMPTY_THIS_BOOK);
    assert!(o.says(&removes(&held)));
    e.inputs.field.focus();
    o.sync();
    o.type_in("DELETE");
    let button = o.text(button_label(false));
    o.click(button);
    o.sync();
    // The copy beside the book, in this test's directory; the panel says
    // where, and how many tables were cleared.
    let done = e.emptied.get_untracked().expect("emptied");
    let backup = std::path::Path::new(&done.backup);
    assert_eq!(backup.parent(), Some(t.dir.0.as_path()));
    let name = backup.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("book-before-reset-") && name.ends_with(".db"), "{name}");
    assert!(backup.is_file());
    assert_eq!(done.tables, SEED_TABLES, "what emptying-done says");
    assert!(o.says(&result_line(SEED_TABLES)));
    assert!(o.says(&backup_line(&done.backup)));
    // The copy holds the book as it was.
    let mut copy = Book::open(backup.to_str().unwrap()).unwrap();
    let kept = counts(&copy.call(QUERY, counts_params()).unwrap()).unwrap();
    assert_eq!(kept, seeded_counts());
    drop(copy);
    // The book is empty, the panel asked it again and says so, and the
    // window's book was asked again: no account is left in it.
    let now = counts(&t.call(QUERY, counts_params())).unwrap();
    assert_eq!(now, Counts::default());
    assert_eq!(e.holds.get_untracked(), Some(Ok(Counts::default())));
    assert!(o.says(ALREADY_EMPTY));
    let balances = state.loaded.get_untracked().balances.unwrap();
    assert_eq!(balances, json!([]));
    // The currencies are kept (src/lib.rs, "book.reset").
    let currencies = t.call("currency.list", json!({}));
    assert!(!currencies.as_array().unwrap().is_empty());
    // Close: the manager, with no account to list.
    o.click_on("Close");
    assert_eq!(state.panel.get_untracked(), Panel::Accounts);
    assert!(!o.says("Current"));
}
