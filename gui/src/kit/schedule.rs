//! What a recurring payment's rule is chosen with, for the form for a new
//! one (`series`) and the rules' editor (`rules::editor`), which ask the
//! same of it in the same words (modules/SeriesForm.qml:352-412, :518-639;
//! modules/RuleEditor.qml:673-840): how often, as one of eight presets,
//! its day or its weekday, a rule typed, when it ends, what it does on a
//! weekend, and a box with the rule as it is written and the dates it
//! lands on.
//!
//! Each row that picks one of a few values is md3e's filter chips
//! (`chips`), the weekdays Mon to Sun where the QML wrote MO to SU. A day
//! that is none is said under the day's field once it is entered, where
//! the QML kept the last day that was one and said nothing
//! (SeriesForm.qml:387-391), or marked the field (RuleEditor.qml:227-235).
//! What a form makes of what is chosen, the rule's text and whether it
//! may be sent, is the form's.

use super::chips::{chip_row, choice};
use super::rows::{beside, shown_while};
use crate::model::rule::{Ends, Preset, Weekday, Weekend};
use crate::theme::*;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};
use std::rc::Rc;

/// What the day's field says of a day that is none.
pub const NOT_A_DAY: &str = "a day of the month, from 1 to 31";
/// What the custom rule hints at (SeriesForm.qml:410, RuleEditor.qml:730).
pub const CUSTOM_HINT: &str = "FREQ=MONTHLY;BYMONTHDAY=15";
/// What the custom rule's field is labelled (SeriesForm.qml:409,
/// RuleEditor.qml:728).
pub const CUSTOM_LABEL: &str = "RRULE (RFC 5545)";
/// What the day a rule ends on is labelled (SeriesForm.qml:545,
/// RuleEditor.qml:773, RulesPanel.qml:741).
pub const LAST_PAYMENT: &str = "last payment";

/// How wide the day is (SeriesForm.qml:383, RuleEditor.qml:703).
pub const DAY_W: f32 = 90.0;
/// Between the chips of a row and what is beside them, across and down
/// (SeriesForm.qml:355, :377, :520, :575; RuleEditor.qml:526, :698, :736,
/// :780).
pub const ROW_GAP: f32 = 6.0;
/// Inside the rule's box (SeriesForm.qml:610, RuleEditor.qml:818), and
/// between its lines (:611, :819).
const BOX_INSIDE: f32 = 6.0;
const BOX_GAP: f32 = 2.0;

/// The rule as it is chosen: the preset, its day as typed, its weekday,
/// the rule typed for the custom preset, and what a weekend does; with
/// the day's and the custom rule's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Schedule {
    pub preset: Signal<Preset>,
    pub day: Signal<String>,
    pub weekday: Signal<Weekday>,
    pub custom: Signal<String>,
    pub weekend: Signal<Weekend>,
    pub day_input: NodeRef,
    pub custom_input: NodeRef,
}

/// While it says so, a form's chips are off: while it writes, so that what
/// is sent stays what the form shows.
pub type Off = Rc<dyn Fn() -> bool>;

/// A chip of one of a few values, off while `off` says so.
fn pick(
    keys: NodeRef,
    label: &'static str,
    chosen: impl Fn() -> bool + 'static,
    choose: impl Fn() + 'static,
    off: &Off,
) -> Div {
    let off = off.clone();
    choice(keys, label, chosen, choose, move || off())
}

/// How often: the eight presets (SeriesForm.qml:352-374,
/// RuleEditor.qml:673-696).
pub fn presets(keys: NodeRef, s: Schedule, off: &Off) -> Div {
    chip_row(ROW_GAP).children(Preset::ALL.map(|preset| {
        pick(
            keys,
            preset.label(),
            move || s.preset.get() == preset,
            move || s.preset.set(preset),
            off,
        )
    }))
}

/// The monthly preset's day, in monospace, which says `refusal` under it
/// once it is entered, or the weekly presets' weekday, Mon to Sun
/// (SeriesForm.qml:376-402, RuleEditor.qml:697-723); nothing, taking no
/// room, for the others.
pub fn day_or_weekday(
    keys: NodeRef,
    s: Schedule,
    refusal: Memo<Option<&'static str>>,
    off: &Off,
) -> Div {
    let day = div()
        .flex_none()
        .w(DAY_W)
        .dyn_style(shown_while(move || s.preset.get().needs_day()))
        .child(
            outlined_text_field(
                s.day,
                TextFieldStyle::new()
                    .label("day")
                    .font_family(MONO_FAMILY)
                    .input_ref(s.day_input)
                    .complaint_once_entered(move || refusal.get().map(str::to_owned)),
            )
            .w_full(),
        );
    let weekdays = chip_row(ROW_GAP)
        .dyn_style(shown_while(move || s.preset.get().needs_weekday()))
        .children(Weekday::ALL.map(|weekday| {
            pick(
                keys,
                weekday.label(),
                move || s.weekday.get() == weekday,
                move || s.weekday.set(weekday),
                off,
            )
        }));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .dyn_style(shown_while(move || {
            let preset = s.preset.get();
            preset.needs_day() || preset.needs_weekday()
        }))
        .child(day)
        .child(weekdays)
}

/// The custom rule, in monospace, for the custom preset
/// (SeriesForm.qml:404-412, RuleEditor.qml:724-732).
pub fn custom(s: Schedule) -> Div {
    div()
        .flex_none()
        .dyn_style(shown_while(move || s.preset.get() == Preset::Custom))
        .child(
            outlined_text_field(
                s.custom,
                TextFieldStyle::new()
                    .label(CUSTOM_LABEL)
                    .placeholder(CUSTOM_HINT)
                    .font_family(MONO_FAMILY)
                    .input_ref(s.custom_input),
            )
            .w_full(),
        )
}

/// A row's words before its chips: "ends:", "on a weekend:"
/// (SeriesForm.qml:521-527, :576-582; RuleEditor.qml:748-754, :781-787).
pub fn words(text: &'static str) -> Div {
    beside(ui_text(text, FONT_SIZE - 2.0, TEXT_FAINT).whitespace_nowrap())
}

/// A row of fields and chips that wraps, [`ROW_GAP`] apart, their tops in
/// line: what a field holds and the chips beside it.
pub fn wrapping_row() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_start()
        .column_gap(ROW_GAP)
        .row_gap(ROW_GAP)
}

/// "ends:" and a chip for each of `offered`, for a [`wrapping_row`]: the
/// form for a new one offers the three, the editor never and on a date
/// (SeriesForm.qml:518-538, RuleEditor.qml:748-768). What each shows
/// beside them is the form's.
pub fn end_choices(keys: NodeRef, ends: Signal<Ends>, offered: &[Ends], off: &Off) -> Vec<Div> {
    std::iter::once(words("ends:"))
        .chain(offered.iter().map(|&choice| {
            beside(pick(
                keys,
                choice.label(),
                move || ends.get() == choice,
                move || ends.set(choice),
                off,
            ))
        }))
        .collect()
}

/// What a payment that falls on a weekend does (SeriesForm.qml:573-597,
/// RuleEditor.qml:779-803).
pub fn weekend_row(keys: NodeRef, weekend: Signal<Weekend>, off: &Off) -> Div {
    chip_row(ROW_GAP)
        .child(ui_text("on a weekend:", FONT_SIZE - 2.0, TEXT_FAINT).whitespace_nowrap())
        .children(Weekend::ALL.map(|choice| {
            pick(
                keys,
                choice.label(),
                move || weekend.get() == choice,
                move || weekend.set(choice),
                off,
            )
        }))
}

/// The rule's box (SeriesForm.qml:599-639, RuleEditor.qml:805-840): the
/// rule as it is written, `rule_line`, in faint monospace, and under it
/// `dates_line`, its dates, in monospace, `warnAmber` while `warned` says
/// so, as when there are none; each cut with "…" at its end. md3e's
/// outlined card, filled `surfaceRaised` as the QML's box was. A form adds
/// what it says under them.
pub fn rule_box(
    rule_line: impl Fn() -> String + 'static,
    dates_line: impl Fn() -> String + 'static,
    warned: impl Fn() -> bool + 'static,
) -> Div {
    let one_line = |text: Text| text.min_w(0.0_f32).text_ellipsis();
    raised_card()
        .flex_none()
        .p(BOX_INSIDE)
        .gap(BOX_GAP)
        .whitespace_nowrap()
        .child(one_line(mono_text(rule_line, FONT_SIZE - 3.0, TEXT_FAINT)))
        .child(one_line(
            mono_text(dates_line, FONT_SIZE - 2.0, TEXT)
                .dyn_style(move |st| st.text_color(color(if warned() { WARN_AMBER } else { TEXT }))),
        ))
}
