//! The scenarios panel, the "what if" tab (`Panel::Scenarios`): the port of
//! modules/ScenarioPanel.qml. A scenario is a set of changes to what the
//! book plans, not a second book (:5-16): it adds recurring payments of its
//! own, or cancels one of the book's own, and the projection counts it only
//! while it is switched on. Switching one on or off writes nothing; it is
//! the same set the chips under BALANCE switch (`AppState::scenarios_on`,
//! `toggle_scenario`, shell.qml:111-121), so the two never disagree.
//!
//! The panel lists the scenarios, each with how many changes it makes and
//! the changes themselves, each by its first leg (`model`). A click on a
//! scenario chooses it, or unchooses it. For the one chosen, "Add a payment"
//! opens the form for a new recurring payment for a payment only in that
//! scenario (`AppState::new_hypothetical`, `series`), and "Cancel a payment"
//! lists the book's own recurring payments, a click on one of which writes
//! the scenario's cancel of it. "+ scenario" makes one, by name; a
//! scenario's × deletes it, and a change's × takes that change back out of
//! its scenario (`scenario.remove_change`), each × armed by a first click
//! (`kit::arm`). What it holds is the window's (`AppState::what_if`), so the
//! scenario chosen is chosen again when the panel shows again.
//!
//! It asks for `series.list` as it shows and again whenever the book has
//! been written to while it shows (`reload`, :44-52): the QML asked as the
//! window opened and after every write, shown or not. The scenarios
//! themselves are the window's `scenario.list`, which `AppState::refresh`
//! asks for after every write and every switch, where the QML's panel asked
//! for its own copy.
//!
//! What differs from the QML, each Sophie's pick or a default told to her
//! (7/12/2026):
//! - "Add a payment" opens the form with "what if" lit, and Create and
//!   Cancel there come back here with the scenario chosen, where the QML
//!   lit "recurring" and went back to the overview (shell.qml:948-955,
//!   :168-173);
//! - a change can be taken back out on its own, by its ×, which shows only
//!   while the pointer is over its line, while it has the keys and while it
//!   is armed, over the line's right end, so that each line is as high as
//!   its text (`change_line`);
//! - a change that replaces a payment of the book's own is named by its own
//!   description, "Cheaper rent, in place of Rent", with its amount, where
//!   the QML said "cancels Rent" of it (:258-261), and taken out it is said
//!   by its description (`model::change`);
//! - the payments a scenario can cancel leave out those it already cancels
//!   or replaces, which the QML listed again (:69-76), so that no second
//!   cancel of one is written (`model::cancellable`);
//! - on or off is md3e's switch, on `red`, where the QML had a button that
//!   read "on" or "off" (:284-289); a scenario that is on no longer has a
//!   `purple` line around its row (:199), for on is `red` and the switch
//!   says it;
//! - the chosen scenario's row is filled `surfaceRaised` with a `red` edge,
//!   as a chosen account's is, where the QML's had the fill alone (:197);
//! - the ×s are the kit's button pressed twice, "×" then "delete?" for a
//!   scenario as in the QML (:290-300), "×" then "take out?" for a change;
//! - a name is sent with the spaces at its ends dropped, a name of nothing
//!   but spaces leaves Create off, and Enter in the name creates, as Create
//!   does; the name is emptied once the scenario is made, where the QML
//!   emptied it as it was sent (:181), so a name the book refuses is still
//!   there to change; a name another scenario has is said in the window's
//!   words, "there is already a scenario named …", as the new account form
//!   says a name taken, where the QML said the database's (:82);
//! - what was done is said in a snackbar (`model::created` and the rest),
//!   and what went wrong on the note line in `warnAmber`, where the QML's
//!   was `red` (:395-403); when the core stops mid-write the note says the
//!   QML's words (`kit::messages::Write::Change`, :53-58);
//! - a reply that does not read is said in `warnAmber` monospace, as the
//!   overview says one.
//!
//! One write is in flight at a time ([`WhatIf::saving`], :37-39): while it
//! is, the ×s, "+ scenario" and "Cancel a payment" are off, and another
//! Create, × or cancel sends nothing.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! ScenarioPanel.qml. At the window's first size the panel takes the room
//! under the tabs, and scrolls when what it holds is taller.

mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box_headed;
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons;
use crate::kit::focus::{to_the_window_if_lost, within};
use crate::kit::messages::{
    Said, Write, fault, faults, status_line, write_once, write_once_or,
};
use crate::model::reply;
use crate::state::{AppState, Hypothetical, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    SwitchStyle, TextFieldStyle, outlined_text_field, styled_switch,
};
pub use model::Armed;
use model::{
    ADDS, APPLIES, CANCELS, Cancellable, Change, NAME_HINT, NONE_TO_CANCEL, Row, SUBTITLE, WHICH,
    cancel_params, cancellable, cancelled, count_line, created, deleted, not_made, rows,
    take_out_params, taken_out,
};
use serde_json::{Value, json};

/// Between the head's parts (:143), the name and Create (:169), the
/// scenarios (:188), the chosen scenario's buttons (:309), and the
/// payments to cancel (:337).
const HEAD_GAP: f32 = 8.0;
const NAME_GAP: f32 = 6.0;
const ROWS_GAP: f32 = 4.0;
const ACTIONS_GAP: f32 = 8.0;
const PICKS_GAP: f32 = 3.0;
/// How wide the name is (:172).
const NAME_W: f32 = 260.0;
/// A scenario's row: its corners (:196), inside it (:216), between its
/// lines (:217), between the parts of its first line (:221) and between its
/// switch and its × (:283).
const ROW_RADIUS: f32 = 5.0;
const ROW_INSIDE: f32 = 6.0;
const ROW_LINES_GAP: f32 = 3.0;
const TOP_GAP: f32 = 8.0;
const CONTROLS_GAP: f32 = 5.0;
/// A change's line: between its parts (:250), and the width of its sign
/// (:252).
const CHANGE_GAP: f32 = 6.0;
const SIGN_W: f32 = 14.0;
/// Above a scenario's first change, besides the gap between its lines:
/// room for that change's ×, which is higher than its line, under the
/// scenario's own × (`change_line`).
const FIRST_CHANGE_TOP: f32 = 5.0;
/// A payment to cancel: its row's height and corners, what is in it 6 in
/// from its left, and between its parts (:353-359).
const PICK_H: f32 = 22.0;
const PICK_RADIUS: f32 = 3.0;
const PICK_SIDE: f32 = 6.0;
const PICK_GAP: f32 = 8.0;

/// The panel's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The panel's box.
    pub panel: NodeRef,
    /// The row of the name and Create.
    pub naming: NodeRef,
    pub name: NodeRef,
}

/// What the scenarios panel holds, which the window keeps while it is open
/// (`AppState::what_if`), as the QML's panel kept it while it was hidden.
/// Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct WhatIf {
    /// The scenario chosen (`selected`, :33).
    pub chosen: Signal<Option<i64>>,
    /// Whether the name of a new scenario is asked for (`creating`, :34).
    pub naming: Signal<bool>,
    /// The name typed (`nameField`, :170-175).
    pub name: Signal<String>,
    /// Whether the payments a scenario can cancel are listed
    /// (`cancelling`, :35).
    pub cancelling: Signal<bool>,
    /// The × armed, if one is (`armedForDelete`, :42).
    pub armed: Signal<Option<Armed>>,
    /// A write is in flight (`saving`, :37-39).
    pub saving: Signal<bool>,
    /// What the note line says (`note`, :36).
    pub said: Signal<Option<Said>>,
    /// What `series.list` answered last (`series`, :21).
    pub series: Signal<Option<Value>>,
    pub inputs: Inputs,
}

impl WhatIf {
    /// The panel as it first is: nothing chosen, nothing asked. Make it in
    /// the window's root: what it holds is the window's.
    pub fn new() -> WhatIf {
        WhatIf {
            chosen: signal(None),
            naming: signal(false),
            name: signal(String::new()),
            cancelling: signal(false),
            armed: signal(None),
            saving: signal(false),
            said: signal(None),
            series: signal(None),
            inputs: Inputs {
                panel: node_ref(),
                naming: node_ref(),
                name: node_ref(),
            },
        }
    }

    /// A click on a scenario's row: it is chosen, or unchosen if it was,
    /// and no × is armed any more (:204-208).
    pub fn choose(self, id: i64) {
        batch(|| {
            self.armed.set(None);
            let next = (self.chosen.get_untracked() != Some(id)).then_some(id);
            self.chosen.set(next);
        });
    }
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let w = state.what_if;
    let scenarios = memo(move || {
        state
            .loaded
            .with(|loaded| loaded.scenarios.as_ref().map(reply::scenarios))
    });
    let series = memo(move || {
        w.series
            .with(|answer| answer.as_ref().map(reply::series_list))
    });
    let scales = state.scales();
    let rows = memo(move || {
        let scenarios =
            scenarios.with(|read| read.clone().and_then(Result::ok).unwrap_or_default());
        let series = series.with(|read| read.clone().and_then(Result::ok).unwrap_or_default());
        scales.with(|scales| rows(&scenarios, &series, scales))
    });
    // What the scenario chosen can cancel; nothing while none is.
    let to_cancel = memo(move || {
        let Some(scenario_id) = w.chosen.get() else {
            return Vec::new();
        };
        let series = series.with(|read| read.clone().and_then(Result::ok).unwrap_or_default());
        scales.with(|scales| cancellable(&series, scenario_id, scales))
    });
    // The scenario chosen, while the book has it, and its name.
    let chosen = memo(move || {
        let id = w.chosen.get()?;
        rows.with(|rows| {
            rows.iter()
                .find(|row| row.id == id)
                .map(|row| (row.id, row.name.clone()))
        })
    });
    reload(state);
    panel_box_headed(head(state, rows))
        .node_ref(w.inputs.panel)
        .flex_1()
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .child(naming(state))
        .child(faults(move || {
            vec![scenarios.with(fault), series.with(fault)]
        }))
        .child(list(state, rows))
        .child(actions(state, chosen))
        .child(to_cancel_list(state, chosen, to_cancel))
        .child(status_line(move || w.said.get()))
}

/// Asks for `series.list` as the panel shows, and again whenever the book
/// is written to while it shows (`reload`, :44-52).
fn reload(state: AppState) {
    let w = state.what_if;
    effect_with(move |before: Option<(bool, u64)>| {
        let now = (
            state.panel.get() == Panel::Scenarios,
            state.core.revision.get(),
        );
        if now.0 && before != Some(now) {
            untrack(|| {
                state.request(reply::SERIES, json!({}), move |answer| {
                    if let Ok(answer) = answer {
                        w.series.set(Some(answer));
                    }
                });
            });
        }
        now
    });
}

/// The head (:141-164): SCENARIOS, what a scenario does, and "+ scenario",
/// which asks for a new one's name, or "Cancel" while it does; the one
/// filled button while the book has no scenario (:160).
fn head(state: AppState, rows: Memo<Vec<Row>>) -> Div {
    let w = state.what_if;
    let first = memo(move || rows.with(Vec::is_empty) && !w.naming.get());
    let label = move || {
        if w.naming.get() {
            "Cancel".to_owned()
        } else {
            "+ scenario".to_owned()
        }
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(section_label(Panel::Scenarios.title()).flex_none())
        .child(
            ui_text(SUBTITLE, FONT_SIZE - 3.0, TEXT_FAINT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(div().flex_none().child(dyn_view(move || {
            let filled = first.get();
            untrack(|| {
                let off = move || w.saving.get();
                let button = if filled {
                    buttons::filled(state.keys, label, off)
                } else {
                    buttons::outlined(state.keys, label, off)
                };
                button.on_click(move |_| ask_for_a_name(state, !w.naming.get_untracked()))
            })
        })))
}

/// "+ scenario" or "Cancel": the name is asked for, with the keys in it,
/// or no longer, and the payments to cancel are not listed (:162).
fn ask_for_a_name(state: AppState, on: bool) {
    let w = state.what_if;
    if !on && within(w.inputs.naming) {
        state.keys.focus();
    }
    batch(|| {
        w.naming.set(on);
        w.cancelling.set(false);
    });
    if on {
        w.inputs.name.focus();
    } else {
        to_the_window_if_lost(state.keys);
    }
}

/// The name of a new scenario, and Create (:166-183).
fn naming(state: AppState) -> Div {
    let w = state.what_if;
    let off = move || w.name.with(|name| name.trim().is_empty()) || w.saving.get();
    div()
        .node_ref(w.inputs.naming)
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(NAME_GAP)
        .dyn_style(move |s| if w.naming.get() { s } else { s.hidden() })
        .child(
            div().flex_none().w(NAME_W).child(
                outlined_text_field(
                    w.name,
                    TextFieldStyle::new()
                        .label("name")
                        .placeholder(NAME_HINT)
                        .input_ref(w.inputs.name)
                        .on_submit(move |_| create(state)),
                )
                .w_full(),
            ),
        )
        .child(buttons::submit(
            state.keys,
            move || buttons::create_label(w.saving.get()),
            off,
            move || create(state),
        ))
}

/// The scenarios, in the core's order (:185-304).
fn list(state: AppState, rows: Memo<Vec<Row>>) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(ROWS_GAP)
        .child(dyn_view(move || {
            let rows = rows.get();
            untrack(|| fragment(rows.into_iter().map(|row| scenario(state, row))))
        }))
}

/// What sits in a row and takes its own clicks: a click on it does not
/// reach the row, which a click chooses.
fn its_own(view: Div) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(CONTROLS_GAP)
        .on_click(|click| click.stop_propagation())
        .child(view)
}

/// A scenario's row (:191-302): its name, how many changes it makes, or in
/// `warnAmber` that it makes none, its switch and its ×, and under them its
/// changes. Outlined in `line`; the chosen one is filled `surfaceRaised`
/// and outlined in `red`.
fn scenario(state: AppState, row: Row) -> Div {
    let w = state.what_if;
    let id = row.id;
    let on = move || state.scenarios_on.with(|on| on.contains(&id));
    let name = row.name.clone();
    let switch = styled_switch(
        Binding::new(on, move |wanted: bool| {
            if wanted != untrack(on) {
                w.armed.set(None);
                state.toggle_scenario(id);
            }
        }),
        SwitchStyle::new(),
    );
    let delete_it = {
        let name = name.clone();
        arming_button(
            Arming::new("×", "delete?").disabled_when(move || w.saving.get()),
            Binding::new(
                move || w.armed.get() == Some(Armed::Scenario(id)),
                move |arm: bool| w.armed.set(arm.then_some(Armed::Scenario(id))),
            ),
            move || delete(state, id, name.clone()),
        )
    };
    let count = ui_text(
        count_line(row.series_count),
        FONT_SIZE - 3.0,
        if row.series_count == 0 {
            WARN_AMBER
        } else {
            TEXT_FAINT
        },
    )
    .flex_none();
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(ROW_LINES_GAP)
        .p(ROW_INSIDE)
        .rounded(ROW_RADIUS)
        .border(1.0_f32)
        .border_color(color(LINE))
        .cursor(CursorIcon::Pointer)
        .dyn_style(move |s| {
            if w.chosen.get() == Some(id) {
                chosen_row(s)
            } else {
                s
            }
        })
        .on_click(move |_| w.choose(id))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(TOP_GAP)
                .whitespace_nowrap()
                .child(
                    ui_text(row.name.clone(), FONT_SIZE, TEXT)
                        .min_w(0.0_f32)
                        .text_ellipsis(),
                )
                .child(count)
                .child(div().flex_1())
                .child(its_own(switch).child(delete_it)),
        )
        .children(row.changes.into_iter().enumerate().map(|(at, change)| {
            let line = change_line(state, id, name.clone(), change);
            if at == 0 {
                line.mt(FIRST_CHANGE_TOP)
            } else {
                line
            }
        }))
}

/// A change's line (:245-276): "+" in `okGreen` and the payment it adds, or
/// "−" in `red` and the one it cancels or replaces, in `textMuted`, and its
/// amount in faint monospace: as high as its text, as the QML's line was.
///
/// Its ×, which takes it out of its scenario, is drawn over the line's
/// right end and takes no room in it, and shows only while the pointer is
/// over the line, while the × has the keys, and while it is armed, wherever
/// the pointer is then (Sophie's pick, 7/12/2026). Hidden, it is see-through
/// and lets the pointer through, and Tab still reaches it.
fn change_line(state: AppState, scenario_id: i64, scenario_name: String, change: Change) -> Div {
    let w = state.what_if;
    let series_id = change.series_id;
    let (sign, tone) = if change.cancels {
        (CANCELS, RED)
    } else {
        (ADDS, OK_GREEN)
    };
    let (pointed_at, has_the_keys) = (signal(false), signal(false));
    let armed = move || w.armed.get() == Some(Armed::Change(series_id));
    let shows = move || pointed_at.get() || has_the_keys.get() || armed();
    let line = div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(CHANGE_GAP)
        .whitespace_nowrap()
        .on_hover(move |over| pointed_at.set(over))
        .child(mono_text(sign, FONT_SIZE - 2.0, tone).flex_none().w(SIGN_W))
        .child(
            ui_text(change.words.clone(), FONT_SIZE - 3.0, TEXT_MUTED)
                .min_w(0.0_f32)
                .text_ellipsis(),
        );
    let line = match change.amount.clone() {
        Some(amount) => line.child(mono_text(amount, FONT_SIZE - 3.0, TEXT_FAINT).flex_none()),
        None => line,
    };
    let take = arming_button(
        Arming::new("×", "take out?").disabled_when(move || w.saving.get()),
        Binding::new(armed, move |arm: bool| {
            w.armed.set(arm.then_some(Armed::Change(series_id)))
        }),
        move || take_out(state, scenario_id, scenario_name.clone(), change.clone()),
    )
    .on_focus_change(move |on| has_the_keys.set(on));
    // As high as the line, at its right end, the × in its middle and over
    // what is above and below it.
    line.child(
        its_own(take)
            .absolute()
            .top(0.0_f32)
            .bottom(0.0_f32)
            .right(0.0_f32)
            .dyn_style(move |s| {
                if shows() {
                    s
                } else {
                    s.opacity(0.0_f32).pointer_events_none()
                }
            }),
    )
}

/// For the scenario chosen (:306-331): "Add a payment", "Cancel a payment"
/// or "Close" while the payments to cancel are listed, and that changes
/// count only while it is on.
fn actions(state: AppState, chosen: Memo<Option<(i64, String)>>) -> Div {
    let w = state.what_if;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ACTIONS_GAP)
        .whitespace_nowrap()
        .dyn_style(move |s| {
            if chosen.with(Option::is_some) {
                s
            } else {
                s.hidden()
            }
        })
        .child(
            div().flex_none().child(
                buttons::filled(state.keys, "Add a payment", || false)
                    .on_click(move |_| add_payment(state, chosen)),
            ),
        )
        .child(
            div().flex_none().child(
                buttons::outlined(
                    state.keys,
                    move || {
                        if w.cancelling.get() {
                            "Close".to_owned()
                        } else {
                            "Cancel a payment".to_owned()
                        }
                    },
                    move || w.saving.get(),
                )
                .on_click(move |_| w.cancelling.update(|open| *open = !*open)),
            ),
        )
        .child(
            ui_text(APPLIES, FONT_SIZE - 3.0, TEXT_FAINT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
}

/// The book's own recurring payments, for the scenario chosen to cancel
/// one of, while "Cancel a payment" lists them (:333-393): a click on one
/// cancels it, all of it and wherever the scenario is on, as the question
/// over them says.
fn to_cancel_list(
    state: AppState,
    chosen: Memo<Option<(i64, String)>>,
    payments: Memo<Vec<Cancellable>>,
) -> Div {
    let w = state.what_if;
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(PICKS_GAP)
        .dyn_style(move |s| {
            if w.cancelling.get() && chosen.with(Option::is_some) {
                s
            } else {
                s.hidden()
            }
        })
        .child(ui_text(WHICH, FONT_SIZE - 3.0, WARN_AMBER))
        .child(dyn_view(move || {
            let payments = payments.get();
            untrack(|| {
                fragment(
                    payments
                        .into_iter()
                        .map(|payment| to_cancel(state, chosen, payment)),
                )
            })
        }))
        .child(
            div()
                .flex_none()
                .dyn_style(move |s| {
                    if payments.with(Vec::is_empty) {
                        s
                    } else {
                        s.hidden()
                    }
                })
                .child(ui_text(NONE_TO_CANCEL, FONT_SIZE - 3.0, TEXT_FAINT)),
        )
}

/// A payment to cancel (:349-384): its description and its amount, lit
/// `surfaceRaised` under the pointer.
fn to_cancel(state: AppState, chosen: Memo<Option<(i64, String)>>, payment: Cancellable) -> Div {
    let line = div()
        .flex_none()
        .h(PICK_H)
        .flex()
        .flex_row()
        .items_center()
        .gap(PICK_GAP)
        .pl(PICK_SIDE)
        .rounded(PICK_RADIUS)
        .whitespace_nowrap()
        .cursor(CursorIcon::Pointer)
        .hover(|s| s.bg(color(SURFACE_RAISED)))
        .child(
            ui_text(payment.description.clone(), FONT_SIZE - 2.0, TEXT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        );
    let line = match payment.amount.clone() {
        Some(amount) => line.child(mono_text(amount, FONT_SIZE - 3.0, TEXT_FAINT).flex_none()),
        None => line,
    };
    line.on_click(move |_| cancel(state, chosen, &payment))
}

/// "Add a payment": the form for a new recurring payment, for a payment
/// only in the scenario chosen (`addPaymentRequested`, :310-318).
fn add_payment(state: AppState, chosen: Memo<Option<(i64, String)>>) {
    let Some((scenario_id, name)) = untrack(|| chosen.get()) else {
        return;
    };
    batch(|| {
        state.what_if.cancelling.set(false);
        state.new_hypothetical(Hypothetical { scenario_id, name });
    });
}

/// Makes a scenario of the name typed (`create`, :88-99): once the core has,
/// the name is no longer asked for and is emptied, the new scenario is
/// chosen, and a snackbar says so. A name taken is said in the window's
/// words (`model::not_made`).
fn create(state: AppState) {
    let w = state.what_if;
    let name = w.name.with_untracked(|name| name.trim().to_owned());
    if name.is_empty() {
        return;
    }
    let sent = name.clone();
    write_once_or(
        state,
        w.saving,
        w.said,
        "scenario.create",
        json!({ "name": name }),
        move |made| {
            if within(w.inputs.naming) {
                state.keys.focus();
            }
            w.naming.set(false);
            w.name.set(String::new());
            w.chosen.set(made["id"].as_i64());
            state.confirm(created(&name));
        },
        move |failed| w.said.set(Some(Said::error(not_made(&failed, &sent)))),
    );
}

/// Deletes a scenario, and with it its changes (`remove`, :101-113): once
/// the core has, it is unchosen if it was chosen, switched off if it was
/// on, so that the projection is not asked for a scenario that is not
/// there, and a snackbar says so. The keys go to the window's box as the ×
/// acts, for its row goes.
fn delete(state: AppState, id: i64, name: String) {
    let w = state.what_if;
    state.keys.focus();
    write_once(
        state,
        w.saving,
        w.said,
        Write::Change,
        "scenario.delete",
        json!({ "id": id }),
        move |_| {
            if w.chosen.get_untracked() == Some(id) {
                w.chosen.set(None);
            }
            if state.scenarios_on.with_untracked(|on| on.contains(&id)) {
                state.toggle_scenario(id);
            }
            state.confirm(deleted(&name));
        },
    );
}

/// Takes a change back out of its scenario (Sophie's pick, 7/12/2026):
/// every row of it, a chain's every leg, and nothing else. The keys go to
/// the window's box as the × acts, for its line goes.
fn take_out(state: AppState, scenario_id: i64, scenario_name: String, change: Change) {
    let w = state.what_if;
    state.keys.focus();
    write_once(
        state,
        w.saving,
        w.said,
        Write::Change,
        "scenario.remove_change",
        take_out_params(change.series_id, scenario_id),
        move |_| state.confirm(taken_out(&change.name, &scenario_name)),
    );
}

/// Cancels a payment of the book's own in the scenario chosen
/// (`cancelSeries`, :115-134): a row of the scenario's that names it and
/// moves no money. Once the core has answered, the payments to cancel are
/// no longer listed, whatever it answered, and a cancel made is said in a
/// snackbar.
fn cancel(state: AppState, chosen: Memo<Option<(i64, String)>>, payment: &Cancellable) {
    let w = state.what_if;
    let Some((scenario_id, scenario_name)) = untrack(|| chosen.get()) else {
        return;
    };
    let description = payment.description.clone();
    write_once_or(
        state,
        w.saving,
        w.said,
        "series.create",
        cancel_params(payment, scenario_id),
        move |_| {
            w.cancelling.set(false);
            state.confirm(cancelled(&description, &scenario_name));
        },
        move |failed| {
            w.cancelling.set(false);
            w.said.set(Some(Said::error(Write::Change.failed(&failed))));
        },
    );
}
