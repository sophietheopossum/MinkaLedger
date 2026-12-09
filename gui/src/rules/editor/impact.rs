//! What a change to a rule will do, before it is saved: the port of
//! modules/RuleImpact.qml's words. Every line is the core's account of the
//! book as it would be (`series.revise` as a dry run, read as a
//! [`Revision`]), so what is shown is what a save does (RuleImpact.qml:5-12):
//! whether the rule is corrected in place or changed from a date, what
//! changes, the payments around where the change starts, what stands in
//! its way, where its adjustments go, and what the forecast gains, loses
//! and reprices over the next twelve months.

use super::model::{Mode, changed_before, pending};
use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{Blocking, Revised, Revision, Rule};
use crate::model::rule::Weekend;
use crate::rules::model::in_currency;
use chrono::NaiveDate;

/// What the impact's rows are headed with (:325-331).
pub const IMPACT_HEAD: &str = "IN THE NEXT 12 MONTHS  (+ new · − gone · ~ changed)";
/// How many of its rows show until "+N more" is pressed (:162).
pub const SHOWN: usize = 8;

/// How the change is made (`modeLine`, :53-77), which is said in
/// `purple` for a change from a date that splits the rule.
pub fn mode_line(c: &Revision, rule: &Rule, today: NaiveDate, mode: Mode) -> String {
    let started = dmy(rule.current.dtstart);
    match c.mode {
        Revised::Unchanged => "Nothing changes".to_owned(),
        Revised::Split => {
            let day = |on: Option<NaiveDate>| on.map(dmy).unwrap_or_default();
            let mut line = format!(
                "Ends the current terms on {} and starts the new ones on {}",
                day(c.ended),
                day(c.created)
            );
            if let Some(anchor) = &c.anchor
                && anchor.rrule_unchanged
                && anchor.first_slot != anchor.from_on
            {
                line.push_str(&format!(
                    " — the first payment on or after {}, so it keeps its rhythm",
                    dmy(anchor.from_on)
                ));
            }
            line
        }
        Revised::InPlace => {
            let dated = c
                .changed
                .iter()
                .any(|key| matches!(key.as_str(), "rrule" | "route" | "amounts" | "dtstart"));
            let pending = pending(rule, today);
            match mode {
                Mode::From if dated && changed_before(rule) => format!(
                    "The current terms start {} and nothing of them falls before the date, so \
                     they are corrected in place",
                    dmy(c.after.dtstart)
                ),
                Mode::From if dated => format!(
                    "Nothing of {} falls before the date, so it is corrected in place",
                    rule.description
                ),
                Mode::From if pending => format!(
                    "Not tied to a date, so it applies to the current terms from {started} in place"
                ),
                Mode::From => {
                    "Not tied to a date, so it applies to the current terms in place".to_owned()
                }
                Mode::Whole if pending => format!(
                    "Corrects the terms from {started} in place — payments before then keep the \
                     earlier terms"
                ),
                Mode::Whole => {
                    "Corrects the rule in place — recorded payments keep what they recorded".into()
                }
            }
        }
    }
}

/// What changes, each before and after (`changeLines`, :79-107): the name,
/// the schedule in words, the start but for a change from a date, the end,
/// what a weekend does in the chips' words, the route, and each hop's
/// amount.
pub fn change_lines(c: &Revision, rule: &Rule, scales: &Scales) -> Vec<String> {
    let money = in_currency(rule, scales);
    let (b, a) = (&c.before, &c.after);
    let mut out = Vec::new();
    if a.description != b.description {
        out.push(format!("name: {} → {}", b.description, a.description));
    }
    if a.rrule != b.rrule {
        out.push(format!("schedule: {} → {}", b.phrase, a.phrase));
    }
    if a.dtstart != b.dtstart && c.mode != Revised::Split {
        out.push(format!("starts: {} → {}", dmy(b.dtstart), dmy(a.dtstart)));
    }
    if a.until_on != b.until_on {
        let end = |on: Option<NaiveDate>| on.map_or_else(|| "none".to_owned(), dmy);
        out.push(format!("end: {} → {}", end(b.until_on), end(a.until_on)));
    }
    if a.weekend_rule != b.weekend_rule {
        out.push(format!(
            "on a weekend: {} → {}",
            Weekend::of(&b.weekend_rule).label(),
            Weekend::of(&a.weekend_rule).label()
        ));
    }
    let (before, after) = (b.route_names.join(" → "), a.route_names.join(" → "));
    if before != after {
        out.push(format!("route: {before}  ⇒  {after}"));
    }
    for (at, now) in a.amounts.iter().enumerate() {
        let was = b.amounts.get(at);
        if was == Some(now) {
            continue;
        }
        let was = was.map(|minor| money(*minor)).unwrap_or_default();
        if a.amounts.len() == 1 {
            out.push(format!("amount: {was} → {}", money(*now)));
        } else {
            let name = a.route_names.get(at).map_or("", String::as_str);
            out.push(format!("{name} sends {was} → {}", money(*now)));
        }
    }
    out
}

/// The payments around where the change starts, after "around the
/// change:  " (`seamText`, :109-123, :189-197): each the day its money
/// moves, what it is, its amount and the days since the one before.
pub fn seam_line(c: &Revision, rule: &Rule, scales: &Scales) -> Option<String> {
    if c.seam.is_empty() {
        return None;
    }
    let money = in_currency(rule, scales);
    let parts: Vec<String> = c
        .seam
        .iter()
        .map(|s| {
            let what = match s.state.as_str() {
                "recorded" => "✓ recorded",
                "new" => "new",
                "earlier" if c.mode == Revised::Split => "old",
                "earlier" => "due",
                _ => "",
            };
            let amount = s
                .amount_minor
                .map(|minor| format!(" {}", money(minor)))
                .unwrap_or_default();
            let gap = s.gap_days.map(|days| format!(" +{days} d")).unwrap_or_default();
            format!("{} {what}{amount}{gap}", dmy(s.value_on))
        })
        .collect();
    Some(format!("around the change:  {}", parts.join("   ·   ")))
}

/// What the core refuses, when nothing below says why: an adjustment
/// removed and a payment that falls due have lines of their own
/// (:200-211).
pub fn refusal_line(c: &Revision) -> Option<String> {
    c.refusal
        .as_ref()
        .filter(|r| r.code != "would_drop" && r.code != "would_fall_due")
        .map(|r| r.message.clone())
}

/// The payments recorded under the schedule a change would move
/// (`recordedText`, :129-131, :212-223).
pub fn recorded_line(c: &Revision) -> Option<String> {
    let paid: Vec<String> = c
        .blockers
        .iter()
        .filter(|b| b.kind == Blocking::Recorded)
        .map(|b| {
            let paid = b.occurred_on.map(dmy).unwrap_or_default();
            format!("{} (paid {paid})", dmy(b.occurrence_on))
        })
        .collect();
    (!paid.is_empty()).then(|| {
        format!(
            "recorded as paid under the current schedule: {}",
            paid.join(", ")
        )
    })
}

/// The day the core says a change from a date could start, and the button
/// that makes it one, beside the payments recorded (:224-230).
pub fn suggestion(c: &Revision) -> Option<(NaiveDate, String)> {
    let recorded = c.blockers.iter().any(|b| b.kind == Blocking::Recorded);
    c.suggest_from
        .filter(|_| recorded)
        .map(|from| (from, format!("change it from {} instead", dmy(from))))
}

/// The adjustments a save removes (`droppedText`, :132-135, :232-240).
pub fn dropped_line(c: &Revision) -> Option<String> {
    let dropped: Vec<String> = c
        .blockers
        .iter()
        .filter(|b| b.kind == Blocking::Override)
        .map(|b| {
            let word = b.word.as_deref().unwrap_or("");
            let moved = b
                .moved_to
                .map(|to| format!(" → {}", dmy(to)))
                .unwrap_or_default();
            format!("{word} {}{moved}", dmy(b.occurrence_on))
        })
        .collect();
    (!dropped.is_empty()).then(|| {
        format!(
            "no longer on the new schedule, so saving removes these adjustments: {}",
            dropped.join(" · ")
        )
    })
}

/// The payments a save makes fall due now (`dueText`, :136-138,
/// :241-249).
pub fn due_line(c: &Revision) -> Option<String> {
    let due: Vec<String> = c
        .blockers
        .iter()
        .filter(|b| b.kind == Blocking::Due)
        .map(|b| {
            let moves = b.value_on.map(dmy).unwrap_or_default();
            format!("{} (money moves {moves})", dmy(b.occurrence_on))
        })
        .collect();
    (!due.is_empty()).then(|| {
        format!(
            "would fall due now: {} — make sure it isn't already paid",
            due.join(", ")
        )
    })
}

/// Adjustments, each what it did and on which day (`datesOf`, :139-141).
fn dates_of(moved: &[crate::model::reply::Moved]) -> String {
    moved
        .iter()
        .map(|m| {
            if m.word.is_empty() {
                dmy(m.occurrence_on)
            } else {
                format!("{} {}", m.word, dmy(m.occurrence_on))
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Where a change from a date puts the adjustments on or after it
/// (:252-280): with the new terms, with the earlier ones where the new
/// schedule has no payment that day, and older ones where they are.
pub fn carried_line(c: &Revision) -> Option<String> {
    (!c.carried.is_empty())
        .then(|| format!("carried to the new terms: {}", dates_of(&c.carried)))
}

pub fn left_behind_line(c: &Revision) -> Option<String> {
    (!c.left_behind.is_empty()).then(|| {
        format!(
            "stays with the earlier terms and no longer applies (it comes back if the change is \
             undone): {} — the new schedule has no payment that day",
            dates_of(&c.left_behind)
        )
    })
}

pub fn left_on_old_dates_line(c: &Revision) -> Option<String> {
    (!c.left_on_old_dates.is_empty()).then(|| {
        format!(
            "older adjustments left where they are (they no longer change any forecast): {}",
            dates_of(&c.left_on_old_dates)
        )
    })
}

/// The chip that says the adjusted dates which kept the old amount only
/// because they were moved take the new one, and which turns that off
/// (:283-292). md3e's filter chip draws its own check while it is on, where
/// the QML wrote "✓ " before its words.
pub fn follow_label(c: &Revision) -> Option<String> {
    let n = c.amends_follow.len();
    (n > 0).then(|| {
        let s = if n == 1 { "" } else { "s" };
        format!("{n} adjusted date{s} take the new amount")
    })
}

/// Beside it, which dates those are (:293-300).
pub fn follow_dates(c: &Revision) -> Option<String> {
    (!c.amends_follow.is_empty()).then(|| {
        let days: Vec<String> = c.amends_follow.iter().map(|on| dmy(*on)).collect();
        format!(
            "{} carried the old amount only because the date was moved",
            days.join(", ")
        )
    })
}

/// The adjusted dates with an amount of their own, each hop's, "rule" for
/// a hop that follows the rule (:302-312).
pub fn keep_line(c: &Revision, rule: &Rule, scales: &Scales) -> Option<String> {
    if c.amends_keep.is_empty() {
        return None;
    }
    let money = in_currency(rule, scales);
    let kept: Vec<String> = c
        .amends_keep
        .iter()
        .map(|k| {
            let amounts: Vec<String> = k
                .amounts
                .iter()
                .map(|minor| minor.map_or_else(|| "rule".to_owned(), &money))
                .collect();
            format!("{} {}", dmy(k.occurrence_on), amounts.join(" / "))
        })
        .collect();
    Some(format!(
        "keeps an amount of its own: {} — Reset it in UPCOMING to follow the rule",
        kept.join(", ")
    ))
}

/// What falls after a new end (:313-322).
pub fn dormant_line(c: &Revision) -> Option<String> {
    if c.dormant.is_empty() {
        return None;
    }
    let days: Vec<String> = c
        .dormant
        .iter()
        .map(|d| {
            let what = if d.recorded {
                "recorded"
            } else {
                d.word.as_deref().unwrap_or("adjusted")
            };
            format!("{what} {}", dmy(d.occurrence_on))
        })
        .collect();
    Some(format!(
        "after the new end, so no longer paid: {} (records stay as they are)",
        days.join(", ")
    ))
}

/// What a row of the impact is: a payment the forecast gains, loses, or
/// moves or reprices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    New,
    Gone,
    Changed,
}

impl Sign {
    pub fn glyph(self) -> &'static str {
        match self {
            Sign::New => "+",
            Sign::Gone => "−",
            Sign::Changed => "~",
        }
    }
}

/// The impact's rows, gained, then lost, then changed, each with its sign
/// before it (`impactRows`, :143-160, :338-344): the day its money moves
/// and its amount, a move and a new amount each "before → after", and
/// which leg of a chain it is after the first.
pub fn impact_rows(c: &Revision, rule: &Rule, scales: &Scales) -> Vec<(Sign, String)> {
    let Some(impact) = &c.impact else {
        return Vec::new();
    };
    let money = in_currency(rule, scales);
    let leg = |seq: i64| {
        if seq > 0 {
            format!("  (leg {})", seq + 1)
        } else {
            String::new()
        }
    };
    let paying = |sign: Sign, p: &crate::model::reply::Paying| {
        let text = format!(
            "{}  {}{}",
            dmy(p.value_on),
            money(p.amount_minor),
            leg(p.seq)
        );
        (sign, format!("{} {text}", sign.glyph()))
    };
    let mut rows: Vec<(Sign, String)> = Vec::new();
    rows.extend(impact.appears.iter().map(|p| paying(Sign::New, p)));
    rows.extend(impact.disappears.iter().map(|p| paying(Sign::Gone, p)));
    for ch in &impact.changes {
        let ((was_on, was), (now_on, now)) = (ch.before, ch.after);
        let moved = if was_on != now_on {
            format!("{} → {}", dmy(was_on), dmy(now_on))
        } else {
            dmy(now_on)
        };
        let repriced = if was != now {
            format!("  {} → {}", money(was), money(now))
        } else {
            format!("  {}", money(now))
        };
        let sign = Sign::Changed;
        rows.push((
            sign,
            format!("{} {moved}{repriced}{}", sign.glyph(), leg(ch.seq)),
        ));
    }
    rows
}

/// What shows of the rows past the first [`SHOWN`] until it is pressed
/// (:346-357).
pub fn more(hidden: usize) -> String {
    format!("+{hidden} more")
}

/// That the stored rule does not expand (:359-367).
pub fn before_error_line(c: &Revision) -> Option<String> {
    c.impact
        .as_ref()
        .and_then(|impact| impact.before_error.as_ref())
        .map(|error| {
            format!("the stored rule doesn't expand ({error}): every forecast fails until this is saved")
        })
}
