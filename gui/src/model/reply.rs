//! The core's answers to the window's six first requests
//! (`AppState::refresh`, shell.qml:137-153), to `series.list`, which the
//! scenarios panel asks for itself (`scenarios`), to `account.opening`,
//! which the account manager asks for a row (`manager`), and to
//! `analysis.brief`, which the brief asks for (`brief`), as types.
//!
//! A reply is read strictly. A field the core always writes has to be
//! there, with its type. A field the core writes as null may be null or
//! absent, as the QML took either (`!== null && !== undefined`,
//! shell.qml:222-223), and is an `Option`. A reply that does not read is an
//! [`Unreadable`], which names the method and where in its answer the fault
//! is, and none of that reply is used; the other replies are read all the
//! same, each on its own (`overview::Read`). A field the model does not
//! know is passed over.
//!
//! Amounts are read as the core writes them, whole numbers of minor units
//! in an i64, and dates as the core writes them, `2026-12-05`.

use crate::today::from_iso;
use chrono::NaiveDate;
use minka_ledger::money::{MAX_MINOR_DIGITS, Minor};
use serde_json::{Map, Value};
use std::fmt;

/// The six methods, as `AppState::refresh` asks them.
pub const BALANCES: &str = "account.balances";
pub const HISTORY: &str = "account.history";
pub const SCENARIOS: &str = "scenario.list";
/// What the account manager reads besides (`manager`): every account,
/// which the window asks with the rest, and an account's opening balance,
/// which the manager asks as a row's is opened
/// (modules/AccountAdmin.qml:62-72).
pub const ACCOUNTS: &str = "account.list";
pub const OPENING: &str = "account.opening";
pub const CURRENCIES: &str = "currency.list";
pub const PROJECTION: &str = "forecast.project";
/// What the scenarios panel asks for besides (modules/ScenarioPanel.qml:46).
pub const SERIES: &str = "series.list";
/// What the brief asks for (modules/AnalysisPanel.qml:52).
pub const BRIEF: &str = "analysis.brief";

/// A reply that could not be read: the method that was answered, and what
/// in its answer is wrong, as a path into it (`occurrences[3].value_on`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub method: &'static str,
    pub why: String,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.method, self.why)
    }
}

impl std::error::Error for Unreadable {}

/// One open account and what it holds as of the day asked, from real
/// payments only: a row of `account.balances` (the core's
/// `entry::balances`), in the core's order, by kind and then name. The
/// QML's `accounts` (shell.qml:32).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    pub account_id: i64,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub balance_minor: Minor,
}

/// A balance on a day: a point of an account's history, and of a line of
/// the chart (`{ on, balance_minor }`, shell.qml:323-337).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub on: NaiveDate,
    pub balance_minor: Minor,
}

/// One open account's balance over the window asked: what it carried in
/// from before `from`, and a point on each day it moved up to `to`. A row
/// of `account.history` (the core's `entry::history`); the QML's
/// `history` (shell.qml:87).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    pub account_id: i64,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub opening_minor: Minor,
    pub points: Vec<Point>,
}

/// A what-if, a row of `scenario.list` (`scenarios`, shell.qml:96).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub id: i64,
    pub name: String,
    pub note: Option<String>,
    /// The changes it makes, a recurring chain counted once.
    pub series_count: i64,
    /// How many of them cancel a payment of the book's own.
    pub supersedes_count: i64,
}

/// A row of `series.list` (the core's `series.list`, the QML's `series`,
/// modules/ScenarioPanel.qml:21), as far as the scenarios panel reads it: a
/// recurring payment, a leg of a chain, or a part of a rule changed from a
/// date, of the book's own or of a scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesRow {
    pub id: i64,
    pub description: String,
    pub rrule: String,
    pub dtstart: NaiveDate,
    /// The scenario it is a change in; none for the book's own.
    pub scenario_id: Option<i64>,
    /// The recurring payment it cancels, when it is a scenario's cancel,
    /// and that payment's description.
    pub supersedes_id: Option<i64>,
    pub supersedes: Option<String>,
    /// How many postings it has: none for a cancel, which moves no money.
    /// None where the core did not say.
    pub postings: Option<i64>,
    /// Its primary leg's amount and currency; none for a cancel, which
    /// moves no money.
    pub amount_minor: Option<Minor>,
    pub currency: Option<String>,
    /// The chain it is a leg of, and where in it, 0 for the first.
    pub chain_id: Option<i64>,
    pub chain_seq: Option<i64>,
    /// The rule it is part of: one number for every leg of a chain and
    /// every part of a rule changed from a date, which is what a cancel
    /// cancels (`lineage_id`; the core's `forecast::lineage_map`). None
    /// where the core did not say it.
    pub lineage_id: Option<i64>,
    /// Whether it is in its rule's newest part. The core says so of every
    /// row; one it did not say it of is taken as the newest, as the QML
    /// took it (`s.latest !== false`, ScenarioPanel.qml:75).
    pub latest: Option<bool>,
}

/// Every account, the closed ones too, with what refers to it: a row of
/// `account.list` (`allAccounts`, shell.qml:33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub parent_id: Option<i64>,
    pub system: bool,
    pub closed: bool,
    pub postings: i64,
    pub series: i64,
    pub rules: i64,
    pub imports: i64,
    pub children: i64,
}

/// An account's opening balance: the payment that sets it, the first that
/// is between it and an account of equity (the core's `account.opening`,
/// src/lib.rs:765-785), its day and what it put on the account, signed as
/// the book keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub txn_id: i64,
    pub occurred_on: NaiveDate,
    pub amount_minor: Minor,
}

/// A currency of the book and its scale: a row of `currency.list`
/// (`currencies`, shell.qml:70; services/Money.qml:24-34).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Currency {
    pub code: String,
    /// How many of its minor units make one: 0 to 8, as the book's schema
    /// holds it.
    pub minor_digits: u32,
    pub name: String,
    pub accounts: i64,
    pub postings: i64,
    pub is_display: bool,
}

/// One leg of a payment the projection counts: a slot of a recurring
/// payment, a real payment dated after the day asked, or a leg a rule made
/// (the core's `forecast::Occurrence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    /// What made it: "series", "real", "interest" or "payment".
    pub kind: String,
    /// The recurring payment it is a slot of; for a real payment the slot
    /// it fills (0 for none); for a rule's leg the rule's id negated. An
    /// interest rule and a payment rule can have the same id.
    pub series_id: i64,
    /// The slot, before a weekend moved it.
    pub occurrence_on: NaiveDate,
    /// The day the money moves.
    pub value_on: NaiveDate,
    pub description: String,
    pub account_id: i64,
    pub account: String,
    pub currency: String,
    pub amount_minor: Minor,
    pub chain_id: Option<i64>,
    pub chain_seq: Option<i64>,
    pub chain_len: Option<i64>,
    /// The payment, when it is one in the book already.
    pub txn_id: Option<i64>,
    /// The what-if it belongs to, when it is not the book's own.
    pub scenario_id: Option<i64>,
    pub amended: bool,
}

/// An account's projected balance at the end of a day it moves (the
/// core's `forecast::BalancePoint`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancePoint {
    pub account_id: i64,
    pub account: String,
    pub currency: String,
    pub on: NaiveDate,
    pub balance_minor: Minor,
}

/// What `forecast.project` answers: what is coming from the day asked to
/// the horizon (`projection`, shell.qml:79).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    pub occurrences: Vec<Occurrence>,
    pub balances: Vec<BalancePoint>,
    pub as_of: NaiveDate,
    pub horizon: NaiveDate,
}

/// What the brief shows of `analysis.brief` (the core's
/// `analysis::brief`; modules/AnalysisPanel.qml): the months it looks back
/// over, what recurs each month, how the latest month went against the
/// usual one, how low each account's projected balance goes, and what the
/// book cannot tell. The rest of the answer, the derivations, the months
/// one by one, where the money is and the largest payments, is for the
/// model it is copied for, which is given the answer as it came
/// (`brief`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brief {
    /// The complete months looked back over (`history_window`).
    pub window: HistoryWindow,
    /// What recurs, as each currency's monthly equivalent
    /// (`commitments.monthly_equivalent_by_currency`).
    pub committed: Vec<Committed>,
    /// How many recurring payments that is worked out from
    /// (`commitments.series`).
    pub series: usize,
    /// Each income and expense account's usual month against its latest
    /// (`typical.accounts`), in the core's order, the largest change first.
    pub usual: Vec<Usual>,
    pub outlook: Outlook,
    /// What the book cannot tell (`limits`), in the core's order.
    pub limits: Vec<Limit>,
}

/// The complete calendar months a brief looks back over, the month in
/// progress left out, and how many of them have a payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryWindow {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub complete_months_with_data: i64,
}

/// What recurs in one currency, as a month's worth: the recurring payments
/// of the next twelve months, summed and divided by twelve, money that
/// leaves below zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Committed {
    pub currency: String,
    pub amount_minor: Minor,
    /// The amount as the core writes it, at the currency's scale.
    pub amount_decimal: String,
}

/// An income or expense account's usual month, the median of the months
/// looked back over, and its latest, with the ledger's signs: an expense
/// above zero. Each amount with the core's writing of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usual {
    pub account: String,
    pub kind: String,
    pub currency: String,
    /// How many of the months it has a payment in.
    pub months_observed: i64,
    pub median_monthly_minor: Minor,
    pub median_monthly_decimal: String,
    pub latest_month_minor: Minor,
    pub latest_month_decimal: String,
    /// The latest month less the usual one.
    pub deviation_minor: Minor,
    pub deviation_decimal: String,
    /// That as a whole percentage of the usual month; none where the usual
    /// month is nothing.
    pub deviation_pct: Option<i64>,
}

/// The projected balances, to the horizon, of the book's own payments
/// (`outlook`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outlook {
    pub horizon: NaiveDate,
    /// Whether any account goes below zero on the way.
    pub goes_negative: bool,
    /// Each asset and liability account that moves on the way, by name.
    pub accounts: Vec<Lowest>,
}

/// How low an account's projected balance goes, and when it first goes
/// below zero, if it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lowest {
    pub account: String,
    pub currency: String,
    pub lowest_minor: Minor,
    pub lowest_decimal: String,
    pub lowest_on: NaiveDate,
    pub first_negative_on: Option<NaiveDate>,
}

/// Something the book cannot tell, as the wrong conclusion it prevents:
/// how much it matters ("fatal", "high", "medium" or "always"), what it is
/// and the whole of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub severity: String,
    pub limit: String,
    pub detail: String,
}

/// Reads `account.balances`.
pub fn balances(reply: &Value) -> Result<Vec<Balance>, Unreadable> {
    each(BALANCES, "", list(BALANCES, reply)?, |row| {
        Ok(Balance {
            account_id: row.int("account_id")?,
            name: row.text("name")?,
            kind: row.text("kind")?,
            currency: row.text("currency")?,
            balance_minor: row.int("balance_minor")?,
        })
    })
}

/// Reads `account.history`.
pub fn history(reply: &Value) -> Result<Vec<History>, Unreadable> {
    each(HISTORY, "", list(HISTORY, reply)?, |row| {
        Ok(History {
            account_id: row.int("account_id")?,
            name: row.text("name")?,
            kind: row.text("kind")?,
            currency: row.text("currency")?,
            opening_minor: row.int("opening_minor")?,
            points: each(HISTORY, &row.path("points"), row.list("points")?, |point| {
                Ok(Point {
                    on: point.date("on")?,
                    balance_minor: point.int("balance_minor")?,
                })
            })?,
        })
    })
}

/// Reads `scenario.list`.
pub fn scenarios(reply: &Value) -> Result<Vec<Scenario>, Unreadable> {
    each(SCENARIOS, "", list(SCENARIOS, reply)?, |row| {
        Ok(Scenario {
            id: row.int("id")?,
            name: row.text("name")?,
            note: row.opt_text("note")?,
            series_count: row.int("series_count")?,
            supersedes_count: row.int("supersedes_count")?,
        })
    })
}

/// Reads `series.list`.
pub fn series_list(reply: &Value) -> Result<Vec<SeriesRow>, Unreadable> {
    each(SERIES, "", list(SERIES, reply)?, |row| {
        Ok(SeriesRow {
            id: row.int("id")?,
            description: row.text("description")?,
            rrule: row.text("rrule")?,
            dtstart: row.date("dtstart")?,
            scenario_id: row.opt_int("scenario_id")?,
            supersedes_id: row.opt_int("supersedes_id")?,
            supersedes: row.opt_text("supersedes")?,
            postings: row.opt_int("postings")?,
            amount_minor: row.opt_int("amount_minor")?,
            currency: row.opt_text("currency")?,
            chain_id: row.opt_int("chain_id")?,
            chain_seq: row.opt_int("chain_seq")?,
            lineage_id: row.opt_int("lineage_id")?,
            latest: row.opt_flag("latest")?,
        })
    })
}

/// Reads `account.list`.
pub fn accounts(reply: &Value) -> Result<Vec<Account>, Unreadable> {
    each(ACCOUNTS, "", list(ACCOUNTS, reply)?, |row| {
        Ok(Account {
            id: row.int("id")?,
            name: row.text("name")?,
            kind: row.text("kind")?,
            currency: row.text("currency")?,
            parent_id: row.opt_int("parent_id")?,
            system: row.flag("system")?,
            closed: row.flag("closed")?,
            postings: row.int("postings")?,
            series: row.int("series")?,
            rules: row.int("rules")?,
            imports: row.int("imports")?,
            children: row.int("children")?,
        })
    })
}

/// Reads `account.opening`: none for an account with no opening balance,
/// which the core answers with null.
pub fn opening(reply: &Value) -> Result<Option<Opening>, Unreadable> {
    if reply.is_null() {
        return Ok(None);
    }
    let answer = Fields::of(OPENING, String::new(), reply)?;
    Ok(Some(Opening {
        txn_id: answer.int("txn_id")?,
        occurred_on: answer.date("occurred_on")?,
        amount_minor: answer.int("amount_minor")?,
    }))
}

/// Reads `currency.list`. A scale outside 0 to 8, which the book's schema
/// does not let in, is a fault: every amount of that currency would be
/// shown wrong.
pub fn currencies(reply: &Value) -> Result<Vec<Currency>, Unreadable> {
    each(CURRENCIES, "", list(CURRENCIES, reply)?, |row| {
        let digits = row.int("minor_digits")?;
        let minor_digits = u32::try_from(digits)
            .ok()
            .filter(|digits| *digits <= MAX_MINOR_DIGITS)
            .ok_or_else(|| {
                row.wrong(
                    "minor_digits",
                    &format!("is {digits}, outside 0 to {MAX_MINOR_DIGITS}"),
                )
            })?;
        Ok(Currency {
            code: row.text("code")?,
            minor_digits,
            name: row.text("name")?,
            accounts: row.int("accounts")?,
            postings: row.int("postings")?,
            is_display: row.flag("is_display")?,
        })
    })
}

/// Reads `forecast.project`.
pub fn projection(reply: &Value) -> Result<Projection, Unreadable> {
    let answer = Fields::of(PROJECTION, String::new(), reply)?;
    Ok(Projection {
        occurrences: each(
            PROJECTION,
            "occurrences",
            answer.list("occurrences")?,
            |leg| {
                Ok(Occurrence {
                    kind: leg.text("kind")?,
                    series_id: leg.int("series_id")?,
                    occurrence_on: leg.date("occurrence_on")?,
                    value_on: leg.date("value_on")?,
                    description: leg.text("description")?,
                    account_id: leg.int("account_id")?,
                    account: leg.text("account")?,
                    currency: leg.text("currency")?,
                    amount_minor: leg.int("amount_minor")?,
                    chain_id: leg.opt_int("chain_id")?,
                    chain_seq: leg.opt_int("chain_seq")?,
                    chain_len: leg.opt_int("chain_len")?,
                    txn_id: leg.opt_int("txn_id")?,
                    scenario_id: leg.opt_int("scenario_id")?,
                    amended: leg.flag("amended")?,
                })
            },
        )?,
        balances: each(PROJECTION, "balances", answer.list("balances")?, |point| {
            Ok(BalancePoint {
                account_id: point.int("account_id")?,
                account: point.text("account")?,
                currency: point.text("currency")?,
                on: point.date("on")?,
                balance_minor: point.int("balance_minor")?,
            })
        })?,
        as_of: answer.date("as_of")?,
        horizon: answer.date("horizon")?,
    })
}

/// Reads `analysis.brief`, as far as [`Brief`] goes.
pub fn brief(reply: &Value) -> Result<Brief, Unreadable> {
    let answer = Fields::of(BRIEF, String::new(), reply)?;
    let window = answer.object("history_window")?;
    let commitments = answer.object("commitments")?;
    let typical = answer.object("typical")?;
    let outlook = answer.object("outlook")?;
    let committed = "monthly_equivalent_by_currency";
    Ok(Brief {
        window: HistoryWindow {
            from: window.date("from")?,
            to: window.date("to")?,
            complete_months_with_data: window.int("complete_months_with_data")?,
        },
        committed: each(
            BRIEF,
            &commitments.path(committed),
            commitments.list(committed)?,
            |row| {
                Ok(Committed {
                    currency: row.text("currency")?,
                    amount_minor: row.int("amount_minor")?,
                    amount_decimal: row.text("amount_decimal")?,
                })
            },
        )?,
        series: commitments.list("series")?.len(),
        usual: each(
            BRIEF,
            &typical.path("accounts"),
            typical.list("accounts")?,
            |row| {
                Ok(Usual {
                    account: row.text("account")?,
                    kind: row.text("kind")?,
                    currency: row.text("currency")?,
                    months_observed: row.int("months_observed")?,
                    median_monthly_minor: row.int("median_monthly_minor")?,
                    median_monthly_decimal: row.text("median_monthly_decimal")?,
                    latest_month_minor: row.int("latest_month_minor")?,
                    latest_month_decimal: row.text("latest_month_decimal")?,
                    deviation_minor: row.int("deviation_minor")?,
                    deviation_decimal: row.text("deviation_decimal")?,
                    deviation_pct: row.opt_int("deviation_pct")?,
                })
            },
        )?,
        outlook: Outlook {
            horizon: outlook.date("horizon")?,
            goes_negative: outlook.flag("goes_negative")?,
            accounts: each(
                BRIEF,
                &outlook.path("accounts"),
                outlook.list("accounts")?,
                |row| {
                    Ok(Lowest {
                        account: row.text("account")?,
                        currency: row.text("currency")?,
                        lowest_minor: row.int("lowest_minor")?,
                        lowest_decimal: row.text("lowest_decimal")?,
                        lowest_on: row.date("lowest_on")?,
                        first_negative_on: row.opt_date("first_negative_on")?,
                    })
                },
            )?,
        },
        limits: each(BRIEF, "limits", answer.list("limits")?, |row| {
            Ok(Limit {
                severity: row.text("severity")?,
                limit: row.text("limit")?,
                detail: row.text("detail")?,
            })
        })?,
    })
}

/// A reply that is a list, as five of the six are.
fn list<'a>(method: &'static str, reply: &'a Value) -> Result<&'a [Value], Unreadable> {
    reply
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Unreadable {
            method,
            why: "the answer is not a list".to_owned(),
        })
}

/// Reads every object of a list, `at` being where the list is.
fn each<'a, T>(
    method: &'static str,
    at: &str,
    items: &'a [Value],
    read: impl Fn(&Fields<'a>) -> Result<T, Unreadable>,
) -> Result<Vec<T>, Unreadable> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| read(&Fields::of(method, format!("{at}[{i}]"), item)?))
        .collect()
}

/// The fields of one object of a reply, and where it is in it.
struct Fields<'a> {
    method: &'static str,
    at: String,
    fields: &'a Map<String, Value>,
}

impl<'a> Fields<'a> {
    fn of(method: &'static str, at: String, value: &'a Value) -> Result<Fields<'a>, Unreadable> {
        match value.as_object() {
            Some(fields) => Ok(Fields { method, at, fields }),
            None if at.is_empty() => Err(Unreadable {
                method,
                why: "the answer is not an object".to_owned(),
            }),
            None => Err(Unreadable {
                method,
                why: format!("{at} is not an object"),
            }),
        }
    }

    fn path(&self, name: &str) -> String {
        if self.at.is_empty() {
            name.to_owned()
        } else {
            format!("{}.{name}", self.at)
        }
    }

    fn wrong(&self, name: &str, what: &str) -> Unreadable {
        Unreadable {
            method: self.method,
            why: format!("{} {what}", self.path(name)),
        }
    }

    fn given(&self, name: &str) -> Result<&'a Value, Unreadable> {
        self.fields
            .get(name)
            .ok_or_else(|| self.wrong(name, "is missing"))
    }

    /// A whole number in i64's range, as every id, count and amount is.
    fn int(&self, name: &str) -> Result<i64, Unreadable> {
        self.given(name)?
            .as_i64()
            .ok_or_else(|| self.wrong(name, "is not a whole number in i64's range"))
    }

    fn opt_int(&self, name: &str) -> Result<Option<i64>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_i64()
                .map(Some)
                .ok_or_else(|| self.wrong(name, "is not a whole number in i64's range")),
        }
    }

    fn text(&self, name: &str) -> Result<String, Unreadable> {
        self.given(name)?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| self.wrong(name, "is not text"))
    }

    fn opt_text(&self, name: &str) -> Result<Option<String>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_str()
                .map(|text| Some(text.to_owned()))
                .ok_or_else(|| self.wrong(name, "is not text")),
        }
    }

    fn flag(&self, name: &str) -> Result<bool, Unreadable> {
        self.given(name)?
            .as_bool()
            .ok_or_else(|| self.wrong(name, "is not true or false"))
    }

    fn opt_flag(&self, name: &str) -> Result<Option<bool>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_bool()
                .map(Some)
                .ok_or_else(|| self.wrong(name, "is not true or false")),
        }
    }

    fn date(&self, name: &str) -> Result<NaiveDate, Unreadable> {
        let text = self.given(name)?;
        text.as_str()
            .and_then(from_iso)
            .ok_or_else(|| self.wrong(name, "is not a date written YYYY-MM-DD"))
    }

    fn opt_date(&self, name: &str) -> Result<Option<NaiveDate>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(_) => self.date(name).map(Some),
        }
    }

    /// The fields of an object in this one.
    fn object(&self, name: &str) -> Result<Fields<'a>, Unreadable> {
        Fields::of(self.method, self.path(name), self.given(name)?)
    }

    fn list(&self, name: &str) -> Result<&'a [Value], Unreadable> {
        self.given(name)?
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| self.wrong(name, "is not a list"))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::today::tests::day;
    use serde_json::json;

    /// A leg of a projection as the core writes one, with what a test
    /// changes laid over it.
    pub(crate) fn leg(over: Value) -> Value {
        let mut leg = json!({
            "kind": "series", "series_id": 4, "occurrence_on": "2026-12-12",
            "value_on": "2026-12-12", "description": "Rent", "account_id": 1,
            "account": "Current", "currency": "GBP", "amount_minor": -90_000,
            "chain_id": null, "chain_seq": null, "chain_len": null, "txn_id": null,
            "scenario_id": null, "amended": false,
        });
        for (name, value) in over.as_object().unwrap() {
            leg[name] = value.clone();
        }
        leg
    }

    #[test]
    fn balances_are_read_as_the_core_writes_them() {
        let read = balances(&json!([
            { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
              "balance_minor": 303_851 },
            { "account_id": 7, "name": "Card", "kind": "liability", "currency": "GBP",
              "balance_minor": -12_000 },
        ]))
        .unwrap();
        assert_eq!(
            read,
            [
                Balance {
                    account_id: 1,
                    name: "Current".into(),
                    kind: "asset".into(),
                    currency: "GBP".into(),
                    balance_minor: 303_851,
                },
                Balance {
                    account_id: 7,
                    name: "Card".into(),
                    kind: "liability".into(),
                    currency: "GBP".into(),
                    balance_minor: -12_000,
                },
            ]
        );
        assert_eq!(balances(&json!([])).unwrap(), []);
    }

    #[test]
    fn a_history_is_its_opening_and_its_points() {
        let read = history(&json!([
            { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
              "opening_minor": 1_000,
              "points": [{ "on": "2026-11-01", "balance_minor": 151_000 },
                         { "on": "2026-12-04", "balance_minor": 149_101 }] },
            { "account_id": 2, "name": "Salary", "kind": "income", "currency": "GBP",
              "opening_minor": 0, "points": [] },
        ]))
        .unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].opening_minor, 1_000);
        assert_eq!(
            read[0].points,
            [
                Point {
                    on: day(2026, 11, 1),
                    balance_minor: 151_000
                },
                Point {
                    on: day(2026, 12, 4),
                    balance_minor: 149_101
                },
            ]
        );
        assert_eq!(read[1].points, []);
    }

    #[test]
    fn a_scenarios_note_may_be_null_or_absent() {
        let read = scenarios(&json!([
            { "id": 1, "name": "A cheaper flat", "note": null, "series_count": 0,
              "supersedes_count": 0 },
            { "id": 2, "name": "New job", "series_count": 2, "supersedes_count": 1 },
            { "id": 3, "name": "Sabbatical", "note": "six months", "series_count": 1,
              "supersedes_count": 0 },
        ]))
        .unwrap();
        assert_eq!(
            read.iter().map(|s| s.note.as_deref()).collect::<Vec<_>>(),
            [None, None, Some("six months")]
        );
        assert_eq!((read[1].series_count, read[1].supersedes_count), (2, 1));
    }

    #[test]
    fn an_opening_balance_is_read_and_none_is_null() {
        // src/lib.rs:765-785.
        assert_eq!(
            opening(&json!({ "txn_id": 4, "occurred_on": "2026-11-01", "amount_minor": -4500 })),
            Ok(Some(Opening {
                txn_id: 4,
                occurred_on: day(2026, 11, 1),
                amount_minor: -4500,
            }))
        );
        assert_eq!(opening(&json!(null)), Ok(None));
        for (wrong, why) in [
            (json!([]), "the answer is not an object"),
            (
                json!({ "txn_id": 4, "occurred_on": "1/11/2026", "amount_minor": 1 }),
                "occurred_on is not a date written YYYY-MM-DD",
            ),
            (
                json!({ "txn_id": 4, "occurred_on": "2026-11-01" }),
                "amount_minor is missing",
            ),
        ] {
            assert_eq!(
                opening(&wrong),
                Err(Unreadable {
                    method: OPENING,
                    why: why.to_owned()
                }),
                "{wrong}"
            );
        }
    }

    #[test]
    fn every_account_is_read_with_its_counts_and_a_parent_that_may_be_null() {
        let read = accounts(&json!([
            { "id": 3, "name": "Conversion:GBP", "kind": "conversion", "currency": "GBP",
              "parent_id": null, "system": true, "closed": false, "postings": 4, "series": 0,
              "rules": 0, "imports": 0, "children": 0 },
            { "id": 9, "name": "Old ISA", "kind": "asset", "currency": "GBP", "parent_id": 1,
              "system": false, "closed": true, "postings": 12, "series": 1, "rules": 2,
              "imports": 3, "children": 4 },
        ]))
        .unwrap();
        assert_eq!(
            read[1],
            Account {
                id: 9,
                name: "Old ISA".into(),
                kind: "asset".into(),
                currency: "GBP".into(),
                parent_id: Some(1),
                system: false,
                closed: true,
                postings: 12,
                series: 1,
                rules: 2,
                imports: 3,
                children: 4,
            }
        );
        assert_eq!(read[0].parent_id, None);
        assert!(read[0].system);
    }

    #[test]
    fn a_currency_is_read_with_its_scale() {
        let read = currencies(&json!([
            { "code": "GBP", "minor_digits": 2, "name": "Pound sterling", "accounts": 3,
              "postings": 20, "is_display": true },
            { "code": "JPY", "minor_digits": 0, "name": "Yen", "accounts": 0, "postings": 0,
              "is_display": false },
            { "code": "BTC", "minor_digits": 8, "name": "Bitcoin", "accounts": 1,
              "postings": 2, "is_display": false },
        ]))
        .unwrap();
        assert_eq!(
            read.iter().map(|c| c.minor_digits).collect::<Vec<_>>(),
            [2, 0, 8]
        );
        assert!(read[0].is_display);
        assert_eq!(read[0].name, "Pound sterling");
    }

    #[test]
    fn a_scale_outside_0_to_8_is_refused() {
        for digits in [json!(9), json!(-1), json!(4_294_967_298_i64)] {
            let refused = currencies(&json!([
                { "code": "XXX", "minor_digits": digits, "name": "?", "accounts": 0,
                  "postings": 0, "is_display": false },
            ]))
            .unwrap_err();
            assert_eq!(refused.method, CURRENCIES);
            assert!(refused.why.starts_with("[0].minor_digits is "), "{refused}");
            assert!(refused.why.ends_with("outside 0 to 8"), "{refused}");
        }
    }

    #[test]
    fn a_projection_is_its_legs_its_balances_and_its_two_dates() {
        let read = projection(&json!({
            "occurrences": [leg(json!({})), leg(json!({
                "kind": "real", "series_id": 0, "txn_id": 31, "chain_id": 2, "chain_seq": 1,
                "chain_len": 3, "scenario_id": 5, "amended": true,
                "occurrence_on": "2026-12-12", "value_on": "2026-12-14",
            }))],
            "balances": [{ "account_id": 1, "account": "Current", "currency": "GBP",
                           "on": "2026-12-12", "balance_minor": 213_851 }],
            "as_of": "2026-12-05",
            "horizon": "2027-12-05",
        }))
        .unwrap();
        assert_eq!(read.as_of, day(2026, 12, 5));
        assert_eq!(read.horizon, day(2027, 12, 5));
        assert_eq!(
            read.occurrences[0],
            Occurrence {
                kind: "series".into(),
                series_id: 4,
                occurrence_on: day(2026, 12, 12),
                value_on: day(2026, 12, 12),
                description: "Rent".into(),
                account_id: 1,
                account: "Current".into(),
                currency: "GBP".into(),
                amount_minor: -90_000,
                chain_id: None,
                chain_seq: None,
                chain_len: None,
                txn_id: None,
                scenario_id: None,
                amended: false,
            }
        );
        let other = &read.occurrences[1];
        assert_eq!(
            (
                other.chain_id,
                other.chain_seq,
                other.chain_len,
                other.txn_id,
                other.scenario_id
            ),
            (Some(2), Some(1), Some(3), Some(31), Some(5))
        );
        assert_eq!(other.value_on, day(2026, 12, 14));
        assert!(other.amended);
        assert_eq!(
            read.balances,
            [BalancePoint {
                account_id: 1,
                account: "Current".into(),
                currency: "GBP".into(),
                on: day(2026, 12, 12),
                balance_minor: 213_851,
            }]
        );
    }

    #[test]
    fn a_legs_ids_that_may_be_null_are_none_when_absent_too() {
        let mut bare = leg(json!({}));
        for name in [
            "chain_id",
            "chain_seq",
            "chain_len",
            "txn_id",
            "scenario_id",
        ] {
            bare.as_object_mut().unwrap().remove(name);
        }
        let read = projection(&json!({
            "occurrences": [bare], "balances": [], "as_of": "2026-12-05",
            "horizon": "2027-12-05",
        }))
        .unwrap();
        let leg = &read.occurrences[0];
        assert_eq!(
            (
                leg.chain_id,
                leg.chain_seq,
                leg.chain_len,
                leg.txn_id,
                leg.scenario_id
            ),
            (None, None, None, None, None)
        );
    }

    #[test]
    fn an_amount_past_2_53_is_read_to_the_unit() {
        // 2^53 + 1, the first whole number a JavaScript number cannot hold:
        // the QML read it as 2^53 (MinkaLink's NdjsonRpc.qml:63).
        let read = balances(&json!([
            { "account_id": 1, "name": "Vault", "kind": "asset", "currency": "BTC",
              "balance_minor": 9_007_199_254_740_993_i64 },
            { "account_id": 2, "name": "Floor", "kind": "asset", "currency": "BTC",
              "balance_minor": i64::MIN },
        ]))
        .unwrap();
        assert_eq!(read[0].balance_minor, 9_007_199_254_740_993);
        assert_eq!(read[1].balance_minor, i64::MIN);
    }

    #[test]
    fn an_amount_that_is_not_a_whole_number_in_i64s_range_is_refused() {
        for amount in [
            json!(1.5),
            json!("1200"),
            json!(u64::MAX),
            json!(null),
            json!(true),
        ] {
            let refused = balances(&json!([
                { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
                  "balance_minor": amount },
            ]))
            .unwrap_err();
            assert_eq!(
                refused.to_string(),
                "account.balances: [0].balance_minor is not a whole number in i64's range",
                "{amount}"
            );
        }
    }

    #[test]
    fn a_date_that_is_not_written_as_the_core_writes_one_is_refused() {
        for on in ["5/12/2026", "2026-02-30", "", "today"] {
            let refused = history(&json!([
                { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
                  "opening_minor": 0, "points": [{ "on": on, "balance_minor": 1 }] },
            ]))
            .unwrap_err();
            assert_eq!(
                refused.to_string(),
                "account.history: [0].points[0].on is not a date written YYYY-MM-DD",
                "{on}"
            );
        }
    }

    #[test]
    fn a_missing_field_is_named_with_the_method_and_where_it_is() {
        let refused = balances(&json!([
            { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
              "balance_minor": 1 },
            { "account_id": 2, "name": "Savings", "kind": "asset", "currency": "GBP" },
        ]))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "account.balances: [1].balance_minor is missing"
        );

        let mut no_kind = leg(json!({}));
        no_kind.as_object_mut().unwrap().remove("kind");
        let refused = projection(&json!({
            "occurrences": [leg(json!({})), no_kind], "balances": [],
            "as_of": "2026-12-05", "horizon": "2027-12-05",
        }))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "forecast.project: occurrences[1].kind is missing"
        );

        let refused = projection(&json!({ "occurrences": [], "balances": [] })).unwrap_err();
        assert_eq!(refused.to_string(), "forecast.project: as_of is missing");

        let refused = scenarios(&json!([
            { "id": 1, "name": 7, "series_count": 0, "supersedes_count": 0 },
        ]))
        .unwrap_err();
        assert_eq!(refused.to_string(), "scenario.list: [0].name is not text");

        let refused = accounts(&json!([
            { "id": 1, "name": "A", "kind": "asset", "currency": "GBP", "parent_id": "1",
              "system": false, "closed": false, "postings": 0, "series": 0, "rules": 0,
              "imports": 0, "children": 0 },
        ]))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "account.list: [0].parent_id is not a whole number in i64's range"
        );

        let refused = currencies(&json!([
            { "code": "GBP", "minor_digits": 2, "name": "Pound", "accounts": 0, "postings": 0,
              "is_display": 1 },
        ]))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "currency.list: [0].is_display is not true or false"
        );
    }

    #[test]
    fn a_series_row_is_read_as_the_core_writes_it_a_cancels_amount_none() {
        let read = series_list(&json!([
            { "id": 1, "description": "Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
              "dtstart": "2027-01-01", "until_on": null, "weekend_rule": "none",
              "scenario_id": null, "postings": 2, "supersedes_id": null, "supersedes": null,
              "amount_minor": -90_000, "currency": "GBP", "chain_id": null, "chain_seq": null,
              "chain_len": null, "from_account": "Current", "to_account": "Rent",
              "head_id": null, "from_account_id": 1, "to_account_id": 4, "lineage_id": 1,
              "latest": true },
            { "id": 2, "description": "cancelled: Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
              "dtstart": "2027-01-01", "scenario_id": 3, "supersedes_id": 1,
              "supersedes": "Rent", "amount_minor": null, "currency": null },
        ]))
        .unwrap();
        assert_eq!(
            read[0],
            SeriesRow {
                id: 1,
                description: "Rent".into(),
                rrule: "FREQ=MONTHLY;BYMONTHDAY=1".into(),
                dtstart: day(2027, 1, 1),
                scenario_id: None,
                supersedes_id: None,
                supersedes: None,
                postings: Some(2),
                amount_minor: Some(-90_000),
                currency: Some("GBP".into()),
                chain_id: None,
                chain_seq: None,
                lineage_id: Some(1),
                latest: Some(true),
            }
        );
        assert_eq!(read[1].scenario_id, Some(3));
        assert_eq!(read[1].supersedes.as_deref(), Some("Rent"));
        assert_eq!((read[1].amount_minor, read[1].latest), (None, None));
        assert_eq!(read[1].postings, None);
        assert_eq!(read[1].lineage_id, None);
        let refused = series_list(&json!([
            { "id": 1, "description": "Rent", "rrule": "FREQ=DAILY", "dtstart": "1/1/2027" },
        ]))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "series.list: [0].dtstart is not a date written YYYY-MM-DD"
        );
        let refused = series_list(&json!([
            { "id": 1, "description": "Rent", "rrule": "FREQ=DAILY", "dtstart": "2027-01-01",
              "latest": "yes" },
        ]))
        .unwrap_err();
        assert_eq!(
            refused.to_string(),
            "series.list: [0].latest is not true or false"
        );
    }

    #[test]
    fn an_answer_of_the_wrong_shape_is_refused() {
        for (read, method) in [
            (balances(&json!({})).map(drop), BALANCES),
            (series_list(&json!({})).map(drop), SERIES),
            (history(&json!(null)).map(drop), HISTORY),
            (scenarios(&json!("none")).map(drop), SCENARIOS),
            (accounts(&json!(3)).map(drop), ACCOUNTS),
            (currencies(&json!({ "GBP": 2 })).map(drop), CURRENCIES),
        ] {
            assert_eq!(
                read,
                Err(Unreadable {
                    method,
                    why: "the answer is not a list".into()
                })
            );
        }
        assert_eq!(
            projection(&json!([])).unwrap_err().to_string(),
            "forecast.project: the answer is not an object"
        );
        assert_eq!(
            balances(&json!([1])).unwrap_err().to_string(),
            "account.balances: [0] is not an object"
        );
        assert_eq!(
            projection(
                &json!({ "occurrences": {}, "balances": [], "as_of": "2026-12-05",
                                "horizon": "2027-12-05" })
            )
            .unwrap_err()
            .to_string(),
            "forecast.project: occurrences is not a list"
        );
    }

    #[test]
    fn a_field_the_model_does_not_know_is_passed_over() {
        let read = balances(&json!([
            { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
              "balance_minor": 5, "colour": "red", "pinned": true },
        ]))
        .unwrap();
        assert_eq!(read[0].balance_minor, 5);
    }
}
