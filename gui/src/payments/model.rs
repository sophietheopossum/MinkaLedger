//! What the payments register makes of the core's answers
//! (modules/PaymentsPanel.qml): what a page of `txn.browse` is asked with,
//! a payment's row in its words, the list with a payment kept that an edit
//! took out of the search, the order "Link N" links the ticked payments
//! in, what a look at the book finds gone of what is open and ticked, and
//! the card under the pointer's lines and where it goes. Nothing here
//! draws or asks the core.
//!
//! An amount is written at its currency's scale (`Scales`), and every date
//! as the window shows one, 7/12/2026, where the QML wrote the core's
//! 2026-12-07 (:657, :1090).

use crate::core::Reply;
use crate::kit::tip::Hang;
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{self, Posting, Stored, Touched, Txn, TxnContext};
use chrono::NaiveDate;
use minka_ledger::money::Minor;
use serde_json::{Value, json};
use std::collections::HashMap;

/// How many payments a page is (`pageSize`, :124), and the most the core
/// answers to one request (`requestCap`, :126).
pub const PAGE: usize = 60;
pub const CAP: usize = 500;

/// What the head's search hints at (:538-544), its account filter
/// (:545-550), and what the way back to every account is called, which the
/// QML's filter had none of.
pub const SEARCH_HINT: &str = "description or payee";
pub const ACCOUNT_LABEL: &str = "account";
pub const ALL_ACCOUNTS: &str = "all accounts";
/// Why the list is one longer than its count (:559-566).
pub const EDITED: &str = "+1 edited";
/// "Link N" while fewer than two are ticked (:571).
pub const TICK_HINT: &str = "tick 2+ to link";
/// What a kept row says after its route (:685-694).
pub const KEPT_NOTE: &str = "· edited, not in this search";
/// A row's two buttons, by what assistive technology is told of them: the
/// QML's "✎" (:710) and "⛓" (:729-730).
pub const EDIT: &str = "edit";
pub const THREAD: &str = "thread";
/// The card's head (:1201-1206).
pub const BEFORE_AFTER: &str = "BEFORE → AFTER";
/// What the status line says while a look at the book checks what is open
/// and ticked (`payments::look`), in the panel's faint words: the QML had
/// no such look.
pub const CHECKING: &str = "checking what changed elsewhere…";
/// What closes a pane (:777-781, :987-991).
pub const CLOSE: &str = "close";

/// "Link N", for `n` ticked (:571).
pub fn link_label(n: usize) -> String {
    format!("Link {n}")
}

/// How many are listed of how many match (:553).
pub fn counted(listed: usize, total: i64) -> String {
    format!("{listed} of {total}")
}

/// What the status line says when links were refused (:438).
pub fn could_not(failed: usize) -> String {
    format!("{failed} link(s) could not be made")
}

/// What the status line says when "Link N" stopped after `done` of its
/// `all` links, as a write another tab sent was in flight
/// (`payments::link`): the ticks stay, and a link made already counts as
/// made when Link sends it again. The QML linked on.
pub fn stopped_linking(done: usize, all: usize) -> String {
    format!(
        "linking stopped after {done} of {all} links, as the book was being changed elsewhere: \
         press Link again to finish"
    )
}

/// What a page is asked with (`browseParams`, :134-141): where it starts
/// and how many, what is searched for, with the spaces round it left out,
/// when there is something, and the account, when one is chosen. No dates:
/// the register is every payment, those dated after today at the top.
pub fn browse_params(search: &str, account: Option<i64>, offset: usize, limit: usize) -> Value {
    let mut params = json!({ "offset": offset, "limit": limit });
    let search = search.trim();
    if !search.is_empty() {
        params["search"] = json!(search);
    }
    if let Some(account) = account {
        params["account_id"] = json!(account);
    }
    params
}

/// Of `page`, the payments `listed` does not have, each once, in their
/// order: a payment written between two pages moves every offset by one,
/// and the overlap would list a payment twice (:184-185, :196-197).
pub fn fresh(listed: &[Txn], page: Vec<Txn>) -> Vec<Txn> {
    let mut seen: std::collections::HashSet<i64> = listed.iter().map(|row| row.id).collect();
    page.into_iter().filter(|row| seen.insert(row.id)).collect()
}

/// The legs that say where the money went, the one that left first and
/// the one that arrived last: a conversion's own legs, which only make each
/// currency balance, are left out (`ends`, :466-472).
pub fn ends(txn: &[Posting]) -> Vec<&Posting> {
    let mut legs: Vec<&Posting> = txn.iter().filter(|leg| leg.kind != "conversion").collect();
    legs.sort_by_key(|leg| leg.amount_minor);
    legs
}

/// The side that left, its size and its code: for a conversion what was
/// sent, in the currency it was sent in (`money`, :504-512).
pub fn money(postings: &[Posting], scales: &Scales) -> String {
    match ends(postings).first() {
        Some(left) => scales.format_with(left.amount_minor.saturating_abs(), &left.currency),
        None => String::new(),
    }
}

/// "From → To", and across currencies which two, " (GBP>EUR)" (`route`,
/// :513-521).
pub fn route(postings: &[Posting]) -> String {
    let legs = ends(postings);
    let (Some(from), Some(to)) = (legs.first(), legs.last()) else {
        return String::new();
    };
    if legs.len() < 2 {
        return String::new();
    }
    let line = format!("{} → {}", from.account, to.account);
    if from.currency == to.currency {
        line
    } else {
        format!("{line} ({}>{})", from.currency, to.currency)
    }
}

/// A payment edited out of the search, kept in the place it held (`kept`,
/// :55-69): its id, where it was in the list, and its row, with what the
/// edit stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub id: i64,
    pub at: usize,
    pub row: Txn,
}

/// What the list shows: what the core listed, with the kept payment put
/// back where it was, unless the core listed it (`withKept`, :71-84).
pub fn with_kept(rows: &[Txn], kept: Option<&Kept>) -> Vec<Txn> {
    let mut out = rows.to_vec();
    if let Some(kept) = kept
        && !rows.iter().any(|row| row.id == kept.id)
    {
        out.insert(kept.at.min(out.len()), kept.row.clone());
    }
    out
}

/// Whether `id` is shown only because it is kept (`isKept`, :85-91).
pub fn is_kept(rows: &[Txn], kept: Option<&Kept>, id: i64) -> bool {
    kept.is_some_and(|kept| kept.id == id) && !rows.iter().any(|row| row.id == id)
}

/// Payment `id` where `shown`, the list as it shows, has it, and its row
/// there: what is kept if a save takes it out of the search (`at`, :391).
/// None when the list does not show it.
pub fn keeping(shown: &[Txn], id: i64) -> Option<Kept> {
    let at = shown.iter().position(|row| row.id == id)?;
    Some(Kept {
        id,
        at,
        row: shown[at].clone(),
    })
}

/// `kept` once its payment is saved as `stored`: in its place, with the
/// date, the words and the legs as the book has them now, and its links as
/// they were, which an edit does not change (:389-396).
pub fn as_stored(kept: Kept, stored: &Stored) -> Kept {
    Kept {
        row: Txn {
            occurred_on: stored.occurred_on,
            description: stored.description.clone(),
            postings: stored.postings.clone(),
            ..kept.row
        },
        ..kept
    }
}

/// A payment as she knew it when she ticked it, or opened the editor or
/// the thread on it: what tells it from another payment given its id since.
/// The book gives a deleted payment's id to the next one recorded when it
/// was the newest (`txn.id` is an INTEGER PRIMARY KEY with no
/// AUTOINCREMENT, migrations/0001_init.sql:306-307). Its date, its words,
/// its payee and its legs but a conversion's own, as (account, currency,
/// amount), in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub on: NaiveDate,
    pub description: String,
    pub payee: Option<String>,
    pub legs: Vec<(i64, String, Minor)>,
}

impl Known {
    /// Payment `txn` as the list has it.
    pub fn of(txn: &Txn) -> Known {
        known(
            txn.occurred_on,
            &txn.description,
            txn.payee.as_deref(),
            &txn.postings,
        )
    }

    /// The payment as the book stores it, as `txn.get` and `txn.update`
    /// answer.
    pub fn stored(stored: &Stored) -> Known {
        known(
            stored.occurred_on,
            &stored.description,
            stored.payee.as_deref(),
            &stored.postings,
        )
    }
}

fn known(on: NaiveDate, description: &str, payee: Option<&str>, postings: &[Posting]) -> Known {
    let mut legs: Vec<(i64, String, Minor)> = postings
        .iter()
        .filter(|leg| leg.kind != "conversion")
        .map(|leg| (leg.account_id, leg.currency.clone(), leg.amount_minor))
        .collect();
    legs.sort();
    Known {
        on,
        description: description.to_owned(),
        payee: payee.map(str::to_owned),
        legs,
    }
}

/// A ticked payment, with its date, by which "Link N" puts it in order
/// wherever the list is, and the payment as she ticked it, or as this
/// tab's editor last saved it, which a look at the book compares
/// ([`lost`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    pub id: i64,
    pub on: NaiveDate,
    pub was: Known,
}

/// `ticks` with payment `txn` ticked, or no longer ticked (`toggle`,
/// :401-409).
pub fn toggled(ticks: &[Tick], txn: &Txn) -> Vec<Tick> {
    if ticks.iter().any(|tick| tick.id == txn.id) {
        ticks.iter().filter(|tick| tick.id != txn.id).cloned().collect()
    } else {
        let mut next = ticks.to_vec();
        next.push(Tick {
            id: txn.id,
            on: txn.occurred_on,
            was: Known::of(txn),
        });
        next
    }
}

/// `ticks` with the date of each payment `rows` has as `rows` has it: an
/// edit may have moved it. What a look at the book compares is left as it
/// was ticked.
pub fn redated(ticks: &[Tick], rows: &[Txn]) -> Vec<Tick> {
    ticks
        .iter()
        .map(|tick| match rows.iter().find(|row| row.id == tick.id) {
            Some(row) => Tick {
                on: row.occurred_on,
                ..tick.clone()
            },
            None => tick.clone(),
        })
        .collect()
}

/// `ticks` with payment `stored` as this tab's editor saved it: dated as it
/// is now, and so known.
pub fn resaved(ticks: &[Tick], stored: &Stored) -> Vec<Tick> {
    ticks
        .iter()
        .map(|tick| {
            if tick.id == stored.id {
                Tick {
                    id: stored.id,
                    on: stored.occurred_on,
                    was: Known::stored(stored),
                }
            } else {
                tick.clone()
            }
        })
        .collect()
}

/// Whether payment `known`, as she knew it, is what the book has now:
/// what `txn.get` answered for it, `answer`, reads, and is the same
/// payment. Not found, any other refusal, an answer that does not read and
/// the core stopping all say it is not: what could not be checked is not
/// acted on.
pub fn still(known: &Known, answer: &Reply) -> bool {
    answer
        .as_ref()
        .ok()
        .and_then(|answer| reply::got(answer).ok())
        .is_some_and(|stored| Known::stored(&stored) == *known)
}

/// What a look at the book finds gone of what the register holds: whether
/// the pane closes, and the payments no longer ticked, in their order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lost {
    pub pane: bool,
    pub ticks: Vec<i64>,
}

/// What is gone, by `answers`, what `txn.get` answered for each payment
/// asked: of the pane open on payment `pane`, as she knew it, and of the
/// payments `ticks`. Only what was asked is judged: a payment ticked since,
/// or a pane opened since on a payment not asked, is left as it is. A pane
/// whose payment she is not known to have seen is gone.
pub fn lost(
    pane: Option<(i64, Option<&Known>)>,
    ticks: &[Tick],
    answers: &HashMap<i64, Reply>,
) -> Lost {
    let gone = |id: i64, known: Option<&Known>| {
        answers
            .get(&id)
            .is_some_and(|answer| !known.is_some_and(|known| still(known, answer)))
    };
    Lost {
        pane: pane.is_some_and(|(id, known)| gone(id, known)),
        ticks: ticks
            .iter()
            .filter(|tick| gone(tick.id, Some(&tick.was)))
            .map(|tick| tick.id)
            .collect(),
    }
}

/// What the status line says of what a look at the book let go: the pane
/// `closed` on the payment described as it was, and how many payments are
/// no longer ticked. Nothing when nothing went.
pub fn lost_words(closed: Option<(Pane, &str)>, unticked: usize) -> Option<String> {
    let pane = closed.map(|(pane, description)| {
        let (id, what) = match pane {
            Pane::Edit(id) => (id, "the editor is closed"),
            Pane::Thread(id) => (id, "its thread is closed"),
        };
        format!("{description} (#{id}) was changed or deleted elsewhere: {what}")
    });
    let ticks = match unticked {
        0 => None,
        1 => Some(
            "1 ticked payment was changed or deleted elsewhere and is no longer ticked".to_owned(),
        ),
        n => Some(format!(
            "{n} ticked payments were changed or deleted elsewhere and are no longer ticked"
        )),
    };
    match (pane, ticks) {
        (Some(pane), Some(ticks)) => Some(format!("{pane}; {ticks}")),
        (pane, ticks) => pane.or(ticks),
    }
}

/// The ticked payments in the order the money moved, by date and then by
/// id, not in the order they were ticked (:411-426). The QML found a date
/// only for a payment the list showed, and put the others by id; here a
/// payment keeps the date it was ticked with.
pub fn link_order(ticks: &[Tick]) -> Vec<i64> {
    let mut ordered = ticks.to_vec();
    ordered.sort_by_key(|tick| (tick.on, tick.id));
    ordered.into_iter().map(|tick| tick.id).collect()
}

/// The links "Link N" makes: each payment to the next, in [`link_order`].
pub fn links(ticks: &[Tick]) -> Vec<(i64, i64)> {
    link_order(ticks)
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .collect()
}

/// A row of the list, in its words (:612-744).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: i64,
    pub date: String,
    pub description: String,
    pub route: String,
    pub amount: String,
    pub links: i64,
    /// Shown only because it is kept.
    pub kept: bool,
}

/// The rows the list shows, from what the core listed and what is kept.
pub fn lines(rows: &[Txn], kept: Option<&Kept>, scales: &Scales) -> Vec<Line> {
    with_kept(rows, kept)
        .into_iter()
        .map(|txn| Line {
            id: txn.id,
            date: dmy(txn.occurred_on),
            route: route(&txn.postings),
            amount: money(&txn.postings, scales),
            links: txn.links,
            kept: is_kept(rows, kept, txn.id),
            description: txn.description,
        })
        .collect()
}

/// The pane beside the list, and the payment it is on: one at a time
/// (`editing`, `following`, `sideOpen`, :41-42, :52-53).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// The editor (:748-956).
    Edit(i64),
    /// The thread the payment is in (:958-1166).
    Thread(i64),
}

impl Pane {
    pub fn id(self) -> i64 {
        match self {
            Pane::Edit(id) | Pane::Thread(id) => id,
        }
    }
}

/// A line of the card under the pointer: an account the payment touched
/// (:1208-1238).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardLine {
    pub account: String,
    /// "before → after CUR".
    pub span: String,
    /// Whether that is `red`: an asset the payment took below zero, and
    /// nothing else (:1225-1226).
    pub below_zero: bool,
    /// What the payment moved on it, signed, with "+" when it is not below
    /// zero (:1231-1232).
    pub moved: String,
    /// Whether that is below zero: `redDim`, else `okGreen` (:1233).
    pub out: bool,
}

/// The card's lines for what `txn.context` answered (:1208-1238).
pub fn card_lines(context: &TxnContext, scales: &Scales) -> Vec<CardLine> {
    context
        .legs
        .iter()
        .map(|leg: &Touched| {
            let cur = &leg.currency;
            CardLine {
                account: leg.account.clone(),
                span: format!(
                    "{} → {} {cur}",
                    scales.format(leg.before_minor, cur),
                    scales.format(leg.after_minor, cur)
                ),
                below_zero: leg.after_minor < 0 && leg.kind == "asset",
                moved: format!(
                    "{}{}",
                    if leg.amount_minor < 0 { "" } else { "+" },
                    scales.format(leg.amount_minor, cur)
                ),
                out: leg.amount_minor < 0,
            }
        })
        .collect()
}

/// How the card hangs from its row's left end at its foot (`kit::tip`,
/// :636, :1186-1187): 28 right of it and 2 under it; when it would come
/// within 4 of the panel's foot, over the row, up by the row and 2 either
/// side of it.
pub const CARD_HANG: Hang = Hang {
    right: 28.0,
    down: 2.0,
    up: 38.0,
};
