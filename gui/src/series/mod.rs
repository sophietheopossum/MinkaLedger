//! The form for a new recurring payment (`Panel::Series`): the port of
//! modules/SeriesForm.qml, which turns "payday" into
//! `FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1` so that nobody has to
//! write it, shows the rule it made, and shows the dates the rule lands on
//! before any is saved (SeriesForm.qml:5-14). A chain is a recurring
//! payment through stops on the way, a recurring payment for each leg on
//! the one rule (:16-19). What it makes of what is typed is `model`'s, and
//! the rule is `model::rule`'s.
//!
//! "+ new" at the top of the recurring tab opens it ([`recurring`],
//! `AppState::new_recurring`), and Create and Cancel go back there. A
//! scenario's "Add a payment" opens it for a hypothetical payment, which
//! counts only while that scenario is on (`AppState::new_hypothetical`):
//! its header says so, in `purple`, the payment is made in that scenario,
//! "what if" is lit, and Create and Cancel go back to the scenarios with
//! that scenario chosen (`scenarios`).
//!
//! What it holds is the window's ([`Series`], `AppState::series`), so a
//! half-typed recurring payment is there again when the form is opened
//! again, as the QML's was while it was hidden. Create and Cancel empty
//! it: it is then as it first opens.
//!
//! What differs from the QML, each Sophie's pick or a default told to her
//! (7/12/2026):
//! - monthly on the 29th, 30th or 31st is that day or the month's last
//!   (`model::rule`), and yearly from 29 February is that day or 28
//!   February in a year without it;
//! - an end on a date is asked of the core with the rule, so the rule's
//!   box shows only the dates up to it, and an end before the first leaves
//!   none, and Create off: the QML asked without it (:205-208);
//! - a custom rule that says COUNT is not asked of the core, and Create
//!   stays off with a hint (`model::NO_COUNT`), where the QML sent it and
//!   the book refused it in its database's words;
//! - the dates are asked for as the form opens, and again whenever the
//!   rule, the start or the weekend rule changes, a custom rule once its
//!   typing pauses; the QML asked once something changed (:219-220, :411,
//!   :424), and "after N payments" once more when the start changed, which
//!   it did not (:219-222). The core's refusal of a rule does not reach the
//!   header, as the QML's did: the form says it, on its status line, and
//!   typing a custom rule would have the header say one at every pause;
//! - Create waits for the dates of the rule as it is now, for an end on a
//!   date until it is a date not before the start, for "after N payments"
//!   until the last of them is known, which the core is asked for in turns
//!   past its 50 (`model`), and while FROM, TO or a stop's field holds a
//!   search no row was taken for; a plain payment across two currencies is
//!   not made (`model::ONE_CURRENCY`);
//! - every row that picks one of a few values is md3e's filter chips: the
//!   presets, the weekdays, Mon to Sun where the QML wrote MO to SU, when
//!   it ends and what a weekend does;
//! - Create and Cancel empty all of it, where the QML's `reset` (:161-178)
//!   kept the preset, its day or weekday, the custom rule, how many
//!   payments and what a weekend does as they were chosen;
//! - the start is today's, and follows the date as it turns, until a date
//!   is typed or picked, and again after Create or Cancel; the start and
//!   the end are the kit's date fields, shown and typed d/M/yyyy, and so
//!   are the dates in the rule's box and the last one's;
//! - a day or a count that is none is said under its field, where the QML
//!   kept the last that was one and said nothing;
//! - when the form opens the cursor is in the description, unless a field
//!   of the form has it already; Ctrl+Enter creates from anywhere in the
//!   form while Create may be pressed, and does nothing else;
//! - once created, a snackbar says so (`model::created`);
//! - errors are `warnAmber`, where the QML's status line was `red`.
//!
//! One write is in flight at a time ([`Series::saving`]): a second Create
//! while the first is unanswered does nothing, since the core would create
//! it twice (:56-58). While it is, the chips, "+ stop" and each stop's
//! "remove" are off, where the QML's were not, so what is sent stays what
//! the form shows. When the core stops before it answers, the form is
//! kept and its status line says to check whether the series was created
//! (:686-696).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! SeriesForm.qml. At the window's first size the form for a monthly
//! payment fits under the tabs; a custom rule, a stop or an end makes it
//! taller, and its box scrolls.

mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box_headed;
use crate::kit::buttons;
use crate::kit::chips::{chip_row, choice};
use crate::kit::date::{Following, date_field};
use crate::kit::focus::{ctrl_enter, done_with, focus_on_opening};
use crate::kit::messages::{Said, Write, status_line, write_once};
use crate::kit::money::{Amount, labelled, labelled_money_field};
use crate::kit::pickers::{
    PAUSE, Suggesting, account_picker_telling, asking, description_picker, offered,
};
use crate::kit::rows::{FIELD_GAP, beside, cell, line, row};
use crate::kit::stops::{self, Stop};
use crate::model::reply::Balance;
use crate::model::rule::{Preset, Weekday, Weekend};
use crate::state::{AppState, Hypothetical, Panel, SeriesFrom};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};
use chrono::NaiveDate;
pub use model::Ends;
use model::{
    Answered, CUSTOM_HINT, Checked, DESCRIPTION_HINT, Falls, Last, LastKey, MOVED, NO_DATES, PAGE,
    Preview, Request, RuleKey, Target, Typed, create_label, created, falls_line, payments_line,
    slots, title,
};
use std::cell::Cell;
use std::rc::Rc;

/// How wide the start is (SeriesForm.qml:420), the last payment's date
/// (:544, 130 there, which has no room for md3e's calendar button), the
/// day (:383) and how many payments (:551, 70 there, which has no room for
/// md3e's label).
const START_W: f32 = 150.0;
const END_W: f32 = 150.0;
const DAY_W: f32 = 90.0;
const COUNT_W: f32 = 90.0;
/// Between the chips of a row and what is beside them, across and down
/// (SeriesForm.qml:355, :377, :520, :575).
const ROW_GAP: f32 = 6.0;
/// Between the lines under a chain's stops (:489), and in the rule's box
/// (:611).
const LINE_GAP: f32 = 1.0;
const BOX_GAP: f32 = 2.0;
/// Inside the rule's box (:610).
const BOX_INSIDE: f32 = 6.0;

/// The inputs of the form, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The form's box: a field in it has the keys while it is an ancestor
    /// of what has them.
    pub form: NodeRef,
    pub description: NodeRef,
    pub amount: NodeRef,
    pub day: NodeRef,
    pub custom: NodeRef,
    pub start: NodeRef,
    pub from: NodeRef,
    pub to: NodeRef,
    pub end_on: NodeRef,
    pub count: NodeRef,
}

impl Inputs {
    fn new() -> Inputs {
        Inputs {
            form: node_ref(),
            description: node_ref(),
            amount: node_ref(),
            day: node_ref(),
            custom: node_ref(),
            start: node_ref(),
            from: node_ref(),
            to: node_ref(),
            end_on: node_ref(),
            count: node_ref(),
        }
    }
}

/// What the form holds, which the window keeps while it is open
/// (`AppState::series`): what is typed and chosen, each as its field holds
/// it, the scenario it was opened for, what the core answered of the rule,
/// whether a write is in flight and what the status line says. Signals, so
/// it is `Copy`.
#[derive(Clone, Copy)]
pub struct Series {
    pub description: Signal<String>,
    pub amount: Signal<String>,
    pub preset: Signal<Preset>,
    /// The monthly preset's day, as typed (`dayOfMonth`, :52).
    pub day: Signal<String>,
    pub weekday: Signal<Weekday>,
    /// The custom rule, as typed (`customRule`, :404-412).
    pub custom: Signal<String>,
    /// The first payment's date, as typed (`startField`, :418-425).
    pub start: Signal<String>,
    pub from: Signal<Option<i64>>,
    pub to: Signal<Option<i64>>,
    /// FROM's and TO's fields hold a search no row was taken for.
    pub from_untaken: Signal<bool>,
    pub to_untaken: Signal<bool>,
    /// The stops, which have no date (`stops`, :43-47).
    pub stops: Signal<Vec<Stop>>,
    pub ends: Signal<Ends>,
    /// The last payment's date, as typed (`endField`, :541-548).
    pub end_on: Signal<String>,
    /// How many payments, as typed (`endCount`, :62).
    pub count: Signal<String>,
    pub weekend: Signal<Weekend>,
    /// The scenario the form was opened for, by a scenario's "Add a
    /// payment" (`seriesScenario`, `seriesScenarioName`, shell.qml:107-108):
    /// read while the form shows as `Panel::Series(SeriesFrom::Scenario)`,
    /// and never while it shows as opened from the rules.
    pub scenario: Signal<Option<Hypothetical>>,
    /// The dates the core answered last, and for which rule
    /// (`previewDates`, :55).
    pub preview: Signal<Option<Preview>>,
    /// The last of N payments the core answered, and for which rule,
    /// start and N (`computedUntil`, :63).
    pub last: Signal<Option<Last>>,
    /// A write is in flight (`saving`, :56-58).
    pub saving: Signal<bool>,
    /// What the status line says of a write (`status`, :641-648).
    pub said: Signal<Option<Said>>,
    pub inputs: Inputs,
    /// The start is today's, and moves with it, until one is typed.
    started: Following,
    /// The key of the next stop added.
    next_key: Signal<u64>,
    /// The rule, and "after N payments", asked for last: an answer to
    /// another is not wanted any more.
    asking_rule: Signal<Option<RuleKey>>,
    asking_last: Signal<Option<LastKey>>,
}

impl Series {
    /// The form as it first opens, as of `today`. Make it in the window's
    /// root: what it holds is the window's.
    pub fn new(today: NaiveDate) -> Series {
        let first = Typed::new(today);
        let start = signal(first.start);
        Series {
            description: signal(first.description),
            amount: signal(first.amount),
            preset: signal(first.preset),
            day: signal(first.day),
            weekday: signal(first.weekday),
            custom: signal(first.custom),
            start,
            from: signal(first.from),
            to: signal(first.to),
            from_untaken: signal(false),
            to_untaken: signal(false),
            stops: signal(first.stops),
            ends: signal(first.ends),
            end_on: signal(first.end_on),
            count: signal(first.count),
            weekend: signal(first.weekend),
            scenario: signal(None),
            preview: signal(None),
            last: signal(None),
            saving: signal(false),
            said: signal(None),
            inputs: Inputs::new(),
            started: Following::new(start, today),
            next_key: signal(0),
            asking_rule: signal(None),
            asking_last: signal(None),
        }
    }

    /// What is typed. Tracked.
    pub fn typed(self) -> Typed {
        Typed {
            description: self.description.get(),
            amount: self.amount.get(),
            preset: self.preset.get(),
            day: self.day.get(),
            weekday: self.weekday.get(),
            custom: self.custom.get(),
            start: self.start.get(),
            from: self.from.get(),
            to: self.to.get(),
            from_untaken: self.from_untaken.get(),
            to_untaken: self.to_untaken.get(),
            stops: self.stops.get(),
            ends: self.ends.get(),
            end_on: self.end_on.get(),
            count: self.count.get(),
            weekend: self.weekend.get(),
        }
    }

    /// Whether the start is today's and moves with it.
    #[cfg(test)]
    pub fn follows_today(self) -> bool {
        self.started.follows()
    }

    /// The form emptied, as it first opens (`Typed::new`): nothing typed
    /// or chosen, a monthly payment on the 1st that never ends and is left
    /// on a weekend, the start today's and following it again, and nothing
    /// said. Not while a write is in flight: what that answers decides.
    pub fn reset(self, today: NaiveDate) {
        let first = Typed::new(today);
        batch(|| {
            self.started.restart(today);
            self.description.set(first.description);
            self.amount.set(first.amount);
            self.preset.set(first.preset);
            self.day.set(first.day);
            self.weekday.set(first.weekday);
            self.custom.set(first.custom);
            self.from.set(first.from);
            self.to.set(first.to);
            self.stops.set(first.stops);
            self.ends.set(first.ends);
            self.end_on.set(first.end_on);
            self.count.set(first.count);
            self.weekend.set(first.weekend);
            self.said.set(None);
        });
    }

    /// A stop more, after the others (`addStop`, :86-89): blank, from
    /// "+ stop".
    pub fn add_stop(self, account: Option<i64>, amount: &str) {
        stops::push(self.stops, self.next_key, account, "", amount);
    }

    /// A stop taken out, and the status line cleared (`removeStop`,
    /// :95-101).
    pub fn remove_stop(self, key: u64) {
        batch(|| {
            self.stops
                .update(|stops| stops.retain(|stop| stop.key != key));
            self.said.set(None);
        });
    }
}

/// Where the payment is made, while the form shows: in the book, or, when
/// a scenario opened it, in that scenario. Tracked.
fn target(state: AppState) -> Target {
    match state.panel.get() {
        Panel::Series(SeriesFrom::Scenario) => match state.series.scenario.get() {
            Some(scenario) => Target::Scenario(scenario.scenario_id),
            None => Target::Unnamed,
        },
        _ => Target::Book,
    }
}

/// The scenario the payment is made in, by its name, while the form shows
/// as opened from one. Tracked.
fn scenario_name(state: AppState) -> Option<String> {
    match state.panel.get() {
        Panel::Series(SeriesFrom::Scenario) => state
            .series
            .scenario
            .with(|scenario| scenario.as_ref().map(|scenario| scenario.name.clone())),
        _ => None,
    }
}

/// The recurring tab (`Panel::Rules`), titled as the QML's rules panel is
/// (modules/RulesPanel.qml:379), with "+ new" at its top, which opens the
/// form for a new recurring payment (:401-407). The list of rules under it
/// is not here yet. The QML's "+ new" was its primary button while the book
/// had no rule (:405), which needs the list; here it is outlined.
pub fn recurring(state: AppState) -> Div {
    panel_box_headed(
        div()
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .gap(FIELD_GAP)
            .child(section_label(Panel::Rules.title()).flex_none())
            .child(div().flex_1())
            .child(
                div().flex_none().child(
                    buttons::outlined(state.keys, "+ new", || false)
                        .on_click(move |_| state.new_recurring()),
                ),
            ),
    )
    .flex_1()
    .min_h(0.0_f32)
}

/// The form, for the window's state: built once, as the window opens, in a
/// box as high as what it holds, which scrolls in a window too short for
/// it.
pub fn panel(state: AppState) -> Div {
    let s = state.series;
    let (accounts, scales) = (state.open_accounts(), state.scales());
    let checked = memo(move || {
        let typed = s.typed();
        let answered = Answered {
            preview: s.preview.get(),
            last: s.last.get(),
            target: target(state),
        };
        accounts.with(|accounts| {
            scales.with(|scales| model::check(&typed, accounts, scales, &answered))
        })
    });
    let suggesting = Suggesting::new(asking(state));
    let create: Rc<dyn Fn()> = {
        let suggesting = suggesting.clone();
        Rc::new(move || create(state, checked, suggesting.clone()))
    };
    let keyed = create.clone();
    let chain = memo(move || s.stops.with(|stops| !stops.is_empty()));
    let hypothetical = memo(move || state.panel.get() == Panel::Series(SeriesFrom::Scenario));
    let heading = section_label(move || {
        title(
            chain.get(),
            hypothetical.get(),
            scenario_name(state).as_deref(),
        )
    })
    .dyn_style(move |s| {
        // A hypothetical payment is headed in `purple`, which only informs
        // (SeriesForm.qml:322).
        s.text_color(color(if hypothetical.get() {
            PURPLE
        } else {
            TEXT_MUTED
        }))
    });
    let form = panel_box_headed(heading)
        .node_ref(s.inputs.form)
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .on_key_down(move |key| keys(state, key, &keyed))
        .child(
            row()
                .child(cell(60.0, description(state, suggesting.clone())))
                .child(cell(40.0, headline(state, checked))),
        )
        .child(presets(state))
        .child(day_or_weekday(state, checked))
        .child(custom(state))
        .child(start_row(state, accounts))
        .child(stops::editor(stops::Editor {
            stops: s.stops,
            accounts,
            read: Rc::new(move |at| {
                checked
                    .with(|c| c.stops.get(at).cloned())
                    .unwrap_or(Amount::Blank)
            }),
            currency: Rc::new(move || checked.with(|c| c.from_currency.clone())),
            dated: None,
            remove: Rc::new(move |key| s.remove_stop(key)),
            off: Rc::new(move || s.saving.get()),
            keys: state.keys,
        }))
        .child(route_lines(state, checked))
        .child(ends_row(state, checked))
        .child(weekend_row(state))
        .child(rule_box(checked))
        .child(status_line(move || {
            s.said
                .get()
                .or_else(|| checked.with(|c| c.refusal.clone().map(Said::error)))
        }))
        .child(create_and_cancel(state, checked, create, suggesting));
    s.started.watch(state.today);
    ask_as_it_changes(state);
    clear_said_when_typed_changes(state);
    // When the form opens the description has the keys.
    focus_on_opening(state, shown, s.inputs.form, s.inputs.description, s.description);
    div()
        .flex_1()
        .min_h(0.0_f32)
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .child(form)
}

/// The description, the kit's description picker, which suggests what the
/// book has (SeriesForm.qml:331-340).
fn description(state: AppState, suggesting: Suggesting) -> Div {
    let s = state.series;
    description_picker(
        s.description,
        suggesting,
        TextFieldStyle::new()
            .label("description")
            .placeholder(DESCRIPTION_HINT)
            .input_ref(s.inputs.description),
    )
    .w_full()
}

/// The amount, at FROM's scale, and named for its currency once FROM is
/// chosen (SeriesForm.qml:341-349). Its field is built again when the
/// currency changes (`labelled_money_field`).
fn headline(state: AppState, checked: Memo<Checked>) -> Div {
    let s = state.series;
    let read = memo(move || checked.with(|c| c.amount.clone()));
    labelled_money_field(
        s.amount,
        read,
        move || checked.with(|c| labelled("amount", c.from_currency.as_deref())),
        move |label| {
            TextFieldStyle::new()
                .label(label)
                .placeholder("0.00")
                .input_ref(s.inputs.amount)
        },
    )
    .w_full()
}

/// A chip of one of a few values, off while a write is in flight.
fn pick(
    state: AppState,
    label: &'static str,
    chosen: impl Fn() -> bool + 'static,
    choose: impl Fn() + 'static,
) -> Div {
    let s = state.series;
    choice(state.keys, label, chosen, choose, move || s.saving.get())
}

/// How often: the eight presets (SeriesForm.qml:352-374).
fn presets(state: AppState) -> Div {
    let s = state.series;
    chip_row(ROW_GAP).children(Preset::ALL.map(|preset| {
        pick(
            state,
            preset.label(),
            move || s.preset.get() == preset,
            move || s.preset.set(preset),
        )
    }))
}

/// The monthly preset's day, or the weekly presets' weekday, Mon to Sun
/// (SeriesForm.qml:376-402); nothing, taking no room, for the others.
fn day_or_weekday(state: AppState, checked: Memo<Checked>) -> Div {
    let s = state.series;
    let refusal = memo(move || checked.with(|c| c.day_refusal));
    let day = div()
        .flex_none()
        .w(DAY_W)
        .dyn_style(move |st| {
            if s.preset.get().needs_day() {
                st
            } else {
                st.hidden()
            }
        })
        .child(
            outlined_text_field(
                s.day,
                TextFieldStyle::new()
                    .label("day")
                    .font_family(MONO_FAMILY)
                    .input_ref(s.inputs.day)
                    .complaint_once_entered(move || refusal.get().map(str::to_owned)),
            )
            .w_full(),
        );
    let weekdays = chip_row(ROW_GAP)
        .dyn_style(move |st| {
            if s.preset.get().needs_weekday() {
                st
            } else {
                st.hidden()
            }
        })
        .children(Weekday::ALL.map(|weekday| {
            pick(
                state,
                weekday.label(),
                move || s.weekday.get() == weekday,
                move || s.weekday.set(weekday),
            )
        }));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .dyn_style(move |st| {
            let preset = s.preset.get();
            if preset.needs_day() || preset.needs_weekday() {
                st
            } else {
                st.hidden()
            }
        })
        .child(day)
        .child(weekdays)
}

/// The custom rule, in monospace, for the custom preset (SeriesForm.qml:404-412).
fn custom(state: AppState) -> Div {
    let s = state.series;
    div()
        .flex_none()
        .dyn_style(move |st| {
            if s.preset.get() == Preset::Custom {
                st
            } else {
                st.hidden()
            }
        })
        .child(
            outlined_text_field(
                s.custom,
                TextFieldStyle::new()
                    .label("RRULE (RFC 5545)")
                    .placeholder(CUSTOM_HINT)
                    .font_family(MONO_FAMILY)
                    .input_ref(s.inputs.custom),
            )
            .w_full(),
        )
}

/// The start, FROM and TO, and "+ stop" (SeriesForm.qml:414-448): the start
/// is today's until one is typed or picked.
fn start_row(state: AppState, accounts: Memo<Vec<Balance>>) -> Div {
    let s = state.series;
    let start = date_field(s.start, state.today, move || {
        TextFieldStyle::new()
            .label("starting")
            .input_ref(s.inputs.start)
            .on_input(move |_| s.started.stop())
    })
    .w(START_W);
    let picker = |chosen: Signal<Option<i64>>,
                  untaken: Signal<bool>,
                  input: NodeRef,
                  label: &'static str| {
        account_picker_telling(
            offered(accounts, false),
            chosen,
            untaken,
            input,
            TextFieldStyle::new().label(label),
        )
        .w_full()
    };
    row()
        .child(start)
        .child(cell(
            1.0,
            picker(s.from, s.from_untaken, s.inputs.from, "from"),
        ))
        .child(cell(1.0, picker(s.to, s.to_untaken, s.inputs.to, "to")))
        // In the middle of the fields beside it (:444).
        .child(beside(
            buttons::outlined(state.keys, "+ stop", move || s.saving.get())
                .on_click(move |_| s.add_stop(None, "")),
        ))
}

/// Under a chain's stops, what Create will do: the route, how many
/// recurring payments it makes, and that it comes back where it started
/// (SeriesForm.qml:486-516). Each line is cut with "…" at its end when the
/// form is too narrow for it; nothing, taking no room, with no stop.
fn route_lines(state: AppState, checked: Memo<Checked>) -> Div {
    let s = state.series;
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(LINE_GAP)
        .whitespace_nowrap()
        .dyn_style(move |st| {
            if s.stops.with(Vec::is_empty) {
                st.hidden()
            } else {
                st
            }
        })
        .child(line(
            ui_text(
                move || checked.with(|c| c.route_text.clone()),
                FONT_SIZE - 2.0,
                TEXT,
            ),
            || true,
        ))
        .child(line(
            ui_text(
                move || payments_line(s.stops.with(Vec::len)),
                FONT_SIZE - 4.0,
                TEXT_FAINT,
            ),
            || true,
        ))
        .child(line(
            ui_text(
                move || checked.with(|c| c.round_trip.clone().unwrap_or_default()),
                FONT_SIZE - 4.0,
                TEXT_FAINT,
            ),
            move || checked.with(|c| c.round_trip.is_some()),
        ))
}

/// A row's words before its chips: "ends:", "on a weekend:" (:521-527,
/// :576-582).
fn words(text: &'static str) -> Div {
    beside(ui_text(text, FONT_SIZE - 2.0, TEXT_FAINT).whitespace_nowrap())
}

/// When it ends: never, on a date, or after N payments, with when the last
/// of them falls (SeriesForm.qml:518-571). The QML's end date hinted at
/// YYYY-MM-DD (:547); the kit's date field hints at d/M/yyyy.
fn ends_row(state: AppState, checked: Memo<Checked>) -> Div {
    let s = state.series;
    let shows = move |ends: Ends| {
        move |st: Style| {
            if s.ends.get() == ends {
                st
            } else {
                st.hidden()
            }
        }
    };
    let count_refusal = memo(move || checked.with(|c| c.count_refusal));
    let falls = memo(move || checked.with(|c| c.falls.clone()));
    let count = memo(move || checked.with(|c| c.last_key.as_ref().map(|key| key.count)));
    let end_on = div().flex_none().dyn_style(shows(Ends::OnDate)).child(
        date_field(s.end_on, state.today, move || {
            TextFieldStyle::new()
                .label("last payment")
                .input_ref(s.inputs.end_on)
        })
        .w(END_W),
    );
    let how_many = div()
        .flex_none()
        .w(COUNT_W)
        .dyn_style(shows(Ends::After))
        .child(
            outlined_text_field(
                s.count,
                TextFieldStyle::new()
                    .label("payments")
                    .font_family(MONO_FAMILY)
                    .input_ref(s.inputs.count)
                    .complaint_once_entered(move || count_refusal.get().map(str::to_owned)),
            )
            .w_full(),
        );
    // When the last one falls: `okGreen` once known (:561-570), `warnAmber`
    // when the rule has fewer, faint while neither is known.
    let last = beside(
        mono_text(
            move || falls.with(|falls| falls_line(falls.as_ref(), count.get())),
            FONT_SIZE - 3.0,
            TEXT_FAINT,
        )
        .whitespace_nowrap()
        .dyn_style(move |st| {
            st.text_color(color(match falls.get() {
                Some(Falls::On(_)) => OK_GREEN,
                Some(Falls::Short) => WARN_AMBER,
                _ => TEXT_FAINT,
            }))
        }),
    )
    .dyn_style(shows(Ends::After));
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_start()
        .column_gap(ROW_GAP)
        .row_gap(ROW_GAP)
        .child(words("ends:"))
        .children(Ends::ALL.map(|ends| {
            beside(pick(
                state,
                ends.label(),
                move || s.ends.get() == ends,
                move || s.ends.set(ends),
            ))
        }))
        .child(end_on)
        .child(how_many)
        .child(last)
}

/// What a payment that falls on a weekend does (SeriesForm.qml:573-597).
fn weekend_row(state: AppState) -> Div {
    let s = state.series;
    chip_row(ROW_GAP)
        .child(ui_text("on a weekend:", FONT_SIZE - 2.0, TEXT_FAINT).whitespace_nowrap())
        .children(Weekend::ALL.map(|weekend| {
            pick(
                state,
                weekend.label(),
                move || s.weekend.get() == weekend,
                move || s.weekend.set(weekend),
            )
        }))
}

/// The rule, and what it does (SeriesForm.qml:599-639): the rule as it is
/// written, in faint monospace; its next dates, each as the window shows a
/// date, a date moved off a weekend marked "*", or, with none, that there
/// are none, in `warnAmber`; and what "*" means, when one is. md3e's
/// outlined card, filled `surfaceRaised` as the QML's box was.
fn rule_box(checked: Memo<Checked>) -> Div {
    let next = memo(move || checked.with(|c| c.next.clone()));
    let one_line = |text: Text| text.min_w(0.0_f32).text_ellipsis();
    raised_card()
        .flex_none()
        .p(BOX_INSIDE)
        .gap(BOX_GAP)
        .whitespace_nowrap()
        .child(one_line(mono_text(
            move || checked.with(|c| c.rrule.clone().unwrap_or_default()),
            FONT_SIZE - 3.0,
            TEXT_FAINT,
        )))
        .child(one_line(
            mono_text(
                move || next.get().unwrap_or_else(|| NO_DATES.to_owned()),
                FONT_SIZE - 2.0,
                TEXT,
            )
            .dyn_style(move |st| {
                st.text_color(color(if next.with(Option::is_some) {
                    TEXT
                } else {
                    WARN_AMBER
                }))
            }),
        ))
        .child(
            div()
                .flex_none()
                .dyn_style(move |st| {
                    if checked.with(|c| c.moved) {
                        st
                    } else {
                        st.hidden()
                    }
                })
                .child(ui_text(MOVED, FONT_SIZE - 4.0, TEXT_FAINT)),
        )
}

/// Create, filled, and Cancel, outlined, and the hint, if one applies
/// (SeriesForm.qml:650-683).
fn create_and_cancel(
    state: AppState,
    checked: Memo<Checked>,
    create: Rc<dyn Fn()>,
    suggesting: Suggesting,
) -> Div {
    let s = state.series;
    let off = move || !checked.with(|c| c.complete) || s.saving.get();
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(FIELD_GAP)
        .child(buttons::submit(
            state.keys,
            move || create_label(s.saving.get(), s.stops.with(Vec::len)),
            off,
            move || create(),
        ))
        .child(div().flex_none().child(
            buttons::outlined(state.keys, "Cancel", move || s.saving.get()).on_click(move |_| {
                s.reset(state.today.get_untracked());
                suggesting.clear();
                done_with(state, s.inputs.form, shown);
            }),
        ))
        .child(status_line(move || {
            checked.with(|c| c.hint.map(Said::hint))
        }))
}

/// Whether `panel` is the form, opened from the rules or from a scenario.
fn shown(panel: Panel) -> bool {
    matches!(panel, Panel::Series(_))
}

/// Creates what the form holds, if it may: one write, while none is in
/// flight (`save`, SeriesForm.qml:272-307; `write_once`). Once the core has
/// made it, the form is emptied, what it goes back to shows, and a snackbar
/// says what was made. A refusal, or the core stopping first, is said on
/// the status line, and what is typed stays (`saveDone`, :262-270,
/// :686-696).
fn create(state: AppState, checked: Memo<Checked>, suggesting: Suggesting) {
    let s = state.series;
    let Some(Request {
        method,
        params,
        payments,
    }) = untrack(|| checked.with(|c| c.request.clone()))
    else {
        return;
    };
    let description = s.description.get_untracked();
    let scenario = untrack(|| scenario_name(state));
    write_once(
        state,
        s.saving,
        s.said,
        Write::Series,
        method,
        params,
        move |_| {
            s.reset(state.today.get_untracked());
            suggesting.clear();
            done_with(state, s.inputs.form, shown);
            state.confirm(created(&description, payments, scenario.as_deref()));
        },
    );
}

/// What the form does with a key its fields leave to it: Ctrl+Enter
/// creates, while the form shows and may, and is the form's alone, so the
/// field it is pressed in does nothing with it, as in the payment form.
fn keys(state: AppState, key: &KeyboardEvent, create: &Rc<dyn Fn()>) {
    if ctrl_enter(key) && shown(state.panel.get_untracked()) {
        create();
    }
}

/// What the effect that asks the core last saw: whether the form showed,
/// the rule and "after N payments" it asked for, and whether the rule was
/// custom.
#[derive(Clone, PartialEq)]
struct Asked {
    shown: bool,
    rule: Option<RuleKey>,
    last: Option<LastKey>,
    custom: bool,
}

/// Asks the core for the rule's dates as the form opens, and again while
/// it shows whenever the rule, its start or its weekend rule changes, and
/// for the last of N payments whenever that or N changes. A custom rule
/// typed is asked for once the typing pauses, as the description picker
/// asks (`kit::pickers::PAUSE`); everything else at once.
///
/// What it asks is worked out from what is typed alone, and not from
/// `checked`, which reads the answers: the core here may answer before the
/// call returns, and an effect that wrote what it reads would not hear the
/// next change.
fn ask_as_it_changes(state: AppState) {
    let s = state.series;
    let rule = memo(move || model::rule_key(&s.typed()));
    let last = memo(move || model::last_key(&s.typed()));
    let waiting: Rc<Cell<Option<Timeout>>> = Rc::default();
    effect_with(move |before: Option<Asked>| {
        let now = Asked {
            shown: shown(state.panel.get()),
            rule: rule.get(),
            last: last.get(),
            custom: s.preset.get() == Preset::Custom,
        };
        let was = before.filter(|before| before.shown);
        if !now.shown || was.as_ref() == Some(&now) {
            return now;
        }
        let rule_moved = was.as_ref().is_none_or(|was| was.rule != now.rule);
        let last_moved = rule_moved || was.as_ref().is_none_or(|was| was.last != now.last);
        let typing = was.as_ref().is_some_and(|was| {
            was.custom
                && now.custom
                && was.rule.as_ref().map(|r| &r.rrule) != now.rule.as_ref().map(|r| &r.rrule)
        });
        if let Some(running) = waiting.take() {
            running.cancel();
        }
        let (rule, last) = (now.rule.clone(), now.last.clone());
        let go = move || {
            if rule_moved {
                ask_rule(state, rule);
            }
            if last_moved {
                ask_last(state, last);
            }
        };
        untrack(|| {
            if typing {
                waiting.set(Some(set_timeout(PAUSE, go)));
            } else {
                go();
            }
        });
        now
    });
}

/// Asks `series.preview` for the rule's next dates (`refreshPreview`,
/// SeriesForm.qml:200-217), quietly: what it refuses is said in the form.
/// With no rule to ask, there are no dates.
fn ask_rule(state: AppState, rule: Option<RuleKey>) {
    let s = state.series;
    s.asking_rule.set(rule.clone());
    let Some(key) = rule else {
        s.preview.set(None);
        return;
    };
    let params = key.params();
    state.quiet("series.preview", params, move |reply| {
        if s.asking_rule
            .with_untracked(|asking| asking.as_ref() != Some(&key))
        {
            return;
        }
        let answer = match reply {
            Ok(answer) => slots(&answer).ok_or_else(String::new),
            Err(failed) => Err(failed.to_string()),
        };
        s.preview.set(Some(Preview { key, answer }));
    });
}

/// Asks `series.preview` for the slot of the last of N payments
/// (`refreshEnd`, SeriesForm.qml:228-246), in turns of [`PAGE`], each from
/// the day after the last slot of the turn before.
fn ask_last(state: AppState, last: Option<LastKey>) {
    let s = state.series;
    s.asking_last.set(last.clone());
    if let Some(key) = last {
        ask_turn(state, key, None, 0);
    }
}

/// One turn of [`ask_last`]: `found` slots are counted already, the last
/// of them the day before `from`.
fn ask_turn(state: AppState, key: LastKey, from: Option<NaiveDate>, found: u32) {
    let s = state.series;
    let want = (key.count - found).min(PAGE);
    let params = key.params(from, want);
    state.quiet("series.preview", params, move |reply| {
        if s.asking_last
            .with_untracked(|asking| asking.as_ref() != Some(&key))
        {
            return;
        }
        let answered = reply.ok().as_ref().and_then(slots);
        let falls = match answered {
            None => Falls::Unknown,
            Some(slots) => match slots.last() {
                None => Falls::Short,
                Some(slot) => {
                    let found = found + slots.len() as u32;
                    if found >= key.count {
                        Falls::On(slot.occurrence_on)
                    } else {
                        let next = slot.occurrence_on.succ_opt();
                        ask_turn(state, key, next, found);
                        return;
                    }
                }
            },
        };
        s.last.set(Some(Last { key, falls }));
    });
}

/// The status line says nothing more of a write once anything in the form
/// changes: what it said was of what was sent.
fn clear_said_when_typed_changes(state: AppState) {
    let s = state.series;
    effect_with(move |before: Option<Typed>| {
        let now = s.typed();
        if before.is_some_and(|before| before != now) {
            untrack(|| s.said.set(None));
        }
        now
    });
}
