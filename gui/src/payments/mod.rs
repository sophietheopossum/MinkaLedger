//! The payments register, PAYMENTS (`Panel::Payments`, the "payments"
//! tab): the port of modules/PaymentsPanel.qml's list. Every payment of
//! the book, newest first, a page of 60 at a time, to search, to filter to
//! an account, to tick and link, and to open in the editor ([`editor`]) or
//! follow along its thread ([`thread`]), which show in a pane beside the
//! list ([`pane`]). What it makes of the core's answers is `model`'s.
//!
//! The book is asked for the first page as the tab shows, with what is
//! kept dropped, and from the top (`refilter`, :92-101); whenever it is
//! written to while the tab shows, for as many payments as are listed, and
//! the list stays where it was scrolled to (`refreshCurrent`, :113-119,
//! :143-151); and as the search or the account is changed, which drops
//! what is kept and starts from the top again (:543, :549). Reaching the
//! list's end asks for the next page (:184-207, :603-611); a payment a page
//! has that the list has already is left out (:196-197). Every question is
//! of a generation, which the next search or refresh moves on, and an
//! answer to an older one is dropped (:130-132, :158, :164-165, :191-193).
//!
//! A click on a row ticks it, or unticks it (:401-409, :631), and
//! "Link N" links the ticked payments, each to the next in the order the
//! money moved (:411-444, [`link`]). A row's ✎ opens the payment in the
//! editor, and closes it again; its ⛓ shows the thread it is in (:706-742,
//! [`open_pane`]). The pointer over a row shows what the payment did to
//! each account it touched in a card under the row (:473-502, :1180-1240,
//! [`card`]). A payment the editor saved out of the search stays where it
//! was, marked (:55-101, :389-397, [`saved`]).
//!
//! What differs from the QML, each a default told to Sophie (10/12/2026),
//! or for the reason given:
//! - there is no Done: the tabs navigate (:576-580);
//! - the account filter has a way back to every account, md3e's close icon
//!   beside it while one is chosen, where the QML's could not be cleared
//!   once an account was picked (:545-550);
//! - the search is md3e's outlined field and the filter the kit's account
//!   picker; "Link N" is filled while two or more are ticked, as it was
//!   the QML's primary button then (:572), and outlined otherwise;
//! - a row's tick is md3e's checkbox, `red` while ticked, and a ticked row
//!   is drawn as a chosen row is (`theme::chosen_row`), where the QML's were
//!   `purple` and `purpleDim` (:621, :651); the row open in the
//!   editor or followed in the thread has a `red` edge, where the QML's was
//!   `purple` (:623-624);
//! - ✎ and ⛓ are md3e's icon buttons, ✎ a toggle, `red` while its payment
//!   is open in the editor (:706-718), and ⛓ md3e's link icon with the
//!   count after it, `purple` while the payment is linked (:719-742): the
//!   window's fonts have no "⛓". While a write is in flight both are off,
//!   and so is the tick: the QML's ✎ and tick did nothing then (:258-259,
//!   :403-404), and its ⛓ followed the thread and left the editor open
//!   beside it, as closing it was refused (:446-449, :287-289). They are
//!   off too while the list shows rows asked for before the book's last
//!   write (below);
//! - every date is d/M/yyyy, set at the right of a column as wide as the
//!   widest date (:654-661);
//! - "Link N" sends its links one at a time, each once the last is
//!   answered, where the QML sent them all at once (:427-443): one write in
//!   flight. A link the book has already counts as made, as in the QML; a
//!   payment ticked and then hidden by a search keeps the date it was
//!   ticked with, so it is linked in date order too, where the QML put it
//!   by its id (:423). When the core stops between two, the links not
//!   sent are not sent, the ticks stay, and the status line says the kit's
//!   words (`kit::messages::Write::Change`);
//! - "N link(s) could not be made" stays on the status line until the next
//!   write, where the QML's was wiped by the refresh that followed it
//!   (:176, :438-440); the status line is `warnAmber`, where the QML's was
//!   `red` (:1174);
//! - the next page is asked when the list is scrolled to within four rows
//!   of its end, where the QML asked at the end itself (:607-611);
//! - a search or a filter the core refuses lists nothing, "0 of 0", with
//!   the refusal on the status line, where the QML's list kept the last
//!   search's payments and added the new one's next page after them
//!   (:166, :186-191);
//! - the card is placed by the row as the pointer moves over it, where the
//!   QML placed it as the pointer entered (:635-638), and goes while the
//!   list scrolls under the pointer; a payment's card is asked for once
//!   until the book is next written to, a refusal included, where the QML
//!   asked again each time the pointer entered the row, and an answer
//!   asked before the book was last written to is dropped;
//! - the search, the filter, the ticks and the pane open last while
//!   another tab shows, as the QML's lasted while it was hidden; the card
//!   goes; and what they are on is looked up as the tab shows again, when
//!   another tab wrote to the book meanwhile (below), where the QML acted
//!   on the ids it held.
//!
//! One write is in flight at a time (`saving`, :128-129): "Link N" and the
//! panes' writes share it.
//!
//! The book gives a deleted payment's id to the next one recorded when it
//! was the newest (`txn.id`, migrations/0001_init.sql:306-307): a payment
//! deleted from another tab, by a rule's change say, and one recorded
//! after it, would leave the editor, the thread and the ticks on another
//! payment than the one shown. So when the register follows the book past
//! a write another tab made, as the tab shows again or while it shows,
//! the payment open in the pane and each one ticked are asked for as the
//! book has them ([`look`], Sophie's pick, 10/12/2026); the register's own
//! writes, Save, Delete, unlink and "Link N", are told apart
//! ([`write_own`]) and start no look. One that is gone, is not the payment
//! she saw, or could not be checked, is let go: the pane closes, or the
//! tick goes, and the status line says so in `warnAmber`. One that is the
//! same stays as it was, what is typed in the editor included. Until every
//! answer has come, Save, Delete, unlink and "Link N" are off
//! (`checking`), and the status line says that it is checking, in the
//! panel's faint words.
//!
//! For the same reason a row opens nothing and ticks nothing while the
//! list shows rows asked for before the book's last write
//! ([`rows_are_current`], her rule for UPCOMING's rows, 7/12/2026): from
//! the write's answer until the list asked again is answered, or for as
//! long as that is refused. Its ✎, ⛓ and tick are off meanwhile.
//!
//! The core does what it is sent in order, so a write sent while another
//! tab's is in flight is done after it, on payments it may have deleted
//! and given the ids of. So while one is ([`Payments::elsewhere`], Sophie's
//! answer, 10/12/2026), Save, Delete, Enter, Ctrl+Enter, unlink and "Link
//! N" are off, and a row opens nothing and ticks nothing; "Link N" stops
//! between two links when one is sent meanwhile, every tick kept, and
//! says so in `warnAmber`, to be pressed again. Meanwhile the status line
//! says that it waits for the book, in the panel's faint words, in place
//! of what it said, which is said again once that write is answered. The
//! book has moved on by then, and following it, above, takes over.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! PaymentsPanel.qml.

pub mod editor;
pub mod model;
pub mod pane;
#[cfg(test)]
mod tests;
pub mod thread;

use crate::core::{Failed, Reply, Status};
use crate::frame::panel_box_headed;
use crate::kit::buttons::{self, SAVING};
use crate::kit::date::column_w;
use crate::kit::focus::within;
use crate::kit::messages::{Said, WAITING, Write, faults, status_line, write_once};
use crate::kit::pickers::{account_picker, offered};
use crate::kit::rows::{current, its_own, search_field, shown_while};
use crate::kit::tip;
use crate::model::Scales;
use crate::model::reply::{self, Txn, TxnContext, Unreadable};
use crate::overview::list as rows_list;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;
use anti_webui_md3e::icons;
use model::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What links two payments (:430).
pub const LINK_METHOD: &str = "link.create";

/// Between the head's parts (:530), and how wide the filter is (:546).
const HEAD_GAP: f32 = 8.0;
const ACCOUNT_W: f32 = 170.0;
/// Between the list and a pane (:586), and the share of the width each
/// takes while a pane is open (:590, :753).
const PANES_GAP: f32 = 10.0;
const LIST_SHARE: f32 = 56.0;
pub const PANE_SHARE: f32 = 44.0;
/// The corners of the list's box and the pane's (:593, :756), and how far
/// in from the list's edge the rows are (:600).
const BOX_RADIUS: f32 = 5.0;
const LIST_INSIDE: f32 = 4.0;
/// A row: its height (:619), corners (:620), sides (:644-645), between its
/// parts (:646), the note a kept row has (:676, :687), its amount's column
/// (:698), and the room the link and its count take, 34 in the QML, whose
/// "⛓" was a glyph (:722).
pub const ROW_H: f32 = 34.0;
const ROW_RADIUS: f32 = 3.0;
const ROW_SIDE: f32 = 6.0;
const ROW_GAP: f32 = 8.0;
const NOTE_GAP: f32 = 6.0;
const NOTE_W: f32 = 140.0;
const AMOUNT_W: f32 = 84.0;
const THREAD_W: f32 = 44.0;
const COUNT_GAP: f32 = 2.0;
/// How near the list's end it is scrolled when the next page is asked.
pub const NEAR_END: f32 = 4.0 * ROW_H;
/// The card under the pointer (`kit::tip::card`): between the parts of a
/// line (:1212), and its account's column (:1214).
const TIP_PARTS: f32 = 8.0;
const TIP_ACCOUNT_W: f32 = 130.0;

/// The panel's boxes and inputs, to give the keys to and to scroll.
#[derive(Clone, Copy)]
pub struct Inputs {
    pub panel: NodeRef,
    /// The list, which scrolls.
    pub list: NodeRef,
    pub search: NodeRef,
    pub account: NodeRef,
    /// The pane beside the list.
    pub pane: NodeRef,
}

/// The payment under the pointer, and where its card hangs from in the
/// panel, from the panel's corner: its row's left end, at the row's foot
/// (`hoverTxn`, `tipX`, `tipY`, :477-480, :635-638; `CARD_HANG`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hover {
    pub id: i64,
    pub at: (f64, f64),
}

/// What the payments register holds (`AppState::payments`), which the
/// window keeps while it is open, as the QML's panel kept it while it was
/// hidden. Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Payments {
    /// What the core listed, newest first (`rows`, :38), and how many
    /// payments match (`total`, :39).
    pub rows: Signal<Vec<Txn>>,
    pub total: Signal<i64>,
    /// What is searched for, and the account the list is filtered to
    /// (`searchField`, `accountFilter`, :50, :538-550).
    pub search: Signal<String>,
    pub account: Signal<Option<i64>>,
    /// The payments ticked to link, in the order they were ticked
    /// (`picked`, :40).
    pub ticked: Signal<Vec<Tick>>,
    /// The payment the editor saved out of the search, kept where it was
    /// (`kept`, :55-69).
    pub kept: Signal<Option<Kept>>,
    /// The pane beside the list, and the payment it is on (`editing`,
    /// `following`, :41-42).
    pub pane: Signal<Option<Pane>>,
    /// A write is in flight (`saving`, :128-129), and a page is being asked
    /// for (`loading`, :127).
    pub saving: Signal<bool>,
    pub loading: Signal<bool>,
    /// What the status line says of a write (`note`, :49).
    pub said: Signal<Option<Said>>,
    /// The core's refusal of the last page asked, which the next page
    /// answered takes away.
    pub unread: Signal<Option<String>>,
    /// A page that came and does not read.
    pub fault: Signal<Option<Unreadable>>,
    /// The payment under the pointer (`hoverTxn`, :477).
    pub hovered: Signal<Option<Hover>>,
    /// What `txn.context` answered for each payment since the book was last
    /// written to (`contexts`, :478), and the payments asked for since
    /// then, answered or not.
    pub contexts: Signal<HashMap<i64, TxnContext>>,
    asked: Signal<HashSet<i64>>,
    /// "Link N" is sending its links: the writes it makes ask for no
    /// refresh of their own, and one follows the last.
    pub linking: Signal<bool>,
    /// A look at the book is checking what is open and ticked ([`look`]),
    /// and bumped by every look: an answer to an older one is dropped.
    pub checking: Signal<bool>,
    looks: Signal<u64>,
    /// What the editor holds, and the thread pane.
    pub edit: editor::Edit,
    pub thread: thread::Thread,
    /// The book's revision the register last followed it to, and how many
    /// of the revisions since are its own writes' ([`write_own`]): more
    /// revisions than that are another tab's writes.
    followed: Signal<u64>,
    own: Signal<u64>,
    /// The book's revision the rows listed were asked for at
    /// ([`rows_are_current`]).
    listed_at: Signal<u64>,
    /// What the window shows of the core, whose writes in flight tell
    /// another tab's write from the register's own ([`Payments::elsewhere`]).
    core: Status,
    pub inputs: Inputs,
    /// Bumped by every search and refresh: an answer to an older one is
    /// dropped (`generation`, :130-132).
    generation: Signal<u64>,
    /// How far the list is scrolled, and how high it is, once laid out.
    scrolled: Signal<f32>,
    list_h: Signal<f32>,
    /// The panel's size, once laid out.
    room: Signal<(f32, f32)>,
}

impl Payments {
    /// The register as it first is: nothing listed, searched, filtered or
    /// ticked, over the window's `core`. Make it in the window's root: what
    /// it holds is the window's.
    pub fn new(core: Status) -> Payments {
        Payments {
            rows: signal(Vec::new()),
            total: signal(0),
            search: signal(String::new()),
            account: signal(None),
            ticked: signal(Vec::new()),
            kept: signal(None),
            pane: signal(None),
            saving: signal(false),
            loading: signal(false),
            said: signal(None),
            unread: signal(None),
            fault: signal(None),
            hovered: signal(None),
            contexts: signal(HashMap::new()),
            asked: signal(HashSet::new()),
            linking: signal(false),
            checking: signal(false),
            looks: signal(0),
            edit: editor::Edit::new(),
            thread: thread::Thread::new(),
            followed: signal(0),
            own: signal(0),
            listed_at: signal(0),
            core,
            inputs: Inputs {
                panel: node_ref(),
                list: node_ref(),
                search: node_ref(),
                account: node_ref(),
                pane: node_ref(),
            },
            generation: signal(0),
            scrolled: signal(0.0),
            list_h: signal(0.0),
            room: signal((0.0, 0.0)),
        }
    }

    /// The generation of the last search or refresh asked.
    // Only the tests read it: the register compares its own.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn generation(self) -> u64 {
        self.generation.get_untracked()
    }

    /// Nothing may be written on what the register holds: a write is in
    /// flight, the register's own or another tab's ([`Payments::elsewhere`]),
    /// or a look at the book is checking what it would act on. Tracked.
    pub fn held(self) -> bool {
        self.saving.get() || self.checking.get() || self.elsewhere()
    }

    /// A write another tab sent is in flight: the window's writes in flight
    /// are more than the register's own, one at most, sent while `saving`
    /// is (`core::Status::writing_besides`). The core does what it was sent
    /// in order, so one sent now would be done after it, on a payment it
    /// may have deleted and its id given to another. Tracked.
    pub fn elsewhere(self) -> bool {
        self.core.writing_besides(self.saving.get())
    }
}

/// What the list shows, row by row: what the core listed with the kept
/// payment put back (`listRows`, :71-74).
fn shown_lines(state: AppState, scales: Memo<Scales>) -> Memo<Vec<Line>> {
    let p = state.payments;
    memo(move || {
        p.rows.with(|rows| {
            p.kept
                .with(|kept| scales.with(|scales| lines(rows, kept.as_ref(), scales)))
        })
    })
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let p = state.payments;
    let scales = state.scales();
    let shown = shown_lines(state, scales);
    follows_the_book(state);
    editor::follow(state);
    thread::follow(state);
    panel_box_headed(head(state, shown))
        .node_ref(p.inputs.panel)
        .relative()
        .flex_1()
        .min_h(0.0_f32)
        .on_resized(move |width, height| p.room.set_if_changed((width, height)))
        .on_hover(move |inside| {
            if !inside {
                p.hovered.set_if_changed(None);
            }
        })
        .child(faults(move || vec![p.fault.get(), p.thread.fault.get()]))
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_row()
                .gap(PANES_GAP)
                .child(list_box(state, shown))
                .child(pane::pane(state)),
        )
        .child(status_line(move || {
            if p.checking.get() {
                Some(Said::faint(CHECKING))
            } else if p.elsewhere() {
                Some(Said::faint(WAITING))
            } else {
                p.said.get().or_else(|| p.unread.get().map(Said::error))
            }
        }))
        .child(card(state, scales))
}

/// The register follows the book while it shows: a fresh look as it shows
/// from another tab, and a refresh whenever the book is written to while
/// it shows, once the register's own write in flight, if one is, has been
/// answered; "Link N" asks for its refresh itself once its last link is
/// answered ([`link`]). Either way, what is open and ticked is looked up
/// when another tab wrote to the book since the register last followed it
/// ([`caught_up`], [`look`]). The cards asked for go whenever the book is
/// written to, shown or not (:473-502). A search or a filter changed
/// starts again from the top.
fn follows_the_book(state: AppState) {
    let p = state.payments;
    effect_with(move |was_shown: Option<bool>| {
        let shown = state.panel.get() == Panel::Payments;
        let revision = state.core.revision.get();
        let writing = p.saving.get();
        if !shown {
            if was_shown == Some(true) {
                untrack(|| p.hovered.set(None));
            }
        } else if was_shown != Some(true) {
            untrack(|| {
                let elsewhere = caught_up(state);
                opened(state);
                if elsewhere {
                    look(state);
                }
            });
        } else if !writing && untrack(|| p.followed.get()) != revision {
            untrack(|| {
                let elsewhere = caught_up(state);
                refresh(state);
                if elsewhere {
                    look(state);
                }
            });
        }
        shown
    });
    effect_with(move |before: Option<u64>| {
        let revision = state.core.revision.get();
        if before.is_some_and(|before| before != revision) {
            untrack(|| {
                batch(|| {
                    p.contexts.set(HashMap::new());
                    p.asked.set(HashSet::new());
                })
            });
        }
        revision
    });
    effect_with(move |before: Option<(String, Option<i64>)>| {
        let now = (p.search.get(), p.account.get());
        if before.as_ref().is_some_and(|before| *before != now) {
            untrack(|| refilter(state));
        }
        now
    });
}

/// The register follows the book to its revision now: whether another tab
/// wrote to it since the register last followed it, a revision more than
/// its own writes made ([`write_own`]).
fn caught_up(state: AppState) -> bool {
    let p = state.payments;
    let revision = state.core.revision.get_untracked();
    let moved = revision.saturating_sub(p.followed.get_untracked());
    let elsewhere = moved > p.own.get_untracked();
    batch(|| {
        p.followed.set(revision);
        p.own.set(0);
    });
    elsewhere
}

/// One of the register's own writes, Save, Delete or unlink: `write_once`
/// on `saving`, whose revision, once the core has done it, is counted as
/// the register's own, so that following the book takes it for no other
/// tab's write and starts no look ([`caught_up`]). It is counted in the
/// batch that clears `saving`, before `done` hears the core's result: the
/// register refreshes once `saving` is clear, however the toolkit orders
/// the write's answer against what follows the book.
pub fn write_own(
    state: AppState,
    method: &str,
    params: Value,
    done: impl FnOnce(Value) + 'static,
) {
    let p = state.payments;
    write_once(state, p.saving, p.said, Write::Change, method, params, move |answer| {
        p.own.update(|own| *own += 1);
        done(answer);
    });
}

/// The tab shows from another: a fresh look at the book, so what is kept
/// goes (:99-101).
fn opened(state: AppState) {
    state.payments.kept.set(None);
    search(state, None);
}

/// The register followed the book past a write another tab made, as the
/// tab showed again or while it showed: the payment open in the pane and
/// each ticked one are asked for as the book has them now, quietly, for
/// one deleted is refused. Until every answer has come nothing may be
/// written on them (`checking`, [`Payments::held`]), and the status line
/// says so ([`CHECKING`]); a newer look drops this one's answers. Asked
/// after the list, which so is the book's by then.
fn look(state: AppState) {
    let p = state.payments;
    let round = p.looks.get_untracked() + 1;
    let mut ids: Vec<i64> = p
        .ticked
        .with_untracked(|ticks| ticks.iter().map(|tick| tick.id).collect());
    ids.extend(p.pane.get_untracked().map(Pane::id));
    ids.sort_unstable();
    ids.dedup();
    batch(|| {
        p.looks.set(round);
        p.checking.set(!ids.is_empty());
    });
    let answers: Rc<RefCell<HashMap<i64, Reply>>> = Rc::default();
    let asked = ids.len();
    for id in ids {
        let answers = answers.clone();
        state.quiet(reply::GET, json!({ "id": id }), move |answer| {
            if p.looks.get_untracked() != round {
                return;
            }
            let all = {
                let mut answers = answers.borrow_mut();
                answers.insert(id, answer);
                answers.len() == asked
            };
            if all {
                looked(state, &answers.borrow());
            }
        });
    }
}

/// Every answer to a look has come, `answers`: what is gone, another
/// payment, or could not be checked is let go ([`model::lost`]), the pane
/// closed and the ticks taken off, and the status line says so.
fn looked(state: AppState, answers: &HashMap<i64, Reply>) {
    let p = state.payments;
    let pane = p.pane.get_untracked();
    let known = pane.and_then(|pane| known_open(state, pane));
    let gone = p.ticked.with_untracked(|ticks| {
        lost(pane.map(|pane| (pane.id(), known.as_ref())), ticks, answers)
    });
    let closed = pane.filter(|_| gone.pane).map(|pane| {
        let description = known.as_ref().map_or("", |known| known.description.as_str());
        (pane, description)
    });
    let words = lost_words(closed, gone.ticks.len());
    batch(|| {
        p.checking.set(false);
        if gone.pane {
            if within(p.inputs.pane) {
                state.keys.focus();
            }
            p.pane.set(None);
        }
        if !gone.ticks.is_empty() {
            p.ticked.update(|ticks| ticks.retain(|tick| !gone.ticks.contains(&tick.id)));
        }
        if let Some(words) = words {
            p.said.set(Some(Said::error(words)));
        }
    });
}

/// The payment `pane` is open on, as she knew it: as the editor was filled
/// with it, or as the list had it when its thread was opened.
fn known_open(state: AppState, pane: Pane) -> Option<Known> {
    let p = state.payments;
    match pane {
        Pane::Edit(id) => p.edit.held.with_untracked(|held| {
            held.as_ref()
                .filter(|txn| txn.id == id)
                .map(Known::of)
        }),
        Pane::Thread(_) => p.thread.was.get_untracked(),
    }
}

/// What is looked at changed, by a search or a filter: what is kept goes,
/// and the list starts from the top (`refilter`, :92-96). While the tab
/// is hidden it is asked for as it shows.
pub fn refilter(state: AppState) {
    state.payments.kept.set(None);
    if state.panel.get_untracked() == Panel::Payments {
        search(state, None);
    }
}

/// The book was written to: as many payments as are listed are asked for
/// again, and the list stays where it was (`refreshCurrent`, :113-119).
pub fn refresh(state: AppState) {
    let listed = state.payments.rows.with_untracked(Vec::len);
    search(state, Some(listed));
}

/// Asks for the first `count` payments, or a page, a request at a time of
/// at most 500, and replaces the list once all have come, so it never
/// shows shorter in between (`search`, :153-182). Each request starts past
/// every payment the last one gave, as the QML's did (:162-169), and a
/// payment it has already is left out: payments written ahead of it
/// between two requests, by another process, list none twice and do not
/// make it ask for the same again. Given a count it is a refresh, which
/// keeps the list where it was; otherwise the list goes back to its top. A
/// new generation: an answer to an older one is dropped.
fn search(state: AppState, count: Option<usize>) {
    let p = state.payments;
    let generation = p.generation.get_untracked() + 1;
    let asked = Asked {
        want: count.unwrap_or(0).max(PAGE),
        generation,
        refresh: count.is_some(),
        search: p.search.get_untracked(),
        account: p.account.get_untracked(),
        at: state.core.revision.get_untracked(),
    };
    batch(|| {
        p.generation.set(generation);
        p.loading.set(true);
    });
    step(state, Rc::new(asked), Rc::default());
}

/// What a search has collected, and where its next request starts.
#[derive(Default)]
struct Collected {
    rows: Vec<Txn>,
    offset: usize,
}

/// What a search asks, for each of its requests, and the book's revision
/// it was asked at, which the rows it lists are of.
struct Asked {
    want: usize,
    generation: u64,
    refresh: bool,
    search: String,
    account: Option<i64>,
    at: u64,
}

/// One request of a search, from what it has `collected`.
fn step(state: AppState, asked: Rc<Asked>, collected: Rc<RefCell<Collected>>) {
    let (offset, have) = {
        let collected = collected.borrow();
        (collected.offset, collected.rows.len())
    };
    let limit = CAP.min(asked.want - have);
    let params = browse_params(&asked.search, asked.account, offset, limit);
    state.request(reply::BROWSE, params, move |answer| {
        let p = state.payments;
        if p.generation.get_untracked() != asked.generation {
            return;
        }
        let Some(page) = page_of(state, answer) else {
            batch(|| {
                p.loading.set(false);
                // Refused, a search lists nothing: the last one's rows are
                // not left under it, nor its pages added after them.
                if !asked.refresh {
                    p.rows.set(Vec::new());
                    p.total.set(0);
                    p.hovered.set(None);
                    p.scrolled.set(0.0);
                    p.listed_at.set(asked.at);
                }
            });
            if !asked.refresh {
                p.inputs.list.scroll_to(0.0, 0.0);
            }
            return;
        };
        let came = page.rows.len();
        let (offset, have) = {
            let mut collected = collected.borrow_mut();
            let fresh = fresh(&collected.rows, page.rows);
            collected.rows.extend(fresh);
            collected.offset += came;
            (collected.offset, collected.rows.len())
        };
        if came == limit && have < asked.want && (offset as i64) < page.total {
            step(state, asked, collected);
            return;
        }
        let rows = std::mem::take(&mut collected.borrow_mut().rows);
        batch(|| {
            p.ticked
                .update(|ticks| *ticks = redated(ticks, &rows));
            p.rows.set(rows);
            p.listed_at.set(asked.at);
            p.total.set(page.total);
            p.loading.set(false);
            if !asked.refresh {
                p.hovered.set(None);
                p.scrolled.set(0.0);
            }
        });
        if !asked.refresh {
            p.inputs.list.scroll_to(0.0, 0.0);
        }
        reach_more(state);
    });
}

/// The page an answer is, if it is one: a refusal is said on the status
/// line, and an answer that does not read in the panel. Either takes away
/// what the last page answered said.
fn page_of(state: AppState, answer: Result<Value, Failed>) -> Option<reply::Browsed> {
    let p = state.payments;
    let read = answer
        .map_err(|failed| failed.to_string())
        .map(|answer| reply::browse(&answer));
    batch(|| match read {
        Ok(Ok(page)) => {
            p.unread.set(None);
            p.fault.set(None);
            Some(page)
        }
        Ok(Err(why)) => {
            p.unread.set(None);
            p.fault.set(Some(why));
            None
        }
        Err(refused) => {
            p.unread.set(Some(refused));
            None
        }
    })
}

/// The next page, after what is listed, unless one is being asked for or
/// every payment is listed (`loadMore`, :184-207). Payments listed already
/// are left out, and only a page that added something looks again, so a
/// page that was all overlap does not ask for itself for ever. An answer
/// to a generation that has gone is dropped.
pub fn load_more(state: AppState) {
    let p = state.payments;
    let listed = p.rows.with_untracked(Vec::len);
    if p.loading.get_untracked() || listed as i64 >= p.total.get_untracked() {
        return;
    }
    let generation = p.generation.get_untracked();
    p.loading.set(true);
    let params = browse_params(
        &p.search.get_untracked(),
        p.account.get_untracked(),
        listed,
        PAGE,
    );
    state.request(reply::BROWSE, params, move |answer| {
        if p.generation.get_untracked() != generation {
            return;
        }
        p.loading.set(false);
        let Some(page) = page_of(state, answer) else {
            return;
        };
        let fresh = p.rows.with_untracked(|rows| fresh(rows, page.rows));
        let added = !fresh.is_empty();
        batch(|| {
            p.total.set(page.total);
            if added {
                p.ticked.update(|ticks| *ticks = redated(ticks, &fresh));
                p.rows.update(|rows| rows.extend(fresh));
            }
        });
        if added {
            reach_more(state);
        }
    });
}

/// Whether the list is scrolled to within [`NEAR_END`] of its end: what
/// it shows, the kept payment counted, against how far down it is and how
/// high it is.
pub fn near_the_end(state: AppState) -> bool {
    let p = state.payments;
    let shown = p.rows.with_untracked(Vec::len)
        + usize::from(p.kept.with_untracked(|kept| {
            kept.as_ref().is_some_and(|kept| {
                p.rows
                    .with_untracked(|rows| !rows.iter().any(|row| row.id == kept.id))
            })
        }));
    let height = p.list_h.get_untracked();
    height > 0.0
        && p.scrolled.get_untracked() + height + NEAR_END >= shown as f32 * ROW_H
}

/// Asks for the next page when the list is near its end: as it is
/// scrolled, as it is laid out and once each page has come, for a list that
/// ends on screen changes nothing a scroll could (`reachMore`, :603-611).
fn reach_more(state: AppState) {
    if state.panel.get_untracked() == Panel::Payments && near_the_end(state) {
        load_more(state);
    }
}

/// Whether the rows the list shows are of the book as it is: the search or
/// refresh that listed them was asked for after the book's last write
/// (`kit::rows::current`). Tracked.
pub fn rows_are_current(state: AppState) -> bool {
    current(state, state.payments.listed_at.get())
}

/// Ticks payment `id` as the list shows it, or unticks it; not while a
/// write is in flight (`toggle`, :401-409), the register's own or another
/// tab's ([`Payments::elsewhere`]), nor while the list shows rows asked for
/// before the book's last write ([`rows_are_current`]).
pub fn toggle(state: AppState, id: i64) {
    let p = state.payments;
    if p.saving.get_untracked() || untrack(|| p.elsewhere() || !rows_are_current(state)) {
        return;
    }
    let Some(row) = listed(state, id) else {
        return;
    };
    let next = p.ticked.with_untracked(|ticks| toggled(ticks, &row));
    p.ticked.set(next);
}

/// Payment `id` as the list shows it, the kept one included.
fn listed(state: AppState, id: i64) -> Option<Txn> {
    let p = state.payments;
    p.rows
        .with_untracked(|rows| rows.iter().find(|row| row.id == id).cloned())
        .or_else(|| {
            p.kept.with_untracked(|kept| {
                kept.as_ref()
                    .filter(|kept| kept.id == id)
                    .map(|kept| kept.row.clone())
            })
        })
}

/// "Link N": the ticked payments, by date and then by id, each linked to
/// the next, a link at a time (`linkPicked`, :411-444). A link the book has
/// already counts as made. Once the last is answered the ticks go, the
/// status line says how many could not be made, if any were not, and the
/// list is asked for again, once. Not while a look at the book is checking
/// the ticks, nor while another tab's write is in flight
/// ([`Payments::held`]); one sent while a link is stops the links after
/// it ([`stopped_linking`]).
pub fn link(state: AppState) {
    let p = state.payments;
    if untrack(|| p.held()) {
        return;
    }
    let pairs = p.ticked.with_untracked(|ticks| links(ticks));
    if pairs.is_empty() {
        return;
    }
    batch(|| {
        p.saving.set(true);
        p.linking.set(true);
        p.said.set(None);
    });
    link_next(state, Rc::new(pairs), 0, 0);
}

/// Sends link `at` of `pairs`, `failed` of those before it refused.
fn link_next(state: AppState, pairs: Rc<Vec<(i64, i64)>>, at: usize, failed: usize) {
    let p = state.payments;
    let (from, to) = pairs[at];
    state.write(
        LINK_METHOD,
        json!({ "from_txn": from, "to_txn": to }),
        move |answer| {
            let failed = match answer {
                Ok(_) => {
                    p.own.update(|own| *own += 1);
                    failed
                }
                Err(Failed::Refused { code, .. }) if code == "already_linked" => failed,
                Err(Failed::Refused { .. }) => failed + 1,
                Err(stopped) => {
                    batch(|| {
                        p.saving.set(false);
                        p.linking.set(false);
                        p.said.set(Some(Said::error(Write::Change.failed(&stopped))));
                    });
                    return;
                }
            };
            if at + 1 < pairs.len() {
                // A write another tab sent while this link was in flight is
                // done before the next would be, and the payments ticked
                // may be others by then: the links stop here, every tick
                // kept, for Link to be pressed again, a link made already
                // counting as made. This link is no longer in flight.
                if untrack(|| state.core.writing_besides(false)) {
                    let words = stopped_linking(at + 1, pairs.len());
                    links_over(state, Some(Said::error(words)), false);
                    return;
                }
                link_next(state, pairs, at + 1, failed);
                return;
            }
            let words = (failed > 0).then(|| Said::error(could_not(failed)));
            links_over(state, words, true);
        },
    );
}

/// "Link N" is over, at its last link or stopped before the next: the
/// status line says `said`, the ticks go when `untick` says so, and the
/// list is asked for again. Asked here, not for the revision the links
/// moved on: when none was made the book is the same, and the list is
/// asked for all the same, as it was in the QML (:440). While the tab is
/// hidden the register follows the book as it shows again, which looks at
/// the pane if another tab wrote meanwhile.
fn links_over(state: AppState, said: Option<Said>, untick: bool) {
    let p = state.payments;
    let shown = state.panel.get_untracked() == Panel::Payments;
    let elsewhere = batch(|| {
        p.saving.set(false);
        if untick {
            p.ticked.set(Vec::new());
        }
        p.said.set(said);
        p.linking.set(false);
        shown && caught_up(state)
    });
    if shown {
        refresh(state);
        if elsewhere {
            look(state);
        }
    }
}

/// Opens `pane` beside the list, in place of the other: not while a write
/// is in flight, as `edit` refused then (:257-259), where `follow` did not
/// (:446-453), the register's own or another tab's
/// ([`Payments::elsewhere`]), nor while the list shows rows asked for
/// before the book's last write ([`rows_are_current`]). Neither opens on a
/// payment the list does not show: the editor is filled from the
/// payment's row as the list shows it (`editor::load`), and the thread
/// keeps the row as it was (`thread::Thread::was`), which a look at the
/// book compares ([`look`]). A pane open already stays as it is.
pub fn open_pane(state: AppState, pane: Pane) {
    let p = state.payments;
    if p.saving.get_untracked()
        || untrack(|| p.elsewhere() || !rows_are_current(state))
        || p.pane.get_untracked() == Some(pane)
    {
        return;
    }
    let Some(row) = listed(state, pane.id()) else {
        return;
    };
    match pane {
        Pane::Edit(_) => editor::load(state, row),
        Pane::Thread(_) => p.thread.was.set(Some(Known::of(&row))),
    }
    if within(p.inputs.pane) {
        state.keys.focus();
    }
    p.pane.set(Some(pane));
}

/// Closes the pane, giving the keys back to the window if it had them: not
/// while a write is in flight, as `closeEditor` refused then (:287-293),
/// where the thread's close did not (:990).
pub fn close_pane(state: AppState) {
    let p = state.payments;
    if p.saving.get_untracked() || p.pane.with_untracked(Option::is_none) {
        return;
    }
    if within(p.inputs.pane) {
        state.keys.focus();
    }
    p.pane.set(None);
}

/// For the editor, as it sends `txn.update` for payment `id`: where the
/// list shows it, and its row, to keep it there if the save takes it out of
/// the search (:391). Give it to [`saved`] once the core has answered.
pub fn keeping(state: AppState, id: i64) -> Option<Kept> {
    let p = state.payments;
    p.rows.with_untracked(|rows| {
        p.kept
            .with_untracked(|kept| model::keeping(&with_kept(rows, kept.as_ref()), id))
    })
}

/// For the editor, once `txn.update` answered `answer`, the payment as it
/// is stored: it is kept where [`keeping`] found it, with what the book
/// has now, while the search no longer finds it, in place of any payment
/// kept before (:384-397). Nothing is kept when the list did not show it,
/// or when the answer does not read. Its tick, if it is ticked, takes the
/// date it has now, so "Link N" puts it in order by that date wherever the
/// list shows it, as the QML found it in the list with the kept row
/// (:417-426), and is known as it is now, so a look at the book does not
/// take it for another payment ([`look`]). The list is asked for again by
/// the write itself.
pub fn saved(state: AppState, keeping: Option<Kept>, answer: &Value) {
    let p = state.payments;
    let stored = reply::stored(answer).ok();
    let kept = match (keeping, &stored) {
        (Some(kept), Some(stored)) if stored.id == kept.id => Some(as_stored(kept, stored)),
        _ => None,
    };
    batch(|| {
        if let Some(stored) = &stored
            && p.ticked.with_untracked(|ticks| ticks.iter().any(|tick| tick.id == stored.id))
        {
            p.ticked.update(|ticks| *ticks = resaved(ticks, stored));
        }
        p.kept.set(kept);
    });
}

/// For the editor, once payment `id` is deleted: it is no longer kept,
/// ticked or open in a pane, and its card goes, for its id may be another
/// payment's next (:298-314).
pub fn deleted(state: AppState, id: i64) {
    let p = state.payments;
    batch(|| {
        if p.kept.with_untracked(|kept| kept.as_ref().is_some_and(|kept| kept.id == id)) {
            p.kept.set(None);
        }
        if p.ticked.with_untracked(|ticks| ticks.iter().any(|tick| tick.id == id)) {
            p.ticked.update(|ticks| ticks.retain(|tick| tick.id != id));
        }
        if p.pane.with_untracked(|pane| pane.is_some_and(|pane| pane.id() == id)) {
            if within(p.inputs.pane) {
                state.keys.focus();
            }
            p.pane.set(None);
        }
        p.contexts.update(|contexts| {
            contexts.remove(&id);
        });
        p.asked.update(|asked| {
            asked.remove(&id);
        });
    });
}

/// The head (:528-581): PAYMENTS, the search, the account filter and the
/// way back to every account, how many are listed of how many match,
/// "+1 edited" in `warnAmber` while a kept payment makes the list one
/// longer, and "Link N".
fn head(state: AppState, shown: Memo<Vec<Line>>) -> Div {
    let p = state.payments;
    let accounts = state.open_accounts();
    let ticked = move || p.ticked.with(Vec::len);
    let label = move || {
        if p.saving.get() {
            SAVING.to_owned()
        } else if ticked() < 2 {
            TICK_HINT.to_owned()
        } else {
            link_label(ticked())
        }
    };
    let link_button = buttons::filled_while(
        state.keys,
        move || ticked() >= 2,
        label,
        move || ticked() < 2 || p.held(),
        move || link(state),
    );
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(section_label(Panel::Payments.title()).flex_none())
        .child(search_field(p.search, SEARCH_HINT, p.inputs.search))
        .child(
            div().flex_none().w(ACCOUNT_W).child(
                account_picker(
                    offered(accounts, false),
                    p.account,
                    p.inputs.account,
                    TextFieldStyle::new().label(ACCOUNT_LABEL),
                )
                .w_full(),
            ),
        )
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || p.account.with(Option::is_some)))
                .child(
                    buttons::icon(state.keys, icons::CLOSE, ALL_ACCOUNTS, || false)
                        .on_click(move |_| p.account.set(None)),
                ),
        )
        .child(
            mono_text(
                move || counted(p.rows.with(Vec::len), p.total.get()),
                FONT_SIZE - 3.0,
                TEXT_FAINT,
            )
            .flex_none(),
        )
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || {
                    shown.with(Vec::len) > p.rows.with(Vec::len)
                }))
                .child(mono_text(EDITED, FONT_SIZE - 3.0, WARN_AMBER)),
        )
        .child(link_button)
}

/// The box of the list and of the pane beside it (:588-600, :748-763):
/// `ground`, with a line of `line` round it and corners of 5.
fn boxed() -> Div {
    div()
        .bg(color(GROUND))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(BOX_RADIUS)
}

/// The list's box (:588-746), the rows 4 in from its edge, as wide as the
/// panel, or 56 in a hundred of it while a pane is open beside it. The rows
/// are 34 high, and only those that show are built.
fn list_box(state: AppState, shown: Memo<Vec<Line>>) -> Div {
    let p = state.payments;
    boxed()
        .flex_grow(LIST_SHARE)
        .flex_shrink(1.0_f32)
        .flex_basis(0.0_f32)
        .min_w(0.0_f32)
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .p(LIST_INSIDE - 1.0)
        .child(
            rows_list(
                move || shown.with(Vec::len),
                ROW_H,
                move |i| row(state, shown, i),
            )
            .node_ref(p.inputs.list)
            .on_scrolled(move |at| {
                p.scrolled.set_if_changed(at.y);
                p.hovered.set_if_changed(None);
                reach_more(state);
            })
            .on_resized(move |_, height| {
                p.list_h.set_if_changed(height);
                reach_more(state);
            }),
        )
}

/// The `i`th row (:612-744): its tick, its date, its words over its route,
/// what left, ✎ and ⛓. A ticked row is a chosen row; the row open in a
/// pane has a `red` edge, and a kept one a `warnAmber` edge and says why it
/// is there. `surface` under the pointer. The tick, ✎ and ⛓ are off, and a
/// click on the row ticks nothing, while a write is in flight or the rows
/// are stale ([`rows_are_current`]).
fn row(state: AppState, shown: Memo<Vec<Line>>, i: usize) -> Div {
    let p = state.payments;
    let line = memo(move || shown.with(|lines| lines.get(i).cloned()));
    let id = move || line.with(|line| line.as_ref().map(|line| line.id));
    let of = move |f: fn(&Line) -> String| {
        move || line.with(|line| line.as_ref().map(f).unwrap_or_default())
    };
    let ticked =
        move || id().is_some_and(|id| p.ticked.with(|ticks| ticks.iter().any(|t| t.id == id)));
    let open_on = move || {
        id().is_some_and(|id| p.pane.with(|pane| pane.is_some_and(|pane| pane.id() == id)))
    };
    let kept = move || line.with(|line| line.as_ref().is_some_and(|line| line.kept));
    let pointed_at = move || {
        id().is_some_and(|id| p.hovered.with(|hover| hover.is_some_and(|hover| hover.id == id)))
    };
    let editing = move || id().is_some_and(|id| p.pane.get() == Some(Pane::Edit(id)));
    let links = move || line.with(|line| line.as_ref().map_or(0, |line| line.links));
    let flip = move || {
        if let Some(id) = untrack(id) {
            toggle(state, id);
        }
    };
    // Off while a write is in flight, the register's own or another tab's,
    // and while the rows are of the book as it was before its last write.
    let busy = move || p.saving.get() || p.elsewhere() || !rows_are_current(state);
    let edit = buttons::icon_toggle(
        state.keys,
        icons::CREATE,
        EDIT,
        Binding::new(editing, move |on: bool| {
            if let Some(id) = untrack(id) {
                if on {
                    open_pane(state, Pane::Edit(id));
                } else {
                    close_pane(state);
                }
            }
        }),
        busy,
    );
    let thread = buttons::icon(state.keys, icons::INSERT_LINK, THREAD, busy)
        .child(
            div()
                .flex_none()
                .pl(COUNT_GAP)
                .dyn_style(shown_while(move || links() > 0))
                .child(mono_text(move || links().to_string(), FONT_SIZE - 3.0, PURPLE)),
        )
        .dyn_style(move |s| {
            if links() > 0 && !busy() {
                s.text_color(color(PURPLE))
            } else {
                s
            }
        })
        .on_click(move |_| {
            if let Some(id) = untrack(id) {
                open_pane(state, Pane::Thread(id));
            }
        });
    let words = div()
        .flex_1()
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .child(
            div().flex_none().flex().flex_row().child(
                ui_text(of(|line| line.description.clone()), FONT_SIZE - 2.0, TEXT)
                    .min_w(0.0_f32)
                    .text_ellipsis(),
            ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .gap(NOTE_GAP)
                .child(
                    ui_text(of(|line| line.route.clone()), FONT_SIZE - 4.0, TEXT_FAINT)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                )
                .child(
                    div()
                        .flex_none()
                        .w(NOTE_W)
                        .flex()
                        .flex_row()
                        .dyn_style(shown_while(kept))
                        .child(
                            ui_text(KEPT_NOTE, FONT_SIZE - 4.0, WARN_AMBER)
                                .min_w(0.0_f32)
                                .text_ellipsis(),
                        ),
                ),
        );
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .px(ROW_SIDE - CHOSEN_EDGE)
        .rounded(ROW_RADIUS)
        .border(CHOSEN_EDGE)
        .border_color(Color::TRANSPARENT)
        .whitespace_nowrap()
        .dyn_style(move |s| {
            let s = if ticked() {
                chosen_row(s)
            } else if pointed_at() {
                s.bg(color(SURFACE))
            } else {
                s
            };
            if open_on() {
                s.border_color(color(RED))
            } else if kept() {
                s.border_color(color(WARN_AMBER))
            } else {
                s
            }
        })
        .dyn_style(move |s| {
            if busy() {
                s
            } else {
                s.cursor(CursorIcon::Pointer)
            }
        })
        .on_click(move |_| flip())
        .on_pointer_move(move |e| hover(state, id, e.rect))
        .on_hover(move |over| {
            if !over {
                unhover(state, id);
            }
        })
        .child(buttons::row_tick(state.keys, ticked, flip, busy))
        .child(
            div()
                .flex_none()
                .w(column_w(FONT_SIZE - 3.0))
                .flex()
                .flex_row()
                .justify_end()
                .child(mono_text(of(|line| line.date.clone()), FONT_SIZE - 3.0, TEXT_FAINT)),
        )
        .child(words)
        .child(
            div()
                .flex_none()
                .w(AMOUNT_W)
                .flex()
                .flex_row()
                .justify_end()
                .child(mono_text(of(|line| line.amount.clone()), FONT_SIZE - 2.0, TEXT)),
        )
        .child(its_own(edit))
        .child(
            its_own(thread)
                .w(THREAD_W)
                .justify_start(),
        )
}

/// The pointer is over the row of `id`, whose box is `rect`, in the
/// window's pixels: its card hangs from the row's left end at its foot
/// (`CARD_HANG`), and is asked for if it has not been.
fn hover(state: AppState, id: impl Fn() -> Option<i64>, rect: RectI) {
    let p = state.payments;
    let (Some(id), Some(panel)) = (untrack(id), p.inputs.panel.rect()) else {
        return;
    };
    let scale = untrack(window_scale).as_f64();
    let at = (
        f64::from(rect.x - panel.x) / scale,
        f64::from(rect.y + rect.height - panel.y) / scale,
    );
    p.hovered.set_if_changed(Some(Hover { id, at }));
    ask_context(state, id);
}

/// The pointer left the row of `id` (`unhoverPayment`, :495-498).
fn unhover(state: AppState, id: impl Fn() -> Option<i64>) {
    let p = state.payments;
    let id = untrack(id);
    if id.is_some() && p.hovered.with_untracked(|hover| hover.map(|hover| hover.id)) == id {
        p.hovered.set(None);
    }
}

/// Asks what payment `id` did to each account, once until the book is
/// next written to (`hoverPayment`, :482-494). An answer asked before the
/// book was last written to is dropped. One that is refused, or does not
/// read, is not asked for again until then, as the pointer moves over the
/// row, where the QML asked again each time the pointer entered it
/// (:635-638).
pub fn ask_context(state: AppState, id: i64) {
    let p = state.payments;
    if p.asked.with_untracked(|asked| asked.contains(&id)) {
        return;
    }
    p.asked.update(|asked| {
        asked.insert(id);
    });
    let revision = state.core.revision.get_untracked();
    state.request(reply::CONTEXT, json!({ "id": id }), move |answer| {
        if state.core.revision.get_untracked() != revision {
            return;
        }
        if let Some(context) = answer.ok().and_then(|answer| reply::context(&answer).ok()) {
            p.contexts.update(|contexts| {
                contexts.insert(id, context);
            });
        }
    });
}

/// The card under the row the pointer is over (:1180-1240): BEFORE →
/// AFTER, then each account the payment touched, its balance before and
/// after in monospace, `red` for an asset it took below zero, and what it
/// moved there, `redDim` out and `okGreen` in. `surfaceRaised` with a line
/// of `line` round it, inside the panel, under the row or over it where
/// there is no room. It lets the pointer through.
fn card(state: AppState, scales: Memo<Scales>) -> Div {
    let p = state.payments;
    let lines = memo(move || {
        let Some(id) = p.hovered.with(|hover| hover.map(|hover| hover.id)) else {
            return Vec::new();
        };
        p.contexts
            .with(|contexts| {
                contexts
                    .get(&id)
                    .map(|context| scales.with(|scales| card_lines(context, scales)))
            })
            .unwrap_or_default()
    });
    tip::card(
        move || {
            p.hovered
                .with(|hover| hover.map(|hover| hover.at))
                .filter(|_| lines.with(|lines| !lines.is_empty()))
        },
        CARD_HANG,
        move || p.room.get(),
    )
    .child(ui_text(BEFORE_AFTER, FONT_SIZE - 4.0, TEXT_MUTED))
    .child(dyn_view(move || {
        let lines = lines.get();
        untrack(|| fragment(lines.into_iter().map(card_line)))
    }))
}

/// A line of the card (:1209-1237).
fn card_line(line: CardLine) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(TIP_PARTS)
        .whitespace_nowrap()
        .child(
            div()
                .flex_none()
                .w(TIP_ACCOUNT_W)
                .flex()
                .flex_row()
                .child(
                    ui_text(line.account, FONT_SIZE - 3.0, TEXT)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                ),
        )
        .child(
            mono_text(
                line.span,
                FONT_SIZE - 3.0,
                if line.below_zero { RED } else { TEXT },
            )
            .flex_none(),
        )
        .child(
            mono_text(
                line.moved,
                FONT_SIZE - 4.0,
                if line.out { RED_DIM } else { OK_GREEN },
            )
            .flex_none(),
        )
}
