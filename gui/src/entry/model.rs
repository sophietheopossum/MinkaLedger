//! What the payment form makes of what is typed in it
//! (modules/EntryForm.qml:38-324): which accounts the money visits, whether
//! Record may be pressed, the one hint the form gives of what stops it,
//! the lines that say what Record will do, and the request it sends.
//! Nothing here draws or asks the core.
//!
//! Every amount is read at the scale of the account it leaves or reaches,
//! and read again whenever that account's currency changes: the headline
//! amount and a stop's at FROM's (EntryForm.qml:198-201, :130-131), what
//! arrives across two currencies at TO's (:223-224). The QML read a stop's
//! amount again when FROM changed (:143-150), but neither the headline
//! amount nor what arrives, so "100" typed against pounds and then sent
//! from a yen account went to the book as 10000 yen. Here [`check`] reads
//! them all from what is typed each time, so no amount is kept at the scale
//! of an account no longer chosen. Nor is one sent at a scale nobody told:
//! Record stays off while currency.list has not said the scale of FROM's
//! or TO's currency (`Scales::known`), where the QML read an amount at 2
//! places until it had (services/Money.qml:44-47), so "1000" typed for yen
//! in that moment went to the book as 100000.
//!
//! An account is chosen only while it is among the open accounts: one that
//! has been closed or deleted since it was chosen is not, and the form
//! waits for another. The QML kept its id and would have sent it. Nor is
//! one while its picker's field holds what was typed in it and is not its
//! name, a search no row was taken for: what is recorded is what the fields
//! show (Sophie's pick, 7/12/2026). The QML's picker was a button that
//! always showed the account chosen, and searched in a box of its own
//! (modules/AccountPicker.qml:124, :140-149).
//!
//! A description of nothing but spaces is none, and Record stays off for
//! it, saying nothing, as for any part not there yet: the QML recorded it
//! (`descField.text.length > 0`, EntryForm.qml:260), and the snackbar
//! would read "   : recorded".

use crate::kit::date::for_core;
use crate::kit::money::{ARRIVING, Amount, LEG, PAYMENT, amount};
use crate::model::Scales;
use crate::model::reply::Balance;
use minka_ledger::money::Minor;
use serde_json::{Value, json};

/// What the form is headed with (EntryForm.qml:335), and the same once a
/// stop is added.
pub const PAYMENT_TITLE: &str = "RECORD A PAYMENT";
pub const CHAIN_TITLE: &str = "RECORD A CHAIN";

/// The hint beside "+ stop" while there is none (EntryForm.qml:462-464).
pub const CHAIN_HINT: &str = "a chain: add each account the money passes through on the way";

/// The four hints beside the buttons (EntryForm.qml:556-588). The last
/// names the window's way of writing a date, where the QML's named the
/// core's: a stop's date is typed d/M/yyyy or as 2026-12-07, as every date
/// field here takes it.
pub const DIFFER: &str = "from and to must differ";
pub const TWICE: &str = "the same account twice in a row";
pub const ONE_CURRENCY: &str =
    "a chain stays in one currency — record the conversion as its own payment";
pub const STOP_DATE: &str = "a stop's date needs d/M/yyyy";

/// What the cross-currency row says before both amounts are in
/// (EntryForm.qml:517-519). The QML went on ", or fetch a starting point",
/// for its "use today's rate" button, which is not here (Sophie's pick,
/// 7/12/2026): what arrived is typed.
pub const ENTER_ARRIVED: &str = "enter what arrived";
/// And under it, always (EntryForm.qml:525).
pub const TWO_AMOUNTS: &str = "recorded as two real amounts, not a stored rate";

/// A stop the money passes through, as typed: the account, chosen or not,
/// and the date and the amount of the leg that leaves it, each blank for
/// the same as the leg above (`stops`, EntryForm.qml:40-48).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stop {
    /// Tells the stop's row from the others while stops come and go.
    pub key: u64,
    pub account: Option<i64>,
    pub date: String,
    pub amount: String,
    /// Its "via" holds a search no row was taken for, and so the stop's
    /// account counts as not chosen ([`Typed::from_untaken`]).
    pub untaken: bool,
}

/// What the form holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub date: String,
    pub amount: String,
    pub description: String,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub stops: Vec<Stop>,
    /// What arrives, across two currencies (`toField`, EntryForm.qml:499-506).
    pub arrives: String,
    /// FROM's field holds what was typed in it and is not its account's
    /// name, a search no row was taken for (`kit::pickers`,
    /// `account_picker_telling`): FROM counts as not chosen, for what is
    /// recorded is what the fields show (Sophie's pick, 7/12/2026).
    pub from_untaken: bool,
    /// The same of TO's.
    pub to_untaken: bool,
}

/// What Record sends, and how many payments it makes.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub params: Value,
    pub payments: usize,
}

/// What the form makes of what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The currencies of FROM and TO, while each is chosen
    /// (`fromCurrency`, `toCurrency`, EntryForm.qml:70-71).
    pub from_currency: Option<String>,
    pub to_currency: Option<String>,
    /// Two currencies and no stop: what arrives is asked for
    /// (`crossCurrency`, EntryForm.qml:76-79).
    pub cross: bool,
    /// The headline amount, at FROM's scale.
    pub amount: Amount,
    /// What arrives, at TO's scale.
    pub arrives: Amount,
    /// Each stop's amount, at FROM's scale, in the stops' order.
    pub stops: Vec<Amount>,
    /// Whether Record may be pressed (`complete`, EntryForm.qml:257-261).
    pub complete: bool,
    /// The one of the four hints that applies, if one does.
    pub hint: Option<&'static str>,
    /// "Current → Sam → Bookmaker" (`routeText`, EntryForm.qml:100).
    pub route_text: String,
    /// What a chain that comes back to where it started says
    /// (EntryForm.qml:479-487).
    pub round_trip: Option<String>,
    /// "1 GBP = 1.1712 EUR", once both amounts of a conversion are in
    /// (`impliedRate`, EntryForm.qml:265-273).
    pub implied_rate: Option<String>,
    /// What Record sends, while it may be pressed.
    pub request: Option<Request>,
}

/// Whether a text is nothing, or only spaces: a stop's date or amount so
/// is the leg above's, and a description so is none.
fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn ready(amount: &Amount) -> Option<Minor> {
    match amount {
        Amount::Ready(minor) => Some(*minor),
        _ => None,
    }
}

/// What the form makes of `typed`, over the open accounts `accounts` and
/// the currencies' `scales`.
pub fn check(typed: &Typed, accounts: &[Balance], scales: &Scales) -> Checked {
    let open = |id: Option<i64>| id.and_then(|id| accounts.iter().find(|a| a.account_id == id));
    let currency = |id: Option<i64>| open(id).map(|account| account.currency.clone());
    let name = |id: Option<i64>| open(id).map_or("…", |account| account.name.as_str());
    let from_currency = currency(typed.from);
    let to_currency = currency(typed.to);
    // A currency not chosen yet is read at 2 places, as the QML's
    // `Money.digits("")` did (services/Money.qml:44-47).
    let digits = |code: &Option<String>| scales.digits(code.as_deref().unwrap_or_default());
    let chain = !typed.stops.is_empty();
    let cross =
        !chain && from_currency.is_some() && to_currency.is_some() && from_currency != to_currency;
    let headline = amount(&typed.amount, digits(&from_currency), PAYMENT);
    let arrives = amount(&typed.arrives, digits(&to_currency), ARRIVING);
    let stops: Vec<Amount> = typed
        .stops
        .iter()
        .map(|stop| amount(&stop.amount, digits(&from_currency), LEG))
        .collect();

    // Every account the money visits, in order, while each is chosen
    // (`route`, EntryForm.qml:82-87).
    let route: Vec<Option<i64>> = std::iter::once(typed.from)
        .chain(typed.stops.iter().map(|stop| stop.account))
        .chain(std::iter::once(typed.to))
        .map(|id| open(id).map(|account| account.account_id))
        .collect();
    let (first, last) = (route[0], route[route.len() - 1]);
    let chosen = route.iter().all(Option::is_some);
    // Consecutive accounts differ; from and to may be one in a chain, money
    // that goes out and comes back (EntryForm.qml:84-86).
    let moves = route.windows(2).all(|pair| pair[0] != pair[1]);
    let one_currency = route
        .iter()
        .all(|&id| id.is_none() || currency(id) == from_currency);
    // A stop's date is blank, the leg above's, or a date
    // (`stopDatesOk`, EntryForm.qml:89-90).
    let stop_dates = typed
        .stops
        .iter()
        .all(|stop| blank(&stop.date) || for_core(&stop.date).is_some());
    let stops_filled = stop_dates
        && stops
            .iter()
            .all(|stop| matches!(stop, Amount::Blank | Amount::Ready(_)));
    let on = for_core(&typed.date);
    let scaled = [&from_currency, &to_currency]
        .into_iter()
        .flatten()
        .all(|code| scales.known(code).is_some());
    // A picker whose field holds a search no row was taken for leaves its
    // account not chosen, until a row is taken or the name is back in it.
    let searching =
        typed.from_untaken || typed.to_untaken || typed.stops.iter().any(|stop| stop.untaken);
    let complete = scaled
        && ready(&headline).is_some()
        && chosen
        && !searching
        && moves
        && (chain || first != last)
        && (!chain || (one_currency && stops_filled))
        && on.is_some()
        && !blank(&typed.description)
        && (!cross || ready(&arrives).is_some());
    let hint = if !chain && first.is_some() && first == last {
        Some(DIFFER)
    } else if chain && chosen && !moves {
        Some(TWICE)
    } else if chain && chosen && moves && !one_currency {
        Some(ONE_CURRENCY)
    } else if chain && moves && one_currency && !stop_dates {
        Some(STOP_DATE)
    } else {
        None
    };
    let route_text = route
        .iter()
        .map(|&id| name(id))
        .collect::<Vec<&str>>()
        .join(" → ");
    let round_trip = (chain && chosen && first == last)
        .then(|| format!("a round trip: leaves and comes back to {}", name(first)));
    let implied_rate = match (cross, ready(&headline), ready(&arrives)) {
        (true, Some(from), Some(to)) => {
            rate((from, digits(&from_currency)), (to, digits(&to_currency))).map(|rate| {
                format!(
                    "1 {} = {rate} {}",
                    from_currency.as_deref().unwrap_or_default(),
                    to_currency.as_deref().unwrap_or_default()
                )
            })
        }
        _ => None,
    };
    let request = match (complete, on, ready(&headline), first, last) {
        (true, Some(on), Some(minor), Some(from), Some(to)) => Some(if chain {
            chain_request(typed, &route, &stops, on, minor, from)
        } else if cross {
            // Conversion postings through a trading account are the
            // core's to build: two real amounts go to it, both positive
            // (EntryForm.qml:300-312).
            Request {
                method: "txn.convert",
                params: json!({
                    "occurred_on": on,
                    "description": typed.description,
                    "from_account": from,
                    "from_minor": minor,
                    "to_account": to,
                    "to_minor": ready(&arrives).unwrap_or_default(),
                }),
                payments: 1,
            }
        } else {
            // Money leaves FROM and arrives at TO, so the signs are the
            // form's (EntryForm.qml:314-323).
            Request {
                method: "txn.create",
                params: json!({
                    "occurred_on": on,
                    "description": typed.description,
                    "postings": [
                        { "account_id": from, "amount_minor": -minor },
                        { "account_id": to, "amount_minor": minor },
                    ],
                }),
                payments: 1,
            }
        }),
        _ => None,
    };
    Checked {
        from_currency,
        to_currency,
        cross,
        amount: headline,
        arrives,
        stops,
        complete,
        hint,
        route_text,
        round_trip,
        implied_rate,
        request,
    }
}

/// A chain is one call, which the core writes whole or not at all: a
/// payment to each stop and on to TO, each linked to the one before and
/// all with the one description. Each leg is the headline date and amount
/// for the first, and then what its stop says of the leg leaving it, or
/// the same again where it says nothing (`chainHops`, EntryForm.qml:151-169,
/// :289-298).
fn chain_request(
    typed: &Typed,
    route: &[Option<i64>],
    stops: &[Amount],
    on: String,
    minor: Minor,
    from: i64,
) -> Request {
    let (mut date, mut amount) = (on, minor);
    let mut hops = Vec::new();
    for (i, to) in route[1..].iter().flatten().enumerate() {
        if i > 0 {
            if let Some(typed) = for_core(&typed.stops[i - 1].date) {
                date = typed;
            }
            if let Some(typed) = ready(&stops[i - 1]) {
                amount = typed;
            }
        }
        hops.push(json!({ "to_account": to, "occurred_on": date, "amount_minor": amount }));
    }
    Request {
        method: "txn.create_chain",
        payments: hops.len(),
        params: json!({
            "description": typed.description,
            "from_account": from,
            "hops": hops,
        }),
    }
}

/// How many of the second currency one of the first is, to four places,
/// from the two amounts in their minor units and their scales: shown, and
/// never stored (EntryForm.qml:263-273). None when nothing left.
fn rate((from, from_digits): (Minor, u32), (to, to_digits): (Minor, u32)) -> Option<String> {
    let whole = |minor: Minor, digits: u32| minor.unsigned_abs() as f64 / 10f64.powi(digits as i32);
    let (from, to) = (whole(from, from_digits), whole(to, to_digits));
    (from != 0.0).then(|| four_places(to / from))
}

/// `x`, at or above zero, to four places as JavaScript's `toFixed(4)`
/// writes it (EntryForm.qml:272): the nearest, and of two as near the one
/// above, where Rust's `{:.4}` takes the even one. The two differ only for
/// a double exactly half way, which is an odd number of 32nds: 33/32,
/// 1.03125, is 1.0313 there and would be 1.0312 here.
fn four_places(x: f64) -> String {
    let in_32nds = x * 32.0;
    if in_32nds.fract() == 0.0 && in_32nds % 2.0 == 1.0 {
        // An odd number n of 32nds below 2^53, so exact: x·10⁴ is n·312.5,
        // a half, and the whole number above it is 625·n / 2 rounded up.
        let above = (in_32nds as u64 * 625).div_ceil(2);
        return format!("{}.{:04}", above / 10_000, above % 10_000);
    }
    format!("{x:.4}")
}

/// What the second line beside "+ stop" says of a chain of `stops` stops
/// (EntryForm.qml:473-474).
pub fn payments_line(stops: usize) -> String {
    format!(
        "{} payments, one for each leg, sharing the description — a blank date or amount on a \
         stop reuses the one above",
        stops + 1
    )
}

/// What Record says (EntryForm.qml:545-546).
pub fn record_label(saving: bool, stops: usize) -> String {
    match (saving, stops) {
        (true, _) => "Recording…".to_owned(),
        (false, 0) => "Record".to_owned(),
        (false, stops) => format!("Record {} payments", stops + 1),
    }
}

/// What the snackbar says once a payment, or a chain of `payments`, was
/// recorded: the QML said nothing, and only hid the form.
pub fn recorded(description: &str, payments: usize) -> String {
    match payments {
        1 => format!("{description}: recorded"),
        n => format!("{description}: {n} payments recorded"),
    }
}
