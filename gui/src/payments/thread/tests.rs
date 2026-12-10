//! The payments' thread pane: `link.chain`'s answer read from what a
//! throwaway book answers through `minka_ledger::Book`, what the pane
//! makes of it (`model`), and the pane itself in a window with no GPU over
//! such a book, which writes down what it is asked, and over the fake core
//! process.

use super::model::*;
use super::*;
use crate::core::tests::quoted;
use crate::frame::tests::{Throwaway, token};
use crate::kit::messages::{Said, Write};
use crate::model::reply::{Posting, Txn};
use crate::model::tests::scales as scales_of;
use crate::payments::model::Pane;
use crate::payments::{open_pane, write_own};
use crate::payments::tests::{Over, TALL, account, booked, id_of, like_a_book, payment};
use crate::shot::{MorePayments, rest_back_in};
use crate::state::tests::heard_all;
use crate::theme::{OK_GREEN, RED};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use minka_ipc::fake::until;
use serde_json::Value;

/// What the book answers to `link.chain` for payment `id`.
fn chain_of(t: &Throwaway, id: i64) -> Value {
    t.call(reply::CHAIN, json!({ "txn_id": id }))
}

/// The thread of three the pictures draw ([`rest_back_in`]), written
/// straight to the book: the id of "Rest back to savings".
fn rest_back(t: &Throwaway, made: &MorePayments) -> i64 {
    let call = &mut |method: &str, params: Value| {
        t.book
            .borrow_mut()
            .call(method, params)
            .map_err(|e| e.message)
    };
    rest_back_in(call, made).unwrap()
}

#[test]
fn the_reader_reads_what_a_book_answers_to_link_chain() {
    let (t, made) = booked("thread-reader");
    let from_savings = id_of(&t, "From savings");
    let chain = reply::chain(&chain_of(&t, made.paid_off)).unwrap();
    assert_eq!(chain.root, made.paid_off);
    assert!(!chain.truncated);
    let nodes: Vec<(i64, bool, Option<i64>)> = chain
        .nodes
        .iter()
        .map(|member| (member.txn.id, member.is_root, member.depth))
        .collect();
    assert!(nodes.contains(&(made.paid_off, true, Some(0))), "{nodes:?}");
    assert!(nodes.contains(&(from_savings, false, Some(1))), "{nodes:?}");
    assert_eq!(nodes.len(), 2);
    let paid_off = chain.nodes.iter().find(|m| m.is_root).unwrap();
    assert_eq!(paid_off.txn.description, "Card paid off");
    assert_eq!(paid_off.txn.links, 1);
    assert_eq!(
        chain.edges,
        [Edge {
            from: from_savings,
            to: made.paid_off,
            note: None
        }]
    );
    let mut left: Vec<(String, String, i64)> = chain
        .residual
        .iter()
        .map(|r| (r.account.clone(), r.currency.clone(), r.amount_minor))
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            ("Card".to_owned(), "GBP".to_owned(), 12_000),
            ("Current".to_owned(), "GBP".to_owned(), 18_000),
            ("Savings".to_owned(), "GBP".to_owned(), -30_000),
        ]
    );
    // An account the money passed straight through is not listed.
    let rest = rest_back(&t, &made);
    let chain = reply::chain(&chain_of(&t, rest)).unwrap();
    assert_eq!(chain.nodes.len(), 3);
    assert!(chain.residual.iter().all(|r| r.account != "Current"), "{:?}", chain.residual);
    // An answer that is not what was asked does not read.
    assert!(reply::chain(&json!({ "root": 1, "nodes": [] })).is_err());
    assert!(reply::chain(&json!([])).is_err());
}

fn member(id: i64, on: (i32, u32, u32), is_root: bool) -> Member {
    Member {
        txn: Txn {
            id,
            occurred_on: day(on.0, on.1, on.2),
            description: format!("#{id}"),
            payee: None,
            source: "manual".into(),
            links: 1,
            postings: Vec::<Posting>::new(),
        },
        depth: Some(0),
        is_root,
    }
}

#[test]
fn what_the_pane_makes_of_a_thread_is_the_qmls() {
    // :978-981.
    assert_eq!(title(None), "THREAD");
    let chain = Chain {
        root: 9,
        nodes: vec![
            member(9, (2026, 11, 26), true),
            member(12, (2026, 11, 25), false),
            member(4, (2026, 11, 25), false),
        ],
        edges: vec![],
        residual: vec![],
        truncated: false,
    };
    assert_eq!(title(Some(&chain)), "THREAD — 3 payments");
    let one = Chain {
        nodes: vec![member(9, (2026, 11, 26), true)],
        ..chain.clone()
    };
    assert_eq!(title(Some(&one)), "THREAD — 1 payment");
    // By date, then by id (:1072-1074).
    let order: Vec<i64> = in_order(&chain).iter().map(|m| m.txn.id).collect();
    assert_eq!(order, [4, 12, 9]);
    // :1143-1144.
    let edge = |note: Option<&str>| Edge {
        from: 3,
        to: 5,
        note: note.map(str::to_owned),
    };
    assert_eq!(edge_words(&edge(None)), "#3 → #5");
    assert_eq!(edge_words(&edge(Some(""))), "#3 → #5");
    assert_eq!(edge_words(&edge(Some("paid back"))), "#3 → #5  paid back");
    // :1037-1052.
    let scales = scales_of(&[("GBP", 2), ("JPY", 0)]);
    let left = |amount_minor: i64, currency: &str| Residual {
        account: "Savings".into(),
        kind: "asset".into(),
        currency: currency.into(),
        amount_minor,
    };
    assert_eq!(
        left_on(&left(-12_000, "GBP"), &scales),
        ("-120.00".to_owned(), "GBP  Savings".to_owned())
    );
    assert_eq!(left_on(&left(500, "JPY"), &scales).0, "500");
}

#[test]
fn the_thread_is_asked_as_it_opens_and_shows_where_the_money_ended_up() {
    let (t, made) = booked("thread-shows");
    let from_savings = id_of(&t, "From savings");
    let mut w = Over::high(t, Panel::Payments, TALL);
    let state = w.state();
    w.taken(reply::CHAIN);
    open_pane(state, Pane::Thread(made.paid_off));
    w.o.sync();
    assert_eq!(w.taken(reply::CHAIN), [json!({ "txn_id": made.paid_off })]);
    assert!(w.o.says("THREAD — 2 payments"));
    assert!(w.o.says(ENDED_UP) && w.o.says(THROUGH) && w.o.says(LINKS));
    assert!(!w.o.says(NOTHING_LINKED));
    for (amount, account, hex) in [
        ("-300.00", "GBP  Savings", RED),
        ("180.00", "GBP  Current", OK_GREEN),
        ("120.00", "GBP  Card", OK_GREEN),
    ] {
        assert!(w.o.says(account), "{account}");
        let at = w.o.text(amount);
        assert_eq!(w.o.drawn_in(at), token(hex), "{amount}");
    }
    assert!(w.o.says(&format!("#{from_savings} → #{}", made.paid_off)));
    assert!(w.o.says("25/11/2026"));
    assert!(w.o.says("Savings → Current") && w.o.says("Current → Card"));
    // A payment with nothing linked says how to link it.
    open_pane(state, Pane::Thread(made.cheese));
    w.o.sync();
    assert_eq!(w.taken(reply::CHAIN), [json!({ "txn_id": made.cheese })]);
    assert!(w.o.says("THREAD — 1 payment"));
    assert!(w.o.says(NOTHING_LINKED));
    assert!(!w.o.says(LINKS));
}

#[test]
fn the_thread_is_asked_again_after_each_write_while_it_shows_and_when_it_shows_again() {
    let (t, made) = booked("thread-again");
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let mut w = Over::new(t, Panel::Payments);
    let state = w.state();
    open_pane(state, Pane::Thread(made.paid_off));
    w.o.sync();
    assert_eq!(w.taken(reply::CHAIN).len(), 1);
    w.write("txn.create", payment("2026-12-01", "Stamps", current, groceries, 250));
    assert_eq!(w.taken(reply::CHAIN), [json!({ "txn_id": made.paid_off })]);
    // Not while another tab shows, and once as it shows again.
    state.open(Panel::Overview);
    w.o.sync();
    w.write("txn.create", payment("2026-12-01", "Envelopes", current, groceries, 150));
    assert!(w.taken(reply::CHAIN).is_empty());
    state.open(Panel::Payments);
    w.o.sync();
    assert_eq!(w.taken(reply::CHAIN).len(), 1);
    // Nothing written meanwhile: nothing asked.
    state.open(Panel::Overview);
    w.o.sync();
    state.open(Panel::Payments);
    w.o.sync();
    assert!(w.taken(reply::CHAIN).is_empty());
}

#[test]
fn a_thread_the_core_refuses_takes_the_one_shown_away() {
    // :450.
    let (t, made) = booked("thread-refused");
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let mut w = Over::high(t, Panel::Payments, TALL);
    let state = w.state();
    open_pane(state, Pane::Thread(made.paid_off));
    w.o.sync();
    assert!(w.o.says("THREAD — 2 payments") && w.o.says(UNLINK));
    // Deleted behind the window's back, then asked again as the register
    // writes: the core refuses, and nothing of the thread is left. The
    // register's own write starts no look at the book, which would close
    // the pane on a payment gone first (`payments::look`).
    w.t.call("txn.delete", json!({ "id": made.paid_off }));
    w.taken(reply::CHAIN);
    let stamps = payment("2026-12-01", "Stamps", current, groceries, 250);
    write_own(state, "txn.create", stamps, |_| {});
    w.o.sync();
    assert!(w.taken(reply::GET).is_empty());
    assert_eq!(w.taken(reply::CHAIN), [json!({ "txn_id": made.paid_off })]);
    assert!(w.p().said.get_untracked().is_some(), "the refusal is said");
    assert_eq!(state.payments.thread.chain.get_untracked(), None);
    assert!(w.o.says(THREAD_TITLE));
    assert!(!w.o.says("THREAD — 2 payments"));
    assert!(!w.o.says(UNLINK) && !w.o.says(ENDED_UP) && !w.o.says(LINKS));
}

#[test]
fn an_answer_to_an_older_question_is_dropped() {
    // The cheese shop's thread is asked for while the card paid off's is
    // held, which the core then answers.
    let (mut o, _scratch, _t, made) = like_a_book("thread-older", |t, made| {
        format!(
            r#"        link.chain) case $line in
            *'"txn_id":{paid_off}'[,}}]*) held=$line ;;
            *) answer "$line" {cheese} ;;
        esac ;;
        release) answer "$held" {paid}; answer "$line" '[]' ;;"#,
            paid_off = made.paid_off,
            cheese = quoted(&chain_of(t, made.cheese)),
            paid = quoted(&chain_of(t, made.paid_off)),
        )
    });
    let (state, t) = (o.state, o.state.payments.thread);
    open_pane(state, Pane::Thread(made.paid_off));
    heard_all(state);
    open_pane(state, Pane::Thread(made.cheese));
    heard_all(state);
    o.sync();
    assert!(o.says("THREAD — 1 payment"));
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(t.chain.get_untracked().map(|chain| chain.root), Some(made.cheese));
    assert!(o.says("THREAD — 1 payment"));
}

#[test]
fn unlink_needs_a_second_press_is_armed_for_one_link_and_disarmed_by_another_pane() {
    let (t, made) = booked("thread-unlink");
    let rest = rest_back(&t, &made);
    let from_savings = id_of(&t, "From savings");
    let mut w = Over::high(t, Panel::Payments, TALL);
    let (state, armed) = (w.state(), w.p().thread.armed);
    open_pane(state, Pane::Thread(made.paid_off));
    w.o.sync();
    assert!(w.o.says("THREAD — 3 payments"));
    let first = format!("#{from_savings} → #{}", made.paid_off);
    let second = format!("#{} → #{rest}", made.paid_off);
    w.o.click_beside(&first, UNLINK);
    assert_eq!(armed.get_untracked(), Some((from_savings, made.paid_off)));
    assert!(w.taken(UNLINK_METHOD).is_empty());
    // The other link armed disarms the first: one at a time.
    w.o.click_beside(&second, UNLINK);
    assert_eq!(armed.get_untracked(), Some((made.paid_off, rest)));
    assert!(w.o.on_the_line_of(&first, UNLINK).width > 0);
    // Another pane disarms it.
    open_pane(state, Pane::Edit(made.cheese));
    w.o.sync();
    open_pane(state, Pane::Thread(made.paid_off));
    w.o.sync();
    assert_eq!(armed.get_untracked(), None);
    assert!(!w.o.says(UNLINK_ARMED));
    // Pressed twice, it unlinks, and the thread is asked for again.
    w.taken(reply::CHAIN);
    w.o.click_beside(&second, UNLINK);
    w.o.click_beside(&second, UNLINK_ARMED);
    assert_eq!(
        w.taken(UNLINK_METHOD),
        [json!({ "from_txn": made.paid_off, "to_txn": rest })]
    );
    assert_eq!(chain_of(&w.t, made.paid_off)["nodes"].as_array().map(Vec::len), Some(2));
    assert_eq!(w.taken(reply::CHAIN).len(), 1);
    assert!(w.o.says("THREAD — 2 payments"));
    assert!(!w.o.says(&second));
    assert_eq!(w.p().said.get_untracked(), None);
}

#[test]
fn an_unlink_pressed_again_while_it_is_in_flight_is_one_write_and_a_core_that_stops_is_said() {
    let (mut o, scratch, _t, made) = like_a_book("thread-once", |t, made| {
        format!(
            r#"        link.chain) answer "$line" {} ;;
        link.delete) held=$line ;;"#,
            quoted(&chain_of(t, made.paid_off))
        )
    });
    let (state, p) = (o.state, o.state.payments);
    open_pane(state, Pane::Thread(made.paid_off));
    heard_all(state);
    o.sync();
    assert!(o.says("THREAD — 2 payments"));
    o.click_on(UNLINK);
    o.click_on(UNLINK_ARMED);
    heard_all(state);
    o.sync();
    assert!(p.saving.get_untracked());
    o.click_on(UNLINK);
    o.click_on(UNLINK);
    heard_all(state);
    assert_eq!(scratch.asked(UNLINK_METHOD).len(), 1);
    assert_eq!(p.thread.armed.get_untracked(), None);
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !p.saving.get_untracked()
    });
    o.sync();
    assert_eq!(p.said.get_untracked(), Some(Said::error(Write::Change.stopped())));
}

#[test]
fn a_thread_that_does_not_read_is_said_above_the_list() {
    let (mut o, _scratch, _t, made) = like_a_book("thread-unread", |_, _| {
        r#"        link.chain) answer "$line" '{"root":1}' ;;"#.to_owned()
    });
    let state = o.state;
    open_pane(state, Pane::Thread(made.paid_off));
    heard_all(state);
    o.sync();
    assert!(state.payments.thread.fault.get_untracked().is_some());
    assert!(o.texts().iter().any(|(text, _)| text.starts_with("could not read")));
    assert!(o.says(THREAD_TITLE));
}
