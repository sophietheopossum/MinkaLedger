//! What the rules' editor makes of a rule and of what is typed in it
//! (modules/RuleEditor.qml), and the words it says, but for what a change
//! does, which is `impact`'s. Nothing here asks the core or holds a
//! signal: the editor reads what is typed into a [`Typed`], and what it
//! may ask and send is [`check`]'s.

use crate::kit::money::{Amount, RULE, amount};
use crate::kit::pickers::Choice;
use crate::kit::schedule::NOT_A_DAY;
use crate::model::Scales;
use crate::model::dates::{dmy, typed as day_typed};
use crate::model::reply::{Balance, Blocking, Group, Revised, Revision, Rule, Undo};
use crate::model::rule::{
    DAYS, Ends, Preset, Rule as Chosen, Slot, Weekday, Weekend, number_in, rrule as preset_rule,
    rule_of, yearly_from,
};
use crate::rules::model::{APART, in_currency, part_line};
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Value, json};
use std::time::Duration;

/// How long the editor waits after the last change before it asks the
/// core what the change would do (the check's `Timer`, :327-331).
pub const PAUSE: Duration = Duration::from_millis(350);
/// How many dates the rule's box asks for (:263).
pub const PREVIEW_COUNT: u32 = 6;
/// How many of the next dates "changes from" offers as chips (:552).
pub const QUICK_DATES: usize = 3;

/// What the head's button and the form's say (RulesPanel.qml:865,
/// RuleEditor.qml:892, :901, :911).
pub const ALL_RULES: &str = "← all rules";
pub const CONFIRM: &str = "Confirm";
pub const CANCEL: &str = "Cancel";
pub const SURE: &str = "sure? undo";
/// What "Save" says when the core says nothing would change (:894).
pub const NOTHING_TO_SAVE: &str = "Nothing to save";
/// The second of the two ways a change is made (:535).
pub const FROM_LABEL: &str = "from a date — earlier payments keep the current terms";
/// What the date a change starts from is labelled (:546).
pub const CHANGES_FROM: &str = "changes from";
/// Beside a chain's last account (:657).
pub const CHAIN_NOTE: &str =
    "stops can't be added or removed here — end the chain and create a new one";
/// While a change waits to be checked, and while the core checks it
/// (:852-858).
pub const CHECKING: &str = "checking…";

/// How a change is made: to the whole rule, or from a date, so that the
/// payments before it keep the terms they had (`applyMode`, :52).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Whole,
    From,
}

impl Mode {
    /// The word the core takes.
    pub fn word(self) -> &'static str {
        match self {
            Mode::Whole => "whole",
            Mode::From => "from",
        }
    }
}

/// An account chosen for a place on a rule's route, and whether its
/// picker holds a search that no row was taken for, which counts it as
/// not chosen, as in the forms that create (Sophie's pick, 7/12/2026).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Picked {
    pub account: Option<i64>,
    pub untaken: bool,
}

/// What the editor holds: what is typed and chosen in it (:52-74).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    pub mode: Mode,
    /// The day a change starts from, as typed.
    pub from: String,
    pub description: String,
    /// The accounts the money visits, one more than its hops, and each
    /// hop's amount as typed: for a rule of two legs a hop only, none for
    /// one with legs of its own.
    pub route: Vec<Picked>,
    pub amounts: Vec<String>,
    pub preset: Preset,
    pub day: String,
    pub weekday: Weekday,
    pub custom: String,
    pub weekend: Weekend,
    /// The first day of the whole rule, as typed.
    pub start: String,
    pub ends: Ends,
    pub end_on: String,
    /// Whether adjusted dates that kept the old amount only because they
    /// were moved take a new one (`amendsFollow`, :68).
    pub follow: bool,
}

/// Whether `rule` is a what-if's (`whatIf`, :42).
pub fn what_if(rule: &Rule) -> bool {
    rule.scenario_id.is_some()
}

/// Whether it was changed from a date before (`changedBefore`, :47).
pub fn changed_before(rule: &Rule) -> bool {
    rule.parts.len() > 1
}

/// Whether its latest change has yet to start, so that "the whole rule"
/// is the terms from that change (`pendingChange`, :48-50).
pub fn pending(rule: &Rule, today: NaiveDate) -> bool {
    changed_before(rule) && rule.current.dtstart > today
}

/// Its next dates that its current terms make, where a change from a
/// date can start (`datesAhead`, :191-194).
pub fn dates_ahead(rule: &Rule) -> Vec<NaiveDate> {
    rule.next
        .iter()
        .map(|slot| slot.occurrence_on)
        .filter(|on| *on >= rule.current.dtstart)
        .collect()
}

/// The editor as it opens on `rule`, as a change from `on`, the day of the
/// payment it was opened from, when there is one (`load`, :145-189). A
/// what-if's rule and an ended one are changed whole; one opened from a
/// payment, or with a history, from a date; any other whole. The day a
/// change starts from is that payment's, when the current terms make it,
/// or the next of theirs, or their first if it is ahead, or today.
pub fn load(rule: &Rule, on: Option<NaiveDate>, today: NaiveDate, scales: &Scales) -> Typed {
    let current = &rule.current;
    let chosen = rule_of(&current.rrule);
    let money = in_currency(rule, scales);
    let history = rule.recorded.count > 0
        || changed_before(rule)
        || current.first_slot.is_some_and(|first| first < today);
    let mode = if what_if(rule) || rule.group == Group::Ended {
        Mode::Whole
    } else if on.is_some() || history {
        Mode::From
    } else {
        Mode::Whole
    };
    let from = on
        .filter(|on| *on >= current.dtstart)
        .or_else(|| dates_ahead(rule).first().copied())
        .or_else(|| current.first_slot.filter(|first| *first > today))
        .unwrap_or(today);
    Typed {
        mode,
        from: dmy(from),
        description: rule.description.clone(),
        route: if rule.two_leg {
            current
                .route
                .iter()
                .map(|visit| Picked {
                    account: Some(visit.account_id),
                    untaken: false,
                })
                .collect()
        } else {
            Vec::new()
        },
        amounts: if rule.two_leg {
            current
                .hops
                .iter()
                .map(|hop| hop.amount_minor.map(&money).unwrap_or_default())
                .collect()
        } else {
            Vec::new()
        },
        preset: chosen.preset,
        day: chosen.day.to_string(),
        weekday: chosen.weekday,
        custom: current.rrule.clone(),
        weekend: Weekend::of(&current.weekend_rule),
        start: dmy(current.dtstart),
        ends: if current.until_on.is_some() {
            Ends::OnDate
        } else {
            Ends::Never
        },
        end_on: current.until_on.map(dmy).unwrap_or_default(),
        follow: true,
    }
}

/// What `series.preview` answered: the dates, or its refusal in its words.
pub type Previewed = Result<Vec<Slot>, String>;

/// What the editor makes of what is typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// The rule as it is written now (`rrule`, :113-124): none while the
    /// monthly preset's day is no day.
    pub rrule: String,
    /// Whether that is the rule the current terms have (`rruleUnchanged`,
    /// :127).
    pub rule_unchanged: bool,
    /// A change from a date that only renames, ends or moves weekends,
    /// which is not tied to a date (`undatedFrom`, :130-134).
    pub undated_from: bool,
    /// What the day's field says, once it is entered, of a day that is none.
    pub day_refusal: Option<&'static str>,
    /// Each hop's amount, as read.
    pub amounts: Vec<Amount>,
    /// The day a change starts from, once it is a date.
    pub from: Option<NaiveDate>,
    /// The last payment, when the rule ends on a date that is a date.
    pub end_on: Option<NaiveDate>,
    /// What `series.preview` is asked, and the day its dates are from
    /// (`refreshPreview`, `previewFrom`, :243-273).
    pub preview: Option<Value>,
    pub preview_from: NaiveDate,
    /// What `series.revise` is asked, once the form is complete
    /// (`complete`, `revisionParams`, :296-325); none until then. Whether
    /// the rule's box refused the rule is [`sendable`]'s to add.
    pub params: Option<Value>,
}

/// What the editor makes of `typed` for `rule`, as of `today`. It does not
/// read what the rule's box was answered: the dates are asked from it, and
/// an effect that wrote what it reads would not hear the next change.
pub fn check(rule: &Rule, typed: &Typed, today: NaiveDate, scales: &Scales) -> Checked {
    let current = &rule.current;
    let currency = rule.currency.as_deref().unwrap_or("");
    let from = day_typed(&typed.from);
    let start = day_typed(&typed.start);
    let end_on = (typed.ends == Ends::OnDate)
        .then(|| day_typed(&typed.end_on))
        .flatten();
    let rrule = rrule_of(rule, typed, if typed.mode == Mode::From { from } else { start });
    let rule_unchanged = rrule.trim().to_uppercase() == current.rrule.trim().to_uppercase();
    let digits = scales.digits(currency);
    // An amount is read at a scale told, never at the 2 a currency not yet
    // told of has (`Scales::known`), as in the form for a new one.
    let scaled = !rule.two_leg || scales.known(currency).is_some();
    let amounts: Vec<Amount> = typed
        .amounts
        .iter()
        .map(|text| amount(text, digits, RULE))
        .collect();
    let route_edited = rule.two_leg
        && typed.route.iter().enumerate().any(|(at, picked)| {
            current.route.get(at).map(|visit| visit.account_id) != picked.account
        });
    let amounts_edited = rule.two_leg
        && amounts.iter().enumerate().any(|(at, read)| {
            current.hops.get(at).and_then(|hop| hop.amount_minor) != read.ready()
        });
    let dated = !rule_unchanged || route_edited || amounts_edited;
    let undated_from = typed.mode == Mode::From && !dated;

    // The rule's box: from the first day of what is changed, and from the
    // day a change starts or today, whichever is later.
    let preview_start = match typed.mode {
        Mode::From if rule_unchanged => Some(current.dtstart),
        Mode::From => from,
        Mode::Whole => start,
    };
    let lo = match (typed.mode, from) {
        (Mode::From, Some(from)) if !undated_from => from,
        _ => today,
    };
    let preview_from = preview_start.map_or(lo, |start| start.max(lo));
    let preview = preview_start.filter(|_| !rrule.is_empty()).map(|start| {
        let mut asked = json!({
            "rrule": rrule, "dtstart": iso(start), "count": PREVIEW_COUNT,
            "weekend_rule": typed.weekend.word(), "from_on": iso(lo),
        });
        if let Some(end) = end_on {
            asked["until_on"] = json!(iso(end));
        }
        asked
    });

    let day_ok = number_in(&typed.day, DAYS).is_some();
    let route_chosen = typed
        .route
        .iter()
        .all(|picked| picked.account.is_some() && !picked.untaken);
    let route_moves = typed
        .route
        .windows(2)
        .all(|pair| pair[0].account != pair[1].account);
    let amounts_ok = amounts.iter().all(|read| read.ready().is_some());
    // No dates is not incomplete: an ended rule, or an end before the next
    // payment, has none, and the core is what says whether such a change
    // is sound (:296-297). A whole rule that may move its start needs one.
    let complete = !typed.description.trim().is_empty()
        && !rrule.trim().is_empty()
        && (!typed.preset.needs_day() || day_ok)
        && (typed.mode != Mode::From || from.is_some())
        && (typed.ends != Ends::OnDate || end_on.is_some())
        && (typed.mode != Mode::Whole || !rule.editable.start || start.is_some())
        && route_chosen
        && route_moves
        && scaled
        && amounts_ok;
    let params = complete.then(|| {
        let mut asked = json!({
            "id": current.ids.first().copied().unwrap_or(rule.lineage_id),
            "as_of": iso(today),
            "mode": typed.mode.word(),
            "description": typed.description.trim(),
            "rrule": rrule.trim(),
            "weekend_rule": typed.weekend.word(),
            "until_on": end_on.map(iso),
            "amends": if typed.follow { "follow" } else { "keep" },
        });
        match (typed.mode, from, start) {
            (Mode::From, Some(from), _) => asked["from_on"] = json!(iso(from)),
            (Mode::Whole, _, Some(start)) if rule.editable.start => {
                asked["dtstart"] = json!(iso(start))
            }
            _ => {}
        }
        if rule.two_leg {
            asked["route"] = json!(
                typed
                    .route
                    .iter()
                    .map(|picked| picked.account)
                    .collect::<Vec<_>>()
            );
            asked["amounts"] = json!(
                amounts
                    .iter()
                    .map(|read| read.ready())
                    .collect::<Vec<_>>()
            );
        }
        asked
    });
    Checked {
        rule_unchanged,
        undated_from,
        day_refusal: (typed.preset.needs_day() && !day_ok).then_some(NOT_A_DAY),
        amounts,
        from,
        end_on,
        preview,
        preview_from,
        params,
        rrule,
    }
}

/// What `series.revise` is asked for what is typed, `checked`: its params,
/// but none while the rule's box's last answer, `previewed`, refuses the
/// rule (`complete`, :300-301).
pub fn sendable(checked: &Checked, previewed: Option<&Previewed>) -> Option<Value> {
    match previewed {
        Some(Err(_)) => None,
        _ => checked.params.clone(),
    }
}

/// The rule the presets make of what is chosen (`rrule`, :113-124): the
/// current terms' own text while what is chosen reads it back, so that a
/// rule no preset makes letter for letter is kept as it is, and otherwise
/// the preset's, yearly from `start`. None while the monthly preset's day
/// is no day, where the QML kept the last day that was one. One kept text
/// is made again: a yearly rule the preset made from the current start,
/// when the whole rule's start moves, is made from the new start, as the
/// form for a new one makes it (Sophie's pick, 9/12/2026). So car tax
/// yearly from 15/3 moved to 29/2/2028 is paid on the last day of every
/// February, not on 29 February alone, and a rule from 29/2 moved to 15/3
/// is paid on 15/3.
fn rrule_of(rule: &Rule, typed: &Typed, start: Option<NaiveDate>) -> String {
    if typed.preset == Preset::Custom {
        return typed.custom.trim().to_owned();
    }
    let day = if typed.preset.needs_day() {
        match number_in(&typed.day, DAYS) {
            Some(day) => day,
            None => return String::new(),
        }
    } else {
        1
    };
    let weekday = if typed.preset.needs_weekday() {
        typed.weekday
    } else {
        Weekday::Mon
    };
    let chosen = Chosen {
        preset: typed.preset,
        day,
        weekday,
    };
    if chosen != rule_of(&rule.current.rrule) {
        return preset_rule(typed.preset, day, weekday, "", start);
    }
    let kept = rule.current.rrule.trim();
    match start {
        Some(start)
            if typed.mode == Mode::Whole
                && rule.editable.start
                && typed.preset == Preset::Yearly
                && kept == yearly_from(Some(rule.current.dtstart)) =>
        {
            yearly_from(Some(start)).to_owned()
        }
        _ => kept.to_owned(),
    }
}

/// What the editor is headed with (:511-521), and whether it is a
/// what-if's, which is said in `purple`.
pub fn title(rule: &Rule) -> String {
    let hops = rule.current.hops.len();
    if what_if(rule) {
        let what = if hops > 1 { "CHAIN" } else { "PAYMENT" };
        let scenario = rule.scenario.as_deref().unwrap_or("");
        format!("EDIT HYPOTHETICAL {what} — only in “{scenario}”")
    } else if hops > 1 {
        format!("EDIT RECURRING CHAIN — {hops} legs")
    } else {
        "EDIT RECURRING PAYMENT".to_owned()
    }
}

/// The first of the two ways a change is made (:529-530).
pub fn whole_label(rule: &Rule, today: NaiveDate) -> String {
    if pending(rule, today) {
        format!("the terms from {} — correct them", dmy(rule.current.dtstart))
    } else {
        "the whole rule — correct it".to_owned()
    }
}

/// A chip of the next dates a change can start from (:559).
pub fn quick_label(at: usize, on: NaiveDate) -> String {
    if at == 0 {
        format!("{} (next)", dmy(on))
    } else {
        dmy(on)
    }
}

/// What a change made as chosen does, under the ways it is made
/// (:569-588).
pub fn explanation(rule: &Rule, typed: &Typed, checked: &Checked, today: NaiveDate) -> String {
    let started = dmy(rule.current.dtstart);
    if what_if(rule) {
        return "a what-if has no history to keep, so a change applies to the whole of it".into();
    }
    if checked.undated_from {
        let terms = if pending(rule, today) {
            format!("the terms from {started}")
        } else {
            "every payment still to come".to_owned()
        };
        return format!(
            "a new name, end or weekend rule isn't tied to a date: it applies to {terms}. Only a \
             new schedule, amount or account changes from a date"
        );
    }
    match typed.mode {
        Mode::From => {
            let from = checked.from.map_or_else(|| typed.from.clone(), dmy);
            let count = rule.recorded.count;
            let recorded = match count {
                0 => String::new(),
                1 => "; the 1 recorded payment is never changed".to_owned(),
                n => format!("; the {n} recorded payments are never changed"),
            };
            format!("payments before {from} keep the current terms{recorded}")
        }
        Mode::Whole if pending(rule, today) => {
            format!("corrects the terms from {started}; payments before then keep the earlier terms")
        }
        Mode::Whole => {
            "changes every payment still to come; recorded payments keep what they recorded".into()
        }
    }
}

/// The description's label (:593).
pub fn description_label(rule: &Rule) -> &'static str {
    if changed_before(rule) {
        "description (every part of the rule)"
    } else {
        "description"
    }
}

/// A rule with legs of its own, each with its account, its sign, its
/// amount and its role, `,  ` between legs and `   |   ` between hops
/// (:612-613).
pub fn legs_line(rule: &Rule, scales: &Scales) -> String {
    let money = in_currency(rule, scales);
    rule.current
        .legs
        .iter()
        .map(|hop| {
            hop.iter()
                .map(|leg| {
                    let sign = if leg.amount_minor < 0 { "−" } else { "+" };
                    format!(
                        "{} {sign}{} ({})",
                        leg.name,
                        money(leg.amount_minor),
                        leg.role
                    )
                })
                .collect::<Vec<_>>()
                .join(",  ")
        })
        .collect::<Vec<_>>()
        .join("   |   ")
}

/// What a picker on a rule's route offers (`editorAccounts`,
/// RulesPanel.qml:926-935; `passThroughAccounts`, RuleEditor.qml:85): the
/// open accounts, and any other its route visits, "(closed)" after a closed
/// one's name; for a stop on the way, `passing`, those money can sit in.
pub fn choices(open: &[Balance], rule: &Rule, passing: bool) -> Vec<Choice> {
    let mut all = Choice::of(open);
    if rule.two_leg {
        for visit in &rule.current.route {
            if !all.iter().any(|choice| choice.account_id == visit.account_id) {
                all.push(Choice {
                    account_id: visit.account_id,
                    name: if visit.closed {
                        format!("{} (closed)", visit.name)
                    } else {
                        visit.name.clone()
                    },
                    kind: visit.kind.clone().unwrap_or_default(),
                });
            }
        }
    }
    all.into_iter()
        .filter(|choice| !passing || choice.holds())
        .collect()
}

/// A chain's route, by the accounts' names, "…" for a place with none
/// (:663-671).
pub fn route_names(route: &[Picked], choices: &[Choice]) -> String {
    route
        .iter()
        .map(|picked| {
            choices
                .iter()
                .find(|choice| Some(choice.account_id) == picked.account)
                .map_or("…", |choice| choice.name.as_str())
        })
        .collect::<Vec<_>>()
        .join(" → ")
}

/// The start's label: what it is while it may move, and otherwise when the
/// terms start or started, which a change from a date fixed (:742-744).
pub fn start_label(rule: &Rule, today: NaiveDate) -> String {
    let start = rule.current.dtstart;
    if rule.editable.start {
        "starts".to_owned()
    } else if start > today {
        format!("starts (changes {})", dmy(start))
    } else {
        format!("started (changed {})", dmy(start))
    }
}

/// The first line of the rule's box: the rule as written, and the current
/// terms' words for theirs, "was" before them once it is changed (:823).
pub fn rule_line(rule: &Rule, checked: &Checked) -> String {
    let phrase = &rule.current.phrase;
    if checked.rule_unchanged {
        format!("{}   {phrase}", checked.rrule)
    } else {
        format!("{}   (was {phrase})", checked.rrule)
    }
}

/// The second: the dates, each the day its money moves, "*" after one
/// moved off a weekend, from today or the day they are from; the core's
/// refusal of the rule; or, with no dates, why there are none
/// (:828-838, `emptyPreviewText`, :285-291). Whether it is said in
/// `warnAmber`, as a refusal and no dates are.
pub fn dates_line(checked: &Checked, previewed: Option<&Previewed>, today: NaiveDate) -> (String, bool) {
    let from = checked.preview_from;
    match previewed {
        Some(Err(refused)) => (refused.clone(), true),
        Some(Ok(dates)) if !dates.is_empty() => {
            let lead = if from == today {
                "from today: ".to_owned()
            } else {
                format!("from {}: ", dmy(from))
            };
            let dates: Vec<String> = dates
                .iter()
                .map(|slot| {
                    if slot.moved {
                        format!("{}*", dmy(slot.value_on))
                    } else {
                        dmy(slot.value_on)
                    }
                })
                .collect();
            (format!("{lead}{}", dates.join("   ")), false)
        }
        _ => {
            let words = match checked.end_on {
                Some(end) if end < from => format!("no payments after the end on {}", dmy(end)),
                Some(end) => format!(
                    "no payments between {} and the end on {}",
                    dmy(from),
                    dmy(end)
                ),
                None => format!("no dates from {} — check the rule", dmy(from)),
            };
            (words, true)
        }
    }
}

/// The last check the core made: what it was asked, and what it answered.
/// A save sends what was asked, so it does what was shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dry {
    pub params: Value,
    pub revision: Revision,
}

/// The adjustments a save removes, and the payments it makes fall due
/// (`drops`, `dues`, :400-401).
pub fn drops(revision: &Revision) -> usize {
    revision
        .blockers
        .iter()
        .filter(|b| b.kind == Blocking::Override)
        .count()
}

pub fn dues(revision: &Revision) -> Vec<NaiveDate> {
    revision
        .blockers
        .iter()
        .filter(|b| b.kind == Blocking::Due)
        .map(|b| b.occurrence_on)
        .collect()
}

/// Whether Save may be pressed (`canSave`, :402-405): the form is complete,
/// the core has checked what it shows and is not checking again, nothing
/// is being written, something would change, and nothing stands in the way
/// but what a confirmation takes, an adjustment removed or a payment that
/// falls due. `params` is what the form would ask now.
pub fn can_save(params: Option<&Value>, check: Option<&Dry>, checking: bool, saving: bool) -> bool {
    let (Some(params), Some(dry)) = (params, check) else {
        return false;
    };
    !checking
        && !saving
        && dry.params == *params
        && dry.revision.mode != Revised::Unchanged
        && dry.revision.refusal.as_ref().is_none_or(|refusal| {
            refusal.code == "would_drop" || refusal.code == "would_fall_due"
        })
}

/// Whether Save asks twice (`needsArm`, :406-408): a change from a date,
/// one that removes adjustments, makes a payment fall due, gives adjusted
/// dates the new amount, or leaves dates after a new end.
pub fn needs_arm(revision: &Revision, follow: bool) -> bool {
    revision.mode == Revised::Split
        || drops(revision) > 0
        || !dues(revision).is_empty()
        || (follow && !revision.amends_follow.is_empty())
        || !revision.dormant.is_empty()
}

/// What a save asked twice will do, after "Confirm: " (`armSentence`,
/// :409-425).
pub fn arm_sentence(revision: &Revision, follow: bool) -> String {
    let mut parts = Vec::new();
    if let (Revised::Split, Some(ended), Some(created)) =
        (revision.mode, revision.ended, revision.created)
    {
        parts.push(format!(
            "ends the current terms on {} and starts the new ones on {}",
            dmy(ended),
            dmy(created)
        ));
    }
    let drops = drops(revision);
    if drops > 0 {
        let s = if drops == 1 { "" } else { "s" };
        parts.push(format!("removes {drops} adjustment{s}"));
    }
    let dues = dues(revision);
    if !dues.is_empty() {
        let days: Vec<String> = dues.into_iter().map(dmy).collect();
        parts.push(format!("{} falls due now", days.join(", ")));
    }
    let follows = revision.amends_follow.len();
    if follow && follows > 0 {
        let s = if follows == 1 { "" } else { "s" };
        parts.push(format!("{follows} adjusted date{s} take the new amount"));
    }
    let dormant = revision.dormant.len();
    if dormant > 0 {
        let s = if dormant == 1 { "" } else { "s" };
        parts.push(format!("{dormant} date{s} fall after the new end"));
    }
    parts.join(" · ")
}

/// What Save says (:891-895).
pub fn save_label(saving: bool, armed: bool, check: Option<&Revision>) -> String {
    match check {
        _ if saving => crate::kit::buttons::SAVING.to_owned(),
        _ if armed => CONFIRM.to_owned(),
        Some(revision) if revision.mode == Revised::Split => match revision.created {
            Some(created) => format!("Save from {}", dmy(created)),
            None => "Save".to_owned(),
        },
        Some(revision) if revision.mode == Revised::Unchanged => NOTHING_TO_SAVE.to_owned(),
        _ => "Save".to_owned(),
    }
}

/// What a save asks: what the last check asked, with the confirmations it
/// takes when Save was pressed twice for them (:440-443).
pub fn save_params(dry: &Dry) -> Value {
    let mut params = dry.params.clone();
    params["drop_overrides"] = json!(drops(&dry.revision) > 0);
    params["acknowledge_due"] = json!(!dues(&dry.revision).is_empty());
    params
}

/// What is said once a change is saved (`noteFrom`, :426-431).
pub fn note_from(revision: &Revision) -> String {
    let name = &revision.after.description;
    if let (Revised::Split, Some(created), Some(ended)) =
        (revision.mode, revision.created, revision.ended)
    {
        return format!(
            "{name}: new terms from {} · the earlier terms end {}",
            dmy(created),
            dmy(ended)
        );
    }
    let changed: Vec<&str> = revision
        .changed
        .iter()
        .map(|key| match key.as_str() {
            "rrule" => "schedule",
            "until_on" => "end",
            "weekend_rule" => "weekend rule",
            "dtstart" => "start",
            other => other,
        })
        .collect();
    format!("{name}: corrected ({})", changed.join(", "))
}

/// What undoing the latest change asks, first as a dry run, then to write
/// it, which confirms that payments fall due when the dry run said some
/// would (:462, :473-476).
pub fn undo_params(rule: &Rule, today: NaiveDate, checked: Option<&Undo>) -> Value {
    let id = rule.current.ids.first().copied().unwrap_or(rule.lineage_id);
    match checked {
        None => json!({ "id": id, "as_of": iso(today), "dry_run": true }),
        Some(undo) => json!({
            "id": id, "as_of": iso(today), "acknowledge_due": !undo.blockers.is_empty(),
        }),
    }
}

/// The undo button's words until it is pressed (:911).
pub fn undo_label(rule: &Rule) -> String {
    format!("undo change from {}", dmy(rule.current.dtstart))
}

/// What undoing the latest change does, between "Undo the change: " and
/// "?" (`undoSentence`, :485-501): the terms it goes back to, and what
/// happens to the adjustments and what falls due.
pub fn undo_sentence(undo: &Undo, rule: &Rule, scales: &Scales) -> String {
    let Some(earlier) = rule.parts.len().checked_sub(2).and_then(|at| rule.parts.get(at)) else {
        return String::new();
    };
    let money = in_currency(rule, scales);
    let amounts: Vec<String> = earlier.amounts.iter().map(|minor| money(*minor)).collect();
    let mut said = format!("goes back to {}, {}", amounts.join(" / "), earlier.phrase);
    if !earlier.route_names.is_empty() {
        said.push_str(&format!(", {}", earlier.route_names.join(" → ")));
    }
    said.push_str(&format!(", {}", Weekend::of(&earlier.weekend_rule).done()));
    match rule.current.until_on {
        Some(end) => said.push_str(&format!(", ending {}", dmy(end))),
        None => said.push_str(", no end"),
    }
    let back = undo.carried_back.len();
    if back > 0 {
        let s = if back == 1 { "" } else { "s" };
        said.push_str(&format!(" · {back} adjustment{s} move back"));
    }
    if !undo.lost.is_empty() {
        let lost: Vec<String> = undo
            .lost
            .iter()
            .map(|lost| format!("{} {}", lost.word, dmy(lost.occurrence_on)))
            .collect();
        said.push_str(&format!(" · lost: {}", lost.join(", ")));
    }
    if !undo.blockers.is_empty() {
        let due: Vec<String> = undo.blockers.iter().map(|b| dmy(b.occurrence_on)).collect();
        said.push_str(&format!(" · {} falls due now", due.join(", ")));
    }
    said
}

/// What is said once the latest change is undone (:482).
pub fn undone_note(rule: &Rule) -> String {
    format!(
        "{}: the change from {} is undone",
        rule.description,
        dmy(rule.current.dtstart)
    )
}

/// The head's line beside "← all rules" (RulesPanel.qml:868-880): the
/// rule's name, when it starts or started, what was recorded and when last,
/// how many adjustments are ahead, and the what-ifs that cancel it.
pub fn head_line(rule: &Rule, today: NaiveDate) -> String {
    let mut line = rule.description.clone();
    if let Some(first) = rule.parts.first() {
        let verb = if first.dtstart > today { "starts" } else { "started" };
        line.push_str(&format!("{APART}{verb} {}", dmy(first.dtstart)));
    }
    if rule.recorded.count > 0 {
        line.push_str(&format!("{APART}{} recorded", rule.recorded.count));
        if let Some(last) = &rule.recorded.last {
            line.push_str(&format!(", last {}", dmy(last.occurrence_on)));
        }
    }
    let ahead = rule.overrides.len();
    if ahead > 0 {
        let what = if ahead == 1 { "adjustment" } else { "adjustments" };
        line.push_str(&format!("{APART}{ahead} {what} ahead"));
    }
    if !rule.cancelled_in.is_empty() {
        let names: Vec<String> = rule
            .cancelled_in
            .iter()
            .map(|c| format!("“{}”", c.scenario))
            .collect();
        line.push_str(&format!("{APART}cancelled in {}", names.join(", ")));
    }
    line
}

/// The terms the rule had before each change, which the form does not
/// show (RulesPanel.qml:885-905).
pub fn earlier_lines(rule: &Rule, scales: &Scales) -> Vec<String> {
    let money = in_currency(rule, scales);
    let Some((_, earlier)) = rule.parts.split_last() else {
        return Vec::new();
    };
    earlier
        .iter()
        .map(|part| part_line(part, &money, true))
        .collect()
}
