//! The graph's model: what the core's answer reads as, the collapse of
//! starts and ends and its splits, the simulation step by step, the arrows'
//! paths and what the pointer is over at scales 1 and 1.25, the pair a
//! drop links, forward in time, and what is chosen kept by what it is.

use super::layout::{
    COOLING, FIT_AFTER, Sim, Size, TICK, due, home_x, placed, step,
};
use super::model::*;
use super::picture::{ArrowTone, Button, Chosen, Picture};
use super::shape::{
    ARROW_REACH, Curve, HEAD_GAP, Viewport, ZOOM_LEAST, ZOOM_MOST, arrow_at, curve, head, logical,
    node_at,
};
use crate::core::tests::scratch;
use crate::model::Scales;
use crate::model::reply::{self, Graph, GraphEdge, GraphLink, GraphNode};
use crate::today::tests::day;
use chrono::NaiveDate;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::time::Duration;

/// The canvas the tests draw in: the window's first size less the header,
/// the tabs and the panel's own margins, near enough.
const CANVAS: Size = Size {
    width: 860.0,
    height: 480.0,
};

/// An account of a made graph: its id, name and kind.
#[derive(Clone, Copy)]
pub(crate) struct Acct(pub i64, pub &'static str, pub &'static str);

pub(crate) const SALARY: Acct = Acct(1, "Salary", "income");
pub(crate) const CURRENT: Acct = Acct(2, "Current", "asset");
pub(crate) const GROCERIES: Acct = Acct(3, "Groceries", "expense");
pub(crate) const SAVINGS: Acct = Acct(4, "Savings", "asset");
pub(crate) const WALLET: Acct = Acct(5, "Wallet", "asset");
pub(crate) const SAM: Acct = Acct(6, "Sam", "asset");
pub(crate) const BETS: Acct = Acct(7, "Bets", "expense");
pub(crate) const CARD: Acct = Acct(8, "Card", "liability");

/// A graph as the core answers one, from its nodes, each an account and
/// its payments, and its arrows, each a payment from node to node on a day
/// in 2026: each node's arrows in and out are counted from the arrows.
pub(crate) fn made(
    nodes: &[(Acct, &[i64])],
    edges: &[(i64, usize, usize, (u32, u32))],
    links: &[(i64, i64)],
) -> Graph {
    let mut graph = Graph {
        nodes: nodes
            .iter()
            .map(|(acct, txns)| GraphNode {
                account_id: acct.0,
                account: acct.1.to_owned(),
                kind: acct.2.to_owned(),
                currency: "GBP".to_owned(),
                shared: matches!(acct.2, "income" | "expense"),
                txn_ids: txns.to_vec(),
                inbound: 0,
                outbound: 0,
            })
            .collect(),
        edges: edges
            .iter()
            .map(|&(txn, from, to, (month, d))| GraphEdge {
                txn_id: txn,
                from,
                to,
                occurred_on: day(2026, month, d),
                description: format!("payment {txn}"),
                amount_minor: 1_000 * txn,
                currency: "GBP".to_owned(),
                links: 0,
                to_currency: None,
                to_minor: None,
            })
            .collect(),
        links: links
            .iter()
            .map(|&(from_txn, to_txn)| GraphLink {
                from_txn,
                to_txn,
                note: None,
                shared: true,
                from_node: None,
                to_node: None,
            })
            .collect(),
        payments: edges.len() as i64,
        total: edges.len() as i64,
    };
    for edge in &graph.edges {
        graph.nodes[edge.from].outbound += 1;
        graph.nodes[edge.to].inbound += 1;
    }
    graph
}

/// About `payments` payments as a heavy book draws them: chains from
/// Salary through three visits, each linked, to one of the expenses, so
/// every visit inside a chain is a node of its own; every seventh chain
/// sends some back the way it came, a pair of arrows both ways, and every
/// fifth converts on its second hop. Ids and dates run on as the core's
/// would.
pub(crate) fn sample(payments: usize) -> Graph {
    let middles = [CURRENT, WALLET, SAM, SAVINGS, CARD];
    let ends = [GROCERIES, BETS];
    let mut nodes: Vec<(Acct, Vec<i64>)> = vec![(SALARY, Vec::new())];
    let end_at: Vec<usize> = ends
        .iter()
        .map(|acct| {
            nodes.push((*acct, Vec::new()));
            nodes.len() - 1
        })
        .collect();
    let mut edges: Vec<(i64, usize, usize, NaiveDate, bool)> = Vec::new();
    let mut links = Vec::new();
    let mut txn = 0_i64;
    let mut chain = 0_usize;
    while edges.len() < payments {
        let start = day(2026, 1, 1) + chrono::Days::new(chain as u64 % 300);
        let visits: Vec<usize> = (0..3)
            .map(|hop| {
                nodes.push((middles[(chain + hop) % middles.len()], Vec::new()));
                nodes.len() - 1
            })
            .collect();
        let route = [0, visits[0], visits[1], visits[2], end_at[chain % ends.len()]];
        let mut previous = None;
        for hop in 0..4 {
            txn += 1;
            let (from, to) = (route[hop], route[hop + 1]);
            nodes[from].1.push(txn);
            nodes[to].1.push(txn);
            let on = start + chrono::Days::new(hop as u64);
            edges.push((txn, from, to, on, hop == 1 && chain.is_multiple_of(5)));
            if let Some(previous) = previous {
                links.push((previous, txn));
            }
            previous = Some(txn);
        }
        if chain.is_multiple_of(7) {
            txn += 1;
            nodes[visits[2]].1.push(txn);
            nodes[visits[1]].1.push(txn);
            edges.push((txn, visits[2], visits[1], start + chrono::Days::new(5), false));
        }
        chain += 1;
    }
    let mut graph = Graph {
        nodes: nodes
            .iter()
            .map(|(acct, txns)| GraphNode {
                account_id: acct.0,
                account: acct.1.to_owned(),
                kind: acct.2.to_owned(),
                currency: "GBP".to_owned(),
                shared: matches!(acct.2, "income" | "expense"),
                txn_ids: txns.clone(),
                inbound: 0,
                outbound: 0,
            })
            .collect(),
        edges: edges
            .iter()
            .map(|&(txn_id, from, to, on, converts)| GraphEdge {
                txn_id,
                from,
                to,
                occurred_on: on,
                description: format!("payment {txn_id}"),
                amount_minor: 2_500 + txn_id,
                currency: "GBP".to_owned(),
                links: 2,
                to_currency: converts.then(|| "EUR".to_owned()),
                to_minor: converts.then_some(2_900 + txn_id),
            })
            .collect(),
        links: links
            .iter()
            .map(|&(from_txn, to_txn)| GraphLink {
                from_txn,
                to_txn,
                note: None,
                shared: true,
                from_node: None,
                to_node: None,
            })
            .collect(),
        payments: edges.len() as i64,
        total: edges.len() as i64,
    };
    for edge in &graph.edges {
        graph.nodes[edge.from].outbound += 1;
        graph.nodes[edge.to].inbound += 1;
    }
    graph
}

/// Three payments no link touches: Salary into Current on 1/11, Current to
/// Groceries on 2/11, Current to Savings on 3/11, as the core answers them
/// (a node for each visit, in the order the payments are read).
fn unlinked() -> Graph {
    made(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
            (CURRENT, &[3]),
            (SAVINGS, &[3]),
        ],
        &[(1, 0, 1, (11, 1)), (2, 2, 3, (11, 2)), (3, 4, 5, (11, 3))],
        &[],
    )
}

fn names(drawn: &Drawn) -> Vec<(&str, Group, Vec<i64>, i64, i64)> {
    drawn
        .nodes
        .iter()
        .map(|n| (n.account.as_str(), n.group, n.txn_ids.clone(), n.inbound, n.outbound))
        .collect()
}

fn arrow_of(drawn: &Drawn, txn: i64) -> usize {
    drawn.arrows.iter().position(|a| a.txn_id() == txn).unwrap()
}

// ---- what the core answers ----

fn call(book: &mut Book, method: &str, params: Value) -> Value {
    book.call(method, params)
        .unwrap_or_else(|e| panic!("{method}: {}", e.message))
}

#[test]
fn a_books_graph_reads_as_the_core_writes_it() {
    let scratch = scratch("graph-read");
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    let mut account = |name: &str, kind: &str, currency: &str| {
        call(
            &mut book,
            "account.create",
            json!({ "name": name, "kind": kind, "currency": currency }),
        )["id"]
            .as_i64()
            .unwrap()
    };
    let salary = account("Salary", "income", "GBP");
    let current = account("Current", "asset", "GBP");
    let sam = account("Sam", "asset", "GBP");
    let travel = account("Travel", "asset", "EUR");
    let pay = |book: &mut Book, on: &str, what: &str, from: i64, to: i64, minor: i64| {
        call(
            book,
            "txn.create",
            json!({ "occurred_on": on, "description": what, "postings": [
                { "account_id": from, "amount_minor": -minor },
                { "account_id": to, "amount_minor": minor },
            ] }),
        )["id"]
            .as_i64()
            .unwrap()
    };
    let paid = pay(&mut book, "2026-11-01", "Pay", salary, current, 100_000);
    let lent = pay(&mut book, "2026-11-02", "To Sam", current, sam, 5_000);
    call(
        &mut book,
        "link.create",
        json!({ "from_txn": paid, "to_txn": lent, "note": "lent from the pay" }),
    );
    let converted = call(
        &mut book,
        "txn.convert",
        json!({ "occurred_on": "2026-11-03", "description": "To the travel card",
                "from_account": current, "from_minor": 10_000,
                "to_account": travel, "to_minor": 11_712 }),
    )["id"]
        .as_i64()
        .unwrap();
    // The window asks for the year before 5/12/2026.
    let asked = asked(day(2025, 12, 5));
    assert_eq!(asked, json!({ "limit": 400, "from": "2025-12-05" }));
    let answer = call(&mut book, reply::GRAPH, asked);
    let graph = reply::graph(&answer).unwrap();
    assert_eq!((graph.payments, graph.total), (3, 3));
    // Salary, the visit to Current the pay and the loan to Sam fused, Sam,
    // the visit to Current the conversion left, and Travel.
    let read: Vec<(&str, bool, Vec<i64>, i64, i64)> = graph
        .nodes
        .iter()
        .map(|n| (n.account.as_str(), n.shared, n.txn_ids.clone(), n.inbound, n.outbound))
        .collect();
    assert_eq!(
        read,
        [
            ("Salary", true, vec![paid], 0, 1),
            ("Current", false, vec![paid, lent], 1, 1),
            ("Sam", false, vec![lent], 1, 0),
            ("Current", false, vec![converted], 0, 1),
            ("Travel", false, vec![converted], 1, 0),
        ]
    );
    assert_eq!(graph.nodes[0].kind, "income");
    assert_eq!(graph.nodes[4].currency, "EUR");
    let pay_arrow = &graph.edges[0];
    assert_eq!(
        *pay_arrow,
        GraphEdge {
            txn_id: paid,
            from: 0,
            to: 1,
            occurred_on: day(2026, 11, 1),
            description: "Pay".into(),
            amount_minor: 100_000,
            currency: "GBP".into(),
            links: 1,
            to_currency: None,
            to_minor: None,
        }
    );
    let conversion = &graph.edges[2];
    assert_eq!((conversion.from, conversion.to), (3, 4));
    assert_eq!(conversion.amount_minor, 10_000);
    assert_eq!(conversion.to_currency.as_deref(), Some("EUR"));
    assert_eq!(conversion.to_minor, Some(11_712));
    assert_eq!(
        graph.links,
        [GraphLink {
            from_txn: paid,
            to_txn: lent,
            note: Some("lent from the pay".into()),
            shared: true,
            from_node: None,
            to_node: None,
        }]
    );
}

#[test]
fn an_answer_whose_ends_name_no_node_does_not_read() {
    let node = |id: i64| {
        json!({ "id": id, "account_id": 1, "account": "Current", "kind": "asset",
                "currency": "GBP", "shared": false, "txn_ids": [1], "in": 0, "out": 1 })
    };
    let edge = |from: i64, to: i64| {
        json!({ "txn_id": 1, "from": from, "to": to, "occurred_on": "2026-11-01",
                "description": "Pay", "amount_minor": 100, "currency": "GBP", "links": 0 })
    };
    let answer = |nodes: Value, edges: Value, links: Value| {
        json!({ "nodes": nodes, "edges": edges, "links": links, "payments": 1, "total": 1 })
    };
    let fine = reply::graph(&answer(json!([node(0), node(1)]), json!([edge(0, 1)]), json!([])));
    assert!(fine.is_ok(), "{fine:?}");
    let why = |reply: Value| reply::graph(&reply).unwrap_err().why;
    assert_eq!(
        why(answer(json!([node(0), node(1)]), json!([edge(0, 2)]), json!([]))),
        "edges[0].to is not one of the 2 nodes"
    );
    assert_eq!(
        why(answer(json!([node(0), node(1)]), json!([edge(-1, 1)]), json!([]))),
        "edges[0].from is not one of the 2 nodes"
    );
    assert_eq!(
        why(answer(json!([node(0), node(2)]), json!([]), json!([]))),
        "nodes[1].id is not 1"
    );
    let loose = json!([{ "from_txn": 1, "to_txn": 2, "note": null, "shared": false,
                         "from_node": 0, "to_node": 5 }]);
    assert_eq!(
        why(answer(json!([node(0), node(1)]), json!([]), loose)),
        "links[0].to_node is not one of the 2 nodes"
    );
    // A loose link whose end the core could not say is read without it.
    let unsaid = json!([{ "from_txn": 1, "to_txn": 2, "note": null, "shared": false,
                          "from_node": 0, "to_node": null }]);
    let read = reply::graph(&answer(json!([node(0), node(1)]), json!([]), unsaid)).unwrap();
    assert_eq!((read.links[0].from_node, read.links[0].to_node), (Some(0), None));
    assert_eq!(loose_of(&read.links[0]), None);
}

fn loose_of(link: &GraphLink) -> Option<(usize, usize)> {
    loose(link)
}

// ---- collapse and split ----

#[test]
fn starts_and_ends_collapse_into_one_node_per_account() {
    let drawn = collapse(&unlinked(), &Splits::default());
    assert_eq!(
        names(&drawn),
        [
            ("Salary", Group::Kind, vec![1], 0, 1),
            ("Current", Group::Ends, vec![1, 2, 3], 1, 2),
            ("Groceries", Group::Kind, vec![2], 1, 0),
            ("Savings", Group::Ends, vec![3], 1, 0),
        ]
    );
    let arrows: Vec<(i64, usize, usize, usize, usize)> = drawn
        .arrows
        .iter()
        .map(|a| (a.txn_id(), a.from, a.to, a.raw.from, a.raw.to))
        .collect();
    assert_eq!(arrows, [(1, 0, 1, 0, 1), (2, 1, 2, 2, 3), (3, 1, 3, 4, 5)]);
    let current = &drawn.nodes[1];
    assert!(current.shared, "nothing is dropped on it");
    assert_eq!(caption(current), "2 start · 1 end here");
    assert_eq!(caption(&drawn.nodes[3]), "1 end here");
    assert_eq!(caption(&drawn.nodes[0]), "");
    assert_eq!(kind_word(current), "where chains start and end, asset account");
    assert_eq!(kind_word(&drawn.nodes[3]), "where chains end, asset account");
    assert_eq!(kind_word(&drawn.nodes[0]), "income account");
    assert_eq!(node_card(current), "where chains start and end, asset account · 1 in, 2 out");
    assert_eq!(node_line(&drawn.nodes[2]), "expense account, GBP · 1 in, 0 out");
    assert_eq!(places(current), [Place::Ends(2)]);
    assert_eq!(places(&drawn.nodes[0]), [Place::Shared(1)]);
    // Starts only: "1 start here".
    let started = collapse(
        &made(&[(CURRENT, &[2]), (GROCERIES, &[2])], &[(2, 0, 1, (11, 2))], &[]),
        &Splits::default(),
    );
    assert_eq!(caption(&started.nodes[0]), "1 start here");
    assert_eq!(kind_word(&started.nodes[0]), "where chains start, asset account");
}

#[test]
fn a_start_is_split_out_of_its_accounts_node_and_rejoined() {
    let graph = unlinked();
    let splits = Splits::default();
    let drawn = collapse(&graph, &splits);
    let shop = arrow_of(&drawn, 2);
    // The shop's start can be split; its end is Groceries, which cannot.
    assert_eq!(side_state(&graph, &splits, &drawn.arrows[shop], Side::Start), SideState::Shared);
    assert_eq!(menu_words(Side::Start, SideState::Shared), "split start");
    let kind = side_state(&graph, &splits, &drawn.arrows[shop], Side::End);
    assert_eq!(kind, SideState::Kind);
    assert!(!kind.can());
    assert_eq!(menu_words(Side::End, kind), "split end  (shared account)");

    let split = toggled(&graph, &splits, &drawn.arrows[shop], Side::Start);
    assert_eq!(split.len(), 1);
    let drawn = collapse(&graph, &split);
    assert_eq!(
        names(&drawn),
        [
            ("Salary", Group::Kind, vec![1], 0, 1),
            ("Current", Group::Ends, vec![1, 3], 1, 1),
            ("Current", Group::Visit, vec![2], 0, 1),
            ("Groceries", Group::Kind, vec![2], 1, 0),
            ("Savings", Group::Ends, vec![3], 1, 0),
        ]
    );
    assert_eq!(caption(&drawn.nodes[1]), "1 start · 1 end here");
    assert_eq!(caption(&drawn.nodes[2]), "", "a visit of one payment");
    assert_eq!(kind_word(&drawn.nodes[2]), "visit to asset account");
    assert_eq!(places(&drawn.nodes[2]), [Place::Visit { account: 2, txn: 2 }]);
    let shop = arrow_of(&drawn, 2);
    let state = side_state(&graph, &split, &drawn.arrows[shop], Side::Start);
    assert_eq!(state, SideState::Split);
    assert_eq!(menu_words(Side::Start, state), "rejoin start");

    let rejoined = toggled(&graph, &split, &drawn.arrows[shop], Side::Start);
    assert!(rejoined.is_empty());
    assert_eq!(collapse(&graph, &rejoined), collapse(&graph, &Splits::default()));
}

#[test]
fn a_visit_inside_a_chain_is_its_own_node_and_a_fused_one_is_rejoined_whole() {
    // Pay into Current, then on to Groceries, linked: one visit to Current.
    let chain = made(
        &[(SALARY, &[1]), (CURRENT, &[1, 2]), (GROCERIES, &[2])],
        &[(1, 0, 1, (11, 1)), (2, 1, 2, (11, 2))],
        &[(1, 2)],
    );
    let drawn = collapse(&chain, &Splits::default());
    assert_eq!(drawn.nodes[1].group, Group::Visit);
    assert_eq!(caption(&drawn.nodes[1]), "2 payments");
    let state = side_state(&chain, &Splits::default(), &drawn.arrows[0], Side::End);
    assert_eq!(state, SideState::Mid);
    assert_eq!(menu_words(Side::End, state), "split end  (inside a chain)");
    assert_eq!(holding(&drawn, 1).len(), 1);
    assert_eq!(link_words(holding(&drawn, 1)[0]), "#1 → #2");
    assert!(holding(&drawn, 0).is_empty());
    assert_eq!(
        places(&drawn.nodes[1]),
        [Place::Visit { account: 2, txn: 1 }, Place::Visit { account: 2, txn: 2 }]
    );

    // Two arrivals at Savings fused by a link: where two chains end. Split
    // by one of them, it is pulled out whole, and put back whole by the
    // other.
    let ends = made(
        &[(CURRENT, &[4]), (SAVINGS, &[4, 5]), (WALLET, &[5])],
        &[(4, 0, 1, (11, 4)), (5, 2, 1, (11, 5))],
        &[(4, 5)],
    );
    let drawn = collapse(&ends, &Splits::default());
    let savings = drawn.nodes.iter().position(|n| n.account == "Savings").unwrap();
    assert_eq!(drawn.nodes[savings].group, Group::Ends);
    let split = toggled(&ends, &Splits::default(), &drawn.arrows[0], Side::End);
    let drawn = collapse(&ends, &split);
    let savings = drawn.nodes.iter().position(|n| n.account == "Savings").unwrap();
    assert_eq!(drawn.nodes[savings].group, Group::Visit);
    assert_eq!(drawn.nodes[savings].txn_ids, [4, 5]);
    let by_other = arrow_of(&drawn, 5);
    assert_eq!(side_state(&ends, &split, &drawn.arrows[by_other], Side::End), SideState::Split);
    let rejoined = toggled(&ends, &split, &drawn.arrows[by_other], Side::End);
    assert!(rejoined.is_empty(), "both its payments are let go");
}

#[test]
fn a_link_that_fused_nothing_is_drawn_between_the_nodes_it_now_names() {
    let mut graph = unlinked();
    graph.links.push(GraphLink {
        from_txn: 1,
        to_txn: 3,
        note: Some("moved on".into()),
        shared: false,
        from_node: Some(1),
        to_node: Some(5),
    });
    let drawn = collapse(&graph, &Splits::default());
    assert_eq!(loose(&drawn.links[0]), Some((1, 3)), "Current's and Savings' nodes");
    assert_eq!(link_words(&drawn.links[0]), "#1 → #3  moved on");
}

#[test]
fn opposite_arrows_close_into_a_circle_and_arrows_the_same_way_stay_straight() {
    let graph = made(
        &[(CURRENT, &[1, 2, 3, 4]), (SAM, &[1, 2]), (SAVINGS, &[3, 4])],
        &[
            (1, 0, 1, (11, 1)),
            (2, 1, 0, (11, 2)),
            (3, 0, 2, (11, 3)),
            (4, 0, 2, (11, 4)),
        ],
        &[],
    );
    let arrows = collapse(&graph, &Splits::default()).arrows;
    assert_eq!(bends(&arrows), [LOOP_BEND, LOOP_BEND, 0.0, 0.0]);
    assert!(in_loop(LOOP_BEND) && !in_loop(0.0));
}

// ---- the simulation ----

/// A picture of `graph` in the test canvas, as the tab loads it.
fn loaded(graph: Graph) -> Picture {
    let mut picture = Picture::new(CANVAS);
    picture.load(graph);
    picture
}

fn bits(sim: &Sim) -> Vec<(u64, u64)> {
    sim.at
        .x
        .iter()
        .zip(&sim.at.y)
        .map(|(x, y)| (x.to_bits(), y.to_bits()))
        .collect()
}

#[test]
fn a_fixed_step_is_deterministic() {
    let run = || {
        let mut picture = loaded(sample(160));
        for _ in 0..120 {
            picture.step();
        }
        picture.sim().clone()
    };
    let (one, two) = (run(), run());
    assert_eq!(one.ticks, 120);
    assert_eq!(bits(&one), bits(&two), "the same input, the same positions");
    assert_eq!(one.alpha.to_bits(), two.alpha.to_bits());
    // And it moved: no two nodes are where they started.
    let start = loaded(sample(160));
    let moved = (0..one.len())
        .filter(|&i| one.at.x[i] != start.sim().at.x[i] || one.at.y[i] != start.sim().at.y[i])
        .count();
    assert_eq!(moved, one.len());
}

#[test]
fn one_step_moves_two_nodes_as_the_qmls_step_does() {
    // Two visits, 100 apart, with an arrow between them: radii 7 + 3 = 10.
    let graph = made(&[(CURRENT, &[1]), (SAVINGS, &[1])], &[(1, 0, 1, (11, 1))], &[]);
    let drawn = collapse(&graph, &toggled_all(&graph));
    assert_eq!(drawn.nodes[0].group, Group::Visit);
    let mut sim = placed(None, &drawn, Size { width: 900.0, height: 600.0 }, &Viewport::default());
    sim.at.x = vec![0.0, 100.0];
    sim.at.y = vec![0.0, 0.0];
    sim.alpha = 1.0;
    assert_eq!(sim.at.r, [10.0, 10.0]);
    step(&mut sim, &drawn, Size { width: 900.0, height: 600.0 });
    // The push, 6500 (1 + 20/30) / 100^2; the spring, (100 - 120) 0.04;
    // home, (450 - x) 0.003 across and (300 - y) 0.004 down; damped 0.55.
    let push = 6500.0 * (1.0 + 20.0 / 30.0) / 10_000.0;
    let spring = (100.0 - 120.0) * 0.04;
    let fx0 = -push + spring + 450.0 * 0.003;
    let fx1 = push - spring + 350.0 * 0.003;
    let close = |a: f64, b: f64| (a - b).abs() < 1e-12;
    assert!(close(sim.at.x[0], fx0 * 0.55), "{}", sim.at.x[0]);
    assert!(close(sim.at.x[1], 100.0 + fx1 * 0.55), "{}", sim.at.x[1]);
    assert!(close(sim.at.y[0], 300.0 * 0.004 * 0.55));
    assert!(close(sim.vx[0], fx0 * 0.55));
    assert!(close(sim.alpha, COOLING));
    // The QML's figures, worked by hand: -0.29333…, 101.61333…, 0.66.
    assert!((sim.at.x[0] + 0.293_333_333).abs() < 1e-8);
    assert!((sim.at.x[1] - 101.613_333_333).abs() < 1e-8);
    assert!((sim.at.y[1] - 0.66).abs() < 1e-12);

    // Arrows both ways: a loop, whose spring rests at 18 past the radii
    // and pulls 0.14, each of its two arrows.
    let looped = made(
        &[(CURRENT, &[1, 2]), (SAVINGS, &[1, 2])],
        &[(1, 0, 1, (11, 1)), (2, 1, 0, (11, 2))],
        &[],
    );
    let drawn = collapse(&looped, &Splits::default());
    let mut sim = placed(None, &drawn, Size { width: 900.0, height: 600.0 }, &Viewport::default());
    sim.at.x = vec![0.0, 100.0];
    sim.at.y = vec![300.0, 300.0];
    sim.alpha = 1.0;
    assert_eq!(sim.at.r, [13.0, 13.0]);
    step(&mut sim, &drawn, Size { width: 900.0, height: 600.0 });
    let push = 6500.0 * (1.0 + 26.0 / 30.0) / 10_000.0;
    let spring = 2.0 * (100.0 - (18.0 + 26.0)) * 0.14;
    let fx0 = -push + spring + 450.0 * 0.003;
    assert!(close(sim.at.x[0], fx0 * 0.55), "{}", sim.at.x[0]);
    assert!(close(sim.at.y[0], 300.0), "on the middle's height");
}

/// Every start and end of `graph` split out, so that each visit is a node
/// of its own.
fn toggled_all(graph: &Graph) -> Splits {
    let mut splits = Splits::default();
    for side in Side::BOTH {
        let drawn = collapse(graph, &splits);
        for arrow in &drawn.arrows {
            if side_state(graph, &splits, arrow, side) == SideState::Shared {
                splits = toggled(graph, &splits, arrow, side);
            }
        }
    }
    splits
}

#[test]
fn it_settles_when_the_qmls_timer_stops_and_a_shake_warms_it_through() {
    let mut picture = loaded(sample(40));
    assert_eq!(picture.sim().alpha, 0.6);
    let mut steps = 0;
    while !picture.settled() {
        picture.step();
        steps += 1;
    }
    // 0.6 × 0.975^n ≤ 0.01 from n = 162 (:322, :419, :426).
    assert_eq!(steps, 162);
    let still = picture.sim().clone();
    picture.step();
    assert_eq!(picture.sim(), &still, "at rest nothing moves");
    picture.shake();
    assert_eq!(picture.sim().alpha, 1.0);
    let mut steps = 0;
    while !picture.settled() {
        picture.step();
        steps += 1;
    }
    assert_eq!(steps, 182);
    // The view steps at the QML's 16 ms, whatever its frames.
    assert_eq!(TICK, Duration::from_millis(16));
    assert_eq!(due(Duration::from_millis(40)), (2, Duration::from_millis(8)));
    assert_eq!(due(Duration::from_millis(15)), (0, Duration::from_millis(15)));
    assert_eq!(FIT_AFTER, Duration::from_millis(900));
}

#[test]
fn positions_are_kept_across_a_reload_for_nodes_that_still_exist() {
    let graph = sample(60);
    let mut picture = loaded(graph.clone());
    for _ in 0..80 {
        picture.step();
    }
    let before = picture.drawn().clone();
    let at = picture.sim().at.clone();
    let place_of = |drawn: &Drawn, i: usize| places(&drawn.nodes[i])[0];
    // The book asked again, with one more payment: Current to Groceries on
    // a day of its own, whose start collapses into Current's starts and
    // ends, a node new to the picture.
    let mut more = graph.clone();
    let txn = 1_000;
    more.nodes.push(GraphNode {
        account_id: CURRENT.0,
        account: "Current".into(),
        kind: "asset".into(),
        currency: "GBP".into(),
        shared: false,
        txn_ids: vec![txn],
        inbound: 0,
        outbound: 1,
    });
    let groceries = more.nodes.iter().position(|n| n.account == "Groceries").unwrap();
    more.nodes[groceries].inbound += 1;
    more.nodes[groceries].txn_ids.push(txn);
    let mut edge = more.edges[0].clone();
    edge.txn_id = txn;
    edge.from = more.nodes.len() - 1;
    edge.to = groceries;
    more.edges.insert(0, edge);
    picture.load(more);
    let after = picture.drawn();
    for (i, node) in before.nodes.iter().enumerate() {
        let place = place_of(&before, i);
        let now = after
            .nodes
            .iter()
            .position(|n| places(n).contains(&place))
            .unwrap_or_else(|| panic!("{} is still drawn", node.account));
        assert_eq!(
            (picture.sim().at.x[now], picture.sim().at.y[now]),
            (at.x[i], at.y[i]),
            "{place:?} kept its place"
        );
    }
    // The new node of Current's starts and ends is born beside Groceries,
    // what it is joined to, 60 past Groceries' rim.
    let new = after.nodes.iter().position(|n| n.group == Group::Ends).unwrap();
    let near = after.nodes.iter().position(|n| n.account == "Groceries").unwrap();
    let s = &picture.sim().at;
    let d = ((s.x[new] - s.x[near]).powi(2) + (s.y[new] - s.y[near]).powi(2)).sqrt();
    assert!((d - (s.r[near] + 60.0)).abs() < 1e-9, "{d}");
    assert_eq!(picture.sim().alpha.max(0.6), picture.sim().alpha, "warmed to 0.6 at least");
}

#[test]
fn a_link_that_fuses_two_visits_keeps_the_place_of_the_first_payments_visit() {
    // Two visits to Current, apart; then the book says they are one.
    let apart = made(
        &[(SALARY, &[1]), (CURRENT, &[1]), (CURRENT, &[2]), (GROCERIES, &[2])],
        &[(1, 0, 1, (11, 1)), (2, 2, 3, (11, 2))],
        &[],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(apart.clone());
    // Both visits split out, so each is a node of its own.
    let drawn = picture.drawn().clone();
    picture.toggle_split(arrow_of(&drawn, 1), Side::End);
    let drawn = picture.drawn().clone();
    picture.toggle_split(arrow_of(&drawn, 2), Side::Start);
    let drawn = picture.drawn().clone();
    let first = drawn
        .nodes
        .iter()
        .position(|n| places(n) == [Place::Visit { account: 2, txn: 1 }])
        .unwrap();
    picture.put(first, 123.0, 45.0);
    let fused = made(
        &[(SALARY, &[1]), (CURRENT, &[1, 2]), (GROCERIES, &[2])],
        &[(1, 0, 1, (11, 1)), (2, 1, 2, (11, 2))],
        &[(1, 2)],
    );
    picture.load(fused);
    let one = picture
        .drawn()
        .nodes
        .iter()
        .position(|n| n.txn_ids == [1, 2])
        .unwrap();
    assert_eq!(picture.drawn().nodes[one].group, Group::Visit);
    assert_eq!((picture.sim().at.x[one], picture.sim().at.y[one]), (123.0, 45.0));
}

// ---- the arrows' paths and what the pointer is over ----

/// Two visits and a payment each way between them, and one to a third:
/// a loop and a straight arrow, at places set by hand, at rest.
fn shaped(view: Viewport) -> Picture {
    let graph = made(
        &[(CURRENT, &[1, 2, 3]), (SAM, &[1, 2]), (SAVINGS, &[3])],
        &[(1, 0, 1, (11, 1)), (2, 1, 0, (11, 2)), (3, 0, 2, (11, 3))],
        &[],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(graph);
    // The visits to Current and Sam, and Savings' ends: radii 16, 13, 10.
    assert_eq!(picture.drawn().nodes.len(), 3, "{:?}", names(picture.drawn()));
    assert_eq!(picture.sim().at.r, [16.0, 13.0, 10.0]);
    picture.put(0, 100.0, 200.0);
    picture.put(1, 300.0, 200.0);
    picture.put(2, 100.0, 400.0);
    picture.rest();
    picture.set_view(view);
    picture
}

/// The canvas's logical point the window's physical pixel nearest
/// `(x, y)` logical, at `scale`, comes back as: what a pointer event there
/// gives.
fn through_pixels(x: f64, y: f64, scale: f64) -> (f64, f64) {
    let physical = ((x * scale).round() as f32, (y * scale).round() as f32);
    logical(physical, scale)
}

#[test]
fn arrows_run_rim_to_rim_and_a_pair_both_ways_is_a_circle() {
    let picture = shaped(Viewport::default());
    let (drawn, at) = (picture.drawn(), &picture.sim().at);
    assert_eq!(drawn.bends, [LOOP_BEND, LOOP_BEND, 0.0]);
    let dist = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let centre = |i: usize| (at.x[i], at.y[i]);
    // Straight: from the rim of the first, to HEAD_GAP off the rim of the
    // second.
    let straight = curve(at, 0, 2, 0.0);
    assert!(matches!(straight, Curve::Straight { .. }));
    assert!((dist(straight.start(), centre(0)) - at.r[0]).abs() < 1e-9);
    assert!((dist(straight.end(), centre(2)) - (at.r[2] + HEAD_GAP)).abs() < 1e-9);
    assert_eq!(straight.arrival(), (0.0, 1.0));
    // The loop: two half circles of one circle on the diameter between the
    // two centres, bowing to their own left, so they lie on either side.
    let out = curve(at, 0, 1, LOOP_BEND);
    let back = curve(at, 1, 0, LOOP_BEND);
    let (Curve::Arc { cx, cy, radius, .. }, Curve::Arc { cx: bx, cy: by, radius: br, .. }) =
        (out, back)
    else {
        panic!("{out:?} {back:?}");
    };
    assert!((cx - 200.0).abs() < 1e-9 && (cy - 200.0).abs() < 1e-9, "{cx} {cy}");
    assert!((radius - 100.0).abs() < 1e-9);
    assert!((bx - cx).abs() < 1e-9 && (by - cy).abs() < 1e-9 && (br - radius).abs() < 1e-9);
    // Halfway along, near the top and the foot of the circle: each arc is
    // trimmed by a chord of its start's radius and one of its end's and the
    // gap (16 and 15 out, 13 and 18 back), each 2 asin(r / 2R) of the
    // circle, so its middle turns from the very top by half the difference.
    let (_, out_mid) = out.along(0.5);
    let (_, back_mid) = back.along(0.5);
    let off = |first: f64, last: f64| {
        let turn = (first / 200.0).asin() - (last / 200.0).asin();
        100.0 * (1.0 - turn.cos())
    };
    assert!((out_mid - (100.0 + off(16.0, 15.0))).abs() < 1e-9, "out, rightwards, bows up the screen: {out_mid}");
    assert!((back_mid - (300.0 - off(13.0, 18.0))).abs() < 1e-9, "back, leftwards, bows down: {back_mid}");
    // Each end on its node's rim.
    assert!((dist(out.start(), centre(0)) - at.r[0]).abs() < 1e-9);
    assert!((dist(out.end(), centre(1)) - (at.r[1] + HEAD_GAP)).abs() < 1e-9);
    // The head: its tip where the arc ends, 7 long at zoom 1, 9 when hot,
    // the arc arriving along a tangent.
    let tip = head(&out, false, 1.0);
    assert_eq!(tip[0], out.end());
    let (ux, uy) = out.arrival();
    assert!((ux * ux + uy * uy - 1.0).abs() < 1e-12);
    let to_centre = (out.end().0 - cx, out.end().1 - cy);
    assert!((ux * to_centre.0 + uy * to_centre.1).abs() < 1e-9, "tangent to the circle");
    let back_of = ((tip[1].0 + tip[2].0) / 2.0, (tip[1].1 + tip[2].1) / 2.0);
    assert!((dist(back_of, tip[0]) - 7.0).abs() < 1e-9);
    assert!((dist(head(&out, true, 4.0)[0], head(&out, true, 4.0)[1]) - (9.0 / 2.0) * 1.25_f64.sqrt()).abs() < 1e-9);
}

#[test]
fn a_click_finds_an_arrow_on_its_arc_not_its_chord_and_a_node_to_its_rim_at_both_scales() {
    let view = Viewport {
        zoom: 1.5,
        pan_x: -20.0,
        pan_y: -150.0,
    };
    let picture = shaped(view);
    let (drawn, at) = (picture.drawn(), &picture.sim().at);
    for scale in [1.0, 1.25] {
        let screen = |(x, y): (f64, f64)| view.to_screen(x, y);
        // The middle of the arc that runs out, on the screen, through the
        // window's pixels: that arrow.
        let (x, y) = screen(curve(at, 0, 1, LOOP_BEND).along(0.5));
        let (px, py) = through_pixels(x, y, scale);
        assert_eq!(arrow_at(drawn, at, &view, px, py), Some(0), "at {scale}");
        let (x, y) = screen(curve(at, 1, 0, LOOP_BEND).along(0.5));
        let (px, py) = through_pixels(x, y, scale);
        assert_eq!(arrow_at(drawn, at, &view, px, py), Some(1), "at {scale}");
        // The middle of the chord, the circle's centre: no arrow, though a
        // straight arrow would be there.
        let (x, y) = screen((200.0, 200.0));
        let (px, py) = through_pixels(x, y, scale);
        assert_eq!(arrow_at(drawn, at, &view, px, py), None, "at {scale}");
        // ARROW_REACH from the arc on the screen, toward the circle's
        // middle: just in, just out.
        let (mx, my) = curve(at, 0, 1, LOOP_BEND).along(0.5);
        let (x, y) = screen((mx, my));
        assert_eq!(arrow_at(drawn, at, &view, x, y + ARROW_REACH - 0.5), Some(0));
        assert_eq!(arrow_at(drawn, at, &view, x, y + ARROW_REACH + 0.5), None);
        // A node: to its rim on the screen and 3 past it.
        let (cx, cy) = screen((at.x[2], at.y[2]));
        let rim = at.r[2] * view.zoom + 3.0;
        let (px, py) = through_pixels(cx + rim - 0.9, cy, scale);
        assert_eq!(node_at(at, &view, px, py, None), Some(2), "at {scale}");
        let (px, py) = through_pixels(cx, cy - rim - 0.9, scale);
        assert_eq!(node_at(at, &view, px, py, None), None, "at {scale}");
        assert_eq!(node_at(at, &view, cx, cy, Some(2)), None, "but the one dragged");
        // On a node, the picture finds no arrow under it.
        assert_eq!(picture.arrow_at(cx, cy), None);
    }
}

#[test]
fn the_wheel_zooms_about_the_pointer_within_its_bounds_and_fit_frames_the_picture() {
    let mut picture = shaped(Viewport::default());
    let world = picture.view().to_world(250.0, 120.0);
    picture.wheel(250.0, 120.0, true);
    assert!((picture.view().zoom - 1.15).abs() < 1e-12);
    let again = picture.view().to_world(250.0, 120.0);
    assert!((again.0 - world.0).abs() < 1e-9 && (again.1 - world.1).abs() < 1e-9);
    for _ in 0..40 {
        picture.wheel(250.0, 120.0, true);
    }
    assert_eq!(picture.view().zoom, ZOOM_MOST);
    for _ in 0..80 {
        picture.wheel(250.0, 120.0, false);
    }
    assert_eq!(picture.view().zoom, ZOOM_LEAST);
    // Fitted: the picture's box, 84 to 313 across and 184 to 410 down with
    // the radii, in the middle with 90 of room, no closer than 1.6.
    picture.fit();
    let view = *picture.view();
    let at = &picture.sim().at;
    let (x0, x1) = (100.0 - at.r[0], 300.0 + at.r[1]);
    let (y0, y1) = (200.0 - at.r[0], 400.0 + at.r[2]);
    let zoom = (CANVAS.width / (x1 - x0 + 90.0)).min(CANVAS.height / (y1 - y0 + 90.0)).min(1.6);
    assert!((view.zoom - zoom).abs() < 1e-12);
    let middle = view.to_screen((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    assert!((middle.0 - CANVAS.width / 2.0).abs() < 1e-9);
    assert!((middle.1 - CANVAS.height / 2.0).abs() < 1e-9);
}

// ---- the pair a drop links ----

/// Visits drawn as `nodes`, and arrows each a payment from node to node on
/// a day of 2026, as `collapse` would give them with every start and end
/// split.
fn visits(nodes: &[(Acct, &[i64])], edges: &[(i64, usize, usize, (u32, u32))]) -> Drawn {
    let graph = made(nodes, edges, &[]);
    collapse(&graph, &toggled_all(&graph))
}

#[test]
fn a_drop_links_the_closest_forward_pair_over_a_closer_backwards_one() {
    // A: the pay arrived at Current on 1/12. B: Current paid the shop on
    // 30/11 and the rent on 5/12. The QML linked the pay to the shop, a
    // day away but before it; forward, it is the rent.
    let drawn = visits(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2, 3]),
            (GROCERIES, &[2, 3]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (11, 30)), (3, 2, 3, (12, 5))],
    );
    assert_eq!(drawn.nodes[1].group, Group::Visit);
    assert_eq!(drawn.nodes[2].group, Group::Visit);
    assert!(can_fuse(&drawn, 1, 2));
    let pair = Pair {
        from_txn: 1,
        to_txn: 3,
    };
    assert_eq!(link_pair(&drawn, 1, 2), Ok(pair));
    assert_eq!(link_pair(&drawn, 2, 1), Ok(pair), "whichever is dropped on which");
    assert_eq!(dropped(&drawn, 1, 2), Dropped::Link(pair));
    assert_eq!(pair.params(), json!({ "from_txn": 1, "to_txn": 3 }));
}

#[test]
fn a_drop_with_only_backwards_pairs_links_nothing_and_says_why() {
    let drawn = visits(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (11, 30))],
    );
    assert_eq!(
        link_pair(&drawn, 1, 2),
        Err(NoPair::Backwards {
            arrives: day(2026, 12, 1),
            leaves: day(2026, 11, 30),
        })
    );
    assert_eq!(
        dropped(&drawn, 2, 1),
        Dropped::Refused(
            "these visits cannot be one: the money arrives at Current on 1/12/2026, after it \
             leaves on 30/11/2026, and a link runs forward in time"
                .into()
        )
    );
    // The same day is forward enough.
    let same_day = visits(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (12, 1))],
    );
    assert_eq!(
        link_pair(&same_day, 2, 1),
        Ok(Pair {
            from_txn: 1,
            to_txn: 2
        })
    );
}

#[test]
fn two_arrivals_are_linked_the_older_first_failing_an_arrival_and_a_departure() {
    let drawn = visits(
        &[
            (CURRENT, &[1]),
            (SAVINGS, &[1]),
            (WALLET, &[2]),
            (SAVINGS, &[2]),
        ],
        &[(1, 0, 1, (12, 3)), (2, 2, 3, (12, 1))],
    );
    let older_first = Pair {
        from_txn: 2,
        to_txn: 1,
    };
    assert_eq!(link_pair(&drawn, 1, 3), Ok(older_first));
    assert_eq!(link_pair(&drawn, 3, 1), Ok(older_first));
    // A drop that gives no two payments links nothing and says nothing.
    let one = visits(&[(CURRENT, &[1]), (SAVINGS, &[1])], &[(1, 0, 1, (12, 3))]);
    assert_eq!(link_pair(&one, 0, 0), Err(NoPair::None));
    assert_eq!(dropped(&one, 0, 0), Dropped::Nothing);
}

#[test]
fn a_drop_whose_arrivals_and_departures_all_run_backwards_links_no_two_of_a_kind() {
    // Current: a visit where the pay arrived on 1/12 and the rent left on
    // 5/12, the two linked, and a visit where more pay arrived on 10/12.
    // The two arrivals would link forward, but the one departure left
    // before the later pay arrived: nothing is linked, and that pair says
    // why (Sophie's answer, 11/12/2026).
    let graph = made(
        &[
            (SALARY, &[1, 3]),
            (CURRENT, &[1]),
            (CURRENT, &[2, 3]),
            (GROCERIES, &[2]),
        ],
        &[(3, 0, 2, (12, 1)), (2, 2, 3, (12, 5)), (1, 0, 1, (12, 10))],
        &[(3, 2)],
    );
    let drawn = collapse(&graph, &toggled_all(&graph));
    let visit = |txns: &[i64]| {
        drawn
            .nodes
            .iter()
            .position(|n| n.account == "Current" && n.txn_ids == txns)
            .expect("a visit to Current")
    };
    let (later, fused) = (visit(&[1]), visit(&[2, 3]));
    assert!(can_fuse(&drawn, later, fused));
    let why = NoPair::Backwards {
        arrives: day(2026, 12, 10),
        leaves: day(2026, 12, 5),
    };
    assert_eq!(link_pair(&drawn, later, fused), Err(why.clone()));
    assert_eq!(link_pair(&drawn, fused, later), Err(why), "whichever is dropped on which");
    let words = "these visits cannot be one: the money arrives at Current on 10/12/2026, after it \
                 leaves on 5/12/2026, and a link runs forward in time";
    assert_eq!(dropped(&drawn, later, fused), Dropped::Refused(words.into()));
    assert_eq!(dropped(&drawn, fused, later), Dropped::Refused(words.into()));
}

#[test]
fn a_drop_on_a_shared_node_or_another_accounts_visit_is_refused_in_the_qmls_words() {
    let graph = unlinked();
    let drawn = collapse(&graph, &Splits::default());
    // Current's starts and ends, and Groceries, onto each other and onto
    // Savings' ends.
    assert!(!can_fuse(&drawn, 1, 3));
    assert_eq!(
        dropped(&drawn, 3, 1),
        Dropped::Refused(
            "that Current node is where chains start and end: right-click the arrow and split \
             its start or end first"
                .into()
        )
    );
    assert_eq!(
        dropped(&drawn, 1, 2),
        Dropped::Refused("only visits can be joined: Groceries is a shared expense node".into())
    );
    let split = collapse(&graph, &toggled_all(&graph));
    let current = split.nodes.iter().position(|n| n.account == "Current").unwrap();
    let savings = split.nodes.iter().position(|n| n.account == "Savings").unwrap();
    assert_eq!(
        dropped(&split, current, savings),
        Dropped::Refused(
            "these are visits to different accounts (Current and Savings) and cannot be one".into()
        )
    );
}

#[test]
fn a_drag_through_the_picture_drops_a_visit_and_gives_the_pair() {
    let graph = made(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (12, 4))],
        &[],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(graph);
    for (txn, side) in [(1, Side::End), (2, Side::Start)] {
        let k = arrow_of(picture.drawn(), txn);
        picture.toggle_split(k, side);
    }
    let arrived = picture.drawn().nodes.iter().position(|n| n.txn_ids == [1] && n.account == "Current").unwrap();
    let leaves = picture.drawn().nodes.iter().position(|n| n.txn_ids == [2] && n.account == "Current").unwrap();
    for i in 0..picture.drawn().nodes.len() {
        picture.put(i, 100.0 + 150.0 * i as f64, 100.0);
    }
    picture.rest();
    let from = picture.on_screen(arrived);
    let onto = picture.on_screen(leaves);
    picture.press(Button::Primary, from.0, from.1, 1);
    assert_eq!(picture.dragged(), Some(arrived));
    picture.moved(from.0 + 2.0, from.1);
    assert_eq!(picture.target(), None, "not yet a drag");
    picture.moved(onto.0, onto.1);
    assert_eq!(picture.target(), Some((leaves, true)));
    assert!(picture.sim().alpha >= 0.15);
    let dropped = picture.released(onto.0, onto.1);
    assert_eq!(
        dropped,
        Dropped::Link(Pair {
            from_txn: 1,
            to_txn: 2
        })
    );
    assert_eq!(picture.dragged(), None);
    assert!(picture.chosen().is_none(), "a drag chooses nothing");
    // A click on it, unmoved, chooses it, and another lets it go.
    let at = picture.on_screen(leaves);
    picture.press(Button::Primary, at.0, at.1, 1);
    assert_eq!(picture.released(at.0, at.1), Dropped::Nothing);
    assert_eq!(picture.chosen_node(), Some(leaves));
    assert!(picture.side_open());
    picture.press(Button::Primary, at.0, at.1, 1);
    picture.released(at.0, at.1);
    assert_eq!(picture.chosen_node(), None);
}

#[test]
fn a_visit_held_over_another_holds_it_still_under_the_pointer_until_the_pointer_leaves_it() {
    let graph = made(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (12, 4))],
        &[],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(graph);
    for (txn, side) in [(1, Side::End), (2, Side::Start)] {
        let k = arrow_of(picture.drawn(), txn);
        picture.toggle_split(k, side);
    }
    let visit = |picture: &Picture, txn: i64| {
        picture
            .drawn()
            .nodes
            .iter()
            .position(|n| n.txn_ids == [txn] && n.account == "Current")
            .unwrap()
    };
    let (arrived, leaves) = (visit(&picture, 1), visit(&picture, 2));
    let in_a_row = |picture: &mut Picture| {
        for i in 0..picture.drawn().nodes.len() {
            picture.put(i, 100.0 + 150.0 * i as f64, 100.0);
        }
        picture.rest();
    };
    in_a_row(&mut picture);
    let (from, onto) = (picture.on_screen(arrived), picture.on_screen(leaves));
    picture.press(Button::Primary, from.0, from.1, 1);
    picture.moved(onto.0, onto.1);
    assert_eq!(picture.target(), Some((leaves, true)));
    assert!(!picture.settled());
    // Held there, the pointer still: the visit under it is held still as
    // the held one is (Sophie's answer, 11/12/2026), for two seconds of
    // steps, one each `TICK`, while the rest of the picture moves; and the
    // drop links it.
    let before = bits(picture.sim());
    for step in 0..120 {
        picture.step();
        assert_eq!(bits(picture.sim())[leaves], before[leaves], "moved at step {step}");
    }
    let after = bits(picture.sim());
    assert_eq!(after[arrived], before[arrived]);
    assert!(
        (0..after.len()).any(|i| after[i] != before[i]),
        "the rest of the picture stepped"
    );
    assert_eq!(picture.on_screen(leaves), onto);
    assert_eq!(picture.target(), Some((leaves, true)));
    // The held visit is drawn over the target's own rim there, so the
    // ring is drawn again, last, just outside the two.
    match super::paint::sketch(&picture, 0.0, false).marks.last() {
        Some(&super::paint::Mark::Disc {
            x,
            y,
            r,
            stroke,
            fill: (_, alpha),
            ..
        }) => {
            assert!((x - onto.0).abs() < 1e-9 && (y - onto.1).abs() < 1e-9, "{x} {y}");
            let at = &picture.sim().at;
            let inside = at.r[leaves].max(at.r[arrived]) * picture.view().zoom;
            assert!(r > inside + 2.0, "a ring of {r} round {inside}");
            assert_eq!((stroke, alpha), (crate::theme::OK_GREEN, 0.0));
        }
        other => panic!("the last mark is not the ring: {other:?}"),
    }
    assert_eq!(
        picture.released(onto.0, onto.1),
        Dropped::Link(Pair {
            from_txn: 1,
            to_txn: 2
        })
    );
    // Held over it again, and the pointer moved off it onto nothing: it is
    // let go, and moves again.
    in_a_row(&mut picture);
    let (from, onto) = (picture.on_screen(arrived), picture.on_screen(leaves));
    picture.press(Button::Primary, from.0, from.1, 1);
    picture.moved(onto.0, onto.1);
    let held = bits(picture.sim())[leaves];
    for _ in 0..10 {
        picture.step();
    }
    assert_eq!(bits(picture.sim())[leaves], held);
    let off = (onto.0, onto.1 + 80.0);
    picture.moved(off.0, off.1);
    assert_eq!(picture.target(), None);
    picture.step();
    assert_ne!(bits(picture.sim())[leaves], held, "let go, it moves");
    assert_eq!(picture.released(off.0, off.1), Dropped::Nothing);
}

#[test]
fn a_visit_held_past_the_canvas_edge_is_dropped_on_nothing() {
    let graph = made(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1]),
            (CURRENT, &[2]),
            (GROCERIES, &[2]),
        ],
        &[(1, 0, 1, (12, 1)), (2, 2, 3, (12, 4))],
        &[],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(graph);
    for (txn, side) in [(1, Side::End), (2, Side::Start)] {
        let k = arrow_of(picture.drawn(), txn);
        picture.toggle_split(k, side);
    }
    let visit = |picture: &Picture, txn: i64| {
        picture
            .drawn()
            .nodes
            .iter()
            .position(|n| n.txn_ids == [txn] && n.account == "Current")
            .unwrap()
    };
    let (arrived, leaves) = (visit(&picture, 1), visit(&picture, 2));
    for i in 0..picture.drawn().nodes.len() {
        picture.put(i, 100.0 + 150.0 * i as f64, 100.0);
    }
    // The visit it would link to is under the canvas's foot, out of sight.
    picture.put(leaves, 300.0, CANVAS.height + 40.0);
    picture.rest();
    let from = picture.on_screen(arrived);
    let onto = picture.on_screen(leaves);
    assert!(onto.1 > CANVAS.height, "{onto:?}");
    assert_eq!(picture.node_at(onto.0, onto.1), Some(leaves));
    picture.press(Button::Primary, from.0, from.1, 1);
    picture.moved(onto.0, onto.1);
    assert_eq!(picture.target(), None);
    assert_eq!(picture.released(onto.0, onto.1), Dropped::Nothing);
    // In sight, the same drop links.
    picture.put(arrived, 100.0 + 150.0 * arrived as f64, 100.0);
    picture.put(leaves, 300.0, CANVAS.height - 40.0);
    picture.rest();
    let from = picture.on_screen(arrived);
    let onto = picture.on_screen(leaves);
    picture.press(Button::Primary, from.0, from.1, 1);
    picture.moved(onto.0, onto.1);
    assert_eq!(picture.target(), Some((leaves, true)));
    assert_eq!(
        picture.released(onto.0, onto.1),
        Dropped::Link(Pair {
            from_txn: 1,
            to_txn: 2
        })
    );
}

#[test]
fn a_move_from_nothing_to_nothing_changes_nothing_and_one_onto_a_node_does() {
    let mut picture = shaped(Viewport::default());
    // Over nothing, then elsewhere over nothing.
    assert!(!picture.moved(700.0, 50.0));
    assert!(!picture.moved(720.0, 60.0));
    // Onto Current's visit, within it, and off it again.
    assert!(picture.moved(100.0, 200.0));
    assert_eq!(picture.hover_node(), Some(0));
    assert!(!picture.moved(102.0, 201.0));
    assert!(picture.moved(700.0, 50.0));
    assert_eq!(picture.hover_node(), None);
    // Onto the arrow from Current down to Savings, and along it.
    assert!(picture.moved(100.0, 300.0));
    assert_eq!(picture.hover_arrow(), Some(2));
    assert!(!picture.moved(100.0, 310.0));
    // Held, the node follows the pointer, which changes the picture at
    // every move.
    let (x, y) = picture.on_screen(1);
    assert!(picture.moved(x, y));
    picture.press(Button::Primary, x, y, 1);
    assert!(picture.moved(x + 1.0, y));
    assert!(picture.moved(x + 1.0, y));
    picture.released(x + 1.0, y);
}

// ---- what is chosen ----

#[test]
fn the_arrow_chosen_is_kept_by_its_payment_when_a_reload_reorders_the_arrows() {
    let graph = made(
        &[
            (SALARY, &[1]),
            (CURRENT, &[1, 2, 3]),
            (GROCERIES, &[2]),
            (SAVINGS, &[3]),
        ],
        &[(1, 0, 1, (11, 1)), (2, 1, 2, (11, 2)), (3, 1, 3, (11, 3))],
        &[(1, 2), (1, 3)],
    );
    let mut picture = Picture::new(CANVAS);
    picture.load(graph.clone());
    let drawn = picture.drawn().clone();
    for (i, x) in [(0, 100.0), (1, 300.0), (2, 500.0), (3, 300.0)] {
        picture.put(i, x, if i == 3 { 400.0 } else { 100.0 });
    }
    picture.rest();
    assert_eq!(drawn.nodes.len(), 4, "{:?}", names(&drawn));
    // A click on the shop's arrow, between Current and Groceries.
    let shop = arrow_of(&drawn, 2);
    assert_eq!(shop, 1);
    let (x, y) = picture.view().to_screen(400.0, 100.0);
    picture.press(Button::Primary, x, y, 1);
    picture.released(x, y);
    assert_eq!(picture.chosen_arrow(), Some(shop));
    assert_eq!(picture.hot(), Some(shop));
    assert_eq!(picture.arrow_tone(shop), ArrowTone::Chosen, "red, for it is chosen");
    // Asked again, the book has a payment more, read first: another from
    // Current to Groceries, no link touching it. Every arrow moves one on,
    // and the first is between the same two accounts as the one chosen.
    let mut again = graph.clone();
    again.nodes.push(GraphNode {
        account_id: CURRENT.0,
        account: "Current".into(),
        kind: "asset".into(),
        currency: "GBP".into(),
        shared: false,
        txn_ids: vec![4],
        inbound: 0,
        outbound: 1,
    });
    again.nodes[2].txn_ids.push(4);
    again.nodes[2].inbound += 1;
    let mut edge = again.edges[1].clone();
    edge.txn_id = 4;
    edge.from = 4;
    again.edges.insert(0, edge);
    picture.load(again);
    let k = picture.chosen_arrow().expect("still chosen");
    assert_eq!(k, 2);
    assert_eq!(
        picture.drawn().arrows[k].txn_id(),
        2,
        "the shop, not what is at its index now, nor the other between its accounts"
    );
    assert_eq!(picture.drawn().arrows[0].txn_id(), 4);
    assert_eq!(ArrowKey::of(picture.drawn(), 0).to_account, GROCERIES.0);
    assert_eq!(
        picture.chosen(),
        Some(Chosen::Arrow(ArrowKey {
            txn_id: 2,
            from_account: CURRENT.0,
            to_account: GROCERIES.0,
        }))
    );
    // Once the payment is no longer drawn, nothing is chosen.
    picture.load(made(&[(SALARY, &[1]), (CURRENT, &[1])], &[(1, 0, 1, (11, 1))], &[]));
    assert_eq!(picture.chosen(), None);
    assert!(!picture.side_open());
}

#[test]
fn the_node_chosen_is_kept_by_its_place() {
    let mut picture = loaded(sample(40));
    let i = picture
        .drawn()
        .nodes
        .iter()
        .position(|n| n.group == Group::Visit)
        .unwrap();
    let place = places(&picture.drawn().nodes[i])[0];
    // A hundred apart, more than two of the largest radius and the reach.
    for at in 0..picture.drawn().nodes.len() {
        picture.put(at, 100.0 * at as f64, 0.0);
    }
    picture.rest();
    let (x, y) = picture.on_screen(i);
    picture.press(Button::Primary, x, y, 1);
    picture.released(x, y);
    assert_eq!(picture.chosen(), Some(Chosen::Node(place)));
    // The same book read with its nodes in the other order.
    let mut graph = picture.graph().clone();
    let n = graph.nodes.len();
    graph.nodes.reverse();
    for edge in &mut graph.edges {
        edge.from = n - 1 - edge.from;
        edge.to = n - 1 - edge.to;
    }
    picture.load(graph);
    let now = picture.chosen_node().unwrap();
    assert_eq!(places(&picture.drawn().nodes[now])[0], place);
    assert!(picture.lit(now));
    // Shaken, every node is placed again, and it is still chosen.
    picture.shake();
    let now = picture.chosen_node().unwrap();
    assert_eq!(places(&picture.drawn().nodes[now])[0], place);
    assert!(picture.lit(now));
    // Let go, nothing is.
    picture.close_side();
    assert_eq!(picture.chosen_node(), None);
    assert!(!picture.lit(now));
}

// ---- the side box's words ----

#[test]
fn the_side_box_lists_the_payments_through_a_node_by_date() {
    let mut graph = made(
        &[(SALARY, &[1]), (CURRENT, &[1, 2, 3]), (GROCERIES, &[2]), (SAVINGS, &[3])],
        &[(3, 1, 3, (11, 3)), (2, 1, 2, (11, 2)), (1, 0, 1, (11, 2))],
        &[(1, 2), (1, 3)],
    );
    graph.edges[0].to_currency = Some("EUR".into());
    graph.edges[0].to_minor = Some(3_456);
    let drawn = collapse(&graph, &Splits::default());
    let scales = Scales::default();
    let rows = through(&drawn, 1, &scales);
    let read: Vec<(i64, bool, &str, &str)> = rows
        .iter()
        .map(|r| (r.txn_id, r.leaves, r.amount.as_str(), r.route.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            (1, false, "10.00 GBP", "Salary → Current"),
            (2, true, "20.00 GBP", "Current → Groceries"),
            (3, true, "30.00 GBP → 34.56 EUR", "Current → Savings"),
        ]
    );
    assert_eq!(rows[0].occurred_on, day(2026, 11, 2));
    assert_eq!(holding(&drawn, 1).len(), 2);
    assert_eq!(one_visit(&drawn.nodes[1]), "One visit, one payment. Drag it onto another visit to Current to say they were the same stop.");
    assert_eq!(links_words(1), "1 link");
    assert_eq!(links_words(3), "3 links");
    assert_eq!(counted(12, 40, Some(day(2025, 12, 11))), "12 of 40 payments  since 11/12/2025");
    assert_eq!(tone(&drawn.nodes[0]), Tone::Income);
    assert_eq!(tone(&drawn.nodes[2]), Tone::Expense);
    assert_eq!(home_x(&drawn.nodes[0], 1000.0), 80.0);
    assert_eq!(home_x(&drawn.nodes[2], 1000.0), 920.0);
    assert_eq!(home_x(&drawn.nodes[1], 1000.0), 500.0);
    assert_eq!(radius(&drawn.nodes[1]), 16.0);
    let busy = Node {
        inbound: 30,
        ..drawn.nodes[1].clone()
    };
    assert_eq!(radius(&busy), 44.0, "capped");
}
