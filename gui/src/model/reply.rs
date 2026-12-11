//! The core's answers to the window's six first requests
//! (`AppState::refresh`, shell.qml:137-153), to `series.list`, which the
//! scenarios panel asks for itself (`scenarios`), to `account.opening`,
//! which the account manager asks for a row (`manager`), to
//! `analysis.brief`, which the brief asks for (`brief`), to
//! `series.review`, which the rules panel asks for (`rules`), and to
//! `txn.browse`, `txn.context`, `txn.update` and `link.chain`, which the
//! payments register asks and sends (`payments`), and to the `import.*`
//! methods the import tab asks and sends (`import`), and to `link.graph`,
//! which the graph tab asks (`graph`), as types; and what the core says of
//! a file it wrote, for the backups (`backup`) and the brief's Save.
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
/// What the rules panel asks for (modules/RulesPanel.qml:55).
pub const REVIEW: &str = "series.review";
/// What the rules' editor asks, as a dry run and to save, and to undo a
/// rule's latest change (modules/RuleEditor.qml:359, :445, :462, :473).
pub const REVISE: &str = "series.revise";
pub const UNDO: &str = "series.undo_change";
/// What the payments register asks for: a page of payments, and what a
/// payment did to each account it touched (modules/PaymentsPanel.qml:163,
/// :488); and what its editor sends, whose answer is the payment as stored
/// (:384, :389-390).
pub const BROWSE: &str = "txn.browse";
pub const CONTEXT: &str = "txn.context";
pub const UPDATE: &str = "txn.update";
/// What the register asks of a payment it holds open or ticked, as it
/// shows again after another tab wrote to the book: the payment as it is
/// stored now (`payments::look`).
pub const GET: &str = "txn.get";
/// What the register's thread asks for: every payment linked to one,
/// however far (modules/PaymentsPanel.qml:449).
pub const CHAIN: &str = "link.chain";
/// What the graph tab asks for: every payment in a window as a graph of
/// visits to accounts (modules/GraphPanel.qml:136).
pub const GRAPH: &str = "link.graph";
/// What the import tab asks and sends (`import`): the book's profiles, a
/// file's headers, a profile made, a file staged and filed by the import
/// rules, a batch's rows, one row ticked or unticked, and a batch
/// committed or reverted (modules/ImportPanel.qml:49, :56, :80, :97, :107,
/// :117, :371, :126, :137).
pub const IMPORT_PROFILES: &str = "import.profiles";
pub const PEEK: &str = "import.peek";
pub const CREATE_PROFILE: &str = "import.create_profile";
pub const STAGE: &str = "import.stage";
pub const CATEGORISE: &str = "import.categorise";
pub const IMPORT_ROWS: &str = "import.rows";
pub const SET_ROW: &str = "import.set_row";
pub const IMPORT_COMMIT: &str = "import.commit";
pub const IMPORT_REVERT: &str = "import.revert";
/// What the back up tab sends (`backup`): the backup, the JSON archive and
/// the CSV (modules/ExportPanel.qml:222, :293).
pub const SNAPSHOT: &str = "export.snapshot";
pub const BUNDLE: &str = "export.bundle";
pub const EXPORT_CSV: &str = "export.csv";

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

/// What `series.review` answers: every recurring payment of the book as a
/// rule, the what-ifs' changes, the card and loan rules, and the counts
/// and monthly sums the rules panel heads its list with (the core's
/// `series_edit::review`; `review`, modules/RulesPanel.qml:38).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub as_of: NaiveDate,
    /// The book's own rules, those with a next payment first, by it, then
    /// the rest by name.
    pub rules: Vec<Rule>,
    /// Each scenario that changes something, with its rules and cancels.
    pub what_if: Vec<WhatIfChanges>,
    pub card_rules: Vec<CardRule>,
    pub interest_rules: Vec<InterestRule>,
    pub totals: Totals,
    /// What the book's own rules that have not ended move a month, over the
    /// next twelve, in each currency (`monthly_by_currency`).
    pub monthly: Vec<Monthly>,
}

/// How many rules of each kind the review counts (`totals`): the book's
/// own by their group, those changed from a date, those with no end, the
/// what-ifs' rules and cancels, and the card and loan rules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub running: i64,
    pub not_started: i64,
    pub ended: i64,
    pub what_if: i64,
    pub cancels: i64,
    pub changed: i64,
    pub no_end: i64,
    pub card_rules: i64,
    pub interest_rules: i64,
}

/// A month's worth of the book's own rules in one currency: what leaves the
/// household, below zero, and what arrives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monthly {
    pub currency: String,
    pub out_minor: Minor,
    pub in_minor: Minor,
}

/// One scenario's changes, as the review lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhatIfChanges {
    pub scenario_id: i64,
    pub name: String,
    pub rules: Vec<Rule>,
    pub cancels: Vec<Cancel>,
}

/// A scenario's cancel of one of the book's own rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cancel {
    pub id: i64,
    pub target_lineage_id: i64,
    /// The rule it cancels, by its description.
    pub target: String,
    /// How many legs that rule has, when it is a chain.
    pub chain_len: Option<i64>,
    /// That rule's schedule in words.
    pub phrase: Option<String>,
}

/// Which of the three a rule of the book's own is in, as of the day asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Running,
    NotStarted,
    Ended,
}

/// Where a rule's money goes, from the kinds of the accounts at its two
/// ends: out of the household, into it, between its own accounts, or
/// none of those (a rule with legs of its own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Out,
    In,
    Transfer,
    Other,
}

/// A recurring payment as one rule: every part of it, a part being every
/// leg of a chain over one stretch of time (the core's `series_edit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule's own number, which every part and every leg shares.
    pub lineage_id: i64,
    pub scenario_id: Option<i64>,
    pub scenario: Option<String>,
    pub group: Group,
    pub description: String,
    /// The currency of a rule of two legs a hop; none for one with legs of
    /// its own in more than one.
    pub currency: Option<String>,
    pub direction: Direction,
    /// Whether it is of the shape the forms make: two legs a hop, the hops
    /// end to end, in one currency (`"two_leg"`); otherwise `"custom"`.
    pub two_leg: bool,
    /// How many legs it has, when it is a chain.
    pub chain_len: Option<i64>,
    /// Its newest part, the one that runs now or will.
    pub current: Current,
    /// Every part, oldest first; the last is `current`.
    pub parts: Vec<Part>,
    pub editable: Editable,
    /// Its next payments from the day asked, six at most.
    pub next: Vec<Slot>,
    /// Payments that should have moved by the day asked and are not in the
    /// book.
    pub due: Vec<Slot>,
    pub next_12m: Year,
    pub recorded: Recorded,
    /// Its adjustments that can still change a forecast, one to a slot.
    pub overrides: Vec<Adjustment>,
    /// Payments and adjustments on dates its rule never makes.
    pub stray: Vec<Stray>,
    /// The scenarios that cancel it.
    pub cancelled_in: Vec<CancelledIn>,
    /// The book's own rule a what-if rule takes the place of.
    pub replaces: Option<Replaces>,
    pub warnings: Vec<Warning>,
    /// Why its rule does not expand, when it does not.
    pub rule_error: Option<String>,
}

/// A rule's newest part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Current {
    /// Its legs' ids, the first first.
    pub ids: Vec<i64>,
    pub chain_id: Option<i64>,
    pub dtstart: NaiveDate,
    pub until_on: Option<NaiveDate>,
    pub rrule: String,
    /// The rule in words (`recur::describe`).
    pub phrase: String,
    pub weekend_rule: String,
    /// The first day the rule makes, if it makes one.
    pub first_slot: Option<NaiveDate>,
    /// The accounts the money visits, in order, for a rule of two legs a
    /// hop; none for one with legs of its own.
    pub route: Vec<Visit>,
    /// Each hop and its amount.
    pub hops: Vec<Hop>,
    /// Each hop's legs as the book keeps them.
    pub legs: Vec<Vec<Leg>>,
}

/// An account a rule's money visits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub account_id: i64,
    pub name: String,
    pub kind: Option<String>,
    pub currency: Option<String>,
    pub closed: bool,
    pub system: bool,
}

/// A hop of a rule's newest part: its amount, as a size, and whether its
/// primary leg is the money leaving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    pub id: i64,
    pub seq: i64,
    pub amount_minor: Option<Minor>,
    pub primary_negative: bool,
}

/// A leg of a hop, signed as the book keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub account_id: i64,
    pub name: String,
    pub role: String,
    pub amount_minor: Minor,
}

/// One stretch of a rule's time, with the terms it had then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub ids: Vec<i64>,
    pub dtstart: NaiveDate,
    pub until_on: Option<NaiveDate>,
    pub rrule: String,
    pub phrase: String,
    pub weekend_rule: String,
    /// Each hop's amount, as a size.
    pub amounts: Vec<Minor>,
    pub route_names: Vec<String>,
    /// How many payments are recorded against its first leg.
    pub recorded: i64,
    /// Its adjustments dated after its end, which do nothing now.
    pub left_behind: Vec<LeftBehind>,
}

/// An adjustment left behind after its part's end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftBehind {
    pub occurrence_on: NaiveDate,
    pub action: String,
    /// "skipped", "moved", "amended" or "moved and amended".
    pub word: String,
}

/// What a rule may have changed in its editor (`editable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editable {
    pub whole: bool,
    /// Whether it may be changed from a date: not a what-if's.
    pub from: bool,
    /// Whether its amounts and accounts may be changed: a rule of two legs
    /// a hop.
    pub money: bool,
    /// Whether its start may be moved: a rule of one part.
    pub start: bool,
    /// Why its amounts and accounts may not be.
    pub reason: Option<String>,
}

/// A payment a rule will make, or should have made: its first hop's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub series_id: i64,
    /// The slot, before a weekend moved it.
    pub occurrence_on: NaiveDate,
    /// The day the money moves.
    pub value_on: NaiveDate,
    pub amount_minor: Minor,
    pub moved: bool,
    /// Whether an adjustment gave it an amount of its own.
    pub amended: bool,
}

/// A rule's next twelve months: how many payments, what they come to and
/// that as a month's worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Year {
    pub count: i64,
    pub total_minor: Minor,
    pub monthly_minor: Minor,
}

/// What has been recorded against a rule's first legs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub count: i64,
    /// The latest slot recorded, and what it moved.
    pub last: Option<Paid>,
    /// Slots after the day asked that are recorded already.
    pub ahead: Vec<Ahead>,
}

/// The latest payment recorded against a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paid {
    pub txn_id: i64,
    pub occurrence_on: NaiveDate,
    pub occurred_on: NaiveDate,
    /// What it moved on its primary leg's account.
    pub amount_minor: Option<Minor>,
}

/// A slot after the day asked that is recorded already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ahead {
    pub occurrence_on: NaiveDate,
    pub occurred_on: NaiveDate,
    pub txn_ids: Vec<i64>,
}

/// An adjustment of one slot, across a chain's hops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjustment {
    pub occurrence_on: NaiveDate,
    pub action: String,
    /// "skipped", "moved", "amended" or "moved and amended".
    pub word: String,
    pub moved_to: Option<NaiveDate>,
    /// Each hop's amount of its own, as a size; none where the hop keeps
    /// the rule's.
    pub amounts: Vec<Option<Minor>>,
    pub description: Option<String>,
    pub series_ids: Vec<i64>,
}

/// A payment ("recorded") or an adjustment ("override") on a date its
/// part's rule never makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stray {
    pub series_id: i64,
    pub occurrence_on: NaiveDate,
    pub kind: String,
}

/// A scenario that cancels a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelledIn {
    pub scenario_id: i64,
    pub scenario: String,
    pub cancel_id: i64,
}

/// The book's own rule a what-if rule takes the place of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaces {
    pub lineage_id: i64,
    pub description: Option<String>,
}

/// Something wrong with a rule: "error" when every forecast fails for it,
/// "warn" otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub error: bool,
    pub text: String,
}

/// A card's or a loan's payment rule, which nothing in the window makes or
/// changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardRule {
    pub id: i64,
    pub account_id: i64,
    pub account: String,
    pub from_account_id: i64,
    pub from_account: String,
    pub currency: Option<String>,
    pub amount_kind: String,
    pub fixed_minor: Option<Minor>,
    /// A percentage as the core writes it, "3" or "2.5".
    pub pct: Option<String>,
    pub floor_minor: Option<Minor>,
    pub cap_minor: Option<Minor>,
    pub level_payment_minor: Option<Minor>,
    pub term_periods: Option<i64>,
    pub interest_rule_id: Option<i64>,
    pub due_offset_days: Option<i64>,
    pub rrule: String,
    pub phrase: String,
    pub dtstart: NaiveDate,
    pub until_on: Option<NaiveDate>,
    pub scenario_id: Option<i64>,
    pub scenario: Option<String>,
    /// Why its rule does not expand, when it does not.
    pub rule_error: Option<String>,
}

/// How a balance accrues interest, which nothing in the window makes or
/// changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterestRule {
    pub id: i64,
    pub account_id: i64,
    pub account: String,
    pub counter_account: String,
    /// "revolving", "amortising" or "savings".
    pub shape: String,
    /// "negative" for a debt, "positive" for savings.
    pub accrues_on: String,
    pub accrual_freq: String,
    pub capitalise_rrule: String,
    pub phrase: String,
    pub capitalise_dtstart: NaiveDate,
    pub grace_period: bool,
    pub rate_in_force: Option<Rate>,
    pub scenario: Option<String>,
    /// What is wrong with it: no rate in force on the day asked.
    pub warning: Option<String>,
}

/// The rate in force on the day asked: the quoted percentage as the core
/// writes it, and its basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rate {
    pub quoted: Option<String>,
    pub basis: Option<String>,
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

/// Reads `series.review`.
pub fn review(reply: &Value) -> Result<Review, Unreadable> {
    let answer = Fields::of(REVIEW, String::new(), reply)?;
    let totals = answer.object("totals")?;
    Ok(Review {
        as_of: answer.date("as_of")?,
        rules: each(REVIEW, "rules", answer.list("rules")?, rule)?,
        what_if: each(REVIEW, "what_if", answer.list("what_if")?, |group| {
            Ok(WhatIfChanges {
                scenario_id: group.int("scenario_id")?,
                name: group.text("name")?,
                rules: each(REVIEW, &group.path("rules"), group.list("rules")?, rule)?,
                cancels: each(
                    REVIEW,
                    &group.path("cancels"),
                    group.list("cancels")?,
                    |c| {
                        Ok(Cancel {
                            id: c.int("id")?,
                            target_lineage_id: c.int("target_lineage_id")?,
                            target: c.text("target")?,
                            chain_len: c.opt_int("chain_len")?,
                            phrase: c.opt_text("phrase")?,
                        })
                    },
                )?,
            })
        })?,
        card_rules: each(REVIEW, "card_rules", answer.list("card_rules")?, |c| {
            Ok(CardRule {
                id: c.int("id")?,
                account_id: c.int("account_id")?,
                account: c.text("account")?,
                from_account_id: c.int("from_account_id")?,
                from_account: c.text("from_account")?,
                currency: c.opt_text("currency")?,
                amount_kind: c.text("amount_kind")?,
                fixed_minor: c.opt_int("fixed_minor")?,
                pct: c.opt_text("pct")?,
                floor_minor: c.opt_int("floor_minor")?,
                cap_minor: c.opt_int("cap_minor")?,
                level_payment_minor: c.opt_int("level_payment_minor")?,
                term_periods: c.opt_int("term_periods")?,
                interest_rule_id: c.opt_int("interest_rule_id")?,
                due_offset_days: c.opt_int("due_offset_days")?,
                rrule: c.text("rrule")?,
                phrase: c.text("phrase")?,
                dtstart: c.date("dtstart")?,
                until_on: c.opt_date("until_on")?,
                scenario_id: c.opt_int("scenario_id")?,
                scenario: c.opt_text("scenario")?,
                rule_error: c.opt_text("rule_error")?,
            })
        })?,
        interest_rules: each(
            REVIEW,
            "interest_rules",
            answer.list("interest_rules")?,
            |i| {
                Ok(InterestRule {
                    id: i.int("id")?,
                    account_id: i.int("account_id")?,
                    account: i.text("account")?,
                    counter_account: i.text("counter_account")?,
                    shape: i.text("shape")?,
                    accrues_on: i.text("accrues_on")?,
                    accrual_freq: i.text("accrual_freq")?,
                    capitalise_rrule: i.text("capitalise_rrule")?,
                    phrase: i.text("phrase")?,
                    capitalise_dtstart: i.date("capitalise_dtstart")?,
                    grace_period: i.flag("grace_period")?,
                    rate_in_force: i
                        .opt_object("rate_in_force")?
                        .map(|rate| -> Result<Rate, Unreadable> {
                            Ok(Rate {
                                quoted: rate.opt_text("quoted")?,
                                basis: rate.opt_text("basis")?,
                            })
                        })
                        .transpose()?,
                    scenario: i.opt_text("scenario")?,
                    warning: i.opt_text("warning")?,
                })
            },
        )?,
        totals: Totals {
            running: totals.int("running")?,
            not_started: totals.int("not_started")?,
            ended: totals.int("ended")?,
            what_if: totals.int("what_if")?,
            cancels: totals.int("cancels")?,
            changed: totals.int("changed")?,
            no_end: totals.int("no_end")?,
            card_rules: totals.int("card_rules")?,
            interest_rules: totals.int("interest_rules")?,
        },
        monthly: each(
            REVIEW,
            "monthly_by_currency",
            answer.list("monthly_by_currency")?,
            |m| {
                Ok(Monthly {
                    currency: m.text("currency")?,
                    out_minor: m.int("out_minor")?,
                    in_minor: m.int("in_minor")?,
                })
            },
        )?,
    })
}

/// One rule of `series.review`, of the book's own or of a what-if.
fn rule(r: &Fields<'_>) -> Result<Rule, Unreadable> {
    let current = r.object("current")?;
    let editable = r.object("editable")?;
    let year = r.object("next_12m")?;
    let recorded = r.object("recorded")?;
    let group = match r.text("group")?.as_str() {
        "running" => Group::Running,
        "not_started" => Group::NotStarted,
        "ended" => Group::Ended,
        other => return Err(r.wrong("group", &format!("is {other:?}, not a group"))),
    };
    let direction = match r.text("direction")?.as_str() {
        "out" => Direction::Out,
        "in" => Direction::In,
        "transfer" => Direction::Transfer,
        "other" => Direction::Other,
        other => return Err(r.wrong("direction", &format!("is {other:?}, not a direction"))),
    };
    let two_leg = match r.text("shape")?.as_str() {
        "two_leg" => true,
        "custom" => false,
        other => return Err(r.wrong("shape", &format!("is {other:?}, not a shape"))),
    };
    let slot = |s: &Fields<'_>| {
        Ok(Slot {
            series_id: s.int("series_id")?,
            occurrence_on: s.date("occurrence_on")?,
            value_on: s.date("value_on")?,
            amount_minor: s.int("amount_minor")?,
            moved: s.flag("moved")?,
            amended: s.flag("amended")?,
        })
    };
    Ok(Rule {
        lineage_id: r.int("lineage_id")?,
        scenario_id: r.opt_int("scenario_id")?,
        scenario: r.opt_text("scenario")?,
        group,
        description: r.text("description")?,
        currency: r.opt_text("currency")?,
        direction,
        two_leg,
        chain_len: r.opt_int("chain_len")?,
        current: Current {
            ids: current.ints("ids")?,
            chain_id: current.opt_int("chain_id")?,
            dtstart: current.date("dtstart")?,
            until_on: current.opt_date("until_on")?,
            rrule: current.text("rrule")?,
            phrase: current.text("phrase")?,
            weekend_rule: current.text("weekend_rule")?,
            first_slot: current.opt_date("first_slot")?,
            route: each(
                REVIEW,
                &current.path("route"),
                current.list("route")?,
                |v| {
                    Ok(Visit {
                        account_id: v.int("account_id")?,
                        name: v.text("name")?,
                        kind: v.opt_text("kind")?,
                        currency: v.opt_text("currency")?,
                        closed: v.flag("closed")?,
                        system: v.flag("system")?,
                    })
                },
            )?,
            hops: each(REVIEW, &current.path("hops"), current.list("hops")?, |h| {
                Ok(Hop {
                    id: h.int("id")?,
                    seq: h.int("seq")?,
                    amount_minor: h.opt_int("amount_minor")?,
                    primary_negative: h.flag("primary_negative")?,
                })
            })?,
            legs: current
                .list("legs")?
                .iter()
                .enumerate()
                .map(|(i, hop)| {
                    let at = format!("{}[{i}]", current.path("legs"));
                    let legs = hop.as_array().ok_or_else(|| Unreadable {
                        method: REVIEW,
                        why: format!("{at} is not a list"),
                    })?;
                    each(REVIEW, &at, legs, |l| {
                        Ok(Leg {
                            account_id: l.int("account_id")?,
                            name: l.text("name")?,
                            role: l.text("role")?,
                            amount_minor: l.int("amount_minor")?,
                        })
                    })
                })
                .collect::<Result<Vec<_>, _>>()?,
        },
        parts: each(REVIEW, &r.path("parts"), r.list("parts")?, |p| {
            Ok(Part {
                ids: p.ints("ids")?,
                dtstart: p.date("dtstart")?,
                until_on: p.opt_date("until_on")?,
                rrule: p.text("rrule")?,
                phrase: p.text("phrase")?,
                weekend_rule: p.text("weekend_rule")?,
                amounts: p.ints("amounts")?,
                route_names: p.texts("route_names")?,
                recorded: p.int("recorded")?,
                left_behind: each(
                    REVIEW,
                    &p.path("left_behind"),
                    p.list("left_behind")?,
                    |l| {
                        Ok(LeftBehind {
                            occurrence_on: l.date("occurrence_on")?,
                            action: l.text("action")?,
                            word: l.text("word")?,
                        })
                    },
                )?,
            })
        })?,
        editable: Editable {
            whole: editable.flag("whole")?,
            from: editable.flag("from")?,
            money: editable.flag("money")?,
            start: editable.flag("start")?,
            reason: editable.opt_text("reason")?,
        },
        next: each(REVIEW, &r.path("next"), r.list("next")?, slot)?,
        due: each(REVIEW, &r.path("due"), r.list("due")?, slot)?,
        next_12m: Year {
            count: year.int("count")?,
            total_minor: year.int("total_minor")?,
            monthly_minor: year.int("monthly_minor")?,
        },
        recorded: Recorded {
            count: recorded.int("count")?,
            last: recorded
                .opt_object("last")?
                .map(|last| -> Result<Paid, Unreadable> {
                    Ok(Paid {
                        txn_id: last.int("txn_id")?,
                        occurrence_on: last.date("occurrence_on")?,
                        occurred_on: last.date("occurred_on")?,
                        amount_minor: last.opt_int("amount_minor")?,
                    })
                })
                .transpose()?,
            ahead: each(
                REVIEW,
                &recorded.path("ahead"),
                recorded.list("ahead")?,
                |a| {
                    Ok(Ahead {
                        occurrence_on: a.date("occurrence_on")?,
                        occurred_on: a.date("occurred_on")?,
                        txn_ids: a.ints("txn_ids")?,
                    })
                },
            )?,
        },
        overrides: each(REVIEW, &r.path("overrides"), r.list("overrides")?, |o| {
            Ok(Adjustment {
                occurrence_on: o.date("occurrence_on")?,
                action: o.text("action")?,
                word: o.text("word")?,
                moved_to: o.opt_date("moved_to")?,
                amounts: o.opt_ints("amounts")?,
                description: o.opt_text("description")?,
                series_ids: o.ints("series_ids")?,
            })
        })?,
        stray: each(REVIEW, &r.path("stray"), r.list("stray")?, |s| {
            Ok(Stray {
                series_id: s.int("series_id")?,
                occurrence_on: s.date("occurrence_on")?,
                kind: s.text("kind")?,
            })
        })?,
        cancelled_in: each(
            REVIEW,
            &r.path("cancelled_in"),
            r.list("cancelled_in")?,
            |c| {
                Ok(CancelledIn {
                    scenario_id: c.int("scenario_id")?,
                    scenario: c.text("scenario")?,
                    cancel_id: c.int("cancel_id")?,
                })
            },
        )?,
        replaces: r
            .opt_object("replaces")?
            .map(|replaces| -> Result<Replaces, Unreadable> {
                Ok(Replaces {
                    lineage_id: replaces.int("lineage_id")?,
                    description: replaces.opt_text("description")?,
                })
            })
            .transpose()?,
        warnings: each(REVIEW, &r.path("warnings"), r.list("warnings")?, |w| {
            Ok(Warning {
                error: w.text("level")? == "error",
                text: w.text("text")?,
            })
        })?,
        rule_error: r.opt_text("rule_error")?,
    })
}

/// What a change to a rule did, or as a dry run would do: `series.revise`'s
/// answer (the core's `series_edit::revise`), which RuleImpact.qml shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub mode: Revised,
    /// What changes, by the core's names for the terms: "description",
    /// "rrule", "dtstart", "until_on", "weekend_rule", "route", "amounts".
    pub changed: Vec<String>,
    /// For a change from a date, the day the current terms end on
    /// (`ended.until_on`) and the day the new ones start (`created.dtstart`).
    pub ended: Option<NaiveDate>,
    pub created: Option<NaiveDate>,
    pub anchor: Option<Anchor>,
    /// What stands in the way of a save, or would but for a confirmation.
    pub blockers: Vec<Blocker>,
    pub refusal: Option<Refusal>,
    /// The earliest day a change from a date would do, when payments
    /// recorded stand in the way.
    pub suggest_from: Option<NaiveDate>,
    /// Adjustments that go with the new terms, that stay with the earlier
    /// ones, that a save removes, and older ones left where they are.
    pub carried: Vec<Moved>,
    pub left_behind: Vec<Moved>,
    pub dropped: Vec<Moved>,
    pub left_on_old_dates: Vec<Moved>,
    /// What falls after a new end.
    pub dormant: Vec<Dormant>,
    /// The adjusted dates that carried the old amount only because they
    /// were moved, which take the new one when they follow it, and those
    /// with an amount of their own.
    pub amends_follow: Vec<NaiveDate>,
    pub amends_keep: Vec<Kept>,
    /// The terms before and after.
    pub before: Terms,
    pub after: Terms,
    /// What the forecast gains, loses and reprices over the next twelve
    /// months; none when nothing changes.
    pub impact: Option<Impact>,
    /// The payments around where the change starts.
    pub seam: Vec<Seam>,
}

/// How a change is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revised {
    /// It changes nothing.
    Unchanged,
    /// The terms are corrected where they are.
    InPlace,
    /// The current terms end and new ones start from a date.
    Split,
}

/// Where a change from a date starts, and whether its rule is the one it
/// had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    pub rrule_unchanged: bool,
    pub from_on: NaiveDate,
    pub first_slot: NaiveDate,
}

/// What stands in the way of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocking {
    /// A payment recorded under the schedule it changes.
    Recorded,
    /// An adjustment the new schedule has no date for, which a save
    /// removes.
    Override,
    /// A payment that would fall due now.
    Due,
}

/// One of them, on its slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocker {
    pub kind: Blocking,
    pub occurrence_on: NaiveDate,
    /// The day its money moves, or moved.
    pub value_on: Option<NaiveDate>,
    /// The day a recorded payment was made.
    pub occurred_on: Option<NaiveDate>,
    /// What an adjustment did, "skipped", say, and where it moved to.
    pub word: Option<String>,
    pub moved_to: Option<NaiveDate>,
}

/// What the core refuses, as data, in a dry run: its code and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    pub message: String,
}

/// An adjustment on its slot, and what it did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub occurrence_on: NaiveDate,
    pub word: String,
    pub moved_to: Option<NaiveDate>,
}

/// A payment recorded, or an adjustment, after a new end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dormant {
    pub occurrence_on: NaiveDate,
    pub recorded: bool,
    pub word: Option<String>,
}

/// An adjusted date with an amount of its own, each hop's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub occurrence_on: NaiveDate,
    pub amounts: Vec<Option<Minor>>,
}

/// A rule's terms, as a change reports them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    pub description: String,
    pub rrule: String,
    pub phrase: String,
    pub dtstart: NaiveDate,
    pub until_on: Option<NaiveDate>,
    pub weekend_rule: String,
    pub route_names: Vec<String>,
    /// Each hop's amount, as a size.
    pub amounts: Vec<Minor>,
}

/// What the forecast of the rule gains, loses and reprices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    pub appears: Vec<Paying>,
    pub disappears: Vec<Paying>,
    pub changes: Vec<Repriced>,
    /// Why the stored rule does not expand, when it does not.
    pub before_error: Option<String>,
}

/// A hop's payment in the forecast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paying {
    /// Which hop, from 0.
    pub seq: i64,
    pub occurrence_on: NaiveDate,
    pub value_on: NaiveDate,
    pub amount_minor: Minor,
}

/// A hop's payment that moves or is repriced: its day and amount before and
/// after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repriced {
    pub seq: i64,
    pub occurrence_on: NaiveDate,
    pub before: (NaiveDate, Minor),
    pub after: (NaiveDate, Minor),
}

/// A payment around where a change starts: recorded, before it, or from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seam {
    pub value_on: NaiveDate,
    pub amount_minor: Option<Minor>,
    /// "recorded", "earlier", "new" or "current".
    pub state: String,
    /// Days since the one before.
    pub gap_days: Option<i64>,
}

/// What undoing a rule's latest change did, or as a dry run would do:
/// `series.undo_change`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undo {
    /// The end the earlier terms run on to, the change's: none for none.
    pub until_on: Option<NaiveDate>,
    /// Adjustments that go back to the earlier terms, and those lost.
    pub carried_back: Vec<Moved>,
    pub lost: Vec<Moved>,
    /// What would fall due now.
    pub blockers: Vec<Blocker>,
    pub refusal: Option<Refusal>,
    pub impact: Option<Impact>,
}

/// Reads `series.revise`.
pub fn revision(reply: &Value) -> Result<Revision, Unreadable> {
    let r = Fields::of(REVISE, String::new(), reply)?;
    let mode = match r.text("mode")?.as_str() {
        "unchanged" => Revised::Unchanged,
        "in_place" => Revised::InPlace,
        "split" => Revised::Split,
        other => return Err(r.wrong("mode", &format!("is {other:?}, not a mode"))),
    };
    let amends = r.object("amends")?;
    Ok(Revision {
        mode,
        changed: r.texts("changed")?,
        ended: r
            .opt_object("ended")?
            .map(|ended| ended.date("until_on"))
            .transpose()?,
        created: r
            .opt_object("created")?
            .map(|created| created.date("dtstart"))
            .transpose()?,
        anchor: r
            .opt_object("anchor")?
            .map(|a| -> Result<Anchor, Unreadable> {
                Ok(Anchor {
                    rrule_unchanged: a.flag("rrule_unchanged")?,
                    from_on: a.date("from_on")?,
                    first_slot: a.date("first_slot")?,
                })
            })
            .transpose()?,
        blockers: blockers(REVISE, &r)?,
        refusal: refusal(&r)?,
        suggest_from: r.opt_date("suggest_from")?,
        carried: moved(REVISE, &r, "carried")?,
        left_behind: moved(REVISE, &r, "left_behind")?,
        dropped: moved(REVISE, &r, "dropped")?,
        left_on_old_dates: moved(REVISE, &r, "left_on_old_dates")?,
        dormant: each(REVISE, &r.path("dormant"), r.list("dormant")?, |d| {
            Ok(Dormant {
                occurrence_on: d.date("occurrence_on")?,
                recorded: d.text("kind")? == "recorded",
                word: d.opt_text("word")?,
            })
        })?,
        amends_follow: each(
            REVISE,
            &amends.path("follow"),
            amends.list("follow")?,
            |f| f.date("occurrence_on"),
        )?,
        amends_keep: each(REVISE, &amends.path("keep"), amends.list("keep")?, |k| {
            Ok(Kept {
                occurrence_on: k.date("occurrence_on")?,
                amounts: k.opt_ints("amounts")?,
            })
        })?,
        before: terms(&r.object("before")?)?,
        after: terms(&r.object("after")?)?,
        impact: impact(&r)?,
        seam: each(REVISE, &r.path("seam"), r.list("seam")?, |s| {
            Ok(Seam {
                value_on: s.date("value_on")?,
                amount_minor: s.opt_int("amount_minor")?,
                state: s.text("state")?,
                gap_days: s.opt_int("gap_days")?,
            })
        })?,
    })
}

/// Reads `series.undo_change`.
pub fn undo(reply: &Value) -> Result<Undo, Unreadable> {
    let u = Fields::of(UNDO, String::new(), reply)?;
    Ok(Undo {
        until_on: u.object("restored")?.opt_date("until_on")?,
        carried_back: moved(UNDO, &u, "carried_back")?,
        lost: moved(UNDO, &u, "lost")?,
        blockers: blockers(UNDO, &u)?,
        refusal: refusal(&u)?,
        impact: impact(&u)?,
    })
}

/// A change's blockers.
fn blockers(method: &'static str, r: &Fields<'_>) -> Result<Vec<Blocker>, Unreadable> {
    each(method, &r.path("blockers"), r.list("blockers")?, |b| {
        let kind = match b.text("kind")?.as_str() {
            "recorded" => Blocking::Recorded,
            "override" => Blocking::Override,
            "due" => Blocking::Due,
            other => return Err(b.wrong("kind", &format!("is {other:?}, not a blocker"))),
        };
        Ok(Blocker {
            kind,
            occurrence_on: b.date("occurrence_on")?,
            value_on: b.opt_date("value_on")?,
            occurred_on: b.opt_date("occurred_on")?,
            word: b.opt_text("word")?,
            moved_to: b.opt_date("moved_to")?,
        })
    })
}

/// A change's refusal, as data.
fn refusal(r: &Fields<'_>) -> Result<Option<Refusal>, Unreadable> {
    r.opt_object("refusal")?
        .map(|refusal| -> Result<Refusal, Unreadable> {
            Ok(Refusal {
                code: refusal.text("code")?,
                message: refusal.text("message")?,
            })
        })
        .transpose()
}

/// A change's adjustments under `name`.
fn moved(method: &'static str, r: &Fields<'_>, name: &str) -> Result<Vec<Moved>, Unreadable> {
    each(method, &r.path(name), r.list(name)?, |m| {
        Ok(Moved {
            occurrence_on: m.date("occurrence_on")?,
            word: m.text("word")?,
            moved_to: m.opt_date("moved_to")?,
        })
    })
}

/// A change's terms (`terms_json`).
fn terms(t: &Fields<'_>) -> Result<Terms, Unreadable> {
    Ok(Terms {
        description: t.text("description")?,
        rrule: t.text("rrule")?,
        phrase: t.text("phrase")?,
        dtstart: t.date("dtstart")?,
        until_on: t.opt_date("until_on")?,
        weekend_rule: t.text("weekend_rule")?,
        route_names: t.texts("route_names")?,
        amounts: t.ints("amounts")?,
    })
}

/// A change's impact, which is null when nothing changes.
fn impact(r: &Fields<'_>) -> Result<Option<Impact>, Unreadable> {
    let Some(i) = r.opt_object("impact")? else {
        return Ok(None);
    };
    let method = i.method;
    let paying = |p: &Fields<'_>| {
        Ok(Paying {
            seq: p.int("seq")?,
            occurrence_on: p.date("occurrence_on")?,
            value_on: p.date("value_on")?,
            amount_minor: p.int("amount_minor")?,
        })
    };
    let at = |p: &Fields<'_>| -> Result<(NaiveDate, Minor), Unreadable> {
        Ok((p.date("value_on")?, p.int("amount_minor")?))
    };
    Ok(Some(Impact {
        appears: each(method, &i.path("appears"), i.list("appears")?, paying)?,
        disappears: each(method, &i.path("disappears"), i.list("disappears")?, paying)?,
        changes: each(method, &i.path("changes"), i.list("changes")?, |c| {
            Ok(Repriced {
                seq: c.int("seq")?,
                occurrence_on: c.date("occurrence_on")?,
                before: at(&c.object("before")?)?,
                after: at(&c.object("after")?)?,
            })
        })?,
        before_error: i.opt_text("before_error")?,
    }))
}

/// A page of `txn.browse` (the core's `entry::browse`): the payments asked
/// for, newest first, and how many match in all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Browsed {
    pub rows: Vec<Txn>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

/// A payment as the register lists it (the core's `entry::summarise`): its
/// words, its legs, and how many links it has to other payments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Txn {
    pub id: i64,
    pub occurred_on: NaiveDate,
    pub description: String,
    pub payee: Option<String>,
    pub source: String,
    pub links: i64,
    pub postings: Vec<Posting>,
}

/// A leg of a payment: the account it is on, with the account's kind,
/// which is `conversion` for a conversion's own legs, and the amount, below
/// zero where the money left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posting {
    pub account_id: i64,
    pub account: String,
    pub kind: String,
    pub currency: String,
    pub amount_minor: Minor,
}

/// What `txn.update` and `txn.get` answer: the payment as it is stored
/// (the core's `entry::get`), as far as the register reads it. It has no
/// count of links: an update does not change them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    pub id: i64,
    pub occurred_on: NaiveDate,
    pub description: String,
    pub payee: Option<String>,
    pub postings: Vec<Posting>,
}

/// What `txn.context` answers (the core's `entry::context`): each account
/// a payment touched, but a conversion's own, with its balance just
/// before the payment and just after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TxnContext {
    pub id: i64,
    pub occurred_on: NaiveDate,
    pub legs: Vec<Touched>,
}

/// One account of a [`TxnContext`]: what the payment moved on it, and its
/// balance either side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched {
    pub account_id: i64,
    pub account: String,
    pub kind: String,
    pub currency: String,
    pub amount_minor: Minor,
    pub before_minor: Minor,
    pub after_minor: Minor,
}

/// Reads `txn.browse`.
pub fn browse(reply: &Value) -> Result<Browsed, Unreadable> {
    let answer = Fields::of(BROWSE, String::new(), reply)?;
    Ok(Browsed {
        rows: each(BROWSE, "rows", answer.list("rows")?, |row| txn(BROWSE, row))?,
        total: answer.int("total")?,
        offset: answer.int("offset")?,
        limit: answer.int("limit")?,
    })
}

/// A payment as the core summarises one for a list (`entry::summarise`),
/// in `txn.browse`'s rows and `link.chain`'s nodes.
fn txn(method: &'static str, row: &Fields<'_>) -> Result<Txn, Unreadable> {
    Ok(Txn {
        id: row.int("id")?,
        occurred_on: row.date("occurred_on")?,
        description: row.text("description")?,
        payee: row.opt_text("payee")?,
        source: row.text("source")?,
        links: row.int("links")?,
        postings: postings(method, row)?,
    })
}

/// What `link.chain` answers (the core's `link::chain`): the payment asked
/// for and every payment linked to it, however far, the links between
/// them, and what the thread left on each account. `truncated` says that
/// the core stopped at its most payments, 200, before the end of the
/// thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub root: i64,
    pub nodes: Vec<Member>,
    pub edges: Vec<Edge>,
    pub residual: Vec<Residual>,
    pub truncated: bool,
}

/// A payment of a [`Chain`]: as the register lists it, how many links it
/// is from the one asked for, and whether it is that one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub txn: Txn,
    pub depth: Option<i64>,
    pub is_root: bool,
}

/// A link of a [`Chain`], from one payment to another as it was made,
/// older to newer by "Link N", with what was noted of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: i64,
    pub to: i64,
    pub note: Option<String>,
}

/// What a [`Chain`] left on an account in a currency, all its payments
/// counted, where that is not zero: an account the money passed straight
/// through is not one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Residual {
    pub account: String,
    pub kind: String,
    pub currency: String,
    pub amount_minor: Minor,
}

/// Reads `link.chain`.
pub fn chain(reply: &Value) -> Result<Chain, Unreadable> {
    let answer = Fields::of(CHAIN, String::new(), reply)?;
    Ok(Chain {
        root: answer.int("root")?,
        nodes: each(CHAIN, "nodes", answer.list("nodes")?, |node| {
            Ok(Member {
                txn: txn(CHAIN, node)?,
                depth: node.opt_int("depth")?,
                is_root: node.flag("is_root")?,
            })
        })?,
        edges: each(CHAIN, "edges", answer.list("edges")?, |edge| {
            Ok(Edge {
                from: edge.int("from")?,
                to: edge.int("to")?,
                note: edge.opt_text("note")?,
            })
        })?,
        residual: each(CHAIN, "residual", answer.list("residual")?, |left| {
            Ok(Residual {
                account: left.text("account")?,
                kind: left.text("kind")?,
                currency: left.text("currency")?,
                amount_minor: left.int("amount_minor")?,
            })
        })?,
        truncated: answer.flag("truncated")?,
    })
}

/// `link.graph`'s answer (the core's `link::graph`): the newest payments
/// of a window as a graph of visits to accounts. Each payment is an arrow
/// from the visit its money left to the visit it arrived at, one for each
/// leg it arrived by; income and expense accounts are one shared node
/// each; and a link between two payments that touch the same account fuses
/// their two visits into one node. Opening balances are left out.
/// `payments` is how many payments are drawn, the newest of `total` in the
/// window (GraphPanel.qml:142-143).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub links: Vec<GraphLink>,
    pub payments: i64,
    pub total: i64,
}

/// A node of a [`Graph`], at its index: a visit to an account, or an
/// income or expense account (`shared`), with the payments that touch it,
/// in the order of their ids, and how many of its arrows come in and go
/// out (`in` and `out` in the core's words).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphNode {
    pub account_id: i64,
    pub account: String,
    pub kind: String,
    pub currency: String,
    pub shared: bool,
    pub txn_ids: Vec<i64>,
    pub inbound: i64,
    pub outbound: i64,
}

/// An arrow of a [`Graph`]: payment `txn_id`, from node `from` to node
/// `to`, by index, and what moved along it. A conversion's arrow arrives
/// in another currency, `to_currency`, with `to_minor` of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphEdge {
    pub txn_id: i64,
    pub from: usize,
    pub to: usize,
    pub occurred_on: NaiveDate,
    pub description: String,
    pub amount_minor: Minor,
    pub currency: String,
    /// How many links the payment has, to payments drawn or not.
    pub links: i64,
    pub to_currency: Option<String>,
    pub to_minor: Option<Minor>,
}

/// A link between two payments of a [`Graph`], as it was made. One whose
/// payments touch an account in common fused a visit (`shared`); one whose
/// payments touch none fused nothing, and is drawn between the visit the
/// earlier one arrived at and the one the later left from, `from_node` and
/// `to_node`, by index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphLink {
    pub from_txn: i64,
    pub to_txn: i64,
    pub note: Option<String>,
    pub shared: bool,
    pub from_node: Option<usize>,
    pub to_node: Option<usize>,
}

/// Reads `link.graph`. A node's `id` is its index, and every index an
/// arrow or a link gives is that of a node in the answer.
pub fn graph(reply: &Value) -> Result<Graph, Unreadable> {
    let answer = Fields::of(GRAPH, String::new(), reply)?;
    let nodes = each(GRAPH, "nodes", answer.list("nodes")?, |node| {
        Ok((
            node.int("id")?,
            GraphNode {
                account_id: node.int("account_id")?,
                account: node.text("account")?,
                kind: node.text("kind")?,
                currency: node.text("currency")?,
                shared: node.flag("shared")?,
                txn_ids: node.ints("txn_ids")?,
                inbound: node.int("in")?,
                outbound: node.int("out")?,
            },
        ))
    })?;
    if let Some(at) = (0..nodes.len()).find(|&i| i64::try_from(i).ok() != Some(nodes[i].0)) {
        return Err(Unreadable {
            method: GRAPH,
            why: format!("nodes[{at}].id is not {at}"),
        });
    }
    let count = nodes.len();
    let edges = each(GRAPH, "edges", answer.list("edges")?, |edge| {
        Ok(GraphEdge {
            txn_id: edge.int("txn_id")?,
            from: edge.node("from", count)?,
            to: edge.node("to", count)?,
            occurred_on: edge.date("occurred_on")?,
            description: edge.text("description")?,
            amount_minor: edge.int("amount_minor")?,
            currency: edge.text("currency")?,
            links: edge.int("links")?,
            to_currency: edge.opt_text("to_currency")?,
            to_minor: edge.opt_int("to_minor")?,
        })
    })?;
    let links = each(GRAPH, "links", answer.list("links")?, |link| {
        Ok(GraphLink {
            from_txn: link.int("from_txn")?,
            to_txn: link.int("to_txn")?,
            note: link.opt_text("note")?,
            shared: link.flag("shared")?,
            from_node: link.opt_node("from_node", count)?,
            to_node: link.opt_node("to_node", count)?,
        })
    })?;
    Ok(Graph {
        nodes: nodes.into_iter().map(|(_, node)| node).collect(),
        edges,
        links,
        payments: answer.int("payments")?,
        total: answer.int("total")?,
    })
}

/// Reads `txn.update`'s answer.
pub fn stored(reply: &Value) -> Result<Stored, Unreadable> {
    stored_by(UPDATE, reply)
}

/// Reads `txn.get`'s answer.
pub fn got(reply: &Value) -> Result<Stored, Unreadable> {
    stored_by(GET, reply)
}

/// The payment as `method` answered it, stored.
fn stored_by(method: &'static str, reply: &Value) -> Result<Stored, Unreadable> {
    let answer = Fields::of(method, String::new(), reply)?;
    Ok(Stored {
        id: answer.int("id")?,
        occurred_on: answer.date("occurred_on")?,
        description: answer.text("description")?,
        payee: answer.opt_text("payee")?,
        postings: postings(method, &answer)?,
    })
}

/// The legs of a payment, in the order the core wrote them.
fn postings(method: &'static str, row: &Fields<'_>) -> Result<Vec<Posting>, Unreadable> {
    each(method, &row.path("postings"), row.list("postings")?, |leg| {
        Ok(Posting {
            account_id: leg.int("account_id")?,
            account: leg.text("account")?,
            kind: leg.text("kind")?,
            currency: leg.text("currency")?,
            amount_minor: leg.int("amount_minor")?,
        })
    })
}

/// Reads `txn.context`.
pub fn context(reply: &Value) -> Result<TxnContext, Unreadable> {
    let answer = Fields::of(CONTEXT, String::new(), reply)?;
    Ok(TxnContext {
        id: answer.int("id")?,
        occurred_on: answer.date("occurred_on")?,
        legs: each(CONTEXT, "legs", answer.list("legs")?, |leg| {
            Ok(Touched {
                account_id: leg.int("account_id")?,
                account: leg.text("account")?,
                kind: leg.text("kind")?,
                currency: leg.text("currency")?,
                amount_minor: leg.int("amount_minor")?,
                before_minor: leg.int("before_minor")?,
                after_minor: leg.int("after_minor")?,
            })
        })?,
    })
}

/// Reads what the core answers once it has written a file: where it went,
/// as it wrote it (`written`). `export.snapshot` answers so, and
/// `analysis.brief` given a path (modules/ExportPanel.qml:230,
/// modules/AnalysisPanel.qml:99).
pub fn written(method: &'static str, reply: &Value) -> Result<String, Unreadable> {
    Fields::of(method, String::new(), reply)?.text("written")
}

/// Reads what `export.bundle` and `export.csv` answer given a path: where
/// the copy went, and how many ledger lines (`lines`) or rows (`rows`) are
/// in it, `count` (modules/ExportPanel.qml:301-306).
pub fn copied(
    method: &'static str,
    count: &str,
    reply: &Value,
) -> Result<(String, i64), Unreadable> {
    let answer = Fields::of(method, String::new(), reply)?;
    Ok((answer.text("written")?, answer.int(count)?))
}

/// One of the book's import profiles (`import.profiles`, the core's
/// lib.rs): how one bank's file is read, which the import tab matches a
/// file to by its headers (modules/ImportPanel.qml:62-71).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportProfile {
    pub id: i64,
    pub name: String,
    pub date_format: String,
    /// Which column is read as what; none when the profile's stored
    /// mapping is not JSON (the core answers null then).
    pub mapping: Option<ColumnMap>,
    /// The account a file read by it is a statement of.
    pub account_id: Option<i64>,
    /// The currency its amounts are read in, at that currency's scale
    /// (the core's `importer::stage`): the account's, unless it was made
    /// with another.
    pub currency: String,
}

/// The columns of a profile's mapping that the import tab sets or matches
/// a file by, each a column's header (the core's `importer::Mapping`):
/// the date, a signed amount or money coming in, and the description. The
/// others are passed over.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnMap {
    pub date: Option<String>,
    pub amount: Option<String>,
    pub money_in: Option<String>,
    pub description: Option<String>,
}

/// What `import.peek` answers: a file's headers, trimmed, its first rows
/// (three at most) as they are written, and how many lines follow the
/// headers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peeked {
    pub headers: Vec<String>,
    pub sample: Vec<Vec<String>>,
    pub total_lines: i64,
}

/// What `import.stage` answers: the batch the file was read into, and how
/// many of its rows were read, are new, are in the book already and could
/// not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Staged {
    pub batch_id: i64,
    pub rows: i64,
    pub new: i64,
    pub duplicates: i64,
    pub errors: i64,
}

/// One row of a batch (`import.rows`, the core's `importer::rows`), in the
/// file's order. `state` is the core's: "new", "duplicate", "error",
/// "matched" or "committed" here. It has no currency: its amount is at the
/// scale of its profile's ([`ImportProfile::currency`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportRow {
    pub id: i64,
    pub line_no: i64,
    pub occurred_on: Option<NaiveDate>,
    pub description: String,
    pub amount_minor: Option<Minor>,
    pub state: String,
    pub accepted: bool,
    pub far_account_id: Option<i64>,
    pub far_account: Option<String>,
    pub error: Option<String>,
}

/// What `import.commit` answers: the payments it made, and the rows it
/// found in the book already as it wrote, which it left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportCommitted {
    pub created: i64,
    pub duplicates: i64,
}

/// Reads `import.profiles`.
pub fn import_profiles(reply: &Value) -> Result<Vec<ImportProfile>, Unreadable> {
    each(
        IMPORT_PROFILES,
        "",
        list(IMPORT_PROFILES, reply)?,
        |profile| {
            Ok(ImportProfile {
                id: profile.int("id")?,
                name: profile.text("name")?,
                date_format: profile.text("date_format")?,
                mapping: profile
                    .opt_object("mapping")?
                    .map(|mapping| {
                        Ok(ColumnMap {
                            date: mapping.opt_text("date")?,
                            amount: mapping.opt_text("amount")?,
                            money_in: mapping.opt_text("money_in")?,
                            description: mapping.opt_text("description")?,
                        })
                    })
                    .transpose()?,
                account_id: profile.opt_int("account_id")?,
                currency: profile.text("currency")?,
            })
        },
    )
}

/// Reads `import.peek`.
pub fn peeked(reply: &Value) -> Result<Peeked, Unreadable> {
    let answer = Fields::of(PEEK, String::new(), reply)?;
    let sample = answer
        .list("sample")?
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let at = format!("sample[{i}]");
            let cells = row
                .as_array()
                .ok_or_else(|| answer.wrong(&at, "is not a list"))?;
            cells
                .iter()
                .enumerate()
                .map(|(j, cell)| {
                    cell.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| answer.wrong(&format!("{at}[{j}]"), "is not text"))
                })
                .collect()
        })
        .collect::<Result<_, _>>()?;
    Ok(Peeked {
        headers: answer.texts("headers")?,
        sample,
        total_lines: answer.int("total_lines")?,
    })
}

/// Reads what `import.create_profile` answers: the new profile's id.
pub fn profile_made(reply: &Value) -> Result<i64, Unreadable> {
    Fields::of(CREATE_PROFILE, String::new(), reply)?.int("id")
}

/// Reads `import.stage`.
pub fn staged(reply: &Value) -> Result<Staged, Unreadable> {
    let answer = Fields::of(STAGE, String::new(), reply)?;
    Ok(Staged {
        batch_id: answer.int("batch_id")?,
        rows: answer.int("rows")?,
        new: answer.int("new")?,
        duplicates: answer.int("duplicates")?,
        errors: answer.int("errors")?,
    })
}

/// Reads what `import.categorise` answers: how many rows the import rules
/// filed.
pub fn categorised(reply: &Value) -> Result<i64, Unreadable> {
    Fields::of(CATEGORISE, String::new(), reply)?.int("matched")
}

/// Reads `import.rows`.
pub fn import_rows(reply: &Value) -> Result<Vec<ImportRow>, Unreadable> {
    each(IMPORT_ROWS, "", list(IMPORT_ROWS, reply)?, |row| {
        Ok(ImportRow {
            id: row.int("id")?,
            line_no: row.int("line_no")?,
            occurred_on: row.opt_date("occurred_on")?,
            description: row.text("description")?,
            amount_minor: row.opt_int("amount_minor")?,
            state: row.text("state")?,
            accepted: row.flag("accepted")?,
            far_account_id: row.opt_int("far_account_id")?,
            far_account: row.opt_text("far_account")?,
            error: row.opt_text("error")?,
        })
    })
}

/// Reads what `import.set_row` answers: the row's id.
pub fn row_set(reply: &Value) -> Result<i64, Unreadable> {
    Fields::of(SET_ROW, String::new(), reply)?.int("id")
}

/// Reads `import.commit`.
pub fn import_committed(reply: &Value) -> Result<ImportCommitted, Unreadable> {
    let answer = Fields::of(IMPORT_COMMIT, String::new(), reply)?;
    Ok(ImportCommitted {
        created: answer.int("created")?,
        duplicates: answer.int("duplicates")?,
    })
}

/// Reads what `import.revert` answers: how many payments it removed.
pub fn import_reverted(reply: &Value) -> Result<i64, Unreadable> {
    Fields::of(IMPORT_REVERT, String::new(), reply)?.int("removed")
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

    /// The index of one of the `count` nodes of an answer, as the graph's
    /// arrows and links give their ends.
    fn node(&self, name: &str, count: usize) -> Result<usize, Unreadable> {
        usize::try_from(self.int(name)?)
            .ok()
            .filter(|&at| at < count)
            .ok_or_else(|| self.wrong(name, &format!("is not one of the {count} nodes")))
    }

    /// The same, of an end that may be null or absent.
    fn opt_node(&self, name: &str, count: usize) -> Result<Option<usize>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(_) => self.node(name, count).map(Some),
        }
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

    /// The same, of an object that may be null or absent.
    fn opt_object(&self, name: &str) -> Result<Option<Fields<'a>>, Unreadable> {
        match self.fields.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => Fields::of(self.method, self.path(name), value).map(Some),
        }
    }

    /// A list of whole numbers, as ids and amounts are listed.
    fn ints(&self, name: &str) -> Result<Vec<i64>, Unreadable> {
        self.list(name)?
            .iter()
            .enumerate()
            .map(|(i, item)| {
                item.as_i64().ok_or_else(|| {
                    self.wrong(
                        &format!("{name}[{i}]"),
                        "is not a whole number in i64's range",
                    )
                })
            })
            .collect()
    }

    /// The same, any of which may be null.
    fn opt_ints(&self, name: &str) -> Result<Vec<Option<i64>>, Unreadable> {
        self.list(name)?
            .iter()
            .enumerate()
            .map(|(i, item)| match item {
                Value::Null => Ok(None),
                item => item.as_i64().map(Some).ok_or_else(|| {
                    self.wrong(
                        &format!("{name}[{i}]"),
                        "is not a whole number in i64's range",
                    )
                }),
            })
            .collect()
    }

    /// A list of texts.
    fn texts(&self, name: &str) -> Result<Vec<String>, Unreadable> {
        self.list(name)?
            .iter()
            .enumerate()
            .map(|(i, item)| {
                item.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| self.wrong(&format!("{name}[{i}]"), "is not text"))
            })
            .collect()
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
