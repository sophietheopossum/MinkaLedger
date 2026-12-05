//! The window's "today": the local date, which everything it shows is as
//! of, and which moves when the date does.
//!
//! The window stays open for days. The QML looks at the date every 60
//! seconds and, when it has turned, moves its as-of date and the two dates
//! a year either side of it and asks the book again (shell.qml:186-204);
//! otherwise a payment dated today would sit in UPCOMING as recorded and be
//! missing from the balance. Here the date is a signal ([`follow`]), so
//! what is as of today reads it and runs again when it moves.
//!
//! The clock is handed in ([`Clock`]): the window's is the local date, and
//! a test's is one it moves by hand.

use anti_webui::prelude::*;
use chrono::{Datelike, NaiveDate};
use std::rc::Rc;
use std::time::Duration;

/// How often the date is looked at (shell.qml:190).
pub const EVERY: Duration = Duration::from_secs(60);

/// Where the date comes from.
pub type Clock = Rc<dyn Fn() -> NaiveDate>;

/// The local date, as the QML's `Qt.formatDate(new Date(), "yyyy-MM-dd")`
/// is (shell.qml:80, :194) and as the core reads its own.
pub fn local() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Looks at the clock once: `today` moves if the date has, and only then,
/// so what reads it does not run again for a date that is the same
/// (shell.qml:194-197). Says whether it moved.
pub fn look(today: Signal<NaiveDate>, clock: &Clock) -> bool {
    let now = clock();
    if today.get_untracked() == now {
        return false;
    }
    today.set(now);
    true
}

/// Keeps `today` the clock's date from now on, by looking every 60 seconds
/// (shell.qml:189-192) for as long as the window has the signal. Call it
/// in the window's root.
pub fn follow(today: Signal<NaiveDate>, clock: Clock) {
    set_timeout(EVERY, move || {
        if today.is_alive() {
            look(today, &clock);
            follow(today, clock);
        }
    });
}

/// The dates the window asks the book with: today, and a year either side
/// of it (`asOf`, `horizon` and `historyFrom`, shell.qml:80-85). The chart
/// looks back as far as it looks forward, so today is in its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AsOf {
    pub today: NaiveDate,
    /// How far the projection goes: twelve months on.
    pub horizon: NaiveDate,
    /// Where the balance history starts: twelve months back.
    pub history_from: NaiveDate,
}

impl AsOf {
    pub fn of(today: NaiveDate) -> AsOf {
        AsOf {
            today,
            horizon: a_year_from(today, 1),
            history_from: a_year_from(today, -1),
        }
    }
}

/// The same day of the same month `years` on, as JavaScript's
/// `setMonth(getMonth() + 12)` has it (shell.qml:81-85): the one date with
/// no such day, 29 February into a year that has none, is 1 March.
fn a_year_from(day: NaiveDate, years: i32) -> NaiveDate {
    let year = day.year() + years;
    day.with_year(year)
        .or_else(|| NaiveDate::from_ymd_opt(year, 3, 1))
        // Past the end of chrono's calendar there is no year to go to.
        .unwrap_or(day)
}

/// A date as the core takes one and the QML writes it: `2026-12-05`.
pub fn iso(day: NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}

/// Reads a date written as [`iso`] writes it.
pub fn from_iso(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use anti_webui::core::Ui;
    use anti_webui::core::event::WindowEvent;
    use anti_webui::core::geometry::{Scale, SizeI};
    use std::cell::Cell;
    use std::time::Instant;

    pub(crate) fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// A clock a test moves by hand, and how often it was read.
    pub(crate) struct Hand {
        now: Rc<Cell<NaiveDate>>,
        reads: Rc<Cell<usize>>,
    }

    impl Hand {
        pub(crate) fn at(now: NaiveDate) -> Hand {
            Hand {
                now: Rc::new(Cell::new(now)),
                reads: Rc::default(),
            }
        }

        pub(crate) fn set(&self, now: NaiveDate) {
            self.now.set(now);
        }

        pub(crate) fn clock(&self) -> Clock {
            let (now, reads) = (self.now.clone(), self.reads.clone());
            Rc::new(move || {
                reads.set(reads.get() + 1);
                now.get()
            })
        }

        fn reads(&self) -> usize {
            self.reads.get()
        }
    }

    #[test]
    fn a_look_moves_today_when_the_date_has_turned_and_only_then() {
        let hand = Hand::at(day(2026, 12, 5));
        let clock = hand.clock();
        let today = signal(day(2026, 12, 5));
        // What reads the date runs once now, and again each time it moves.
        let runs = Rc::new(Cell::new(0));
        let counted = runs.clone();
        effect(move || {
            today.get();
            counted.set(counted.get() + 1);
        });
        assert_eq!(runs.get(), 1);

        assert!(!look(today, &clock), "the same date");
        assert!(!look(today, &clock));
        assert_eq!(runs.get(), 1, "nothing ran again");

        hand.set(day(2026, 12, 6));
        assert!(look(today, &clock));
        assert_eq!(today.get_untracked(), day(2026, 12, 6));
        assert_eq!(runs.get(), 2);
        assert!(!look(today, &clock));
        assert_eq!(runs.get(), 2);

        // A clock put back is followed too: the date is the clock's.
        hand.set(day(2026, 12, 5));
        assert!(look(today, &clock));
        assert_eq!(today.get_untracked(), day(2026, 12, 5));
        assert_eq!(runs.get(), 3);
    }

    #[test]
    fn the_date_is_looked_at_every_60_seconds_while_the_window_is_open() {
        let hand = Hand::at(day(2026, 12, 31));
        let clock = hand.clock();
        let made: Rc<Cell<Option<Signal<NaiveDate>>>> = Rc::default();
        let out = made.clone();
        let mut ui = Ui::new(move || {
            let today = signal(clock());
            follow(today, clock);
            out.set(Some(today));
            div()
        });
        ui.handle_event(WindowEvent::Resized {
            size: SizeI::new(200, 100),
            scale: Scale::ONE,
        });
        ui.update();
        let today = made.get().expect("the root ran");
        assert_eq!(hand.reads(), 1, "read once, for the first date");
        // The toolkit sets a timer by the real clock, so each look is due
        // a minute after the one before was made, which is just now.
        let in_seconds = |seconds: u64| Instant::now() + Duration::from_secs(seconds);

        // The date turns at once, and nothing has looked yet.
        hand.set(day(2027, 1, 1));
        ui.tick(in_seconds(59));
        assert_eq!(hand.reads(), 1);
        assert_eq!(today.get_untracked(), day(2026, 12, 31));
        assert!(ui.next_deadline(Instant::now()).is_some(), "a look is due");

        // The first look, a minute in.
        ui.tick(in_seconds(61));
        assert_eq!(hand.reads(), 2);
        assert_eq!(today.get_untracked(), day(2027, 1, 1));

        // The next is a minute after that one and no sooner, and so on.
        ui.tick(in_seconds(59));
        assert_eq!(hand.reads(), 2);
        ui.tick(in_seconds(61));
        assert_eq!(hand.reads(), 3);
        assert_eq!(today.get_untracked(), day(2027, 1, 1));
        hand.set(day(2027, 1, 2));
        ui.tick(in_seconds(59));
        assert_eq!(today.get_untracked(), day(2027, 1, 1));
        ui.tick(in_seconds(61));
        assert_eq!(hand.reads(), 4);
        assert_eq!(today.get_untracked(), day(2027, 1, 2));
        assert!(ui.next_deadline(Instant::now()).is_some());
    }

    #[test]
    fn the_window_asks_a_year_either_side_of_today() {
        assert_eq!(
            AsOf::of(day(2026, 12, 5)),
            AsOf {
                today: day(2026, 12, 5),
                horizon: day(2027, 12, 5),
                history_from: day(2025, 12, 5),
            }
        );
        // 29 February has no day a year either side: JavaScript's setMonth
        // rolls it to 1 March.
        let leap = AsOf::of(day(2028, 2, 29));
        assert_eq!(leap.horizon, day(2029, 3, 1));
        assert_eq!(leap.history_from, day(2027, 3, 1));
        // Into a leap year the 28th stays the 28th.
        assert_eq!(AsOf::of(day(2027, 2, 28)).horizon, day(2028, 2, 28));
        assert_eq!(AsOf::of(day(2026, 12, 31)).horizon, day(2027, 12, 31));
    }

    #[test]
    fn a_date_is_written_and_read_as_the_core_takes_it() {
        assert_eq!(iso(day(2026, 12, 5)), "2026-12-05");
        assert_eq!(iso(day(2027, 1, 31)), "2027-01-31");
        assert_eq!(from_iso("2026-12-05"), Some(day(2026, 12, 5)));
        for odd in ["", "5/12/2026", "2026-13-01", "2026-02-30", "today"] {
            assert_eq!(from_iso(odd), None, "{odd}");
        }
    }
}
