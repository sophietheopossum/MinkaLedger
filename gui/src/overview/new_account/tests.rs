//! The new account form: what it makes of what is typed (`model`), and the
//! form itself in a window with no GPU, over a stand-in core that writes
//! down what it is asked, over the fake core process, and over a throwaway
//! book through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::Failed;
use crate::core::tests::{Scratch, book as named_book, fake_program, holding};
use crate::frame::HEIGHT;
use crate::frame::tests::Open;
use crate::frame::tests::quads;
use crate::kit::focus::has_the_keys;
use crate::kit::messages::{Tone, Write};
use crate::kit::money::Amount;
use crate::model::reply;
use crate::model::tests::scales as scales_of;
use crate::overview::tests::{Seeded, call, seeded};
use crate::state::tests::{Asked, heard_all, nothing_coming};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use anti_webui::core::tree::with_doc;
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

/// What `currency.list` answers for a new book: euros, pounds and dollars
/// of 2 places, yen of none, in the core's order.
fn currencies_answer() -> Value {
    Value::Array(
        [("EUR", 2), ("GBP", 2), ("JPY", 0), ("USD", 2)]
            .iter()
            .map(|(code, digits)| {
                json!({ "code": code, "minor_digits": digits, "name": code, "accounts": 0,
                        "postings": 0, "is_display": *code == "GBP" })
            })
            .collect(),
    )
}

fn scales() -> crate::model::Scales {
    scales_of(&[("EUR", 2), ("GBP", 2), ("JPY", 0), ("USD", 2)])
}

fn typed(name: &str, kind: Kind, currency: &str, opening: &str) -> Typed {
    Typed {
        name: name.into(),
        kind,
        currency: currency.into(),
        opening: opening.into(),
    }
}

fn checked(typed: &Typed) -> Checked {
    check(typed, &scales(), day(2026, 12, 5))
}

#[test]
fn create_may_be_pressed_with_a_name_and_an_opening_that_reads() {
    // shell.qml:660: a name; and here an opening that is blank or reads.
    for (case, typed) in [
        ("a name", typed("Savings", Kind::Asset, "GBP", "")),
        ("an opening", typed("Savings", Kind::Asset, "GBP", "100")),
        (
            "an asset overdrawn",
            typed("Current", Kind::Asset, "GBP", "-20"),
        ),
        ("zero", typed("Savings", Kind::Asset, "GBP", "0")),
        // An income account takes no opening, whatever is typed for it.
        ("an income", typed("Salary", Kind::Income, "GBP", "lots")),
        ("spaces around", typed("  Rent ", Kind::Expense, "GBP", "")),
    ] {
        assert!(checked(&typed).complete, "{case}");
    }
    for (case, typed) in [
        ("no name", typed("", Kind::Asset, "GBP", "")),
        ("only spaces", typed("   ", Kind::Expense, "GBP", "")),
        (
            "an opening that is no number",
            typed("Savings", Kind::Asset, "GBP", "lots"),
        ),
        (
            "too many places",
            typed("Savings", Kind::Asset, "GBP", "1.005"),
        ),
        ("places in yen", typed("Yen jar", Kind::Asset, "JPY", "1.5")),
        ("a comma", typed("Card", Kind::Liability, "GBP", "1,5")),
    ] {
        let checked = checked(&typed);
        assert!(!checked.complete, "{case}");
        assert_eq!(checked.request, None, "{case}");
    }
}

#[test]
fn create_sends_the_trimmed_name_and_an_opening_signed_by_kind_at_the_currencys_scale() {
    // shell.qml:663-690.
    assert_eq!(
        checked(&typed("  Holiday fund ", Kind::Asset, "EUR", "250")).request,
        Some(json!({
            "name": "Holiday fund", "kind": "asset", "currency": "EUR",
            "opening_minor": 25_000, "opening_on": "2026-12-05",
        }))
    );
    // What is owed on a liability is below zero, however it is typed.
    for owed in ["1,200.50", "-1200.50", "(1200.50)"] {
        assert_eq!(
            checked(&typed("Loan", Kind::Liability, "GBP", owed)).request,
            Some(json!({
                "name": "Loan", "kind": "liability", "currency": "GBP",
                "opening_minor": -120_050, "opening_on": "2026-12-05",
            })),
            "{owed}"
        );
    }
    // An asset's as typed, below zero too.
    assert_eq!(
        checked(&typed("Current", Kind::Asset, "GBP", "-20"))
            .request
            .unwrap()["opening_minor"],
        json!(-2000)
    );
    // Yen have no places.
    assert_eq!(
        checked(&typed("Yen jar", Kind::Asset, "JPY", "1000"))
            .request
            .unwrap()["opening_minor"],
        json!(1000)
    );
    // Nothing typed, or a kind that holds no money: no opening at all.
    for typed in [
        typed("Savings", Kind::Asset, "GBP", ""),
        typed("Savings", Kind::Asset, "GBP", "   "),
        typed("Salary", Kind::Income, "GBP", "100"),
        typed("Rent", Kind::Expense, "GBP", "100"),
    ] {
        let request = checked(&typed).request.unwrap();
        assert_eq!(request.get("opening_minor"), None, "{request}");
        assert_eq!(request.get("opening_on"), None, "{request}");
    }
    // Zero typed is sent, as the QML sent it: the core writes nothing.
    assert_eq!(
        checked(&typed("Savings", Kind::Asset, "GBP", "0"))
            .request
            .unwrap()["opening_minor"],
        json!(0)
    );
}

#[test]
fn the_opening_is_read_again_at_the_scale_of_the_currency_chosen_since() {
    // "100" typed for pounds, then yen chosen: 100 yen, never 10000.
    let mut form = typed("Jar", Kind::Asset, "GBP", "100");
    assert_eq!(checked(&form).opening, Amount::Ready(10_000));
    form.currency = "JPY".into();
    assert_eq!(checked(&form).opening, Amount::Ready(100));
    assert_eq!(checked(&form).request.unwrap()["opening_minor"], json!(100));
    // And at the kind chosen since: owed once it is a liability.
    form.kind = Kind::Liability;
    assert_eq!(checked(&form).opening, Amount::Ready(-100));
    form.kind = Kind::Expense;
    assert_eq!(checked(&form).opening, Amount::Blank);
}

#[test]
fn an_opening_is_never_sent_at_a_scale_currency_list_has_not_said() {
    // Before currency.list has answered, every currency is read at 2
    // places: "1000" typed for yen would go to the book as 100000.
    let untold = crate::model::Scales::default();
    let jar = typed("Yen jar", Kind::Asset, "JPY", "1000");
    let made = check(&jar, &untold, day(2026, 12, 5));
    assert_eq!(made.opening, Amount::Ready(100_000));
    assert!(!made.complete);
    assert_eq!(made.request, None);
    // With no opening there is no amount to read, and the account may be
    // made.
    for blank in [
        typed("Yen jar", Kind::Asset, "JPY", ""),
        typed("Rent", Kind::Expense, "GBP", "100"),
    ] {
        assert!(check(&blank, &untold, day(2026, 12, 5)).complete);
    }
    // Told of yen, the same is 1000 yen.
    let told = scales_of(&[("JPY", 0)]);
    assert_eq!(
        check(&jar, &told, day(2026, 12, 5)).request.unwrap()["opening_minor"],
        json!(1000)
    );
}

#[test]
fn a_name_taken_is_said_in_plain_words_and_only_that_refusal_of_the_database() {
    let refused = |code: &str, message: &str| Failed::Refused {
        code: code.into(),
        message: message.into(),
    };
    assert_eq!(
        refusal(
            &refused("sql", "UNIQUE constraint failed: account.name"),
            "Current"
        ),
        Refusal {
            words: "there is already an account named Current".into(),
            of_the_name: true
        }
    );
    // The book's own name: the core's words, of the name.
    let reserved =
        "Opening balances (GBP) is the counterweight, and the book keeps that name for it";
    assert_eq!(
        refusal(
            &refused("reserved_name", reserved),
            "Opening balances (GBP)"
        ),
        Refusal {
            words: reserved.into(),
            of_the_name: true
        }
    );
    // Anything else is the core's, and is not of the name: another table's
    // or another rule's failure, the same words with another code, or
    // the same failure with more words.
    for (code, message) in [
        ("sql", "UNIQUE constraint failed: currency.code"),
        ("sql", "NOT NULL constraint failed: account.name"),
        ("sql", "disk I/O error"),
        ("already_exists", "UNIQUE constraint failed: account.name"),
        (
            "sql",
            "UNIQUE constraint failed: account.name, account.kind",
        ),
        ("sql", "UNIQUE constraint failed: account.name "),
    ] {
        assert_eq!(
            refusal(&refused(code, message), "Current"),
            Refusal {
                words: message.into(),
                of_the_name: false
            },
            "{code}: {message}"
        );
    }
    // The core gone: the window's words, under the buttons.
    for failed in [Failed::Stopped, Failed::NotRunning] {
        let said = refusal(&failed, "Current");
        assert_eq!(said.words, Write::Change.failed(&failed));
        assert!(!said.of_the_name);
    }
}

#[test]
fn the_form_says_what_the_qml_said() {
    // shell.qml:582, :594, :654-656, :661, :702-703.
    assert_eq!(NAME_HINT, "Current, Rent, Salary…");
    assert_eq!(
        Kind::ALL.map(Kind::word),
        ["asset", "liability", "income", "expense"]
    );
    assert_eq!(Kind::ALL.map(Kind::holds), [true, true, false, false]);
    assert_eq!(Kind::Liability.opening_label(), "currently owed (optional)");
    assert_eq!(Kind::Asset.opening_label(), "starting balance (optional)");
    assert_eq!((FIRST_KIND, FIRST_CURRENCY), (Kind::Expense, "GBP"));
    assert_eq!(create_label(false), "Create");
    assert_eq!(create_label(true), "Creating…");
    assert_eq!(created("Holiday fund"), "Holiday fund: account created");
}

// ---- the form in a window ----

/// A stand-in core whose book has one account and a new book's currencies,
/// which writes down what it is asked, makes every account but one named
/// Current, which is taken, or Opening balances (GBP), which the book keeps
/// for itself, refused as the core refuses them, or Broken, which its
/// database fails to write.
fn stand_in() -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            "account.balances" => Ok(json!([{ "account_id": 1, "name": "Current",
                "kind": "asset", "currency": "GBP", "balance_minor": 150_000 }])),
            "currency.list" => Ok(currencies_answer()),
            "forecast.project" => Ok(nothing_coming(&params)),
            "account.create" if params["name"] == "Current" => Err(json!({
                "code": "sql", "message": "UNIQUE constraint failed: account.name",
            })),
            "account.create" if params["name"] == "Opening balances (GBP)" => Err(json!({
                "code": "reserved_name",
                "message": "Opening balances (GBP) is the per-currency counterweight the core \
                            posts opening balances against, and the book keeps that name for it",
            })),
            "account.create" if params["name"] == "Broken" => Err(json!({
                "code": "sql", "message": "disk I/O error",
            })),
            "account.create" => {
                Ok(json!({ "id": 9, "opening_minor": params.get("opening_minor") }))
            }
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

/// The window over the stand-in, on the overview.
struct Form {
    o: Open,
    asked: Asked,
}

impl Form {
    fn new() -> Form {
        let (o, asked) = Open::over(HEIGHT, stand_in);
        Form { o, asked }
    }

    /// The same at `scale`.
    fn at(scale: f64) -> Form {
        let kept: Rc<RefCell<Option<Asked>>> = Rc::default();
        let out = kept.clone();
        let mut o = Open::built(scale, crate::frame::WIDTH, HEIGHT, move || {
            crate::theme::install();
            let (state, asked) = stand_in();
            *out.borrow_mut() = Some(asked);
            (state, crate::frame::root(state))
        });
        o.sync();
        let asked = kept.borrow_mut().take().expect("the root ran");
        Form { o, asked }
    }

    fn a(&self) -> NewAccount {
        self.o.state.account
    }

    /// What `account.create` was asked with, each time.
    fn creates(&self) -> Vec<Value> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| method == "account.create")
            .map(|(_, params)| params.clone())
            .collect()
    }

    fn keys_in(&mut self, input: NodeRef) -> bool {
        self.o.sync();
        has_the_keys(input)
    }

    /// The opening balance given the keys and `text` typed in it.
    fn type_opening(&mut self, text: &str) {
        self.a().inputs.opening.focus();
        self.o.sync();
        self.o.type_in(text);
    }
}

#[test]
fn accounts_shows_no_sliver_of_a_row_under_a_form_that_leaves_it_less_than_one() {
    let mut f = Form::new();
    let a = f.a();
    assert!(f.o.says("Current"));
    // The form for an asset leaves the list less than a row at the
    // window's first size: no row shows, where a sliver of one did.
    f.o.click_on("+ account");
    a.name.set("Holiday fund".into());
    a.kind.set(Kind::Asset);
    f.o.sync();
    assert!(!f.o.says("Current"), "a sliver of a row shows");
    // The form for an expense has no opening balance, and leaves room for
    // a row: it shows.
    a.kind.set(Kind::Expense);
    f.o.sync();
    assert!(f.o.says("Current"));
}

#[test]
fn plus_account_shows_the_form_with_the_keys_in_its_name_and_hides_it_keeping_what_is_typed() {
    let mut f = Form::new();
    let a = f.a();
    assert!(f.o.says("+ account"));
    assert!(!f.o.says("Create"), "hidden at first");
    f.o.click_on("+ account");
    assert!(a.shown.get_untracked());
    for word in [
        "name",
        "asset",
        "liability",
        "income",
        "expense",
        "EUR",
        "GBP",
        "JPY",
        "USD",
        "+ currency…",
        "Create",
        "Cancel",
    ] {
        assert!(f.o.says(word), "{word}");
    }
    // Expense is chosen at first, so there is no opening balance.
    assert!(!f.o.says("starting balance (optional)"));
    assert!(f.keys_in(a.inputs.name));
    f.o.type_in("Savings");
    assert_eq!(a.name.get_untracked(), "Savings");
    // Again: hidden, what was typed kept, and the keys out of the hidden
    // field: with "+ account", which was clicked.
    f.o.click_on("+ account");
    assert!(!a.shown.get_untracked());
    assert!(!f.o.says("Create"));
    assert_eq!(a.name.get_untracked(), "Savings");
    assert!(!f.keys_in(a.inputs.name));
    assert!(with_doc(|d| d
        .state
        .focused
        .is_some_and(|id| d.nodes[id].visible)));
    // Cancel does the same (shell.qml:697).
    f.o.click_on("+ account");
    assert!(f.o.says("Create"));
    f.o.click_on("Cancel");
    assert!(!a.shown.get_untracked());
    assert_eq!(a.name.get_untracked(), "Savings");
    assert!(f.keys_in(f.o.state.keys));
    assert!(f.creates().is_empty());
}

#[test]
fn filled_in_and_created_it_sends_the_request_and_hides_emptied_with_the_kind_and_currency_kept() {
    let mut f = Form::new();
    let a = f.a();
    f.o.click_on("+ account");
    f.o.type_in("  Holiday fund ");
    f.o.click_on("asset");
    assert_eq!(a.kind.get_untracked(), Kind::Asset);
    assert!(f.o.says("starting balance (optional)"));
    f.o.click_on("EUR");
    assert_eq!(a.currency.get_untracked(), "EUR");
    f.type_opening("250");
    f.o.click_on("Create");
    assert_eq!(
        f.creates(),
        [json!({
            "name": "Holiday fund", "kind": "asset", "currency": "EUR",
            "opening_minor": 25_000, "opening_on": "2026-12-05",
        })]
    );
    // Hidden and emptied, the kind and currency kept for the next
    // (shell.qml:122-131), the keys the window's, and a snackbar.
    assert!(!a.shown.get_untracked());
    assert_eq!(a.name.get_untracked(), "");
    assert_eq!(a.opening.get_untracked(), "");
    assert_eq!(a.kind.get_untracked(), Kind::Asset);
    assert_eq!(a.currency.get_untracked(), "EUR");
    assert!(f.keys_in(f.o.state.keys));
    assert!(f.o.says("Holiday fund: account created"));
    // The book is asked again after the write.
    let methods: Vec<String> = f.asked.borrow().iter().map(|(m, _)| m.clone()).collect();
    let at = methods.iter().position(|m| m == "account.create").unwrap();
    assert_eq!(methods[at + 1], "account.balances");
    // Opened again: empty, an asset in euros.
    f.o.click_on("+ account");
    assert!(f.o.says("starting balance (optional)"));
}

#[test]
fn the_kinds_and_currencies_are_filter_chips_and_the_one_chosen_is_red_with_ground_on_it() {
    // As MinkaConf's rows that pick one of a few values: md3e's
    // `selected_container` and `on_selected_container`, which are Proustite's
    // `red` and `ground`; the others are not filled, their labels
    // `textMuted`, md3e's `on_surface_variant`.
    for scale in [1.0, 1.25] {
        let mut f = Form::at(scale);
        let a = f.a();
        f.o.click_on("+ account");
        f.o.click_on("asset");
        f.o.click_on("EUR");
        assert_eq!(a.kind.get_untracked(), Kind::Asset);
        assert_eq!(a.currency.get_untracked(), "EUR");
        let scene = f.o.settled();
        let form = a.inputs.form.rect().unwrap();
        let red = color(RED).snapped();
        let padding = (16.0 * scale).floor() as i32;
        for (word, chosen) in [
            ("asset", true),
            ("liability", false),
            ("income", false),
            ("expense", false),
            ("EUR", true),
            ("GBP", false),
            ("JPY", false),
            ("USD", false),
        ] {
            let at = f.o.text(word);
            let at_scale = format!("{word} at {scale}");
            // Whole inside the form's column, md3e's padding after it.
            assert!(at.x > form.x, "{at_scale}: {at:?} in {form:?}");
            assert!(
                at.x + at.width + padding <= form.x + form.width,
                "{at_scale}: {at:?} in {form:?}"
            );
            let filled: Vec<RectI> = quads(&scene)
                .into_iter()
                .filter(|q| q.background == red)
                .map(|q| q.rect)
                .filter(|q| {
                    q.x <= at.x
                        && at.x + at.width <= q.x + q.width
                        && q.y <= at.y
                        && at.y + at.height <= q.y + q.height
                })
                .collect();
            assert_eq!(filled.len(), usize::from(chosen), "{at_scale}: {filled:?}");
            for chip in &filled {
                assert!(
                    chip.x >= form.x && chip.x + chip.width <= form.x + form.width,
                    "{at_scale}: {chip:?}"
                );
            }
            let label = if chosen { GROUND } else { TEXT_MUTED };
            assert_eq!(f.o.drawn_in(at), color(label).snapped(), "{at_scale}");
        }
    }
}

#[test]
fn a_liability_sends_what_is_owed_below_zero_and_create_is_off_without_a_name() {
    let mut f = Form::new();
    let a = f.a();
    f.o.click_on("+ account");
    f.o.click_on("liability");
    assert!(f.o.says("currently owed (optional)"));
    assert!(!f.o.says("starting balance (optional)"));
    f.type_opening("1,200.50");
    // No name: Create is off, and a click on it sends nothing.
    f.o.click_on("Create");
    assert!(f.creates().is_empty());
    // A name of spaces is none.
    a.inputs.name.focus();
    f.o.sync();
    f.o.type_in("   ");
    f.o.click_on("Create");
    assert!(f.creates().is_empty());
    a.name.set("Loan".into());
    f.o.sync();
    f.o.click_on("Create");
    assert_eq!(
        f.creates(),
        [json!({
            "name": "Loan", "kind": "liability", "currency": "GBP",
            "opening_minor": -120_050, "opening_on": "2026-12-05",
        })]
    );
}

/// Where the one text that says `said` in the form shows, if it does: the
/// lowest, for the header's error line is above ACCOUNTS.
fn in_the_form(o: &mut Open, said: &str) -> Option<RectI> {
    o.texts()
        .into_iter()
        .filter(|(text, at)| text == said && at.x < crate::overview::ACCOUNTS_W as i32 + 14)
        .map(|(_, at)| at)
        .max_by_key(|at| at.y)
}

/// Whether `line` is under the name's field and over the kinds' chips.
fn under_the_name(o: &mut Open, a: NewAccount, line: RectI) -> bool {
    let name = a.inputs.name.rect().unwrap();
    let asset = o.text("asset");
    line.y >= name.y + name.height && line.y + line.height <= asset.y
}

/// Whether `line` is under Create and Cancel.
fn under_the_buttons(o: &mut Open, line: RectI) -> bool {
    let create = o.text("Create");
    line.y >= create.y + create.height
}

#[test]
fn a_refusal_is_said_in_the_form_in_amber_and_in_the_header_and_the_form_stays() {
    let mut f = Form::new();
    let a = f.a();
    f.o.click_on("+ account");
    f.o.type_in("  Current ");
    f.o.click_on("Create");
    assert_eq!(f.creates().len(), 1);
    // A name that is taken, in the window's words, with the name as it was
    // sent, under the name; the header keeps the core's words.
    let said = "there is already an account named Current";
    assert_eq!(a.said.get_untracked(), Some(Said::error(said)));
    assert!(a.of_the_name.get_untracked());
    let core = "UNIQUE constraint failed: account.name";
    assert_eq!(f.o.state.core.error.get_untracked(), core);
    let shown: Vec<_> =
        f.o.texts()
            .into_iter()
            .filter(|(text, _)| text == said || text == core)
            .collect();
    assert_eq!(shown.len(), 2, "in the form and in the header: {shown:?}");
    let line = in_the_form(&mut f.o, said).expect("said in the form");
    assert!(under_the_name(&mut f.o, a, line), "{line:?}");
    assert_eq!(f.o.drawn_in(line), color(WARN_AMBER).snapped());
    assert!(a.shown.get_untracked());
    assert_eq!(a.name.get_untracked(), "  Current ");
    assert!(!a.creating.get_untracked());
    // A name the book keeps for itself, in the core's words, under the
    // name too.
    a.name.set("Opening balances (GBP)".into());
    f.o.sync();
    assert_eq!(a.said.get_untracked(), None, "a change puts the line away");
    assert_eq!(in_the_form(&mut f.o, said), None);
    f.o.click_on("Create");
    let reserved = a.said.get_untracked().unwrap();
    assert_eq!(reserved.tone, Tone::Error);
    assert!(
        reserved
            .text
            .ends_with("and the book keeps that name for it"),
        "{reserved:?}"
    );
    let line = in_the_form(&mut f.o, &reserved.text).expect("said in the form");
    assert!(under_the_name(&mut f.o, a, line), "{line:?}");
    // Any other refusal, under the buttons, in the core's words.
    a.name.set("Broken".into());
    f.o.sync();
    f.o.click_on("Create");
    assert_eq!(a.said.get_untracked(), Some(Said::error("disk I/O error")));
    assert!(!a.of_the_name.get_untracked());
    let line = in_the_form(&mut f.o, "disk I/O error").expect("said in the form");
    assert!(under_the_buttons(&mut f.o, line), "{line:?}");
    assert!(!under_the_name(&mut f.o, a, line), "{line:?}");
    // Hiding the form puts the line away too.
    f.o.click_on("Cancel");
    assert_eq!(a.said.get_untracked(), None);
}

#[test]
fn plus_currency_opens_the_currencies_and_the_form_is_there_on_the_way_back() {
    let mut f = Form::new();
    let a = f.a();
    f.o.click_on("+ account");
    f.o.type_in("Franc jar");
    f.o.click_on("+ currency…");
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Currencies);
    assert!(f.o.says("CURRENCIES"));
    f.o.click_on("overview");
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Overview);
    assert!(a.shown.get_untracked());
    assert!(f.o.says("Create"));
    assert_eq!(a.name.get_untracked(), "Franc jar");
}

#[test]
fn at_the_windows_first_size_the_form_scrolls_to_show_what_it_says_and_what_it_is_of() {
    for scale in [1.0, 1.25] {
        let mut f = Form::at(scale);
        let a = f.a();
        f.o.click_on("+ account");
        f.o.type_in("Broken");
        f.o.click_on("liability");
        // A refusal not of the name: the line under the buttons, with them,
        // all in view.
        f.o.click_on("Create");
        f.o.sync();
        let form = a.inputs.form.rect().unwrap();
        let (create, cancel) = (f.o.text("Create"), f.o.text("Cancel"));
        let line = in_the_form(&mut f.o, "disk I/O error").expect("said in the form");
        assert_eq!(create.y, cancel.y);
        assert!(
            line.y > create.y + create.height,
            "at {scale}: {line:?} under {create:?}"
        );
        assert!(create.y >= form.y, "at {scale}: {create:?} in {form:?}");
        assert!(
            line.y + line.height <= form.y + form.height,
            "at {scale}: {line:?} in {form:?}"
        );
        // And the form ends inside ACCOUNTS' box, which ends a gap above
        // UPCOMING's, 10 in from its edge.
        let upcoming = f.o.text("UPCOMING");
        let px = |logical: f32| (f64::from(logical) * scale).round() as i32;
        let inside = px(crate::overview::INSIDE);
        let box_end = upcoming.y - inside - px(crate::overview::GAP) - inside;
        assert!(
            form.y + form.height <= box_end + 1,
            "at {scale}: {form:?} to {box_end}"
        );
        // A refusal of the name, by a click on Create at the form's foot:
        // the form scrolls to show the name and the line under it, both
        // whole.
        a.name.set("Current".into());
        f.o.sync();
        f.o.click_on("Create");
        f.o.sync();
        let form = a.inputs.form.rect().unwrap();
        let name = a.inputs.name.rect().unwrap();
        let line = in_the_form(&mut f.o, "there is already an account named Current")
            .expect("said in the form");
        assert!(name.y >= form.y, "at {scale}: {name:?} in {form:?}");
        assert!(
            line.y + line.height <= form.y + form.height,
            "at {scale}: {line:?} in {form:?}"
        );
    }
}

// ---- over the fake core process ----

#[test]
fn while_an_account_is_made_a_second_create_sends_nothing() {
    let scratch = Scratch::new("account-twice");
    let mut o = Open::over_the_fake(fake_program(&scratch), Panel::Overview);
    let state = o.state;
    let a = state.account;
    o.click_on("+ account");
    o.type_in("Savings");
    o.click_on("Create");
    assert!(a.creating.get_untracked());
    assert!(o.says("Creating…"));
    // The button again, which is off, and "+ account", which is too.
    let button = o.text("Creating…");
    o.click(button);
    o.click_on("+ account");
    assert!(a.shown.get_untracked());
    heard_all(state);
    assert!(!a.creating.get_untracked());
    assert_eq!(
        scratch.methods(|method| method == "account.create"),
        ["account.create"]
    );
    assert!(!a.shown.get_untracked());
    o.sync();
    assert!(o.says("Savings: account created"));
}

#[test]
fn when_the_core_stops_mid_write_the_form_says_to_check_and_keeps_what_is_typed() {
    // A core that holds every account it is asked to make, and ends at
    // `die`.
    let scratch = Scratch::new("account-stopped");
    let mut o = Open::over_the_fake(holding(&scratch, "account.create"), Panel::Overview);
    let state = o.state;
    let a = state.account;
    o.click_on("+ account");
    o.type_in("Savings");
    o.click_on("Create");
    assert!(a.creating.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !a.creating.get_untracked()
    });
    assert_eq!(
        a.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
    o.sync();
    assert!(o.says(Write::Change.stopped()));
    assert!(a.shown.get_untracked());
    assert_eq!(a.name.get_untracked(), "Savings");
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, on the
/// overview, as of 5/12/2026 (`overview::tests::seeded`).
struct Booked {
    s: Seeded,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let mut s = seeded(name, 1.0);
        s.o.sync();
        Booked { s }
    }

    /// The book's account named `name`, closed or not.
    fn named(&self, name: &str) -> Option<Value> {
        call(&self.s.o, "account.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .cloned()
    }

    fn balance(&self, name: &str) -> Option<i64> {
        call(
            &self.s.o,
            "account.balances",
            json!({ "as_of": "2026-12-05" }),
        )
        .as_array()
        .unwrap()
        .iter()
        .find(|account| account["name"] == name)
        .and_then(|account| account["balance_minor"].as_i64())
    }

    /// The account made by the form, filled in by hand and created by a
    /// click.
    fn make(&mut self, name: &str, kind: &str, currency: &str, opening: &str) {
        let o = &mut self.s.o;
        let a = o.state.account;
        if !a.shown.get_untracked() {
            o.click_on("+ account");
        }
        a.name.set(name.into());
        a.opening.set(opening.into());
        o.sync();
        o.click_on(kind);
        o.click_on(currency);
        // At its foot, where Create is when the form is taller than
        // ACCOUNTS has room for, as after a refusal of the name.
        a.inputs.form.scroll_to(0.0, 10_000.0);
        o.sync();
        o.click_on("Create");
    }
}
#[test]
fn an_account_made_has_its_name_trimmed_and_its_opening_signed_at_its_scale_and_shows() {
    let mut b = Booked::new("account-book-made");
    assert_eq!(b.named("Loan"), None);
    b.make("  Loan ", "liability", "GBP", "1,200.50");
    assert!(b.s.o.says("Loan: account created"));
    let loan = b.named("Loan").expect("made, by its trimmed name");
    assert_eq!(loan["kind"], "liability");
    assert_eq!(b.named("  Loan "), None);
    assert_eq!(b.balance("Loan"), Some(-120_050));
    // A yen asset: yen have no places.
    b.make("Yen jar", "asset", "JPY", "1000");
    assert_eq!(b.named("Yen jar").unwrap()["currency"], "JPY");
    assert_eq!(b.balance("Yen jar"), Some(1000));
    // The window asked again, and ACCOUNTS shows both.
    let o = &mut b.s.o;
    let shown = o
        .state
        .loaded
        .with_untracked(|loaded| reply::balances(loaded.balances.as_ref().unwrap()).unwrap());
    assert!(shown.iter().any(|account| account.name == "Loan"));
    assert!(o.says("Loan"));
    assert!(o.says("Yen jar"));
    assert!(o.says("-1200.50"));
}

#[test]
fn a_name_that_is_taken_or_the_books_own_is_refused_and_nothing_is_written() {
    let mut b = Booked::new("account-book-refused");
    let before = call(&b.s.o, "account.list", json!({}));
    b.make("Current", "asset", "GBP", "");
    let said = b.s.o.state.account.said.get_untracked().unwrap();
    assert_eq!(
        said,
        Said::error("there is already an account named Current")
    );
    // The core's own refusal, which the form words again, and which the
    // header says as the core does.
    assert_eq!(
        (TAKEN.0, TAKEN.1),
        ("sql", "UNIQUE constraint failed: account.name")
    );
    assert_eq!(
        b.s.o.state.core.error.get_untracked(),
        "UNIQUE constraint failed: account.name"
    );
    b.make("Opening balances (GBP)", "asset", "GBP", "");
    let said = b.s.o.state.account.said.get_untracked().unwrap();
    assert_eq!(said.tone, Tone::Error);
    assert!(
        said.text.starts_with("Opening balances (GBP) is "),
        "{said:?}"
    );
    assert!(b.s.o.says(&said.text));
    assert_eq!(call(&b.s.o, "account.list", json!({})), before);
    assert!(b.s.o.state.account.shown.get_untracked());
}
