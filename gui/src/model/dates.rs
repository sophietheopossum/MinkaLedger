//! Dates as the window shows them: the day, the month and the year, with
//! no leading zeros, as 7/12/2026 (Sophie's pick, 7/12/2026). The QML wrote
//! most of its dates as the core sends them, 2026-12-07, and the rules'
//! as this does (`dmy`, modules/RulesPanel.qml:130-134,
//! modules/RuleEditor.qml:76-80). The core still takes and gives ISO
//! dates (`today::iso`), and writes them so in its refusals, which the
//! window shows with each such date as it writes one ([`shown_in`]).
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

/// `text` with each date in it that is written as the core writes one,
/// 2026-12-07, written as the window shows a date, 7/12/2026: the core's
/// refusals name their days so ("hop 2 is dated 2026-12-01 ..."), and every
/// date the window shows is d/M/yyyy (her rule). Such a date is four
/// digits, a hyphen, two digits, a hyphen and two digits, a day the calendar
/// has, and a word of its own: no letter, digit, hyphen, underscore or
/// slash touches it on either side, and no dot that a letter or a digit
/// follows, as a file's extension does, for a file is named as it is.
/// Anything else stays as it is written: 2026-13-01, which is no day,
/// 12026-01-01, 2026-12-01T10:00, or "Statement 2026-11-30.csv".
pub fn shown_in(text: &str) -> String {
    const ISO: usize = "2026-12-07".len();
    // What a date that is a word of its own has on neither side.
    let joins = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "-_/".contains(c));
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut at) = (0, 0);
    while at + ISO <= bytes.len() {
        let shaped = bytes[at..at + ISO].iter().enumerate().all(|(k, &b)| {
            if k == 4 || k == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
        // Shaped, all of it is ASCII, so `at` and its end are where
        // characters start.
        let day = if shaped {
            let after = &text[at + ISO..];
            let extension = after
                .strip_prefix('.')
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_alphanumeric()));
            if !joins(text[..at].chars().next_back()) && !joins(after.chars().next()) && !extension
            {
                typed(&text[at..at + ISO])
            } else {
                None
            }
        } else {
            None
        };
        match day {
            Some(day) => {
                out.push_str(&text[copied..at]);
                out.push_str(&dmy(day));
                at += ISO;
                copied = at;
            }
            None => at += 1,
        }
    }
    out.push_str(&text[copied..]);
    out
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

    #[test]
    fn a_date_the_core_writes_in_its_words_is_shown_as_the_window_shows_one() {
        // The core's refusal of a chain dated backwards (src/entry.rs).
        assert_eq!(
            shown_in(
                "hop 2 is dated 2026-12-01 but the hop before it is dated 2026-12-05: a chain \
                 runs forward in time"
            ),
            "hop 2 is dated 1/12/2026 but the hop before it is dated 5/12/2026: a chain runs \
             forward in time"
        );
        assert_eq!(
            shown_in("hop 2 is dated 2026-12-01 … 2026-12-05"),
            "hop 2 is dated 1/12/2026 … 5/12/2026"
        );
        // At either end, beside a stop, a comma or brackets, and after a
        // letter that is not ASCII's.
        for (said, shown) in [
            ("2027-01-01", "1/1/2027"),
            ("no such day: 2028-02-29.", "no such day: 29/2/2028."),
            ("(2026-12-31, 2027-01-01)", "(31/12/2026, 1/1/2027)"),
            ("é 2026-03-05", "é 5/3/2026"),
        ] {
            assert_eq!(shown_in(said), shown, "{said:?}");
        }
        // What is no day, or not a word of its own, or not four, two and
        // two digits, stays as the core wrote it.
        for said in [
            "2026-13-01",
            "2026-02-30",
            "2027-02-29",
            "12026-01-01",
            "2026-01-012",
            "x2026-01-01",
            "2026-01-01x",
            "2026-12-01T10:00",
            "-2026-12-01",
            "2026-12-01-",
            "a/2026-12-01",
            "2026_2026-12-01",
            "2026-1-01",
            "26-12-01",
            "payment 2026120 of 2026",
            "id 20261201",
            "Statement 2026-11-30.csv: Permission denied",
            "/home/someone/Backups/book 2026-11-30.db already exists",
            "x 2026-11-30.v2",
            "",
            "hop …",
        ] {
            assert_eq!(shown_in(said), said, "{said:?}");
        }
        // One left, the next shown.
        assert_eq!(shown_in("2026-13-01 2026-12-01"), "2026-13-01 1/12/2026");
        // Beside words that are not ASCII's, a file's name among them.
        assert_eq!(
            shown_in("on 2026-12-01 — Statement 2026-11-30.csv — refusé"),
            "on 1/12/2026 — Statement 2026-11-30.csv — refusé"
        );
    }
}
