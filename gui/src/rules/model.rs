//! What the rules panel makes of `series.review` (modules/RulesPanel.qml):
//! which filter shows what and with what count, what a search finds and
//! which first, the list's groups and rows in their order, each line of a
//! row, of the head and of the card under the pointer, in their words and
//! tones, what "series.end" is sent and what is said once it is done.
//! Nothing here draws or asks the core.
//!
//! An amount is written as the QML's `money` wrote one (:148-150): its
//! size, at its currency's scale, with no sign and no code; a rule with no
//! currency of its own is written at the scale of none, as the QML's was.
//! Every date is the window's, 7/12/2026, and a day and a month alone are
//! 7/12, as the QML's `dmy` and `dm` wrote them (:130-137).

use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::rank::{Found, Query, ranked};
use crate::model::reply::{
    Cancel, CardRule, Direction, Group, InterestRule, Monthly, Part, Review, Rule, Totals,
};
use crate::model::rule::Weekend;
use crate::today::iso;
use chrono::{Datelike, NaiveDate};
use minka_ledger::money::Minor;
use serde_json::{Value, json};

/// What ends a rule (:348).
pub const END_METHOD: &str = "series.end";

/// The head's search field (:400-406) and its other button (:407-413).
pub const SEARCH_LABEL: &str = "search";
pub const SEARCH_HINT: &str = "name, account, schedule";
pub const NEW: &str = "+ new";
/// What the panel says while the book has no recurring payment (:460-466).
pub const NONE_YET: &str = "no recurring payments yet — “+ new” makes one";
/// What it says when the rule asked from UPCOMING is not in the book (:71).
pub const GONE: &str = "that payment's rule is not in the book any more";
/// A row's buttons (:700, :706), and what the close icon in the place of
/// "end" is called while its chooser is open, where the QML's read "×".
pub const EDIT: &str = "edit";
pub const END: &str = "end";
pub const CLOSE_END: &str = "close";
/// The end chooser's buttons (:750, :758); its field is labelled
/// `kit::schedule::LAST_PAYMENT` (:741).
pub const END_ON: &str = "end on that date";
pub const NO_END: &str = "no end";
/// The second line of a card's or a loan's rule (:560, :562).
pub const READ_ONLY_CARD: &str = "read-only: nothing in the app edits card and loan rules yet";
pub const READ_ONLY_INTEREST: &str = "read-only: nothing in the app edits interest rules yet";
/// The group headers' words (:272, :278, :287, :295).
pub const LIVE: &str = "RUNNING AND NOT YET STARTED";
pub const ENDED: &str = "ENDED";
pub const WHAT_IF: &str = "WHAT-IF";
pub const CARDS: &str = "CARD AND LOAN RULES · read-only";
/// Between the parts of a line made of several (:181, :194, :202).
pub const APART: &str = "  ·  ";

/// What the list shows (`filterKey`, :39, :425-431).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    NoEnd,
    Changed,
    Ended,
    WhatIf,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Filter::All,
        Filter::NoEnd,
        Filter::Changed,
        Filter::Ended,
        Filter::WhatIf,
    ];

    /// Its chip's word (:426-430).
    pub fn word(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::NoEnd => "no end date",
            Filter::Changed => "changed",
            Filter::Ended => "ended",
            Filter::WhatIf => "what-if",
        }
    }

    /// How many the review counts for it (`countOf`, :253-259): what has
    /// no end, what was changed from a date and what has ended, of the
    /// book's own rules, and the what-ifs' rules and cancels together.
    /// None for "all", whose chip says no count.
    pub fn count(self, totals: &Totals) -> Option<i64> {
        match self {
            Filter::All => None,
            Filter::NoEnd => Some(totals.no_end),
            Filter::Changed => Some(totals.changed),
            Filter::Ended => Some(totals.ended),
            Filter::WhatIf => Some(totals.what_if + totals.cancels),
        }
    }

    /// Its chip's label: its word and its count, 0 until the book has
    /// answered (:435).
    pub fn label(self, totals: Option<&Totals>) -> String {
        if self == Filter::All {
            return self.word().to_owned();
        }
        let count = totals.and_then(|totals| self.count(totals)).unwrap_or(0);
        format!("{} {count}", self.word())
    }
}

/// Whether `rule` shows under `filter` (`matches`, :237-244): with no end,
/// a rule of the book's own that has not ended and has no end date;
/// changed, one of more than one part; ended, one that has ended.
pub fn shows(rule: &Rule, filter: Filter) -> bool {
    match filter {
        Filter::NoEnd => {
            rule.group != Group::Ended
                && rule.current.until_on.is_none()
                && rule.scenario_id.is_none()
        }
        Filter::Changed => rule.parts.len() >= 2,
        Filter::Ended => rule.group == Group::Ended,
        Filter::All | Filter::WhatIf => true,
    }
}

/// How well `rule` matches `query`, which is not empty, as a tier, best
/// first, or none when it does not (`matches`, :245-251). The search
/// finds what the QML's found: the query anywhere in the rule's name, its
/// schedule in words and as a rule, and the names of the accounts it
/// visits and of its legs', one after the other. Where the QML only
/// filtered, here what matches better comes first (Sophie's pick,
/// 9/12/2026): 0, its name is the query or starts with it; 1, a later word
/// of its name starts with it; 2, the name of an account it visits, on its
/// route or on its legs, is it, starts with it or has a word that starts
/// with it; 3, a word of its schedule, in words or as a rule, starts with
/// it; 4, it is found elsewhere, inside a word or across two. So "rent"
/// finds the rent first, and the rules paid from Current last.
pub fn found(rule: &Rule, query: &Query) -> Option<usize> {
    let starts_a_word = |text: &str| query.found_in(text).is_some_and(Found::starts_a_word);
    match query.found_in(&rule.description) {
        Some(Found::Whole | Found::Start) => return Some(0),
        Some(Found::Word) => return Some(1),
        _ => {}
    }
    let route: Vec<&str> = rule
        .current
        .route
        .iter()
        .map(|visit| visit.name.as_str())
        .collect();
    let legs: Vec<&str> = rule
        .current
        .legs
        .iter()
        .flatten()
        .map(|leg| leg.name.as_str())
        .collect();
    if route.iter().chain(&legs).any(|name| starts_a_word(name)) {
        return Some(2);
    }
    if starts_a_word(&rule.current.phrase) || starts_a_word(&rule.current.rrule) {
        return Some(3);
    }
    let hay = [
        rule.description.as_str(),
        &rule.current.phrase,
        &rule.current.rrule,
        &route.join(" "),
        &legs.join(" "),
    ]
    .join(" ");
    query.found_in(&hay).map(|_| 4)
}

/// Of `rules`, a group of the list, those that show under `filter` and
/// match `query`, best first ([`found`]), each tier in the group's own
/// order; with nothing searched for, all that show, in that order.
fn sought<'a>(
    rules: impl IntoIterator<Item = &'a Rule>,
    filter: Filter,
    query: &Query,
) -> Vec<&'a Rule> {
    let shown = rules.into_iter().filter(|rule| shows(rule, filter));
    ranked(shown, |rule| {
        if query.is_empty() {
            Some(0)
        } else {
            found(rule, query)
        }
    })
}

/// One line of the list (`rows`, :261-302).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// A group's header, in `purple` for a what-if's. The ended rules'
    /// shows and hides them while it `toggles`, with whether they show,
    /// which an arrow after it says, where the QML ended its words with "▸"
    /// or "▾" (:278): the window's fonts have neither.
    Header {
        key: String,
        text: String,
        toggles: Option<bool>,
        what_if: bool,
    },
    /// A rule, of the book's own or of a what-if.
    Rule(Box<RuleRow>),
    /// A what-if's cancel of one of the book's own rules.
    Cancel { key: String, text: String },
    /// A card's or a loan's rule, or an interest rule: what it is, and
    /// under it that nothing edits it, or what is wrong with it.
    Fixed {
        key: String,
        line: String,
        note: String,
        warned: bool,
    },
}

impl Item {
    /// What it is known by in the list: "h-live", "h-ended" and "h-w" and
    /// a scenario's id for a header, "r" and a lineage for a rule of the
    /// book's own and "w" for a what-if's, "c" and an id for a cancel, "p"
    /// for a card's or a loan's payment rule and "i" for an interest rule
    /// (:272-299).
    pub fn key(&self) -> &str {
        match self {
            Item::Header { key, .. } | Item::Cancel { key, .. } | Item::Fixed { key, .. } => key,
            Item::Rule(row) => &row.key,
        }
    }
}

/// A rule's row: the rule, and each of its lines as the QML's delegate
/// wrote it (:572-718).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRow {
    pub key: String,
    pub rule: Rule,
    /// Beside its name: its badges, and that its legs are its own
    /// (:608-616).
    pub badges: String,
    pub custom: bool,
    /// Where its money goes and when (:618-630).
    pub schedule: String,
    /// What is next and what was recorded, in monospace (:634-640).
    pub history: String,
    /// What is due and what is wrong (:641-648).
    pub warning: String,
    /// Its first hop's amount and currency (:659-668).
    pub amount: String,
    /// What that comes to a month, while it pays in the next twelve
    /// (:669-678).
    pub monthly: Option<String>,
    /// Its end (:679-687).
    pub end: String,
    pub end_tone: EndTone,
    /// The day before its next payment, while that is not before its
    /// newest part starts: the end chooser's first button (:727-737).
    pub before_next: Option<NaiveDate>,
}

/// How a rule's end is written (:683-684): `warnAmber` while it has none,
/// `textFaint` once it has ended, `text` otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndTone {
    NoEnd,
    Ended,
    Ends,
}

/// The list's lines for `review`, under `filter` and `search`, the ended
/// rules shown or not as `show_ended` says (`buildRows`, :262-302). Unless
/// the what-ifs are asked for, the book's own rules that have not ended,
/// under their header, but for "ended", and then those that have, under a
/// header that shows and hides them, open whatever `show_ended` says for
/// "ended". For "all" and "what-if", each what-if under its own header,
/// purple, with its rules and its cancels; for "all", the card and loan
/// rules last, under theirs. A what-if's header and its cancels show
/// whatever is searched for, as in the QML. Within each group, what a
/// search finds is in the order of how well it matches ([`found`]), where
/// the QML kept the list's.
pub fn items(
    review: &Review,
    filter: Filter,
    search: &str,
    show_ended: bool,
    scales: &Scales,
) -> Vec<Item> {
    let mut out = Vec::new();
    let query = Query::new(search);
    let row = |rule: &Rule, prefix: &str| {
        Item::Rule(Box::new(rule_row(rule, prefix, review.as_of, scales)))
    };
    if filter != Filter::WhatIf {
        let shown = |ended: bool| {
            let group = review
                .rules
                .iter()
                .filter(move |rule| (rule.group == Group::Ended) == ended);
            sought(group, filter, &query)
        };
        let (live, ended) = (shown(false), shown(true));
        if filter != Filter::Ended {
            out.push(Item::Header {
                key: "h-live".into(),
                text: format!("{LIVE} · {}", live.len()),
                toggles: None,
                what_if: false,
            });
            out.extend(live.into_iter().map(|rule| row(rule, "r")));
        }
        if !ended.is_empty() {
            let open = show_ended || filter == Filter::Ended;
            out.push(Item::Header {
                key: "h-ended".into(),
                text: format!("{ENDED} · {}", ended.len()),
                toggles: (filter != Filter::Ended).then_some(open),
                what_if: false,
            });
            if open {
                out.extend(ended.into_iter().map(|rule| row(rule, "r")));
            }
        }
    }
    if matches!(filter, Filter::All | Filter::WhatIf) {
        for what_if in &review.what_if {
            out.push(Item::Header {
                key: format!("h-w{}", what_if.scenario_id),
                text: format!("{WHAT_IF} · {}", what_if.name),
                toggles: None,
                what_if: true,
            });
            out.extend(
                sought(&what_if.rules, filter, &query)
                    .into_iter()
                    .map(|rule| row(rule, "w")),
            );
            out.extend(what_if.cancels.iter().map(|cancel| Item::Cancel {
                key: format!("c{}", cancel.id),
                text: cancel_line(cancel),
            }));
        }
    }
    if filter == Filter::All && (!review.card_rules.is_empty() || !review.interest_rules.is_empty())
    {
        out.push(Item::Header {
            key: "h-card".into(),
            text: CARDS.into(),
            toggles: None,
            what_if: false,
        });
        out.extend(review.card_rules.iter().map(|card| {
            Item::Fixed {
                key: format!("p{}", card.id),
                line: card_line(card, scales),
                note: card
                    .rule_error
                    .clone()
                    .unwrap_or_else(|| READ_ONLY_CARD.into()),
                warned: card.rule_error.is_some(),
            }
        }));
        out.extend(review.interest_rules.iter().map(|interest| {
            Item::Fixed {
                key: format!("i{}", interest.id),
                line: interest_line(interest),
                note: interest
                    .warning
                    .clone()
                    .unwrap_or_else(|| READ_ONLY_INTEREST.into()),
                warned: interest.warning.is_some(),
            }
        }));
    }
    out
}

/// `rule`'s row, known by `prefix` and its lineage, as of `as_of`.
pub fn rule_row(rule: &Rule, prefix: &str, as_of: NaiveDate, scales: &Scales) -> RuleRow {
    let currency = rule.currency.as_deref().unwrap_or("");
    let before_next = rule
        .next
        .first()
        .and_then(|next| next.occurrence_on.pred_opt())
        .filter(|day| *day >= rule.current.dtstart);
    RuleRow {
        key: format!("{prefix}{}", rule.lineage_id),
        badges: badges(rule, as_of, scales),
        custom: !rule.two_leg,
        schedule: schedule_line(rule, as_of, scales),
        history: history_line(rule),
        warning: warning_line(rule),
        amount: rule
            .current
            .hops
            .first()
            .map(|hop| {
                let amount = money(hop.amount_minor.unwrap_or(0), currency, scales);
                match currency {
                    "" => amount,
                    code => format!("{amount} {code}"),
                }
            })
            .unwrap_or_default(),
        monthly: (rule.next_12m.count > 0).then(|| {
            format!(
                "≈ {}{}/mo",
                sign_of(rule),
                money(rule.next_12m.monthly_minor, currency, scales)
            )
        }),
        end: end_state(rule),
        end_tone: match (rule.current.until_on, rule.group) {
            (None, _) => EndTone::NoEnd,
            (Some(_), Group::Ended) => EndTone::Ended,
            (Some(_), _) => EndTone::Ends,
        },
        before_next,
        rule: rule.clone(),
    }
}

/// An amount's size at its currency's scale (`money`, :148-150).
pub fn money(minor: Minor, currency: &str, scales: &Scales) -> String {
    scales.format(minor.saturating_abs(), currency)
}

/// What [`money`] says of an amount in `rule`'s currency.
pub fn in_currency<'a>(rule: &'a Rule, scales: &'a Scales) -> impl Fn(Minor) -> String + 'a {
    let currency = rule.currency.as_deref().unwrap_or("");
    move |minor| money(minor, currency, scales)
}

/// The terms of one part of a rule, from its first day to its end, its
/// amounts said by `money`: what it sends, its schedule, its accounts, how
/// many payments are recorded and the adjustments it left behind, as the
/// card's PARTS say them (:813-817). `earlier`, for the editor's head,
/// starts "earlier: ", leaves out a route of no accounts and says what a
/// weekend does (:885-905).
pub fn part_line(part: &Part, money: &impl Fn(Minor) -> String, earlier: bool) -> String {
    let until = part.until_on.map_or_else(|| "no end".to_owned(), dmy);
    let amounts: Vec<String> = part.amounts.iter().map(|amount| money(*amount)).collect();
    let mut line = format!(
        "{}{} → {until}{APART}{}{APART}{}",
        if earlier { "earlier: " } else { "" },
        dmy(part.dtstart),
        amounts.join(" / "),
        part.phrase
    );
    if !earlier || !part.route_names.is_empty() {
        line.push_str(&format!("{APART}{}", part.route_names.join(" → ")));
    }
    let weekend = Weekend::of(&part.weekend_rule).phrase();
    if earlier && !weekend.is_empty() {
        line.push_str(&format!("{APART}{weekend}"));
    }
    line.push_str(&format!("{APART}{} recorded", part.recorded));
    if !part.left_behind.is_empty() {
        let behind: Vec<String> = part
            .left_behind
            .iter()
            .map(|left| format!("{} {}", left.word, dmy(left.occurrence_on)))
            .collect();
        line.push_str(&format!("{APART}left behind: {}", behind.join(", ")));
    }
    line
}

/// A day and its month alone, 7/12 (`dm`, :135-137).
pub fn dm(day: NaiveDate) -> String {
    format!("{}/{}", day.day(), day.month())
}

/// Where a rule's money goes (`routeLine`, :151-163): for one of two legs a
/// hop, the accounts it visits, "(closed)" after a closed one, and between
/// two of them the hop's amount when there is more than one hop; for one
/// with legs of its own, each hop's legs, each with its sign and amount,
/// "|" between hops.
pub fn route_line(rule: &Rule, scales: &Scales) -> String {
    let currency = rule.currency.as_deref().unwrap_or("");
    if !rule.two_leg {
        return rule
            .current
            .legs
            .iter()
            .map(|hop| {
                hop.iter()
                    .map(|leg| {
                        let sign = if leg.amount_minor < 0 { "−" } else { "+" };
                        format!(
                            "{} {sign}{}",
                            leg.name,
                            money(leg.amount_minor, currency, scales)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect::<Vec<_>>()
            .join(" | ");
    }
    let names: Vec<String> = rule
        .current
        .route
        .iter()
        .map(|visit| {
            if visit.closed {
                format!("{} (closed)", visit.name)
            } else {
                visit.name.clone()
            }
        })
        .collect();
    if rule.current.hops.len() == 1 {
        return names.join(" → ");
    }
    let mut line = names.first().cloned().unwrap_or_default();
    for (at, hop) in rule.current.hops.iter().enumerate() {
        line.push_str(&format!(
            " → {} → {}",
            money(hop.amount_minor.unwrap_or(0), currency, scales),
            names.get(at + 1).map_or("", String::as_str)
        ));
    }
    line
}

/// What a rule's name has beside it (`badges`, :164-182, and :612): how
/// many legs its chain has, which the row marks with a link where the QML
/// wrote "⛓", which the window's fonts do not have, when it starts if it
/// has not, when it changes
/// or changed and from what amounts to what, what it replaces, the
/// what-ifs that cancel it, and that its legs are its own. The QML put the
/// last after the rest with "  ·  " before it even when there was no rest.
pub fn badges(rule: &Rule, as_of: NaiveDate, scales: &Scales) -> String {
    let currency = rule.currency.as_deref().unwrap_or("");
    let mut out = Vec::new();
    if let Some(legs) = rule.chain_len.filter(|legs| *legs != 0) {
        out.push(format!("{legs} legs"));
    }
    if rule.group == Group::NotStarted
        && let Some(first) = rule.parts.first()
    {
        out.push(format!("starts {}", dmy(first.dtstart)));
    }
    if rule.parts.len() > 1 {
        let before = &rule.parts[rule.parts.len() - 2];
        let was = before
            .amounts
            .iter()
            .map(|amount| money(*amount, currency, scales))
            .collect::<Vec<_>>()
            .join(" / ");
        let now = rule
            .current
            .hops
            .iter()
            .map(|hop| money(hop.amount_minor.unwrap_or(0), currency, scales))
            .collect::<Vec<_>>()
            .join(" / ");
        let verb = if rule.current.dtstart > as_of {
            "changes"
        } else {
            "changed"
        };
        let mut change = format!("{verb} {}", dmy(rule.current.dtstart));
        if was != now {
            change.push_str(&format!(": {was} → {now}"));
        }
        out.push(change);
    }
    if let Some(replaces) = &rule.replaces {
        out.push(format!(
            "replaces {}",
            replaces.description.as_deref().unwrap_or("")
        ));
    }
    for cancel in &rule.cancelled_in {
        out.push(format!("cancelled in “{}”", cancel.scenario));
    }
    if !rule.two_leg {
        out.push("custom legs".into());
    }
    out.join(APART)
}

/// A rule's second line (:621-626): where its money goes, its schedule in
/// words, and as a rule when the words are not the rule, what a weekend
/// does, and the day its first part started, or starts.
pub fn schedule_line(rule: &Rule, as_of: NaiveDate, scales: &Scales) -> String {
    let current = &rule.current;
    let mut line = format!("{}{APART}{}", route_line(rule, scales), current.phrase);
    if current.phrase != current.rrule {
        line.push_str(&format!("  ({})", current.rrule));
    }
    let weekend = Weekend::of(&current.weekend_rule).phrase();
    if !weekend.is_empty() {
        line.push_str(&format!("{APART}{weekend}"));
    }
    if let Some(first) = rule.parts.first() {
        let since = if first.dtstart > as_of {
            "starts"
        } else {
            "since"
        };
        line.push_str(&format!("{APART}{since} {}", dmy(first.dtstart)));
    }
    line
}

/// What is next and what was recorded (`historyLine`, :183-195): the next
/// payment and the three after it, or that none is due in a year unless it
/// has ended; how many payments are recorded, the latest, and how many
/// ahead of today; and how many adjustments are ahead.
pub fn history_line(rule: &Rule) -> String {
    let mut bits = Vec::new();
    match rule.next.split_first() {
        Some((next, after)) => {
            let after: String = after
                .iter()
                .take(3)
                .map(|slot| format!(" · {}", dm(slot.value_on)))
                .collect();
            bits.push(format!("next {}{after}", dmy(next.value_on)));
        }
        None if rule.group != Group::Ended => {
            bits.push("nothing due in the next 12 months".into());
        }
        None => {}
    }
    if rule.recorded.count > 0
        && let Some(last) = &rule.recorded.last
    {
        let ahead = match rule.recorded.ahead.len() {
            0 => String::new(),
            ahead => format!(" ({ahead} ahead)"),
        };
        bits.push(format!(
            "{} recorded, last {}{ahead}",
            rule.recorded.count,
            dmy(last.occurrence_on)
        ));
    }
    match rule.overrides.len() {
        0 => {}
        1 => bits.push("1 adjustment ahead".into()),
        many => bits.push(format!("{many} adjustments ahead")),
    }
    bits.join(APART)
}

/// What is due and what is wrong (`warningLine`, :196-203): the payments
/// that should have moved and are not in the book, and each warning. It is
/// `warnAmber` whatever the warning's level, where the QML drew an error
/// `red` (:204-206): errors are amber in her scheme.
pub fn warning_line(rule: &Rule) -> String {
    let mut bits = Vec::new();
    if !rule.due.is_empty() {
        let days: Vec<String> = rule.due.iter().map(|slot| dmy(slot.value_on)).collect();
        bits.push(format!("due {}", days.join(", ")));
    }
    bits.extend(rule.warnings.iter().map(|warning| warning.text.clone()));
    bits.join(APART)
}

/// The sign a person reads before a rule's monthly figure: out of the
/// household, into it, or none between its own accounts; for a rule with
/// legs of its own, the sign of what it comes to (`signOf`, :207-212).
pub fn sign_of(rule: &Rule) -> &'static str {
    match rule.direction {
        Direction::Out => "−",
        Direction::In => "+",
        Direction::Transfer => "",
        Direction::Other if rule.next_12m.monthly_minor < 0 => "−",
        Direction::Other => "+",
    }
}

/// A rule's end (`endState`, :216-220).
pub fn end_state(rule: &Rule) -> String {
    match rule.current.until_on {
        None => "no end date".into(),
        Some(until) if rule.group == Group::Ended => format!("ended {}", dmy(until)),
        Some(until) => format!("ends {}", dmy(until)),
    }
}

/// How much a card's or a loan's payment is (`kindPhrase`, :221-235).
pub fn kind_phrase(card: &CardRule, scales: &Scales) -> String {
    let currency = card.currency.as_deref().unwrap_or("");
    let pct = card.pct.as_deref().unwrap_or("");
    let mut phrase = match card.amount_kind.as_str() {
        "fixed" => format!(
            "fixed {}",
            money(card.fixed_minor.unwrap_or(0), currency, scales)
        ),
        "pct_of_balance" => format!("{pct}% of the balance"),
        "pct_of_statement" => format!("{pct}% of the statement"),
        "interest_fees_plus_pct" => format!("interest and fees + {pct}%"),
        "full_statement" => "the full statement".into(),
        "amortising_level" => format!(
            "level {} over {} payments",
            money(card.level_payment_minor.unwrap_or(0), currency, scales),
            card.term_periods.map(|n| n.to_string()).unwrap_or_default()
        ),
        other => other.into(),
    };
    if let Some(floor) = card.floor_minor {
        phrase.push_str(&format!(" (at least {})", money(floor, currency, scales)));
    }
    if let Some(cap) = card.cap_minor {
        phrase.push_str(&format!(" (at most {})", money(cap, currency, scales)));
    }
    phrase
}

/// A card's or a loan's payment rule (:534-540).
pub fn card_line(card: &CardRule, scales: &Scales) -> String {
    let mut line = format!(
        "Payment · {} → {} · {} · {} · from {}",
        card.from_account,
        card.account,
        kind_phrase(card, scales),
        card.phrase,
        dmy(card.dtstart)
    );
    if let Some(until) = card.until_on {
        line.push_str(&format!(" · ends {}", dmy(until)));
    }
    if let Some(days) = card.due_offset_days {
        line.push_str(&format!(" · due {days} days after the statement"));
    }
    if let Some(scenario) = &card.scenario {
        line.push_str(&format!(" · what-if “{scenario}”"));
    }
    line
}

/// An interest rule (:541-550).
pub fn interest_line(interest: &InterestRule) -> String {
    let mut line = format!("Interest · {} · {}", interest.account, interest.shape);
    if let Some(rate) = &interest.rate_in_force {
        line.push_str(&format!(
            ", {}% {}",
            rate.quoted.as_deref().unwrap_or(""),
            rate.basis.as_deref().unwrap_or("")
        ));
    }
    line.push_str(&format!(", {}", interest.accrual_freq));
    if interest.grace_period {
        line.push_str(", grace period");
    }
    let accrues = if interest.accrues_on == "negative" {
        "debt (negative balance)"
    } else {
        "positive balance"
    };
    line.push_str(&format!(
        " · statements {} from {} · charged to {} · accrues on a {accrues}",
        interest.phrase,
        dmy(interest.capitalise_dtstart),
        interest.counter_account
    ));
    if let Some(scenario) = &interest.scenario {
        line.push_str(&format!(" · what-if “{scenario}”"));
    }
    line
}

/// A what-if's cancel (:512-517).
pub fn cancel_line(cancel: &Cancel) -> String {
    let mut line = format!("− cancels {}", cancel.target);
    if let Some(legs) = cancel.chain_len.filter(|legs| *legs != 0) {
        line.push_str(&format!(" (the whole chain of {legs})"));
    }
    if let Some(phrase) = cancel.phrase.as_deref().filter(|phrase| !phrase.is_empty()) {
        line.push_str(&format!(" · {phrase}"));
    }
    line.push_str(" · undone by deleting the what-if");
    line
}

/// What the head says beside its title (`summary`, :304-315).
pub fn summary(totals: &Totals) -> String {
    let mut bits = vec![format!("{} running", totals.running)];
    if totals.not_started > 0 {
        bits.push(format!("{} not started", totals.not_started));
    }
    if totals.ended > 0 {
        bits.push(format!("{} ended", totals.ended));
    }
    if totals.what_if > 0 {
        bits.push(format!("{} what-if", totals.what_if));
    }
    match totals.card_rules + totals.interest_rules {
        0 => {}
        1 => bits.push("1 card or loan rule".into()),
        fixed => bits.push(format!("{fixed} card or loan rules")),
    }
    bits.join(" · ")
}

/// What the book's own rules move a month, in each currency, under the
/// title; nothing when they move nothing (`monthlyLine`, :316-323).
pub fn monthly_line(monthly: &[Monthly], scales: &Scales) -> String {
    if monthly.is_empty() {
        return String::new();
    }
    let each: Vec<String> = monthly
        .iter()
        .map(|m| {
            format!(
                "−{} out · +{} in {}",
                money(m.out_minor, &m.currency, scales),
                money(m.in_minor, &m.currency, scales),
                m.currency
            )
        })
        .collect();
    format!(
        "≈ {} a month, planned over the next 12 months",
        each.join("   ")
    )
}

/// What ends `rule` on `until`, or takes its end away for none: its
/// newest part's first id, which ends every hop of it (:341), and the day
/// the core's refusal speaks from, `as_of`, which the QML left to the
/// core's clock. None for a rule with no id.
pub fn end_params(rule: &Rule, until: Option<NaiveDate>, as_of: NaiveDate) -> Option<Value> {
    let id = *rule.current.ids.first()?;
    Some(match until {
        Some(until) => json!({ "id": id, "until_on": iso(until), "as_of": iso(as_of) }),
        None => json!({ "id": id, "as_of": iso(as_of) }),
    })
}

/// What is said once a rule is ended on `until`, or its end taken away
/// (:358).
pub fn ended_note(description: &str, until: Option<NaiveDate>) -> String {
    match until {
        Some(until) => format!(
            "{description}: ends {} — nothing is paid after that",
            dmy(until)
        ),
        None => format!("{description}: no end date"),
    }
}

/// The rule one of whose parts' ids is `series_id`, of the book's own or
/// of a what-if (`findRule`, :99-109).
pub fn find_rule(review: &Review, series_id: i64) -> Option<Rule> {
    review
        .rules
        .iter()
        .chain(review.what_if.iter().flat_map(|what_if| &what_if.rules))
        .find(|rule| rule.parts.iter().any(|part| part.ids.contains(&series_id)))
        .cloned()
}

/// What a line of the card under the pointer is written in (:808).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Text,
    Faint,
    Muted,
    Warning,
    WhatIf,
}

/// A line of the card under the pointer: its words, its tone and whether
/// it is in monospace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipLine {
    pub text: String,
    pub tone: Tone,
    pub mono: bool,
}

/// Everything about `rule`, untrimmed, a line each (`tipLines`,
/// :806-848): its name and what-if, its rule, its ids, each part when it
/// has more than one, its next payments, its next twelve months, its
/// adjustments ahead, what was recorded and recorded ahead, the payments
/// and adjustments on dates it never makes, the what-ifs that cancel it,
/// and its warnings, each `warnAmber`, where the QML drew an error `red`.
pub fn tip_lines(rule: &Rule, scales: &Scales) -> Vec<TipLine> {
    let currency = rule.currency.as_deref().unwrap_or("");
    let money = in_currency(rule, scales);
    let mut out = Vec::new();
    let mut add = |text: String, tone: Tone, mono: bool| out.push(TipLine { text, tone, mono });
    let what_if = rule
        .scenario
        .as_ref()
        .map(|scenario| format!("  —  what-if “{scenario}”"))
        .unwrap_or_default();
    add(format!("{}{what_if}", rule.description), Tone::Text, false);
    add(
        format!("{}   ({})", rule.current.rrule, rule.current.phrase),
        Tone::Faint,
        true,
    );
    let ids: Vec<String> = rule
        .parts
        .iter()
        .map(|part| {
            part.ids
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join("+")
        })
        .collect();
    add(
        format!("rule {} · series {}", rule.lineage_id, ids.join(", ")),
        Tone::Faint,
        true,
    );
    if rule.parts.len() > 1 {
        add("PARTS".into(), Tone::Muted, false);
        for part in &rule.parts {
            add(part_line(part, &money, false), Tone::Text, true);
        }
    }
    if !rule.next.is_empty() {
        let next: Vec<String> = rule
            .next
            .iter()
            .map(|slot| {
                format!(
                    "{}{} {}{}",
                    dmy(slot.value_on),
                    if slot.moved { "*" } else { "" },
                    money(slot.amount_minor),
                    if slot.amended { " (own amount)" } else { "" }
                )
            })
            .collect();
        add(format!("next: {}", next.join("   ")), Tone::Text, true);
    }
    if rule.next_12m.count > 0 {
        add(
            format!(
                "next 12 months: {} payments, {}{} {currency}",
                rule.next_12m.count,
                sign_of(rule),
                money(rule.next_12m.total_minor)
            )
            .trim_end()
            .to_owned(),
            Tone::Faint,
            true,
        );
    }
    if !rule.overrides.is_empty() {
        add("ADJUSTMENTS AHEAD".into(), Tone::Muted, false);
        for adjustment in &rule.overrides {
            let mut line = format!("{}  {}", dmy(adjustment.occurrence_on), adjustment.word);
            if let Some(moved_to) = adjustment.moved_to {
                line.push_str(&format!(" → {}", dmy(moved_to)));
            }
            if adjustment.amounts.iter().any(Option::is_some) {
                let amounts: Vec<String> = adjustment
                    .amounts
                    .iter()
                    .map(|amount| amount.map_or_else(|| "rule".to_owned(), &money))
                    .collect();
                line.push_str(&format!("  {}", amounts.join(" / ")));
            }
            if let Some(description) = adjustment.description.as_deref().filter(|d| !d.is_empty()) {
                line.push_str(&format!("  “{description}”"));
            }
            add(line, Tone::Text, true);
        }
    }
    if rule.recorded.count > 0
        && let Some(last) = &rule.recorded.last
    {
        let amount = last
            .amount_minor
            .map(|amount| format!(" {}", money(amount)))
            .unwrap_or_default();
        add(
            format!(
                "recorded: {}, last {} paid {}{amount}",
                rule.recorded.count,
                dmy(last.occurrence_on),
                dmy(last.occurred_on)
            ),
            Tone::Faint,
            true,
        );
    }
    for ahead in &rule.recorded.ahead {
        add(
            format!(
                "recorded ahead: {} (paid {})",
                dmy(ahead.occurrence_on),
                dmy(ahead.occurred_on)
            ),
            Tone::Faint,
            true,
        );
    }
    for stray in &rule.stray {
        add(
            format!(
                "stray {}: {} is not a date the rule produces",
                stray.kind,
                dmy(stray.occurrence_on)
            ),
            Tone::Warning,
            true,
        );
    }
    for cancel in &rule.cancelled_in {
        add(
            format!("cancelled in what-if “{}”", cancel.scenario),
            Tone::WhatIf,
            false,
        );
    }
    for warning in &rule.warnings {
        add(warning.text.clone(), Tone::Warning, false);
    }
    out
}
