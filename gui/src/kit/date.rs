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

use crate::model::dates::{date_of, typed};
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
