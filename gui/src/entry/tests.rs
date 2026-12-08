//! The payment form: what it makes of what is typed (`model`), and the form
//! itself in a window with no GPU, over a stand-in core that writes down
//! what it is asked, over the fake core process, and over a throwaway book
//! through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book, fake_program, holding};
use crate::frame::tests::Open;
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::date::NOT_A_DATE;
use crate::kit::money::{COMMA, POSITIVE, SWAP};
use crate::kit::pickers::PAUSE;
use crate::kit::route::{DIFFER, TWICE};
use crate::model::Scales;
use crate::model::reply;
use crate::model::tests::scales as scales_of;
use crate::shot::seed;
use crate::state::tests::{Asked, heard_all, nothing_coming};
use crate::state::{AppState, Destination, Panel};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::event::Modifiers;
use anti_webui::core::tree::{NodeKind, with_doc};
use minka_ipc::fake::until;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

/// The stand-in's open accounts: an id, a name, a kind and a currency.
const ACCOUNTS: [(i64, &str, &str, &str); 8] = [
    (1, "Current", "asset", "GBP"),
    (2, "Savings", "asset", "GBP"),
    (3, "Card", "liability", "GBP"),
    (4, "Groceries", "expense", "GBP"),
    (5, "Travel card", "asset", "EUR"),
    (6, "Yen", "asset", "JPY"),
    (7, "Yen savings", "asset", "JPY"),
    (8, "Yen shop", "expense", "JPY"),
];
const CURRENT: i64 = 1;
const SAVINGS: i64 = 2;
const CARD: i64 = 3;
const GROCERIES: i64 = 4;
const TRAVEL: i64 = 5;
const YEN: i64 = 6;
const YEN_SAVINGS: i64 = 7;
const YEN_SHOP: i64 = 8;

/// What `account.balances` answers for them.
fn balances_answer() -> Value {
    Value::Array(
        ACCOUNTS
            .iter()
            .map(|(id, name, kind, currency)| {
                json!({ "account_id": id, "name": name, "kind": kind, "currency": currency,
                        "balance_minor": 0 })
            })
            .collect(),
    )
}

/// What `currency.list` answers: pounds and euros of 2 places, yen of 0.
fn currencies_answer() -> Value {
    Value::Array(
        [("GBP", 2), ("EUR", 2), ("JPY", 0)]
            .iter()
            .map(|(code, digits)| {
                json!({ "code": code, "minor_digits": digits, "name": code, "accounts": 1,
                        "postings": 0, "is_display": false })
            })
            .collect(),
    )
}

/// The accounts as `check` takes them.
fn balances() -> Vec<Balance> {
    reply::balances(&balances_answer()).unwrap()
}

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("EUR", 2), ("JPY", 0)])
}

/// A payment from Current to Groceries, as of 5/12/2026, ready to record.
fn plain() -> Typed {
    Typed {
        date: "5/12/2026".into(),
        amount: "42.50".into(),
        description: "Weekly shop".into(),
        from: Some(CURRENT),
        to: Some(GROCERIES),
        stops: Vec::new(),
        arrives: String::new(),
        from_untaken: false,
        to_untaken: false,
    }
}

fn stop(key: u64, account: Option<i64>, date: &str, amount: &str) -> Stop {
    Stop {
        key,
        account,
        date: date.into(),
        amount: amount.into(),
        untaken: false,
    }
}

fn checked(typed: &Typed) -> Checked {
    check(typed, &balances(), &scales())
}

fn complete(typed: &Typed) -> bool {
    checked(typed).complete
}

#[test]
fn record_may_be_pressed_only_when_every_part_is_there_case_by_case() {
    // EntryForm.qml:257-261, one part at a time.
    assert!(complete(&plain()));
    let with = |change: &dyn Fn(&mut Typed)| {
        let mut typed = plain();
        change(&mut typed);
        typed
    };
    let off: Vec<(&str, Typed)> = vec![
        ("no amount", with(&|t| t.amount = String::new())),
        ("spaces for an amount", with(&|t| t.amount = "  ".into())),
        ("zero", with(&|t| t.amount = "0".into())),
        ("below zero", with(&|t| t.amount = "-5".into())),
        ("a comma", with(&|t| t.amount = "1,5".into())),
        ("too many places", with(&|t| t.amount = "1.005".into())),
        ("no date", with(&|t| t.date = String::new())),
        ("no such day", with(&|t| t.date = "31/2/2026".into())),
        ("a date half typed", with(&|t| t.date = "5/12/20".into())),
        ("no description", with(&|t| t.description = String::new())),
        // Where the QML's `descField.text.length > 0` took it.
        (
            "a description of spaces",
            with(&|t| t.description = "   ".into()),
        ),
        (
            "a description of a space",
            with(&|t| t.description = " ".into()),
        ),
        ("no from", with(&|t| t.from = None)),
        ("no to", with(&|t| t.to = None)),
        // A picker's field that holds a search no row was taken for.
        ("from searched in", with(&|t| t.from_untaken = true)),
        ("to searched in", with(&|t| t.to_untaken = true)),
        ("from is to", with(&|t| t.to = Some(CURRENT))),
        ("an account not open", with(&|t| t.from = Some(99))),
        // Two currencies, and nothing that arrives.
        ("nothing arrives", with(&|t| t.to = Some(TRAVEL))),
        (
            "zero arrives",
            with(&|t| {
                t.to = Some(TRAVEL);
                t.arrives = "0".into();
            }),
        ),
        (
            "below zero arrives",
            with(&|t| {
                t.to = Some(TRAVEL);
                t.arrives = "-1".into();
            }),
        ),
    ];
    for (case, typed) in off {
        assert!(!complete(&typed), "{case}");
        assert_eq!(checked(&typed).request, None, "{case}");
    }
    let on: Vec<(&str, Typed)> = vec![
        (
            "a date as the core writes one",
            with(&|t| t.date = "2026-12-05".into()),
        ),
        // Saved as it is typed, spaces and all, once there is more.
        (
            "a description with spaces around it",
            with(&|t| t.description = " Weekly shop ".into()),
        ),
        ("thousands", with(&|t| t.amount = "1,234.50".into())),
        (
            "what arrives",
            with(&|t| {
                t.to = Some(TRAVEL);
                t.arrives = "117.12".into();
            }),
        ),
    ];
    for (case, typed) in on {
        assert!(complete(&typed), "{case}");
    }
}

#[test]
fn a_chain_may_be_recorded_once_each_stop_is_chosen_moves_and_reads() {
    let chain = |stops: Vec<Stop>| Typed { stops, ..plain() };
    let one = |account: Option<i64>, date: &str, amount: &str| {
        chain(vec![stop(0, account, date, amount)])
    };
    // Blank is the leg above's.
    assert!(complete(&one(Some(SAVINGS), "", "")));
    assert!(complete(&one(Some(SAVINGS), "6/12/2026", "40")));
    assert!(complete(&one(Some(SAVINGS), "2026-12-06", "40")));
    assert!(complete(&one(Some(SAVINGS), "  ", "  ")));
    // A round trip: from and to may be one account in a chain.
    let round = Typed {
        to: Some(CURRENT),
        ..one(Some(SAVINGS), "", "")
    };
    assert!(complete(&round));
    assert_eq!(
        checked(&round).round_trip.as_deref(),
        Some("a round trip: leaves and comes back to Current")
    );
    for (case, typed) in [
        ("a stop not chosen", one(None, "", "")),
        (
            "a stop's via searched in",
            chain(vec![Stop {
                untaken: true,
                ..stop(0, Some(SAVINGS), "", "")
            }]),
        ),
        ("the account it leaves", one(Some(CURRENT), "", "")),
        ("the account it goes to", one(Some(GROCERIES), "", "")),
        ("another currency", one(Some(TRAVEL), "", "")),
        (
            "a stop's date that is no date",
            one(Some(SAVINGS), "32/12/2026", ""),
        ),
        ("a stop's zero", one(Some(SAVINGS), "", "0")),
        ("a stop's amount below zero", one(Some(SAVINGS), "", "-3")),
        ("a stop's comma", one(Some(SAVINGS), "", "1,5")),
        (
            "two stops of one account in a row",
            chain(vec![
                stop(0, Some(SAVINGS), "", ""),
                stop(1, Some(SAVINGS), "", ""),
            ]),
        ),
    ] {
        assert!(!complete(&typed), "{case}");
    }
    // Two currencies with a stop is no conversion: the chain is refused
    // for it, and nothing is asked of what arrives.
    let across = Typed {
        to: Some(TRAVEL),
        ..one(Some(SAVINGS), "", "")
    };
    assert!(!checked(&across).cross);
    assert!(!complete(&across));
}

#[test]
fn the_form_says_one_of_its_four_hints_and_nothing_of_what_is_missing() {
    let hint = |typed: Typed| checked(&typed).hint;
    let chain = |stops: Vec<Stop>| Typed { stops, ..plain() };
    // EntryForm.qml:556-588.
    assert_eq!(
        hint(Typed {
            to: Some(CURRENT),
            ..plain()
        }),
        Some(DIFFER)
    );
    assert_eq!(
        hint(chain(vec![stop(0, Some(CURRENT), "", "")])),
        Some(TWICE)
    );
    assert_eq!(
        hint(chain(vec![stop(0, Some(TRAVEL), "", "")])),
        Some(ONE_CURRENCY)
    );
    assert_eq!(
        hint(chain(vec![stop(0, Some(SAVINGS), "6/12", "")])),
        Some(STOP_DATE)
    );
    assert_eq!(STOP_DATE, "a stop's date needs d/M/yyyy");
    // Nothing is said of a description, a date, an amount or an account
    // that is missing: Record only stays off.
    for typed in [
        Typed {
            description: String::new(),
            ..plain()
        },
        Typed {
            date: String::new(),
            ..plain()
        },
        Typed {
            amount: String::new(),
            ..plain()
        },
        Typed {
            to: None,
            ..plain()
        },
        Typed::default(),
        // A stop not chosen yet says nothing either.
        chain(vec![stop(0, None, "", "")]),
    ] {
        assert!(!complete(&typed));
        assert_eq!(hint(typed), None);
    }
    // FROM and TO the same, with no stop, with nothing else typed.
    assert_eq!(
        hint(Typed {
            from: Some(SAVINGS),
            to: Some(SAVINGS),
            ..Typed::default()
        }),
        Some(DIFFER)
    );
}

#[test]
fn each_kind_of_payment_sends_what_the_qml_sent() {
    // txn.create with two postings (EntryForm.qml:314-323).
    assert_eq!(
        checked(&plain()).request,
        Some(Request {
            method: "txn.create",
            params: json!({
                "occurred_on": "2026-12-05",
                "description": "Weekly shop",
                "postings": [
                    { "account_id": CURRENT, "amount_minor": -4250 },
                    { "account_id": GROCERIES, "amount_minor": 4250 },
                ],
            }),
            payments: 1,
        })
    );
    // txn.create_chain, each hop the leg above's date and amount where its
    // stop leaves them blank (EntryForm.qml:151-169, :289-298).
    let chain = Typed {
        amount: "120".into(),
        stops: vec![
            stop(0, Some(SAVINGS), "", ""),
            stop(1, Some(CARD), "8/12/2026", "119.50"),
        ],
        ..plain()
    };
    let checked_chain = checked(&chain);
    assert_eq!(
        checked_chain.request,
        Some(Request {
            method: "txn.create_chain",
            params: json!({
                "description": "Weekly shop",
                "from_account": CURRENT,
                "hops": [
                    { "to_account": SAVINGS, "occurred_on": "2026-12-05", "amount_minor": 12000 },
                    { "to_account": CARD, "occurred_on": "2026-12-05", "amount_minor": 12000 },
                    { "to_account": GROCERIES, "occurred_on": "2026-12-08", "amount_minor": 11950 },
                ],
            }),
            payments: 3,
        })
    );
    assert_eq!(
        checked_chain.route_text,
        "Current → Savings → Card → Groceries"
    );
    // A stop's date and amount carry on to the legs after it.
    let carried = Typed {
        stops: vec![
            stop(0, Some(SAVINGS), "6/12/2026", "40"),
            stop(1, Some(CARD), "", ""),
        ],
        ..plain()
    };
    let hops = checked(&carried).request.unwrap().params["hops"].clone();
    assert_eq!(
        hops,
        json!([
            { "to_account": SAVINGS, "occurred_on": "2026-12-05", "amount_minor": 4250 },
            { "to_account": CARD, "occurred_on": "2026-12-06", "amount_minor": 4000 },
            { "to_account": GROCERIES, "occurred_on": "2026-12-06", "amount_minor": 4000 },
        ])
    );
    // txn.convert with the two amounts typed (EntryForm.qml:300-312).
    let across = Typed {
        amount: "100".into(),
        to: Some(TRAVEL),
        arrives: "117.12".into(),
        ..plain()
    };
    let checked_across = checked(&across);
    assert!(checked_across.cross);
    assert_eq!(
        checked_across.request,
        Some(Request {
            method: "txn.convert",
            params: json!({
                "occurred_on": "2026-12-05",
                "description": "Weekly shop",
                "from_account": CURRENT,
                "from_minor": 10000,
                "to_account": TRAVEL,
                "to_minor": 11712,
            }),
            payments: 1,
        })
    );
    assert_eq!(
        checked_across.implied_rate.as_deref(),
        Some("1 GBP = 1.1712 EUR")
    );
}

#[test]
fn an_amount_typed_is_read_again_at_the_scale_of_the_account_chosen_since() {
    // 100 typed against pounds, then FROM and TO in yen: 100 yen, never
    // 10000 (the QML's headline amount kept the scale it was read at).
    let pounds = Typed {
        amount: "100".into(),
        ..plain()
    };
    let minor = |typed: &Typed| checked(typed).request.unwrap().params["postings"][1].clone();
    assert_eq!(minor(&pounds)["amount_minor"], 10000);
    let yen = Typed {
        from: Some(YEN),
        to: Some(YEN_SHOP),
        ..pounds.clone()
    };
    assert_eq!(minor(&yen)["amount_minor"], 100);
    assert_eq!(checked(&yen).amount, Amount::Ready(100));
    // "1.5" reads in pounds and is refused in yen.
    let half = Typed {
        amount: "1.5".into(),
        ..yen.clone()
    };
    assert!(checked(&half).amount.refusal().is_some());
    // What arrives, at TO's scale: euros, then yen.
    let euros = Typed {
        amount: "100".into(),
        to: Some(TRAVEL),
        arrives: "100".into(),
        ..plain()
    };
    assert_eq!(checked(&euros).request.unwrap().params["to_minor"], 10000);
    let into_yen = Typed {
        to: Some(YEN),
        ..euros
    };
    assert_eq!(checked(&into_yen).request.unwrap().params["to_minor"], 100);
    assert_eq!(
        checked(&into_yen).implied_rate.as_deref(),
        Some("1 GBP = 1.0000 JPY")
    );
    // A stop's, at FROM's.
    let through = Typed {
        amount: "200".into(),
        stops: vec![stop(0, Some(SAVINGS), "", "100")],
        ..plain()
    };
    let hops = |typed: &Typed| checked(typed).request.unwrap().params["hops"].clone();
    assert_eq!(hops(&through)[1]["amount_minor"], 10000);
    let through_yen = Typed {
        from: Some(YEN),
        to: Some(YEN_SHOP),
        stops: vec![stop(0, Some(YEN_SAVINGS), "", "100")],
        ..through
    };
    assert_eq!(hops(&through_yen)[1]["amount_minor"], 100);
    assert_eq!(hops(&through_yen)[0]["amount_minor"], 200);
}

#[test]
fn nothing_is_recorded_at_a_scale_currency_list_has_not_said() {
    // Before currency.list has answered, every currency is read at 2
    // places: "1000" typed for yen would go to the book as 100000. Record
    // stays off, and nothing is said of it.
    let yen = Typed {
        amount: "1000".into(),
        from: Some(YEN),
        to: Some(YEN_SHOP),
        ..plain()
    };
    let untold = check(&yen, &balances(), &Scales::default());
    assert_eq!(untold.amount, Amount::Ready(100_000));
    assert!(!untold.complete);
    assert_eq!((untold.request, untold.hint), (None, None));
    // Told of yen alone: a payment in yen is 1000 yen, and one in pounds
    // waits.
    let only_yen = scales_of(&[("JPY", 0)]);
    let told = check(&yen, &balances(), &only_yen).request.unwrap();
    assert_eq!(told.params["postings"][1]["amount_minor"], 1000);
    assert!(!check(&plain(), &balances(), &only_yen).complete);
    // A conversion waits for TO's scale too.
    let into_euros = Typed {
        to: Some(TRAVEL),
        arrives: "6".into(),
        ..yen
    };
    assert!(!check(&into_euros, &balances(), &only_yen).complete);
    assert!(check(&into_euros, &balances(), &scales()).complete);
}

#[test]
fn what_the_form_says_is_the_qmls() {
    assert_eq!(labelled("amount", Some("GBP")), "amount (GBP)");
    assert_eq!(labelled("amount", None), "amount");
    assert_eq!(record_label(false, 0), "Record");
    assert_eq!(record_label(false, 2), "Record 3 payments");
    assert_eq!(record_label(true, 2), "Recording…");
    assert_eq!(
        payments_line(1),
        "2 payments, one for each leg, sharing the description — a blank date or amount on a \
         stop reuses the one above"
    );
    assert_eq!(recorded("Weekly shop", 1), "Weekly shop: recorded");
    assert_eq!(
        recorded("Card top-up", 3),
        "Card top-up: 3 payments recorded"
    );
    assert_eq!(PAYMENT_TITLE, Panel::Entry.title());
    // An account not chosen is "…" in the route.
    let typed = Typed {
        stops: vec![stop(0, None, "", "")],
        ..plain()
    };
    assert_eq!(checked(&typed).route_text, "Current → … → Groceries");
    // The rate, to four places, of the two amounts at their scales.
    let rate_of = |amount: &str, to: i64, arrives: &str| {
        checked(&Typed {
            amount: amount.into(),
            to: Some(to),
            arrives: arrives.into(),
            ..plain()
        })
        .implied_rate
    };
    assert_eq!(
        rate_of("100", YEN, "18950").as_deref(),
        Some("1 GBP = 189.5000 JPY")
    );
    assert_eq!(
        rate_of("3", TRAVEL, "1").as_deref(),
        Some("1 GBP = 0.3333 EUR")
    );
    assert_eq!(rate_of("3", TRAVEL, ""), None);
    assert_eq!(rate_of("", TRAVEL, "1"), None);
    // Exactly half way, as toFixed(4) writes it: up, never to the even one.
    for (amount, arrives, rate) in [
        ("32", "33", "1.0313"),
        ("32", "5", "0.1563"),
        ("32", "35", "1.0938"),
    ] {
        assert_eq!(
            rate_of(amount, TRAVEL, arrives),
            Some(format!("1 GBP = {rate} EUR")),
            "{arrives} for {amount}"
        );
    }
}

// ---- the form in a window ----

/// A stand-in core answering as a book of [`ACCOUNTS`] would, which writes
/// down what it is asked and records every payment, or refuses each while
/// `refusing` says so.
fn stand_in(refusing: Rc<Cell<bool>>) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    let asked = Asked::default();
    let kept = asked.clone();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            "account.balances" => Ok(balances_answer()),
            "currency.list" => Ok(currencies_answer()),
            "forecast.project" => Ok(nothing_coming(&params)),
            "txn.descriptions" => Ok(json!([
                { "description": "Weekly shop", "count": 3, "last_on": "2026-12-01" },
            ])),
            "txn.create" | "txn.create_chain" | "txn.convert" if refusing.get() => Err(json!({
                "code": "chain",
                "message": "hop 2 is dated 2026-12-01 but the hop before it is dated 2026-12-05: \
                            a chain runs forward in time",
            })),
            "txn.create" | "txn.create_chain" | "txn.convert" => Ok(json!({ "id": 7 })),
            _ => Ok(json!([])),
        }
    }));
    state.follow_book();
    (state, asked)
}

const NONE: Modifiers = Modifiers {
    shift: false,
    ctrl: false,
    alt: false,
    logo: false,
};
const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..NONE
};

/// The window over the stand-in, showing `panel`.
struct Form {
    o: Open,
    asked: Asked,
    refusing: Rc<Cell<bool>>,
}

impl Form {
    fn new(panel: Panel) -> Form {
        let refusing = Rc::new(Cell::new(false));
        let refuses = refusing.clone();
        let (o, asked) = Open::over(HEIGHT, move || {
            let (state, asked) = stand_in(refuses);
            state.open(panel);
            (state, asked)
        });
        Form { o, asked, refusing }
    }

    fn p(&self) -> Payment {
        self.o.state.payment
    }

    fn sync(&mut self) {
        self.o.sync();
    }

    fn key(&mut self, named: NamedKey, modifiers: Modifiers) {
        self.o.key(named, modifiers);
    }

    fn press(&mut self, named: NamedKey) {
        self.key(named, NONE);
    }

    fn ctrl_enter(&mut self) {
        self.key(NamedKey::Enter, CTRL);
    }

    fn type_in(&mut self, text: &str) {
        self.o.type_in(text);
    }

    /// Gives the keys to `input`, as a click on it would.
    fn focus(&mut self, input: NodeRef) {
        input.focus();
        self.sync();
    }

    fn has_the_keys(&mut self, input: NodeRef) -> bool {
        self.sync();
        has_the_keys(input)
    }

    /// The writes the stand-in was asked for.
    fn writes(&self) -> Vec<(String, Value)> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| method.starts_with("txn.create") || method == "txn.convert")
            .cloned()
            .collect()
    }

    /// Fills the form in by hand, as `typed` has it.
    fn fill(&mut self, typed: &Typed) {
        let p = self.p();
        p.date.set(typed.date.clone());
        p.amount.set(typed.amount.clone());
        p.description.set(typed.description.clone());
        p.from.set(typed.from);
        p.to.set(typed.to);
        for stop in &typed.stops {
            p.add_stop(stop.account, &stop.date, &stop.amount);
        }
        p.arrives.set(typed.arrives.clone());
        self.sync();
        // The amount's field is built again when FROM's currency changes,
        // which only a choice in FROM does when she types: the keys go back
        // to it, where the form put them as it opened.
        self.focus(p.inputs.amount);
    }

    /// Clicks the text that says exactly `label`.
    fn click(&mut self, label: &str) {
        self.o.click_on(label);
    }

    /// The form as it is when nothing was typed in it, as of `today`.
    fn is_empty_as_of(&self, today: &str) -> bool {
        let p = self.p();
        let typed = untrack(|| p.typed());
        typed
            == Typed {
                date: today.into(),
                ..Typed::default()
            }
            && p.follows_today()
            && p.said.get_untracked().is_none()
    }
}

/// What the input `input` shows.
fn typed_in(input: NodeRef) -> String {
    let id = untrack(|| input.get());
    with_doc(|d| {
        id.and_then(|id| d.get(id))
            .and_then(|node| node.edit())
            .map(|edit| edit.text.clone())
            .expect("an input")
    })
}

#[test]
fn filled_in_by_the_keys_alone_record_sends_two_postings() {
    let mut f = Form::new(Panel::Overview);
    let p = f.p();
    f.o.state.show(Destination::Entry);
    // The cursor is in the amount, and the date is today's.
    assert!(f.has_the_keys(p.inputs.amount));
    assert_eq!(p.date.get_untracked(), "5/12/2026");
    f.type_in("42.50");
    f.press(NamedKey::Tab);
    assert!(f.has_the_keys(p.inputs.description));
    f.type_in("Weekly shop");
    f.press(NamedKey::Tab);
    assert!(f.has_the_keys(p.inputs.from));
    f.type_in("cur");
    f.press(NamedKey::Enter);
    assert_eq!(p.from.get_untracked(), Some(CURRENT));
    f.press(NamedKey::Tab);
    assert!(f.has_the_keys(p.inputs.to));
    f.type_in("groc");
    f.press(NamedKey::Enter);
    assert_eq!(p.to.get_untracked(), Some(GROCERIES));
    assert!(f.writes().is_empty());
    f.ctrl_enter();
    assert_eq!(
        f.writes(),
        [(
            "txn.create".to_owned(),
            json!({
                "occurred_on": "2026-12-05",
                "description": "Weekly shop",
                "postings": [
                    { "account_id": CURRENT, "amount_minor": -4250 },
                    { "account_id": GROCERIES, "amount_minor": 4250 },
                ],
            })
        )]
    );
    // Back on the overview, with a snackbar, and the form empty for next
    // time, with today's date.
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Overview);
    assert!(f.o.says("Weekly shop: recorded"));
    assert!(f.is_empty_as_of("5/12/2026"));
    // The keys are the window's, not a hidden field's.
    assert!(f.has_the_keys(f.o.state.keys));
    // And opened again, it is empty, with the cursor in the amount.
    f.o.state.show(Destination::Entry);
    assert!(f.has_the_keys(p.inputs.amount));
    assert!(f.o.says("RECORD A PAYMENT"));
}

#[test]
fn filled_in_by_the_keys_a_chain_and_a_conversion_send_what_the_qml_sent() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.type_in("120");
    f.press(NamedKey::Tab);
    f.type_in("Card top-up");
    f.press(NamedKey::Tab);
    f.type_in("cur");
    f.press(NamedKey::Enter);
    f.press(NamedKey::Tab);
    f.type_in("groc");
    f.press(NamedKey::Enter);
    // Two stops, by "+ stop", then their fields by Tab from TO: a stop's
    // account, its date and the date's calendar button, its amount and
    // its "remove".
    f.click("+ stop");
    f.click("+ stop");
    assert!(f.o.says("RECORD A CHAIN"));
    assert!(f.o.says("Record 3 payments"));
    f.focus(p.inputs.to);
    f.press(NamedKey::Tab);
    f.type_in("sav");
    f.press(NamedKey::Enter);
    for _ in 0..5 {
        f.press(NamedKey::Tab);
    }
    f.type_in("card");
    f.press(NamedKey::Enter);
    f.press(NamedKey::Tab);
    f.type_in("8/12/2026");
    f.press(NamedKey::Tab);
    f.press(NamedKey::Tab);
    f.type_in("119.50");
    let stops = p.stops.get_untracked();
    assert_eq!(
        stops
            .iter()
            .map(|stop| (stop.account, stop.date.as_str(), stop.amount.as_str()))
            .collect::<Vec<_>>(),
        [(Some(SAVINGS), "", ""), (Some(CARD), "8/12/2026", "119.50")]
    );
    assert!(f.o.says("Current → Savings → Card → Groceries"));
    f.ctrl_enter();
    assert_eq!(
        f.writes(),
        [(
            "txn.create_chain".to_owned(),
            json!({
                "description": "Card top-up",
                "from_account": CURRENT,
                "hops": [
                    { "to_account": SAVINGS, "occurred_on": "2026-12-05", "amount_minor": 12000 },
                    { "to_account": CARD, "occurred_on": "2026-12-05", "amount_minor": 12000 },
                    { "to_account": GROCERIES, "occurred_on": "2026-12-08", "amount_minor": 11950 },
                ],
            })
        )]
    );
    assert!(f.o.says("Card top-up: 3 payments recorded"));

    // A conversion: pounds that arrive as euros.
    f.o.state.show(Destination::Entry);
    assert!(f.has_the_keys(p.inputs.amount));
    f.type_in("100");
    f.press(NamedKey::Tab);
    f.type_in("To the travel card");
    f.press(NamedKey::Tab);
    f.type_in("cur");
    f.press(NamedKey::Enter);
    f.press(NamedKey::Tab);
    f.type_in("trav");
    f.press(NamedKey::Enter);
    assert!(f.o.says("arrives as (EUR)"));
    assert!(f.o.says(ENTER_ARRIVED));
    assert!(f.o.says(TWO_AMOUNTS));
    f.focus(p.inputs.arrives);
    f.type_in("117.12");
    assert!(f.o.says("1 GBP = 1.1712 EUR"));
    // No button fetches a rate.
    assert!(!f.o.says("use today's rate"));
    f.ctrl_enter();
    assert_eq!(
        f.writes()[1],
        (
            "txn.convert".to_owned(),
            json!({
                "occurred_on": "2026-12-05",
                "description": "To the travel card",
                "from_account": CURRENT,
                "from_minor": 10000,
                "to_account": TRAVEL,
                "to_minor": 11712,
            })
        )
    );
}

#[test]
fn tab_walks_from_the_amount_on_and_shift_tab_goes_back_to_the_date() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    assert!(f.has_the_keys(p.inputs.amount));
    f.key(NamedKey::Tab, SHIFT);
    assert!(f.has_the_keys(p.inputs.date), "past the calendar's button");
    f.press(NamedKey::Tab);
    assert!(f.has_the_keys(p.inputs.amount));
    for next in [p.inputs.description, p.inputs.from, p.inputs.to] {
        f.press(NamedKey::Tab);
        assert!(f.has_the_keys(next));
    }
    // Shift+Tab back from TO goes the way it came.
    f.key(NamedKey::Tab, SHIFT);
    assert!(f.has_the_keys(p.inputs.from));
}

#[test]
fn the_cursor_is_in_the_amount_when_the_tab_opens_unless_a_field_of_the_form_has_it() {
    let mut f = Form::new(Panel::Overview);
    let p = f.p();
    assert!(!f.has_the_keys(p.inputs.amount));
    // By the tabs, as she would.
    f.click("+ payment");
    assert!(f.has_the_keys(p.inputs.amount));
    f.focus(p.inputs.description);
    f.click("overview");
    f.click("+ payment");
    assert!(f.has_the_keys(p.inputs.amount), "the tab took the keys");
    // Shown again while the description still has them: they stay there.
    f.focus(p.inputs.description);
    f.o.state.show(Destination::Overview);
    f.sync();
    f.o.state.show(Destination::Entry);
    assert!(f.has_the_keys(p.inputs.description));
}

#[test]
fn a_half_typed_payment_is_there_again_after_another_tab() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.type_in("12.30");
    f.press(NamedKey::Tab);
    f.type_in("Bakery");
    f.press(NamedKey::Tab);
    f.type_in("cur");
    f.press(NamedKey::Enter);
    f.click("+ stop");
    for tab in ["graph", "overview", "import"] {
        f.click(tab);
        f.click("+ payment");
    }
    assert_eq!(p.amount.get_untracked(), "12.30");
    assert_eq!(p.description.get_untracked(), "Bakery");
    assert_eq!(p.from.get_untracked(), Some(CURRENT));
    assert_eq!(p.stops.get_untracked().len(), 1);
    assert_eq!(typed_in(p.inputs.amount), "12.30");
    assert_eq!(typed_in(p.inputs.description), "Bakery");
    assert!(f.o.says("RECORD A CHAIN"));
    assert!(f.writes().is_empty());
}

#[test]
fn ctrl_enter_records_once_complete_and_does_nothing_else() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    // Not complete: nothing is sent, and no field does what Enter does. The
    // amount's words wait for an Enter of the amount's own.
    f.fill(&Typed {
        amount: "1,5".into(),
        ..plain()
    });
    f.focus(p.inputs.amount);
    p.amount.set(String::new());
    f.type_in("1,5");
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    assert!(!f.o.says(COMMA), "Ctrl+Enter entered the amount");
    f.press(NamedKey::Enter);
    assert!(f.o.says(COMMA), "a plain Enter enters it");
    // In the date: an ISO date stays as typed, where Enter writes it as the
    // window does.
    f.focus(p.inputs.date);
    p.date.set(String::new());
    f.type_in("2026-12-05");
    f.ctrl_enter();
    assert_eq!(p.date.get_untracked(), "2026-12-05");
    f.press(NamedKey::Enter);
    assert_eq!(p.date.get_untracked(), "5/12/2026");
    assert!(f.writes().is_empty());
    // Complete, from TO with its list open and the arrows on another
    // account, nothing typed: the payment is recorded to Groceries, and the
    // row lit is not taken.
    f.focus(p.inputs.amount);
    p.amount.set("42.50".into());
    f.focus(p.inputs.to);
    f.press(NamedKey::ArrowDown);
    f.ctrl_enter();
    let writes = f.writes();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].1["postings"][1]["account_id"], GROCERIES);
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Overview);
    // From the description with a suggestion reached by the arrows: what is
    // typed is recorded.
    f.o.state.show(Destination::Entry);
    f.fill(&Typed {
        description: String::new(),
        ..plain()
    });
    f.focus(p.inputs.description);
    f.type_in("Wee");
    f.o.ui
        .tick(Instant::now() + PAUSE + Duration::from_millis(20));
    f.sync();
    f.press(NamedKey::ArrowDown);
    f.ctrl_enter();
    let writes = f.writes();
    assert_eq!(writes.len(), 2);
    assert_eq!(writes[1].1["description"], "Wee");
    // And pressed again, on the overview, nothing more.
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 2);
}

/// Whether what has the keys is the button that says `label`.
fn keys_on(label: &str) -> bool {
    with_doc(|d| {
        let Some(focused) = d.state.focused else {
            return false;
        };
        d.nodes.iter().any(|(id, node)| {
            node.visible
                && matches!(&node.kind, NodeKind::Text(text) if text.text == label)
                && d.is_ancestor(focused, id)
        })
    })
}

#[test]
fn ctrl_enter_on_a_button_of_the_form_records_and_presses_no_button() {
    // The toolkit's own Enter presses the button that has the keys, held
    // with Ctrl or not, once every handler has heard it: the form's
    // Ctrl+Enter keeps it from that.
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    // Not complete: on "+ stop", and on Clear, nothing is done.
    f.fill(&Typed {
        description: String::new(),
        ..plain()
    });
    f.focus(p.inputs.to);
    f.press(NamedKey::Tab);
    assert!(keys_on("+ stop"));
    f.ctrl_enter();
    assert!(p.stops.get_untracked().is_empty(), "\"+ stop\" was pressed");
    f.press(NamedKey::Tab);
    assert!(keys_on("Clear"), "past Record, which is off");
    f.ctrl_enter();
    assert_eq!(p.amount.get_untracked(), "42.50", "Clear was pressed");
    assert!(f.writes().is_empty());
    // Complete, on "+ stop": the payment is recorded, as it is, and no
    // stop is added to the form emptied.
    f.fill(&plain());
    f.focus(p.inputs.to);
    f.press(NamedKey::Tab);
    assert!(keys_on("+ stop"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.writes()[0].0, "txn.create");
    assert!(p.stops.get_untracked().is_empty(), "\"+ stop\" was pressed");
}

/// Whether the button that says `label` is off.
fn is_off(label: &str) -> bool {
    with_doc(|d| {
        let found: Vec<bool> = d
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.visible && matches!(&node.kind, NodeKind::Text(text) if text.text == label)
            })
            .map(|(id, _)| {
                d.ancestors(id)
                    .into_iter()
                    .any(|a| d.get(a).is_some_and(|n| n.is_disabled()))
            })
            .collect();
        assert_eq!(found.len(), 1, "{label:?} shows {} times", found.len());
        found[0]
    })
}

/// The account of the payment's `leg`, 0 for FROM's posting and 1 for
/// TO's, of the write `at`.
fn posted_to(f: &Form, at: usize, leg: usize) -> Value {
    f.writes()[at].1["postings"][leg]["account_id"].clone()
}

#[test]
fn record_waits_while_to_holds_a_search_no_row_was_taken_for() {
    // Sophie's pick, 7/12/2026: what is recorded is what the fields show.
    // TO is Groceries, and "sav" is typed in it: its list is open with
    // Savings lit, and TO counts as not chosen.
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.fill(&plain());
    assert!(!is_off("Record"));
    f.focus(p.inputs.to);
    f.type_in("sav");
    assert!(p.to_untaken.get_untracked());
    assert!(is_off("Record"));
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Entry);
    assert_eq!(typed_in(p.inputs.to), "sav");
    // Enter takes Savings: Record is on, and Ctrl+Enter records to it.
    f.press(NamedKey::Enter);
    assert_eq!(p.to.get_untracked(), Some(SAVINGS));
    assert!(!p.to_untaken.get_untracked());
    assert!(!is_off("Record"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(posted_to(&f, 0, 1), SAVINGS);

    // Escape closes the list and puts Groceries back: recorded to it.
    f.o.state.show(Destination::Entry);
    f.fill(&plain());
    f.focus(p.inputs.to);
    f.type_in("sav");
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    f.press(NamedKey::Escape);
    assert_eq!(typed_in(p.inputs.to), "Groceries");
    assert!(f.has_the_keys(p.inputs.to));
    assert!(!is_off("Record"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 2);
    assert_eq!(posted_to(&f, 1, 1), GROCERIES);

    // What is typed is the account's name, as the picker writes it: TO is
    // that account. Not in another case.
    f.o.state.show(Destination::Entry);
    f.fill(&plain());
    f.focus(p.inputs.to);
    f.type_in("groceries");
    assert!(is_off("Record"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 2);
    for _ in 0.."groceries".len() {
        f.press(NamedKey::Backspace);
    }
    f.type_in("Groceries");
    assert!(!p.to_untaken.get_untracked());
    assert!(!is_off("Record"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 3);
    assert_eq!(posted_to(&f, 2, 1), GROCERIES);
}

#[test]
fn record_waits_while_from_or_a_stops_via_holds_a_search_no_row_was_taken_for() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    // FROM is Current; "sav" typed in it.
    f.fill(&plain());
    f.focus(p.inputs.from);
    f.type_in("sav");
    assert!(p.from_untaken.get_untracked());
    assert!(is_off("Record"));
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    f.press(NamedKey::Enter);
    assert_eq!(p.from.get_untracked(), Some(SAVINGS));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(posted_to(&f, 0, 0), SAVINGS);
    // A stop through Savings, and "car" typed in its "via", the first
    // field after TO.
    f.o.state.show(Destination::Entry);
    f.fill(&Typed {
        stops: vec![stop(0, Some(SAVINGS), "", "")],
        ..plain()
    });
    f.focus(p.inputs.to);
    f.press(NamedKey::Tab);
    f.type_in("car");
    assert!(p.stops.get_untracked()[0].untaken);
    assert!(is_off("Record 2 payments"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    // Escape puts Savings back.
    f.press(NamedKey::Escape);
    assert_eq!(p.stops.get_untracked()[0].account, Some(SAVINGS));
    assert!(!p.stops.get_untracked()[0].untaken);
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 2);
    assert_eq!(f.writes()[1].0, "txn.create_chain");
    assert_eq!(f.writes()[1].1["hops"][0]["to_account"], SAVINGS);
    // And taken: Card, then on to Groceries.
    f.o.state.show(Destination::Entry);
    f.fill(&Typed {
        stops: vec![stop(0, Some(SAVINGS), "", "")],
        ..plain()
    });
    f.focus(p.inputs.to);
    f.press(NamedKey::Tab);
    f.type_in("car");
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 2);
    f.press(NamedKey::Enter);
    assert_eq!(p.stops.get_untracked()[0].account, Some(CARD));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 3);
    assert_eq!(f.writes()[2].1["hops"][0]["to_account"], CARD);
}

#[test]
fn a_click_on_record_while_it_is_off_for_a_search_records_nothing() {
    // "zz" in TO matches nothing, so no list shows; Record is off. The
    // press on it takes the keys from TO, which shows Groceries again and
    // lights Record before the button is let go: that click records
    // nothing. The next does, to Groceries, which TO shows.
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.fill(&plain());
    f.focus(p.inputs.to);
    f.type_in("zz");
    assert!(is_off("Record"));
    f.click("Record");
    assert!(f.writes().is_empty(), "{:?}", f.writes());
    assert_eq!(typed_in(p.inputs.to), "Groceries");
    assert!(!is_off("Record"));
    f.click("Record");
    assert_eq!(f.writes().len(), 1);
    assert_eq!(posted_to(&f, 0, 1), GROCERIES);
}

#[test]
fn a_description_of_nothing_but_spaces_leaves_record_off_and_says_nothing() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.fill(&Typed {
        description: String::new(),
        ..plain()
    });
    f.focus(p.inputs.description);
    f.type_in("   ");
    assert_eq!(p.description.get_untracked(), "   ");
    assert!(is_off("Record"));
    f.ctrl_enter();
    f.click("Record");
    assert!(f.writes().is_empty());
    // Nothing is said of it, as of any part not there yet.
    assert_eq!(p.said.get_untracked(), None);
    for hint in [DIFFER, TWICE, ONE_CURRENCY, STOP_DATE] {
        assert!(!f.o.says(hint), "{hint}");
    }
    // A word in it, and it is recorded as typed.
    p.description.set("   Bakery".into());
    f.focus(p.inputs.amount);
    assert!(!is_off("Record"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.writes()[0].1["description"], "   Bakery");
}

#[test]
fn the_date_follows_today_until_one_is_typed_and_again_after_a_save_or_clear() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    let today = f.o.state.today;
    assert_eq!(p.date.get_untracked(), "5/12/2026");
    today.set(day(2026, 12, 6));
    f.sync();
    assert_eq!(p.date.get_untracked(), "6/12/2026");
    // Typed: it stays as the date turns.
    f.focus(p.inputs.date);
    p.date.set(String::new());
    f.type_in("1/12/2026");
    assert!(!p.follows_today());
    today.set(day(2026, 12, 7));
    f.sync();
    assert_eq!(p.date.get_untracked(), "1/12/2026");
    // Recorded on that date: the form follows today again.
    f.fill(&Typed {
        date: "1/12/2026".into(),
        ..plain()
    });
    // The date field was built again as the date turned, which its
    // calendar's today needs, so the keys are given back.
    f.focus(p.inputs.amount);
    f.ctrl_enter();
    assert_eq!(f.writes()[0].1["occurred_on"], "2026-12-01");
    assert!(f.is_empty_as_of("7/12/2026"));
    today.set(day(2026, 12, 8));
    f.sync();
    assert_eq!(p.date.get_untracked(), "8/12/2026");
    // A day picked, which no key typed, ends the following too; Clear
    // brings it back.
    f.o.state.show(Destination::Entry);
    p.date.set("24/12/2026".into());
    f.sync();
    assert!(!p.follows_today());
    today.set(day(2026, 12, 9));
    f.sync();
    assert_eq!(p.date.get_untracked(), "24/12/2026");
    f.click("Clear");
    assert!(f.is_empty_as_of("9/12/2026"));
    today.set(day(2026, 12, 10));
    f.sync();
    assert_eq!(p.date.get_untracked(), "10/12/2026");
}

#[test]
fn a_refusal_is_said_on_the_status_line_in_amber_and_the_payment_stays() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.refusing.set(true);
    f.fill(&plain());
    f.ctrl_enter();
    // The core's words, its days as the window writes a day.
    let said = "hop 2 is dated 1/12/2026 but the hop before it is dated 5/12/2026: a chain runs \
                forward in time";
    assert_eq!(p.said.get_untracked(), Some(Said::error(said)));
    // In the status line, and in the header's error line.
    let shown = f.o.texts().iter().filter(|(text, _)| text == said).count();
    assert_eq!(shown, 2);
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Entry);
    assert_eq!(untrack(|| p.typed()), plain());
    assert!(!p.saving.get_untracked());
    assert!(f.o.says("Record"));
    // Typing an amount again clears it, as the QML's next reading did.
    f.focus(p.inputs.amount);
    f.type_in("0");
    assert_eq!(p.said.get_untracked(), None);
}

#[test]
fn the_cores_stopping_mid_write_says_to_check_before_recording_again() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.fill(&plain());
    // No core: the window's words.
    f.o.state.attach(Core::none(f.o.state.core));
    f.ctrl_enter();
    assert_eq!(
        p.said.get_untracked(),
        Some(Said::error("the ledger core is not running"))
    );
    assert_eq!(untrack(|| p.typed()), plain());
    assert!(!p.saving.get_untracked());
}

#[test]
fn the_buttons_stops_and_amounts_say_what_the_qml_said() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    assert!(f.o.says("RECORD A PAYMENT"));
    assert!(f.o.says(CHAIN_HINT));
    assert!(f.o.says("Record"));
    assert!(f.o.says("Clear"));
    assert!(f.o.says("amount"));
    f.fill(&Typed {
        amount: "-5".into(),
        ..plain()
    });
    assert!(f.o.says("amount (GBP)"));
    assert!(
        f.o.says(SWAP),
        "what the form held before it was typed in is said at once"
    );
    // A stop's amount below zero, at the stop.
    p.amount.set("5".into());
    p.add_stop(Some(SAVINGS), "", "-1");
    f.sync();
    assert!(f.o.says("then sends (GBP)"));
    assert!(f.o.says(POSITIVE));
    assert!(f.o.says("then on (d/M/yyyy)"));
    assert!(f.o.says(&payments_line(1)));
    assert!(!f.o.says(CHAIN_HINT));
    // A stop's date that is no date: the hint, and the field's own words.
    let key = p.stops.get_untracked()[0].key;
    p.remove_stop(key);
    p.add_stop(Some(SAVINGS), "32/12/2026", "");
    f.sync();
    assert!(f.o.says(STOP_DATE));
    assert!(f.o.says(NOT_A_DATE));
    // "remove" takes its stop out, and the form is a payment again.
    f.click("remove");
    assert!(p.stops.get_untracked().is_empty());
    assert!(f.o.says("RECORD A PAYMENT"));
    assert!(!f.o.says(STOP_DATE));
}

#[test]
fn while_a_payment_is_recorded_plus_stop_and_a_stops_remove_do_nothing() {
    let mut f = Form::new(Panel::Entry);
    let p = f.p();
    f.click("+ stop");
    assert_eq!(p.stops.get_untracked().len(), 1);
    p.saving.set(true);
    f.sync();
    f.click("remove");
    assert_eq!(p.stops.get_untracked().len(), 1);
    f.click("+ stop");
    assert_eq!(p.stops.get_untracked().len(), 1);
    // Once it is answered, it does again.
    p.saving.set(false);
    f.sync();
    f.click("remove");
    assert!(p.stops.get_untracked().is_empty());
}

#[test]
fn while_a_write_waits_a_second_record_sends_nothing() {
    // The fake core process, whose answers come only when this thread
    // lets them in.
    let scratch = Scratch::new("entry-twice");
    let mut o = Open::over_the_fake(fake_program(&scratch), Panel::Entry);
    let state = o.state;
    // The fake knows no accounts: these are given by hand.
    state.loaded.update(|loaded| {
        loaded.balances = Some(balances_answer());
        loaded.currencies = Some(currencies_answer());
    });
    let p = state.payment;
    p.amount.set("42.50".into());
    p.description.set("Weekly shop".into());
    p.from.set(Some(CURRENT));
    p.to.set(Some(GROCERIES));
    o.ui.update();
    p.inputs.amount.focus();
    o.ui.update();
    // Ctrl+Enter, the button, and Ctrl+Enter again, before any answer.
    o.key(NamedKey::Enter, CTRL);
    assert!(p.saving.get_untracked());
    assert!(o.says("Recording…"));
    let button = o.text("Recording…");
    o.click(button);
    // A press on the button, which is off, gives the keys to the window:
    // back to the amount, for the form to hear the next.
    p.inputs.amount.focus();
    o.ui.update();
    o.key(NamedKey::Enter, CTRL);
    heard_all(state);
    assert!(!p.saving.get_untracked());
    assert_eq!(
        scratch.methods(|method| method.starts_with("txn.")),
        ["txn.create"]
    );
    assert_eq!(state.panel.get_untracked(), Panel::Overview);
}

#[test]
fn when_the_core_stops_mid_write_the_payment_stays_and_the_form_says_to_check() {
    // A core that holds every write unanswered, and ends at `die`.
    let scratch = Scratch::new("entry-stopped");
    let mut o = Open::over_the_fake(holding(&scratch, "txn.*"), Panel::Entry);
    let state = o.state;
    state.loaded.update(|loaded| {
        loaded.balances = Some(balances_answer());
        loaded.currencies = Some(currencies_answer());
    });
    let p = state.payment;
    p.amount.set("42.50".into());
    p.description.set("Weekly shop".into());
    p.from.set(Some(CURRENT));
    p.to.set(Some(GROCERIES));
    o.ui.update();
    // A write in flight, and the core gone before it answers.
    let record = o.text("Record");
    o.click(record);
    assert!(p.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !p.saving.get_untracked()
    });
    let said = p.said.get_untracked();
    assert!(
        said == Some(Said::error(Write::Payment.stopped())),
        "{said:?}"
    );
    assert!(o.says(Write::Payment.stopped()));
    assert_eq!(state.panel.get_untracked(), Panel::Entry);
    assert_eq!(p.amount.get_untracked(), "42.50");
}

#[test]
fn a_click_on_record_leaves_the_keys_with_the_window() {
    // Record has the keys once clicked, and is turned off as the write
    // goes out and again once the form is emptied: the keys go back to the
    // window's box, and not to nothing, so Escape still reaches it.
    let mut f = Form::new(Panel::Entry);
    f.fill(&plain());
    f.click("Record");
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Overview);
    assert!(f.has_the_keys(f.o.state.keys));
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, on the
/// payment form, as of 5/12/2026.
struct Booked {
    o: Open,
    book: Rc<RefCell<Book>>,
    _scratch: Scratch,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let scratch = Scratch::new(name);
        let file = scratch.0.join("book.db");
        let mut book = Book::open(file.to_str().unwrap()).unwrap();
        seed(&mut book).unwrap();
        let book = Rc::new(RefCell::new(book));
        let answering = book.clone();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            install();
            let state = AppState::new(Some(named_book()), day(2026, 12, 5));
            state.attach(Core::local(state.core, move |method, params| {
                answering
                    .borrow_mut()
                    .call(method, params)
                    .map_err(|e| json!({ "code": e.code, "message": e.message }))
            }));
            state.follow_book();
            state.open(Panel::Entry);
            (state, root(state))
        });
        o.ui.update();
        Booked {
            o,
            book,
            _scratch: scratch,
        }
    }

    fn call(&self, method: &str, params: Value) -> Value {
        self.book.borrow_mut().call(method, params).unwrap()
    }

    /// An account of the seeded book, by its name.
    fn id(&self, name: &str) -> i64 {
        self.call("account.balances", json!({ "as_of": "2026-12-05" }))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .and_then(|account| account["account_id"].as_i64())
            .unwrap_or_else(|| panic!("no account {name}"))
    }

    /// What an account holds, as of `on`.
    fn balance(&self, name: &str, on: &str) -> i64 {
        self.call("account.balances", json!({ "as_of": on }))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .and_then(|account| account["balance_minor"].as_i64())
            .unwrap()
    }

    /// The payments of `description`, newest first.
    fn payments(&self, description: &str) -> Vec<Value> {
        self.call("txn.list", json!({ "limit": 1000 }))
            .as_array()
            .unwrap()
            .iter()
            .filter(|txn| txn["description"] == description)
            .cloned()
            .collect()
    }

    fn ctrl_enter(&mut self) {
        self.o.key(NamedKey::Enter, CTRL);
    }

    fn fill(&mut self, typed: &Typed) {
        let p = self.o.state.payment;
        p.date.set(typed.date.clone());
        p.amount.set(typed.amount.clone());
        p.description.set(typed.description.clone());
        p.from.set(typed.from);
        p.to.set(typed.to);
        for stop in &typed.stops {
            p.add_stop(stop.account, &stop.date, &stop.amount);
        }
        p.arrives.set(typed.arrives.clone());
        self.o.ui.update();
        p.inputs.amount.focus();
        self.o.ui.update();
    }
}

#[test]
fn a_payment_recorded_moves_the_balances_and_a_second_ctrl_enter_records_nothing() {
    let mut b = Booked::new("entry-book-payment");
    let (current, groceries) = (b.id("Current"), b.id("Groceries"));
    let before = (
        b.balance("Current", "2026-12-05"),
        b.balance("Groceries", "2026-12-05"),
    );
    b.fill(&Typed {
        from: Some(current),
        to: Some(groceries),
        description: "Market".into(),
        ..plain()
    });
    b.ctrl_enter();
    b.ctrl_enter();
    assert_eq!(b.payments("Market").len(), 1);
    assert_eq!(b.balance("Current", "2026-12-05"), before.0 - 4250);
    assert_eq!(b.balance("Groceries", "2026-12-05"), before.1 + 4250);
    // And the window shows it: the book was asked again after the write.
    let shown =
        b.o.state
            .loaded
            .with_untracked(|loaded| reply::balances(loaded.balances.as_ref().unwrap()).unwrap());
    let held = shown.iter().find(|a| a.account_id == current).unwrap();
    assert_eq!(held.balance_minor, before.0 - 4250);
}

#[test]
fn a_chain_writes_a_payment_to_each_stop_each_linked_to_the_one_before() {
    let mut b = Booked::new("entry-book-chain");
    let (current, savings, card, groceries) = (
        b.id("Current"),
        b.id("Savings"),
        b.id("Card"),
        b.id("Groceries"),
    );
    b.fill(&Typed {
        amount: "120".into(),
        description: "Card top-up".into(),
        from: Some(current),
        to: Some(groceries),
        stops: vec![
            stop(0, Some(savings), "", ""),
            stop(1, Some(card), "8/12/2026", "119.50"),
        ],
        ..plain()
    });
    b.ctrl_enter();
    let payments = b.payments("Card top-up");
    assert_eq!(payments.len(), 3);
    let chain = b.call("link.chain", json!({ "txn_id": payments[0]["id"] }));
    assert_eq!(chain["nodes"].as_array().unwrap().len(), 3, "{chain}");
    assert_eq!(chain["edges"].as_array().unwrap().len(), 2, "{chain}");
    let dates: Vec<&str> = payments
        .iter()
        .map(|txn| txn["occurred_on"].as_str().unwrap())
        .collect();
    assert_eq!(dates, ["2026-12-08", "2026-12-05", "2026-12-05"]);
    assert_eq!(b.o.state.panel.get_untracked(), Panel::Overview);
}

#[test]
fn a_conversion_writes_the_two_amounts_typed() {
    let mut b = Booked::new("entry-book-convert");
    let (current, travel) = (b.id("Current"), b.id("Travel card"));
    b.fill(&Typed {
        amount: "100".into(),
        description: "To the travel card".into(),
        from: Some(current),
        to: Some(travel),
        arrives: "117.12".into(),
        ..plain()
    });
    b.ctrl_enter();
    let payments = b.payments("To the travel card");
    assert_eq!(payments.len(), 1);
    let txn = b.call("txn.get", json!({ "id": payments[0]["id"] }));
    let legs: Vec<(i64, i64)> = txn["postings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|leg| {
            (
                leg["account_id"].as_i64().unwrap(),
                leg["amount_minor"].as_i64().unwrap(),
            )
        })
        .filter(|(account, _)| *account == current || *account == travel)
        .collect();
    assert_eq!(legs, [(current, -10000), (travel, 11712)], "{txn}");
}

#[test]
fn a_chain_the_core_refuses_is_said_and_nothing_is_written() {
    let mut b = Booked::new("entry-book-refused");
    let (current, savings, card) = (b.id("Current"), b.id("Savings"), b.id("Card"));
    b.fill(&Typed {
        amount: "50".into(),
        description: "Card top-up".into(),
        from: Some(current),
        to: Some(card),
        stops: vec![stop(0, Some(savings), "1/12/2026", "")],
        ..plain()
    });
    b.ctrl_enter();
    assert!(b.payments("Card top-up").is_empty());
    let said = b.o.state.payment.said.get_untracked().unwrap();
    assert_eq!(said.tone, crate::kit::messages::Tone::Error);
    assert!(
        said.text.contains("a chain runs forward in time"),
        "{said:?}"
    );
    assert!(b.o.says(&said.text));
    assert_eq!(b.o.state.panel.get_untracked(), Panel::Entry);
}
