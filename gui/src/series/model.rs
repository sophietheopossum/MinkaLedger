//! What the form for a new recurring payment makes of what is typed in it
//! (modules/SeriesForm.qml:65-307): the rule, the dates the core is asked
//! for, whether Create may be pressed, the one hint the form gives of what
//! stops it, the lines that say what Create will do, and the request it
//! sends. Nothing here draws or asks the core.
//!
//! The amounts are read as the payment form's are (`entry::model`): the
//! headline amount and each stop's at FROM's scale, read again whenever
//! FROM's currency changes, and Create waits while currency.list has not
//! said that scale. The QML read a stop's amount again when FROM changed
//! (SeriesForm.qml:122-127), but not the headline amount, so "100" typed
//! against pounds and then sent from a yen account went to the book as
//! 10000 yen. The headline amount is its size, as the QML's `Math.abs`
//! made it (:192), and zero leaves Create off (`kit::money::SERIES`).
//!
//! The rule is the preset's (`model::rule`), and Create waits until the
//! core has answered the dates of that very rule, from that start, with
//! that weekend rule ([`RuleKey`]), and they are some: the QML waited for
//! any dates at all (:260), so a rule changed after its dates came could
//! be sent unchecked. An end on a date waits until it is a date not before
//! the start, and "after N payments" until the date of the last of them is
//! known for that rule, start and N ([`LastKey`]): the QML sent no end at
//! all for an end date that was not ten letters long (:249-255), and kept
//! a last date worked out from the start before it was changed (:219-222).
//! An end on a date is asked of the core with the rule, so the rule's box
//! shows only the dates up to it, and an end before the first leaves none,
//! and Create off: the QML asked without it (:205-208), and made a payment
//! that never pays.
//!
//! The end is never sent as a count: the book stores it as the date of the
//! last slot, for RFC 5545's COUNT counts the payments skipped too
//! (:224-227). So a custom rule that says COUNT, which the book refuses in
//! its database's words (migrations/0001_init.sql:96), is not asked of the
//! core, and Create stays off with a hint ([`NO_COUNT`]).

use crate::kit::buttons;
use crate::kit::money::{Amount, LEG, SERIES, amount};
use crate::kit::route::Route;
use crate::kit::stops::Stop;
use crate::model::Scales;
use crate::model::dates::{dmy, typed as day_typed};
use crate::model::reply::Balance;
use crate::model::rule::{DAYS, Preset, Weekday, Weekend, rrule};
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// What the form is headed with, and the same once a stop is added
/// (SeriesForm.qml:318-321). A hypothetical one goes on to name its
/// scenario ([`title`]).
pub const PAYMENT_TITLE: &str = "NEW RECURRING PAYMENT";
pub const CHAIN_TITLE: &str = "NEW RECURRING CHAIN";

/// What the description hints at while it is empty (SeriesForm.qml:339).
pub const DESCRIPTION_HINT: &str = "Rent, Salary, Netflix…";
/// What the custom rule hints at (SeriesForm.qml:410).
pub const CUSTOM_HINT: &str = "FREQ=MONTHLY;BYMONTHDAY=15";

/// When the payments end (`endMode`, SeriesForm.qml:59-63): most recurring
/// payments do not recur forever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Never,
    OnDate,
    After,
}

impl Ends {
    /// In the order the form offers them (SeriesForm.qml:529-533).
    pub const ALL: [Ends; 3] = [Ends::Never, Ends::OnDate, Ends::After];

    pub fn label(self) -> &'static str {
        match self {
            Ends::Never => "never",
            Ends::OnDate => "on a date",
            Ends::After => "after N payments",
        }
    }
}

/// How many payments "after N payments" counts at most (SeriesForm.qml:557).
pub const MOST: u32 = 600;
/// How many dates the core answers to one `series.preview` at most
/// (src/lib.rs:1013): "after N payments" asks for N in turns of this many.
pub const PAGE: u32 = 50;
/// How many dates the rule's box shows (SeriesForm.qml:207).
pub const SHOWN: u32 = 5;

/// What the day's field says of a day that is none, and the count's of a
/// count that is none, under the field once it is entered, where the QML
/// kept the last day or count that was one and said nothing (:387-391,
/// :555-559).
pub const NOT_A_DAY: &str = "a day of the month, from 1 to 31";
pub const NOT_A_COUNT: &str = "a number of payments, from 1 to 600";

/// The hints beside the buttons, one at a time: the QML's two for a chain
/// (SeriesForm.qml:667-682), the payment form's for from and to the same
/// (modules/EntryForm.qml:556-563), one for a plain payment across two
/// currencies, which the core takes and would forecast as an amount
/// leaving in one currency and the same number arriving in the other, and
/// one for an end before the start, which the book refuses. The one for
/// from and to the same and the one for an account twice in a row are the
/// kit's, which the payment form gives too (`kit::route`).
pub const CHAIN_CURRENCY: &str = "a chain stays in one currency";
pub const ONE_CURRENCY: &str = "a recurring payment stays in one currency";
pub const END_BEFORE: &str = "the last payment is before the start";
/// The hint for a custom rule that says COUNT.
pub const NO_COUNT: &str = "a rule can't say COUNT: choose “after N payments” instead";

/// What the rule's box says with no dates to show (SeriesForm.qml:622),
/// and under them when one is moved (:633).
pub const NO_DATES: &str = "no dates — check the rule";
pub const MOVED: &str = "* moved off a weekend";

/// What the form holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    pub description: String,
    pub amount: String,
    pub preset: Preset,
    /// The monthly preset's day, as typed.
    pub day: String,
    pub weekday: Weekday,
    /// The custom rule, as typed.
    pub custom: String,
    /// The first date, as typed.
    pub start: String,
    pub from: Option<i64>,
    pub to: Option<i64>,
    /// FROM's and TO's fields hold a search no row was taken for: that
    /// account counts as not chosen (`kit::pickers::account_picker_telling`).
    pub from_untaken: bool,
    pub to_untaken: bool,
    /// The stops, which have no date: every leg lands on the rule's.
    pub stops: Vec<Stop>,
    pub ends: Ends,
    /// The last payment's date, as typed, for an end on a date.
    pub end_on: String,
    /// How many payments, as typed, for "after N payments".
    pub count: String,
    pub weekend: Weekend,
}

impl Typed {
    /// The form as it first is, as of `today` (SeriesForm.qml:41-63): a
    /// monthly payment on the 1st from today, which never ends and is left
    /// on a weekend, and 12 for "after N payments".
    pub fn new(today: NaiveDate) -> Typed {
        Typed {
            description: String::new(),
            amount: String::new(),
            preset: Preset::MonthlyDay,
            day: "1".to_owned(),
            weekday: Weekday::Mon,
            custom: String::new(),
            start: dmy(today),
            from: None,
            to: None,
            from_untaken: false,
            to_untaken: false,
            stops: Vec::new(),
            ends: Ends::Never,
            end_on: String::new(),
            count: "12".to_owned(),
            weekend: Weekend::Leave,
        }
    }
}

/// A rule the core is asked the dates of: its text, its first date, what
/// it does on a weekend, and for an end on a date, that date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleKey {
    pub rrule: String,
    pub start: NaiveDate,
    pub weekend: Weekend,
    pub until: Option<NaiveDate>,
}

impl RuleKey {
    /// What `series.preview` is asked for the rule's box: its next
    /// [`SHOWN`] dates, up to its end when it has one (`until_on`,
    /// src/lib.rs:1014-1015), each moved off a weekend as the rule says
    /// (SeriesForm.qml:205-208, which never sent the end).
    pub fn params(&self) -> Value {
        let mut params = json!({
            "rrule": self.rrule,
            "dtstart": iso(self.start),
            "count": SHOWN,
            "weekend_rule": self.weekend.word(),
        });
        if let Some(until) = self.until {
            params["until_on"] = json!(iso(until));
        }
        params
    }
}

/// "After N payments": the rule, its first date and N, whose last slot is
/// asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastKey {
    pub rrule: String,
    pub start: NaiveDate,
    pub count: u32,
}

impl LastKey {
    /// What `series.preview` is asked for `want` slots from `from`, or
    /// from the start: slots, so with no weekend rule, for the end bounds
    /// the slots before any is moved (SeriesForm.qml:234-245). A later
    /// turn starts the day after the last slot of the one before
    /// (`from_on`, src/lib.rs:1017-1027): the core answers [`PAGE`] dates at
    /// most, which the QML did not know, so its "after 60 payments" ended
    /// on the 50th.
    pub fn params(&self, from: Option<NaiveDate>, want: u32) -> Value {
        let mut params = json!({
            "rrule": self.rrule,
            "dtstart": iso(self.start),
            "count": want,
            "weekend_rule": Weekend::Leave.word(),
        });
        if let Some(from) = from {
            params["from_on"] = json!(iso(from));
        }
        params
    }
}

/// A date the rule lands on: its slot, the day it is paid on once it is
/// moved off a weekend, and whether it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub occurrence_on: NaiveDate,
    pub value_on: NaiveDate,
    pub moved: bool,
}

/// What `series.preview` answered, if it reads: `{ dates: [{ occurrence_on,
/// value_on, moved }] }`.
pub fn slots(answer: &Value) -> Option<Vec<Slot>> {
    let day = |row: &Value, key: &str| {
        row.get(key)?
            .as_str()
            .and_then(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
    };
    answer
        .get("dates")?
        .as_array()?
        .iter()
        .map(|row| {
            Some(Slot {
                occurrence_on: day(row, "occurrence_on")?,
                value_on: day(row, "value_on")?,
                moved: row.get("moved")?.as_bool()?,
            })
        })
        .collect()
}

/// The dates the core answered for a rule, or its words for why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub key: RuleKey,
    pub answer: Result<Vec<Slot>, String>,
}

/// When the last of N payments falls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Falls {
    /// On this slot.
    On(NaiveDate),
    /// The rule has fewer than N slots.
    Short,
    /// The core did not say: the rule is refused, say.
    Unknown,
}

/// What the core answered for "after N payments".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Last {
    pub key: LastKey,
    pub falls: Falls,
}

/// Where the payment is made: in the book, in a scenario, by its id, or
/// in a scenario nobody named, a form opened from the scenarios with none
/// chosen, which creates nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Book,
    Scenario(i64),
    Unnamed,
}

/// What the core has answered, and where the payment is made.
#[derive(Clone, Debug, PartialEq)]
pub struct Answered {
    pub preview: Option<Preview>,
    pub last: Option<Last>,
    pub target: Target,
}

/// What Create sends, and how many recurring payments it makes.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub params: Value,
    pub payments: usize,
}

/// What the form makes of what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// FROM's currency, while it is chosen (`fromCurrency`, :70).
    pub from_currency: Option<String>,
    /// The headline amount, at FROM's scale.
    pub amount: Amount,
    /// Each stop's amount, at FROM's scale, in the stops' order.
    pub stops: Vec<Amount>,
    /// What the day's field says of what is typed in it, and the count's.
    pub day_refusal: Option<&'static str>,
    pub count_refusal: Option<&'static str>,
    /// The rule, as its box shows it: none while it is not there yet, a
    /// day that is no day, say, or no custom rule.
    pub rrule: Option<String>,
    /// The rule to ask the dates of: none while it or its start is not
    /// there.
    pub rule: Option<RuleKey>,
    /// "After N payments" to ask the last slot of, when it is chosen.
    pub last_key: Option<LastKey>,
    /// Whether Create may be pressed (`complete`, :257-260).
    pub complete: bool,
    /// The one hint that applies, if one does.
    pub hint: Option<&'static str>,
    /// "Current → Savings → Card" (`routeText`, :84).
    pub route_text: String,
    /// What a chain that comes back to where it started says (:507-515).
    pub round_trip: Option<String>,
    /// The rule's next dates, as answered last: "next: 31/12/2026
    /// 31/1/2027   28/2/2027*" (:620-630). None while there are none.
    pub next: Option<String>,
    /// Whether one of them is moved off a weekend (:632).
    pub moved: bool,
    /// Why the core gave no dates for this rule, in its words, for the
    /// status line (:209-211).
    pub refusal: Option<String>,
    /// When the last of N payments falls, once answered for this very
    /// rule, start and N.
    pub falls: Option<Falls>,
    /// What Create sends, while it may be pressed.
    pub request: Option<Request>,
}

/// A whole number typed, with spaces around it or not, inside `range`.
fn number_in(text: &str, range: std::ops::RangeInclusive<u32>) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|n| range.contains(n))
}

/// The rule the preset and what is typed make (`rrule`, :144-155): none
/// while it is not there yet, a day that is no day, say, or no custom rule.
pub fn rule_text(typed: &Typed) -> Option<String> {
    let day = number_in(&typed.day, DAYS);
    match (typed.preset, day) {
        (Preset::MonthlyDay, None) => None,
        (preset, day) => Some(rrule(
            preset,
            day.unwrap_or(1),
            typed.weekday,
            &typed.custom,
            day_typed(&typed.start),
        )),
    }
    .filter(|rule| !rule.is_empty())
}

/// Whether `rule` says COUNT, in any case, as the book's check reads it
/// (`upper(rrule) NOT LIKE '%COUNT=%'`, migrations/0001_init.sql:96).
pub fn says_count(rule: &str) -> bool {
    rule.to_ascii_uppercase().contains("COUNT=")
}

/// The end on a date, while it is chosen and is a date not before `start`.
fn end_on(typed: &Typed, start: NaiveDate) -> Option<NaiveDate> {
    if typed.ends != Ends::OnDate {
        return None;
    }
    day_typed(&typed.end_on).filter(|end| *end >= start)
}

/// The rule to ask the dates of: its text, its start, its weekend rule and
/// its end on a date, if it has one. None while the rule or its start is
/// not there, or while the rule says COUNT.
pub fn rule_key(typed: &Typed) -> Option<RuleKey> {
    let rrule = rule_text(typed).filter(|rule| !says_count(rule))?;
    let start = day_typed(&typed.start)?;
    Some(RuleKey {
        rrule,
        start,
        weekend: typed.weekend,
        until: end_on(typed, start),
    })
}

/// "After N payments" to ask the last slot of, while it is chosen and N
/// and the rule are there.
pub fn last_key(typed: &Typed) -> Option<LastKey> {
    if typed.ends != Ends::After {
        return None;
    }
    let rule = rule_key(typed)?;
    Some(LastKey {
        rrule: rule.rrule,
        start: rule.start,
        count: number_in(&typed.count, 1..=MOST)?,
    })
}

/// What the form makes of `typed`, over the open accounts `accounts`, the
/// currencies' `scales` and what the core has `answered`.
pub fn check(typed: &Typed, accounts: &[Balance], scales: &Scales, answered: &Answered) -> Checked {
    // Every account the money visits, in order, while each is chosen
    // (`route`, :73-76).
    let route = Route::of(
        (typed.from, typed.from_untaken),
        &typed.stops,
        (typed.to, typed.to_untaken),
        accounts,
    );
    let from_currency = route.currency(typed.from);
    let digits = scales.digits(from_currency.as_deref().unwrap_or_default());
    let chain = !typed.stops.is_empty();
    let headline = amount(&typed.amount, digits, SERIES);
    let stops: Vec<Amount> = typed
        .stops
        .iter()
        .map(|stop| amount(&stop.amount, digits, LEG))
        .collect();

    let (first, last) = (route.first(), route.last());
    let (chosen, moves, one_currency) = (route.chosen(), route.moves(), route.one_currency());
    let stops_filled = stops
        .iter()
        .all(|stop| matches!(stop, Amount::Blank | Amount::Ready(_)));
    let searching = route.searching;
    let scaled = from_currency
        .as_deref()
        .is_some_and(|code| scales.known(code).is_some());

    // The rule, and the dates it is asked for.
    let rrule = rule_text(typed);
    let start = day_typed(&typed.start);
    let rule = rule_key(typed);
    let last_key = last_key(typed);
    let preview = answered
        .preview
        .as_ref()
        .filter(|preview| rule.as_ref() == Some(&preview.key));
    let dates = preview.and_then(|preview| preview.answer.as_ref().ok());
    let falls = answered
        .last
        .as_ref()
        .filter(|answer| last_key.as_ref() == Some(&answer.key))
        .map(|answer| answer.falls.clone());

    // The end, as the core is sent it (`endsOn`, :249-255).
    let end_on = day_typed(&typed.end_on);
    let until = match typed.ends {
        Ends::Never => Ok(None),
        Ends::OnDate => match (end_on, start) {
            (Some(end), Some(start)) if end >= start => Ok(Some(end)),
            _ => Err(()),
        },
        Ends::After => match falls {
            Some(Falls::On(slot)) => Ok(Some(slot)),
            _ => Err(()),
        },
    };
    let target = answered.target;
    let complete = scaled
        && headline.ready().is_some()
        && chosen
        && !searching
        && moves
        && (chain || first != last)
        && one_currency
        && (!chain || stops_filled)
        && !typed.description.trim().is_empty()
        && dates.is_some_and(|dates| !dates.is_empty())
        && until.is_ok()
        && target != Target::Unnamed;
    let hint = route.hint().or_else(|| {
        if chosen && moves && !one_currency {
            Some(if chain { CHAIN_CURRENCY } else { ONE_CURRENCY })
        } else if rrule.as_deref().is_some_and(says_count) {
            Some(NO_COUNT)
        } else if typed.ends == Ends::OnDate
            && end_on.zip(start).is_some_and(|(end, start)| end < start)
        {
            Some(END_BEFORE)
        } else {
            None
        }
    });
    let (route_text, round_trip) = (route.text(), route.round_trip());
    // The box shows the dates answered last, as the QML's did, while the
    // core is asked those of a rule changed since: they are not this
    // rule's, and Create waits for this rule's.
    let shown = answered
        .preview
        .as_ref()
        .and_then(|preview| preview.answer.as_ref().ok());
    let next = shown.filter(|dates| !dates.is_empty()).map(|dates| {
        let shown: Vec<String> = dates
            .iter()
            .map(|slot| {
                let day = dmy(slot.value_on);
                if slot.moved { day + "*" } else { day }
            })
            .collect();
        format!("next: {}", shown.join("   "))
    });
    let moved = shown.is_some_and(|dates| dates.iter().any(|slot| slot.moved));
    let refusal = preview
        .and_then(|preview| preview.answer.as_ref().err())
        .filter(|words| !words.is_empty())
        .cloned();
    let request = match (complete, &rule, headline.ready(), first, last, until) {
        (true, Some(rule), Some(minor), Some(from), Some(to), Ok(until)) => {
            let mut params = json!({
                "description": typed.description,
                "rrule": rule.rrule,
                "dtstart": iso(rule.start),
                "weekend_rule": rule.weekend.word(),
            });
            let payments = if chain {
                // One hop per leg: the headline amount for the first, then
                // each stop's onward amount, or the same again where it
                // says none (`chainHops`, :130-140).
                let mut amount = minor;
                let mut hops = Vec::new();
                for (i, to) in route.ids[1..].iter().flatten().enumerate() {
                    if i > 0
                        && let Some(typed) = stops[i - 1].ready()
                    {
                        amount = typed;
                    }
                    hops.push(json!({ "to_account": to, "amount_minor": amount }));
                }
                params["from_account"] = json!(from);
                params["hops"] = json!(hops);
                hops.len()
            } else {
                // Money leaves FROM, the primary leg, and arrives at TO
                // (:297-300).
                params["postings"] = json!([
                    { "account_id": from, "amount_minor": -minor, "role": "primary" },
                    { "account_id": to, "amount_minor": minor, "role": "balancing" },
                ]);
                1
            };
            if let Target::Scenario(id) = target {
                params["scenario_id"] = json!(id);
            }
            if let Some(until) = until {
                params["until_on"] = json!(iso(until));
            }
            Some(Request {
                method: if chain {
                    "series.create_chain"
                } else {
                    "series.create"
                },
                params,
                payments,
            })
        }
        _ => None,
    };
    Checked {
        from_currency,
        amount: headline,
        stops,
        day_refusal: (typed.preset == Preset::MonthlyDay && number_in(&typed.day, DAYS).is_none())
            .then_some(NOT_A_DAY),
        count_refusal: (typed.ends == Ends::After && number_in(&typed.count, 1..=MOST).is_none())
            .then_some(NOT_A_COUNT),
        rrule,
        rule,
        last_key,
        complete,
        hint,
        route_text,
        round_trip,
        next,
        moved,
        refusal,
        falls,
        request,
    }
}

/// What the form is headed with (SeriesForm.qml:318-321): a new recurring
/// payment or chain of the book's, or a hypothetical one, only in the
/// scenario named, if one is.
pub fn title(chain: bool, hypothetical: bool, scenario: Option<&str>) -> String {
    let what = if chain { "CHAIN" } else { "PAYMENT" };
    match (hypothetical, scenario) {
        (false, _) => (if chain { CHAIN_TITLE } else { PAYMENT_TITLE }).to_owned(),
        (true, Some(name)) => format!("HYPOTHETICAL {what} — only in “{name}”"),
        (true, None) => format!("HYPOTHETICAL {what}"),
    }
}

/// What the line under a chain's stops says of `stops` stops (:501-502).
pub fn payments_line(stops: usize) -> String {
    format!(
        "{} recurring payments, one for each leg, sharing the description and the rule — every \
         leg lands on the rule's date; a blank amount on a stop reuses the one above",
        stops + 1
    )
}

/// What Create says (:653-654): the kit's words, and for a chain how many
/// recurring payments it makes.
pub fn create_label(saving: bool, stops: usize) -> String {
    if saving || stops == 0 {
        buttons::create_label(saving).to_owned()
    } else {
        format!("Create {} payments", stops + 1)
    }
}

/// What "after N payments" says beside it (:561-570): when the last one
/// falls, once known; that the rule has fewer, when it does; "…" while
/// neither is known.
pub fn falls_line(falls: Option<&Falls>, count: Option<u32>) -> String {
    match (falls, count) {
        (Some(Falls::On(slot)), _) => format!("last one falls on {}", dmy(*slot)),
        (Some(Falls::Short), Some(count)) => format!("the rule has fewer than {count} payments"),
        _ => "…".to_owned(),
    }
}

/// What the snackbar says once the recurring payment, or a chain of
/// `payments` of them, was made, in the book or in the scenario named: the
/// QML said nothing, and only went back to where the form was opened from.
pub fn created(description: &str, payments: usize, scenario: Option<&str>) -> String {
    match (scenario, payments) {
        (None, 1) => format!("{description}: recurring payment created"),
        (None, n) => format!("{description}: {n} recurring payments created"),
        (Some(name), 1) => format!("{description}: added to “{name}”"),
        (Some(name), n) => format!("{description}: {n} recurring payments added to “{name}”"),
    }
}
