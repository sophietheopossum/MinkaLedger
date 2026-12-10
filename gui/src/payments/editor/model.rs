//! What the payments' editor makes of a payment and of what is typed in it
//! (modules/PaymentsPanel.qml:209-399): the payment's shape,
//! which says what may be changed, what the fields hold as it opens,
//! whether Save may be pressed, and what `txn.update` is sent. Nothing
//! here draws or asks the core.
//!
//! Every amount is read at the scale of the account it leaves or reaches:
//! the amount at FROM's (`validateEditAmount`, :318-339), what arrives at
//! TO's (`validateEditArrives`, :340-361). Where the QML read it again
//! when that account's currency changed (:362-364), the field is emptied
//! ([`empties`], [`emptied`]). The QML asked the core,
//! `money.parse`, at each keystroke, and dropped an answer for a text
//! typed over since (:326-327, :348-349); here the kit's money field reads
//! it in this process (`kit::money`), so there is no answer to drop. Save
//! stays off while currency.list has not said the scale of FROM's or TO's
//! currency, as the payment form's Record does (`entry`), where the QML
//! read an amount at 2 places until it had (services/Money.qml:44-47).

use crate::kit::date::for_core;
pub use crate::kit::money::ENTER_ARRIVED;
use crate::kit::money::{Amount, Ends, LEG, PAYMENT_EDIT, amount};
use crate::kit::route::Route;
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{Balance, Posting, Txn};
use serde_json::{Value, json};

/// The fields' labels and what they hint at while empty (:788-850).
pub const DATE: &str = "date";
pub const AMOUNT: &str = "amount";
pub const DESCRIPTION: &str = "description";
pub const DESCRIPTION_HINT: &str = "what was it?";
pub const FROM: &str = "from";
pub const TO: &str = "to";
pub const ARRIVES: &str = "arrives as";
pub const ZERO: &str = "0.00";
/// Under the rate across two currencies (:866-872).
pub const TWO_AMOUNTS: &str = "a conversion: two real amounts, not a stored rate";
/// What is said in the rate's place while the amount holds no amount, and
/// while neither field does ([`to_enter`]); while only what arrives holds
/// none, the kit's [`ENTER_ARRIVED`].
pub const ENTER_LEFT: &str = "enter what left";
pub const ENTER_BOTH: &str = "enter both amounts";
/// The buttons beside Save, and what Delete says once armed (:907-924).
pub const CANCEL: &str = "Cancel";
pub const DELETE: &str = "Delete";
pub const DELETE_ARMED: &str = "Delete permanently";

/// What `txn.delete` deletes (:303).
pub const DELETE_METHOD: &str = "txn.delete";

/// What a payment is, for the editor (`editSimple`, `editLegs`, :221-224).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// The payment form's shape: one leg out and one in, besides a
    /// conversion's own legs, which sit in the conversion accounts. Its
    /// date, words, accounts and amounts may be changed.
    Plain { from: Posting, to: Posting },
    /// Any other, a split say, with its real legs counted: only its date
    /// and words may be changed here.
    Legs(usize),
}

impl Shape {
    /// What `postings` make (:268-273).
    pub fn of(postings: &[Posting]) -> Shape {
        let real: Vec<&Posting> = postings
            .iter()
            .filter(|leg| leg.kind != "conversion")
            .collect();
        let from = real.iter().find(|leg| leg.amount_minor < 0);
        let to = real.iter().find(|leg| leg.amount_minor > 0);
        match (real.len(), from, to) {
            (2, Some(from), Some(to)) => Shape::Plain {
                from: (*from).clone(),
                to: (*to).clone(),
            },
            (legs, _, _) => Shape::Legs(legs),
        }
    }

    pub fn is_plain(&self) -> bool {
        matches!(self, Shape::Plain { .. })
    }
}

/// What the fields hold as the editor opens on a payment (`edit`,
/// :257-286): its date as the window shows one, its words, and for the
/// payment form's shape its two accounts, what left and what arrived, each
/// at its currency's scale; for another shape, nothing in those.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefilled {
    pub date: String,
    pub description: String,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub amount: String,
    pub arrives: String,
}

pub fn prefill(txn: &Txn, scales: &Scales) -> Prefilled {
    let (from, to, amount, arrives) = match Shape::of(&txn.postings) {
        Shape::Plain { from, to } => (
            Some(from.account_id),
            Some(to.account_id),
            scales.format(from.amount_minor.saturating_neg(), &from.currency),
            scales.format(to.amount_minor, &to.currency),
        ),
        Shape::Legs(_) => (None, None, String::new(), String::new()),
    };
    Prefilled {
        date: dmy(txn.occurred_on),
        description: txn.description.clone(),
        from,
        to,
        amount,
        arrives,
    }
}

/// What the amount and what arrives hold, `held`, once the currencies'
/// scales have moved from `before` to `now`, for `txn` as the editor
/// filled it: a field that still holds what it was filled with at `before`
/// is filled again at `now`, and a field typed in is left as it is (None).
/// A payment opened before currency.list had said a scale its legs are in
/// is so read as the book has it, where its amount filled at 2 places would
/// be read at the scale said and Save would send ten or a hundred times
/// it. The QML kept the row's minor units until a field was typed in
/// (:278-281).
pub fn refilled(
    txn: &Txn,
    (amount, arrives): (&str, &str),
    before: &Scales,
    now: &Scales,
) -> (Option<String>, Option<String>) {
    let (was, will) = (prefill(txn, before), prefill(txn, now));
    let again =
        |held: &str, was: String, will: String| (held == was && was != will).then_some(will);
    (
        again(amount, was.amount, will.amount),
        again(arrives, was.arrives, will.arrives),
    )
}

/// The accounts FROM and TO offer: the open ones, and the payment's own,
/// when it is of the form's shape and one of them is not open, after them.
/// The QML offered the open ones only, so a payment on a hidden account
/// showed "choose…" on that side and kept the hidden account's id, which
/// Save sent (:227-232, :274-277, :826, :833); here its field says its name.
pub fn accounts_offered(shape: &Shape, open: &[Balance]) -> Vec<Balance> {
    let mut offered = open.to_vec();
    if let Shape::Plain { from, to } = shape {
        for leg in [from, to] {
            if !offered.iter().any(|account| account.account_id == leg.account_id) {
                offered.push(Balance {
                    account_id: leg.account_id,
                    name: leg.account.clone(),
                    kind: leg.kind.clone(),
                    currency: leg.currency.clone(),
                    balance_minor: 0,
                });
            }
        }
    }
    offered
}

/// What the editor holds, as typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub date: String,
    pub amount: String,
    pub description: String,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub arrives: String,
    /// FROM's and TO's fields hold a search no row was taken for: that
    /// account counts as not chosen, as in the payment form.
    pub from_untaken: bool,
    pub to_untaken: bool,
}

/// What the editor makes of what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The currencies of FROM and TO, while each is chosen
    /// ([`Currencies::chosen`]).
    pub from_currency: Option<String>,
    pub to_currency: Option<String>,
    /// Two currencies: what arrives is asked for, and the payment is sent
    /// as a conversion (`editCross`, :233-238).
    pub cross: bool,
    /// The amount, at FROM's scale, which must be above zero, and what
    /// arrives, at TO's.
    pub amount: Amount,
    pub arrives: Amount,
    /// "from and to must differ", while they do not (:925-932).
    pub differ: Option<&'static str>,
    /// "1 GBP = 1.1712 EUR", once both amounts of a conversion are in
    /// (`editRate`, :246-253).
    pub implied_rate: Option<String>,
    /// What `txn.update` is sent, while Save may be pressed
    /// (`editComplete`, :239-245; `saveEdit`, :369-383).
    pub params: Option<Value>,
}

/// What the editor makes of `typed`, for payment `id` of `shape`, over the
/// accounts FROM and TO offer and the currencies' `scales`.
///
/// What `txn.update` is sent is the date, as the core writes one, and the
/// words, with the spaces round them left out, and with them the legs:
/// for the payment form's shape in one currency, money leaving FROM and
/// arriving at TO, as postings; across two, the two amounts, as a
/// conversion, whose own legs the core builds; for any other shape,
/// neither, so its legs stay as they are (:366-383). Save may be pressed
/// once the date is a date and the words are more than spaces, and for the
/// form's shape once both accounts are chosen, and differ, and the amount,
/// and what arrives across two currencies, are above zero at scales
/// currency.list has said. The QML took a date 10 letters long and the
/// words as typed for this (:240-241).
pub fn check(
    id: i64,
    shape: &Shape,
    typed: &Typed,
    accounts: &[Balance],
    scales: &Scales,
) -> Checked {
    let plain = shape.is_plain();
    let route = Route::of(
        (typed.from, typed.from_untaken),
        &[],
        (typed.to, typed.to_untaken),
        accounts,
    );
    let Currencies {
        from: from_currency,
        to: to_currency,
    } = Currencies::chosen(shape, (typed.from, typed.to), accounts);
    let ends = Ends {
        from: &from_currency,
        to: &to_currency,
        scales,
    };
    let cross = ends.differ();
    let headline = amount(&typed.amount, ends.leaving_digits(), PAYMENT_EDIT);
    let arrives = amount(&typed.arrives, ends.arriving_digits(), LEG);
    let scaled = ends.scaled();
    let on = for_core(&typed.date);
    let description = typed.description.trim();
    let (from, to) = (route.first(), route.last());
    let legs = match (headline.ready(), from, to) {
        (Some(minor), Some(from), Some(to))
            if scaled && !route.searching && from != to && (!cross || arrives.ready().is_some()) =>
        {
            Some((minor, from, to))
        }
        _ => None,
    };
    let implied_rate = match (cross, headline.ready(), arrives.ready()) {
        (true, Some(from_minor), Some(to_minor)) => ends.rate(from_minor, to_minor),
        _ => None,
    };
    let params = match (on, description.is_empty(), plain, legs) {
        (Some(on), false, false, _) => Some(json!({
            "id": id, "occurred_on": on, "description": description,
        })),
        (Some(on), false, true, Some((minor, from, to))) => {
            let mut params = json!({ "id": id, "occurred_on": on, "description": description });
            if cross {
                params["conversion"] = json!({
                    "from_account": from,
                    "from_minor": minor,
                    "to_account": to,
                    "to_minor": arrives.ready().unwrap_or_default(),
                });
            } else {
                params["postings"] = json!([
                    { "account_id": from, "amount_minor": -minor },
                    { "account_id": to, "amount_minor": minor },
                ]);
            }
            Some(params)
        }
        _ => None,
    };
    Checked {
        from_currency,
        to_currency,
        cross,
        amount: headline,
        arrives,
        differ: if plain { route.hint() } else { None },
        implied_rate,
        params,
    }
}

/// The currencies of FROM and TO: as chosen ([`Currencies::chosen`]), or
/// as the editor last knew them for the payment open, each kept while its
/// side has none chosen ([`Currencies::then`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Currencies {
    pub from: Option<String>,
    pub to: Option<String>,
}

impl Currencies {
    /// The currencies of the accounts FROM and TO choose, `ends`, of those
    /// they offer, `accounts`: each while its account is one of them, an
    /// account whose field holds a search until another is taken; neither
    /// for a payment of another shape than the form's (`editFromCurrency`,
    /// `editToCurrency`, :231-232).
    pub fn chosen(
        shape: &Shape,
        (from, to): (Option<i64>, Option<i64>),
        accounts: &[Balance],
    ) -> Currencies {
        if !shape.is_plain() {
            return Currencies::default();
        }
        let route = Route::of((from, false), &[], (to, false), accounts);
        Currencies {
            from: route.currency(from),
            to: route.currency(to),
        }
    }

    /// What is known once `now` is chosen: its currency on each side where
    /// it has one, and what was known where it has none.
    pub fn then(&self, now: Currencies) -> Currencies {
        Currencies {
            from: now.from.or_else(|| self.from.clone()),
            to: now.to.or_else(|| self.to.clone()),
        }
    }
}

/// Whether a money field is emptied: the currency it is read in, its
/// account's, was `known` and is `now` another. The amount is read in
/// FROM's currency and what arrives in TO's, so the amount is emptied when
/// FROM changes currency and what arrives when TO does, a payment in one
/// currency that becomes a conversion through TO included; a field whose
/// currency stays keeps what it holds, whatever account it is now, but for
/// what arrives as FROM makes a conversion of a payment in one currency
/// ([`emptied`]). An amount in one currency is no amount in another, so
/// Save waits until it is typed again (Sophie's answer, 10/12/2026), where
/// the QML kept the text and read it in the new currency: £9.30 sent as
/// €9.30, and what arrived at a one-currency payment as a rate of 1
/// (:283). Each change empties: to another currency and back again is two.
pub fn empties(known: Option<&str>, now: Option<&str>) -> bool {
    matches!((known, now), (Some(known), Some(now)) if known != now)
}

/// What the amount and what arrives are set to as the currencies known for
/// the payment open, `known`, become `now` ([`Currencies::then`]), the
/// amount holding `typed`: None for a field that keeps what it holds. A
/// field whose currency changes is emptied ([`empties`]), but for what
/// arrives as FROM's change makes a payment in one currency a conversion,
/// TO's currency the same. In one currency what arrived is what left, so
/// it takes the amount as typed while that reads as an amount at the
/// currency's scale, and is emptied with it otherwise. Its field was
/// hidden, and holds what it was last given, which an amount typed since
/// has left behind: kept, it would be sent as what arrived.
pub fn emptied(
    known: &Currencies,
    now: &Currencies,
    typed: &str,
    scales: &Scales,
) -> (Option<String>, Option<String>) {
    let from_changes = empties(known.from.as_deref(), now.from.as_deref());
    let to_changes = empties(known.to.as_deref(), now.to.as_deref());
    let one = known
        .from
        .as_deref()
        .filter(|from| known.to.as_deref() == Some(*from));
    let arrives = match one {
        Some(code) if from_changes && !to_changes => Some(
            amount(typed, scales.digits(code), PAYMENT_EDIT)
                .ready()
                .map_or_else(String::new, |_| typed.to_owned()),
        ),
        _ => to_changes.then(String::new),
    };
    (from_changes.then(String::new), arrives)
}

/// What is said beside what arrives in the rate's place, while the two
/// amounts make none, as the amount and what arrives read: the field that
/// holds no amount, or both (:861, where the QML said "enter what arrived"
/// whichever it was).
pub fn to_enter(amount: &Amount, arrives: &Amount) -> &'static str {
    match (amount.ready(), arrives.ready()) {
        (None, Some(_)) => ENTER_LEFT,
        (None, None) => ENTER_BOTH,
        (Some(_), _) => ENTER_ARRIVED,
    }
}

/// What the editor says of a payment of another shape than the form's,
/// of `legs` real legs (:875-887).
pub fn split_note(legs: usize) -> String {
    format!(
        "This payment has {legs} legs of its own, so only its date and description can be \
         changed here."
    )
}

/// What the editor says while Delete is armed, for a payment of `links`
/// links (:938-954).
pub fn armed_line(links: i64) -> String {
    let chain = match links {
        0 => String::new(),
        1 => " Breaks the chain here (1 link).".to_owned(),
        n => format!(" Breaks the chain here ({n} links)."),
    };
    format!(
        "Click Delete again to confirm. Cannot be undone.{chain} If it was recorded from a \
         recurring payment, that occurrence returns to the forecast."
    )
}

/// What the snackbar says once a payment described as `description` is
/// saved, or deleted: the QML said nothing, and only closed the editor
/// (:310-312, :387).
pub fn saved_words(description: &str) -> String {
    format!("{description}: saved")
}

pub fn deleted_words(description: &str) -> String {
    format!("{description}: deleted")
}
