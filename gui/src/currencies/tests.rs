//! The currencies panel: what it makes of a code and of the book's
//! currencies (`model`), and the panel in a window with no GPU, over a
//! stand-in core that writes down what it is asked, over the fake core
//! process, and over a throwaway book, made in a test's own directory,
//! through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{book as named_book, fake_program, holding, scratch};
use crate::frame::HEIGHT;
use crate::frame::tests::{Open, Throwaway, runs, token};
use crate::shot::trailing_icon;
use crate::state::Destination;
use crate::state::tests::{Asked, asked_for, heard_all, nothing_coming};
use crate::today::tests::day;
use anti_webui::app::headless::spread;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

/// A currency as `currency.list` answers one.
fn row(code: &str, digits: u32, name: &str, accounts: i64, postings: i64, display: bool) -> Value {
    json!({ "code": code, "minor_digits": digits, "name": name, "accounts": accounts,
            "postings": postings, "is_display": display })
}

fn read(row: Value) -> Currency {
    reply::currencies(&json!([row])).unwrap().remove(0)
}

#[test]
fn the_table_is_the_qmls_forty_four_codes_with_their_scales() {
    // CurrencyPanel.qml:33-58.
    assert_eq!(ISO_4217.len(), 44);
    for (i, (code, _, _)) in ISO_4217.iter().enumerate() {
        assert!(is_a_code(code), "{code}");
        assert!(!ISO_4217[..i].iter().any(|(other, _, _)| other == code), "{code} twice");
    }
    let of = |digits: u32| -> Vec<&str> {
        ISO_4217
            .iter()
            .filter(|(_, _, d)| *d == digits)
            .map(|(code, _, _)| *code)
            .collect()
    };
    assert_eq!(of(0), ["JPY", "KRW", "ISK", "CLP", "VND"]);
    assert_eq!(of(3), ["BHD", "IQD", "JOD", "KWD", "LYD", "OMR", "TND"]);
    assert_eq!(of(8), ["BTC"]);
    assert_eq!(of(2).len(), 31);
    assert_eq!(known("CHF"), Some(("Swiss Franc", 2)));
    assert_eq!(known("ILS"), Some(("New Israeli Sheqel", 2)));
    assert_eq!(known("OMR"), Some(("Rial Omani", 3)));
    assert_eq!(known("XAU"), None);
    assert_eq!(known("chf"), None, "the table is asked in capitals");
    // No 18-place currency: the core takes 8 at most (:14-15).
    assert!(ISO_4217.iter().all(|(_, _, d)| *d <= 8));
    assert_eq!(DIGITS, [0, 2, 3, 4, 6, 8]);
    assert_eq!(FIRST_DIGITS, 2);
}

#[test]
fn a_code_is_read_trimmed_in_capitals_and_said_of_in_the_qmls_order() {
    // CurrencyPanel.qml:75-79, :152-169.
    assert_eq!(code_of("  chf "), "CHF");
    assert_eq!(code_of("Eur"), "EUR");
    let book = ["EUR".to_owned(), "GBP".to_owned(), "QQQ".to_owned()];
    for typed in ["", "C", "CH", "CHFF", "C1F", "C F", "ÇHF", "-CHF"] {
        assert_eq!(verdict(&code_of(typed), &book), Verdict::NotACode, "{typed:?}");
    }
    assert_eq!(
        verdict(&code_of(" chf"), &book),
        Verdict::Known {
            name: "Swiss Franc",
            digits: 2
        }
    );
    // The book's own, whether the table knows it or not, before the table.
    assert_eq!(verdict("EUR", &book), Verdict::InTheBook);
    assert_eq!(verdict("QQQ", &book), Verdict::InTheBook);
    assert_eq!(verdict("XAU", &book), Verdict::Unknown);
    assert_eq!(verdict("JPY", &[]), Verdict::Known { name: "Yen", digits: 0 });
    // The words, their colours and the line under them.
    let chf = verdict("CHF", &book);
    assert_eq!(
        (chf.words(), chf.colour(), chf.scale_line()),
        ("Swiss Franc", OK_GREEN, Some("2 decimal places (ISO 4217)".to_owned()))
    );
    let yen = verdict("JPY", &book);
    assert_eq!(yen.scale_line().as_deref(), Some("0 decimal places (ISO 4217)"));
    assert_eq!(
        (Verdict::InTheBook.words(), Verdict::InTheBook.colour()),
        ("already in this book", WARN_AMBER)
    );
    assert_eq!(
        (Verdict::NotACode.words(), Verdict::NotACode.colour()),
        ("three letters", TEXT_FAINT)
    );
    assert_eq!(
        (Verdict::Unknown.words(), Verdict::Unknown.colour()),
        ("not a code I know — say how many decimal places", TEXT_FAINT)
    );
    for v in [Verdict::NotACode, Verdict::InTheBook, Verdict::Unknown] {
        assert_eq!(v.scale_line(), None, "{v:?}");
    }
    // Only an unknown code asks; a known or unknown one may be added.
    assert!(Verdict::Unknown.asks() && !chf.asks() && !Verdict::NotACode.asks());
    assert!(chf.may_add() && Verdict::Unknown.may_add());
    assert!(!Verdict::NotACode.may_add() && !Verdict::InTheBook.may_add());
}

#[test]
fn add_sends_the_tables_name_and_scale_or_what_was_typed_and_chosen() {
    // CurrencyPanel.qml:81-98.
    let chf = verdict("CHF", &[]);
    // What is typed for an unknown code does not count for a known one.
    assert_eq!(
        create_params("CHF", chf, "Franc", 8),
        Some(json!({ "code": "CHF", "minor_digits": 2, "name": "Swiss Franc" }))
    );
    assert_eq!(
        create_params("XAU", Verdict::Unknown, "  Gold ", 4),
        Some(json!({ "code": "XAU", "minor_digits": 4, "name": "Gold" }))
    );
    assert_eq!(
        create_params("XAU", Verdict::Unknown, "   ", 0),
        Some(json!({ "code": "XAU", "minor_digits": 0, "name": "XAU" }))
    );
    assert_eq!(create_params("EUR", Verdict::InTheBook, "", 2), None);
    assert_eq!(create_params("EU", Verdict::NotACode, "", 2), None);
    assert_eq!((add_label(false), add_label(true)), ("Add currency", "Saving…"));
    // The snackbar, from the core's answer (:92), or what was sent.
    let sent = json!({ "code": "CHF", "minor_digits": 2, "name": "Swiss Franc" });
    assert_eq!(added(&sent, &sent), "CHF added — Swiss Franc, 2 decimal places");
    let answer = json!({ "code": "XAU", "minor_digits": 4, "name": "Gold" });
    assert_eq!(added(&answer, &sent), "XAU added — Gold, 4 decimal places");
    assert_eq!(added(&json!({}), &sent), "CHF added — Swiss Franc, 2 decimal places");
    assert_eq!(removed("USD"), "USD removed");
    assert_eq!(delete_params("USD"), json!({ "code": "USD" }));
}

#[test]
fn a_currency_has_its_x_only_with_no_account_no_payment_and_not_for_display() {
    // CurrencyPanel.qml:243-247, :258-298.
    let usd = read(row("USD", 2, "US Dollar", 0, 0, false));
    assert!(removable(&usd));
    assert_eq!((chip_label(&usd), used_as(&usd)), ("USD 2dp".to_owned(), None));
    let gbp = read(row("GBP", 2, "Pound Sterling", 0, 0, true));
    assert!(!removable(&gbp));
    assert_eq!(used_as(&gbp).as_deref(), Some("display"));
    let eur = read(row("EUR", 2, "Euro", 2, 0, false));
    assert!(!removable(&eur));
    assert_eq!(used_as(&eur).as_deref(), Some("2 acct"));
    let paid = read(row("JPY", 0, "Yen", 0, 3, false));
    assert!(!removable(&paid));
    assert_eq!(chip_label(&paid), "JPY 0dp");
    assert_eq!(used_as(&paid).as_deref(), Some("0 acct"));
    // The display currency with accounts is said as the display one.
    let both = read(row("GBP", 2, "Pound Sterling", 5, 9, true));
    assert_eq!(used_as(&both).as_deref(), Some("display"));
}

// ---- the panel in a window ----

/// A stand-in core whose currencies are what `book` holds: it answers
/// `currency.list` with them, adds one at `currency.create` and removes one
/// at `currency.delete`, but refuses to remove the yen, as the core does
/// one with a rate in it. It writes down what it is asked.
fn stand_in(book: Rc<RefCell<Vec<Value>>>) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 8));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            LIST => Ok(Value::Array(book.borrow().clone())),
            CREATE => {
                let code = params["code"].as_str().unwrap().to_owned();
                let digits = params["minor_digits"].as_u64().unwrap() as u32;
                let name = params["name"].as_str().unwrap().to_owned();
                let mut book = book.borrow_mut();
                book.push(row(&code, digits, &name, 0, 0, false));
                book.sort_by(|a, b| a["code"].as_str().cmp(&b["code"].as_str()));
                Ok(json!({ "code": code, "minor_digits": digits, "name": name }))
            }
            DELETE if params["code"] == "JPY" => Err(json!({
                "code": "in_use",
                "message": "JPY is used by 1 record(s) and cannot be removed",
            })),
            DELETE => {
                book.borrow_mut().retain(|c| c["code"] != params["code"]);
                Ok(json!({ "deleted": params["code"] }))
            }
            "forecast.project" => Ok(nothing_coming(&params)),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

/// A new book's currencies, with two accounts in euros.
fn new_books() -> Vec<Value> {
    vec![
        row("EUR", 2, "Euro", 2, 0, false),
        row("GBP", 2, "Pound Sterling", 0, 0, true),
        row("JPY", 0, "Yen", 0, 0, false),
        row("USD", 2, "US Dollar", 0, 0, false),
    ]
}

struct Shown {
    o: Open,
    asked: Asked,
    book: Rc<RefCell<Vec<Value>>>,
}

impl Shown {
    /// The window over the stand-in, on the overview.
    fn new() -> Shown {
        let book = Rc::new(RefCell::new(new_books()));
        let given = book.clone();
        let (o, asked) = Open::over(HEIGHT, move || stand_in(given));
        Shown { o, asked, book }
    }

    fn c(&self) -> Currencies {
        self.o.state.currencies
    }

    /// The new account form's "+ currency…", as Sophie gets here.
    fn open(&mut self) {
        if !self.o.state.account.shown.get_untracked() {
            self.o.click_on("+ account");
        }
        self.o.click_on("+ currency…");
    }

    /// A click on the × of the chip `label`.
    fn remove(&mut self, label: &str) {
        let chip = self.o.text(label);
        let x = trailing_icon(chip, 1.0);
        self.o.click(RectI::new(x.x as i32 - 1, x.y as i32 - 1, 2, 2));
        self.o.sync();
    }
}

#[test]
fn it_opens_from_the_new_account_form_asks_the_book_and_gives_the_code_the_keys() {
    let mut s = Shown::new();
    s.o.click_on("+ account");
    s.o.type_in("Franc jar");
    let before = asked_for(&s.asked, LIST).len();
    s.open();
    let (state, c) = (s.o.state, s.c());
    assert_eq!(state.panel.get_untracked(), Panel::Currencies);
    assert_eq!(state.lit(), Destination::Overview);
    assert!(s.o.says("CURRENCIES"));
    // Asked as it opens (:60-73), exactly so.
    let lists = asked_for(&s.asked, LIST);
    assert_eq!(lists.len(), before + 1);
    assert_eq!(lists.last(), Some(&json!({})));
    assert!(crate::kit::focus::has_the_keys(c.inputs.code));
    assert!(s.o.says("three letters"));
    // The book's currencies, each with its scale; the ones that can go
    // with a ×, the others with what they are used as.
    for chip in ["EUR 2dp", "GBP 2dp", "JPY 0dp", "USD 2dp"] {
        assert!(s.o.says(chip), "{chip}");
    }
    assert!(s.o.says("display") && s.o.says("2 acct"));
    // What a chip's currency is used as, at the QML's size (:280).
    let used = s.o.text("2 acct");
    assert_eq!(s.o.sized(used), FONT_SIZE - 4.0);
    let scene = s.o.settled();
    let chip = s.o.text("USD 2dp");
    let run = runs(&scene)
        .into_iter()
        .find(|(_, x, y)| {
            *x >= chip.x as f32 - 1.0
                && *y >= chip.y as f32
                && *y <= (chip.y + chip.height) as f32
        })
        .unwrap()
        .0;
    assert!(spread(&run) < 0.05, "the code and scale in monospace");
    // Typed, left and opened again: cleared, and asked again.
    s.o.type_in("chf");
    assert_eq!(c.code.get_untracked(), "chf");
    s.o.click_on("Close");
    assert_eq!(state.panel.get_untracked(), Panel::Overview);
    // The new account form is as it was (shell.qml:927).
    assert!(state.account.shown.get_untracked());
    assert_eq!(state.account.name.get_untracked(), "Franc jar");
    s.open();
    assert_eq!(c.code.get_untracked(), "");
    assert_eq!(asked_for(&s.asked, LIST).len(), before + 2);
}

#[test]
fn a_known_code_says_its_name_and_scale_and_is_added_with_them() {
    let mut s = Shown::new();
    s.open();
    let c = s.c();
    s.o.type_in(" chf");
    let name = s.o.text("Swiss Franc");
    assert_eq!(s.o.drawn_in(name), token(OK_GREEN));
    let scale = s.o.text("2 decimal places (ISO 4217)");
    assert_eq!(s.o.drawn_in(scale), token(TEXT_FAINT));
    assert!(!s.o.says(DIGITS_LABEL), "no scale is asked for");
    let writes_before = s.o.state.core.revision.get_untracked();
    s.o.click_on("Add currency");
    assert_eq!(
        asked_for(&s.asked, CREATE),
        [json!({ "code": "CHF", "minor_digits": 2, "name": "Swiss Franc" })]
    );
    assert!(s.o.says("CHF added — Swiss Franc, 2 decimal places"));
    assert_eq!((c.code.get_untracked(), c.name.get_untracked()), (String::new(), String::new()));
    // The book was asked again, and the new one has its ×.
    assert!(s.o.state.core.revision.get_untracked() > writes_before);
    assert!(s.o.says("CHF 2dp"));
    assert_eq!(c.said.get_untracked(), None);
}

#[test]
fn an_unknown_code_asks_a_name_and_decimal_places_and_enter_in_its_name_adds_it() {
    let mut s = Shown::new();
    s.open();
    let c = s.c();
    s.o.type_in("xau");
    assert!(s.o.says("not a code I know — say how many decimal places"));
    assert!(s.o.says(DIGITS_LABEL));
    // Two decimal places chosen at first; 4 chosen.
    assert_eq!(c.digits.get_untracked(), 2);
    s.o.click_on("4");
    assert_eq!(c.digits.get_untracked(), 4);
    c.inputs.name.focus();
    s.o.sync();
    s.o.type_in("  Gold ");
    s.o.key(NamedKey::Enter, Default::default());
    assert_eq!(
        asked_for(&s.asked, CREATE),
        [json!({ "code": "XAU", "minor_digits": 4, "name": "Gold" })]
    );
    assert!(s.o.says("XAU added — Gold, 4 decimal places"));
    // The keys go back to the code, which is empty, as the name hides.
    assert!(crate::kit::focus::has_the_keys(c.inputs.code));
    assert!(!s.o.says(DIGITS_LABEL));
    // Enter in a code the table does not know adds nothing: the keys go to
    // its name, with the decimal places in view, still those chosen last.
    s.o.type_in("abc");
    s.o.key(NamedKey::Enter, Default::default());
    assert_eq!(asked_for(&s.asked, CREATE).len(), 1);
    assert!(crate::kit::focus::has_the_keys(c.inputs.name));
    assert!(s.o.says(DIGITS_LABEL));
    // With no name, the code is its name; Enter there adds it.
    s.o.key(NamedKey::Enter, Default::default());
    assert_eq!(
        asked_for(&s.asked, CREATE)[1],
        json!({ "code": "ABC", "minor_digits": 4, "name": "ABC" })
    );
}

#[test]
fn a_code_the_book_has_is_said_in_amber_and_add_sends_nothing() {
    let mut s = Shown::new();
    s.open();
    s.o.type_in("eur");
    let line = s.o.text("already in this book");
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    s.o.click_on("Add currency");
    s.o.key(NamedKey::Enter, Default::default());
    assert!(asked_for(&s.asked, CREATE).is_empty());
    // Nor anything short of a code.
    s.o.state.currencies.code.set("eu".into());
    s.o.sync();
    assert!(s.o.says("three letters"));
    s.o.click_on("Add currency");
    assert!(asked_for(&s.asked, CREATE).is_empty());
}

#[test]
fn a_x_removes_at_once_and_a_refusal_is_said_in_amber() {
    let mut s = Shown::new();
    s.open();
    s.remove("USD 2dp");
    assert_eq!(asked_for(&s.asked, DELETE), [json!({ "code": "USD" })]);
    assert!(s.o.says("USD removed"));
    assert!(!s.o.says("USD 2dp"));
    assert!(!s.book.borrow().iter().any(|c| c["code"] == "USD"));
    // The core refuses the yen: said on the panel's line in amber, and in
    // the header, as every refusal is; the chip stays.
    s.remove("JPY 0dp");
    assert_eq!(asked_for(&s.asked, DELETE)[1], json!({ "code": "JPY" }));
    let words = "JPY is used by 1 record(s) and cannot be removed";
    assert_eq!(s.c().said.get_untracked(), Some(Said::error(words)));
    let line = s.o.in_the_panel(words);
    assert!(line.y > s.o.text("CURRENCIES").y);
    assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
    assert!(s.o.says("JPY 0dp"));
    // A currency in use has no × at all: the pounds and the euros.
    let gbp = s.o.text("GBP 2dp");
    let display = s.o.text("display");
    let middle = |r: RectI| r.y + r.height / 2;
    assert!(display.x > gbp.x + gbp.width && (middle(display) - middle(gbp)).abs() <= 4);
    s.remove("EUR 2dp");
    assert_eq!(asked_for(&s.asked, DELETE).len(), 2, "the euros' chip has no ×");
}

// ---- over the fake core process ----

#[test]
fn two_quick_adds_make_one_write_and_a_core_that_stops_says_to_check() {
    let scratch = scratch("currencies-twice");
    let mut o = Open::over_the_fake(fake_program(&scratch), Panel::Currencies);
    let (state, c) = (o.state, o.state.currencies);
    heard_all(state);
    c.inputs.code.focus();
    o.sync();
    o.type_in("CHF");
    o.key(NamedKey::Enter, Default::default());
    assert!(c.saving.get_untracked());
    assert!(o.says("Saving…"));
    o.key(NamedKey::Enter, Default::default());
    let add = o.text("Saving…");
    o.click(add);
    heard_all(state);
    assert_eq!(scratch.methods(|m| m == CREATE).len(), 1);
    // The fake answers with nothing: what was sent is said.
    assert!(o.says("CHF added — Swiss Franc, 2 decimal places"));

    // A core that holds the write, and then ends.
    let scratch = crate::core::tests::scratch("currencies-stopped");
    let mut o = Open::over_the_fake(holding(&scratch, CREATE), Panel::Currencies);
    let (state, c) = (o.state, o.state.currencies);
    heard_all(state);
    c.inputs.code.focus();
    o.sync();
    o.type_in("CHF");
    o.key(NamedKey::Enter, Default::default());
    assert!(c.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !c.saving.get_untracked()
    });
    let stopped = Write::Change.stopped();
    assert_eq!(c.said.get_untracked(), Some(Said::error(stopped)));
    let line = o.text(stopped);
    assert_eq!(o.drawn_in(line), token(WARN_AMBER));
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, in this
/// test's own directory, on the overview.
struct Booked {
    o: Open,
    t: Throwaway,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let t = Throwaway::seeded(name);
        let o = Open::over_a_book(&t, HEIGHT, Panel::Overview);
        Booked { o, t }
    }

    fn call(&self, method: &str, params: Value) -> Value {
        self.t.call(method, params)
    }

    fn currency(&self, code: &str) -> Option<Value> {
        self.call(LIST, json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["code"] == code)
            .cloned()
    }
}

#[test]
fn over_a_book_a_currency_is_added_and_one_in_use_is_not_removed() {
    let mut b = Booked::new("currencies-book");
    b.o.click_on("+ account");
    b.o.click_on("+ currency…");
    // The seeded book's: pounds for display, euros in use, the rest free.
    assert!(b.o.says("GBP 2dp") && b.o.says("display"));
    assert!(b.o.says("EUR 2dp"));
    b.o.type_in("chf");
    b.o.click_on("Add currency");
    assert_eq!(
        b.currency("CHF"),
        Some(row("CHF", 2, "Swiss Franc", 0, 0, false))
    );
    assert!(b.o.says("CHF 2dp"));
    // An unknown code, at the scale chosen.
    b.o.state.currencies.inputs.code.focus();
    b.o.sync();
    b.o.type_in("XAU");
    b.o.click_on("8");
    b.o.click_on("Add currency");
    assert_eq!(b.currency("XAU").unwrap()["minor_digits"], json!(8));
    assert_eq!(b.currency("XAU").unwrap()["name"], json!("XAU"));
    // A rate for the francs, behind the window's back: the × still shows,
    // and the core refuses it, which the panel says.
    b.call(
        "fx.put_rate",
        json!({ "base": "GBP", "quote": "CHF", "as_of": "2026-12-01", "rate": "1.12" }),
    );
    let chip = b.o.text("CHF 2dp");
    let x = trailing_icon(chip, 1.0);
    b.o.click(RectI::new(x.x as i32 - 1, x.y as i32 - 1, 2, 2));
    b.o.sync();
    let said = b.o.state.currencies.said.get_untracked().unwrap();
    assert_eq!(said.text, "CHF is used by 1 record(s) and cannot be removed");
    assert!(b.currency("CHF").is_some());
    // The euros, in use, have no ×; asked anyway, the core refuses.
    remove(b.o.state, "EUR".into());
    b.o.sync();
    let said = b.o.state.currencies.said.get_untracked().unwrap();
    assert!(said.text.starts_with("EUR is used by "), "{}", said.text);
    assert!(b.currency("EUR").is_some());
    // The dollars are free: removed.
    b.o.snackbars_go();
    let chip = b.o.text("USD 2dp");
    let x = trailing_icon(chip, 1.0);
    b.o.click(RectI::new(x.x as i32 - 1, x.y as i32 - 1, 2, 2));
    b.o.sync();
    assert_eq!(b.currency("USD"), None);
    assert!(b.o.says("USD removed"));
    // The new account form offers the francs now.
    b.o.click_on("Close");
    assert!(b.o.says("CHF"));
}
