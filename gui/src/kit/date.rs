//! The date field: md3e's (the fork's `date_field`), in monospace, showing
//! a date as the window does, 7/12/2026, and taking one typed that way or as
//! the core writes one, 2026-12-07 (Sophie's pick, 7/12/2026). Its calendar
//! starts its weeks on Monday, as her shell's does, and marks the window's
//! own today (`today.rs`), the local date, where md3e's would mark the day
//! in UTC.
//!
//! The QML's date fields were plain fields of typed ISO text, checked only
//! for being 10 letters long before a form would save (`Field.numeric`,
//! modules/EntryForm.qml:345-352, :88; "a stop's date needs YYYY-MM-DD",
//! :584). Here a text that is not a date says so under the field once Enter
//! is pressed or the field is left, a date typed in ISO is written as the
//! window shows one then, and a picked day is written the same way. What a
//! form hands the core is the ISO date ([`for_core`]).

use crate::model::dates::{WIDEST, date_of, dmy, typed};
use crate::theme::{FIELD_W, MONO_FAMILY};
use crate::today::iso;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    DateFieldStyle, DateFormat, DatePickerStyle, TextFieldStyle, date_field as md3e_date_field,
};
use chrono::NaiveDate;
use std::rc::Rc;

/// What an empty date field hints at while it has the focus.
pub const HINT: &str = "d/M/yyyy";
/// What a date field says under it of a text that is no date, in the
/// window's lower case where md3e's says "Not a date".
pub const NOT_A_DATE: &str = "not a date";

/// How wide a date field is where it does not share a row's width: room
/// for 10/12/2026 and md3e's calendar button, wider than the QML's plain
/// fields of typed text.
pub const DATE_W: f32 = 160.0;

/// How wide a list's column of dates is, of `size` in monospace: the
/// widest date, "00/00/0000", to the whole pixel above. A date is set at
/// its right, so a day or a month of one digit does not move the year
/// (UPCOMING's, the payments register's).
pub fn column_w(size: f32) -> f32 {
    let style = Style::default()
        .font_family(MONO_FAMILY)
        .text_size(size)
        .line_height(LineHeight::Normal);
    svg::measure_text(WIDEST, &style).0.ceil()
}

/// Monday, as md3e counts the days of the week from Sunday.
const MONDAY: u32 = 1;

/// The day a date field holds, as the core takes one, 2026-12-07; none
/// while it holds no date.
pub fn for_core(text: &str) -> Option<String> {
    typed(text).map(iso)
}

/// A date field bound to `text`, the text as it is typed, whose calendar
/// marks `today`: md3e's date field, with `style`'s label and the rest of
/// what a field says, in monospace and hinting at [`HINT`]. As wide as an
/// md3e field unless `.w(..)` says otherwise.
///
/// md3e's calendar takes the day it marks as today once, when the field is
/// built, so the field is built again when the window's date turns, with
/// the style `style` gives then. What is typed is `text`'s, and stays.
pub fn date_field(
    text: Signal<String>,
    today: Signal<NaiveDate>,
    style: impl Fn() -> TextFieldStyle + 'static,
) -> Div {
    date_field_hinting(text, today, HINT, style)
}

/// The same, hinting at `hint` while it is empty and has the focus: what
/// a field left blank means, "same day" for a chain's stop, say
/// (modules/EntryForm.qml:420).
pub fn date_field_hinting(
    text: Signal<String>,
    today: Signal<NaiveDate>,
    hint: &'static str,
    style: impl Fn() -> TextFieldStyle + 'static,
) -> Div {
    let style = Rc::new(style);
    div().flex_none().w(FIELD_W).child(dyn_view(move || {
        let today = today.get();
        let style = style.clone();
        untrack(move || {
            md3e_date_field(
                text,
                DateFieldStyle::new()
                    .format(DateFormat::DayMonthYear)
                    .invalid_text(NOT_A_DATE)
                    .field(style().font_family(MONO_FAMILY).placeholder(hint))
                    .calendar(
                        DatePickerStyle::new()
                            .today(date_of(today))
                            .first_weekday(MONDAY),
                    ),
            )
            .w_full()
        })
    }))
}

/// A form's date that is today's and moves with it, until a date is typed
/// or picked in its field: the payment's date, and a recurring payment's
/// start. The QML's were bound to today until the form's first save or
/// clear, and stopped following then (modules/EntryForm.qml:172 against
/// :351, modules/SeriesForm.qml:164 against :423); this follows again
/// after each ([`Following::restart`]).
#[derive(Clone, Copy)]
pub struct Following {
    /// The field's text.
    text: Signal<String>,
    /// Whether the date is the form's own, today's, and so moves with it.
    on: Signal<bool>,
    /// The date written while it followed today.
    written: Signal<String>,
}

impl Following {
    /// `text`, which holds `today` as the window shows a date, following
    /// today.
    pub fn new(text: Signal<String>, today: NaiveDate) -> Following {
        Following {
            text,
            on: signal(true),
            written: signal(dmy(today)),
        }
    }

    /// Whether the date is today's and moves with it.
    #[cfg(test)]
    pub fn follows(self) -> bool {
        self.on.get_untracked()
    }

    /// Something was typed in the field: the date follows today no more.
    pub fn stop(self) {
        self.on.set(false);
    }

    /// The date is `today`'s again, and follows today: the form was
    /// emptied.
    pub fn restart(self, today: NaiveDate) {
        self.on.set(true);
        self.follow(today);
    }

    /// The date is `today`'s, while it follows today.
    fn follow(self, today: NaiveDate) {
        if self.on.get_untracked() {
            let date = dmy(today);
            self.written.set(date.clone());
            self.text.set_if_changed(date);
        }
    }

    /// Keeps it so, as `today` moves: the date moves with it while it
    /// follows, and a date typed or picked, any that is not the one written
    /// here, ends that until it [`restart`](Following::restart)s.
    pub fn watch(self, today: Signal<NaiveDate>) {
        effect(move || {
            let today = today.get();
            untrack(|| self.follow(today));
        });
        effect(move || {
            let date = self.text.get();
            untrack(|| {
                if self.on.get() && self.written.with(|written| *written != date) {
                    self.on.set(false);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_core_is_handed_the_iso_date_of_either_form() {
        assert_eq!(for_core("7/12/2026").as_deref(), Some("2026-12-07"));
        assert_eq!(for_core("2026-12-07").as_deref(), Some("2026-12-07"));
        assert_eq!(for_core(" 1/1/2027 ").as_deref(), Some("2027-01-01"));
        for refused in ["", "31/2/2026", "2026-02-31", "7.12.2026", "tomorrow"] {
            assert_eq!(for_core(refused), None, "{refused:?}");
        }
    }
}
