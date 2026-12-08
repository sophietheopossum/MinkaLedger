//! A chain's stops: the accounts money passes through on its way from FROM
//! to TO, each a row of its own between them, for the payment form and for
//! the form for a new recurring payment (modules/EntryForm.qml:394-444,
//! modules/SeriesForm.qml:450-484). One editor for both: a stop says where
//! the money passes through, "via", over the accounts money can sit in, and
//! how much leaves it, blank for the same as the leg above, and has a
//! "remove". A payment's stop also says when that leg leaves, blank for the
//! same day as the leg above; a recurring payment's has no date, for every
//! leg of it lands on the rule's date (SeriesForm.qml:16-19, :501-502).
//!
//! What the stops hold is the form's, a list of [`Stop`]s: a stop's row
//! writes what is typed in it into its stop, and the form adds and removes
//! whole stops ([`push`]), and never changes one a row shows. A stop's row
//! lasts while the stop does: one taken out takes its row, and the others
//! keep theirs, with what is typed in them and the keys.

use super::buttons;
use super::date::date_field_hinting;
use super::money::{Amount, labelled, labelled_money_field};
use super::pickers::{account_picker_telling, offered};
use super::rows::{FIELD_GAP, beside, cell, row};
use crate::model::reply::Balance;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;
use chrono::NaiveDate;
use std::rc::Rc;

/// What a stop's date and amount hint at while empty: the leg above's
/// (EntryForm.qml:420, :428; SeriesForm.qml:470).
pub const SAME_DAY: &str = "same day";
pub const SAME_AMOUNT: &str = "same amount";

/// A stop the money passes through, as typed: the account, chosen or not,
/// and the date and the amount of the leg that leaves it, each blank for
/// the same as the leg above (`stops`, EntryForm.qml:40-48,
/// SeriesForm.qml:43-47). A recurring payment's stop has no date: its
/// `date` stays blank.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stop {
    /// Tells the stop's row from the others while stops come and go.
    pub key: u64,
    pub account: Option<i64>,
    pub date: String,
    pub amount: String,
    /// Its "via" holds a search no row was taken for, and so the stop's
    /// account counts as not chosen, as FROM's and TO's do then (Sophie's
    /// pick, 7/12/2026).
    pub untaken: bool,
}

/// A stop more, after the others, with what is typed in it (`addStop`,
/// EntryForm.qml:102-106, SeriesForm.qml:86-89): blank, from "+ stop".
/// `next_key` is the key it is given, and is moved on.
pub fn push(
    stops: Signal<Vec<Stop>>,
    next_key: Signal<u64>,
    account: Option<i64>,
    date: &str,
    amount: &str,
) {
    let key = next_key.get_untracked();
    next_key.set(key + 1);
    stops.update(|stops| {
        stops.push(Stop {
            key,
            account,
            date: date.to_owned(),
            amount: amount.to_owned(),
            untaken: false,
        })
    });
}

/// What a stop's row typed, written into the stop: only a change, so what
/// reads the stops runs again only then.
fn edit(stops: Signal<Vec<Stop>>, key: u64, change: impl FnOnce(&mut Stop)) {
    let next = stops.with_untracked(|stops| {
        let mut next = stops.clone();
        if let Some(stop) = next.iter_mut().find(|stop| stop.key == key) {
            change(stop);
        }
        next
    });
    stops.set_if_changed(next);
}

/// What the editor is given.
#[derive(Clone)]
pub struct Editor {
    /// The form's stops.
    pub stops: Signal<Vec<Stop>>,
    /// The open accounts: "via" offers those money can sit in, assets and
    /// liabilities (`passThroughAccounts`, EntryForm.qml:91-93).
    pub accounts: Memo<Vec<Balance>>,
    /// What the amount of the stop at a place among the stops is read as,
    /// by the form's rule: its field is in its error colours, and says why
    /// under it, while that is refused. Tracked.
    pub read: Rc<dyn Fn(usize) -> Amount>,
    /// The currency the stops send in, FROM's, while it is chosen: "then
    /// sends (GBP)". Tracked.
    pub currency: Rc<dyn Fn() -> Option<String>>,
    /// For a payment, the window's today, which the date field's calendar
    /// marks; none for a recurring payment, whose stops have no date.
    pub dated: Option<Signal<NaiveDate>>,
    /// Takes the stop of that key out: "remove".
    pub remove: Rc<dyn Fn(u64)>,
    /// While it says so, "remove" is off: each form keeps its stops while
    /// it writes. Tracked.
    pub off: Rc<dyn Fn() -> bool>,
    /// The window's box (`AppState::keys`).
    pub keys: NodeRef,
}

/// A row to each stop, in their order, `FIELD_GAP` apart; nothing, taking
/// no room, while there is none.
pub fn editor(e: Editor) -> Div {
    let stops = e.stops;
    let keys = move || stops.with(|stops| stops.iter().map(|stop| stop.key).collect::<Vec<u64>>());
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(FIELD_GAP)
        .dyn_style(move |s| {
            if stops.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(for_each(keys, |key| *key, move |key| stop_row(&e, key)))
}

/// A stop's row: where the money passes through, for a payment when the
/// leg leaving it goes, and how much leaves it, each blank for the same as
/// the leg above; and "remove" (EntryForm.qml:400-443, SeriesForm.qml:453-483).
/// Its fields hold what is typed, which they write into the stop. A
/// payment's shares the row as the QML's did, 40, 22 and 22 of a hundred,
/// and a recurring payment's 55 and 30 (SeriesForm.qml:461, :468).
fn stop_row(e: &Editor, key: u64) -> Div {
    let stops = e.stops;
    let stop = stops
        .with_untracked(|stops| stops.iter().find(|stop| stop.key == key).cloned())
        .unwrap_or_default();
    let (account, date, amount) = (signal(stop.account), signal(stop.date), signal(stop.amount));
    let untaken = signal(stop.untaken);
    effect(move || {
        let chosen = account.get();
        untrack(|| edit(stops, key, |stop| stop.account = chosen));
    });
    effect(move || {
        let searching = untaken.get();
        untrack(|| edit(stops, key, |stop| stop.untaken = searching));
    });
    if e.dated.is_some() {
        effect(move || {
            let typed = date.get();
            untrack(|| edit(stops, key, |stop| stop.date = typed));
        });
    }
    effect(move || {
        let typed = amount.get();
        untrack(|| edit(stops, key, |stop| stop.amount = typed));
    });
    let read_at = e.read.clone();
    let read = memo(move || {
        let at = stops.with(|stops| stops.iter().position(|stop| stop.key == key));
        at.map_or(Amount::Blank, |at| read_at(at))
    });
    let currency = e.currency.clone();
    let sends = labelled_money_field(
        amount,
        read,
        move || labelled("then sends", currency().as_deref()),
        |label| TextFieldStyle::new().label(label).placeholder(SAME_AMOUNT),
    )
    .w_full();
    let via = account_picker_telling(
        offered(e.accounts, true),
        account,
        untaken,
        node_ref(),
        TextFieldStyle::new().label("via"),
    )
    .w_full();
    let when = e.dated.map(|today| {
        date_field_hinting(date, today, SAME_DAY, || {
            TextFieldStyle::new().label("then on (d/M/yyyy)")
        })
        .w_full()
    });
    let (remove, off) = (e.remove.clone(), e.off.clone());
    // In the middle of the fields beside it (EntryForm.qml:439).
    let removing =
        beside(buttons::outlined(e.keys, "remove", move || off()).on_click(move |_| remove(key)));
    match when {
        Some(when) => row()
            .child(cell(40.0, via))
            .child(cell(22.0, when))
            .child(cell(22.0, sends))
            .child(removing)
            // What the QML's row left at its end (EntryForm.qml:411, :418,
            // :426).
            .child(div().flex_grow(16.0_f32).flex_basis(0.0_f32)),
        None => row()
            .child(cell(55.0, via))
            .child(cell(30.0, sends))
            .child(removing)
            // What the QML's row left (SeriesForm.qml:461, :468).
            .child(div().flex_grow(15.0_f32).flex_basis(0.0_f32)),
    }
}
