//! The graph tab through the window: what it draws, and what the pointer,
//! the wheel and the keys do on it, over a throwaway book read in this
//! process or over the fake core.

use super::model::{Group, HINT, Node, asked, caption, counted};
use super::paint::{circles, sketch};
use super::picture::Picture;
use super::side::{LINKS_THROUGH, PAYMENTS};
use super::tab::{LINK_METHOD, UNLINK_METHOD, sketched};
use crate::core::tests::{quoted, scratch, scripted};
use crate::core::{Core, answered_by};
use crate::frame::tests::{NONE, Open, Throwaway, token};
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::messages::{Said, WAITING, Write};
use crate::model::reply;
use crate::payments::thread::model::{UNLINK, UNLINK_ARMED};
use crate::shot::{MoreGraph, account_in, more_graph_in, payment};
use crate::state::tests::{Asked, asked_for, heard_all};
use crate::state::{AppState, Panel};
use crate::theme::{
    FONT_FAMILY, FONT_SIZE, MONO_FAMILY, OK_GREEN, PURPLE, RED, TEXT, WARN_AMBER, install,
};
use crate::today::AsOf;
use crate::today::tests::day;
use anti_webui::app::headless::popups_shown;
use anti_webui::core::channel::pump;
use anti_webui::core::event::{
    Modifiers, PinchPhase, PointerButton, ScrollPhase, ScrollSource, WindowEvent,
};
use anti_webui::core::geometry::{PointF, PointI, RectI};
use anti_webui::core::platform::PopupParams;
use anti_webui::core::reactive::{create_root, effect};
use anti_webui::core::tree::{NodeKind, with_doc};
use anti_webui::prelude::{NamedKey, Style, Styled, svg, untrack, window_scale};
use anti_webui_md3e::icons;
use minka_ipc::fake::until;
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

thread_local! {
    /// When the last press was: each a second after the one before, so
    /// that no two are a double click.
    static PRESSED_AT: Cell<u32> = const { Cell::new(0) };
}

/// The seeded book with what the graph draws as more than a payment from
/// one account to another (`shot::more_graph_in`), in a directory named
/// after `name`.
fn graphed(name: &str) -> (Throwaway, MoreGraph) {
    let t = Throwaway::seeded(name);
    let made = more_graph_in(&mut |method: &str, params: Value| {
        t.book
            .borrow_mut()
            .call(method, params)
            .map_err(|e| format!("{method}: {e:?}"))
    })
    .unwrap();
    (t, made)
}

/// The id of the account named `name` in `t`.
fn account(t: &Throwaway, name: &str) -> i64 {
    account_in(
        &mut |method: &str, params: Value| Ok(t.call(method, params)),
        name,
    )
    .unwrap()
}

/// The window on the graph over `t`, read in this process, as of
/// 11/12/2026, with every call it makes kept, and the picture at rest.
fn over(t: &Throwaway) -> (Open, Asked) {
    over_at(t, 1.0)
}

/// The same in a window at `scale`.
fn over_at(t: &Throwaway, scale: f64) -> (Open, Asked) {
    let (book, asked) = (t.book.clone(), Asked::default());
    let kept = asked.clone();
    let mut o = Open::built(scale, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 11));
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            answered_by(&mut book.borrow_mut(), method, params)
        }));
        state.follow_book();
        state.open(Panel::Graph);
        (state, root(state))
    });
    o.sync();
    still(&mut o);
    (o, asked)
}

/// The window on the graph over the fake core, which answers `link.graph`
/// with what `t` answers as of 5/12/2026, the fake's day, and each other
/// method as `arms` say.
fn over_the_fake(t: &Throwaway, name: &str, arms: &str) -> (Open, crate::core::tests::Scratch) {
    let graph = t.call(reply::GRAPH, asked(AsOf::of(day(2026, 12, 5)).history_from));
    let scratch = scratch(name);
    let arms = format!(
        r#"        link.graph) answer "$line" {} ;;
{arms}"#,
        quoted(&graph)
    );
    let mut o = Open::over_the_fake(scripted(&scratch, &arms), Panel::Graph);
    let state = o.state;
    until("the graph", || {
        pump();
        state.graph.picture.with_untracked(|p| !p.drawn().nodes.is_empty())
    });
    o.sync();
    still(&mut o);
    (o, scratch)
}

/// The picture brought to rest and fitted at once, where the frames would
/// bring it in a few seconds.
fn still(o: &mut Open) {
    o.state.graph.picture.update(|p| {
        while !p.settled() {
            p.step();
        }
        p.fit();
    });
    o.sync();
}

fn picture<R>(o: &Open, f: impl FnOnce(&Picture) -> R) -> R {
    o.state.graph.picture.with_untracked(f)
}

/// The one node `which` picks.
fn node(o: &Open, which: impl Fn(&Node) -> bool) -> usize {
    let found: Vec<usize> = picture(o, |p| {
        (0..p.drawn().nodes.len())
            .filter(|&i| which(&p.drawn().nodes[i]))
            .collect()
    });
    assert_eq!(found.len(), 1, "{found:?}");
    found[0]
}

/// The visit to `account` that payment `txn` passes through.
fn visit(o: &Open, account: &str, txn: i64) -> usize {
    node(o, |n| {
        n.group == Group::Visit && n.account == account && n.txn_ids.contains(&txn)
    })
}

/// Where `account`'s chains start and end.
fn ends(o: &Open, account: &str) -> usize {
    node(o, |n| n.group == Group::Ends && n.account == account)
}

/// The arrow of the one payment described as `description`.
fn arrow(o: &Open, description: &str) -> usize {
    let found: Vec<usize> = picture(o, |p| {
        (0..p.drawn().arrows.len())
            .filter(|&k| p.drawn().arrows[k].raw.description == description)
            .collect()
    });
    assert_eq!(found.len(), 1, "{description}: {found:?}");
    found[0]
}

/// The end `side` of the arrow of `description` pulled out of its
/// account's starts and ends, as the menu does.
fn split(o: &mut Open, description: &str, side: super::model::Side) {
    let k = arrow(o, description);
    o.state.graph.picture.update(|p| p.toggle_split(k, side));
    still(o);
}

/// Where the canvas's logical point is in the window, in its physical
/// pixels.
fn in_window(o: &Open, (x, y): (f64, f64)) -> PointF {
    let rect = o.state.graph.canvas.rect().expect("the canvas is laid out");
    let scale = untrack(window_scale).as_f64();
    PointF::new(
        rect.x as f32 + (x * scale) as f32,
        rect.y as f32 + (y * scale) as f32,
    )
}

fn pointer_to(o: &mut Open, at: PointF) {
    o.ui.handle_event(WindowEvent::PointerMoved {
        position: at,
        modifiers: Modifiers::default(),
    });
    o.ui.update();
}

fn button(o: &mut Open, at: PointF, button: PointerButton, pressed: bool) {
    let time = PRESSED_AT.with(|t| {
        t.set(t.get() + 1_000);
        t.get()
    });
    o.ui.handle_event(WindowEvent::PointerButton {
        position: at,
        button,
        pressed,
        modifiers: Modifiers::default(),
        time,
    });
    o.ui.update();
}

/// A click of `which` at the canvas's point `at`, with what it asks of
/// the platform left to be looked at.
fn click_at(o: &mut Open, at: (f64, f64), which: PointerButton) {
    let at = in_window(o, at);
    pointer_to(o, at);
    button(o, at, which, true);
    button(o, at, which, false);
}

/// A press at the canvas's point `from`, moved to `to` in four moves, and
/// let go there when `let_go`.
fn drag(o: &mut Open, from: (f64, f64), to: (f64, f64), let_go: bool) {
    let start = in_window(o, from);
    pointer_to(o, start);
    button(o, start, PointerButton::Primary, true);
    for n in 1..=4 {
        let f = f64::from(n) / 4.0;
        let at = in_window(o, (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f));
        pointer_to(o, at);
    }
    if let_go {
        let end = in_window(o, to);
        button(o, end, PointerButton::Primary, false);
    }
    o.sync();
}

/// The wheel turned a notch at the canvas's point `at`, the pointer there:
/// closer when `closer`.
fn wheel_at(o: &mut Open, at: (f64, f64), closer: bool) {
    let at = in_window(o, at);
    pointer_to(o, at);
    o.ui.handle_event(WindowEvent::Scroll {
        position: at,
        delta_x: 0.0,
        delta_y: if closer { -1.0 } else { 1.0 },
        modifiers: Modifiers::default(),
        source: ScrollSource::Wheel,
        phase: ScrollPhase::Single,
        time: 0,
    });
    o.sync();
}

/// The line at the foot of the tab says `words`, in `warnAmber`.
fn said_in_amber(o: &mut Open, words: &str) {
    assert_eq!(
        o.state.graph.said.get_untracked().map(|s| s.text),
        Some(words.to_owned())
    );
    o.settled();
    let line = o.in_the_panel(words);
    // Its start, which no name under a circle overlaps.
    let start = RectI::new(line.x, line.y, 30, line.height);
    assert_eq!(o.drawn_in(start), token(WARN_AMBER), "{words}");
}

/// Whether every button that says `label` is off, and there is one.
fn all_off(label: &str) -> bool {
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
        !found.is_empty() && found.iter().all(|off| *off)
    })
}

/// `menu` laid out where a platform with room for it puts it: under the
/// point it hangs from.
fn placed(o: &mut Open, menu: &PopupParams) {
    o.ui.handle_event(WindowEvent::PopupConfigured {
        id: menu.id,
        origin: PointI::new(menu.anchor.x, menu.anchor.y + menu.anchor.height),
        size: menu.wanted,
    });
    o.settled();
}

/// Whether two points of the canvas are one, as far as a pointer event,
/// in single precision, can say.
fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

/// The colour node `i`'s circle is rimmed in, as the canvas draws it.
fn rim(o: &Open, i: usize) -> u32 {
    let n = picture(o, |p| p.drawn().nodes.len());
    circles(&untrack(|| sketched(o.state.graph)), n)[i].3
}

#[test]
fn the_tab_asks_for_the_year_and_says_how_many_payments_it_draws() {
    let (t, _) = graphed("graph-tab-head");
    let (mut o, asked_now) = over(&t);
    // The year the balance chart looks back over, as the QML asked
    // (:132-145, shell.qml:917-919).
    let since = day(2025, 12, 11);
    assert_eq!(asked_for(&asked_now, reply::GRAPH), [asked(since)]);
    let (shown, total) = picture(&o, |p| (p.graph().payments, p.graph().total));
    assert_eq!((shown, total), (18, 18));
    assert!(o.says("GRAPH"));
    assert!(o.says(&counted(shown, total, Some(since))));
    assert!(o.says(HINT));
    assert!(o.says("fit") && o.says("shake"));
    // The shared nodes' names, and under the starts and ends their
    // caption.
    for name in ["Salary", "Groceries", "Rent", "Cafés abroad"] {
        assert!(o.says(name), "{name}");
    }
    let current = ends(&o, "Current");
    let said = picture(&o, |p| caption(&p.drawn().nodes[current]));
    assert!(said.ends_with(" here"), "{said}");
    assert!(o.says(&said), "{said}");
    // Nothing chosen, so no side box.
    assert!(!o.says(PAYMENTS));
}

#[test]
fn a_visit_dropped_on_a_visit_to_the_same_account_links_the_two_payments_once() {
    dropped_and_linked_once("graph-tab-link", 1.0);
}

#[test]
fn a_visit_dropped_on_another_links_them_in_a_window_at_a_scale_of_1_25_as_well() {
    dropped_and_linked_once("graph-tab-link-1-25", 1.25);
}

/// A visit to Savings dropped on the other in a window at `scale`, over a
/// book in a directory named after `name`: the two payments are linked,
/// once.
fn dropped_and_linked_once(name: &str, scale: f64) {
    let (t, made) = graphed(name);
    let (mut o, asked_now) = over_at(&t, scale);
    split(&mut o, "Into savings", super::model::Side::End);
    split(&mut o, "Savings to card", super::model::Side::Start);
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    // Held over the other visit: it would link.
    drag(&mut o, from, onto, false);
    assert_eq!(picture(&o, Picture::target), Some((arrived, true)));
    assert_eq!(rim(&o, arrived), OK_GREEN);
    assert!(asked_for(&asked_now, LINK_METHOD).is_empty());
    let graphs = asked_for(&asked_now, reply::GRAPH).len();
    // Let go: the money came in by "Into savings" and went on by "Savings
    // to card", once, and the graph is asked again.
    let end = in_window(&o, onto);
    button(&mut o, end, PointerButton::Primary, false);
    o.sync();
    assert_eq!(
        asked_for(&asked_now, LINK_METHOD),
        [json!({ "from_txn": made.into_savings, "to_txn": made.savings_to_card })]
    );
    assert_eq!(asked_for(&asked_now, reply::GRAPH).len(), graphs + 1);
    assert!(!o.state.graph.saving.get_untracked());
    assert_eq!(o.state.graph.said.get_untracked(), None);
    // The two are one visit now.
    node(&o, |n| {
        n.group == Group::Visit
            && n.txn_ids.contains(&made.into_savings)
            && n.txn_ids.contains(&made.savings_to_card)
    });
}

#[test]
fn a_drop_that_cannot_link_sends_nothing_and_says_why_in_amber() {
    let (t, made) = graphed("graph-tab-refused");
    let (mut o, asked_now) = over(&t);
    split(&mut o, "Savings to card", super::model::Side::Start);
    split(&mut o, "Holiday cash", super::model::Side::End);
    split(&mut o, "Coffee in Lisbon", super::model::Side::Start);
    let savings = visit(&o, "Savings", made.savings_to_card);
    let home = picture(&o, |p| (p.sim().at.x[savings], p.sim().at.y[savings]));
    let back = |o: &mut Open| {
        o.state.graph.picture.update(|p| p.put(savings, home.0, home.1));
        o.sync();
    };
    // Onto a node of starts and ends: split it first, as the QML said
    // (:980-983).
    let shared = ends(&o, "Current");
    let (from, onto) = picture(&o, |p| (p.on_screen(savings), p.on_screen(shared)));
    drag(&mut o, from, onto, false);
    assert_eq!(picture(&o, Picture::target), Some((shared, false)));
    assert_eq!(rim(&o, shared), WARN_AMBER);
    let end = in_window(&o, onto);
    button(&mut o, end, PointerButton::Primary, false);
    o.sync();
    said_in_amber(
        &mut o,
        "that Current node is where chains start and end: right-click the arrow and split its start \
         or end first",
    );
    back(&mut o);
    // Onto a visit to another account (:985-987).
    let other = visit(&o, "Current", made.into_savings);
    let (from, onto) = picture(&o, |p| (p.on_screen(savings), p.on_screen(other)));
    drag(&mut o, from, onto, true);
    said_in_amber(
        &mut o,
        "these are visits to different accounts (Savings and Current) and cannot be one",
    );
    back(&mut o);
    // Onto a visit to the same account whose money arrives after it left:
    // a link runs forward in time (Sophie's pick, 11/12/2026).
    let arrives = visit(&o, "Travel card", made.holiday);
    let left = node(&o, |n| {
        n.group == Group::Visit && n.account == "Travel card" && n.txn_ids != [made.holiday]
    });
    let (from, onto) = picture(&o, |p| (p.on_screen(left), p.on_screen(arrives)));
    drag(&mut o, from, onto, false);
    assert_eq!(picture(&o, Picture::target), Some((arrives, false)));
    assert_eq!(rim(&o, arrives), WARN_AMBER, "backwards is refused as well");
    let end = in_window(&o, onto);
    button(&mut o, end, PointerButton::Primary, false);
    o.sync();
    said_in_amber(
        &mut o,
        "these visits cannot be one: the money arrives at Travel card on 6/12/2026, after it leaves \
         on 3/12/2026, and a link runs forward in time",
    );
    assert!(asked_for(&asked_now, LINK_METHOD).is_empty());
}

#[test]
fn a_node_dragged_to_empty_canvas_is_where_it_was_let_go_and_nothing_is_chosen() {
    let (t, _) = graphed("graph-tab-move");
    let (mut o, asked_now) = over(&t);
    let salary = node(&o, |n| n.account == "Salary");
    let from = picture(&o, |p| p.on_screen(salary));
    let to = (from.0 + 40.0, from.1 + 30.0);
    drag(&mut o, from, to, true);
    assert!(close(picture(&o, |p| p.on_screen(salary)), to));
    assert_eq!(picture(&o, Picture::chosen), None);
    assert!(asked_for(&asked_now, LINK_METHOD).is_empty());
    assert_eq!(o.state.graph.said.get_untracked(), None);
}

#[test]
fn a_click_chooses_a_visit_and_a_link_through_it_is_unlinked_by_a_second_press() {
    let (t, made) = graphed("graph-tab-unlink");
    let (mut o, asked_now) = over(&t);
    let met = visit(&o, "Current", made.into_savings);
    let at = picture(&o, |p| p.on_screen(met));
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert_eq!(picture(&o, Picture::chosen_node), Some(met));
    assert_eq!(rim(&o, met), RED, "red marks what is chosen");
    // The side box: the account, the payments through the visit, and the
    // two links that hold it together, each with "unlink".
    assert!(o.says("CURRENT"));
    assert!(o.says(PAYMENTS));
    assert!(o.says(LINKS_THROUGH));
    for described in ["Bonus", "Expenses back", "Into savings"] {
        assert!(o.says(described), "{described}");
    }
    let bonus = format!("#{} → #{}", made.bonus, made.into_savings);
    let back = format!("#{} → #{}", made.back, made.into_savings);
    o.on_the_line_of(&bonus, UNLINK);
    o.on_the_line_of(&back, UNLINK);
    // The first press arms it, and sends nothing.
    o.click_beside(&bonus, UNLINK);
    assert!(asked_for(&asked_now, UNLINK_METHOD).is_empty());
    o.on_the_line_of(&bonus, UNLINK_ARMED);
    o.on_the_line_of(&back, UNLINK);
    // The second unlinks.
    o.click_beside(&bonus, UNLINK_ARMED);
    assert_eq!(
        asked_for(&asked_now, UNLINK_METHOD),
        [json!({ "from_txn": made.bonus, "to_txn": made.into_savings })]
    );
    // Asked again, the visit holds the one link left, and is still chosen.
    still(&mut o);
    assert!(!o.says(&bonus));
    assert!(o.says(&back));
    let met = visit(&o, "Current", made.into_savings);
    assert_eq!(picture(&o, Picture::chosen_node), Some(met));
    // The close button lets it go.
    o.click_on(&icons::CLOSE.ch.to_string());
    assert_eq!(picture(&o, Picture::chosen), None);
    assert!(!o.says(LINKS_THROUGH));
}

#[test]
fn a_click_on_an_arrow_shows_its_payment_and_it_stays_chosen_when_the_book_is_asked_again() {
    let (t, made) = graphed("graph-tab-arrow");
    let (mut o, asked_now) = over(&t);
    let k = arrow(&o, "Bonus");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    assert_eq!(picture(&o, |p| p.arrow_at(at.0, at.1)), Some(k));
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert_eq!(picture(&o, Picture::chosen_arrow), Some(k));
    let title = format!("PAYMENT #{}", made.bonus);
    assert!(o.says(&title));
    for line in ["Bonus", "27/11/2026", "200.00 GBP", "Salary → Current", "1 link"] {
        assert!(o.says(line), "{line}");
    }
    // The amount is what moved, never below zero, in `text`.
    let amount = o.text("200.00 GBP");
    assert_eq!(o.drawn_in(amount), token(TEXT));
    // Another payment written from elsewhere in the window: the graph is
    // asked again, the arrows are others, and "Bonus" is still chosen.
    let graphs = asked_for(&asked_now, reply::GRAPH).len();
    let (salary, current) = (account(&t, "Salary"), account(&t, "Current"));
    let generation = picture(&o, Picture::generation);
    o.state.write(
        "txn.create",
        payment("2026-11-26", "Gift", salary, current, 1_000),
        |_| {},
    );
    o.sync();
    assert_eq!(asked_for(&asked_now, reply::GRAPH).len(), graphs + 1);
    assert_eq!(picture(&o, Picture::generation), generation + 1);
    let chosen = picture(&o, |p| p.chosen_arrow().map(|k| p.drawn().arrows[k].raw.txn_id));
    assert_eq!(chosen, Some(made.bonus));
    assert!(o.says(&title));
    // A click on it again lets it go.
    still(&mut o);
    let k = arrow(&o, "Bonus");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert_eq!(picture(&o, Picture::chosen), None);
    assert!(!o.says(&title));
}

#[test]
fn a_right_click_on_an_arrow_opens_the_menu_there_with_each_end_off_and_why() {
    let (t, made) = graphed("graph-tab-menu");
    let (mut o, _) = over(&t);
    o.ui.take_requests();
    let k = arrow(&o, "Card paid off");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Secondary);
    let shown = popups_shown(&mut o.ui);
    assert_eq!(shown.len(), 1);
    // It hangs from the point that was clicked.
    let point = in_window(&o, at);
    assert_eq!(
        shown[0].anchor,
        RectI::new(point.x.round() as i32, point.y.round() as i32, 1, 1)
    );
    placed(&mut o, &shown[0]);
    // Its start is inside the chain from Savings: off, with why under it.
    assert!(o.says("split start"));
    assert!(o.says("inside a chain"));
    assert!(all_off("split start"));
    assert!(o.says("split end"));
    assert!(!all_off("split end"));
    // "split end" pulls the card's end out of its starts and ends, and the
    // menu goes.
    o.click_on("split end");
    assert_eq!(picture(&o, Picture::menu), None);
    o.settled();
    visit(&o, "Card", made.paid_off);
    // Opened again, it puts it back.
    still(&mut o);
    o.ui.take_requests();
    let k = arrow(&o, "Card paid off");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Secondary);
    let shown = popups_shown(&mut o.ui);
    placed(&mut o, &shown[0]);
    assert!(o.says("rejoin end"));
    o.click_on("rejoin end");
    o.settled();
    assert_eq!(
        picture(&o, |p| p.drawn().nodes.iter().filter(|n| n.account == "Card").count()),
        1
    );
    // An income's end is its account's one node: "shared account".
    still(&mut o);
    o.ui.take_requests();
    let k = arrow(&o, "Salary");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Secondary);
    let shown = popups_shown(&mut o.ui);
    placed(&mut o, &shown[0]);
    assert!(o.says("shared account"));
    assert!(all_off("split start"));
}

#[test]
fn escape_closes_the_menu_first_and_then_the_side_box() {
    let (t, _) = graphed("graph-tab-escape");
    let (mut o, _) = over(&t);
    let k = arrow(&o, "Bonus");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert!(picture(&o, Picture::side_open));
    o.ui.take_requests();
    let k = arrow(&o, "Card paid off");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Secondary);
    let shown = popups_shown(&mut o.ui);
    placed(&mut o, &shown[0]);
    assert!(o.says("split end"));
    o.key(NamedKey::Escape, NONE);
    o.settled();
    assert!(!o.says("split end"), "the menu closed");
    assert_eq!(picture(&o, Picture::menu), None);
    assert!(picture(&o, Picture::side_open), "the side box did not");
    o.key(NamedKey::Escape, NONE);
    assert!(!picture(&o, Picture::side_open));
    // On another tab, Escape leaves what was chosen alone.
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert!(picture(&o, Picture::side_open));
    o.state.open(Panel::Payments);
    o.sync();
    o.key(NamedKey::Escape, NONE);
    assert!(picture(&o, Picture::side_open));
}

#[test]
fn the_wheel_and_a_pinch_zoom_about_the_pointer_a_drag_of_the_canvas_pans_and_the_hit_test_follows()
{
    zoomed_panned_and_found("graph-tab-view", 1.0);
}

#[test]
fn the_wheel_a_pinch_and_a_pan_follow_the_pointer_in_a_window_at_a_scale_of_1_25_as_well() {
    zoomed_panned_and_found("graph-tab-view-1-25", 1.25);
}

/// The wheel, a pinch and a drag of the canvas in a window at `scale`,
/// over a book in a directory named after `name`.
fn zoomed_panned_and_found(name: &str, scale: f64) {
    let (t, _) = graphed(name);
    let (mut o, _) = over_at(&t, scale);
    // Zoomed about Current's starts and ends, with the node nearest it,
    // which stays in the canvas.
    let middle = ends(&o, "Current");
    let near = picture(&o, |p| {
        let (x, y) = p.on_screen(middle);
        let far = |i: usize| {
            let (a, b) = p.on_screen(i);
            (a - x).hypot(b - y)
        };
        (0..p.drawn().nodes.len())
            .filter(|&i| i != middle)
            .min_by(|&i, &j| far(i).total_cmp(&far(j)))
            .expect("more than one node")
    });
    let (pointer, was, zoom) =
        picture(&o, |p| (p.on_screen(middle), p.on_screen(near), p.view().zoom));
    // A notch closer: what is under the pointer stays there, and the rest
    // moves away from it.
    wheel_at(&mut o, pointer, true);
    let factor = super::shape::ZOOM_STEP;
    assert!((picture(&o, |p| p.view().zoom) - zoom * factor).abs() < 1e-9);
    assert!(close(picture(&o, |p| p.on_screen(middle)), pointer));
    let now = picture(&o, |p| p.on_screen(near));
    let expected = (
        pointer.0 + (was.0 - pointer.0) * factor,
        pointer.1 + (was.1 - pointer.1) * factor,
    );
    assert!(close(now, expected), "{now:?} {expected:?}");
    // Every circle is drawn where the pointer finds it, and the pointer
    // finds the nearest node where it is drawn now.
    let (drawn, found_at) = picture(&o, |p| {
        let n = p.drawn().nodes.len();
        (
            circles(&sketch(p, 0.0, false), n),
            (0..n).map(|i| p.on_screen(i)).collect::<Vec<_>>(),
        )
    });
    for (i, (x, y, _, _)) in drawn.into_iter().enumerate() {
        assert!(close((x, y), found_at[i]), "{i}");
        assert_eq!(picture(&o, |p| p.node_at(x, y)), Some(i), "{i}");
    }
    let found = in_window(&o, now);
    pointer_to(&mut o, found);
    assert_eq!(picture(&o, Picture::hover_node), Some(near));
    // A notch back.
    wheel_at(&mut o, pointer, false);
    assert!((picture(&o, |p| p.view().zoom) - zoom).abs() < 1e-9);
    assert!(close(picture(&o, |p| p.on_screen(near)), was));
    // A drag of the empty canvas pans by as much as it moved.
    let empty = (4.0, 4.0);
    assert_eq!(picture(&o, |p| (p.node_at(4.0, 4.0), p.arrow_at(4.0, 4.0))), (None, None));
    drag(&mut o, empty, (empty.0 + 60.0, empty.1 + 30.0), true);
    let panned = picture(&o, |p| p.on_screen(near));
    assert!(close(panned, (was.0 + 60.0, was.1 + 30.0)), "{panned:?}");
    assert_eq!(picture(&o, Picture::chosen), None, "a pan chooses nothing");
    let found = in_window(&o, panned);
    pointer_to(&mut o, found);
    assert_eq!(picture(&o, Picture::hover_node), Some(near));
    // A pinch to half as big again, about Current's starts and ends.
    let pointer = picture(&o, |p| p.on_screen(middle));
    let (was, zoom) = picture(&o, |p| (p.on_screen(near), p.view().zoom));
    let at = in_window(&o, pointer);
    for (scale, phase) in [(1.0, PinchPhase::Began), (1.5, PinchPhase::Moved)] {
        o.ui.handle_event(WindowEvent::Pinch {
            position: at,
            scale,
            modifiers: Modifiers::default(),
            phase,
        });
    }
    o.sync();
    assert!((picture(&o, |p| p.view().zoom) - zoom * 1.5).abs() < 1e-9);
    assert!(close(picture(&o, |p| p.on_screen(middle)), pointer));
    let now = picture(&o, |p| p.on_screen(near));
    let expected = (
        pointer.0 + (was.0 - pointer.0) * 1.5,
        pointer.1 + (was.1 - pointer.1) * 1.5,
    );
    assert!(close(now, expected), "{now:?} {expected:?}");
    // "fit" puts it all back in the canvas.
    o.click_on("fit");
    let fitted = picture(&o, |p| p.view().fitted(&p.sim().at, p.size()));
    assert_eq!(picture(&o, |p| *p.view()), fitted);
}

#[test]
fn nothing_is_linked_or_unlinked_while_another_tab_writes_and_the_tab_says_it_waits() {
    let (t, made) = graphed("graph-tab-hold-book");
    let (mut o, scratch) = over_the_fake(
        &t,
        "graph-tab-hold",
        r#"        anything) held=$line ;;
        release) answer "$held" '{}'; answer "$line" '[]' ;;"#,
    );
    let state = o.state;
    split(&mut o, "Into savings", super::model::Side::End);
    split(&mut o, "Savings to card", super::model::Side::Start);
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let home = picture(&o, |p| (p.sim().at.x[leaves], p.sim().at.y[leaves]));
    // Another tab's write in flight: the tab says it waits.
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert!(untrack(|| state.graph.held()));
    assert!(o.says(WAITING));
    // A visit held over one it would link to is not ringed as a link: a
    // drop then sends nothing, and says nothing of its own.
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, false);
    assert_eq!(picture(&o, Picture::target), Some((arrived, true)));
    assert_eq!(rim(&o, arrived), PURPLE, "drawn as any visit to an asset");
    let end = in_window(&o, onto);
    button(&mut o, end, PointerButton::Primary, false);
    o.sync();
    heard_all(state);
    assert!(scratch.asked(LINK_METHOD).is_empty());
    assert_eq!(state.graph.said.get_untracked(), None);
    // Nor can a link be taken away.
    o.state.graph.picture.update(|p| p.put(leaves, home.0, home.1));
    still(&mut o);
    let met = visit(&o, "Current", made.into_savings);
    let at = picture(&o, |p| p.on_screen(met));
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert!(o.says(LINKS_THROUGH));
    assert!(all_off(UNLINK));
    // Once the other is answered, the same drop links.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(!o.says(WAITING));
    assert!(!all_off(UNLINK));
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, false);
    assert_eq!(rim(&o, arrived), OK_GREEN, "ringed as a link again");
    let end = in_window(&o, onto);
    button(&mut o, end, PointerButton::Primary, false);
    o.sync();
    heard_all(state);
    assert_eq!(
        scratch.asked(LINK_METHOD),
        [json!({ "from_txn": made.into_savings, "to_txn": made.savings_to_card })]
    );
}

#[test]
fn a_visit_held_over_another_as_the_window_loses_the_keyboard_links_nothing() {
    let (t, made) = graphed("graph-tab-focus");
    let (mut o, asked_now) = over(&t);
    split(&mut o, "Into savings", super::model::Side::End);
    split(&mut o, "Savings to card", super::model::Side::Start);
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let home = picture(&o, |p| (p.sim().at.x[leaves], p.sim().at.y[leaves]));
    o.ui.handle_event(WindowEvent::Focused(true));
    o.sync();
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, false);
    assert_eq!(picture(&o, Picture::target), Some((arrived, true)));
    // The keyboard goes to another window: the toolkit ends the press with
    // a release where the pointer was, and nothing is linked.
    o.ui.handle_event(WindowEvent::Focused(false));
    o.sync();
    assert!(asked_for(&asked_now, LINK_METHOD).is_empty());
    assert_eq!(picture(&o, Picture::dragged), None);
    assert_eq!(picture(&o, Picture::target), None);
    assert_eq!(picture(&o, Picture::chosen), None);
    assert_eq!(o.state.graph.said.get_untracked(), None);
    // Back in the window, the same drop links.
    o.ui.handle_event(WindowEvent::Focused(true));
    o.state
        .graph
        .picture
        .update(|p| p.put(leaves, home.0, home.1));
    still(&mut o);
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, true);
    assert_eq!(
        asked_for(&asked_now, LINK_METHOD),
        [json!({ "from_txn": made.into_savings, "to_txn": made.savings_to_card })]
    );
}

#[test]
fn at_rest_neither_the_frames_nor_a_pointer_over_nothing_work_the_picture_out_again() {
    let (t, _) = graphed("graph-tab-rest");
    let (mut o, _) = over(&t);
    let g = o.state.graph;
    // An arrow chosen: its dots run along it, frame after frame.
    let k = arrow(&o, "Bonus");
    let at = picture(&o, |p| p.on_arrow(k)).expect("a point of the arrow");
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    still(&mut o);
    assert_eq!(picture(&o, Picture::chosen_arrow), Some(k));
    assert_eq!(
        picture(&o, |p| (p.node_at(4.0, 4.0), p.arrow_at(4.0, 4.0))),
        (None, None)
    );
    let away = in_window(&o, (4.0, 4.0));
    pointer_to(&mut o, away);
    // Each time the picture is said to have changed.
    let told = Rc::new(Cell::new(0_u32));
    let counted = told.clone();
    let ((), owner) = create_root(|| {
        effect(move || {
            g.picture.with(|_| ());
            counted.set(counted.get() + 1);
        })
    });
    told.set(0);
    let flow = g.flow.get_untracked();
    let mut now = Instant::now();
    for _ in 0..20 {
        now += Duration::from_millis(16);
        o.ui.animate(now);
        o.ui.update();
    }
    assert_ne!(g.flow.get_untracked(), flow, "the dots ran");
    for (x, y) in [(6.0, 5.0), (8.0, 7.0), (5.0, 9.0)] {
        let there = in_window(&o, (x, y));
        pointer_to(&mut o, there);
    }
    assert_eq!(told.get(), 0, "the picture was left alone");
    // Onto a circle: what the pointer is over changed.
    let salary = node(&o, |n| n.account == "Salary");
    let on = in_window(&o, picture(&o, |p| p.on_screen(salary)));
    pointer_to(&mut o, on);
    assert_eq!(picture(&o, Picture::hover_node), Some(salary));
    assert_eq!(told.get(), 1);
    owner.dispose();
}

#[test]
fn the_picture_is_fitted_again_as_the_line_at_the_foot_shows_and_goes() {
    let (t, _) = graphed("graph-tab-foot");
    let (mut o, _) = over(&t);
    let g = o.state.graph;
    let fitted = |o: &Open| picture(o, |p| p.view().fitted(&p.sim().at, p.size()));
    let view = |o: &Open| picture(o, |p| *p.view());
    let current = ends(&o, "Current");
    let at = picture(&o, |p| p.on_screen(current));
    // A notch closer, so that it is not fitted.
    wheel_at(&mut o, at, true);
    assert_ne!(view(&o), fitted(&o));
    let tall = picture(&o, Picture::size);
    // A note at the foot: the canvas is shorter, and the picture is fitted
    // into it (Sophie's answer, 11/12/2026).
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    let short = picture(&o, Picture::size);
    assert!(short.height < tall.height && short.width == tall.width, "{tall:?} {short:?}");
    assert_eq!(view(&o), fitted(&o));
    // A notch closer again, and the note gone: as tall as it was, and
    // fitted again.
    wheel_at(&mut o, at, true);
    assert_ne!(view(&o), fitted(&o));
    g.said.set(None);
    o.sync();
    assert_eq!(picture(&o, Picture::size), tall);
    assert_eq!(view(&o), fitted(&o));
    // The line shown and gone while another tab shows leaves the canvas as
    // it was, and the picture as it was zoomed.
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    o.state.open(Panel::Payments);
    o.sync();
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    g.said.set(None);
    o.sync();
    o.state.open(Panel::Graph);
    o.sync();
    assert_eq!(picture(&o, Picture::size), tall);
    assert_eq!(view(&o), zoomed);
}

/// A note long enough to wrap onto a second line at the window's first
/// size, as long account names make a refused drop's.
const WRAPS: &str = "these are visits to different accounts (Joint current account at the \
                     building society and Joint current account at the other building \
                     society) and cannot be one, which is a long note that wraps onto a second \
                     line at the window's first size";

#[test]
fn the_picture_is_fitted_again_as_the_line_at_the_foot_wraps_onto_more_lines_or_fewer() {
    let (t, _) = graphed("graph-tab-wrap");
    let (mut o, _) = over(&t);
    let g = o.state.graph;
    let fitted = |o: &Open| picture(o, |p| p.view().fitted(&p.sim().at, p.size()));
    let view = |o: &Open| picture(o, |p| *p.view());
    let current = ends(&o, "Current");
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    let one = picture(&o, Picture::size);
    // Another note of one line: the canvas is as it was, and so is the zoom.
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    assert_ne!(zoomed, fitted(&o));
    g.said.set(Some(Said::hint("another note")));
    o.sync();
    assert_eq!(picture(&o, Picture::size), one);
    assert_eq!(view(&o), zoomed);
    // One that wraps onto a second line: the canvas is shorter, and the
    // picture is fitted into it.
    g.said.set(Some(Said::hint(WRAPS)));
    o.sync();
    let two = picture(&o, Picture::size);
    assert!(two.height < one.height && two.width == one.width, "{one:?} {two:?}");
    assert_eq!(view(&o), fitted(&o));
    // A notch closer, and a note of one line again: taller, and fitted.
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    assert_ne!(view(&o), fitted(&o));
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    assert_eq!(picture(&o, Picture::size), one);
    assert_eq!(view(&o), fitted(&o));
}

#[test]
fn coming_back_to_the_tab_fits_nothing_whatever_the_line_at_the_foot_said() {
    // Over the fake core, which answers the book asked again as the tab
    // shows a moment after the canvas has been measured, as the core does.
    let (t, _) = graphed("graph-tab-back-book");
    let (mut o, _scratch) = over_the_fake(&t, "graph-tab-back", "");
    let state = o.state;
    let g = state.graph;
    let fitted = |o: &Open| picture(o, |p| p.view().fitted(&p.sim().at, p.size()));
    let view = |o: &Open| picture(o, |p| *p.view());
    let current = ends(&o, "Current");
    let tall = picture(&o, Picture::size);
    let away_and_back = |o: &mut Open| {
        state.open(Panel::Payments);
        o.sync();
        state.open(Panel::Graph);
        o.sync();
    };
    // The side box open and the picture a notch closer: kept.
    let at = picture(&o, |p| p.on_screen(current));
    click_at(&mut o, at, PointerButton::Primary);
    o.sync();
    assert!(picture(&o, Picture::side_open));
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    away_and_back(&mut o);
    heard_all(state);
    o.sync();
    assert_eq!(view(&o), zoomed);
    g.picture.update(Picture::close_side);
    o.sync();
    // A note at the foot, as a refused drop leaves, and a notch closer:
    // the note goes as the tab shows again, before the book has answered,
    // and the canvas is as tall as it was without it. Nothing is fitted,
    // then or when the book answers.
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    assert_ne!(zoomed, fitted(&o));
    away_and_back(&mut o);
    assert_eq!(g.said.get_untracked(), None);
    assert_eq!(picture(&o, Picture::size), tall);
    assert_eq!(view(&o), zoomed);
    heard_all(state);
    o.sync();
    assert_eq!(view(&o), zoomed);
    // A note said while another tab shows has gone too.
    state.open(Panel::Payments);
    o.sync();
    g.said.set(Some(Said::error("a refusal answered meanwhile")));
    o.sync();
    state.open(Panel::Graph);
    o.sync();
    heard_all(state);
    o.sync();
    assert_eq!(g.said.get_untracked(), None);
    assert_eq!(picture(&o, Picture::size), tall);
    assert_eq!(view(&o), zoomed);
    // A note in front of her still fits the picture.
    g.said.set(Some(Said::hint("a note")));
    o.sync();
    assert_eq!(view(&o), fitted(&o));
}

#[test]
fn the_line_that_says_the_tab_waits_fits_nothing() {
    let (t, _) = graphed("graph-tab-wait-fit-book");
    let (mut o, _scratch) = over_the_fake(
        &t,
        "graph-tab-wait-fit",
        r#"        anything) held=$line ;;
        release) answer "$held" '{}'; answer "$line" '[]' ;;"#,
    );
    let state = o.state;
    let fitted = |o: &Open| picture(o, |p| p.view().fitted(&p.sim().at, p.size()));
    let view = |o: &Open| picture(o, |p| *p.view());
    let current = ends(&o, "Current");
    let tall = picture(&o, Picture::size);
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    assert_ne!(zoomed, fitted(&o));
    // Another tab's write while the tab shows: the faint line says the tab
    // waits, and the canvas is shorter for it, but nothing is fitted, nor
    // as the line goes once the write is answered.
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert!(o.says(WAITING));
    assert!(picture(&o, Picture::size).height < tall.height);
    assert_eq!(view(&o), zoomed);
    let released = |o: &mut Open| {
        state.request("release", json!({}), |_| {});
        heard_all(state);
        heard_all(state);
        o.sync();
    };
    released(&mut o);
    assert!(!o.says(WAITING));
    assert_eq!(picture(&o, Picture::size), tall);
    assert_eq!(view(&o), zoomed);
    // Back from another tab while a write sent there is in flight: the
    // same, as it shows and as it goes.
    state.open(Panel::Payments);
    o.sync();
    state.write("anything", json!({}), |_| {});
    heard_all(state);
    o.sync();
    state.open(Panel::Graph);
    o.sync();
    heard_all(state);
    o.sync();
    assert!(o.says(WAITING));
    assert_eq!(view(&o), zoomed);
    let at = picture(&o, |p| p.on_screen(current));
    wheel_at(&mut o, at, true);
    let zoomed = view(&o);
    released(&mut o);
    assert!(!o.says(WAITING));
    assert_eq!(view(&o), zoomed);
}

#[test]
fn the_hint_shows_whole_at_the_first_size_at_both_scales() {
    // GraphPanel.qml:724's was cut at the first size, and "double-click
    // fits" never showed.
    let words = Style::default()
        .font_family(FONT_FAMILY)
        .text_size(FONT_SIZE - 4.0);
    let mono = Style::default()
        .font_family(MONO_FAMILY)
        .text_size(FONT_SIZE - 3.0);
    for scale in [1.0, 1.25] {
        let (t, _) = graphed(&format!("graph-tab-hint-{scale}"));
        let (mut o, _) = over_at(&t, scale);
        // Measured in this window, at its scale, as the room is: text is
        // shaped at the size it is drawn, so its width differs a little from
        // one scale to another.
        assert_eq!(with_doc(|d| d.scale.as_f64()), scale, "measured at {scale}");
        let need = svg::measure_text(HINT, &words).0;
        let (shown, total) = picture(&o, |p| (p.graph().payments, p.graph().total));
        let (hint, counts) = (
            o.text(HINT),
            o.text(&counted(shown, total, Some(day(2025, 12, 11)))),
        );
        // The room it has beside counts as wide as a book of 400 of 99999
        // payments since 30/12/2025 makes them.
        let widest = svg::measure_text(&counted(400, 99_999, Some(day(2025, 12, 30))), &mono).0;
        let room = (hint.width + counts.width) as f32 / scale as f32 - widest;
        eprintln!("the hint at {scale}: {need} wide, room {room} ({hint:?}, counts {counts:?})");
        assert!(need + 1.0 <= room, "at {scale}: {need} in {room}");
    }
}

#[test]
fn the_core_stopping_with_a_link_in_flight_says_what_the_qml_said() {
    let (t, made) = graphed("graph-tab-stopped-book");
    let (mut o, scratch) = over_the_fake(&t, "graph-tab-stopped", "        link.create) ;;");
    let state = o.state;
    split(&mut o, "Into savings", super::model::Side::End);
    split(&mut o, "Savings to card", super::model::Side::Start);
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, true);
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    assert!(state.graph.saving.get_untracked());
    // A second drop meanwhile sends nothing: one write at a time.
    o.state.graph.picture.update(|p| p.put(leaves, 0.0, 0.0));
    still(&mut o);
    let arrived = visit(&o, "Savings", made.into_savings);
    let leaves = visit(&o, "Savings", made.savings_to_card);
    let (from, onto) = picture(&o, |p| (p.on_screen(leaves), p.on_screen(arrived)));
    drag(&mut o, from, onto, true);
    heard_all(state);
    assert_eq!(scratch.asked(LINK_METHOD).len(), 1);
    state.request("die", json!({}), |_| {});
    until("the core's end", || {
        pump();
        !state.graph.saving.get_untracked()
    });
    o.sync();
    let words = Write::Change.stopped();
    assert_eq!(state.graph.said.get_untracked(), Some(Said::error(words)));
    said_in_amber(&mut o, words);
}

/// The frames of the window on the graph over a book of about a hundred
/// payments, from the picture's first frame until it has come to rest,
/// each timed from the frame's start to the GPU's end of drawing it, at
/// `scale`: how many there were, and the median, the 95th percentile and
/// the worst, in milliseconds.
fn frames_while_settling(scale: f64) -> Option<(usize, f64, f64, f64)> {
    use anti_webui::wgpu::{Gpu, Offscreen, Renderer};
    use std::time::{Duration, Instant};
    let gpu = match Gpu::headless() {
        Ok(gpu) => gpu,
        Err(e) => {
            eprintln!("no GPU to draw with: {e}");
            return None;
        }
    };
    let t = Throwaway::seeded(&format!("graph-tab-frames-{scale}"));
    let mut call = |method: &str, params: Value| {
        t.book
            .borrow_mut()
            .call(method, params)
            .map_err(|e| format!("{method}: {e:?}"))
    };
    crate::shot::more_payments_in(&mut call).unwrap();
    more_graph_in(&mut call).unwrap();
    let book = t.book.clone();
    let mut o = Open::built(scale, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 11));
        state.attach(Core::local(state.core, move |method, params| {
            answered_by(&mut book.borrow_mut(), method, params)
        }));
        state.follow_book();
        state.open(Panel::Graph);
        (state, root(state))
    });
    o.sync();
    let (w, h) = (
        (f64::from(WIDTH) * scale).round() as u32,
        (f64::from(HEIGHT) * scale).round() as u32,
    );
    let format = anti_webui::wgpu::wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = Renderer::new(&gpu.device, format);
    let target = Offscreen::new(&gpu, format, w, h);
    let mut now = Instant::now();
    let mut times = Vec::new();
    while o.ui.animating() && times.len() < 625 {
        now += Duration::from_millis(16);
        let start = Instant::now();
        o.ui.animate(now);
        o.ui.update();
        let scene = o.ui.paint(now);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.render(&gpu.device, &gpu.queue, &mut encoder, &target.view, &scene);
        gpu.queue.submit([encoder.finish()]);
        let _ = gpu
            .device
            .poll(anti_webui::wgpu::wgpu::PollType::wait_indefinitely());
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let nodes = picture(&o, |p| p.drawn().nodes.len());
    let arrows = picture(&o, |p| p.drawn().arrows.len());
    eprintln!("at {scale}: {nodes} nodes, {arrows} arrows, at rest: {}", picture(&o, Picture::settled));
    times.sort_by(f64::total_cmp);
    let n = times.len();
    Some((n, times[n / 2], times[n * 95 / 100], times[n - 1]))
}

#[test]
#[ignore = "measures frames on the GPU: run alone, with --ignored --nocapture, in release-fast"]
fn frame_times_while_the_picture_settles() {
    for scale in [1.0, 1.25] {
        let Some((n, median, p95, worst)) = std::thread::spawn(move || frames_while_settling(scale))
            .join()
            .expect("the frames were run")
        else {
            return;
        };
        eprintln!(
            "at {scale}: {n} frames to rest; median {median:.2} ms, 95th percentile {p95:.2} ms, \
             worst {worst:.2} ms"
        );
    }
}
