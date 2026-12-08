//! The form for a new recurring payment: what it makes of what is typed
//! (`model`), the form itself in a window with no GPU, over a stand-in core
//! that writes down what it is asked and answers a rule's dates as the
//! core does, over the fake core process, and over a throwaway book
//! through `minka_ledger::Book`.

use super::model::*;
use super::*;
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book, holding, scratch};
use crate::frame::tests::{Open, token};
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::focus::{give_the_keys, has_the_keys};
use crate::kit::money::COMMA;
use crate::kit::route::{DIFFER, TWICE};
use crate::model::Scales;
use crate::model::reply;
use crate::model::rule::{YEARLY_LEAP_DAY, monthly_on};
use crate::model::tests::scales as scales_of;
use crate::shot::seed;
use crate::state::tests::{Asked, heard_all, nothing_coming};
use crate::state::{Destination, Hypothetical};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::event::Modifiers;
use anti_webui::core::geometry::RectI;
use minka_ipc::fake::until;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// The stand-in's open accounts: an id, a name, a kind and a currency.
const ACCOUNTS: [(i64, &str, &str, &str); 7] = [
    (1, "Current", "asset", "GBP"),
    (2, "Savings", "asset", "GBP"),
    (3, "Card", "liability", "GBP"),
    (4, "Rent", "expense", "GBP"),
    (5, "Travel card", "asset", "EUR"),
    (6, "Yen", "asset", "JPY"),
    (7, "Groceries", "expense", "GBP"),
];
const CURRENT: i64 = 1;
const SAVINGS: i64 = 2;
const CARD: i64 = 3;
const RENT: i64 = 4;
const TRAVEL: i64 = 5;
const YEN: i64 = 6;
const GROCERIES: i64 = 7;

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

fn balances() -> Vec<Balance> {
    reply::balances(&balances_answer()).unwrap()
}

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("EUR", 2), ("JPY", 0)])
}

/// The day the tests are as of: Saturday 5/12/2026.
fn today() -> NaiveDate {
    day(2026, 12, 5)
}

/// The rent, 900.00 from Current, monthly on the 1st from 5/12/2026.
fn rent() -> Typed {
    Typed {
        description: "Rent".into(),
        amount: "900".into(),
        from: Some(CURRENT),
        to: Some(RENT),
        ..Typed::new(today())
    }
}

fn stop(key: u64, account: Option<i64>, amount: &str) -> Stop {
    Stop {
        key,
        account,
        date: String::new(),
        amount: amount.into(),
        untaken: false,
    }
}

/// The dates the core answers for `rule` from `start`, five of them, as
/// `series.preview` gives them: through a throwaway book's own method.
fn previewed(rule: &RuleKey) -> Preview {
    let scratch = scratch("series-preview");
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    let answer = book.call("series.preview", rule.params()).unwrap();
    Preview {
        key: rule.clone(),
        answer: Ok(slots(&answer).unwrap()),
    }
}

/// What the form makes of `typed`, with the dates of its rule answered,
/// "after N payments" answered as falling on 1/12/2027, in the book.
fn checked(typed: &Typed) -> Checked {
    let bare = check(typed, &balances(), &scales(), &nothing());
    let answered = Answered {
        preview: bare.rule.as_ref().map(previewed),
        last: bare.last_key.clone().map(|key| Last {
            key,
            falls: Falls::On(day(2027, 12, 1)),
        }),
        target: Target::Book,
    };
    check(typed, &balances(), &scales(), &answered)
}

/// Nothing answered, in the book.
fn nothing() -> Answered {
    Answered {
        preview: None,
        last: None,
        target: Target::Book,
    }
}

fn complete(typed: &Typed) -> bool {
    checked(typed).complete
}

fn with(change: impl FnOnce(&mut Typed)) -> Typed {
    let mut typed = rent();
    change(&mut typed);
    typed
}

#[test]
fn create_may_be_pressed_only_when_every_part_is_there_case_by_case() {
    // SeriesForm.qml:257-260, and what this form waits for besides.
    assert!(complete(&rent()));
    let off: Vec<(&str, Typed)> = vec![
        ("no amount", with(|t| t.amount = String::new())),
        ("zero", with(|t| t.amount = "0".into())),
        ("a comma", with(|t| t.amount = "1,5".into())),
        ("too many places", with(|t| t.amount = "1.005".into())),
        ("no description", with(|t| t.description = String::new())),
        (
            "a description of spaces",
            with(|t| t.description = "  ".into()),
        ),
        ("no from", with(|t| t.from = None)),
        ("no to", with(|t| t.to = None)),
        ("from searched in", with(|t| t.from_untaken = true)),
        ("to searched in", with(|t| t.to_untaken = true)),
        (
            "a stop's via searched in",
            with(|t| {
                t.stops = vec![Stop {
                    untaken: true,
                    ..stop(0, Some(SAVINGS), "")
                }]
            }),
        ),
        (
            "a stop not chosen",
            with(|t| t.stops = vec![stop(0, None, "")]),
        ),
        (
            "a stop's zero",
            with(|t| t.stops = vec![stop(0, Some(SAVINGS), "0")]),
        ),
        ("from is to", with(|t| t.to = Some(CURRENT))),
        ("an account not open", with(|t| t.to = Some(99))),
        ("two currencies", with(|t| t.to = Some(TRAVEL))),
        ("no start", with(|t| t.start = String::new())),
        (
            "a start that is no date",
            with(|t| t.start = "31/2/2027".into()),
        ),
        ("no day", with(|t| t.day = String::new())),
        ("day 0", with(|t| t.day = "0".into())),
        ("day 32", with(|t| t.day = "32".into())),
        ("a day that is no number", with(|t| t.day = "1st".into())),
        (
            "no custom rule",
            with(|t| {
                t.preset = Preset::Custom;
                t.custom = "  ".into();
            }),
        ),
        ("no end date", with(|t| t.ends = Ends::OnDate)),
        (
            "an end that is no date",
            with(|t| {
                t.ends = Ends::OnDate;
                t.end_on = "31/2/2027".into();
            }),
        ),
        (
            "an end before the start",
            with(|t| {
                t.ends = Ends::OnDate;
                t.end_on = "4/12/2026".into();
            }),
        ),
        (
            "no count",
            with(|t| {
                t.ends = Ends::After;
                t.count = String::new();
            }),
        ),
        (
            "a count of 0",
            with(|t| {
                t.ends = Ends::After;
                t.count = "0".into();
            }),
        ),
        (
            "a count over 600",
            with(|t| {
                t.ends = Ends::After;
                t.count = "601".into();
            }),
        ),
    ];
    for (case, typed) in off {
        let c = checked(&typed);
        assert!(!c.complete, "{case}");
        assert_eq!(c.request, None, "{case}");
    }
    let on: Vec<(&str, Typed)> = vec![
        // The size of what is typed: the form keeps the direction.
        ("below zero", with(|t| t.amount = "-900".into())),
        ("thousands", with(|t| t.amount = "1,234.50".into())),
        (
            "a start as the core writes one",
            with(|t| t.start = "2026-12-05".into()),
        ),
        ("day 31", with(|t| t.day = "31".into())),
        ("a day with spaces", with(|t| t.day = " 15 ".into())),
        (
            "an end on the start, its first payment",
            with(|t| {
                t.day = "5".into();
                t.ends = Ends::OnDate;
                t.end_on = "5/12/2026".into();
            }),
        ),
        (
            "an end typed as the core writes one",
            with(|t| {
                t.ends = Ends::OnDate;
                t.end_on = "2027-06-30".into();
            }),
        ),
        (
            "after 600",
            with(|t| {
                t.ends = Ends::After;
                t.count = "600".into();
            }),
        ),
        (
            "a custom rule",
            with(|t| {
                t.preset = Preset::Custom;
                t.custom = "FREQ=WEEKLY;INTERVAL=3;BYDAY=TU".into();
            }),
        ),
        (
            "a chain",
            with(|t| t.stops = vec![stop(0, Some(SAVINGS), ""), stop(1, Some(CARD), "899")]),
        ),
        (
            "a round trip",
            with(|t| {
                t.to = Some(CURRENT);
                t.stops = vec![stop(0, Some(SAVINGS), "")];
            }),
        ),
    ];
    for (case, typed) in on {
        assert!(complete(&typed), "{case}");
    }
}

#[test]
fn create_waits_for_the_dates_of_the_rule_as_it_is_now_and_for_the_last_of_n() {
    let typed = rent();
    let rule = check(&typed, &balances(), &scales(), &nothing())
        .rule
        .unwrap();
    let dates = previewed(&rule);
    let answered = |preview: Option<Preview>, target: Target| Answered {
        preview,
        last: None,
        target,
    };
    let is_complete = |typed: &Typed, answered: &Answered| {
        check(typed, &balances(), &scales(), answered).complete
    };
    // Not asked yet.
    assert!(!is_complete(&typed, &answered(None, Target::Book)));
    assert!(is_complete(
        &typed,
        &answered(Some(dates.clone()), Target::Book)
    ));
    // The dates of another rule, start or weekend rule: not this one's.
    for (case, changed) in [
        ("another day", with(|t| t.day = "2".into())),
        ("another start", with(|t| t.start = "6/12/2026".into())),
        ("another weekend rule", with(|t| t.weekend = Weekend::Later)),
        ("another preset", with(|t| t.preset = Preset::Yearly)),
    ] {
        assert!(
            !is_complete(&changed, &answered(Some(dates.clone()), Target::Book)),
            "{case}"
        );
    }
    // No dates, or the core's refusal, which the status line says.
    let none = Preview {
        key: rule.clone(),
        answer: Ok(Vec::new()),
    };
    let c = check(
        &typed,
        &balances(),
        &scales(),
        &answered(Some(none), Target::Book),
    );
    assert!(!c.complete);
    assert_eq!(c.next, None);
    // Another rule's dates are shown while this one's are asked, as the
    // QML's were, but are not this rule's.
    let c = check(
        &with(|t| t.day = "2".into()),
        &balances(),
        &scales(),
        &answered(Some(dates.clone()), Target::Book),
    );
    assert!(!c.complete);
    assert!(
        c.next
            .as_deref()
            .is_some_and(|next| next.starts_with("next: 1/1/2027"))
    );
    let refused = Preview {
        key: rule.clone(),
        answer: Err("bad recurrence rule: no FREQ".into()),
    };
    let c = check(
        &typed,
        &balances(),
        &scales(),
        &answered(Some(refused), Target::Book),
    );
    assert!(!c.complete);
    assert_eq!(c.refusal.as_deref(), Some("bad recurrence rule: no FREQ"));
    // Opened from a scenario that was not named: nothing is created.
    assert!(!is_complete(
        &typed,
        &answered(Some(dates.clone()), Target::Unnamed)
    ));
    assert!(is_complete(
        &typed,
        &answered(Some(dates.clone()), Target::Scenario(3))
    ));
    // After N payments: the last for this rule, start and N.
    let after = with(|t| {
        t.ends = Ends::After;
        t.count = "3".into();
    });
    let key = check(&after, &balances(), &scales(), &nothing())
        .last_key
        .unwrap();
    assert_eq!(
        key,
        LastKey {
            rrule: "FREQ=MONTHLY;BYMONTHDAY=1".into(),
            start: today(),
            count: 3
        }
    );
    let last = |key: LastKey, falls: Falls| Answered {
        preview: Some(dates.clone()),
        last: Some(Last { key, falls }),
        target: Target::Book,
    };
    let on = Falls::On(day(2027, 3, 1));
    assert!(is_complete(&after, &last(key.clone(), on.clone())));
    assert!(!is_complete(&after, &last(key.clone(), Falls::Short)));
    assert!(!is_complete(&after, &last(key.clone(), Falls::Unknown)));
    for other in [
        LastKey {
            count: 4,
            ..key.clone()
        },
        LastKey {
            start: day(2026, 12, 6),
            ..key.clone()
        },
        LastKey {
            rrule: "FREQ=YEARLY".into(),
            ..key.clone()
        },
    ] {
        assert!(!is_complete(&after, &last(other, on.clone())));
    }
    // Waiting for the answer: "…".
    assert_eq!(falls_line(None, Some(3)), "…");
    assert_eq!(falls_line(Some(&on), Some(3)), "last one falls on 1/3/2027");
    assert_eq!(
        falls_line(Some(&Falls::Short), Some(3)),
        "the rule has fewer than 3 payments"
    );
}

#[test]
fn the_form_says_one_hint_at_a_time() {
    let hint = |typed: &Typed| checked(typed).hint;
    assert_eq!(hint(&rent()), None);
    assert_eq!(hint(&with(|t| t.to = Some(CURRENT))), Some(DIFFER));
    assert_eq!(
        hint(&with(|t| t.stops = vec![stop(0, Some(CURRENT), "")])),
        Some(TWICE)
    );
    assert_eq!(
        hint(&with(|t| t.stops = vec![stop(0, Some(TRAVEL), "")])),
        Some(CHAIN_CURRENCY)
    );
    assert_eq!(hint(&with(|t| t.to = Some(TRAVEL))), Some(ONE_CURRENCY));
    let before = with(|t| {
        t.ends = Ends::OnDate;
        t.end_on = "4/12/2026".into();
    });
    assert_eq!(hint(&before), Some(END_BEFORE));
    // Nothing is said of what is only missing.
    for typed in [
        with(|t| t.amount = String::new()),
        with(|t| t.from = None),
        with(|t| t.stops = vec![stop(0, None, "")]),
        with(|t| t.ends = Ends::OnDate),
    ] {
        assert_eq!(hint(&typed), None, "{typed:?}");
    }
    // A day or a count that is none is said under its own field.
    let c = checked(&with(|t| t.day = "40".into()));
    assert_eq!(c.day_refusal, Some(NOT_A_DAY));
    assert_eq!(c.rrule, None);
    let c = checked(&with(|t| {
        t.ends = Ends::After;
        t.count = "lots".into();
    }));
    assert_eq!(c.count_refusal, Some(NOT_A_COUNT));
    // Not while another preset or end is chosen.
    let c = checked(&with(|t| {
        t.day = "40".into();
        t.preset = Preset::Weekly;
        t.count = "lots".into();
    }));
    assert_eq!((c.day_refusal, c.count_refusal), (None, None));
}

#[test]
fn each_kind_of_recurring_payment_sends_what_the_qml_sent() {
    let request = |typed: &Typed| checked(typed).request.expect("a request");
    // Plain: two postings, money leaving FROM as the primary leg and
    // arriving at TO (SeriesForm.qml:292-306).
    assert_eq!(
        request(&rent()),
        Request {
            method: "series.create",
            params: json!({
                "description": "Rent",
                "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
                "dtstart": "2026-12-05",
                "weekend_rule": "none",
                "postings": [
                    { "account_id": CURRENT, "amount_minor": -90000, "role": "primary" },
                    { "account_id": RENT, "amount_minor": 90000, "role": "balancing" },
                ],
            }),
            payments: 1,
        }
    );
    // A minus sign typed is dropped: the direction is the form's.
    assert_eq!(
        request(&with(|t| t.amount = "-900".into())).params["postings"],
        request(&rent()).params["postings"]
    );
    // Monthly on the 31st, moved later off a weekend, ending on a date.
    let ending = with(|t| {
        t.day = "31".into();
        t.weekend = Weekend::LaterSameMonth;
        t.ends = Ends::OnDate;
        t.end_on = "30/6/2027".into();
    });
    let params = request(&ending).params;
    assert_eq!(
        params["rrule"],
        "FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1"
    );
    assert_eq!(params["weekend_rule"], "modified_after");
    assert_eq!(params["until_on"], "2027-06-30");
    // After N payments: the last one's slot, never a count.
    let after = with(|t| {
        t.ends = Ends::After;
        t.count = "13".into();
    });
    let params = request(&after).params;
    assert_eq!(params["until_on"], "2027-12-01");
    assert!(params.get("count").is_none());
    assert!(!params["rrule"].as_str().unwrap().contains("COUNT"));
    // A chain: one hop per leg, the headline amount for the first, then
    // each stop's or the same again (`chainHops`, :130-140).
    let chain = with(|t| {
        t.description = "Card top-up".into();
        t.amount = "100".into();
        t.to = Some(GROCERIES);
        t.preset = Preset::Weekly;
        t.weekday = Weekday::Fri;
        t.stops = vec![stop(0, Some(SAVINGS), ""), stop(1, Some(CARD), "99.50")];
    });
    assert_eq!(
        request(&chain),
        Request {
            method: "series.create_chain",
            params: json!({
                "description": "Card top-up",
                "rrule": "FREQ=WEEKLY;BYDAY=FR",
                "dtstart": "2026-12-05",
                "weekend_rule": "none",
                "from_account": CURRENT,
                "hops": [
                    { "to_account": SAVINGS, "amount_minor": 10000 },
                    { "to_account": CARD, "amount_minor": 10000 },
                    { "to_account": GROCERIES, "amount_minor": 9950 },
                ],
            }),
            payments: 3,
        }
    );
    // In a scenario: its id goes with it (:285-286, :302-303).
    let typed = rent();
    let bare = check(&typed, &balances(), &scales(), &nothing());
    let answered = Answered {
        preview: bare.rule.as_ref().map(previewed),
        last: None,
        target: Target::Scenario(9),
    };
    let c = check(&typed, &balances(), &scales(), &answered);
    let mut wanted = request(&rent()).params;
    wanted["scenario_id"] = json!(9);
    assert_eq!(c.request.unwrap().params, wanted);
}

#[test]
fn the_amount_is_read_again_at_the_scale_of_from_chosen_since() {
    // 1000 typed against pounds, then sent from a yen account: 1000 yen,
    // not 100000 (the QML read it once, at the scale before).
    let pounds = with(|t| t.amount = "1000".into());
    assert_eq!(checked(&pounds).amount, Amount::Ready(100000));
    let yen = Typed {
        from: Some(YEN),
        to: Some(YEN),
        stops: vec![stop(0, Some(SAVINGS), "")],
        ..pounds
    };
    assert_eq!(checked(&yen).amount, Amount::Ready(1000));
    assert_eq!(checked(&yen).from_currency.as_deref(), Some("JPY"));
    // A stop's amount too, and what is not an amount at that scale is
    // refused in the core's words.
    let stops = Typed {
        stops: vec![stop(0, Some(SAVINGS), "12.5")],
        ..yen
    };
    assert_eq!(
        checked(&stops).stops,
        [Amount::Refused(
            "1 decimal places but the currency allows 0".into()
        )]
    );
    assert_eq!(
        checked(&with(|t| t.stops = vec![stop(0, Some(SAVINGS), "1,5")])).stops,
        [Amount::Refused(COMMA.into())]
    );
    // While currency.list has not said FROM's scale, nothing is sent.
    let typed = rent();
    let unknown = scales_of(&[("EUR", 2)]);
    let bare = check(&typed, &balances(), &unknown, &nothing());
    let answered = Answered {
        preview: bare.rule.as_ref().map(previewed),
        last: None,
        target: Target::Book,
    };
    assert!(!check(&typed, &balances(), &unknown, &answered).complete);
}

#[test]
fn what_the_form_says_is_the_qmls() {
    assert_eq!(title(false, false, None), "NEW RECURRING PAYMENT");
    assert_eq!(title(true, false, Some("x")), "NEW RECURRING CHAIN");
    assert_eq!(
        title(false, true, Some("Cheaper flat")),
        "HYPOTHETICAL PAYMENT — only in “Cheaper flat”"
    );
    assert_eq!(
        title(true, true, Some("Cheaper flat")),
        "HYPOTHETICAL CHAIN — only in “Cheaper flat”"
    );
    assert_eq!(create_label(false, 0), "Create");
    assert_eq!(create_label(false, 2), "Create 3 payments");
    assert_eq!(create_label(true, 2), "Creating…");
    assert_eq!(
        payments_line(2),
        "3 recurring payments, one for each leg, sharing the description and the rule — every \
         leg lands on the rule's date; a blank amount on a stop reuses the one above"
    );
    assert_eq!(created("Rent", 1, None), "Rent: recurring payment created");
    assert_eq!(
        created("Card top-up", 3, None),
        "Card top-up: 3 recurring payments created"
    );
    assert_eq!(
        created("Rent", 1, Some("Cheaper flat")),
        "Rent: added to “Cheaper flat”"
    );
    assert_eq!(
        created("Card top-up", 3, Some("Cheaper flat")),
        "Card top-up: 3 recurring payments added to “Cheaper flat”"
    );
    // The rule's box: the next five dates as the window writes a date, a
    // moved one marked, and the route of a chain.
    let c = checked(&with(|t| {
        t.day = "5".into();
        t.weekend = Weekend::Later;
    }));
    assert_eq!(c.rrule.as_deref(), Some("FREQ=MONTHLY;BYMONTHDAY=5"));
    assert_eq!(
        c.next.as_deref(),
        Some("next: 7/12/2026*   5/1/2027   5/2/2027   5/3/2027   5/4/2027")
    );
    assert!(c.moved);
    let c = checked(&with(|t| {
        t.to = Some(CURRENT);
        t.stops = vec![stop(0, Some(SAVINGS), "")];
    }));
    assert_eq!(c.route_text, "Current → Savings → Current");
    assert_eq!(
        c.round_trip.as_deref(),
        Some("a round trip: leaves and comes back to Current")
    );
    let c = checked(&with(|t| t.stops = vec![stop(0, None, "")]));
    assert_eq!(c.route_text, "Current → … → Rent");
}

#[test]
fn the_31st_lands_on_the_last_day_of_a_shorter_month_in_the_dates_shown() {
    let c = checked(&with(|t| t.day = "31".into()));
    assert_eq!(c.rrule.as_deref(), Some(monthly_on(31).as_str()));
    assert_eq!(
        c.next.as_deref(),
        Some("next: 31/12/2026   31/1/2027   28/2/2027   31/3/2027   30/4/2027")
    );
    assert!(!c.moved);
}

#[test]
fn an_end_on_a_date_bounds_the_dates_shown_and_one_before_the_first_leaves_create_off() {
    // Monthly on the 1st from 5/12/2026: the first slot is 1/1/2027.
    let ending = |end: &str| {
        with(|t| {
            t.ends = Ends::OnDate;
            t.end_on = end.into();
        })
    };
    // Before the first slot: no date is left, so the box says so and
    // Create is off, where the QML showed the rule's dates and made a
    // payment that never pays.
    let c = checked(&ending("20/12/2026"));
    assert_eq!(
        c.rule.as_ref().and_then(|rule| rule.until),
        Some(day(2026, 12, 20))
    );
    assert_eq!(c.next, None);
    assert!(!c.complete);
    assert_eq!(c.request, None);
    assert_eq!(c.hint, None);
    // After the third: those three, and made, ending there.
    let c = checked(&ending("15/3/2027"));
    assert_eq!(
        c.next.as_deref(),
        Some("next: 1/1/2027   1/2/2027   1/3/2027")
    );
    assert!(c.complete);
    assert_eq!(c.request.unwrap().params["until_on"], "2027-03-15");
    // On a slot: that one is the last.
    let c = checked(&ending("1/2/2027"));
    assert_eq!(c.next.as_deref(), Some("next: 1/1/2027   1/2/2027"));
    // Never, after N, or an end that is no date or is before the start:
    // asked with no end, and five dates shown.
    for typed in [
        rent(),
        with(|t| {
            t.ends = Ends::After;
            t.end_on = "20/12/2026".into();
        }),
        ending("31/2/2027"),
        ending("4/12/2026"),
    ] {
        let c = checked(&typed);
        assert_eq!(
            c.rule.as_ref().map(|rule| rule.until),
            Some(None),
            "{typed:?}"
        );
        assert_eq!(
            c.next.as_deref(),
            Some("next: 1/1/2027   1/2/2027   1/3/2027   1/4/2027   1/5/2027"),
            "{typed:?}"
        );
    }
}

#[test]
fn a_custom_rule_that_says_count_is_not_asked_of_the_core_and_create_stays_off_with_a_hint() {
    // The book refuses one, in its database's words
    // (migrations/0001_init.sql:96), whatever its case.
    for rule in [
        "FREQ=MONTHLY;BYMONTHDAY=1;COUNT=3",
        "freq=monthly;bymonthday=1;count=3",
        "FREQ=WEEKLY;Count=10;BYDAY=FR",
    ] {
        assert!(says_count(rule), "{rule}");
        let c = checked(&with(|t| {
            t.preset = Preset::Custom;
            t.custom = rule.into();
        }));
        // The box shows the rule as typed, and no dates.
        assert_eq!(c.rrule.as_deref(), Some(rule));
        assert_eq!(c.rule, None, "{rule}");
        assert_eq!(c.next, None, "{rule}");
        assert!(!c.complete, "{rule}");
        assert_eq!(c.request, None, "{rule}");
        assert_eq!(c.hint, Some(NO_COUNT), "{rule}");
    }
    assert_eq!(
        NO_COUNT,
        "a rule can't say COUNT: choose “after N payments” instead"
    );
    // Nor is the last of N payments asked for one.
    let c = checked(&with(|t| {
        t.preset = Preset::Custom;
        t.custom = "FREQ=DAILY;COUNT=2".into();
        t.ends = Ends::After;
    }));
    assert_eq!(c.last_key, None);
    // Any other custom rule is asked and made.
    assert!(!says_count("FREQ=WEEKLY;BYDAY=FR"));
    let c = checked(&with(|t| {
        t.preset = Preset::Custom;
        t.custom = "FREQ=WEEKLY;BYDAY=FR".into();
    }));
    assert_eq!(c.hint, None);
    assert!(c.complete);
}

#[test]
fn yearly_from_29_february_pays_on_28_february_in_the_years_between() {
    let c = checked(&with(|t| {
        t.preset = Preset::Yearly;
        t.start = "29/2/2028".into();
    }));
    assert_eq!(c.rrule.as_deref(), Some(YEARLY_LEAP_DAY));
    assert_eq!(
        c.next.as_deref(),
        Some("next: 29/2/2028   28/2/2029   28/2/2030   28/2/2031   29/2/2032")
    );
    assert_eq!(c.request.unwrap().params["rrule"], YEARLY_LEAP_DAY);
    // From any other day, plain.
    let c = checked(&with(|t| {
        t.preset = Preset::Yearly;
        t.start = "28/2/2027".into();
    }));
    assert_eq!(c.rrule.as_deref(), Some("FREQ=YEARLY"));
    assert_eq!(
        c.next.as_deref(),
        Some("next: 28/2/2027   28/2/2028   28/2/2029   28/2/2030   28/2/2031")
    );
}

#[test]
fn the_core_is_asked_for_five_dates_and_for_the_last_of_n_in_turns_of_fifty() {
    let rule = RuleKey {
        rrule: "FREQ=WEEKLY;BYDAY=FR".into(),
        start: today(),
        weekend: Weekend::Earlier,
        until: None,
    };
    assert_eq!(
        rule.params(),
        json!({ "rrule": "FREQ=WEEKLY;BYDAY=FR", "dtstart": "2026-12-05", "count": 5,
                "weekend_rule": "before" })
    );
    // With an end on a date, the dates up to it (src/lib.rs:1014-1015).
    let ending = RuleKey {
        until: Some(day(2027, 1, 8)),
        ..rule.clone()
    };
    assert_eq!(
        ending.params(),
        json!({ "rrule": "FREQ=WEEKLY;BYDAY=FR", "dtstart": "2026-12-05", "count": 5,
                "weekend_rule": "before", "until_on": "2027-01-08" })
    );
    let last = LastKey {
        rrule: "FREQ=WEEKLY;BYDAY=FR".into(),
        start: today(),
        count: 60,
    };
    assert_eq!(
        last.params(None, 50),
        json!({ "rrule": "FREQ=WEEKLY;BYDAY=FR", "dtstart": "2026-12-05", "count": 50,
                "weekend_rule": "none" })
    );
    assert_eq!(
        last.params(Some(day(2027, 11, 13)), 10)["from_on"],
        "2027-11-13"
    );
    // The core answers 50 at most, and from a later day the rule's own
    // dates: the turns this form asks in.
    let scratch = scratch("series-turns");
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    let first = slots(&book.call("series.preview", last.params(None, 60)).unwrap()).unwrap();
    assert_eq!(first.len(), 50);
    let from = first[49].occurrence_on.succ_opt();
    let next = slots(&book.call("series.preview", last.params(from, 10)).unwrap()).unwrap();
    assert_eq!(next.len(), 10);
    assert_eq!(
        next[0].occurrence_on,
        first[49].occurrence_on + chrono::Duration::days(7)
    );
}

// ---- the form in a window ----

/// A stand-in core answering as a book of [`ACCOUNTS`] would, which writes
/// down what it is asked, answers a rule's dates through a throwaway
/// book's own `series.preview`, and makes every recurring payment, or
/// refuses each while `refusing` says so.
fn stand_in(refusing: Rc<Cell<bool>>, scratch: &Scratch) -> (AppState, Asked) {
    let state = AppState::new(Some(named_book()), today());
    let asked = Asked::default();
    let kept = asked.clone();
    let mut book = Book::open(scratch.0.join("preview.db").to_str().unwrap()).unwrap();
    state.attach(Core::local(state.core, move |method, params| {
        kept.borrow_mut().push((method.to_owned(), params.clone()));
        match method {
            "account.balances" => Ok(balances_answer()),
            "currency.list" => Ok(currencies_answer()),
            "forecast.project" => Ok(nothing_coming(&params)),
            "txn.descriptions" => Ok(json!([
                { "description": "Rent", "count": 3, "last_on": "2026-12-01" },
            ])),
            "series.preview" => book
                .call(method, params)
                .map_err(|e| json!({ "code": e.code, "message": e.message })),
            "series.create" | "series.create_chain" if refusing.get() => Err(json!({
                "code": "no_such_account",
                "message": "no such account: 3",
            })),
            "series.create" => Ok(json!({ "id": 7 })),
            "series.create_chain" => Ok(json!({ "ids": [7, 8, 9], "chain_id": 7 })),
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

/// The window over the stand-in, showing `panel`.
struct Form {
    o: Open,
    asked: Asked,
    refusing: Rc<Cell<bool>>,
    _scratch: Scratch,
}

impl Form {
    fn new(panel: Panel) -> Form {
        let refusing = Rc::new(Cell::new(false));
        let refuses = refusing.clone();
        let (o, (asked, dir)) = Open::over(HEIGHT, move || {
            let dir = scratch("series-form");
            let (state, asked) = stand_in(refuses, &dir);
            state.open(panel);
            (state, (asked, dir))
        });
        Form {
            o,
            asked,
            refusing,
            _scratch: dir,
        }
    }

    fn s(&self) -> Series {
        self.o.state.series
    }

    fn sync(&mut self) {
        self.o.sync();
    }

    fn press(&mut self, named: NamedKey) {
        self.o.key(named, NONE);
    }

    fn ctrl_enter(&mut self) {
        self.o.key(NamedKey::Enter, CTRL);
    }

    fn type_in(&mut self, text: &str) {
        self.o.type_in(text);
    }

    /// Gives the keys to `input`, with what it holds chosen, as Tab does.
    fn focus(&mut self, input: NodeRef, text: Signal<String>) {
        give_the_keys(input, text);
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
            .filter(|(method, _)| method.starts_with("series.create"))
            .cloned()
            .collect()
    }

    /// What `series.preview` was asked, in order.
    fn previews(&self) -> Vec<Value> {
        self.asked
            .borrow()
            .iter()
            .filter(|(method, _)| method == "series.preview")
            .map(|(_, params)| params.clone())
            .collect()
    }

    /// Fills the form in by hand, as `typed` has it, then gives the keys to
    /// the description, as the form does when it opens.
    fn fill(&mut self, typed: &Typed) {
        let s = self.s();
        batch(|| {
            s.description.set(typed.description.clone());
            s.amount.set(typed.amount.clone());
            s.preset.set(typed.preset);
            s.day.set(typed.day.clone());
            s.weekday.set(typed.weekday);
            s.custom.set(typed.custom.clone());
            s.start.set(typed.start.clone());
            s.from.set(typed.from);
            s.to.set(typed.to);
            s.ends.set(typed.ends);
            s.end_on.set(typed.end_on.clone());
            s.count.set(typed.count.clone());
            s.weekend.set(typed.weekend);
            for stop in &typed.stops {
                s.add_stop(stop.account, &stop.amount);
            }
        });
        self.sync();
        self.focus(s.inputs.description, s.description);
    }

    fn click(&mut self, label: &str) {
        self.o.click_on(label);
    }

    /// Lets the snackbars shown and waiting go, each after its time: they
    /// show one at a time.
    fn snackbars_go(&mut self) {
        for _ in 0..4 {
            self.o.ui.tick(Instant::now() + Duration::from_secs(5));
            self.o.settled();
        }
    }

    /// The form as it first opens as of `today`: nothing typed or chosen,
    /// the start following today, and nothing said.
    fn is_empty_as_of(&self, today: NaiveDate) -> bool {
        let s = self.s();
        untrack(|| s.typed()) == Typed::new(today)
            && s.follows_today()
            && s.said.get_untracked().is_none()
    }
}

#[test]
fn plus_new_on_the_recurring_tab_opens_the_form_with_its_dates_asked() {
    let mut f = Form::new(Panel::Overview);
    let s = f.s();
    f.click("recurring");
    // The recurring tab: titled as the QML's rules panel, with "+ new".
    assert!(f.o.says("RECURRING PAYMENTS"));
    assert!(
        f.previews().is_empty(),
        "nothing asked while the form is hidden"
    );
    f.click("+ new");
    assert_eq!(
        f.o.state.panel.get_untracked(),
        Panel::Series(SeriesFrom::Rules)
    );
    assert_eq!(f.o.state.lit(), Destination::Rules);
    assert!(f.o.says("NEW RECURRING PAYMENT"));
    // The cursor in the description, and the dates asked as it opens.
    assert!(f.has_the_keys(s.inputs.description));
    assert_eq!(
        f.previews(),
        [
            json!({ "rrule": "FREQ=MONTHLY;BYMONTHDAY=1", "dtstart": "2026-12-05", "count": 5,
                 "weekend_rule": "none" })
        ]
    );
    assert!(f.o.says("FREQ=MONTHLY;BYMONTHDAY=1"));
    assert!(f.o.says("next: 1/1/2027   1/2/2027   1/3/2027   1/4/2027   1/5/2027"));
    // The eight presets, monthly chosen, its day 1, and the rest.
    for label in Preset::ALL.map(Preset::label) {
        assert!(f.o.says(label), "{label}");
    }
    for label in [
        "ends:",
        "never",
        "on a date",
        "after N payments",
        "on a weekend:",
    ] {
        assert!(f.o.says(label), "{label}");
    }
    for label in Weekend::ALL.map(Weekend::label) {
        assert!(f.o.says(label), "{label}");
    }
    assert_eq!(s.day.get_untracked(), "1");
    assert!(!f.o.says("Mon"), "no weekdays for a monthly payment");
    assert!(f.o.says("Create"));
    assert!(f.o.says("Cancel"));
    // Cancel: back at the recurring tab, nothing written.
    f.click("Cancel");
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Rules);
    assert!(f.writes().is_empty());
}

#[test]
fn filled_in_by_the_keys_ctrl_enter_creates_and_goes_back_to_the_recurring_tab() {
    let mut f = Form::new(Panel::Rules);
    let s = f.s();
    f.click("+ new");
    assert!(f.has_the_keys(s.inputs.description));
    f.type_in("Rent");
    f.focus(s.inputs.amount, s.amount);
    f.type_in("900");
    f.focus(s.inputs.day, s.day);
    f.type_in("31");
    f.focus(s.inputs.from, s.description);
    f.type_in("cur");
    f.press(NamedKey::Enter);
    assert_eq!(s.from.get_untracked(), Some(CURRENT));
    f.focus(s.inputs.to, s.description);
    f.type_in("rent");
    f.press(NamedKey::Enter);
    assert_eq!(s.to.get_untracked(), Some(RENT));
    assert!(f.o.says("amount (GBP)"));
    // The day's dates were asked when it was typed: the 31st, or the last.
    assert_eq!(
        f.previews().last().unwrap()["rrule"],
        "FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1"
    );
    assert!(f.o.says("next: 31/12/2026   31/1/2027   28/2/2027   31/3/2027   30/4/2027"));
    assert!(f.writes().is_empty());
    f.ctrl_enter();
    assert_eq!(
        f.writes(),
        [(
            "series.create".to_owned(),
            json!({
                "description": "Rent",
                "rrule": "FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1",
                "dtstart": "2026-12-05",
                "weekend_rule": "none",
                "postings": [
                    { "account_id": CURRENT, "amount_minor": -90000, "role": "primary" },
                    { "account_id": RENT, "amount_minor": 90000, "role": "balancing" },
                ],
            })
        )]
    );
    // Back at the recurring tab, a snackbar, the keys the window's, and the
    // form empty for next time, its day the 1st again.
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Rules);
    assert!(f.o.says("Rent: recurring payment created"));
    assert!(f.has_the_keys(f.o.state.keys));
    assert!(f.is_empty_as_of(today()));
    assert_eq!(s.day.get_untracked(), "1");
    // And pressed again, on the recurring tab, nothing more.
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
}

#[test]
fn a_chain_an_end_and_a_hypothetical_payment_send_what_the_qml_sent() {
    let mut f = Form::new(Panel::Rules);
    let s = f.s();
    f.click("+ new");
    // A chain, by "+ stop".
    f.fill(&with(|t| {
        t.description = "Card top-up".into();
        t.amount = "100".into();
        t.to = Some(GROCERIES);
        t.day = "15".into();
    }));
    f.click("+ stop");
    f.click("+ stop");
    assert_eq!(s.stops.get_untracked().len(), 2);
    assert_eq!(
        f.o.texts().iter().filter(|(text, _)| text == "via").count(),
        2
    );
    // Each stop's row holds what it was made with: they are made again,
    // chosen, as the pickers would choose them.
    s.stops.set(Vec::new());
    s.add_stop(Some(SAVINGS), "");
    s.add_stop(Some(CARD), "99.50");
    f.sync();
    assert!(f.o.says("NEW RECURRING CHAIN"));
    assert!(f.o.says("Create 3 payments"));
    assert!(f.o.says("Current → Savings → Card → Groceries"));
    assert!(f.o.says(&payments_line(2)));
    assert!(f.o.says("then sends (GBP)"));
    // No date on a stop: every leg lands on the rule's.
    assert!(!f.o.says("then on (d/M/yyyy)"));
    f.ctrl_enter();
    assert_eq!(
        f.writes(),
        [(
            "series.create_chain".to_owned(),
            json!({
                "description": "Card top-up",
                "rrule": "FREQ=MONTHLY;BYMONTHDAY=15",
                "dtstart": "2026-12-05",
                "weekend_rule": "none",
                "from_account": CURRENT,
                "hops": [
                    { "to_account": SAVINGS, "amount_minor": 10000 },
                    { "to_account": CARD, "amount_minor": 10000 },
                    { "to_account": GROCERIES, "amount_minor": 9950 },
                ],
            })
        )]
    );
    assert!(f.o.says("Card top-up: 3 recurring payments created"));

    // Ending on a date, typed as the window writes one.
    f.click("+ new");
    f.fill(&with(|t| {
        t.ends = Ends::OnDate;
        t.end_on = "30/6/2027".into();
    }));
    assert!(f.o.says("last payment"));
    f.ctrl_enter();
    assert_eq!(f.writes()[1].1["until_on"], "2027-06-30");

    // After N payments: the last one's slot, asked of the core with no
    // weekend rule, the slot's and not its moved date.
    f.click("+ new");
    f.fill(&with(|t| {
        t.ends = Ends::After;
        t.count = "3".into();
        t.weekend = Weekend::Later;
    }));
    // The 1st of January, February and March.
    assert!(f.o.says("last one falls on 1/3/2027"));
    let asked = f.previews();
    assert!(
        asked.contains(
            &json!({ "rrule": "FREQ=MONTHLY;BYMONTHDAY=1", "dtstart": "2026-12-05",
                                "count": 3, "weekend_rule": "none" })
        ),
        "{asked:?}"
    );
    f.ctrl_enter();
    assert_eq!(f.writes()[2].1["until_on"], "2027-03-01");
    assert_eq!(f.writes()[2].1["weekend_rule"], "after");

    // A hypothetical payment, from a scenario: headed so, in purple, and
    // made in that scenario.
    f.snackbars_go();
    f.o.state.new_hypothetical(Hypothetical {
        scenario_id: 9,
        name: "Cheaper flat".into(),
    });
    f.sync();
    assert_eq!(
        f.o.state.panel.get_untracked(),
        Panel::Series(SeriesFrom::Scenario)
    );
    let header = "HYPOTHETICAL PAYMENT — only in “Cheaper flat”";
    let at = f.o.text(header);
    assert_eq!(f.o.drawn_in(at), token(PURPLE));
    assert!(!f.o.says("NEW RECURRING PAYMENT"));
    f.fill(&rent());
    f.ctrl_enter();
    let sent = f.writes()[3].1.clone();
    assert_eq!(sent["scenario_id"], 9);
    assert_eq!(sent["description"], "Rent");
    assert_eq!(
        sent["postings"][0],
        json!({ "account_id": CURRENT, "amount_minor": -90000, "role": "primary" })
    );
    assert!(f.o.says("Rent: added to “Cheaper flat”"));
    // "+ new" then makes the book's own again: the scenario is dropped.
    f.o.state.show(Destination::Rules);
    f.click("+ new");
    assert!(f.o.says("NEW RECURRING PAYMENT"));
    assert_eq!(s.scenario.get_untracked(), None);
    f.fill(&rent());
    f.ctrl_enter();
    assert!(f.writes()[4].1.get("scenario_id").is_none());
    // Opened from the scenarios with no scenario named: nothing is made.
    f.o.state.open(Panel::Series(SeriesFrom::Scenario));
    f.fill(&rent());
    assert!(f.o.says("HYPOTHETICAL PAYMENT"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 5);
}

#[test]
fn create_waits_for_an_end_that_is_a_date_not_before_the_start() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    f.fill(&with(|t| {
        t.ends = Ends::OnDate;
        t.end_on = "31/2/2027".into();
    }));
    // Not a date: said under the field once entered, and nothing is sent,
    // where the QML sent no end at all.
    f.focus(s.inputs.end_on, s.end_on);
    f.press(NamedKey::Enter);
    assert!(f.o.says(crate::kit::date::NOT_A_DATE));
    f.ctrl_enter();
    f.click("Create");
    assert!(f.writes().is_empty());
    // The press on Create, which is off, gave the keys to the window.
    f.focus(s.inputs.description, s.description);
    // Before the start: the hint, and nothing sent.
    s.end_on.set("4/12/2026".into());
    f.sync();
    assert!(f.o.says(END_BEFORE));
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    // On the start, monthly on its day: made, ending there.
    batch(|| {
        s.day.set("5".into());
        s.end_on.set("5/12/2026".into());
    });
    f.sync();
    assert!(!f.o.says(END_BEFORE));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.writes()[0].1["until_on"], "2026-12-05");
}

#[test]
fn the_dates_are_asked_again_as_the_rule_changes_and_a_custom_rule_once_typing_pauses() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    let asked = |f: &Form| f.previews().len();
    assert_eq!(asked(&f), 1, "as it opens");
    f.click("weekly");
    assert_eq!(asked(&f), 2);
    assert_eq!(f.previews()[1]["rrule"], "FREQ=WEEKLY;BYDAY=MO");
    // The weekdays, Mon to Sun.
    for label in Weekday::ALL.map(Weekday::label) {
        assert!(f.o.says(label), "{label}");
    }
    f.click("Fri");
    assert_eq!(f.previews()[2]["rrule"], "FREQ=WEEKLY;BYDAY=FR");
    f.click("move earlier");
    assert_eq!(f.previews()[3]["weekend_rule"], "before");
    // The start typed: asked from it, and it no longer follows today.
    f.focus(s.inputs.start, s.start);
    f.type_in("2027-01-04");
    assert_eq!(f.previews().last().unwrap()["dtstart"], "2027-01-04");
    assert!(!s.follows_today());
    let before = asked(&f);
    // Something else changed: nothing asked.
    f.focus(s.inputs.amount, s.amount);
    f.type_in("12");
    assert_eq!(asked(&f), before);
    // A custom rule: asked once typing pauses, for what is typed then.
    f.click("custom…");
    assert!(f.o.says("RRULE (RFC 5545)"));
    let before = asked(&f);
    f.focus(s.inputs.custom, s.custom);
    f.type_in("FREQ=DAILY");
    assert_eq!(asked(&f), before, "not at each key");
    f.o.ui
        .tick(Instant::now() + PAUSE + Duration::from_millis(20));
    f.sync();
    assert_eq!(asked(&f), before + 1);
    assert_eq!(f.previews().last().unwrap()["rrule"], "FREQ=DAILY");
    // A rule the core refuses: no dates, in amber, and its words on the
    // status line, and none in the header.
    f.type_in(";X=1");
    f.o.ui
        .tick(Instant::now() + PAUSE + Duration::from_millis(20));
    f.sync();
    assert!(f.o.says(NO_DATES));
    let at = f.o.text(NO_DATES);
    assert_eq!(f.o.drawn_in(at), token(WARN_AMBER));
    let refusal = s
        .preview
        .get_untracked()
        .and_then(|preview| preview.answer.err())
        .expect("refused");
    assert!(refusal.starts_with("bad recurrence rule"), "{refusal}");
    assert!(f.o.says(&refusal));
    assert_eq!(f.o.state.core.error.get_untracked(), "");
    // Hidden, nothing is asked; shown again, the dates are.
    f.click("overview");
    let before = asked(&f);
    f.o.state.today.set(day(2026, 12, 6));
    f.sync();
    assert_eq!(asked(&f), before);
    f.o.state.new_recurring();
    f.sync();
    assert_eq!(asked(&f), before + 1);
}

#[test]
fn the_start_follows_today_until_one_is_typed_and_again_after_create_or_cancel() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    let today = f.o.state.today;
    assert_eq!(s.start.get_untracked(), "5/12/2026");
    today.set(day(2026, 12, 6));
    f.sync();
    assert_eq!(s.start.get_untracked(), "6/12/2026");
    assert_eq!(f.previews().last().unwrap()["dtstart"], "2026-12-06");
    // Typed: it stays as the date turns.
    f.focus(s.inputs.start, s.start);
    f.type_in("1/1/2027");
    today.set(day(2026, 12, 7));
    f.sync();
    assert_eq!(s.start.get_untracked(), "1/1/2027");
    // Cancel: following today again.
    f.click("Cancel");
    assert!(f.is_empty_as_of(day(2026, 12, 7)));
    f.click("+ new");
    s.start.set("1/1/2027".into());
    f.fill(&with(|t| t.start = "1/1/2027".into()));
    f.ctrl_enter();
    assert_eq!(f.writes()[0].1["dtstart"], "2027-01-01");
    assert!(f.is_empty_as_of(day(2026, 12, 7)));
    today.set(day(2026, 12, 8));
    f.sync();
    assert_eq!(s.start.get_untracked(), "8/12/2026");
}

#[test]
fn ctrl_enter_creates_only_while_create_may_be_pressed_and_enter_keeps_its_jobs() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    // Not complete: nothing sent, and Ctrl+Enter enters no field.
    f.fill(&rent());
    f.focus(s.inputs.day, s.day);
    f.type_in("40");
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    assert!(!f.o.says(NOT_A_DAY), "Ctrl+Enter entered the day");
    f.press(NamedKey::Enter);
    assert!(f.o.says(NOT_A_DAY), "a plain Enter enters it");
    // Complete, from TO with its list open and the arrows on another
    // account: what TO holds is made, and no row is taken.
    s.day.set("1".into());
    f.sync();
    f.focus(s.inputs.to, s.description);
    f.press(NamedKey::ArrowDown);
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.writes()[0].1["postings"][1]["account_id"], RENT);
}

#[test]
fn the_cursor_is_in_the_description_when_the_form_opens_unless_a_field_of_it_has_it() {
    let mut f = Form::new(Panel::Rules);
    let s = f.s();
    assert!(!f.has_the_keys(s.inputs.description));
    f.click("+ new");
    assert!(f.has_the_keys(s.inputs.description));
    f.focus(s.inputs.amount, s.amount);
    f.click("graph");
    f.o.state.new_recurring();
    assert!(
        f.has_the_keys(s.inputs.description),
        "the tab took the keys"
    );
    // Shown again while the amount still has them: they stay there.
    f.focus(s.inputs.amount, s.amount);
    f.o.state.show(Destination::Rules);
    f.sync();
    f.o.state.new_recurring();
    assert!(f.has_the_keys(s.inputs.amount));
}

#[test]
fn a_half_typed_series_is_there_again_after_another_tab_and_empty_after_cancel() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    f.type_in("Gym");
    f.focus(s.inputs.amount, s.amount);
    f.type_in("35");
    f.click("+ stop");
    f.click("on a date");
    f.click("weekly");
    f.click("Fri");
    f.click("move later");
    for tab in ["graph", "overview", "+ payment"] {
        f.click(tab);
        f.o.state.new_recurring();
        f.sync();
    }
    assert_eq!(s.description.get_untracked(), "Gym");
    assert_eq!(s.amount.get_untracked(), "35");
    assert_eq!(s.stops.get_untracked().len(), 1);
    assert_eq!(s.ends.get_untracked(), Ends::OnDate);
    assert_eq!(
        (
            s.preset.get_untracked(),
            s.weekday.get_untracked(),
            s.weekend.get_untracked()
        ),
        (Preset::Weekly, Weekday::Fri, Weekend::Later)
    );
    assert!(f.o.says("NEW RECURRING CHAIN"));
    assert!(f.o.says("last payment"));
    // Cancel empties all of it, the choices too, and goes back to the
    // recurring tab.
    f.click("Cancel");
    assert_eq!(f.o.state.panel.get_untracked(), Panel::Rules);
    assert!(f.is_empty_as_of(today()));
    f.click("+ new");
    assert!(f.o.says("NEW RECURRING PAYMENT"));
    assert!(!f.o.says("last payment"));
    assert!(!f.o.says("Mon"), "monthly again, with no weekdays");
    assert!(f.writes().is_empty());
}

#[test]
fn while_a_write_is_in_flight_the_chips_plus_stop_and_remove_do_nothing() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    f.click("+ stop");
    assert_eq!(s.stops.get_untracked().len(), 1);
    s.saving.set(true);
    f.sync();
    f.click("remove");
    f.click("+ stop");
    f.click("weekly");
    assert_eq!(s.stops.get_untracked().len(), 1);
    assert_eq!(s.preset.get_untracked(), Preset::MonthlyDay);
    // Once it is answered, they do again.
    s.saving.set(false);
    f.sync();
    f.click("remove");
    assert!(s.stops.get_untracked().is_empty());
}

#[test]
fn the_dates_are_asked_up_to_an_end_on_a_date_and_one_before_the_first_sends_nothing() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    f.fill(&with(|t| {
        t.ends = Ends::OnDate;
        t.end_on = "20/12/2026".into();
    }));
    // Asked with the end: no date is left, so none shows, and nothing is
    // sent.
    assert_eq!(f.previews().last().unwrap()["until_on"], "2026-12-20");
    assert!(f.o.says(NO_DATES));
    f.ctrl_enter();
    assert!(f.writes().is_empty());
    // Past the third: those three, and made, ending there.
    s.end_on.set("15/3/2027".into());
    f.sync();
    assert_eq!(f.previews().last().unwrap()["until_on"], "2027-03-15");
    assert!(f.o.says("next: 1/1/2027   1/2/2027   1/3/2027"));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
    assert_eq!(f.writes()[0].1["until_on"], "2027-03-15");
}

#[test]
fn a_custom_rule_that_says_count_is_never_asked_of_the_core_nor_sent() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    let before = f.previews().len();
    f.fill(&with(|t| {
        t.preset = Preset::Custom;
        t.custom = "FREQ=MONTHLY;BYMONTHDAY=1;count=3".into();
    }));
    f.o.ui
        .tick(Instant::now() + PAUSE + Duration::from_millis(20));
    f.sync();
    assert_eq!(f.previews().len(), before, "{:?}", f.previews());
    // No dates, and the hint in amber beside Create, which sends nothing.
    assert!(f.o.says(NO_DATES));
    let hint = f.o.text(NO_COUNT);
    assert_eq!(f.o.drawn_in(hint), token(WARN_AMBER));
    f.ctrl_enter();
    f.click("Create");
    assert!(f.writes().is_empty());
    // Without it, the rule is asked, once the typing pauses, and made.
    f.focus(s.inputs.custom, s.custom);
    f.type_in("FREQ=MONTHLY;BYMONTHDAY=1");
    f.o.ui
        .tick(Instant::now() + PAUSE + Duration::from_millis(20));
    f.sync();
    assert_eq!(
        f.previews().last().unwrap()["rrule"],
        "FREQ=MONTHLY;BYMONTHDAY=1"
    );
    assert!(!f.o.says(NO_COUNT));
    f.ctrl_enter();
    assert_eq!(f.writes().len(), 1);
}

#[test]
fn a_refusal_is_said_on_the_status_line_in_amber_and_what_is_typed_stays() {
    let mut f = Form::new(Panel::Rules);
    f.click("+ new");
    let s = f.s();
    f.refusing.set(true);
    let typed = with(|t| {
        t.preset = Preset::Custom;
        t.custom = "FREQ=WEEKLY;INTERVAL=3;BYDAY=TU".into();
    });
    f.fill(&typed);
    f.ctrl_enter();
    let said = "no such account: 3";
    assert_eq!(s.said.get_untracked(), Some(Said::error(said)));
    // In amber on the status line, and in the header's error line.
    let shown: Vec<_> =
        f.o.texts()
            .into_iter()
            .filter(|(text, _)| text == said)
            .collect();
    assert_eq!(shown.len(), 2);
    let line = shown
        .iter()
        .map(|(_, at)| *at)
        .max_by_key(|at| at.y)
        .unwrap();
    assert_eq!(f.o.drawn_in(line), token(WARN_AMBER));
    assert_eq!(
        f.o.state.panel.get_untracked(),
        Panel::Series(SeriesFrom::Rules)
    );
    assert_eq!(untrack(|| s.typed()).custom, typed.custom);
    assert_eq!(untrack(|| s.typed()).description, "Rent");
    assert!(!s.saving.get_untracked());
    // Anything typed clears it.
    f.focus(s.inputs.amount, s.amount);
    f.type_in("1");
    assert_eq!(s.said.get_untracked(), None);
    // No core: the window's words.
    f.o.state.attach(Core::none(f.o.state.core));
    f.ctrl_enter();
    assert_eq!(
        s.said.get_untracked(),
        Some(Said::error("the ledger core is not running"))
    );
}

/// The window over the fake core process `program`, on the form for a new
/// recurring payment, filled in with the rent, the dates of its rule given
/// by hand, for the fake answers none, and the keys in the description.
fn over_the_fake(program: std::process::Command) -> Open {
    let mut o = Open::over_the_fake(program, Panel::Rules);
    let state = o.state;
    // The fake knows no accounts: these are given by hand.
    state.loaded.update(|loaded| {
        loaded.balances = Some(balances_answer());
        loaded.currencies = Some(currencies_answer());
    });
    let s = state.series;
    state.new_recurring();
    batch(|| {
        s.description.set("Rent".into());
        s.amount.set("900".into());
        s.from.set(Some(CURRENT));
        s.to.set(Some(RENT));
    });
    o.ui.update();
    heard_all(state);
    let rule = RuleKey {
        rrule: "FREQ=MONTHLY;BYMONTHDAY=1".into(),
        start: today(),
        weekend: Weekend::Leave,
        until: None,
    };
    s.preview.set(Some(previewed(&rule)));
    o.ui.update();
    s.inputs.description.focus();
    o.ui.update();
    o
}

#[test]
fn while_a_write_waits_a_second_create_sends_nothing() {
    // The fake core process, whose answers come only when this thread
    // lets them in.
    let scratch = scratch("series-twice");
    let mut o = over_the_fake(crate::core::tests::fake_program(&scratch));
    let (state, s) = (o.state, o.state.series);
    // Ctrl+Enter, the button, and Ctrl+Enter again, before any answer.
    o.key(NamedKey::Enter, CTRL);
    assert!(s.saving.get_untracked());
    assert!(o.says("Creating…"));
    let button = o.text("Creating…");
    o.click(button);
    // A press on the button, which is off, gives the keys to the window:
    // back to the description, for the form to hear the next.
    s.inputs.description.focus();
    o.ui.update();
    o.key(NamedKey::Enter, CTRL);
    heard_all(state);
    assert!(!s.saving.get_untracked());
    assert_eq!(
        scratch.methods(|method| method.starts_with("series.create")),
        ["series.create"]
    );
    assert_eq!(state.panel.get_untracked(), Panel::Rules);
}

#[test]
fn when_the_core_stops_mid_write_the_series_stays_and_the_form_says_to_check() {
    // A core that holds every write unanswered, and ends at `die`.
    let scratch = scratch("series-stopped");
    let mut o = over_the_fake(holding(&scratch, "series.create*"));
    let (state, s) = (o.state, o.state.series);
    let create = o.text("Create");
    o.click(create);
    assert!(s.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !s.saving.get_untracked()
    });
    assert_eq!(
        s.said.get_untracked(),
        Some(Said::error(Write::Series.stopped()))
    );
    assert!(o.says(Write::Series.stopped()));
    assert_eq!(
        state.panel.get_untracked(),
        Panel::Series(SeriesFrom::Rules)
    );
    assert_eq!(s.amount.get_untracked(), "900");
}

// ---- over a book ----

/// The window over a throwaway book, seeded as the pictures' is, on the
/// recurring tab, as of 5/12/2026.
struct Booked {
    o: Open,
    book: Rc<RefCell<Book>>,
    _scratch: Scratch,
}

impl Booked {
    fn new(name: &str) -> Booked {
        let scratch = scratch(name);
        let file = scratch.0.join("book.db");
        let mut book = Book::open(file.to_str().unwrap()).unwrap();
        seed(&mut book).unwrap();
        let book = Rc::new(RefCell::new(book));
        let answering = book.clone();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            install();
            let state = AppState::new(Some(named_book()), today());
            state.attach(Core::local(state.core, move |method, params| {
                answering
                    .borrow_mut()
                    .call(method, params)
                    .map_err(|e| json!({ "code": e.code, "message": e.message }))
            }));
            state.follow_book();
            state.open(Panel::Rules);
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

    fn id(&self, name: &str) -> i64 {
        self.call("account.balances", json!({ "as_of": "2026-12-05" }))
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["name"] == name)
            .and_then(|account| account["account_id"].as_i64())
            .unwrap_or_else(|| panic!("no account {name}"))
    }

    /// The recurring payments of `description`, as series.list has them.
    fn series(&self, description: &str) -> Vec<Value> {
        self.call("series.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["description"] == description)
            .cloned()
            .collect()
    }

    /// The days `description` is paid on in the year's projection, with
    /// the scenarios `on`: each occurrence's slot and value date.
    fn projected(&self, description: &str, on: &[i64]) -> Vec<(String, String)> {
        let answer = self.call(
            "forecast.project",
            json!({ "as_of": "2026-12-05", "horizon": "2028-12-31", "scenarios": on }),
        );
        let mut days: Vec<(String, String)> = answer["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["description"] == description)
            .map(|row| {
                (
                    row["occurrence_on"].as_str().unwrap_or_default().to_owned(),
                    row["value_on"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        days.sort();
        days.dedup();
        days
    }

    /// Opens the form by "+ new" and fills it in.
    fn fill(&mut self, typed: &Typed) {
        let s = self.o.state.series;
        self.o.state.new_recurring();
        batch(|| {
            s.description.set(typed.description.clone());
            s.amount.set(typed.amount.clone());
            s.preset.set(typed.preset);
            s.day.set(typed.day.clone());
            s.weekday.set(typed.weekday);
            s.custom.set(typed.custom.clone());
            s.start.set(typed.start.clone());
            s.from.set(typed.from);
            s.to.set(typed.to);
            s.ends.set(typed.ends);
            s.end_on.set(typed.end_on.clone());
            s.count.set(typed.count.clone());
            s.weekend.set(typed.weekend);
            for stop in &typed.stops {
                s.add_stop(stop.account, &stop.amount);
            }
        });
        self.o.ui.update();
        s.inputs.description.focus();
        self.o.ui.update();
    }

    fn ctrl_enter(&mut self) {
        self.o.key(NamedKey::Enter, CTRL);
    }
}

#[test]
fn a_series_created_shows_in_the_list_and_the_31st_lands_on_the_last_day_of_a_shorter_month() {
    let mut b = Booked::new("series-book-31st");
    let (current, rent) = (b.id("Current"), b.id("Rent"));
    b.fill(&Typed {
        description: "Flat".into(),
        amount: "900".into(),
        day: "31".into(),
        from: Some(current),
        to: Some(rent),
        ..Typed::new(today())
    });
    b.ctrl_enter();
    b.ctrl_enter();
    let made = b.series("Flat");
    assert_eq!(made.len(), 1, "made once: {made:?}");
    assert_eq!(
        made[0]["rrule"],
        "FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1"
    );
    assert_eq!(made[0]["dtstart"], "2026-12-05");
    assert_eq!(made[0]["scenario_id"], Value::Null);
    let days: Vec<String> = b
        .projected("Flat", &[])
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(
        &days[..6],
        [
            "2026-12-31",
            "2027-01-31",
            "2027-02-28",
            "2027-03-31",
            "2027-04-30",
            "2027-05-31"
        ]
    );
    assert!(days.contains(&"2028-02-29".to_owned()));
    // Every month has one: 25 from December 2026 to December 2028.
    assert_eq!(days.len(), 25);
    assert_eq!(b.o.state.panel.get_untracked(), Panel::Rules);
}

#[test]
fn a_chain_created_is_a_recurring_payment_for_each_leg_on_the_rules_dates() {
    let mut b = Booked::new("series-book-chain");
    let (current, savings, card, groceries) = (
        b.id("Current"),
        b.id("Savings"),
        b.id("Card"),
        b.id("Groceries"),
    );
    b.fill(&Typed {
        description: "Top-up".into(),
        amount: "100".into(),
        day: "15".into(),
        from: Some(current),
        to: Some(groceries),
        stops: vec![stop(0, Some(savings), ""), stop(1, Some(card), "99.50")],
        ..Typed::new(today())
    });
    b.ctrl_enter();
    let legs = b.series("Top-up");
    assert_eq!(legs.len(), 3, "{legs:?}");
    assert!(legs.iter().all(|leg| leg["chain_id"] == legs[0]["id"]));
    let amounts: Vec<i64> = legs
        .iter()
        .map(|leg| leg["amount_minor"].as_i64().unwrap())
        .collect();
    assert_eq!(amounts, [-10000, -10000, -9950]);
    let days = b.projected("Top-up", &[]);
    assert_eq!(days[0], ("2026-12-15".to_owned(), "2026-12-15".to_owned()));
    assert!(days.contains(&("2027-01-15".to_owned(), "2027-01-15".to_owned())));
}

#[test]
fn an_end_on_a_date_and_after_n_payments_bound_the_projection() {
    let mut b = Booked::new("series-book-ends");
    let (current, savings) = (b.id("Current"), b.id("Savings"));
    let base = Typed {
        amount: "10".into(),
        day: "28".into(),
        from: Some(current),
        to: Some(savings),
        ..Typed::new(today())
    };
    b.fill(&Typed {
        description: "Until June".into(),
        ends: Ends::OnDate,
        end_on: "30/6/2027".into(),
        ..base.clone()
    });
    b.ctrl_enter();
    let days = b.projected("Until June", &[]);
    assert_eq!(days.len(), 7, "December to June: {days:?}");
    assert_eq!(days.last().unwrap().0, "2027-06-28");
    assert_eq!(b.series("Until June")[0]["until_on"], "2027-06-30");
    // After 60: more than the core answers at once, asked in turns.
    b.fill(&Typed {
        description: "Five years".into(),
        ends: Ends::After,
        count: "60".into(),
        ..base
    });
    assert!(b.o.says("last one falls on 28/11/2031"));
    b.ctrl_enter();
    let made = b.series("Five years");
    assert_eq!(made[0]["until_on"], "2031-11-28");
}

#[test]
fn a_weekend_rule_moves_the_value_date_only() {
    let mut b = Booked::new("series-book-weekend");
    let (current, rent) = (b.id("Current"), b.id("Rent"));
    b.fill(&Typed {
        description: "Fifth".into(),
        amount: "5".into(),
        day: "5".into(),
        weekend: Weekend::Later,
        from: Some(current),
        to: Some(rent),
        ..Typed::new(today())
    });
    // 5/12/2026 is a Saturday: shown moved to the Monday, marked.
    assert!(b.o.says("next: 7/12/2026*   5/1/2027   5/2/2027   5/3/2027   5/4/2027"));
    assert!(b.o.says(MOVED));
    b.ctrl_enter();
    assert_eq!(b.series("Fifth")[0]["weekend_rule"], "after");
    let days = b.projected("Fifth", &[]);
    // Its slot stays the 5th; what moves is the day it is paid.
    assert_eq!(days[0], ("2026-12-05".to_owned(), "2026-12-07".to_owned()));
    assert_eq!(days[1], ("2027-01-05".to_owned(), "2027-01-05".to_owned()));
}

#[test]
fn a_hypothetical_payment_counts_only_while_its_scenario_is_on() {
    let mut b = Booked::new("series-book-what-if");
    let (current, rent) = (b.id("Current"), b.id("Rent"));
    let scenario = b
        .call("scenario.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "A cheaper flat")
        .and_then(|row| row["id"].as_i64())
        .unwrap();
    b.o.state.new_hypothetical(Hypothetical {
        scenario_id: scenario,
        name: "A cheaper flat".into(),
    });
    let s = b.o.state.series;
    batch(|| {
        s.description.set("Bike".into());
        s.amount.set("30".into());
        s.from.set(Some(current));
        s.to.set(Some(rent));
    });
    b.o.ui.update();
    assert!(b.o.says("HYPOTHETICAL PAYMENT — only in “A cheaper flat”"));
    s.inputs.description.focus();
    b.o.ui.update();
    b.ctrl_enter();
    assert_eq!(b.series("Bike")[0]["scenario_id"], scenario);
    assert!(b.projected("Bike", &[]).is_empty());
    assert_eq!(b.projected("Bike", &[scenario])[0].0, "2027-01-01");
    assert!(b.o.says("Bike: added to “A cheaper flat”"));
}

/// Where the form's parts are at the window's first size, at scales 1 and
/// 1.25: the monthly form as "+ new" opens it fits under the tabs, with its
/// presets on one row and nothing past its box's right edge; a custom rule
/// with two stops and an end after N is taller, and its box scrolls. The
/// numbers are printed for whoever runs this test with `--nocapture`.
#[test]
fn the_monthly_form_fits_the_window_at_its_first_size_and_a_taller_one_scrolls() {
    for scale in [1.0, 1.25] {
        // The stand-in's book, kept as long as the window, and removed
        // after it.
        let dir = Rc::new(scratch("series-fits"));
        let kept = dir.clone();
        let mut o = Open::built(scale, WIDTH, HEIGHT, move || {
            install();
            let (state, _) = stand_in(Rc::new(Cell::new(false)), &kept);
            state.new_recurring();
            (state, root(state))
        });
        let px = |logical: f64| (logical * scale).round() as i32;
        let edge = px(f64::from(WIDTH)) - px(14.0);
        let foot = px(f64::from(HEIGHT)) - px(14.0);
        let presets: Vec<RectI> = Preset::ALL.map(|p| o.text(p.label())).to_vec();
        assert!(
            presets.iter().all(|at| at.y == presets[0].y),
            "at {scale}: {presets:?}"
        );
        let create = o.text("Create");
        let title = o.text("NEW RECURRING PAYMENT");
        assert!(create.y + create.height <= foot, "at {scale}: {create:?}");
        for (text, at) in o.texts() {
            assert!(at.x + at.width <= edge, "at {scale}: {text:?} at {at:?}");
        }
        println!(
            "monthly at {scale}: title at {}, presets at {}, Create at {}..{}, the window's foot at {foot}",
            title.y,
            presets[0].y,
            create.y,
            create.y + create.height
        );
        // Taller: a custom rule, two stops and an end after N.
        let s = o.state.series;
        batch(|| {
            s.preset.set(Preset::Custom);
            s.custom.set("FREQ=MONTHLY;BYMONTHDAY=15".into());
            s.ends.set(Ends::After);
            s.from.set(Some(CURRENT));
            s.to.set(Some(GROCERIES));
            s.add_stop(Some(SAVINGS), "");
            s.add_stop(Some(CARD), "");
        });
        o.sync();
        let create = o.text("Create 3 payments");
        let falls = o.text("last one falls on 15/11/2027");
        println!(
            "tallest at {scale}: Create at {}..{}, the window's foot at {foot}",
            create.y,
            create.y + create.height
        );
        for (text, at) in o.texts() {
            assert!(at.x + at.width <= edge, "at {scale}: {text:?} at {at:?}");
        }
        assert!(falls.x + falls.width <= edge);
        // Past the window's foot, and the wheel over the form's box
        // scrolls it there.
        assert!(create.y + create.height > foot, "at {scale}: {create:?}");
        let over = o.text("on a weekend:");
        o.wheel(over, 10.0);
        let create = o.text("Create 3 payments");
        assert!(
            create.y + create.height <= foot,
            "at {scale}, scrolled: {create:?}"
        );
    }
}
