//! A recurring payment's rule: what the form for a new one builds from
//! the preset chosen (modules/SeriesForm.qml:142-159), and the preset a
//! rule that is stored is read back into, for the rules' editor
//! (modules/RuleEditor.qml:87-111). The text is RFC 5545's RRULE body, as
//! the core takes it; nothing here asks the core.
//!
//! Two rules differ from the QML's. Monthly on the 29th, 30th or 31st was
//! `BYMONTHDAY=31`, which RFC 5545 skips in every month without that day:
//! the 31st paid seven times a year. Here it is that day, or the month's
//! last day when the month is shorter (Sophie's pick, 7/12/2026): the days
//! from the 28th to it, of which the last the month has
//! (`BYMONTHDAY=28,29,30,31;BYSETPOS=-1`). A rule of a plain 29th, 30th or
//! 31st, which the QML wrote, is read back as a custom rule, never as the
//! monthly preset, so that saving an old rule never changes what it does.
//!
//! And yearly from 29 February was `FREQ=YEARLY`, which RFC 5545 pays only
//! in leap years. Here it is 29 February, or 28 February in a year without
//! it, as the 29th to the 31st are the month's last day in a shorter month
//! ([`YEARLY_LEAP_DAY`]); yearly from any other day is `FREQ=YEARLY` still,
//! and both are read back as the yearly preset.

use chrono::{Datelike, NaiveDate};

/// The presets, in the order the form offers them (SeriesForm.qml:357-366).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    /// On a day of the month.
    MonthlyDay,
    /// On the last weekday of the month, payday.
    Payday,
    /// On the last day of the month.
    MonthlyLast,
    /// On a weekday, every week, every two weeks or every four.
    Weekly,
    Fortnightly,
    FourWeekly,
    /// On the start date's day and month.
    Yearly,
    /// Any rule, typed.
    Custom,
}

impl Preset {
    pub const ALL: [Preset; 8] = [
        Preset::MonthlyDay,
        Preset::Payday,
        Preset::MonthlyLast,
        Preset::Weekly,
        Preset::Fortnightly,
        Preset::FourWeekly,
        Preset::Yearly,
        Preset::Custom,
    ];

    /// Its button's words (SeriesForm.qml:358-365).
    pub fn label(self) -> &'static str {
        match self {
            Preset::MonthlyDay => "monthly",
            Preset::Payday => "last working day",
            Preset::MonthlyLast => "last of month",
            Preset::Weekly => "weekly",
            Preset::Fortnightly => "fortnightly",
            Preset::FourWeekly => "4-weekly",
            Preset::Yearly => "yearly",
            Preset::Custom => "custom…",
        }
    }

    /// Whether it is on a day of the month (`needsDay`, SeriesForm.qml:157).
    pub fn needs_day(self) -> bool {
        self == Preset::MonthlyDay
    }

    /// Whether it is on a weekday (`needsWeekday`, SeriesForm.qml:158-159).
    pub fn needs_weekday(self) -> bool {
        matches!(
            self,
            Preset::Weekly | Preset::Fortnightly | Preset::FourWeekly
        )
    }
}

/// A day of the week, as a weekly rule names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    /// From Monday, as the form offers them (SeriesForm.qml:394).
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    /// What RFC 5545 calls it.
    pub fn code(self) -> &'static str {
        match self {
            Weekday::Mon => "MO",
            Weekday::Tue => "TU",
            Weekday::Wed => "WE",
            Weekday::Thu => "TH",
            Weekday::Fri => "FR",
            Weekday::Sat => "SA",
            Weekday::Sun => "SU",
        }
    }

    /// Its chip's words, where the QML's button said the code
    /// (SeriesForm.qml:397).
    pub fn label(self) -> &'static str {
        match self {
            Weekday::Mon => "Mon",
            Weekday::Tue => "Tue",
            Weekday::Wed => "Wed",
            Weekday::Thu => "Thu",
            Weekday::Fri => "Fri",
            Weekday::Sat => "Sat",
            Weekday::Sun => "Sun",
        }
    }
}

/// Where a payment that falls on a weekend goes: its value date only, the
/// slot it fills stays (the core's `recur::business_adjust`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weekend {
    Leave,
    Earlier,
    Later,
    /// Later, unless that is in the next month, then earlier: what UK
    /// direct debits do.
    LaterSameMonth,
}

impl Weekend {
    /// In the order the form offers them (SeriesForm.qml:584-589).
    pub const ALL: [Weekend; 4] = [
        Weekend::Leave,
        Weekend::Earlier,
        Weekend::Later,
        Weekend::LaterSameMonth,
    ];

    /// The core's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Weekend::Leave => "none",
            Weekend::Earlier => "before",
            Weekend::Later => "after",
            Weekend::LaterSameMonth => "modified_after",
        }
    }

    /// Its chip's words (SeriesForm.qml:585-588).
    pub fn label(self) -> &'static str {
        match self {
            Weekend::Leave => "leave it",
            Weekend::Earlier => "move earlier",
            Weekend::Later => "move later",
            Weekend::LaterSameMonth => "later, same month",
        }
    }

    /// The one the core's `word` is, and for any other word none moves,
    /// as the QML read one (`weekendWords`, RuleImpact.qml:45-48,
    /// RuleEditor.qml:140-143).
    pub fn of(word: &str) -> Weekend {
        Weekend::ALL
            .into_iter()
            .find(|weekend| weekend.word() == word)
            .unwrap_or(Weekend::Leave)
    }

    /// What it does, as the rules' editor says it of a rule's terms
    /// (`weekendWords`, RuleEditor.qml:140-143).
    pub fn done(self) -> &'static str {
        match self {
            Weekend::Leave => "weekends left as they are",
            Weekend::Earlier => "weekends moved earlier",
            Weekend::Later => "weekends moved later",
            Weekend::LaterSameMonth => "weekends moved later in the same month",
        }
    }

    /// What it does, as the rules panel says it among a rule's terms, and
    /// nothing for a rule that leaves weekends as they are
    /// (`weekendPhrase`, RulesPanel.qml:143-147).
    pub fn phrase(self) -> &'static str {
        match self {
            Weekend::Leave => "",
            Weekend::Earlier => "weekends: move earlier",
            Weekend::Later => "weekends: move later",
            Weekend::LaterSameMonth => "weekends: later, same month",
        }
    }
}

/// When the payments end (`endMode`, SeriesForm.qml:59-63,
/// RuleEditor.qml:59): most recurring payments do not recur forever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Never,
    OnDate,
    After,
}

impl Ends {
    /// In the order the form for a new one offers them
    /// (SeriesForm.qml:529-533); the rules' editor offers the first two
    /// (RuleEditor.qml:755-768).
    pub const ALL: [Ends; 3] = [Ends::Never, Ends::OnDate, Ends::After];

    pub fn label(self) -> &'static str {
        match self {
            Ends::Never => "never",
            Ends::OnDate => "on a date",
            Ends::After => "after N payments",
        }
    }
}

/// A date a rule lands on, as `series.preview` answers it: its slot, the
/// day it is paid on once it is moved off a weekend, and whether it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub occurrence_on: NaiveDate,
    pub value_on: NaiveDate,
    pub moved: bool,
}

/// What `series.preview` answered, if it reads: `{ dates: [{ occurrence_on,
/// value_on, moved }] }`.
pub fn slots(answer: &serde_json::Value) -> Option<Vec<Slot>> {
    let day = |row: &serde_json::Value, key: &str| {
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

/// A whole number typed, with spaces around it or not, inside `range`: a
/// monthly rule's day, or how many payments.
pub fn number_in(text: &str, range: std::ops::RangeInclusive<u32>) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|n| range.contains(n))
}

/// The days a monthly rule can be on (SeriesForm.qml:389).
pub const DAYS: std::ops::RangeInclusive<u32> = 1..=31;
/// The last day that every month has.
const EVERY_MONTH: u32 = 28;

/// Monthly on `day`, a day of [`DAYS`]: up to the 28th that day, and from
/// the 29th that day or the month's last when it is shorter (Sophie's pick,
/// 7/12/2026).
pub fn monthly_on(day: u32) -> String {
    if day <= EVERY_MONTH {
        return format!("FREQ=MONTHLY;BYMONTHDAY={day}");
    }
    let days: Vec<String> = (EVERY_MONTH..=day).map(|d| d.to_string()).collect();
    format!("FREQ=MONTHLY;BYMONTHDAY={};BYSETPOS=-1", days.join(","))
}

/// Yearly from 29 February: that day in a leap year, and 28 February in
/// any other, the last of the two that February has.
pub const YEARLY_LEAP_DAY: &str = "FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=28,29;BYSETPOS=-1";

/// Yearly, on the start's day and month: from 29 February
/// [`YEARLY_LEAP_DAY`], and from any other day, or with no start yet,
/// `FREQ=YEARLY`, which RFC 5545 puts on the start's day and month.
pub fn yearly_from(start: Option<NaiveDate>) -> &'static str {
    match start {
        Some(start) if (start.month(), start.day()) == (2, 29) => YEARLY_LEAP_DAY,
        _ => "FREQ=YEARLY",
    }
}

/// The rule a preset makes (`rrule`, SeriesForm.qml:144-155): `day` for
/// the monthly one, `weekday` for the weekly ones, `start`, the first
/// date, if it is one, for the yearly one, and for a custom rule what is
/// typed, without the spaces around it.
pub fn rrule(
    preset: Preset,
    day: u32,
    weekday: Weekday,
    custom: &str,
    start: Option<NaiveDate>,
) -> String {
    let on = weekday.code();
    match preset {
        Preset::MonthlyDay => monthly_on(day),
        Preset::MonthlyLast => "FREQ=MONTHLY;BYMONTHDAY=-1".to_owned(),
        Preset::Payday => "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1".to_owned(),
        Preset::Weekly => format!("FREQ=WEEKLY;BYDAY={on}"),
        Preset::Fortnightly => format!("FREQ=WEEKLY;INTERVAL=2;BYDAY={on}"),
        Preset::FourWeekly => format!("FREQ=WEEKLY;INTERVAL=4;BYDAY={on}"),
        Preset::Yearly => yearly_from(start).to_owned(),
        Preset::Custom => custom.trim().to_owned(),
    }
}

/// A rule as the form's presets hold it: the preset, and the day and the
/// weekday, which are the 1st and Monday where the preset has none, as the
/// QML's are (RuleEditor.qml:94-111).
// The rules' editor reads a rule back into one, and is not built yet:
// until it is, only the tests do.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub preset: Preset,
    pub day: u32,
    pub weekday: Weekday,
}

#[allow(dead_code)]
impl Rule {
    fn of(preset: Preset, day: u32, weekday: Weekday) -> Rule {
        Rule {
            preset,
            day,
            weekday,
        }
    }
}

/// The preset that makes `text`, with its day and weekday, or [`Preset::Custom`]
/// for any rule no preset makes letter for letter, once the spaces around
/// it are gone (`presetOf`, RuleEditor.qml:87-111): a rule is shown as the
/// custom rule it is rather than squeezed into a preset that would save
/// another. So a plain 29th, 30th or 31st is custom, as no preset makes it
/// now. Yearly from 29 February is the yearly preset, as `FREQ=YEARLY` is:
/// which of the two it makes is the start's to say.
#[allow(dead_code)]
pub fn rule_of(text: &str) -> Rule {
    let text = text.trim();
    if text == YEARLY_LEAP_DAY {
        return Rule::of(Preset::Yearly, 1, Weekday::Mon);
    }
    let made = |rule: &Rule| rrule(rule.preset, rule.day, rule.weekday, "", None) == text;
    let monthly = DAYS.map(|day| Rule::of(Preset::MonthlyDay, day, Weekday::Mon));
    let weekly = [Preset::Weekly, Preset::Fortnightly, Preset::FourWeekly]
        .into_iter()
        .flat_map(|preset| Weekday::ALL.map(|weekday| Rule::of(preset, 1, weekday)));
    let plain = [Preset::Payday, Preset::MonthlyLast, Preset::Yearly]
        .map(|preset| Rule::of(preset, 1, Weekday::Mon));
    monthly
        .chain(weekly)
        .chain(plain)
        .find(made)
        .unwrap_or(Rule::of(Preset::Custom, 1, Weekday::Mon))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(year, month, day)
    }

    #[test]
    fn each_preset_makes_the_qmls_rule_and_the_monthly_one_its_own_from_the_29th() {
        // SeriesForm.qml:146-153.
        let mon = Weekday::Mon;
        let start = day(2026, 12, 5);
        assert_eq!(
            rrule(Preset::MonthlyDay, 1, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=1"
        );
        assert_eq!(
            rrule(Preset::MonthlyDay, 28, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=28"
        );
        // Her rule for the 29th, 30th and 31st (7/12/2026).
        assert_eq!(
            rrule(Preset::MonthlyDay, 29, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=28,29;BYSETPOS=-1"
        );
        assert_eq!(
            rrule(Preset::MonthlyDay, 30, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=28,29,30;BYSETPOS=-1"
        );
        assert_eq!(
            rrule(Preset::MonthlyDay, 31, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=28,29,30,31;BYSETPOS=-1"
        );
        assert_eq!(
            rrule(Preset::MonthlyLast, 5, mon, "", start),
            "FREQ=MONTHLY;BYMONTHDAY=-1"
        );
        assert_eq!(
            rrule(Preset::Payday, 5, mon, "", start),
            "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1"
        );
        assert_eq!(
            rrule(Preset::Weekly, 5, Weekday::Fri, "", start),
            "FREQ=WEEKLY;BYDAY=FR"
        );
        assert_eq!(
            rrule(Preset::Fortnightly, 5, Weekday::Sun, "", start),
            "FREQ=WEEKLY;INTERVAL=2;BYDAY=SU"
        );
        assert_eq!(
            rrule(Preset::FourWeekly, 5, Weekday::Tue, "", start),
            "FREQ=WEEKLY;INTERVAL=4;BYDAY=TU"
        );
        assert_eq!(rrule(Preset::Yearly, 5, mon, "x", start), "FREQ=YEARLY");
        assert_eq!(
            rrule(Preset::Custom, 5, mon, "  FREQ=DAILY;INTERVAL=3 ", start),
            "FREQ=DAILY;INTERVAL=3"
        );
        // The labels, in the QML's order.
        assert_eq!(
            Preset::ALL.map(Preset::label),
            [
                "monthly",
                "last working day",
                "last of month",
                "weekly",
                "fortnightly",
                "4-weekly",
                "yearly",
                "custom…"
            ]
        );
        assert_eq!(
            Weekday::ALL.map(Weekday::label),
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        );
        assert_eq!(
            Weekend::ALL.map(Weekend::word),
            ["none", "before", "after", "modified_after"]
        );
    }

    #[test]
    fn yearly_from_29_february_is_that_day_or_28_february_and_from_any_other_day_plain() {
        let yearly = |start| rrule(Preset::Yearly, 1, Weekday::Mon, "", start);
        assert_eq!(
            yearly(day(2028, 2, 29)),
            "FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=28,29;BYSETPOS=-1"
        );
        assert_eq!(yearly(day(2024, 2, 29)), YEARLY_LEAP_DAY);
        for start in [
            day(2027, 2, 28),
            day(2028, 2, 28),
            day(2028, 3, 1),
            day(2026, 12, 29),
            None,
        ] {
            assert_eq!(yearly(start), "FREQ=YEARLY", "{start:?}");
        }
        // The start makes no other preset's rule.
        let leap = day(2028, 2, 29);
        assert_eq!(
            rrule(Preset::MonthlyDay, 29, Weekday::Mon, "", leap),
            "FREQ=MONTHLY;BYMONTHDAY=28,29;BYSETPOS=-1"
        );
        assert_eq!(
            rrule(Preset::Custom, 1, Weekday::Mon, "FREQ=YEARLY", leap),
            "FREQ=YEARLY"
        );
        // Both are read back as the yearly preset.
        let yearly_preset = Rule::of(Preset::Yearly, 1, Weekday::Mon);
        for text in [
            YEARLY_LEAP_DAY,
            "  FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=28,29;BYSETPOS=-1 ",
            "FREQ=YEARLY",
        ] {
            assert_eq!(rule_of(text), yearly_preset, "{text:?}");
        }
    }

    #[test]
    fn every_rule_a_preset_makes_is_read_back_into_that_preset() {
        let mut seen = 0;
        for preset in Preset::ALL {
            if preset == Preset::Custom {
                continue;
            }
            let days: Vec<u32> = if preset.needs_day() {
                DAYS.collect()
            } else {
                vec![1]
            };
            let weekdays: Vec<Weekday> = if preset.needs_weekday() {
                Weekday::ALL.to_vec()
            } else {
                vec![Weekday::Mon]
            };
            // The yearly one from 29 February and from any other day.
            let starts = if preset == Preset::Yearly {
                vec![day(2028, 2, 29), day(2026, 12, 5)]
            } else {
                vec![day(2026, 12, 5)]
            };
            for &day in &days {
                for &weekday in &weekdays {
                    for &start in &starts {
                        let rule = Rule::of(preset, day, weekday);
                        let text = rrule(preset, day, weekday, "", start);
                        assert_eq!(rule_of(&text), rule, "{text}");
                        // With spaces around it, as the QML's `trim` takes it.
                        assert_eq!(rule_of(&format!("  {text} ")), rule, "{text}");
                        seen += 1;
                    }
                }
            }
        }
        // 31 days, three weekly presets of seven days, and three presets
        // with neither, the yearly one from two starts.
        assert_eq!(seen, 31 + 3 * 7 + 3 + 1);
    }

    #[test]
    fn a_rule_no_preset_makes_is_custom_and_so_is_a_plain_29th_30th_or_31st() {
        let custom = Rule::of(Preset::Custom, 1, Weekday::Mon);
        for text in [
            // What the QML wrote for these days: each skips the months
            // without it, so the monthly preset, which no longer does,
            // would save another rule (her rule, 7/12/2026).
            "FREQ=MONTHLY;BYMONTHDAY=29",
            "FREQ=MONTHLY;BYMONTHDAY=30",
            "FREQ=MONTHLY;BYMONTHDAY=31",
            // No preset makes these.
            "",
            "FREQ=MONTHLY;BYMONTHDAY=0",
            "FREQ=MONTHLY;BYMONTHDAY=32",
            "FREQ=MONTHLY;BYMONTHDAY=01",
            "FREQ=MONTHLY;BYMONTHDAY=+5",
            "FREQ=MONTHLY;BYMONTHDAY=1,15",
            "FREQ=MONTHLY;BYMONTHDAY=29,30,31;BYSETPOS=-1",
            "FREQ=MONTHLY;BYMONTHDAY=28,30;BYSETPOS=-1",
            "FREQ=MONTHLY;BYMONTHDAY=28;BYSETPOS=-1",
            "FREQ=MONTHLY;INTERVAL=3;BYMONTHDAY=1",
            "FREQ=MONTHLY;BYDAY=FR;BYSETPOS=-1",
            "FREQ=WEEKLY;BYDAY=MO,FR",
            "FREQ=WEEKLY;INTERVAL=3;BYDAY=MO",
            "FREQ=WEEKLY",
            "FREQ=YEARLY;BYMONTH=12;BYMONTHDAY=25",
            "FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=28,29",
            "FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=28,29;BYSETPOS=1",
            "FREQ=YEARLY;BYMONTH=3;BYMONTHDAY=28,29;BYSETPOS=-1",
            "freq=yearly;bymonth=2;bymonthday=28,29;bysetpos=-1",
            "FREQ=DAILY",
            "freq=yearly",
        ] {
            assert_eq!(rule_of(text), custom, "{text:?}");
        }
    }
}
