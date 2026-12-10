//! The payments register: what it makes of `txn.browse` and `txn.context`
//! (`model`), read from what a throwaway book answers through
//! `minka_ledger::Book`, and the register itself in a window with no GPU
//! over such a book, which writes down what it is asked, over a stand-in
//! core, and over the fake core process.

use super::model::*;
use super::*;
use crate::core::tests::{Scratch, book as named_book, quoted, scratch, scripted};
use crate::core::{Core, answered_by};
use super::editor::model::{DELETE, DELETE_ARMED, DELETE_METHOD};
use super::thread::model::{UNLINK, UNLINK_ARMED, UNLINK_METHOD};
use crate::frame::tests::{CTRL, NONE, Open, Throwaway, quads, token};
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::tip::{INSET, card_at};
use crate::model::reply::{Stored, Touched};
use crate::model::tests::scales as scales_of;
pub(super) use crate::shot::payment;
use crate::shot::{MorePayments, WEEKLY_SHOPS, account_in, more_payments_in};
use crate::state::tests::{Asked, asked_for, heard_all};
use crate::theme::{RED, TEXT, TEXT_FAINT, WARN_AMBER, install};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use anti_webui_md3e::icons;
use chrono::NaiveDate;
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::cell::Cell;

/// The day the tests are as of.
pub(super) fn today() -> NaiveDate {
    day(2026, 12, 5)
}

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("EUR", 2)])
}

/// A throwaway book, seeded as the pictures' is, with the payments the
/// register's pictures add ([`more_payments_in`]), written straight to the
/// book.
pub(super) fn booked(name: &str) -> (Throwaway, MorePayments) {
    let t = Throwaway::seeded(name);
    let made = more_payments_in(&mut |method: &str, params: Value| {
        t.book
            .borrow_mut()
            .call(method, params)
            .map_err(|e| e.message)
    })
    .unwrap();
    (t, made)
}

/// Every payment `t` has, as the register lists them, newest first.
pub(super) fn every(t: &Throwaway) -> Vec<Txn> {
    reply::browse(&t.call(reply::BROWSE, json!({ "limit": 500 })))
        .unwrap()
        .rows
}

fn ids(rows: &[Txn]) -> Vec<i64> {
    rows.iter().map(|row| row.id).collect()
}

/// The id of the one payment of `t` described as `description`.
pub(super) fn id_of(t: &Throwaway, description: &str) -> i64 {
    let found: Vec<i64> = every(t)
        .iter()
        .filter(|txn| txn.description == description)
        .map(|txn| txn.id)
        .collect();
    assert_eq!(found.len(), 1, "{description}: {found:?}");
    found[0]
}

/// The id of the account of `t` named `name`.
pub(super) fn account(t: &Throwaway, name: &str) -> i64 {
    account_in(&mut |method: &str, params: Value| Ok(t.call(method, params)), name)
        .unwrap_or_else(|why| panic!("{why}"))
}

/// How many payments the seeded book has: ten, and the opening balances of
/// the four accounts that have one.
const SEEDED: usize = 14;

/// The seeded book with shops added, one a day back from 30/11/2026,
/// "Shop 0" on: 300 payments.
fn three_hundred(name: &str) -> Throwaway {
    let t = Throwaway::seeded(name);
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let last = day(2026, 11, 30);
    for i in 0..(300 - SEEDED) as u64 {
        let on = crate::today::iso(last - chrono::Days::new(i));
        t.call(
            "txn.create",
            payment(&on, &format!("Shop {i}"), current, groceries, 100 + i as i64),
        );
    }
    assert_eq!(every(&t).len(), 300);
    t
}

/// What a page is asked with, as the register asks it.
fn page(offset: usize, limit: usize) -> Value {
    json!({ "offset": offset, "limit": limit })
}

// ---- the readers, over what a book answers ----

#[test]
fn the_readers_read_what_a_book_answers_to_browse_context_and_update() {
    let (t, made) = booked("payments-reader");
    let answer = t.call(reply::BROWSE, json!({ "offset": 0, "limit": 60 }));
    let browsed = reply::browse(&answer).unwrap();
    // The seeded book's, the weekly shops, the two linked, the conversion
    // and the three from the market.
    assert_eq!(browsed.total, (SEEDED + WEEKLY_SHOPS + 2 + 1 + 3) as i64);
    assert_eq!((browsed.offset, browsed.limit), (0, 60));
    assert_eq!(browsed.rows.len(), 60);
    // Newest first, and on one day the last made first.
    let first: Vec<(&str, NaiveDate)> = browsed.rows[..7]
        .iter()
        .map(|row| (row.description.as_str(), row.occurred_on))
        .collect();
    assert_eq!(
        first,
        [
            ("Card payment", day(2026, 12, 20)),
            ("Weekly shop", day(2026, 12, 9)),
            ("Bakery", day(2026, 12, 4)),
            ("Coffee in Lisbon", day(2026, 12, 3)),
            ("Cheese shop", day(2026, 12, 2)),
            ("Butcher", day(2026, 12, 2)),
            ("Market stall", day(2026, 12, 2)),
        ]
    );
    let cheese = &browsed.rows[4];
    assert_eq!(cheese.id, made.cheese);
    assert_eq!(cheese.payee, None);
    assert_eq!(cheese.links, 0);
    assert_eq!(
        cheese
            .postings
            .iter()
            .map(|leg| (leg.account.as_str(), leg.kind.as_str(), leg.currency.as_str(), leg.amount_minor))
            .collect::<Vec<_>>(),
        [("Current", "asset", "GBP", -930), ("Groceries", "expense", "GBP", 930)]
    );
    // The two linked say so.
    let linked: Vec<(&str, i64)> = browsed
        .rows
        .iter()
        .filter(|row| row.links > 0)
        .map(|row| (row.description.as_str(), row.links))
        .collect();
    assert_eq!(linked, [("Card paid off", 1), ("From savings", 1)]);
    // A conversion has legs of its own, which its words leave out: what
    // left, in its currency, and the route across the two.
    let conversion = browsed
        .rows
        .iter()
        .find(|row| row.description == "To the travel card")
        .unwrap();
    assert!(conversion.postings.len() > 2, "{conversion:?}");
    assert!(conversion.postings.iter().any(|leg| leg.kind == "conversion"));
    assert_eq!(
        ends(&conversion.postings)
            .iter()
            .map(|leg| leg.account.as_str())
            .collect::<Vec<_>>(),
        ["Current", "Travel card"]
    );
    assert_eq!(money(&conversion.postings, &scales()), "100.00 GBP");
    assert_eq!(
        route(&conversion.postings),
        "Current → Travel card (GBP>EUR)"
    );
    assert_eq!(money(&cheese.postings, &scales()), "9.30 GBP");
    assert_eq!(route(&cheese.postings), "Current → Groceries");
    // What the card paid off did to each account.
    let paid_off = id_of(&t, "Card paid off");
    let context = reply::context(&t.call(reply::CONTEXT, json!({ "id": paid_off }))).unwrap();
    assert_eq!((context.id, context.occurred_on), (paid_off, day(2026, 11, 25)));
    let card = context.legs.iter().find(|leg| leg.account == "Card").unwrap();
    assert_eq!(
        (card.kind.as_str(), card.currency.as_str(), card.amount_minor, card.before_minor, card.after_minor),
        ("liability", "GBP", 12_000, -12_000, 0)
    );
    assert_eq!(context.legs.len(), 2);
    // What an edit stores, as `txn.update` answers it.
    let stored = reply::stored(&t.call(
        reply::UPDATE,
        json!({ "id": made.cheese, "description": "Fromagerie" }),
    ))
    .unwrap();
    assert_eq!(
        (stored.id, stored.occurred_on, stored.description.as_str()),
        (made.cheese, day(2026, 12, 2), "Fromagerie")
    );
    assert_eq!(stored.postings, cheese.postings);
}

#[test]
fn an_answer_that_is_not_what_was_asked_is_unreadable() {
    for (read, answer) in [
        (reply::browse(&json!([])).err(), "browse"),
        (reply::browse(&json!({ "rows": [{ "id": 1 }], "total": 1, "offset": 0, "limit": 60 })).err(), "row"),
        (reply::context(&json!({ "id": 1 })).err(), "context"),
        (reply::stored(&json!({ "id": "1" })).err(), "stored"),
    ] {
        assert!(read.is_some(), "{answer}");
    }
    let why = reply::browse(&json!([])).unwrap_err();
    assert_eq!(why.method, reply::BROWSE);
}

// ---- what the register makes of them ----

#[test]
fn a_page_is_asked_with_the_search_trimmed_and_the_account_when_there_are_some() {
    assert_eq!(browse_params("", None, 0, 60), page(0, 60));
    assert_eq!(browse_params("   ", None, 60, 60), page(60, 60));
    assert_eq!(
        browse_params("  shop ", None, 0, 60),
        json!({ "offset": 0, "limit": 60, "search": "shop" })
    );
    assert_eq!(
        browse_params("", Some(7), 120, 500),
        json!({ "offset": 120, "limit": 500, "account_id": 7 })
    );
    assert_eq!(
        browse_params("Tesco", Some(7), 0, 60),
        json!({ "offset": 0, "limit": 60, "search": "Tesco", "account_id": 7 })
    );
}

/// A payment of no legs, `id` on `on`.
fn bare(id: i64, on: NaiveDate) -> Txn {
    Txn {
        id,
        occurred_on: on,
        description: format!("P{id}"),
        payee: None,
        source: "manual".into(),
        links: 0,
        postings: Vec::new(),
    }
}

#[test]
fn a_page_adds_only_the_payments_not_listed_each_once() {
    let on = day(2026, 12, 1);
    let listed = vec![bare(5, on), bare(4, on)];
    let page = vec![bare(4, on), bare(3, on), bare(3, on), bare(2, on)];
    assert_eq!(ids(&fresh(&listed, page)), [3, 2]);
    assert!(fresh(&listed, vec![bare(5, on)]).is_empty());
}

/// Payment `id` ticked as [`bare`] makes it, dated `on`.
fn tick(id: i64, on: NaiveDate) -> Tick {
    Tick {
        id,
        on,
        was: Known::of(&bare(id, on)),
    }
}

#[test]
fn the_ticked_are_linked_in_date_then_id_order_whatever_order_they_were_ticked_in() {
    let ticks = [
        tick(9, day(2026, 12, 2)),
        tick(30, day(2026, 11, 25)),
        tick(3, day(2026, 12, 4)),
        tick(8, day(2026, 12, 2)),
    ];
    assert_eq!(link_order(&ticks), [30, 8, 9, 3]);
    assert_eq!(links(&ticks), [(30, 8), (8, 9), (9, 3)]);
    assert!(links(&ticks[..1]).is_empty());
    // Ticking again unticks; a tick takes its date along, and the payment
    // as it was ticked.
    let ticked = toggled(&[], &bare(4, day(2026, 1, 1)));
    let ticked = toggled(&ticked, &bare(5, day(2026, 1, 2)));
    assert_eq!(ticked.len(), 2);
    assert_eq!(toggled(&ticked, &bare(4, day(2026, 1, 1))), [tick(5, day(2026, 1, 2))]);
    // A payment moved by an edit is linked by its new date; what a look at
    // the book compares stays as it was ticked.
    let moved = redated(&ticked, &[bare(4, day(2026, 3, 1))]);
    assert_eq!(link_order(&moved), [5, 4]);
    assert_eq!(moved[0].was, Known::of(&bare(4, day(2026, 1, 1))));
}

#[test]
fn a_kept_payment_is_put_back_where_it_was_unless_the_core_lists_it() {
    let on = day(2026, 12, 1);
    let rows = vec![bare(9, on), bare(7, on), bare(6, on)];
    let kept = model::keeping(&[bare(9, on), bare(8, on), bare(7, on), bare(6, on)], 8).unwrap();
    assert_eq!(kept.at, 1);
    assert_eq!(ids(&with_kept(&rows, Some(&kept))), [9, 8, 7, 6]);
    assert!(is_kept(&rows, Some(&kept), 8));
    assert!(!is_kept(&rows, Some(&kept), 9));
    // Listed again, it is the core's row, and not kept.
    let listed = vec![bare(9, on), bare(8, on)];
    assert_eq!(ids(&with_kept(&listed, Some(&kept))), [9, 8]);
    assert!(!is_kept(&listed, Some(&kept), 8));
    // Past the end of a shorter list, at its end.
    let far = Kept { at: 40, ..kept.clone() };
    assert_eq!(ids(&with_kept(&rows, Some(&far))), [9, 7, 6, 8]);
    assert_eq!(model::keeping(&rows, 8), None);
    // Saved, it shows what is stored, and keeps its links.
    let linked = Kept {
        row: Txn { links: 2, ..kept.row.clone() },
        ..kept
    };
    let stored = Stored {
        id: 8,
        occurred_on: day(2026, 12, 3),
        description: "Fromagerie".into(),
        payee: None,
        postings: Vec::new(),
    };
    let saved = as_stored(linked, &stored);
    assert_eq!(saved.at, 1);
    assert_eq!(
        (saved.row.description.as_str(), saved.row.occurred_on, saved.row.links),
        ("Fromagerie", day(2026, 12, 3), 2)
    );
}

#[test]
fn the_card_says_red_only_for_an_asset_taken_below_zero() {
    let leg = |account: &str, kind: &str, amount: i64, before: i64, after: i64| Touched {
        account_id: 1,
        account: account.into(),
        kind: kind.into(),
        currency: "GBP".into(),
        amount_minor: amount,
        before_minor: before,
        after_minor: after,
    };
    let context = TxnContext {
        id: 1,
        occurred_on: day(2026, 12, 3),
        legs: vec![
            leg("Current", "asset", -500_000, 100_000, -400_000),
            leg("Card", "liability", -3_000, 0, -3_000),
            leg("Groceries", "expense", 503_000, 0, 503_000),
        ],
    };
    let lines = card_lines(&context, &scales());
    let said: Vec<(&str, &str, bool, &str, bool)> = lines
        .iter()
        .map(|l| (l.account.as_str(), l.span.as_str(), l.below_zero, l.moved.as_str(), l.out))
        .collect();
    assert_eq!(
        said,
        [
            ("Current", "1000.00 → -4000.00 GBP", true, "-5000.00", true),
            ("Card", "0.00 → -30.00 GBP", false, "-30.00", true),
            ("Groceries", "0.00 → 5030.00 GBP", false, "+5030.00", false),
        ]
    );
}

#[test]
fn the_card_hangs_under_its_row_inside_the_panel_and_over_it_where_there_is_no_room() {
    let room = (600.0, 400.0);
    let card_at = |at, size| card_at(at, CARD_HANG, size, room);
    // Hung from the row's left end at its foot: 2 under the row, 28 right
    // of its left end.
    assert_eq!(card_at((12.0, 98.0), (200.0, 80.0)), (40.0, 100.0));
    // 4 inside the right and the left.
    assert_eq!(card_at((472.0, 98.0), (200.0, 80.0)), (396.0, 100.0));
    assert_eq!(card_at((-27.0, 98.0), (200.0, 80.0)), (4.0, 100.0));
    // Within 4 of the foot it goes over the row: up by its height and the
    // row's, 38, and 4 inside the top.
    assert_eq!(card_at((12.0, 328.0), (200.0, 80.0)), (40.0, 212.0));
    assert_eq!(card_at((12.0, 328.0), (200.0, 380.0)), (40.0, 4.0));
}

// ---- in a window, over a throwaway book ----

/// Refusals a book's core gives `link.create` for a pair, by their code.
type Refusals = Rc<RefCell<Vec<((i64, i64), &'static str)>>>;

/// The window over the throwaway book `t`, as of 5/12/2026, which writes
/// down what it is asked and refuses `link.create` for the pairs `refused`
/// holds.
pub(super) struct Over {
    pub(super) o: Open,
    pub(super) t: Throwaway,
    asked: Asked,
    refused: Refusals,
}

/// How high a window is that shows more rows than the first size does.
pub(super) const TALL: i32 = HEIGHT + 400;

impl Over {
    pub(super) fn new(t: Throwaway, panel: Panel) -> Over {
        Over::high(t, panel, HEIGHT)
    }

    /// The same, `height` high.
    pub(super) fn high(t: Throwaway, panel: Panel, height: i32) -> Over {
        let asked = Asked::default();
        let refused = Refusals::default();
        let (kept, answering, refusing) = (asked.clone(), t.book.clone(), refused.clone());
        let mut o = Open::built(1.0, WIDTH, height, move || {
            install();
            let state = AppState::new(Some(named_book()), today());
            state.attach(Core::local(state.core, move |method, params| {
                kept.borrow_mut().push((method.to_owned(), params.clone()));
                if method == LINK_METHOD {
                    let pair = (
                        params["from_txn"].as_i64().unwrap_or(0),
                        params["to_txn"].as_i64().unwrap_or(0),
                    );
                    let code = refusing
                        .borrow()
                        .iter()
                        .find_map(|(refused, code)| (*refused == pair).then_some(*code));
                    if let Some(code) = code {
                        return Err(json!({ "code": code, "message": format!("refused: {code}") }));
                    }
                }
                answered_by(&mut answering.borrow_mut(), method, params)
            }));
            state.follow_book();
            state.open(panel);
            (state, root(state))
        });
        o.sync();
        Over { o, t, asked, refused }
    }

    pub(super) fn state(&self) -> AppState {
        self.o.state
    }

    pub(super) fn p(&self) -> Payments {
        self.o.state.payments
    }

    /// What was asked of `method`, and forgets it.
    pub(super) fn taken(&self, method: &str) -> Vec<Value> {
        let asked = asked_for(&self.asked, method);
        self.asked.borrow_mut().retain(|(asked, _)| asked != method);
        asked
    }

    /// The methods asked of those `which` keeps, in their order, and
    /// forgets every one.
    pub(super) fn methods(&self, which: &[&str]) -> Vec<String> {
        let asked: Vec<String> = self
            .asked
            .borrow()
            .iter()
            .map(|(method, _)| method.clone())
            .filter(|method| which.contains(&method.as_str()))
            .collect();
        self.asked.borrow_mut().clear();
        asked
    }

    /// The payments the core listed, by id, in their order.
    pub(super) fn listed(&self) -> Vec<i64> {
        self.p().rows.with_untracked(|rows| ids(rows))
    }

    /// The payments the list shows, the kept one included.
    pub(super) fn shown(&self) -> Vec<i64> {
        let p = self.p();
        p.rows
            .with_untracked(|rows| p.kept.with_untracked(|kept| ids(&with_kept(rows, kept.as_ref()))))
    }

    fn ticked(&self) -> Vec<i64> {
        self.p()
            .ticked
            .with_untracked(|ticks| ticks.iter().map(|tick| tick.id).collect())
    }

    /// The list scrolled to `y`, as far as it goes.
    fn scroll_to(&mut self, y: f32) {
        self.p().inputs.list.scroll_to(0.0, y);
        self.o.sync();
    }

    /// Scrolls to the list's end until no more payments come, and says
    /// how many times it scrolled.
    fn scroll_to_the_end(&mut self) -> usize {
        for scrolled in 1..40 {
            let before = self.listed().len();
            self.scroll_to(1.0e7);
            if self.listed().len() == before {
                return scrolled;
            }
        }
        panic!("the list never ended");
    }

    /// A click on the row of the payment described as `description`.
    fn click_row(&mut self, description: &str) {
        let at = self.o.text(description);
        self.o.click(at);
        self.o.sync();
    }

    /// `text` typed into the search, which is given the keys.
    pub(super) fn search_for(&mut self, text: &str) {
        self.p().inputs.search.focus();
        self.o.sync();
        self.o.type_in(text);
    }

    /// A payment written through the window, as a form writes one.
    pub(super) fn write(&mut self, method: &str, params: Value) {
        let done = Rc::new(Cell::new(false));
        let told = done.clone();
        self.state().write(method, params, move |answer| {
            answer.unwrap();
            told.set(true);
        });
        assert!(done.get());
        self.o.sync();
    }
}

#[test]
fn the_register_asks_as_it_shows_and_pages_to_the_end_with_no_payment_twice_and_none_missed() {
    let t = three_hundred("payments-paging");
    let book = ids(&every(&t));
    let mut w = Over::new(t, Panel::Overview);
    // Nothing is asked while another tab shows.
    assert!(w.taken(reply::BROWSE).is_empty());
    w.state().open(Panel::Payments);
    w.o.sync();
    assert_eq!(w.taken(reply::BROWSE), [page(0, 60)]);
    assert_eq!(w.listed(), book[..60]);
    assert!(w.o.says("60 of 300"));
    // A payment written behind the window's back moves every offset on by
    // one: each later page starts with one listed already, which is left
    // out.
    let (current, groceries) = (account(&w.t, "Current"), account(&w.t, "Groceries"));
    w.t.call(
        "txn.create",
        payment("2026-12-31", "Behind the back", current, groceries, 100),
    );
    w.scroll_to_the_end();
    assert_eq!(w.listed(), book, "every payment once, in order");
    let asked: Vec<Value> = w.taken(reply::BROWSE);
    assert_eq!(
        asked[..5],
        [page(60, 60), page(119, 60), page(178, 60), page(237, 60), page(296, 60)]
    );
    // Then, while the book has more than is listed, the end asks again,
    // and gets only what is listed.
    assert!(asked.len() > 5);
    assert!(asked[5..].iter().all(|asked| *asked == page(300, 60)), "{asked:?}");
    assert!(w.o.says("300 of 301"));
}

#[test]
fn a_write_asks_again_for_as_many_as_are_listed_and_the_list_stays_where_it_was() {
    let t = three_hundred("payments-refresh");
    let mut w = Over::new(t, Panel::Payments);
    w.scroll_to(1.0e7);
    w.scroll_to(1.0e7);
    assert_eq!(w.listed().len(), 180);
    w.scroll_to(2_000.0);
    let at = w.p().inputs.list.scroll_offset();
    assert!(at.y > 1_000.0, "{at:?}");
    let before = w.listed();
    w.taken(reply::BROWSE);
    let (current, groceries) = (account(&w.t, "Current"), account(&w.t, "Groceries"));
    w.write(
        "txn.create",
        payment("2027-01-01", "Through the window", current, groceries, 100),
    );
    assert_eq!(w.taken(reply::BROWSE), [page(0, 180)]);
    let after = w.listed();
    assert_eq!(after.len(), 180);
    assert_eq!(after[1..], before[..179], "the new one on top, the rest as they were");
    assert_eq!(w.p().inputs.list.scroll_offset(), at);
    assert!(w.o.says("180 of 301"));
}

#[test]
fn a_refresh_of_more_than_the_core_answers_at_once_is_asked_in_steps() {
    // A stand-in book of 1,000 payments, every one on 1/1/2026.
    let (mut o, asked) = Open::over(HEIGHT, || {
        let state = AppState::new(Some(named_book()), today());
        let asked = Asked::default();
        let kept = asked.clone();
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "txn.browse" => {
                    let offset = params["offset"].as_u64().unwrap_or(0);
                    let limit = params["limit"].as_u64().unwrap_or(0);
                    let rows: Vec<Value> = (offset..(offset + limit).min(1_000))
                        .map(|i| {
                            json!({
                                "id": 1_000 - i, "occurred_on": "2026-01-01",
                                "description": format!("P{i}"), "payee": null,
                                "source": "manual", "links": 0, "postings": [],
                            })
                        })
                        .collect();
                    Ok(json!({ "rows": rows, "total": 1_000, "offset": offset, "limit": limit }))
                }
                _ => Ok(json!([])),
            }
        }));
        state.follow_book();
        state.open(Panel::Payments);
        (state, asked)
    });
    let p = o.state.payments;
    for _ in 0..8 {
        p.inputs.list.scroll_to(0.0, 1.0e7);
        o.sync();
    }
    assert_eq!(p.rows.with_untracked(Vec::len), 540);
    asked.borrow_mut().clear();
    o.state.write("anything", json!({}), |_| {});
    o.sync();
    assert_eq!(asked_for(&asked, reply::BROWSE), [page(0, 500), page(500, 40)]);
    assert_eq!(p.rows.with_untracked(Vec::len), 540);
}

#[test]
fn a_refresh_in_steps_asks_on_past_payments_written_ahead_of_it_between_two_requests() {
    // A stand-in book of 1,000 payments, every one on 1/1/2026, to which
    // another process adds 60 at the top as the refresh's first request is
    // answered: its second request finds only payments it has, the third
    // half, and each starts past what the last gave, until the 40 it wants
    // have come. Asked again where it was, the same would come for ever;
    // the stand-in answers with nothing after 20 requests, so a refresh
    // that does not ask on ends all the same.
    let (mut o, asked) = Open::over(HEIGHT, || {
        let state = AppState::new(Some(named_book()), today());
        let asked = Asked::default();
        let kept = asked.clone();
        // Whether the 60 were added, and the requests since.
        let (added, since) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "txn.browse" => {
                    let offset = params["offset"].as_u64().unwrap_or(0);
                    let limit = params["limit"].as_u64().unwrap_or(0);
                    let ahead = if added.get() { 60 } else { 0 };
                    let total = 1_000 + ahead;
                    if added.get() {
                        since.set(since.get() + 1);
                    }
                    let end = if since.get() > 20 { offset } else { (offset + limit).min(total) };
                    let rows: Vec<Value> = (offset..end)
                        .map(|i| {
                            let id = if i < ahead { 2_000 + i } else { 1_000 - (i - ahead) };
                            json!({
                                "id": id, "occurred_on": "2026-01-01",
                                "description": format!("P{id}"), "payee": null,
                                "source": "manual", "links": 0, "postings": [],
                            })
                        })
                        .collect();
                    if offset == 0 && limit == CAP as u64 {
                        added.set(true);
                    }
                    Ok(json!({ "rows": rows, "total": total, "offset": offset, "limit": limit }))
                }
                _ => Ok(json!([])),
            }
        }));
        state.follow_book();
        state.open(Panel::Payments);
        (state, asked)
    });
    let p = o.state.payments;
    for _ in 0..8 {
        p.inputs.list.scroll_to(0.0, 1.0e7);
        o.sync();
    }
    assert_eq!(p.rows.with_untracked(Vec::len), 540);
    asked.borrow_mut().clear();
    o.state.write("anything", json!({}), |_| {});
    o.sync();
    assert_eq!(
        asked_for(&asked, reply::BROWSE),
        [page(0, 500), page(500, 40), page(540, 40), page(580, 20)]
    );
    let listed = p.rows.with_untracked(|rows| ids(rows));
    assert_eq!(listed, (461..=1_000).rev().collect::<Vec<i64>>());
    assert!(!p.loading.get_untracked());
}

#[test]
fn a_search_the_core_refuses_lists_nothing_and_adds_no_page_after_the_last_ones_rows() {
    // A stand-in book of 1,000 payments, every one on 1/1/2026, which
    // refuses a search while `refusing` is set.
    let (mut o, (asked, refusing)) = Open::over(HEIGHT, || {
        let state = AppState::new(Some(named_book()), today());
        let asked = Asked::default();
        let kept = asked.clone();
        let refusing = Rc::new(Cell::new(false));
        let refuses = refusing.clone();
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "txn.browse" if refuses.get() && params.get("search").is_some() => Err(json!({
                    "code": "busy",
                    "message": "the book is busy",
                })),
                "txn.browse" => {
                    let offset = params["offset"].as_u64().unwrap_or(0);
                    let limit = params["limit"].as_u64().unwrap_or(0);
                    let rows: Vec<Value> = (offset..(offset + limit).min(1_000))
                        .map(|i| {
                            json!({
                                "id": 1_000 - i, "occurred_on": "2026-01-01",
                                "description": format!("P{}", 1_000 - i), "payee": null,
                                "source": "manual", "links": 0, "postings": [],
                            })
                        })
                        .collect();
                    Ok(json!({ "rows": rows, "total": 1_000, "offset": offset, "limit": limit }))
                }
                _ => Ok(json!([])),
            }
        }));
        state.follow_book();
        state.open(Panel::Payments);
        (state, (asked, refusing))
    });
    let p = o.state.payments;
    assert_eq!(p.rows.with_untracked(Vec::len), 60);
    refusing.set(true);
    asked.borrow_mut().clear();
    p.inputs.search.focus();
    o.sync();
    o.type_in("x");
    assert_eq!(
        asked_for(&asked, reply::BROWSE),
        [json!({ "offset": 0, "limit": 60, "search": "x" })]
    );
    assert!(p.unread.get_untracked().is_some(), "the refusal is said");
    assert_eq!(p.rows.with_untracked(Vec::len), 0, "the last search's rows go");
    assert!(o.says(&counted(0, 0)));
    // Scrolled to its end, the list asks for no page of "x" after the
    // last search's 60.
    asked.borrow_mut().clear();
    for _ in 0..3 {
        p.inputs.list.scroll_to(0.0, 1.0e7);
        o.sync();
    }
    assert!(asked_for(&asked, reply::BROWSE).is_empty());
    // Answered, the next search lists its own from the top.
    refusing.set(false);
    o.type_in("y");
    assert_eq!(
        asked_for(&asked, reply::BROWSE),
        [json!({ "offset": 0, "limit": 60, "search": "xy" })]
    );
    let listed = p.rows.with_untracked(|rows| ids(rows));
    assert_eq!(listed, (941..=1_000).rev().collect::<Vec<i64>>());
    assert!(p.unread.get_untracked().is_none());
}

#[test]
fn the_search_and_the_filter_are_asked_as_they_are_changed() {
    let (t, made) = booked("payments-search");
    let mut w = Over::new(t, Panel::Payments);
    assert_eq!(w.taken(reply::BROWSE), [page(0, 60)]);
    // Asked again at each key, with what is typed trimmed.
    w.search_for(" Shop ");
    let shop = json!({ "offset": 0, "limit": 60, "search": "Shop" });
    assert_eq!(
        w.taken(reply::BROWSE),
        [
            page(0, 60),
            json!({ "offset": 0, "limit": 60, "search": "S" }),
            json!({ "offset": 0, "limit": 60, "search": "Sh" }),
            json!({ "offset": 0, "limit": 60, "search": "Sho" }),
            shop.clone(),
            shop,
        ]
    );
    assert!(w.o.says(&counted(60, WEEKLY_SHOPS as i64 + 3)));
    // The account, and the way back to every account.
    w.p().account.set(Some(made.travel));
    w.o.sync();
    assert_eq!(
        w.taken(reply::BROWSE),
        [json!({ "offset": 0, "limit": 60, "search": "Shop", "account_id": made.travel })]
    );
    assert!(w.o.says("0 of 0"));
    let all = icons::CLOSE.ch.to_string();
    w.o.click_on(&all);
    assert_eq!(w.p().account.get_untracked(), None);
    assert_eq!(
        w.taken(reply::BROWSE),
        [json!({ "offset": 0, "limit": 60, "search": "Shop" })]
    );
    assert!(!w.o.says(&all), "no way back while every account shows");
}

#[test]
fn ticks_last_across_a_search_a_filter_and_another_tab_and_link_in_date_order() {
    let (t, made) = booked("payments-ticks");
    let mut w = Over::new(t, Panel::Payments);
    assert!(w.o.says(TICK_HINT));
    // Ticked as the rows are clicked, in that order.
    let (cheese, paid_off, bakery) = (made.cheese, id_of(&w.t, "Card paid off"), id_of(&w.t, "Bakery"));
    w.click_row("Cheese shop");
    assert!(w.o.says(TICK_HINT));
    w.click_row("Card paid off");
    w.click_row("Bakery");
    assert_eq!(w.ticked(), [cheese, paid_off, bakery]);
    assert!(w.o.says(&link_label(3)));
    // A search that hides two of them, a filter, and another tab.
    w.search_for("bake");
    assert_eq!(w.listed(), [bakery]);
    w.p().account.set(Some(made.travel));
    w.o.sync();
    w.state().open(Panel::Overview);
    w.o.sync();
    w.state().open(Panel::Payments);
    w.o.sync();
    assert_eq!(w.ticked(), [cheese, paid_off, bakery]);
    assert!(w.o.says(&link_label(3)));
    // Clicked again, a row is unticked, and ticked again at the end.
    w.p().account.set(None);
    w.o.sync();
    w.click_row("Bakery");
    assert_eq!(w.ticked(), [cheese, paid_off]);
    w.click_row("Bakery");
    w.methods(&[]);
    // Two links for three, a write at a time, by date: the card paid off
    // on 25/11, the cheese shop on 2/12 and the bakery on 4/12; the list is
    // asked for again once, after the last.
    w.o.click_on(&link_label(3));
    assert_eq!(
        asked_for(&w.asked, LINK_METHOD),
        [
            json!({ "from_txn": paid_off, "to_txn": cheese }),
            json!({ "from_txn": cheese, "to_txn": bakery }),
        ]
    );
    assert_eq!(
        w.methods(&[LINK_METHOD, reply::BROWSE]),
        [LINK_METHOD, LINK_METHOD, reply::BROWSE]
    );
    assert!(w.ticked().is_empty());
    assert!(!w.p().saving.get_untracked());
    assert_eq!(w.p().said.get_untracked(), None);
    assert!(w.o.says(TICK_HINT));
    // The cheese shop is linked both ways now.
    w.p().search.set(String::new());
    w.o.sync();
    let row = w.o.text("Cheese shop");
    let count = on_the_row(&mut w.o, "Cheese shop", "2");
    assert!(count.x > row.x);
    assert_eq!(w.o.drawn_in(count), token(PURPLE));
}

/// Where the one text `text` is on the row of the payment described as
/// `description`: within a row's half height of it.
pub(super) fn on_the_row(o: &mut Open, description: &str, text: &str) -> RectI {
    let at = o.text(description);
    let middle = |r: &RectI| r.y + r.height / 2;
    let found: Vec<RectI> = o
        .texts()
        .into_iter()
        .filter(|(said, r)| said == text && (middle(r) - middle(&at)).abs() < ROW_H as i32 / 2)
        .map(|(_, r)| r)
        .collect();
    assert_eq!(found.len(), 1, "{text:?} on the row of {description:?}: {found:?}");
    found[0]
}

#[test]
fn a_link_the_book_has_already_counts_as_made_and_one_refused_is_counted() {
    let (t, made) = booked("payments-refused");
    let mut w = Over::new(t, Panel::Payments);
    let market = id_of(&w.t, "Market stall");
    w.refused
        .borrow_mut()
        .push(((market, made.butcher), "already_linked"));
    for name in ["Market stall", "Butcher"] {
        w.click_row(name);
    }
    w.methods(&[]);
    w.o.click_on(&link_label(2));
    assert_eq!(w.p().said.get_untracked(), None);
    assert!(w.ticked().is_empty());
    // Nothing was written, and the list is asked for once all the same.
    assert_eq!(w.methods(&[LINK_METHOD, reply::BROWSE]), [LINK_METHOD, reply::BROWSE]);
    // One the book refuses for another reason is counted, in `warnAmber`.
    w.refused.borrow_mut().push(((made.butcher, made.cheese), "self_link"));
    for name in ["Cheese shop", "Butcher", "Market stall"] {
        w.click_row(name);
    }
    w.o.click_on(&link_label(3));
    assert_eq!(
        w.methods(&[LINK_METHOD, reply::BROWSE]),
        [LINK_METHOD, LINK_METHOD, reply::BROWSE]
    );
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(could_not(1))));
    // Its start only: the list's last row, cut off at the list's foot, is
    // drawn on under the line, from the dates on.
    let line = w.o.in_the_panel(&could_not(1));
    let start = RectI::new(line.x, line.y, 30, line.height);
    assert_eq!(w.o.drawn_in(start), token(WARN_AMBER));
    assert!(w.ticked().is_empty());
}

#[test]
fn a_payment_saved_out_of_the_search_stays_where_it_was_until_the_search_is_changed() {
    let (t, made) = booked("payments-kept");
    let mut w = Over::new(t, Panel::Payments);
    w.search_for("shop");
    assert_eq!(w.listed()[1], made.cheese);
    let total = WEEKLY_SHOPS as i64 + 3;
    assert!(w.o.says(&counted(60, total)));
    // Saved as the editor saves it: the search no longer finds it, and it
    // stays second, marked.
    let state = w.state();
    let place = payments_keeping(state, made.cheese);
    assert_eq!(place.as_ref().map(|kept| kept.at), Some(1));
    let done = Rc::new(Cell::new(false));
    let told = done.clone();
    state.write(
        reply::UPDATE,
        json!({ "id": made.cheese, "description": "Fromagerie" }),
        move |answer| {
            saved(state, place, &answer.unwrap());
            told.set(true);
        },
    );
    assert!(done.get());
    w.o.sync();
    assert!(!w.listed().contains(&made.cheese));
    assert_eq!(w.shown()[1], made.cheese);
    assert!(w.o.says("Fromagerie"));
    assert!(w.o.says(&counted(60, total - 1)));
    let note = w.o.text(KEPT_NOTE);
    assert_eq!(w.o.drawn_in(note), token(WARN_AMBER));
    let edited = w.o.text(EDITED);
    assert_eq!(w.o.drawn_in(edited), token(WARN_AMBER));
    // Another write leaves it where it is, and it can be ticked.
    let (current, groceries) = (account(&w.t, "Current"), account(&w.t, "Groceries"));
    w.write("txn.create", payment("2026-11-02", "Stamps", current, groceries, 250));
    assert_eq!(w.shown()[1], made.cheese);
    w.click_row("Fromagerie");
    assert_eq!(w.ticked(), [made.cheese]);
    // The search changed by hand, even by a space, lets it go.
    w.search_for(" ");
    assert!(!w.shown().contains(&made.cheese));
    assert!(!w.o.says(EDITED));
    // And so does showing the tab again.
    let place = payments_keeping(state, made.butcher);
    assert!(place.is_none(), "the butcher is not in this search");
    w.p().search.set("Butcher".into());
    w.o.sync();
    let place = payments_keeping(state, made.butcher);
    state.write(
        reply::UPDATE,
        json!({ "id": made.butcher, "description": "Boucherie" }),
        move |answer| saved(state, place, &answer.unwrap()),
    );
    w.o.sync();
    assert!(w.o.says("Boucherie"));
    state.open(Panel::Overview);
    w.o.sync();
    state.open(Panel::Payments);
    w.o.sync();
    assert!(!w.o.says("Boucherie"));
    assert_eq!(w.p().kept.get_untracked(), None);
}

#[test]
fn a_ticked_payment_the_editor_moves_out_of_the_search_is_linked_by_its_new_date() {
    let (t, made) = booked("payments-redated");
    let mut w = Over::new(t, Panel::Payments);
    let (coffee, bakery) = (id_of(&w.t, "Coffee in Lisbon"), id_of(&w.t, "Bakery"));
    // On 2/12, 3/12 and 4/12.
    for name in ["Cheese shop", "Coffee in Lisbon", "Bakery"] {
        w.click_row(name);
    }
    // The cheese shop moved to 5/12 and out of the search: kept, and its
    // tick moved with it.
    w.search_for("shop");
    open_pane(w.state(), Pane::Edit(made.cheese));
    w.o.sync();
    let e = w.p().edit;
    e.date.set("5/12/2026".into());
    e.description.set("Fromagerie".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(w.p().kept.get_untracked().map(|kept| kept.id), Some(made.cheese));
    assert!(!w.listed().contains(&made.cheese));
    assert!(w.p().ticked.with_untracked(|ticks| {
        ticks.iter().any(|tick| {
            (tick.id, tick.on, tick.was.on, tick.was.description.as_str())
                == (made.cheese, day(2026, 12, 5), day(2026, 12, 5), "Fromagerie")
        })
    }));
    w.methods(&[]);
    w.o.click_on(&link_label(3));
    assert_eq!(
        asked_for(&w.asked, LINK_METHOD),
        [
            json!({ "from_txn": coffee, "to_txn": bakery }),
            json!({ "from_txn": bakery, "to_txn": made.cheese }),
        ]
    );
}

#[test]
fn a_card_the_core_refuses_is_not_asked_for_again_until_the_book_is_written_to() {
    let (t, made) = booked("payments-card-refused");
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let mut w = Over::new(t, Panel::Payments);
    // Deleted behind the window's back: its row shows until the list is
    // asked for again, and its card is refused, however the pointer moves
    // over the row. The refusal is said in the header too, which moves the
    // rows down: the row is looked for again at each move.
    w.t.call("txn.delete", json!({ "id": made.cheese }));
    w.taken(reply::CONTEXT);
    for text in ["Cheese shop", "9.30 GBP", "Cheese shop", "9.30 GBP"] {
        let at = on_the_row(&mut w.o, "Cheese shop", text);
        w.o.point_at(at);
    }
    assert_eq!(w.p().hovered.get_untracked().map(|hover| hover.id), Some(made.cheese));
    assert_eq!(w.taken(reply::CONTEXT), [json!({ "id": made.cheese })]);
    assert!(!w.o.says(BEFORE_AFTER));
    // Written to, the book is asked again for the next.
    w.write("txn.create", payment("2026-11-02", "Stamps", current, groceries, 250));
    assert!(w.p().asked.with_untracked(HashSet::is_empty));
}

/// The register's [`keeping`], which the editor calls, beside the
/// model's of the same name.
fn payments_keeping(state: AppState, id: i64) -> Option<Kept> {
    super::keeping(state, id)
}

#[test]
fn the_card_is_asked_for_once_until_the_book_is_written_to_and_says_red_only_for_an_asset() {
    let (t, _) = booked("payments-card");
    let (current, groceries, card) = (account(&t, "Current"), account(&t, "Groceries"), account(&t, "Card"));
    t.call("txn.create", payment("2026-12-03", "Big shop", current, groceries, 500_000));
    t.call("txn.create", payment("2026-12-03", "Card purchase", card, groceries, 3_000));
    let (big, purchase) = (id_of(&t, "Big shop"), id_of(&t, "Card purchase"));
    let mut w = Over::new(t, Panel::Payments);
    w.taken(reply::CONTEXT);
    let row = w.o.text("Card purchase");
    w.o.point_at(row);
    assert_eq!(w.taken(reply::CONTEXT), [json!({ "id": purchase })]);
    assert!(w.o.says(BEFORE_AFTER));
    // The card under the row, its lines as the book has them.
    let card_says = w.o.text(BEFORE_AFTER);
    assert!(card_says.y > row.y + row.height, "{card_says:?} under {row:?}");
    let liability = format!("{} → {} GBP", scales().format(0, "GBP"), scales().format(-3_000, "GBP"));
    let span = w.o.text(&liability);
    assert_eq!(drawn_in_the_card(&mut w, span), token(TEXT), "a liability below zero is not red");
    // Away and back: not asked again.
    w.o.point_away();
    assert!(!w.o.says(BEFORE_AFTER));
    w.o.point_at(row);
    assert!(w.taken(reply::CONTEXT).is_empty());
    // An asset taken below zero is red.
    let big_row = w.o.text("Big shop");
    w.o.point_at(big_row);
    assert_eq!(w.taken(reply::CONTEXT), [json!({ "id": big })]);
    let context = reply::context(&w.t.call(reply::CONTEXT, json!({ "id": big }))).unwrap();
    let lines = card_lines(&context, &scales());
    let asset = lines.iter().find(|line| line.account == "Current").unwrap();
    assert!(asset.below_zero, "{asset:?}");
    let span = w.o.text(&asset.span);
    assert_eq!(drawn_in_the_card(&mut w, span), token(RED));
    // A write clears what was asked: the next card is asked again.
    w.o.point_away();
    w.write("txn.create", payment("2026-11-02", "Stamps", current, groceries, 250));
    assert!(w.p().contexts.with_untracked(HashMap::is_empty));
    let row = w.o.text("Card purchase");
    w.o.point_at(row);
    assert_eq!(w.taken(reply::CONTEXT), [json!({ "id": purchase })]);
}

/// The colour the card's text at `rect` is drawn in. The card is put
/// across the panel by moving it, which where a text is counts and where
/// its glyphs are drawn does not: they are looked for where the card was
/// laid out, `INSET` from the panel's left, at scale 1.
fn drawn_in_the_card(w: &mut Over, rect: RectI) -> Color {
    let at = w.p().hovered.get_untracked().expect("a card shows").at;
    let moved = (at.0 + CARD_HANG.right - INSET) as i32;
    w.o.drawn_in(RectI::new(rect.x - moved, rect.y, rect.width, rect.height))
}

#[test]
fn the_card_of_a_row_near_the_foot_goes_over_it() {
    let (t, _) = booked("payments-card-foot");
    let mut w = Over::new(t, Panel::Payments);
    let list = w.p().inputs.list.rect().unwrap();
    // The lowest description that shows whole in the list.
    let shown: Vec<String> = w
        .p()
        .rows
        .with_untracked(|rows| rows.iter().map(|row| row.description.clone()).collect());
    let lowest = w
        .o
        .texts()
        .into_iter()
        .filter(|(text, rect)| shown.contains(text) && rect.y + rect.height <= list.y + list.height)
        .max_by_key(|(_, rect)| rect.y)
        .unwrap();
    w.o.point_at(lowest.1);
    let card_says = w.o.text(BEFORE_AFTER);
    assert!(card_says.y < lowest.1.y, "{card_says:?} over {lowest:?}");
}

#[test]
fn a_rows_edit_and_thread_open_a_pane_beside_the_list_and_tick_nothing() {
    let (t, made) = booked("payments-panes");
    let mut w = Over::high(t, Panel::Payments, TALL);
    let list = w.p().inputs.list.rect().unwrap();
    let pencil = icons::CREATE.ch.to_string();
    let at = on_the_row(&mut w.o, "Cheese shop", &pencil);
    w.o.click(at);
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert!(w.o.says(&pane::edit_title(made.cheese)));
    assert!(w.ticked().is_empty(), "the pencil ticks nothing");
    // The list gives the pane 44 in a hundred of the room.
    let narrower = w.p().inputs.list.rect().unwrap();
    assert!(narrower.width < list.width * 6 / 10, "{narrower:?} of {list:?}");
    // Pressed again, it closes.
    let at = on_the_row(&mut w.o, "Cheese shop", &pencil);
    w.o.click(at);
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), None);
    // The link opens the thread, and the pane's close icon closes it.
    let link = icons::INSERT_LINK.ch.to_string();
    let at = on_the_row(&mut w.o, "Card paid off", &link);
    w.o.click(at);
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Thread(made.paid_off)));
    assert!(w.o.says("THREAD — 2 payments"));
    assert!(w.ticked().is_empty());
    w.o.click_on(&icons::CLOSE.ch.to_string());
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(!w.o.says("THREAD — 2 payments"));
    // The pane lasts while another tab shows.
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.state().open(Panel::Overview);
    w.o.sync();
    w.state().open(Panel::Payments);
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(made.butcher)));
}

/// The rows of the list, in a frame at rest, whose edge is `edge`: where
/// each is and what it is filled with.
fn rows_edged(w: &mut Over, edge: u32) -> Vec<(RectI, Color)> {
    let list = w.p().inputs.list.rect().unwrap();
    let scene = w.o.settled();
    quads(&scene)
        .into_iter()
        .filter(|q| {
            q.border_color == token(edge)
                && q.rect.height == ROW_H as i32
                && q.rect.x >= list.x
                && q.rect.x + q.rect.width <= list.x + list.width
        })
        .map(|q| (q.rect, q.background))
        .collect()
}

/// Whether `rect` is across the middle of the text at `text`.
fn across(rect: RectI, text: RectI) -> bool {
    let middle = text.y + text.height / 2;
    rect.y < middle && middle < rect.y + rect.height
}

/// What of the window, in a frame at rest, is filled with `hex` and holds
/// the text at `text`.
fn filled_round(w: &mut Over, hex: u32, text: RectI) -> usize {
    let scene = w.o.settled();
    quads(&scene)
        .iter()
        .filter(|q| {
            q.background == token(hex)
                && q.rect.x <= text.x
                && text.x + text.width <= q.rect.x + q.rect.width
                && across(q.rect, text)
        })
        .count()
}

#[test]
fn the_rows_ticked_open_and_kept_and_the_armed_buttons_are_drawn_in_her_colours() {
    let (t, made) = booked("payments-looks");
    let mut w = Over::high(t, Panel::Payments, TALL);
    // A ticked row is a chosen row: `surfaceRaised` in a line of `red`.
    // The row open in the editor has a line of `red` round nothing, and
    // its ✎ is `red`.
    w.click_row("Bakery");
    let pencil = icons::CREATE.ch.to_string();
    let at = on_the_row(&mut w.o, "Cheese shop", &pencil);
    w.o.click(at);
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    let at = on_the_row(&mut w.o, "Cheese shop", &pencil);
    assert_eq!(w.o.drawn_in(at), token(RED));
    let (bakery, cheese) = (w.o.text("Bakery"), w.o.text("Cheese shop"));
    let red = rows_edged(&mut w, RED);
    assert_eq!(red.len(), 2, "{red:?}");
    let ticked: Vec<Color> = red.iter().filter(|(r, _)| across(*r, bakery)).map(|(_, c)| *c).collect();
    assert_eq!(ticked, [token(SURFACE_RAISED)]);
    let open: Vec<Color> = red.iter().filter(|(r, _)| across(*r, cheese)).map(|(_, c)| *c).collect();
    assert_eq!(open.len(), 1);
    assert_ne!(open[0], token(SURFACE_RAISED));
    assert!(rows_edged(&mut w, PURPLE).is_empty(), "no purple line");
    // A kept row has a line of `warnAmber`.
    w.search_for("shop");
    w.p().edit.description.set("Fromagerie".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(w.p().kept.get_untracked().map(|kept| kept.id), Some(made.cheese));
    let kept = w.o.text("Fromagerie");
    let amber = rows_edged(&mut w, WARN_AMBER);
    assert_eq!(amber.len(), 1, "{amber:?}");
    assert!(across(amber[0].0, kept));
    // Delete armed is filled `warnAmber`, an unlink armed `red`.
    open_pane(w.state(), Pane::Edit(made.cheese));
    w.o.sync();
    w.o.click_on(editor::model::DELETE);
    let armed = w.o.text(editor::model::DELETE_ARMED);
    assert_eq!(filled_round(&mut w, WARN_AMBER, armed), 1);
    // The thread opens on a payment the list shows.
    w.p().search.set(String::new());
    w.o.sync();
    open_pane(w.state(), Pane::Thread(made.paid_off));
    w.o.sync();
    w.o.click_on(thread::model::UNLINK);
    let armed = w.o.text(thread::model::UNLINK_ARMED);
    assert_eq!(filled_round(&mut w, RED, armed), 1);
}

#[test]
fn a_deleted_payment_is_no_longer_kept_ticked_or_open() {
    let (t, made) = booked("payments-deleted");
    let mut w = Over::new(t, Panel::Payments);
    let state = w.state();
    w.click_row("Cheese shop");
    w.click_row("Butcher");
    open_pane(state, Pane::Edit(made.cheese));
    let place = payments_keeping(state, made.cheese);
    state.payments.kept.set(place);
    w.o.sync();
    deleted(state, made.cheese);
    w.o.sync();
    assert_eq!(w.ticked(), [made.butcher]);
    assert_eq!(w.p().pane.get_untracked(), None);
    assert_eq!(w.p().kept.get_untracked(), None);
}

// ---- a look at the book as the tab shows again ----

/// What `t` answers to `txn.get` for payment `id`, as the window hears it.
fn got_in(t: &Throwaway, id: i64) -> Reply {
    t.book
        .borrow_mut()
        .call(reply::GET, json!({ "id": id }))
        .map_err(|e| Failed::Refused {
            code: e.code.to_owned(),
            message: e.message,
        })
}

/// The payment the book gives `id` once more: recorded from Current to
/// Groceries on 4/12/2026 for 2.50, as "Stamps".
fn stamps(t: &Throwaway) -> Value {
    payment("2026-12-04", "Stamps", account(t, "Current"), account(t, "Groceries"), 250)
}

#[test]
fn what_a_look_lets_go_is_judged_by_what_txn_get_answers() {
    let (t, made) = booked("payments-lost");
    let rows = every(&t);
    let row = |id: i64| rows.iter().find(|row| row.id == id).unwrap().clone();
    let market = id_of(&t, "Market stall");
    let fx = id_of(&t, "To the travel card");
    let (cheese, butcher, market, paid_off, fx) =
        (row(made.cheese), row(made.butcher), row(market), row(made.paid_off), row(fx));
    // As the list had them, each is what the book has, the conversion too,
    // whose own legs are left out on both sides.
    for txn in [&cheese, &butcher, &market, &paid_off, &fx] {
        assert!(still(&Known::of(txn), &got_in(&t, txn.id)), "{}", txn.description);
    }
    assert_eq!(Known::of(&fx).legs.len(), 2);
    // Each part tells another payment: the date, the words, the payee, an
    // amount and an account.
    let answer = got_in(&t, cheese.id);
    let mut other = vec![cheese.clone(); 5];
    other[0].occurred_on = day(2026, 12, 3);
    other[1].description = "Cheese".into();
    other[2].payee = Some("Fromagerie".into());
    other[3].postings[0].amount_minor -= 1;
    other[3].postings[1].amount_minor += 1;
    other[4].postings[1].account_id = account(&t, "Card");
    for txn in &other {
        assert!(!still(&Known::of(txn), &answer), "{txn:?}");
    }
    // The newest deleted, and a payment recorded after it, which the book
    // gives its id: not found, and then another payment.
    assert_eq!(rows.iter().map(|row| row.id).max(), Some(cheese.id), "the newest");
    t.call("txn.delete", json!({ "id": cheese.id }));
    let not_found = got_in(&t, cheese.id);
    assert!(
        matches!(&not_found, Err(Failed::Refused { code, .. }) if code == "not_found"),
        "{not_found:?}"
    );
    assert!(!still(&Known::of(&cheese), &not_found));
    let again = t.call("txn.create", stamps(&t));
    assert_eq!(again["id"].as_i64(), Some(cheese.id), "the id is given again");
    let reused = got_in(&t, cheese.id);
    assert!(!still(&Known::of(&cheese), &reused));
    // What could not be checked is not taken for the same: another
    // refusal, an answer that does not read, the core stopping, no core.
    for answer in [
        Err(Failed::Refused {
            code: "sql".into(),
            message: "disk I/O error".into(),
        }),
        Ok(json!({ "id": market.id })),
        Err(Failed::Stopped),
        Err(Failed::NotRunning),
    ] {
        assert!(!still(&Known::of(&market), &answer), "{answer:?}");
    }
    // Changed elsewhere and not deleted.
    t.call(reply::UPDATE, json!({ "id": butcher.id, "description": "Boucherie" }));
    let answers: HashMap<i64, Reply> = [
        (cheese.id, reused),
        (butcher.id, got_in(&t, butcher.id)),
        (market.id, got_in(&t, market.id)),
    ]
    .into_iter()
    .collect();
    // Ticked in this order; the card paid off is ticked since, and was not
    // asked for.
    let ticks = [&market, &butcher, &cheese, &paid_off]
        .into_iter()
        .fold(Vec::new(), |ticks, txn| toggled(&ticks, txn));
    let known = Known::of(&cheese);
    assert_eq!(
        lost(Some((cheese.id, Some(&known))), &ticks, &answers),
        Lost {
            pane: true,
            ticks: vec![butcher.id, cheese.id],
        }
    );
    // A pane on what is the same stays, and so does one opened since on a
    // payment not asked for; one she is not known to have seen goes.
    let known = Known::of(&market);
    assert!(!lost(Some((market.id, Some(&known))), &[], &answers).pane);
    let known = Known::of(&paid_off);
    assert!(!lost(Some((paid_off.id, Some(&known))), &[], &answers).pane);
    assert!(lost(Some((market.id, None)), &[], &answers).pane);
    assert_eq!(lost(None, &[], &answers), Lost::default());
    // What the status line says.
    let said = |closed, unticked| lost_words(closed, unticked).unwrap_or_default();
    assert_eq!(
        said(Some((Pane::Edit(92), "Cheese shop")), 0),
        "Cheese shop (#92) was changed or deleted elsewhere: the editor is closed"
    );
    assert_eq!(
        said(Some((Pane::Thread(7), "Card paid off")), 0),
        "Card paid off (#7) was changed or deleted elsewhere: its thread is closed"
    );
    assert_eq!(
        said(None, 1),
        "1 ticked payment was changed or deleted elsewhere and is no longer ticked"
    );
    assert_eq!(
        said(Some((Pane::Edit(92), "Cheese shop")), 2),
        "Cheese shop (#92) was changed or deleted elsewhere: the editor is closed; 2 ticked \
         payments were changed or deleted elsewhere and are no longer ticked"
    );
    assert_eq!(lost_words(None, 0), None);
}

/// The start of a line on the status line: the list's last row, cut off
/// at the list's foot, is drawn on under the rest of it.
fn start_of(line: RectI) -> RectI {
    RectI::new(line.x, line.y, 30, line.height)
}

/// Shows another tab, then the payments tab again once `elsewhere` has
/// written to the book from there.
fn away_and_back(w: &mut Over, elsewhere: impl FnOnce(&mut Over)) {
    let state = w.state();
    state.open(Panel::Rules);
    w.o.sync();
    elsewhere(w);
    state.open(Panel::Payments);
    w.o.sync();
}

#[test]
fn her_scenario_the_editor_on_the_newest_payment_closes_once_its_id_is_another_payments() {
    let (t, made) = booked("payments-look-reused");
    assert_eq!(every(&t).iter().map(|txn| txn.id).max(), Some(made.cheese), "the newest");
    let mut w = Over::new(t, Panel::Payments);
    let state = w.state();
    open_pane(state, Pane::Edit(made.cheese));
    w.o.sync();
    w.p().edit.description.set("Fromagerie".into());
    w.o.sync();
    // In another tab the payment is deleted, as a rule's change can, and a
    // payment is recorded, which the book gives its id.
    away_and_back(&mut w, |w| {
        w.write("txn.delete", json!({ "id": made.cheese }));
        let again = stamps(&w.t);
        w.write("txn.create", again);
        assert_eq!(id_of(&w.t, "Stamps"), made.cheese, "the id is given again");
    });
    assert_eq!(w.taken(reply::GET), [json!({ "id": made.cheese })]);
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(!w.p().checking.get_untracked());
    let words = format!(
        "Cheese shop (#{}) was changed or deleted elsewhere: the editor is closed",
        made.cheese
    );
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words.clone())));
    let line = w.o.in_the_panel(&words);
    assert_eq!(w.o.drawn_in(start_of(line)), token(WARN_AMBER));
    // Asked quietly: not found is no error of the header's.
    assert_eq!(state.core.error.get_untracked(), "");
    // Nothing reaches the new payment: neither Save nor Delete, nor the
    // keys that save.
    super::editor::delete(state, made.cheese);
    w.o.key(NamedKey::Enter, crate::frame::tests::CTRL);
    w.o.sync();
    assert!(w.taken(reply::UPDATE).is_empty());
    assert_eq!(w.taken("txn.delete").len(), 1, "the other tab's alone");
    let new = every(&w.t).into_iter().find(|txn| txn.id == made.cheese).unwrap();
    assert_eq!((new.description.as_str(), new.occurred_on), ("Stamps", day(2026, 12, 4)));
}

#[test]
fn an_editor_on_a_payment_no_other_tab_changed_stays_with_what_is_typed() {
    let (t, made) = booked("payments-look-same");
    let mut w = Over::new(t, Panel::Payments);
    let state = w.state();
    w.click_row("Market stall");
    w.click_row("Butcher");
    open_pane(state, Pane::Edit(made.cheese));
    w.o.sync();
    w.p().edit.description.set("Fromagerie".into());
    w.o.sync();
    away_and_back(&mut w, |w| {
        let again = stamps(&w.t);
        w.write("txn.create", again);
    });
    let market = id_of(&w.t, "Market stall");
    let mut asked = vec![market, made.butcher, made.cheese];
    asked.sort_unstable();
    let asked: Vec<Value> = asked.into_iter().map(|id| json!({ "id": id })).collect();
    assert_eq!(w.taken(reply::GET), asked);
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert_eq!(w.p().edit.description.get_untracked(), "Fromagerie");
    assert_eq!(w.ticked(), [market, made.butcher]);
    assert_eq!(w.p().said.get_untracked(), None);
    // Nothing written meanwhile: nothing asked.
    away_and_back(&mut w, |_| {});
    assert!(w.taken(reply::GET).is_empty());
    // And Save saves what is typed.
    w.o.click_on("Save");
    let sent = w.taken(reply::UPDATE);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (sent[0]["id"].as_i64(), sent[0]["description"].as_str()),
        (Some(made.cheese), Some("Fromagerie"))
    );
}

#[test]
fn an_editor_on_a_payment_another_tab_changed_closes_and_says_which() {
    let (t, made) = booked("payments-look-changed");
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.o.sync();
    away_and_back(&mut w, |w| {
        w.write(reply::UPDATE, json!({ "id": made.butcher, "description": "Boucherie" }));
    });
    assert_eq!(w.p().pane.get_untracked(), None);
    let words = format!(
        "Butcher (#{}) was changed or deleted elsewhere: the editor is closed",
        made.butcher
    );
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words)));
    assert_eq!(w.taken(reply::UPDATE).len(), 1, "the other tab's alone");
}

#[test]
fn a_thread_whose_payment_another_tab_deleted_closes_and_is_not_asked_for_again() {
    let (t, made) = booked("payments-look-thread");
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Thread(made.paid_off));
    w.o.sync();
    assert!(w.o.says("THREAD — 2 payments"));
    w.taken(reply::CHAIN);
    away_and_back(&mut w, |w| w.write("txn.delete", json!({ "id": made.paid_off })));
    assert_eq!(w.taken(reply::GET), [json!({ "id": made.paid_off })]);
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(w.taken(reply::CHAIN).is_empty(), "no thread asked for what is gone");
    let words = format!(
        "Card paid off (#{}) was changed or deleted elsewhere: its thread is closed",
        made.paid_off
    );
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words.clone())));
    assert!(w.o.says(&words));
}

#[test]
fn ticks_gone_or_changed_elsewhere_are_taken_off_and_counted_and_the_rest_stay() {
    let (t, made) = booked("payments-look-ticks");
    let mut w = Over::new(t, Panel::Payments);
    let (market, bakery) = (id_of(&w.t, "Market stall"), id_of(&w.t, "Bakery"));
    for name in ["Cheese shop", "Butcher", "Market stall", "Bakery"] {
        w.click_row(name);
    }
    // The bakery saved by this tab's editor: its tick knows it as saved.
    open_pane(w.state(), Pane::Edit(bakery));
    w.o.sync();
    w.p().edit.description.set("Boulangerie".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(w.p().pane.get_untracked(), None);
    assert_eq!(w.ticked(), [made.cheese, made.butcher, market, bakery]);
    away_and_back(&mut w, |w| {
        w.write("txn.delete", json!({ "id": made.cheese }));
        w.write(reply::UPDATE, json!({ "id": made.butcher, "description": "Boucherie" }));
    });
    assert_eq!(w.taken(reply::GET).len(), 4);
    assert_eq!(w.ticked(), [market, bakery]);
    let words = "2 ticked payments were changed or deleted elsewhere and are no longer ticked";
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words)));
    let line = w.o.in_the_panel(words);
    assert_eq!(w.o.drawn_in(start_of(line)), token(WARN_AMBER));
    assert!(w.o.says(&link_label(2)));
}

// ---- over the fake core process ----

/// The fake core answering `txn.browse` by the arms of a `case` over the
/// request's line, `browse`, and each other method as `arms` say.
fn fake(scratch: &Scratch, browse: &str, arms: &str) -> std::process::Command {
    scripted(
        scratch,
        &format!(
            r#"        txn.browse) case $line in
{browse}
        esac ;;
{arms}"#
        ),
    )
}

/// The window over the fake core, which answers `txn.browse` with the
/// first page of a throwaway book with the register's payments, and its
/// accounts' balances and currencies as that book does, and each other
/// method as the arms `arms` makes of the book say. The book is given back
/// to read, and is not the fake's: what the window writes goes nowhere.
pub(super) fn like_a_book(
    name: &str,
    arms: impl FnOnce(&Throwaway, &MorePayments) -> String,
) -> (Open, Scratch, Throwaway, MorePayments) {
    let (t, made) = booked(&format!("{name}-book"));
    let first = t.call(reply::BROWSE, page(0, 60));
    let balances = t.call("account.balances", json!({ "as_of": "2026-12-05" }));
    let currencies = t.call("currency.list", json!({}));
    let scratch = scratch(name);
    let browse = format!(r#"            *) answer "$line" {} ;;"#, quoted(&first));
    let arms = format!(
        r#"        account.balances) answer "$line" {} ;;
        currency.list) answer "$line" {} ;;
{}"#,
        quoted(&balances),
        quoted(&currencies),
        arms(&t, &made),
    );
    let o = Open::over_the_fake(fake(&scratch, &browse, &arms), Panel::Payments);
    (o, scratch, t, made)
}

#[test]
fn an_answer_to_an_older_search_is_dropped() {
    let (t, _) = booked("payments-older-book");
    let first = t.call(reply::BROWSE, page(0, 60));
    let shops = t.call(reply::BROWSE, json!({ "offset": 0, "limit": 60, "search": "shop" }));
    let scratch = scratch("payments-older");
    // The first page is held until it is let go, after the search's.
    let browse = format!(
        r#"            *'"search":"shop"'*) answer "$line" {} ;;
            *) held=$line ;;"#,
        quoted(&shops)
    );
    let arms = format!(
        r#"        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&first)
    );
    let mut o = Open::over_the_fake(fake(&scratch, &browse, &arms), Panel::Payments);
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    assert!(p.loading.get_untracked());
    let first_search = p.generation();
    p.search.set("shop".into());
    assert_eq!(p.generation(), first_search + 1);
    heard_all(state);
    o.sync();
    let want = ids(&reply::browse(&shops).unwrap().rows);
    assert_eq!(p.rows.with_untracked(|rows| ids(rows)), want);
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(p.rows.with_untracked(|rows| ids(rows)), want, "the older answer is dropped");
    assert!(!p.loading.get_untracked());
    assert_eq!(scratch.asked(reply::BROWSE).len(), 2);
}

#[test]
fn a_next_page_asked_before_a_new_search_is_dropped() {
    let (t, _) = booked("payments-next-book");
    let first = t.call(reply::BROWSE, page(0, 60));
    let second = t.call(reply::BROWSE, page(60, 60));
    let shops = t.call(reply::BROWSE, json!({ "offset": 0, "limit": 60, "search": "shop" }));
    let scratch = scratch("payments-next");
    let browse = format!(
        r#"            *'"offset":60'[,}}]*) held=$line ;;
            *'"search":"shop"'*) answer "$line" {} ;;
            *) answer "$line" {} ;;"#,
        quoted(&shops),
        quoted(&first)
    );
    let arms = format!(
        r#"        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&second)
    );
    let mut o = Open::over_the_fake(fake(&scratch, &browse, &arms), Panel::Payments);
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    assert_eq!(p.rows.with_untracked(Vec::len), 60);
    p.inputs.list.scroll_to(0.0, 1.0e7);
    o.sync();
    heard_all(state);
    assert!(p.loading.get_untracked(), "the next page is asked");
    p.search.set("shop".into());
    heard_all(state);
    o.sync();
    let want = ids(&reply::browse(&shops).unwrap().rows);
    assert_eq!(p.rows.with_untracked(|rows| ids(rows)), want);
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(p.rows.with_untracked(|rows| ids(rows)), want, "the page is dropped");
}

#[test]
fn a_card_asked_for_before_the_book_was_written_to_is_dropped() {
    let (mut o, _scratch, _t, made) = like_a_book("payments-card-older", |t, made| {
        format!(
            r#"        txn.context) held=$line ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
            quoted(&t.call(reply::CONTEXT, json!({ "id": made.cheese })))
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    let row = o.text("Cheese shop");
    o.point_at(row);
    heard_all(state);
    assert!(p.asked.with_untracked(|asked| asked.contains(&made.cheese)));
    // Written to while it is asked for, and then answered.
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    o.sync();
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(p.contexts.with_untracked(HashMap::is_empty), "the older answer is dropped");
    assert!(!o.says(BEFORE_AFTER));
}

#[test]
fn link_n_sends_one_link_at_a_time_and_asks_for_the_list_once_after_the_last() {
    let (t, _) = booked("payments-one-book");
    let first = t.call(reply::BROWSE, page(0, 60));
    let scratch = scratch("payments-one");
    let browse = format!(r#"            *) answer "$line" {} ;;"#, quoted(&first));
    let arms = r#"        link.create) held=$line ;;
        release) answer "$held" '{}'; answer "$line" '[]' ;;"#;
    let mut o = Open::over_the_fake(fake(&scratch, &browse, arms), Panel::Payments);
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    for name in ["Cheese shop", "Market stall", "Butcher"] {
        let at = o.text(name);
        o.click(at);
        o.sync();
    }
    assert_eq!(p.ticked.with_untracked(Vec::len), 3);
    let browsed = scratch.asked(reply::BROWSE).len();
    o.click_on(&link_label(3));
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1, "one at a time");
    assert!(p.saving.get_untracked());
    assert!(o.says(SAVING));
    // While a write is in flight a click on a row ticks nothing.
    let at = o.text("Bakery");
    o.click(at);
    o.sync();
    assert_eq!(p.ticked.with_untracked(Vec::len), 3);
    // Each is sent once the last is answered, so after what was sent
    // before it: heard twice over.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(LINK_METHOD).len(), 2);
    assert_eq!(scratch.asked(reply::BROWSE).len(), browsed, "no list between");
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(LINK_METHOD).len(), 2);
    assert_eq!(scratch.asked(reply::BROWSE).len(), browsed + 1, "once after the last");
    assert!(!p.saving.get_untracked());
    assert!(p.ticked.with_untracked(Vec::is_empty));
    let order: Vec<(i64, i64)> = scratch
        .asked(LINK_METHOD)
        .iter()
        .map(|asked| (asked["from_txn"].as_i64().unwrap(), asked["to_txn"].as_i64().unwrap()))
        .collect();
    let (market, butcher, cheese) = (id_of(&t, "Market stall"), id_of(&t, "Butcher"), id_of(&t, "Cheese shop"));
    assert_eq!(order, [(market, butcher), (butcher, cheese)]);
}

#[test]
fn when_the_core_stops_between_two_links_the_rest_are_not_sent_and_the_ticks_stay() {
    let (t, _) = booked("payments-stops-book");
    let first = t.call(reply::BROWSE, page(0, 60));
    let scratch = scratch("payments-stops");
    let browse = format!(r#"            *) answer "$line" {} ;;"#, quoted(&first));
    let arms = r#"        link.create) held=$line ;;"#;
    let mut o = Open::over_the_fake(fake(&scratch, &browse, arms), Panel::Payments);
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    for name in ["Cheese shop", "Market stall", "Butcher"] {
        let at = o.text(name);
        o.click(at);
        o.sync();
    }
    o.click_on(&link_label(3));
    heard_all(state);
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !p.saving.get_untracked()
    });
    o.sync();
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    assert_eq!(p.ticked.with_untracked(Vec::len), 3);
    assert_eq!(
        p.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
}

/// Over the fake core: another tab shown, the book written to from there
/// ("anything", which the fake answers), and the payments tab shown again,
/// with what the core answered since heard.
fn away_written_and_back(o: &mut Open) {
    let state = o.state;
    state.open(Panel::Rules);
    o.sync();
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    state.open(Panel::Payments);
    o.sync();
    heard_all(state);
    o.sync();
}

/// Clicks the rows of the payments described as `names`, which ticks them.
fn tick_rows(o: &mut Open, names: &[&str]) {
    for name in names {
        let at = o.text(name);
        o.click(at);
        o.sync();
    }
}

#[test]
fn while_a_look_is_checking_save_delete_the_keys_and_link_n_do_nothing() {
    // The cheese shop's answer is held until it is let go; the butcher's
    // comes at once. Both are the payments as they were.
    let (mut o, scratch, _t, made) = like_a_book("payments-look-held", |t, made| {
        format!(
            r#"        txn.get) case $line in
            *'"id":{cheese}'[,}}]*) held=$line ;;
            *) answer "$line" {butcher} ;;
        esac ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" {same}; answer "$line" '[]' ;;"#,
            cheese = made.cheese,
            butcher = quoted(&t.call(reply::GET, json!({ "id": made.butcher }))),
            same = quoted(&t.call(reply::GET, json!({ "id": made.cheese }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Cheese shop", "Butcher"]);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    o.click_on(DELETE);
    assert!(p.edit.armed.get_untracked());
    away_written_and_back(&mut o);
    assert!(p.checking.get_untracked());
    assert_eq!(scratch.asked(reply::GET).len(), 2);
    // Delete armed, Save, Enter, Ctrl+Enter and "Link 2": nothing is sent.
    o.click_on(DELETE_ARMED);
    o.click_on("Save");
    p.edit.inputs.amount.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    o.key(NamedKey::Enter, CTRL);
    o.click_on(&link_label(2));
    heard_all(state);
    for method in [reply::UPDATE, DELETE_METHOD, LINK_METHOD] {
        assert!(scratch.asked(method).is_empty(), "{method}");
    }
    assert!(p.edit.armed.get_untracked(), "still armed");
    // Found the same: the pane, the ticks and what was armed stay, and each
    // acts again.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!p.checking.get_untracked());
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert_eq!(p.ticked.with_untracked(Vec::len), 2);
    assert_eq!(p.said.get_untracked(), None);
    o.click_on(&link_label(2));
    heard_all(state);
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    o.click_on(DELETE_ARMED);
    heard_all(state);
    assert_eq!(scratch.asked(DELETE_METHOD), [json!({ "id": made.cheese })]);
}

#[test]
fn while_a_look_is_checking_the_followed_payment_unlink_does_nothing_and_the_thread_waits() {
    let (mut o, scratch, _t, made) = like_a_book("payments-look-unlink", |t, made| {
        format!(
            r#"        link.chain) answer "$line" {chain} ;;
        txn.get) held=$line ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" {same}; answer "$line" '[]' ;;"#,
            chain = quoted(&t.call(reply::CHAIN, json!({ "txn_id": made.paid_off }))),
            same = quoted(&t.call(reply::GET, json!({ "id": made.paid_off }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Thread(made.paid_off));
    heard_all(state);
    o.sync();
    assert!(o.says("THREAD — 2 payments"));
    o.click_on(UNLINK);
    assert!(p.thread.armed.get_untracked().is_some());
    away_written_and_back(&mut o);
    assert!(p.checking.get_untracked());
    assert_eq!(scratch.asked(reply::CHAIN).len(), 1, "the thread waits for the look");
    o.click_on(UNLINK_ARMED);
    heard_all(state);
    assert!(scratch.asked(UNLINK_METHOD).is_empty());
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!p.checking.get_untracked());
    assert_eq!(p.pane.get_untracked(), Some(Pane::Thread(made.paid_off)));
    assert_eq!(scratch.asked(reply::CHAIN).len(), 2, "asked once it is found the same");
    o.click_on(UNLINK_ARMED);
    heard_all(state);
    assert_eq!(scratch.asked(UNLINK_METHOD).len(), 1);
}

#[test]
fn an_answer_to_an_older_look_is_dropped() {
    // The first look's answer is held, and then refused as not found; the
    // second's comes at once and is the payment as it was.
    let (mut o, _scratch, _t, made) = like_a_book("payments-look-older", |t, made| {
        format!(
            r#"        txn.get) if [ -z "$held" ]; then held=$line; else answer "$line" {same}; fi ;;
        anything) answer "$line" '{{}}' ;;
        release) printf '{{"id":%s,"error":{{"code":"not_found","message":"no such transaction: {cheese}"}}}}\n' "$(id_of "$held")"; answer "$line" '[]' ;;"#,
            same = quoted(&t.call(reply::GET, json!({ "id": made.cheese }))),
            cheese = made.cheese,
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    away_written_and_back(&mut o);
    assert!(p.checking.get_untracked());
    away_written_and_back(&mut o);
    assert!(!p.checking.get_untracked(), "the newer look is done");
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)), "the older is dropped");
    assert_eq!(p.said.get_untracked(), None);
    assert!(!p.checking.get_untracked());
}

#[test]
fn a_look_the_core_refuses_for_another_reason_lets_go_of_what_it_could_not_check() {
    let (mut o, _scratch, _t, made) = like_a_book("payments-look-refused", |_, _| {
        r#"        txn.get) printf '{"id":%s,"error":{"code":"sql","message":"disk I/O error"}}\n' "$(id_of "$line")" ;;
        anything) answer "$line" '{}' ;;"#
            .to_owned()
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Butcher"]);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    away_written_and_back(&mut o);
    assert_eq!(p.pane.get_untracked(), None);
    assert!(p.ticked.with_untracked(Vec::is_empty));
    let words = lost_words(Some((Pane::Edit(made.cheese), "Cheese shop")), 1);
    assert_eq!(p.said.get_untracked(), words.map(Said::error));
    assert_eq!(state.core.error.get_untracked(), "", "asked quietly");
}

#[test]
fn a_look_the_core_stops_before_answering_lets_go_of_what_it_could_not_check() {
    let (mut o, _scratch, _t, made) = like_a_book("payments-look-stopped", |_, _| {
        r#"        txn.get) held=$line ;;
        anything) answer "$line" '{}' ;;"#
            .to_owned()
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Cheese shop"]);
    open_pane(state, Pane::Thread(made.butcher));
    o.sync();
    away_written_and_back(&mut o);
    assert!(p.checking.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !p.checking.get_untracked()
    });
    o.sync();
    assert_eq!(p.pane.get_untracked(), None);
    assert!(p.ticked.with_untracked(Vec::is_empty));
    let words = lost_words(Some((Pane::Thread(made.butcher), "Butcher")), 1);
    assert_eq!(p.said.get_untracked(), words.map(Said::error));
}

#[test]
fn while_a_look_is_checking_the_status_line_says_so_in_faint_words_until_it_ends() {
    let (mut o, _scratch, _t, made) = like_a_book("payments-look-says", |t, made| {
        format!(
            r#"        txn.get) held=$line ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" {same}; answer "$line" '[]' ;;"#,
            same = quoted(&t.call(reply::GET, json!({ "id": made.cheese }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    assert!(!o.says(CHECKING));
    away_written_and_back(&mut o);
    assert!(p.checking.get_untracked());
    let line = o.in_the_panel(CHECKING);
    assert_eq!(o.drawn_in(start_of(line)), token(TEXT_FAINT), "faint, not amber");
    // Found the same: the words go, and nothing is said in their place.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!p.checking.get_untracked());
    assert!(!o.says(CHECKING));
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert_eq!(p.said.get_untracked(), None);
}

// ---- rows asked for before the book's last write ----

#[test]
fn a_row_opens_and_ticks_nothing_until_the_list_asked_after_the_last_write_has_come() {
    // Her rule for UPCOMING's rows (7/12/2026), in the register. Another
    // tab deletes the newest payment, the cheese shop, and records one the
    // book gives its id. As the tab shows again the old list is on screen
    // until the new one comes, the cheese shop's row on what is now
    // "Stamps".
    let (t, made) = booked("payments-stale-book");
    let first = t.call(reply::BROWSE, page(0, 60));
    t.call("txn.delete", json!({ "id": made.cheese }));
    let again = stamps(&t);
    let created = t.call("txn.create", again);
    assert_eq!(created["id"].as_i64(), Some(made.cheese), "the id is given again");
    let second = t.call(reply::BROWSE, page(0, 60));
    let balances = t.call("account.balances", json!({ "as_of": "2026-12-05" }));
    let currencies = t.call("currency.list", json!({}));
    let scratch = scratch("payments-stale");
    let browse = format!(
        r#"            *) if [ -z "$seen" ]; then seen=1; answer "$line" {}; else held=$line; fi ;;"#,
        quoted(&first)
    );
    let arms = format!(
        r#"        account.balances) answer "$line" {} ;;
        currency.list) answer "$line" {} ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
        quoted(&balances),
        quoted(&currencies),
        quoted(&second),
    );
    let mut o = Open::over_the_fake(fake(&scratch, &browse, &arms), Panel::Payments);
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    assert!(untrack(|| rows_are_current(state)));
    state.open(Panel::Rules);
    o.sync();
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    state.open(Panel::Payments);
    o.sync();
    heard_all(state);
    assert_eq!(scratch.asked(reply::BROWSE).len(), 2);
    assert!(p.loading.get_untracked(), "the list asked again has not come");
    assert!(!untrack(|| rows_are_current(state)));
    assert!(o.says("Cheese shop"), "the list of before still shows");
    // Neither ✎, nor ⛓, nor a click on the row, nor its tick does anything.
    let pencil = icons::CREATE.ch.to_string();
    let at = on_the_row(&mut o, "Cheese shop", &pencil);
    o.click(at);
    o.sync();
    let link = icons::INSERT_LINK.ch.to_string();
    let at = on_the_row(&mut o, "Cheese shop", &link);
    o.click(at);
    o.sync();
    let at = o.text("Cheese shop");
    o.click(at);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    toggle(state, made.cheese);
    toggle(state, made.butcher);
    o.sync();
    assert_eq!(p.pane.get_untracked(), None);
    assert!(p.ticked.with_untracked(Vec::is_empty));
    // The list asked again comes: the row is "Stamps", and nothing was
    // open or ticked on the cheese shop to be saved over it or linked.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!p.loading.get_untracked());
    assert!(untrack(|| rows_are_current(state)));
    let listed = p.rows.with_untracked(|rows| {
        rows.iter()
            .find(|row| row.id == made.cheese)
            .map(|row| row.description.clone())
    });
    assert_eq!(listed.as_deref(), Some("Stamps"));
    assert!(!o.says("Cheese shop"));
    assert!(scratch.asked(reply::UPDATE).is_empty());
    assert!(scratch.asked(LINK_METHOD).is_empty());
    assert!(scratch.asked(reply::GET).is_empty(), "nothing open or ticked to look at");
    // Each row opens and ticks again, on the payment it now is.
    let at = on_the_row(&mut o, "Stamps", &pencil);
    o.click(at);
    o.sync();
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert_eq!(p.edit.description.get_untracked(), "Stamps");
    let at = o.text("Butcher");
    o.click(at);
    o.sync();
    assert_eq!(
        p.ticked.with_untracked(|ticks| ticks.iter().map(|tick| tick.id).collect::<Vec<_>>()),
        [made.butcher]
    );
}

// ---- whose write the register follows the book past ----

/// "Link N" for the market stall, the butcher and the bakery, the editor
/// open on the cheese shop, the first link held until it is let go, and
/// the tab left for the rules while it is in flight; with `elsewhere`,
/// the rules write to the book meanwhile. The links end while the tab is
/// hidden, and it shows again.
fn link_n_ends_while_hidden(name: &str, elsewhere: bool) -> (Open, Scratch, MorePayments) {
    let (mut o, scratch, _t, made) = like_a_book(name, |t, made| {
        format!(
            r#"        link.create) if [ -z "$first" ]; then first=1; held=$line; else answer "$line" '{{}}'; fi ;;
        txn.get) answer "$line" {same} ;;
        anything) answer "$line" '{{}}' ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
            same = quoted(&t.call(reply::GET, json!({ "id": made.cheese }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Market stall", "Butcher", "Bakery"]);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    o.click_on(&link_label(3));
    assert!(p.linking.get_untracked());
    state.open(Panel::Rules);
    o.sync();
    if elsewhere {
        state.write("anything", json!({}), |_| {});
        heard_all(state);
    }
    state.request("release", json!({}), |_| {});
    until("the links are sent", || {
        pump();
        !p.linking.get_untracked()
    });
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 2);
    assert!(scratch.asked(reply::GET).is_empty(), "nothing is looked at while hidden");
    state.open(Panel::Payments);
    o.sync();
    heard_all(state);
    heard_all(state);
    o.sync();
    (o, scratch, made)
}

#[test]
fn link_n_ending_while_the_tab_is_hidden_leaves_another_tabs_write_to_be_looked_at() {
    let (o, scratch, made) = link_n_ends_while_hidden("payments-link-hidden", true);
    let p = o.state.payments;
    assert_eq!(scratch.asked(reply::GET), [json!({ "id": made.cheese })]);
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)), "found the same");
    assert!(p.ticked.with_untracked(Vec::is_empty), "the links took the ticks");
}

#[test]
fn link_n_ending_while_the_tab_is_hidden_with_no_other_write_starts_no_look() {
    let (o, scratch, made) = link_n_ends_while_hidden("payments-link-hidden-own", false);
    assert!(scratch.asked(reply::GET).is_empty(), "its own links");
    assert_eq!(o.state.payments.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
}

#[test]
fn another_tabs_write_answered_while_the_tab_shows_is_looked_at() {
    // The rules' write is in flight as the tab shows again, and is answered
    // while it shows: the cheese shop open is found the same, the butcher
    // ticked is gone.
    let (mut o, scratch, _t, made) = like_a_book("payments-inflight", |t, made| {
        format!(
            r#"        txn.get) case $line in
            *'"id":{cheese}'[,}}]*) answer "$line" {same} ;;
            *) printf '{{"id":%s,"error":{{"code":"not_found","message":"no such transaction"}}}}\n' "$(id_of "$line")" ;;
        esac ;;
        anything) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
            cheese = made.cheese,
            same = quoted(&t.call(reply::GET, json!({ "id": made.cheese }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    toggle(state, made.butcher);
    o.sync();
    state.open(Panel::Rules);
    o.sync();
    state.write("anything", json!({}), |_| {});
    state.open(Panel::Payments);
    o.sync();
    heard_all(state);
    assert!(scratch.asked(reply::GET).is_empty(), "nothing written yet");
    let before = state.core.revision.get_untracked();
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(state.core.revision.get_untracked(), before + 1, "the other tab's write");
    let mut asked: Vec<i64> = scratch
        .asked(reply::GET)
        .iter()
        .map(|asked| asked["id"].as_i64().unwrap())
        .collect();
    asked.sort_unstable();
    let mut both = vec![made.cheese, made.butcher];
    both.sort_unstable();
    assert_eq!(asked, both);
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert!(p.ticked.with_untracked(Vec::is_empty));
    assert_eq!(p.said.get_untracked(), lost_words(None, 1).map(Said::error));
}

/// Lets in what the core answered as the window does: each drain of the
/// toolkit's channels in a batch (`Ui::poll_images`), so that what follows
/// the book runs once the callbacks have, where [`heard_all`] lets each
/// effect run as a signal it reads is set.
fn heard_all_in_a_batch(state: AppState) {
    let last = Rc::new(Cell::new(false));
    let told = last.clone();
    state.request("account.list", json!({}), move |_| told.set(true));
    until("the core has read every call", || {
        batch(pump);
        last.get()
    });
}

/// The register's own write, which `act` makes from the window over the
/// fake core with the butcher and the bakery ticked, answered while the
/// tab shows and heard either way ([`heard_all_in_a_batch`]): the book
/// moves on, the list is asked for again, and no look follows, for what is
/// open and ticked.
fn own_write_starts_no_look(name: &str, method: &str, act: impl Fn(&mut Open, &MorePayments)) {
    for batched in [false, true] {
        let (mut o, scratch, _t, made) = like_a_book(&format!("{name}-{batched}"), |t, made| {
            format!(
                r#"        link.chain) answer "$line" {chain} ;;"#,
                chain = quoted(&t.call(reply::CHAIN, json!({ "txn_id": made.paid_off }))),
            )
        });
        let (state, p) = (o.state, o.state.payments);
        heard_all(state);
        o.sync();
        tick_rows(&mut o, &["Butcher", "Bakery"]);
        let (revision, browsed) = (state.core.revision.get_untracked(), scratch.asked(reply::BROWSE).len());
        act(&mut o, &made);
        if batched {
            heard_all_in_a_batch(state);
        } else {
            heard_all(state);
        }
        heard_all(state);
        o.sync();
        assert_eq!(scratch.asked(method).len(), 1, "{name}, batched {batched}");
        assert!(state.core.revision.get_untracked() > revision, "{name}, batched {batched}");
        assert!(scratch.asked(reply::BROWSE).len() > browsed, "{name}, batched {batched}");
        assert!(scratch.asked(reply::GET).is_empty(), "{name}, batched {batched}: no look");
        assert!(!p.checking.get_untracked());
        assert!(!o.says(CHECKING));
    }
}

#[test]
fn the_editors_save_starts_no_look() {
    own_write_starts_no_look("payments-own-save", reply::UPDATE, |o, made| {
        open_pane(o.state, Pane::Edit(made.cheese));
        o.sync();
        o.click_on("Save");
    });
}

#[test]
fn the_editors_delete_starts_no_look() {
    own_write_starts_no_look("payments-own-delete", DELETE_METHOD, |o, made| {
        open_pane(o.state, Pane::Edit(made.cheese));
        o.sync();
        o.click_on(DELETE);
        o.click_on(DELETE_ARMED);
    });
}

#[test]
fn the_threads_unlink_starts_no_look() {
    own_write_starts_no_look("payments-own-unlink", UNLINK_METHOD, |o, made| {
        open_pane(o.state, Pane::Thread(made.paid_off));
        heard_all(o.state);
        o.sync();
        o.click_on(UNLINK);
        o.click_on(UNLINK_ARMED);
    });
}

#[test]
fn link_n_starts_no_look() {
    // The ticks go with the links: the editor open is what a look would
    // ask about.
    own_write_starts_no_look("payments-own-link", LINK_METHOD, |o, made| {
        open_pane(o.state, Pane::Edit(made.cheese));
        o.sync();
        o.click_on(&link_label(2));
    });
}

// ---- another tab's write in flight ----

/// Arms of a `case` over a `txn.get` line that answer each of the payments
/// `ids` as the book `t` has it now.
fn found_the_same(t: &Throwaway, ids: &[i64]) -> String {
    ids.iter()
        .map(|id| {
            let now = quoted(&t.call(reply::GET, json!({ "id": id })));
            format!(r#"            *'"id":{id}'[,}}]*) answer "$line" {now} ;;"#)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Over the fake core: another tab shown, a write sent from there
/// ("anything", which the fake holds until "release"), and the payments tab
/// shown again, with what the core answered since heard.
fn away_writing_and_back(o: &mut Open) {
    let state = o.state;
    state.open(Panel::Rules);
    o.sync();
    state.write("anything", json!({}), |_| {});
    state.open(Panel::Payments);
    o.sync();
    heard_all(state);
    o.sync();
}

#[test]
fn while_another_tabs_write_is_in_flight_nothing_is_written_and_no_row_opens_or_ticks() {
    // The reviewer's first probe (10/12/2026): the editor open on the
    // cheese shop, and a write the recurring tab sent still unanswered as
    // the tab shows again. Nothing is answered, so the rows are current,
    // but the core would do that write before anything sent now.
    let (mut o, scratch, t, made) = like_a_book("payments-behind", |t, made| {
        format!(
            r#"        txn.get) case $line in
{gets}
        esac ;;
        link.chain) answer "$line" {chain} ;;
        anything) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
            gets = found_the_same(t, &[made.cheese, made.butcher, made.paid_off]),
            chain = quoted(&t.call(reply::CHAIN, json!({ "txn_id": made.paid_off }))),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    let link = (id_of(&t, "From savings"), made.paid_off);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    away_writing_and_back(&mut o);
    assert_eq!(state.core.writing.get_untracked(), 1);
    assert!(untrack(|| rows_are_current(state)), "nothing answered yet");
    assert!(untrack(|| p.elsewhere() && p.held()));
    // The status line says why, faint.
    let line = o.in_the_panel(WAITING);
    assert_eq!(o.drawn_in(start_of(line)), token(TEXT_FAINT));
    // Save, Enter, Ctrl+Enter, Delete and unlink send nothing.
    o.click_on("Save");
    p.edit.inputs.amount.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    o.key(NamedKey::Enter, CTRL);
    o.click_on(DELETE);
    thread::unlink(state, link);
    heard_all(state);
    assert!(scratch.asked(reply::UPDATE).is_empty());
    assert!(scratch.asked(UNLINK_METHOD).is_empty());
    assert!(!p.edit.armed.get_untracked(), "Delete is off");
    // A row ticks nothing, and its ⛓ opens nothing.
    tick_rows(&mut o, &["Butcher"]);
    assert!(p.ticked.with_untracked(Vec::is_empty));
    open_pane(state, Pane::Thread(made.butcher));
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    // Answered: the book has moved on, a look finds the cheese shop the
    // same, the words go, and then Save sends and a row ticks.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(state.core.writing.get_untracked(), 0);
    assert_eq!(scratch.asked(reply::GET), [json!({ "id": made.cheese })]);
    assert!(!untrack(|| p.held()));
    assert!(!o.says(WAITING));
    o.click_on("Save");
    heard_all(state);
    assert_eq!(scratch.asked(reply::UPDATE).len(), 1);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Butcher"]);
    assert_eq!(p.ticked.with_untracked(Vec::len), 1);
    // The thread followed, and another write sent from another tab: its
    // unlink pressed twice, and a call, send nothing either. Answered,
    // unlink unlinks.
    open_pane(state, Pane::Thread(made.paid_off));
    heard_all(state);
    o.sync();
    assert!(o.says("THREAD — 2 payments"));
    away_writing_and_back(&mut o);
    assert!(untrack(|| p.elsewhere()) && o.says(WAITING));
    o.click_on(UNLINK);
    o.click_on(UNLINK);
    thread::unlink(state, link);
    heard_all(state);
    assert!(scratch.asked(UNLINK_METHOD).is_empty());
    assert_eq!(p.thread.armed.get_untracked(), None);
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!untrack(|| p.held()) && !o.says(WAITING));
    o.click_on(UNLINK);
    o.click_on(UNLINK_ARMED);
    heard_all(state);
    assert_eq!(
        scratch.asked(UNLINK_METHOD),
        [json!({ "from_txn": link.0, "to_txn": link.1 })]
    );
}

#[test]
fn link_n_waits_for_a_write_another_tab_sent_and_links_once_it_is_answered() {
    // The reviewer's second probe (10/12/2026).
    let (mut o, scratch, _t, _) = like_a_book("payments-behind-link", |t, made| {
        format!(
            r#"        txn.get) case $line in
{gets}
        esac ;;
        anything) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
            gets = found_the_same(t, &[made.butcher, id_of(t, "Bakery")]),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Butcher", "Bakery"]);
    away_writing_and_back(&mut o);
    o.click_on(&link_label(2));
    heard_all(state);
    assert!(scratch.asked(LINK_METHOD).is_empty());
    assert_eq!(p.ticked.with_untracked(Vec::len), 2);
    // Answered: a look finds both the same, and "Link 2" links them.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(reply::GET).len(), 2);
    assert_eq!(p.ticked.with_untracked(Vec::len), 2);
    o.click_on(&link_label(2));
    heard_all(state);
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
}

#[test]
fn link_n_stops_between_two_links_when_another_tabs_write_is_sent_and_keeps_the_ticks() {
    // A write sent while the first link is in flight is done before the
    // second would be. The links stop, every tick kept, and the second
    // press of Link sends the first again, which the book has: counted as
    // made.
    let (mut o, scratch, t, made) = like_a_book("payments-link-stops", |t, made| {
        let ids = [id_of(t, "Market stall"), made.butcher, made.cheese];
        format!(
            r#"        link.create) if [ -z "$again" ]; then held=$line
            else case $line in
                *'"to_txn":{butcher}'[,}}]*) printf '{{"id":%s,"error":{{"code":"already_linked","message":"those two payments are linked already"}}}}\n' "$(id_of "$line")" ;;
                *) answer "$line" '{{}}' ;;
            esac; fi ;;
        txn.get) case $line in
{gets}
        esac ;;
        anything) other=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;
        let-go) again=1; answer "$other" '{{}}'; answer "$line" '[]' ;;"#,
            butcher = made.butcher,
            gets = found_the_same(t, &ids),
        )
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    tick_rows(&mut o, &["Cheese shop", "Market stall", "Butcher"]);
    o.click_on(&link_label(3));
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    state.write("anything", json!({}), |_| {});
    assert_eq!(state.core.writing.get_untracked(), 2);
    // The first link is answered while the other write is in flight.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1, "the second is not sent");
    assert!(!p.saving.get_untracked() && !p.linking.get_untracked());
    assert_eq!(p.ticked.with_untracked(Vec::len), 3);
    let words = stopped_linking(1, 2);
    assert_eq!(p.said.get_untracked(), Some(Said::error(words.clone())));
    // Link is off until the other write is answered, and meanwhile the
    // status line says that it waits, in the stop's place.
    assert!(o.says(WAITING) && !o.says(&words));
    o.click_on(&link_label(3));
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    // Answered: a look finds the three the same, they stay ticked, and the
    // stop is said, in amber.
    state.request("let-go", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(reply::GET).len(), 3);
    assert_eq!(p.ticked.with_untracked(Vec::len), 3);
    assert!(!o.says(WAITING));
    let line = o.in_the_panel(&words);
    assert_eq!(o.drawn_in(start_of(line)), token(WARN_AMBER));
    // Pressed again: the first link the book has counts as made, and the
    // second is made.
    o.click_on(&link_label(3));
    heard_all(state);
    heard_all(state);
    o.sync();
    let sent: Vec<(i64, i64)> = scratch
        .asked(LINK_METHOD)
        .iter()
        .map(|asked| (asked["from_txn"].as_i64().unwrap(), asked["to_txn"].as_i64().unwrap()))
        .collect();
    let market = id_of(&t, "Market stall");
    assert_eq!(
        sent,
        [(market, made.butcher), (market, made.butcher), (made.butcher, made.cheese)]
    );
    assert!(p.ticked.with_untracked(Vec::is_empty));
    assert_eq!(p.said.get_untracked(), None, "nothing failed");
}

#[test]
fn the_registers_own_write_in_flight_is_no_other_tabs_and_each_is_let_go_as_it_is_answered() {
    let (mut o, _scratch, _t, made) = like_a_book("payments-own-inflight", |_, _| {
        r#"        txn.update) held=$line ;;
        anything) other=$line ;;
        release) answer "$held" '{}'; answer "$line" '[]' ;;
        let-go) answer "$other" '{}'; answer "$line" '[]' ;;"#
            .to_owned()
    });
    let (state, p) = (o.state, o.state.payments);
    heard_all(state);
    o.sync();
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    o.click_on("Save");
    heard_all(state);
    assert!(p.saving.get_untracked());
    assert_eq!(state.core.writing.get_untracked(), 1);
    assert!(!untrack(|| p.elsewhere()), "its own");
    o.sync();
    assert!(!o.says(WAITING), "it waits for no write of its own");
    // Another tab's sent meanwhile is another's.
    state.write("anything", json!({}), |_| {});
    assert!(untrack(|| p.elsewhere()));
    o.sync();
    assert!(o.says(WAITING));
    // Its own answered, the other still holds the register.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!p.saving.get_untracked());
    assert_eq!(p.pane.get_untracked(), None, "saved");
    assert_eq!(state.core.writing.get_untracked(), 1);
    assert!(untrack(|| p.elsewhere() && p.held()));
    assert!(o.says(WAITING));
    // And once the other is answered, nothing does.
    state.request("let-go", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(state.core.writing.get_untracked(), 0);
    assert!(!untrack(|| p.held()));
    assert!(!o.says(WAITING));
}
