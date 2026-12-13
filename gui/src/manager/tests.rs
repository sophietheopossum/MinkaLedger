//! The account manager: what it makes of `account.list` and of what is
//! typed (`model`), and the panel itself in a window with no GPU, over a
//! stand-in core that writes down what it is asked, over the fake core
//! process, and over a throwaway book through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::tests::{
    Scratch, book as named_book, fake_program, holding, quoted, scratch, scripted,
};
use crate::core::{Core, Failed};
use crate::frame::HEIGHT;
use crate::frame::tests::{NONE, Open, Throwaway, quads, token};
use crate::kit::focus::has_the_keys;
use crate::kit::money::{Amount, amount};
use crate::model::reply::Account;
use crate::model::tests::scales as scales_of;
use crate::state::Destination;
use crate::state::tests::{Asked, asked_for, heard_all, nothing_coming};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use anti_webui::core::scene::{Primitive, Scene};
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// An account as `account.list` answers one, with what a test changes
/// laid over it.
fn account(id: i64, name: &str, kind: &str, over: Value) -> Value {
    let mut row = json!({
        "id": id, "name": name, "kind": kind, "currency": "GBP", "parent_id": null,
        "system": false, "closed": false, "postings": 0, "series": 0, "rules": 0,
        "imports": 0, "children": 0,
    });
    for (key, value) in over.as_object().unwrap() {
        row[key] = value.clone();
    }
    row
}

/// The stand-in's book, as `account.list` answers it, in the core's order.
fn accounts_answer() -> Value {
    json!([
        account(1, "Current", "asset", json!({ "postings": 3 })),
        account(4, "Holiday fund", "asset", json!({})),
        account(3, "Joint account", "asset", json!({ "postings": 1 })),
        account(2, "Savings", "asset", json!({ "postings": 2, "series": 1 })),
        account(10, "Yen jar", "asset", json!({ "currency": "JPY", "postings": 1 })),
        account(6, "Conversion:GBP", "conversion", json!({ "system": true, "postings": 2 })),
        account(5, "Opening balances (GBP)", "equity", json!({ "postings": 4 })),
        account(9, "Rent", "expense",
                json!({ "postings": 1, "rules": 1, "imports": 2, "children": 1 })),
        account(7, "Card", "liability", json!({ "postings": 2 })),
        account(8, "Old card", "liability", json!({ "postings": 1, "closed": true })),
    ])
}

fn read_accounts() -> Vec<Account> {
    crate::model::reply::accounts(&accounts_answer()).unwrap()
}

fn row_named(name: &str) -> Row {
    rows(&read_accounts())
        .into_iter()
        .find(|row| row.name == name)
        .unwrap()
}

#[test]
fn a_row_for_every_account_but_the_books_own_each_saying_what_uses_it() {
    // AccountAdmin.qml:47-60, :194-198.
    let rows = rows(&read_accounts());
    assert_eq!(
        rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(),
        [
            "Current",
            "Holiday fund",
            "Joint account",
            "Savings",
            "Yen jar",
            "Opening balances (GBP)",
            "Rent",
            "Card",
            "Old card",
        ],
        "the core's order, the conversion account left out"
    );
    let uses: Vec<(&str, Option<&str>)> = rows
        .iter()
        .map(|row| (row.name.as_str(), row.uses.as_deref()))
        .collect();
    assert_eq!(uses[0], ("Current", Some("3 txn")));
    assert_eq!(uses[1], ("Holiday fund", None));
    assert_eq!(uses[3], ("Savings", Some("2 txn, 1 recurring")));
    assert_eq!(uses[6], ("Rent", Some("1 txn, 1 rule, 2 import, 1 child")));
    assert!(rows[1].removable() && !rows[0].removable());
    // An opening balance for an asset or a liability only, as in the new
    // account form: not for the counterweight, whose kind is equity.
    let holding: Vec<&str> = rows
        .iter()
        .filter(|row| row.holds())
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(
        holding,
        ["Current", "Holiday fund", "Joint account", "Savings", "Yen jar", "Card", "Old card"]
    );
    assert_eq!(row_named("Card").opening_label(), "owed");
    assert_eq!(row_named("Current").opening_label(), "balance");
    assert!(row_named("Old card").closed);
}

#[test]
fn a_name_is_trimmed_and_the_same_name_or_none_is_never_sent() {
    // AccountAdmin.qml:121-139.
    assert_eq!(named("   ", "Current"), Named::Blank);
    assert_eq!(named("", "Current"), Named::Blank);
    assert_eq!(named(" Current ", "Current"), Named::Same);
    assert_eq!(named("Main  ", "Current"), Named::New("Main".into()));
    assert_eq!(named("current", "Current"), Named::New("current".into()));
    assert_eq!(
        rename_params(1, "Main"),
        json!({ "id": 1, "name": "Main" })
    );
}

#[test]
fn a_name_refused_is_said_under_it_a_taken_one_in_plain_words() {
    let refused = |code: &str, message: &str| Failed::Refused {
        code: code.into(),
        message: message.into(),
    };
    // src/lib.rs:629-677: the core names the other account by its id.
    assert_eq!(
        name_refusal(
            &refused("already_exists", "another account (id 2) is already called Savings"),
            "Savings"
        ),
        Some("there is already an account named Savings".into())
    );
    for (code, message) in [
        (
            "reserved_name",
            "Opening balances (EUR) is the counterweight, and the book keeps that name for it",
        ),
        ("system_account", "Conversion:GBP is a system account and cannot be renamed"),
        ("bad_params", "name must not be empty"),
    ] {
        assert_eq!(
            name_refusal(&refused(code, message), "x"),
            Some(message.into()),
            "{code}"
        );
    }
    // Anything else is not of the name: the status line says it.
    for failed in [
        refused("sql", "disk I/O error"),
        refused("not_found", "no such account: 9"),
        Failed::Stopped,
        Failed::NotRunning,
    ] {
        assert_eq!(name_refusal(&failed, "x"), None, "{failed:?}");
    }
}

#[test]
fn an_opening_balance_shows_with_its_sign_but_what_is_owed_as_its_size() {
    let scales = scales_of(&[("GBP", 2), ("JPY", 0)]);
    let today = day(2026, 12, 8);
    let opening = |minor: i64, on: NaiveDate| {
        Some(crate::model::reply::Opening {
            txn_id: 9,
            occurred_on: on,
            amount_minor: minor,
        })
    };
    use chrono::NaiveDate;
    // An overdrawn asset keeps its sign, so saving it unchanged keeps it.
    assert_eq!(
        opening_fields(
            &row_named("Joint account"),
            opening(-4_500, day(2026, 11, 1)),
            &scales,
            today
        ),
        ("-45.00".to_owned(), "1/11/2026".to_owned())
    );
    // What is owed on a liability is its size (AccountAdmin.qml:369-373).
    assert_eq!(
        opening_fields(&row_named("Card"), opening(-12_000, day(2026, 10, 15)), &scales, today),
        ("120.00".to_owned(), "15/10/2026".to_owned())
    );
    // At the currency's scale.
    assert_eq!(
        opening_fields(&row_named("Yen jar"), opening(1_000, day(2026, 1, 2)), &scales, today),
        ("1000".to_owned(), "2/1/2026".to_owned())
    );
    // None: blank, as of today (:381-384).
    assert_eq!(
        opening_fields(&row_named("Holiday fund"), None, &scales, today),
        (String::new(), "8/12/2026".to_owned())
    );
}

#[test]
fn saving_an_opening_balance_sends_it_signed_by_kind_and_blank_removes_it() {
    let day = Some("2026-11-01".to_owned());
    let read = |row: &str, typed: &str| amount(typed, 2, row_named(row).opening_rule());
    // An asset's as typed, below zero too; what is owed on a liability is
    // below zero however it is typed (AccountAdmin.qml:97-98).
    for (row, typed, minor) in [
        ("Joint account", "-45.00", -4_500),
        ("Joint account", "45", 4_500),
        ("Card", "120.00", -12_000),
        ("Card", "-120", -12_000),
    ] {
        assert_eq!(
            opening_params(3, &read(row, typed), true, day.clone()),
            Some(json!({ "id": 3, "amount_minor": minor, "occurred_on": "2026-11-01" })),
            "{row}: {typed}"
        );
    }
    // Blank is 0, which removes it (:86-88), at any scale.
    assert_eq!(
        opening_params(3, &Amount::Blank, false, day.clone()),
        Some(json!({ "id": 3, "amount_minor": 0, "occurred_on": "2026-11-01" }))
    );
    // Not at a scale currency.list has not told, not refused, and not
    // with a day that is no date.
    assert_eq!(opening_params(3, &Amount::Ready(100), false, day.clone()), None);
    assert_eq!(
        opening_params(3, &Amount::Refused("no".into()), true, day.clone()),
        None
    );
    assert_eq!(opening_params(3, &Amount::Ready(100), true, None), None);
    assert_eq!(close_params(8, false), json!({ "id": 8, "closed": false }));
    assert_eq!(delete_params(4), json!({ "id": 4 }));
}

#[test]
fn the_panel_says_what_the_qml_said() {
    assert_eq!(UNUSED, "unused");
    assert_eq!(NAME_HINT, "Current, Rent, Salary…");
    assert_eq!(NEEDS_A_NAME, "An account needs a name.");
    assert_eq!(EMPTY_THIS_BOOK, "empty this book…");
    assert!(HELP.starts_with("Hiding keeps every figure and can be undone."));
    assert_eq!(renamed("Main"), "Main: renamed");
    assert_eq!(hidden_or_shown("Old card", true), "Old card: hidden");
    assert_eq!(hidden_or_shown("Old card", false), "Old card: shown");
    assert_eq!(deleted("Holiday fund"), "Holiday fund: deleted");
    assert_eq!(opening_saved("Current", 5), "Current: opening balance set");
    assert_eq!(opening_saved("Current", 0), "Current: opening balance removed");
    assert_eq!(
        (buttons::save_label(false), buttons::save_label(true)),
        ("Save", "Saving…")
    );
}

// ---- the panel in a window ----

/// The writes the manager makes.
const WRITES: [&str; 4] = [
    "account.rename",
    "account.set_opening",
    "account.close",
    "account.delete",
];

/// A stand-in core over the accounts of [`accounts_answer`], which writes
/// down what it is asked: it answers each account's opening balance, the
/// joint account's 45.00 overdrawn and the card's 120.00 owed; refuses a
/// rename to Savings, which another account has, to Opening balances (EUR),
/// which the book keeps, and to Broken, which its database fails to write;
/// and refuses to delete Current, which is in use.
fn stand_in() -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 8));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        let refused = |code: &str, message: &str| Err(json!({ "code": code, "message": message }));
        match method {
            "account.list" => Ok(accounts_answer()),
            "currency.list" => Ok(json!([
                { "code": "GBP", "minor_digits": 2, "name": "Pound", "accounts": 8,
                  "postings": 9, "is_display": true },
                { "code": "JPY", "minor_digits": 0, "name": "Yen", "accounts": 1,
                  "postings": 1, "is_display": false },
            ])),
            "forecast.project" => Ok(nothing_coming(&params)),
            "account.opening" => Ok(match params["id"].as_i64() {
                Some(3) => opening_answer(30, "2026-11-01", -4_500),
                Some(7) => opening_answer(70, "2026-10-15", -12_000),
                Some(10) => opening_answer(31, "2026-01-02", 1_000),
                _ => json!(null),
            }),
            "account.rename" if params["name"] == "Savings" => {
                refused("already_exists", "another account (id 2) is already called Savings")
            }
            "account.rename" if params["name"] == "Opening balances (EUR)" => refused(
                "reserved_name",
                "Opening balances (EUR) is the per-currency counterweight the core posts opening \
                 balances against, and the book keeps that name for it",
            ),
            "account.rename" if params["name"] == "Broken" => refused("sql", "disk I/O error"),
            "account.rename" => Ok(json!({ "id": params["id"], "name": params["name"] })),
            "account.delete" if params["id"] == 1 => refused(
                "in_use",
                "Current has 3 transactions — close it instead, which hides it and keeps the \
                 history",
            ),
            "account.delete" => Ok(json!({ "deleted": params["id"] })),
            "account.set_opening" | "account.close" => Ok(json!({})),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

/// An opening balance as `account.opening` answers one.
fn opening_answer(txn_id: i64, occurred_on: &str, amount_minor: i64) -> Value {
    json!({ "txn_id": txn_id, "occurred_on": occurred_on, "amount_minor": amount_minor })
}

/// The window over the stand-in, on `panel`.
struct Shown {
    o: Open,
    asked: Asked,
}

impl Shown {
    fn on(panel: Panel) -> Shown {
        let (o, asked) = Open::over(HEIGHT, move || {
            let (state, asked) = stand_in();
            state.open(panel);
            (state, asked)
        });
        Shown { o, asked }
    }

    fn m(&self) -> Manager {
        self.o.state.manager
    }

    /// The writes the stand-in was asked for, in order.
    fn writes(&self) -> Vec<(String, Value)> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| WRITES.contains(&method.as_str()))
            .cloned()
            .collect()
    }

    fn keys_in(&mut self, input: NodeRef) -> bool {
        self.o.sync();
        has_the_keys(input)
    }
}

#[test]
fn edit_opens_the_manager_with_overview_lit_and_done_goes_back() {
    let mut s = Shown::on(Panel::Overview);
    let state = s.o.state;
    // "edit" closes the new account form, keeping what is typed in it
    // (shell.qml:567-568).
    s.o.click_on("+ account");
    state.account.name.set("Half typed".into());
    s.o.sync();
    assert!(state.account.shown.get_untracked());
    s.o.click_on("edit");
    assert_eq!(state.panel.get_untracked(), Panel::Accounts);
    assert!(!state.account.shown.get_untracked());
    assert_eq!(state.account.name.get_untracked(), "Half typed");
    assert!(s.o.says("EDIT ACCOUNTS"));
    assert!(!s.o.says("ACCOUNTS"), "the overview is hidden");
    // The overview's tab is the one chosen, in red.
    assert_eq!(state.lit(), Destination::Overview);
    let tab = s.o.text("overview");
    assert_eq!(s.o.drawn_in(tab), token(RED));
    // Done: back at the overview.
    s.o.click_on("Done");
    assert_eq!(state.panel.get_untracked(), Panel::Overview);
    assert!(s.o.says("ACCOUNTS"));
    // And the overview's tab leads back from it too.
    s.o.click_on("edit");
    let tab = s.o.text("overview");
    s.o.click(tab);
    assert_eq!(state.panel.get_untracked(), Panel::Overview);
    assert!(s.writes().is_empty());
}

#[test]
fn every_account_but_the_books_own_shows_with_its_kind_currency_and_uses() {
    let mut s = Shown::on(Panel::Accounts);
    for name in [
        "Current",
        "Holiday fund",
        "Joint account",
        "Savings",
        "Yen jar",
        "Opening balances (GBP)",
        "Rent",
        "Card",
        "Old card",
    ] {
        assert!(s.o.says(name), "{name}");
    }
    assert!(!s.o.says("Conversion:GBP"));
    // What uses it: "unused" in okGreen, the rest faint (:251-259).
    let unused = s.o.on_the_line_of("Holiday fund", UNUSED);
    assert_eq!(s.o.drawn_in(unused), token(OK_GREEN));
    let used = s.o.on_the_line_of("Rent", "1 txn, 1 rule, 2 import, 1 child");
    assert_eq!(s.o.drawn_in(used), token(TEXT_FAINT));
    s.o.on_the_line_of("Yen jar", "JPY");
    s.o.on_the_line_of("Card", "liability");
    // "opening" on assets and liabilities only; "show" on the hidden one.
    let openings = s.o.texts().iter().filter(|(text, _)| text == OPENING).count();
    assert_eq!(openings, 7);
    s.o.on_the_line_of("Old card", SHOW);
    s.o.on_the_line_of("Card", HIDE);
    // The buttons are in columns: "hide" under "show", "delete" under
    // "delete", whether a row has "opening" or not.
    let show = s.o.on_the_line_of("Old card", SHOW);
    let hide = s.o.on_the_line_of("Rent", HIDE);
    let (left, right) = (show.x.min(hide.x), show.x.max(hide.x));
    assert!(right - left <= 4, "{show:?} {hide:?}");
    let a = s.o.on_the_line_of("Rent", DELETE);
    let b = s.o.on_the_line_of("Current", DELETE);
    assert_eq!(a.x, b.x);
    // The foot.
    assert!(s.o.says(EMPTY_THIS_BOOK));
    let link = s.o.text(EMPTY_THIS_BOOK);
    assert_eq!(s.o.drawn_in(link), token(WARN_AMBER));
    assert!(s.o.says(HELP));
    // Nothing is asked of a row until it is opened.
    assert!(asked_for(&s.asked, "account.opening").is_empty());
}

#[test]
fn rename_by_enter_sends_the_new_name_and_escape_drops_it() {
    let mut s = Shown::on(Panel::Accounts);
    let (m, state) = (s.m(), s.o.state);
    s.o.click_beside("Current", RENAME);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 1, editor: Editor::Name }));
    assert!(s.keys_in(m.inputs.name), "the name has the keys");
    assert_eq!(m.name.get_untracked(), "Current");
    // All of it is chosen: what is typed replaces it.
    s.o.type_in("Main account");
    assert_eq!(m.name.get_untracked(), "Main account");
    s.o.key(NamedKey::Enter, NONE);
    assert_eq!(
        s.writes(),
        [(
            "account.rename".to_owned(),
            json!({ "id": 1, "name": "Main account" })
        )]
    );
    assert_eq!(m.open.get_untracked(), None);
    assert!(s.o.says("Main account: renamed"));
    assert!(has_the_keys(state.keys), "the keys are the window's again");
    // Escape drops what is typed, and sends nothing.
    s.o.click_beside("Savings", RENAME);
    s.o.type_in("Rainy day");
    s.o.key(NamedKey::Escape, NONE);
    assert_eq!(m.open.get_untracked(), None);
    assert_eq!(s.writes().len(), 1);
    assert!(has_the_keys(state.keys));
    // The same name, its spaces dropped, closes it and sends nothing
    // (:137-139).
    s.o.click_beside("Savings", RENAME);
    s.o.type_in(" Savings ");
    s.o.click_on("Save");
    assert_eq!(m.open.get_untracked(), None);
    assert_eq!(s.writes().len(), 1);
    // "rename" again closes it.
    s.o.click_beside("Savings", RENAME);
    assert!(m.open.get_untracked().is_some());
    s.o.click_beside("Savings", RENAME);
    assert_eq!(m.open.get_untracked(), None);
}

#[test]
fn a_blank_name_is_refused_without_a_request_and_the_cores_refusals_under_the_name() {
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    s.o.click_beside("Current", RENAME);
    s.o.type_in("   ");
    s.o.click_on("Save");
    assert!(s.o.says(NEEDS_A_NAME));
    assert!(s.writes().is_empty());
    assert!(m.open.get_untracked().is_some(), "still open, with what is typed");
    assert_eq!(m.name.get_untracked(), "   ");
    // Typing puts it away.
    m.inputs.name.focus();
    s.o.sync();
    s.o.type_in("x");
    assert_eq!(m.name.get_untracked(), "   x");
    assert!(!s.o.says(NEEDS_A_NAME));
    // A name another account has, in the new account form's words, under
    // the name in warnAmber; the editor stays open with what is typed.
    m.inputs.name.focus();
    m.name.set("Savings".into());
    s.o.key(NamedKey::Enter, NONE);
    let said = s.o.text("there is already an account named Savings");
    assert_eq!(s.o.drawn_in(said), token(WARN_AMBER));
    assert_eq!(m.name.get_untracked(), "Savings");
    assert!(m.open.get_untracked().is_some());
    assert_eq!(m.said.get_untracked(), None, "nothing on the status line");
    // A name the book keeps, in the core's words.
    m.name.set("Opening balances (EUR)".into());
    s.o.click_on("Save");
    assert!(s.o.says(
        "Opening balances (EUR) is the per-currency counterweight the core posts opening \
         balances against, and the book keeps that name for it"
    ));
    // A failure that is not of the name: on the status line, in warnAmber.
    m.name.set("Broken".into());
    s.o.click_on("Save");
    // (Drawn under rows scrolled out of view here, which a test of its
    // colour would count: the status line's tone is the kit's.)
    s.o.in_the_panel("disk I/O error");
    assert_eq!(m.said.get_untracked(), Some(Said::error("disk I/O error")));
    assert_eq!(m.refused.get_untracked(), None);
    assert_eq!(asked_for(&s.asked, "account.rename").len(), 3);
}

#[test]
fn opening_is_asked_for_and_shown_with_its_sign_and_saved_as_shown() {
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    // The joint account, overdrawn: its balance with its sign.
    s.o.click_beside("Joint account", OPENING);
    assert_eq!(asked_for(&s.asked, "account.opening"), [json!({ "id": 3 })]);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 3, editor: Editor::Opening }));
    assert_eq!(m.amount.get_untracked(), "-45.00");
    assert_eq!(m.date.get_untracked(), "1/11/2026");
    assert!(s.o.says("balance"));
    assert!(s.keys_in(m.inputs.amount), "the amount has the keys");
    // Saved unchanged, by Enter: as it was, sign and all.
    s.o.key(NamedKey::Enter, NONE);
    assert_eq!(
        s.writes(),
        [(
            "account.set_opening".to_owned(),
            json!({ "id": 3, "amount_minor": -4_500, "occurred_on": "2026-11-01" })
        )]
    );
    assert_eq!(m.open.get_untracked(), None);
    assert!(s.o.says("Joint account: opening balance set"));
    // The card: what is owed, as its size, and below zero for the book.
    s.o.click_beside("Card", OPENING);
    assert_eq!(m.amount.get_untracked(), "120.00");
    assert_eq!(m.date.get_untracked(), "15/10/2026");
    assert!(s.o.says("owed"));
    s.o.click_on("Save");
    assert_eq!(
        s.writes()[1].1,
        json!({ "id": 7, "amount_minor": -12_000, "occurred_on": "2026-10-15" })
    );
    // Yen, at no places.
    s.o.snackbars_go();
    s.o.click_beside("Yen jar", OPENING);
    assert_eq!(m.amount.get_untracked(), "1000");
    m.amount.set("2500".into());
    s.o.click_on("Save");
    assert_eq!(s.writes()[2].1["amount_minor"], json!(2_500));
    // None yet: blank, as of today; blank saved removes it.
    s.o.click_beside("Holiday fund", OPENING);
    assert_eq!(m.amount.get_untracked(), "");
    assert_eq!(m.date.get_untracked(), "8/12/2026");
    s.o.snackbars_go();
    s.o.click_on("Save");
    assert_eq!(
        s.writes()[3].1,
        json!({ "id": 4, "amount_minor": 0, "occurred_on": "2026-12-08" })
    );
    assert!(s.o.says("Holiday fund: opening balance removed"));
    // A day that is no date: Save is off, and Enter sends nothing.
    s.o.click_beside("Current", OPENING);
    m.amount.set("10".into());
    m.date.set("32/12/2026".into());
    s.o.sync();
    m.inputs.amount.focus();
    s.o.key(NamedKey::Enter, NONE);
    let save = s.o.text("Save");
    s.o.click(save);
    assert_eq!(s.writes().len(), 4);
    // Nor an amount that is refused.
    m.date.set("1/12/2026".into());
    m.amount.set("1.005".into());
    m.inputs.amount.focus();
    s.o.key(NamedKey::Enter, NONE);
    assert_eq!(s.writes().len(), 4);
    // A day typed as the core writes one is taken.
    m.amount.set("10".into());
    m.date.set("2026-12-01".into());
    m.inputs.amount.focus();
    s.o.key(NamedKey::Enter, NONE);
    assert_eq!(
        s.writes()[4].1,
        json!({ "id": 1, "amount_minor": 1_000, "occurred_on": "2026-12-01" })
    );
}

#[test]
fn one_editor_is_open_in_one_row_at_a_time() {
    // AccountAdmin.qml:41-44, :102-116.
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    s.o.click_beside("Current", RENAME);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 1, editor: Editor::Name }));
    s.o.click_beside("Card", OPENING);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 7, editor: Editor::Opening }));
    assert!(!s.o.says("name"), "the rename editor has gone");
    s.o.click_beside("Card", RENAME);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 7, editor: Editor::Name }));
    assert!(!s.o.says("owed"), "the opening editor has gone");
    assert_eq!(s.o.texts().iter().filter(|(t, _)| t == "Save").count(), 1);
    // One button is filled, Save, the editor's; Done is outlined.
    let (save, done) = (s.o.text("Save"), s.o.text("Done"));
    assert!(filled_under(&mut s.o, save, RED));
    assert!(!filled_under(&mut s.o, done, RED));
    // Leaving the panel lets it go.
    s.o.click_on("Done");
    assert_eq!(m.open.get_untracked(), None);
}

#[test]
fn delete_arms_first_and_only_an_unused_account_can_be_deleted() {
    let mut s = Shown::on(Panel::Accounts);
    let (m, state) = (s.m(), s.o.state);
    // In use: the button is off, and a click arms nothing.
    s.o.click_beside("Current", DELETE);
    assert_eq!(m.armed.get_untracked(), None);
    // Unused: the first click arms it and sends nothing.
    s.o.click_beside("Holiday fund", DELETE);
    assert_eq!(m.armed.get_untracked(), Some(4));
    s.o.on_the_line_of("Holiday fund", SURE);
    assert!(s.writes().is_empty());
    // Anything else done in the panel disarms it (:147, :158).
    s.o.click_beside("Old card", SHOW);
    assert_eq!(m.armed.get_untracked(), None);
    assert_eq!(
        s.writes(),
        [("account.close".to_owned(), json!({ "id": 8, "closed": false }))]
    );
    assert!(s.o.says("Old card: shown"));
    s.o.click_beside("Holiday fund", DELETE);
    assert_eq!(m.armed.get_untracked(), Some(4));
    s.o.click_beside("Holiday fund", RENAME);
    assert_eq!(m.armed.get_untracked(), None);
    s.o.click_beside("Holiday fund", RENAME);
    // Pressed twice: deleted.
    s.o.click_beside("Holiday fund", DELETE);
    s.o.click_beside("Holiday fund", SURE);
    assert_eq!(
        s.writes()[1],
        ("account.delete".to_owned(), json!({ "id": 4 }))
    );
    s.o.snackbars_go();
    s.o.click_beside("Holiday fund", DELETE);
    s.o.click_beside("Holiday fund", SURE);
    assert!(s.o.says("Holiday fund: deleted"));
    assert!(has_the_keys(state.keys));
}

#[test]
fn delete_is_outlined_with_warn_amber_words_and_filled_warn_amber_once_armed() {
    // As the payments' editor's Delete and "Empty the book" (Sophie's pick,
    // 10/12/2026): `Arming::warning`.
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    let rename = |o: &mut Open, name: &str| o.on_the_line_of(name, RENAME).x;
    let at_rest = s.o.on_the_line_of("Holiday fund", DELETE);
    assert_eq!(s.o.drawn_in(at_rest), token(WARN_AMBER));
    for hex in [WARN_AMBER, RED, LINE] {
        assert!(!filled_under(&mut s.o, at_rest, hex), "{hex:06x}");
    }
    let outlined = box_round(&mut s.o, at_rest, None);
    // Pressed once: armed, "sure?" in `ground` on `warnAmber`, nothing sent.
    s.o.click_beside("Holiday fund", DELETE);
    assert_eq!(m.armed.get_untracked(), Some(4));
    let armed = s.o.on_the_line_of("Holiday fund", SURE);
    assert!(filled_under(&mut s.o, armed, WARN_AMBER));
    assert!(!filled_under(&mut s.o, armed, RED));
    assert_eq!(s.o.drawn_in(armed), token(GROUND));
    assert!(s.writes().is_empty());
    // Its column holds it outlined and filled: the row's buttons stay in
    // line with the others', and the fill, narrower, is centred in the
    // outlined one's place, as far in on either side but for the odd pixel.
    assert_eq!(rename(&mut s.o, "Holiday fund"), rename(&mut s.o, "Current"));
    let filled = box_round(&mut s.o, armed, Some(WARN_AMBER));
    let (left, right) = (
        filled.x - outlined.x,
        outlined.x + outlined.width - (filled.x + filled.width),
    );
    assert!(left >= 0 && right >= 0 && (left - right).abs() <= 1, "{outlined:?} {filled:?}");
    // An account in use: off, and never filled.
    let in_use = s.o.on_the_line_of("Current", DELETE);
    assert!(!filled_under(&mut s.o, in_use, WARN_AMBER));
    // Pressed again: deleted.
    s.o.click_beside("Holiday fund", SURE);
    assert_eq!(s.writes(), [("account.delete".to_owned(), json!({ "id": 4 }))]);
    assert_eq!(m.armed.get_untracked(), None);
}

#[test]
fn hide_and_show_act_at_once() {
    let mut s = Shown::on(Panel::Accounts);
    s.o.click_beside("Current", HIDE);
    s.o.click_beside("Old card", SHOW);
    assert_eq!(
        s.writes(),
        [
            ("account.close".to_owned(), json!({ "id": 1, "closed": true })),
            ("account.close".to_owned(), json!({ "id": 8, "closed": false })),
        ]
    );
    // Each is said, one after the other.
    assert!(s.o.says("Current: hidden"));
    assert!(!s.o.says("Old card: shown"));
    s.o.ui.tick(Instant::now() + Duration::from_secs(5));
    s.o.settled();
    assert!(!s.o.says("Current: hidden"));
    assert!(s.o.says("Old card: shown"));
}

#[test]
fn a_hidden_accounts_row_is_faint_and_its_name_struck_through() {
    // AccountAdmin.qml:211, :249.
    let mut s = Shown::on(Panel::Accounts);
    let (hidden, shown) = (s.o.text("Old card"), s.o.text("Card"));
    let scene = s.o.settled();
    let faint = opacity_at(&scene, hidden).expect("Old card is drawn");
    assert!((faint - HIDDEN_OPACITY).abs() < 0.01, "{faint}");
    assert_eq!(opacity_at(&scene, shown), Some(1.0));
    assert!(struck(&scene, hidden));
    assert!(!struck(&scene, shown));
}

/// The opacity the run of text that starts in `rect` is drawn at: its
/// colour's, through every layer it is painted in.
fn opacity_at(scene: &Scene, rect: RectI) -> Option<f32> {
    fn walk(scene: &Scene, (x, y): (i32, i32), through: f32, rect: RectI) -> Option<f32> {
        scene.primitives.iter().find_map(|p| match p {
            Primitive::Glyphs(run) => {
                let first = run.glyphs.first()?;
                let (at_x, at_y) = (first.x + x as f32, first.y + y as f32);
                let inside = at_x >= rect.x as f32 - 1.0
                    && at_x < (rect.x + rect.width) as f32
                    && at_y >= rect.y as f32
                    && at_y <= (rect.y + rect.height) as f32;
                inside.then_some(through * run.color.a)
            }
            Primitive::Layer(l) => walk(
                &l.content,
                (x + l.origin.x, y + l.origin.y),
                through * l.opacity,
                rect,
            ),
            _ => None,
        })
    }
    walk(scene, (0, 0), 1.0, rect)
}

/// Whether a line is drawn through the text at `rect`: from where it
/// starts, between its top and its foot.
fn struck(scene: &Scene, rect: RectI) -> bool {
    quads(scene).into_iter().any(|q| {
        q.rect.height <= 3
            && q.rect.width > 20
            && (q.rect.x - rect.x).abs() <= 2
            && q.rect.y > rect.y
            && q.rect.y + q.rect.height < rect.y + rect.height
    })
}

/// The smallest box drawn round `rect` in a frame at rest: filled `hex`,
/// or with no fill given, with a line round it.
fn box_round(o: &mut Open, rect: RectI, filled: Option<u32>) -> RectI {
    let scene = o.settled();
    quads(&scene)
        .into_iter()
        .filter(|q| match filled {
            Some(hex) => q.background == token(hex),
            None => q.border_widths != [0; 4],
        })
        .filter(|q| {
            q.rect.x <= rect.x
                && q.rect.y <= rect.y
                && q.rect.x + q.rect.width >= rect.x + rect.width
                && q.rect.y + q.rect.height >= rect.y + rect.height
        })
        .map(|q| q.rect)
        .min_by_key(|r| r.width * r.height)
        .unwrap_or_else(|| panic!("no box round {rect:?}"))
}

/// Whether a box filled `hex` lies under the text at `rect`, as a filled
/// button's does under its label.
pub(crate) fn filled_under(o: &mut Open, rect: RectI, hex: u32) -> bool {
    let scene = o.settled();
    quads(&scene).into_iter().any(|q| {
        q.background == token(hex)
            && q.rect.x <= rect.x
            && q.rect.y <= rect.y
            && q.rect.x + q.rect.width >= rect.x + rect.width
            && q.rect.y + q.rect.height >= rect.y + rect.height
    })
}

#[test]
fn the_rows_buttons_have_md3es_sides_which_their_columns_are_measured_with() {
    // `Slots` adds the kit's `buttons::SIDE` either side of a label's width
    // (`buttons::wide_enough`): were md3e's to change, the columns would no
    // longer hold their buttons, nor a chooser's button keep its width.
    let mut s = Shown::on(Panel::Accounts);
    let label = s.o.on_the_line_of("Rent", HIDE);
    let scene = s.o.settled();
    let button = quads(&scene)
        .into_iter()
        .filter(|q| {
            q.background == token(LINE)
                && q.rect.x <= label.x
                && q.rect.x + q.rect.width >= label.x + label.width
                && q.rect.y <= label.y
                && q.rect.y + q.rect.height >= label.y + label.height
        })
        .map(|q| q.rect)
        .min_by_key(|rect| rect.width)
        .expect("hide is a tonal button");
    let side = crate::kit::buttons::SIDE as i32;
    assert!((label.x - button.x - side).abs() <= 1, "{button:?} {label:?}");
    assert!(
        (button.x + button.width - (label.x + label.width) - side).abs() <= 1,
        "{button:?} {label:?}"
    );
    // And the help at the foot is the QML's size (AccountAdmin.qml:433).
    let help = s.o.text(HELP);
    assert_eq!(s.o.sized(help), FONT_SIZE - 4.0);
}

#[test]
fn an_opening_balance_is_not_shown_before_its_currencys_scale_is_known() {
    // Written at a scale guessed, it would be read again at the real one
    // once currency.list answered, and saved unchanged at ten or a hundred
    // times what it was.
    let mut s = Shown::on(Panel::Accounts);
    let (m, state) = (s.m(), s.o.state);
    state.loaded.update(|loaded| loaded.currencies = None);
    s.o.sync();
    s.o.click_beside("Yen jar", OPENING);
    assert_eq!(asked_for(&s.asked, "account.opening"), [json!({ "id": 10 })]);
    assert_eq!(m.open.get_untracked(), None);
    assert_eq!(m.amount.get_untracked(), "");
    let words = scale_not_known("JPY");
    assert_eq!(m.said.get_untracked(), Some(Said::error(words.clone())));
    let line = s.o.text(&words);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    // Once the book has said it, the editor opens at it.
    state.refresh();
    s.o.sync();
    s.o.click_beside("Yen jar", OPENING);
    assert_eq!(m.open.get_untracked(), Some(Editing { id: 10, editor: Editor::Opening }));
    assert_eq!(m.amount.get_untracked(), "1000");
    assert_eq!(m.said.get_untracked(), None);
}

#[test]
fn a_refusal_of_a_write_is_said_on_the_status_line_in_amber() {
    // A delete the core refuses: the window's counts said the account was
    // unused, as they do of one used since behind its back.
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    m.armed.set(Some(1));
    s.o.sync();
    // Armed by hand: the button itself is off for Current, so this is the
    // refusal's way to the line, not the button's.
    let refused =
        "Current has 3 transactions — close it instead, which hides it and keeps the history";
    assert!(!s.o.says(refused));
    let current = untrack(|| {
        rows(&read_accounts())
            .into_iter()
            .find(|row| row.id == 1)
            .unwrap()
    });
    let this = memo(move || Some(current.clone()));
    delete(s.o.state, this);
    s.o.sync();
    // The header says it too, as it says every refusal.
    let line = s.o.in_the_panel(refused);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    // Leaving the panel lets it go.
    s.o.click_on("Done");
    assert_eq!(m.said.get_untracked(), None);
}

#[test]
fn while_a_write_is_in_flight_the_rows_buttons_are_off() {
    let mut s = Shown::on(Panel::Accounts);
    let m = s.m();
    m.saving.set(true);
    s.o.sync();
    s.o.click_beside("Current", HIDE);
    s.o.click_beside("Current", RENAME);
    s.o.click_beside("Holiday fund", DELETE);
    s.o.click_beside("Card", OPENING);
    assert!(s.writes().is_empty());
    assert_eq!(m.open.get_untracked(), None);
    assert_eq!(m.armed.get_untracked(), None);
    assert!(asked_for(&s.asked, "account.opening").is_empty());
}

#[test]
fn empty_this_book_opens_emptying_the_book() {
    let mut s = Shown::on(Panel::Accounts);
    s.o.click_on(EMPTY_THIS_BOOK);
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Danger);
    assert!(s.o.says("EMPTY THIS BOOK"));
    assert_eq!(s.o.state.lit(), Destination::Overview);
    s.o.click_on("Cancel");
    assert_eq!(s.o.state.panel.get_untracked(), Panel::Accounts);
}

// ---- over the fake core process ----

/// The window over the fake core process `program` on the manager, with
/// the stand-in's accounts given by hand, for the fake answers none that
/// read.
fn over_the_fake(program: std::process::Command) -> Open {
    let mut o = Open::over_the_fake(program, Panel::Accounts);
    let state = o.state;
    heard_all(state);
    state.loaded.update(|loaded| loaded.accounts = Some(accounts_answer()));
    o.sync();
    o
}

#[test]
fn two_quick_presses_make_one_write() {
    let scratch = scratch("manager-twice");
    let mut o = over_the_fake(fake_program(&scratch));
    let (state, m) = (o.state, o.state.manager);
    let made = |s: &Scratch, method: &str| s.methods(|m| m == method).len();
    // Enter twice in the name, before any answer: the button is off by
    // then, and the second Enter finds the write in flight.
    let rename = o.on_the_line_of("Savings", RENAME);
    o.click(rename);
    o.sync();
    o.type_in("Rainy day");
    o.key(NamedKey::Enter, NONE);
    assert!(m.saving.get_untracked());
    o.key(NamedKey::Enter, NONE);
    heard_all(state);
    assert_eq!(made(&scratch, "account.rename"), 1);
    // "hide", clicked twice.
    state.loaded.update(|loaded| loaded.accounts = Some(accounts_answer()));
    o.sync();
    let hide = o.on_the_line_of("Current", HIDE);
    o.click(hide);
    o.click(hide);
    heard_all(state);
    assert_eq!(made(&scratch, "account.close"), 1);
}

#[test]
fn when_the_core_stops_mid_write_the_status_line_says_to_check() {
    let scratch = scratch("manager-stopped");
    let mut o = over_the_fake(holding(&scratch, "account.close"));
    let (state, m) = (o.state, o.state.manager);
    let hide = o.on_the_line_of("Current", HIDE);
    o.click(hide);
    assert!(m.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !m.saving.get_untracked()
    });
    assert_eq!(
        m.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
    let line = o.text(Write::Change.stopped());
    assert_eq!(o.drawn_in(line), token(WARN_AMBER));
}

#[test]
fn an_openings_refusal_for_a_link_turned_round_says_nothing_once_its_editor_has_closed() {
    // The book's card, its opening linked to a payment on 1/11/2026, whose
    // answers the fake core gives; the chain is held until it is let go.
    let t = Throwaway::seeded("manager-redate-late-book");
    let id = |name: &str| {
        t.call("account.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .unwrap()["id"]
            .as_i64()
            .unwrap()
    };
    let (card, current) = (id("Card"), id("Current"));
    let opening = t.call("account.opening", json!({ "id": card }));
    let first = opening["txn_id"].as_i64().unwrap();
    let paid = t.call(
        "txn.create",
        json!({
            "occurred_on": "2026-11-01", "description": "Card payment",
            "postings": [
                { "account_id": current, "amount_minor": -5_000 },
                { "account_id": card, "amount_minor": 5_000 },
            ],
        }),
    )["id"]
        .as_i64()
        .unwrap();
    t.call("link.create", json!({ "from_txn": first, "to_txn": paid }));
    let chain = t.call("link.chain", json!({ "txn_id": first }));
    let scratch = scratch("manager-redate-late");
    let arms = format!(
        r#"        currency.list) answer "$line" {} ;;
        account.opening) answer "$line" {} ;;
        account.set_opening) printf '{{"id":%s,"error":{{"code":"backwards_link","message":"the link would run backwards"}}}}\n' "$(id_of "$line")" ;;
        link.chain) held=$line ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&t.call("currency.list", json!({}))),
        quoted(&opening),
        quoted(&chain),
    );
    let mut o = over_the_fake(scripted(&scratch, &arms));
    let (state, m) = (o.state, o.state.manager);
    let saved_on_a_day_after = |o: &mut Open, chains: usize| {
        m.date.set("2/11/2026".into());
        o.sync();
        o.click_on("Save");
        heard_all(state);
        // The refusal's answer is what asks for the chain, so the core has
        // read the save by now and perhaps not the chain: once more.
        heard_all(state);
        assert_eq!(scratch.asked("link.chain").len(), chains);
    };
    let released = |o: &mut Open| {
        state.request("release", json!({}), |_| {});
        heard_all(state);
        heard_all(state);
        o.sync();
    };
    let opened = |o: &mut Open| {
        o.click_beside("Card", OPENING);
        heard_all(state);
        o.sync();
        assert!(m.open.get_untracked().is_some());
    };
    // The opening still open as the chain answers: the link is named.
    opened(&mut o);
    saved_on_a_day_after(&mut o, 1);
    released(&mut o);
    let words = format!(
        "#{first} → #{paid} would run backwards: #{first} would be dated 2/11/2026, after \
         #{paid} on 1/11/2026; unlink them first"
    );
    assert_eq!(m.said.get_untracked(), Some(Said::error(words)));
    // Closed before it answers: nothing is said.
    saved_on_a_day_after(&mut o, 2);
    o.click_beside("Card", OPENING);
    assert_eq!(m.open.get_untracked(), None);
    released(&mut o);
    assert_eq!(m.said.get_untracked(), None);
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, with an
/// account nothing uses, on the manager, as of 5/12/2026.
struct Booked {
    o: Open,
    t: Throwaway,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let t = Throwaway::seeded(name);
        t.call(
            "account.create",
            json!({ "name": "Holiday fund", "kind": "asset", "currency": "GBP" }),
        );
        // Taller than the window's first size, so every row shows.
        let o = Open::over_a_book(&t, HEIGHT + 300, Panel::Accounts);
        Booked { o, t }
    }

    fn call(&self, method: &str, params: Value) -> Value {
        self.t.call(method, params)
    }

    /// The book's account named `name`, as account.list has it.
    fn account(&self, name: &str) -> Value {
        self.call("account.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("no account {name}"))
    }
}

#[test]
fn over_a_book_a_rename_is_refused_for_a_name_taken_or_kept_and_done_otherwise() {
    let mut b = Booked::new("manager-rename");
    let m = b.o.state.manager;
    let current = b.account("Current")["id"].clone();
    b.o.click_beside("Current", RENAME);
    b.o.type_in("Savings");
    b.o.key(NamedKey::Enter, NONE);
    assert!(b.o.says("there is already an account named Savings"));
    // The core's own words for a name it keeps.
    m.name.set("Opening balances (USD)".into());
    b.o.click_on("Save");
    let kept = m.refused.get_untracked().unwrap();
    assert!(
        kept.starts_with("Opening balances (USD) is ")
            && kept.ends_with("and the book keeps that name for it"),
        "{kept}"
    );
    assert!(b.o.says(&kept));
    assert_eq!(b.account("Current")["id"], current, "not renamed");
    // Another name: renamed, its history with it.
    m.name.set("Main account".into());
    b.o.click_on("Save");
    assert_eq!(b.account("Main account")["id"], current);
    assert!(b.o.says("Main account"));
    assert!(!b.o.says("Current"));
}

#[test]
fn over_a_book_an_opening_is_set_kept_with_its_sign_and_removed() {
    let mut b = Booked::new("manager-opening");
    let m = b.o.state.manager;
    let opening = |b: &Booked, name: &str| {
        let id = b.account(name)["id"].clone();
        b.call("account.opening", json!({ "id": id }))
    };
    // The card's, owed 120.00 on 15/10/2026 (`seed`): shown as its size,
    // saved unchanged, still owed.
    b.o.click_beside("Card", OPENING);
    assert_eq!(m.amount.get_untracked(), "120.00");
    b.o.click_on("Save");
    assert_eq!(opening(&b, "Card")["amount_minor"], json!(-12_000));
    // Owed 200 now, from a new day.
    b.o.click_beside("Card", OPENING);
    m.amount.set("200".into());
    m.date.set("1/10/2026".into());
    b.o.click_on("Save");
    let card = opening(&b, "Card");
    assert_eq!(card["amount_minor"], json!(-20_000));
    assert_eq!(card["occurred_on"], json!("2026-10-01"));
    // The holiday fund has none: set it overdrawn, and save it unchanged.
    b.o.click_beside("Holiday fund", OPENING);
    assert_eq!(m.amount.get_untracked(), "");
    m.amount.set("-45".into());
    b.o.click_on("Save");
    assert_eq!(opening(&b, "Holiday fund")["amount_minor"], json!(-4_500));
    b.o.click_beside("Holiday fund", OPENING);
    assert_eq!(m.amount.get_untracked(), "-45.00");
    b.o.click_on("Save");
    assert_eq!(
        opening(&b, "Holiday fund")["amount_minor"],
        json!(-4_500),
        "its sign kept"
    );
    // Blank removes it.
    b.o.snackbars_go();
    b.o.click_beside("Holiday fund", OPENING);
    m.amount.set(String::new());
    b.o.click_on("Save");
    assert_eq!(opening(&b, "Holiday fund"), json!(null));
    assert!(b.o.says("Holiday fund: opening balance removed"));
}

#[test]
fn over_a_book_an_openings_new_day_that_would_turn_its_link_round_is_said_in_the_windows_words() {
    // Sophie's answer, 11/12/2026. The card's opening, owed 120.00 on
    // 15/10/2026 (`seed`), linked to a payment to the card on 1/11/2026.
    let mut b = Booked::new("manager-redate");
    let m = b.o.state.manager;
    let id = |b: &Booked, name: &str| b.account(name)["id"].as_i64().unwrap();
    let (card, current) = (id(&b, "Card"), id(&b, "Current"));
    let opening = |b: &Booked| b.call("account.opening", json!({ "id": card }));
    let first = opening(&b)["txn_id"].as_i64().unwrap();
    let paid = b.call(
        "txn.create",
        json!({
            "occurred_on": "2026-11-01", "description": "Card payment",
            "postings": [
                { "account_id": current, "amount_minor": -5_000 },
                { "account_id": card, "amount_minor": 5_000 },
            ],
        }),
    )["id"]
        .as_i64()
        .unwrap();
    b.call("link.create", json!({ "from_txn": first, "to_txn": paid }));
    b.o.click_beside("Card", OPENING);
    m.date.set("2/11/2026".into());
    b.o.click_on("Save");
    let words = format!(
        "#{first} → #{paid} would run backwards: #{first} would be dated 2/11/2026, after \
         #{paid} on 1/11/2026; unlink them first"
    );
    assert_eq!(m.said.get_untracked(), Some(Said::error(words.clone())));
    // The header does not say it as well, in the core's words.
    assert_eq!(b.o.state.core.error.get_untracked(), "");
    let line = b.o.text(&words);
    assert_eq!(b.o.drawn_in(line), token(WARN_AMBER));
    // Nothing was written, and the editor stays with the day typed.
    let kept = opening(&b);
    assert_eq!((&kept["occurred_on"], &kept["amount_minor"]), (&json!("2026-10-15"), &json!(-12_000)));
    assert_eq!(m.date.get_untracked(), "2/11/2026");
    assert!(m.open.get_untracked().is_some());
    // The day of the payment it leads to is forward: saved.
    m.date.set("1/11/2026".into());
    b.o.click_on("Save");
    assert_eq!(opening(&b)["occurred_on"], json!("2026-11-01"));
    assert_eq!(m.said.get_untracked(), None);
}

#[test]
fn over_a_book_hide_then_show_and_delete_only_what_is_unused() {
    let mut b = Booked::new("manager-hide");
    let open = |b: &Booked| -> Vec<String> {
        b.call("account.balances", json!({ "as_of": "2026-12-05" }))
            .as_array()
            .unwrap()
            .iter()
            .map(|account| account["name"].as_str().unwrap().to_owned())
            .collect()
    };
    b.o.click_beside("Rent", HIDE);
    assert_eq!(b.account("Rent")["closed"], json!(true));
    assert!(!open(&b).contains(&"Rent".to_owned()));
    // Still listed here, to be shown again.
    b.o.click_beside("Rent", SHOW);
    assert_eq!(b.account("Rent")["closed"], json!(false));
    assert!(open(&b).contains(&"Rent".to_owned()));
    // The holiday fund is unused: pressed twice, deleted.
    b.o.click_beside("Holiday fund", DELETE);
    b.o.click_beside("Holiday fund", SURE);
    assert!(
        !b.call("account.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .any(|account| account["name"] == "Holiday fund")
    );
    assert!(!b.o.says("Holiday fund"));
    // A used one's button is off; asked anyway, the core refuses, and the
    // status line says why.
    let rent = b.account("Rent")["id"].as_i64().unwrap();
    let state = b.o.state;
    let row = rows(&crate::model::reply::accounts(&b.call("account.list", json!({}))).unwrap())
        .into_iter()
        .find(|row| row.id == rent)
        .unwrap();
    let this = memo(move || Some(row.clone()));
    delete(state, this);
    b.o.sync();
    let said = state.manager.said.get_untracked().unwrap();
    assert!(said.text.starts_with("Rent has 1 transaction"), "{}", said.text);
    assert!(b.o.says(&said.text));
    assert!(b.o.says("Rent"));
}

#[test]
fn over_a_book_a_delete_refused_for_a_use_made_behind_the_windows_back_shows_that_use() {
    let mut b = Booked::new("manager-stale");
    let id = |b: &Booked, name: &str| b.account(name)["id"].clone();
    let (holiday, current) = (id(&b, "Holiday fund"), id(&b, "Current"));
    // A payment into the holiday fund, recorded behind the window's back:
    // its row still says it is unused, and its delete is on.
    b.call(
        "txn.create",
        json!({
            "occurred_on": "2026-12-02", "description": "Deposit",
            "postings": [
                { "account_id": current, "amount_minor": -10_000 },
                { "account_id": holiday, "amount_minor": 10_000 },
            ],
        }),
    );
    b.o.on_the_line_of("Holiday fund", UNUSED);
    b.o.click_beside("Holiday fund", DELETE);
    b.o.click_beside("Holiday fund", SURE);
    // The core refuses, which the status line says; the book is asked
    // again, and the row says what uses it now, with its delete off.
    let said = b.o.state.manager.said.get_untracked().unwrap();
    assert!(
        said.text.starts_with("Holiday fund has 1 transaction"),
        "{}",
        said.text
    );
    let uses = b.o.on_the_line_of("Holiday fund", "1 txn");
    assert_eq!(b.o.drawn_in(uses), token(TEXT_FAINT));
    b.o.click_beside("Holiday fund", DELETE);
    assert_eq!(b.o.state.manager.armed.get_untracked(), None);
    assert_eq!(b.account("Holiday fund")["id"], holiday, "still in the book");
}
