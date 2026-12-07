//! Dates as the window shows them: the day, the month and the year, with
//! no leading zeros, as 7/12/2026 (Sophie's pick, 7/12/2026). The QML wrote
//! most of its dates as the core sends them, 2026-12-07, and the rules'
//! as this does (`dmy`, modules/RulesPanel.qml:130-134,
//! modules/RuleEditor.qml:76-80). The core still takes and gives ISO
//! dates (`today::iso`).
//!
//! The rule is md3e's `DateFormat::DayMonthYear`, the one the window's date
//! fields write a picked or entered date in, so a date reads the same in a
//! field and beside it. A date field takes what md3e's `Date::parse` takes,
//! d/M/yyyy or yyyy-mm-dd ([`typed`]).

use anti_webui_md3e::components::{Date, DateFormat};
use chrono::{Datelike, NaiveDate};

/// The widest date: two digits of day, two of month and four of year. A
/// column of dates is as wide as this is in its font, and each date is set
/// at its right, so the years line up whatever the day and the month.
pub const WIDEST: &str = "00/00/0000";

/// `day` as the window shows it: 7/12/2026.
pub fn dmy(day: NaiveDate) -> String {
    DateFormat::DayMonthYear.write(date_of(day))
}

/// `day` as md3e's date picker and date field hold it.
pub fn date_of(day: NaiveDate) -> Date {
    Date::new(day.year(), day.month(), day.day())
}

/// The day `text` says, typed as d/M/yyyy (7/12/2026 or 07/12/2026) or as
/// the core writes one (2026-12-07), with spaces around it or not; none for
/// anything else, or a day its month does not have (`Date::parse`).
pub fn typed(text: &str) -> Option<NaiveDate> {
    let date = Date::parse(text)?;
    NaiveDate::from_ymd_opt(date.year, date.month, date.day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::today::iso;
    use crate::today::tests::day;

    #[test]
    fn a_date_is_shown_day_month_year_with_no_leading_zeros() {
        assert_eq!(dmy(day(2026, 12, 7)), "7/12/2026");
        assert_eq!(dmy(day(2027, 1, 1)), "1/1/2027");
        assert_eq!(dmy(day(2026, 12, 31)), "31/12/2026");
        assert_eq!(dmy(day(2028, 2, 29)), "29/2/2028");
        // As the QML's `dmy` writes the rules' dates
        // (modules/RulesPanel.qml:130-134): parseInt of the day and the
        // month, so no zero in front of either.
        assert_eq!(dmy(day(2026, 3, 5)), "5/3/2026");
    }

    #[test]
    fn no_date_is_wider_than_the_widest() {
        // In monospace a date's width is its count of letters.
        for on in [
            day(2026, 12, 31),
            day(2026, 1, 1),
            day(2026, 11, 9),
            day(2027, 6, 30),
        ] {
            assert!(dmy(on).len() <= WIDEST.len(), "{}", dmy(on));
        }
        assert_eq!(dmy(day(2026, 12, 31)).len(), WIDEST.len());
    }

    #[test]
    fn a_date_is_typed_as_the_window_shows_it_or_as_the_core_writes_it() {
        for text in [
            "7/12/2026",
            "07/12/2026",
            "2026-12-07",
            " 7/12/2026 ",
            "7/12/2026\t",
        ] {
            assert_eq!(typed(text), Some(day(2026, 12, 7)), "{text:?}");
        }
        // Handed to the core as it takes a date.
        assert_eq!(typed("7/12/2026").map(iso).as_deref(), Some("2026-12-07"));
        assert_eq!(typed("29/2/2028"), Some(day(2028, 2, 29)));
        // What is not a date, or a day its month does not have.
        for text in [
            "",
            "today",
            "31/2/2026",
            "29/2/2027",
            "2026-02-31",
            "2026-2-7",
            "7/12/26",
            "7-12-2026",
            "12/2026",
            "7/12/2026/1",
            "0/12/2026",
            "7/13/2026",
            "7/12/0000",
            "2026/12/07",
            "+7/12/2026",
        ] {
            assert_eq!(typed(text), None, "{text:?}");
        }
    }
}
