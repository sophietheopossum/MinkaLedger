//! The rules, RECURRING PAYMENTS (`Panel::Rules`, the "recurring" tab): the
//! port of modules/RulesPanel.qml's list. Every recurring payment of the
//! book as one rule, however many times it was changed from a date, with
//! when it pays next, what it comes to a month, what was recorded against
//! it, how it ends and what is wrong with it; then the what-ifs' rules and
//! cancels, and the card and loan rules, which nothing edits. What it makes
//! of the core's answer is `model`'s.
//!
//! The book is asked for its rules (`series.review`) as the tab shows, and
//! again whenever the book is written to while it shows (:52-56, :74-92).
//! "+ new" opens the form for a new recurring payment
//! (`AppState::new_recurring`), the one filled button while the book has no
//! rule (:407-413). The chips choose what the list shows, each with its
//! count (:422-440); the search finds a rule by its name, its schedule and
//! its accounts (:237-252), what matches best first. The ended rules are
//! folded under their header, which a click opens and folds again
//! (:276-282). A rule's "edit", or a click on its row, opens the editor on
//! it ([`open_editor`]); "end" opens the end chooser under it, one at a
//! time, which ends it the day before its next payment, on a day typed, or
//! takes its end away (:720-770, [`end`]). The pointer over a rule shows
//! everything about it in a card that follows the pointer (:776-848).
//! "Edit rule…" in the occurrence editor opens the editor on that
//! occurrence's rule, as a change from its day, once the book has answered
//! (:94-128, shell.qml:158-172).
//!
//! The editor shows in the panel in place of the list, and "recurring"
//! stays lit; "← all rules", Cancel and Escape go back to the list as it
//! was, with its filter, its search and where it was scrolled to, and so
//! does a change saved or undone, with a snackbar that says what was done
//! ([`editor`]).
//!
//! What differs from the QML, each a default told to Sophie (8/12/2026),
//! or for the reason given:
//! - there is no Close: the tabs navigate (:414-419);
//! - within each group, what a search finds is in the order of how well it
//!   matches, its name first, then the accounts it visits, then its
//!   schedule, then the query inside a word, where the QML kept the list's
//!   order (:245-251): "rent" still finds the rules paid from Current, after
//!   the rent (Sophie's pick, 9/12/2026; `model::found`);
//! - the filters are md3e's filter chips, the search md3e's outlined field,
//!   a row's "edit" and "end" its tonal buttons, "end" a tonal toggle, in
//!   whose place md3e's close icon shows while its chooser is open, where
//!   the QML's read "×" (:706): a tonal icon toggle of the compact size,
//!   `red` with `ground` on it as "end" would be, and called "close" for
//!   assistive technology (Sophie's pick, 9/12/2026); the keys, when one
//!   of the two has them, go to the other. The chooser's "end on that
//!   date" is its filled button, the rest outlined;
//! - a row's "edit" and "end" sit side by side, where the QML stacked them
//!   in a column 60 wide (:690-717): two of md3e's compact buttons, 28
//!   high, one over the other would make every row higher than its lines;
//! - the chooser's day is the kit's date field, shown and typed d/M/yyyy
//!   (:738-745), and "end on that date" and Enter send only a whole date,
//!   so a half-typed one is never sent, and never as "no end" (:336-337);
//!   `series.end` is told the day it is as of, which its refusal speaks
//!   from, where the QML left that to the core's clock (:341);
//! - while a chooser is open no row's click opens the editor, where the
//!   QML switched off its own row's alone (:583-585): a click on another
//!   row would throw the date typed away just the same. "edit" still opens
//!   it. A chooser whose rule a filter or a search hides is closed;
//! - what was done is said in a snackbar for 12 seconds
//!   (`kit::messages::RULES_NOTE`), in the QML's words (:358), where the
//!   QML's note was a green line (:442-450); a refusal, and that the rule
//!   asked from UPCOMING is gone, are on the status line in `warnAmber`,
//!   where the QML's was `red` (:451-459); when the core stops mid-write
//!   it says the kit's words (`kit::messages::Write::Change`, :86-91);
//! - every date is d/M/yyyy, the window's (`model`);
//! - errors in a rule are `warnAmber`, where the QML drew them `red`
//!   (:204-206, :846);
//! - the card's lines wrap inside the panel where the QML's ran past its
//!   edge (:783), and it is placed with the room it is given then
//!   ([`CARD_HANG`], `kit::tip::card`);
//! - "custom legs" has no "  ·  " before it when it is a rule's only badge
//!   (:612);
//! - the ended rules' header has md3e's chevron after it, where the QML
//!   wrote "▸" and "▾" (:278), and a chain md3e's link before its badges,
//!   where the QML wrote "⛓" (:167): the window's fonts have none of the
//!   three;
//! - the rules are asked again when the date turns while the tab shows:
//!   everything the window shows is as of today (`today.rs`);
//! - a reply that does not read is said in `warnAmber` monospace, as the
//!   overview says one.
//!
//! One write is in flight at a time (`saving`, :47): while it is, the
//! chooser's buttons are off, and Enter sends nothing.
//!
//! The book gives a freed recurring payment's id to the next one made
//! (`series.id`, migrations/0001_init.sql:77-78), so a row shown from an
//! answer asked for before the book's last write may stand for another
//! rule by then. While the list shows such rows ([`rows_are_current`],
//! Sophie's rule for UPCOMING's rows, 7/12/2026), a row's click opens
//! nothing, its "edit" and "end" are off and do nothing, and so are the
//! chooser's buttons and Enter in its day: from the write's answer until
//! the rules asked again are answered, or for as long as that is refused.
//! And the core does what it is sent in order, so the same holds while a
//! write another panel sent is in flight ([`rows_open`], Sophie's answer,
//! 10/12/2026): one sent then is done after it. Meanwhile the status line
//! says that the list waits for the book, in faint words, in place of what
//! it said ([`elsewhere`]).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! RulesPanel.qml.

pub mod editor;
pub mod model;
#[cfg(test)]
mod tests;

use crate::frame::panel_box_headed;
use crate::kit::buttons::{self, SAVING};
use crate::kit::chips::{chip_row, choice};
use crate::kit::date::{DATE_W, date_field};
use crate::kit::focus::{a_menu_is_open, has_the_keys, within};
use crate::kit::messages::{
    RULES_NOTE, Said, WAITING, Write, fault, faults, status_line, write_once,
};
use crate::kit::rows::{current, its_own, search_field, shown_while};
use crate::kit::schedule::LAST_PAYMENT;
use crate::kit::tip::{self, Hang};
use crate::model::Scales;
use crate::model::dates::{dmy, typed};
use crate::model::reply::{self, Direction, Review, Rule};
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Panel, RuleAsked};
use crate::theme::*;
use crate::today::iso;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, sized_icon};
use anti_webui_md3e::icons;
use anti_webui_md3e::typography::TextStyle;
use chrono::NaiveDate;
use model::Tone;
use model::*;
use serde_json::{Value, json};

/// Between the list's parts (:367), the head's (:372), the title and the
/// summary (:377), and the chips' rows when they wrap.
const PARTS_GAP: f32 = 6.0;
const HEAD_GAP: f32 = 10.0;
const TITLE_GAP: f32 = 10.0;
const CHIPS_DOWN: f32 = 4.0;
/// Between the list's lines (:473), and how high a header and a cancel are
/// (:484-485); how big a header's arrow is, and how far from its words.
const ROWS_GAP: f32 = 3.0;
const HEADER_H: f32 = 22.0;
const ARROW_SIZE: f32 = 14.0;
const ARROW_GAP: f32 = 2.0;
/// A rule's row: its corners (:575), inside it (:594-595), between its
/// lines (:597) and between the parts of a line (:600, :633), its amount's
/// column (:655-657) and between that and its buttons, and between its
/// buttons (:696).
const ROW_RADIUS: f32 = 4.0;
const ROW_SIDE: f32 = 8.0;
const ROW_TOP: f32 = 6.0;
const LINES_GAP: f32 = 1.0;
const LINE_GAP: f32 = 8.0;
/// The link before a chain's badges, where the QML wrote "⛓" (:167), and
/// between it and them.
const LINK_SIZE: f32 = 12.0;
const LINK_GAP: f32 = 2.0;
const COLUMNS_GAP: f32 = 10.0;
const AMOUNT_W: f32 = 150.0;
const BUTTONS_GAP: f32 = 4.0;
/// Each side of an extra small button's label (anti-webui-md3e's
/// button.rs), for the room "end" takes, which the close icon, 28 wide,
/// takes in turn.
const BUTTON_SIDE: f32 = 12.0;
/// A card's or a loan's rule: 5 above and under its lines (:487).
const FIXED_TOP: f32 = 5.0;
/// The end chooser: under the row's lines (:725), and between its parts
/// (:726).
const CHOOSER_TOP: f32 = 6.0;
const CHOOSER_GAP: f32 = 6.0;
/// How the card under the pointer hangs from it (`kit::tip`, :780-781,
/// :327-334): 14 right of the pointer and 18 under it; above it, 30 clear
/// of it, when it would come within 4 of the panel's foot.
pub const CARD_HANG: Hang = Hang {
    right: 14.0,
    down: 18.0,
    up: 30.0,
};

/// The panel's boxes and inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The panel's box.
    pub panel: NodeRef,
    /// The list, which scrolls.
    pub list: NodeRef,
    pub search: NodeRef,
    /// The end chooser open, and its date: there is one at most.
    pub chooser: NodeRef,
    pub end: NodeRef,
    /// The editor.
    pub editor: NodeRef,
}

/// The rule the editor is open on (`editing`, :42), and the day a change
/// is to start from, when it was opened from an occurrence (`editor.load`,
/// :110-116).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub rule: Rule,
    pub from: Option<NaiveDate>,
}

/// What the rules panel holds (`AppState::rules`), which the window keeps
/// while it is open, as the QML's panel kept it while it was hidden.
/// Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Rules {
    /// What `series.review` answered last, as it came (`review`, :38).
    pub review: Signal<Option<Value>>,
    /// What the list shows (`filterKey`, :39), what is searched for
    /// (`search`, :40) and whether the ended rules are open
    /// (`showEnded`, :41).
    pub filter: Signal<Filter>,
    pub search: Signal<String>,
    pub show_ended: Signal<bool>,
    /// The rule whose end chooser is open, by its lineage (`endingKey`,
    /// :44), and the day typed in it.
    pub ending: Signal<Option<i64>>,
    pub end_on: Signal<String>,
    /// A write is in flight (`saving`, :47).
    pub saving: Signal<bool>,
    /// What the status line says (`note`, :46).
    pub said: Signal<Option<Said>>,
    /// The rule under the pointer, by its row's key (`hoverRule`, :48),
    /// and where the pointer is in the panel (`tipX`, `tipY`, :49-50).
    pub hovered: Signal<Option<String>>,
    pub pointer: Signal<Option<(f64, f64)>>,
    /// The editor, while it is open, and what it holds.
    pub editor: Signal<Option<Opened>>,
    pub form: editor::Form,
    /// The rule asked from UPCOMING, until the book has answered what its
    /// rules are (`pending`, :43).
    pub pending: Signal<Option<RuleAsked>>,
    pub inputs: Inputs,
    /// Bumped each time the rules are asked for: an answer to what was
    /// asked before is not kept.
    asked: Signal<u64>,
    /// The book's revision the rules shown were asked for at
    /// ([`rows_are_current`]).
    listed_at: Signal<u64>,
    /// The panel's size, once laid out.
    size: Signal<(f32, f32)>,
}

impl Rules {
    /// The panel as it first is: "all", nothing searched, nothing asked.
    /// Make it in the window's root: what it holds is the window's.
    pub fn new() -> Rules {
        Rules {
            review: signal(None),
            filter: signal(Filter::All),
            search: signal(String::new()),
            show_ended: signal(false),
            ending: signal(None),
            end_on: signal(String::new()),
            saving: signal(false),
            said: signal(None),
            hovered: signal(None),
            pointer: signal(None),
            editor: signal(None),
            form: editor::Form::new(),
            pending: signal(None),
            inputs: Inputs {
                panel: node_ref(),
                list: node_ref(),
                search: node_ref(),
                chooser: node_ref(),
                end: node_ref(),
                editor: node_ref(),
            },
            asked: signal(0),
            listed_at: signal(0),
            size: signal((0.0, 0.0)),
        }
    }
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let r = state.rules;
    let read = memo(move || r.review.with(|answer| answer.as_ref().map(reply::review)));
    let review = memo(move || {
        read.with(|read| match read {
            Some(Ok(review)) => Some(review.clone()),
            _ => None,
        })
    });
    let scales = state.scales();
    let items = memo(move || {
        let (filter, show_ended) = (r.filter.get(), r.show_ended.get());
        review.with(|review| match review {
            Some(review) => scales.with(|scales| {
                r.search
                    .with(|search| items(review, filter, search, show_ended, scales))
            }),
            None => Vec::new(),
        })
    });
    follows_the_book(state);
    closes_what_is_hidden(state, items);
    let listing = div()
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(PARTS_GAP)
        .dyn_style(move |s| {
            if r.editor.with(Option::is_some) {
                s.hidden()
            } else {
                s
            }
        })
        .child(head(state, review, scales))
        .child(filters(state, review))
        .child(faults(move || vec![read.with(fault)]))
        .child(status_line(move || {
            if elsewhere(state) {
                Some(Said::faint(WAITING))
            } else {
                r.said.get()
            }
        }))
        .child(
            div()
                .flex_none()
                .dyn_style(move |s| {
                    let none = review.with(|review| {
                        review.as_ref().is_some_and(|review| {
                            review.rules.is_empty() && review.what_if.is_empty()
                        })
                    });
                    if none { s } else { s.hidden() }
                })
                .child(ui_text(NONE_YET, FONT_SIZE - 2.0, TEXT_FAINT)),
        )
        .child(list(state, items));
    panel_box_headed(listing)
        .node_ref(r.inputs.panel)
        .relative()
        .flex_1()
        .min_h(0.0_f32)
        .on_resized(move |width, height| r.size.set_if_changed((width, height)))
        .on_pointer_move(move |e| {
            let scale = untrack(window_scale).as_f64();
            let at = (f64::from(e.local.x) / scale, f64::from(e.local.y) / scale);
            r.pointer.set_if_changed(Some(at));
        })
        .on_hover(move |inside| {
            if !inside {
                batch(|| {
                    r.pointer.set_if_changed(None);
                    r.hovered.set_if_changed(None);
                });
            }
        })
        .child(editor::editor(state))
        .child(card(state, items, scales))
}

/// The rules are asked for as the panel shows, the rule asked from
/// UPCOMING taken first, and again whenever the book is written to or the
/// date turns while it shows. When it is left, the editor, the chooser and
/// the card close, and a rule asked for and not yet opened is let go
/// (:74-82).
fn follows_the_book(state: AppState) {
    let r = state.rules;
    state.ask_while_shown(
        Panel::Rules,
        move || r.pending.set(state.take_rule_to_open()),
        move || ask(state),
    );
    effect_with(move |before: Option<NaiveDate>| {
        let today = state.today.get();
        if before.is_some_and(|before| before != today)
            && untrack(|| state.panel.get() == Panel::Rules)
        {
            untrack(|| ask(state));
        }
        today
    });
    effect_with(move |before: Option<bool>| {
        let shown = state.panel.get() == Panel::Rules;
        if before == Some(true) && !shown {
            untrack(|| left(state));
        }
        shown
    });
}

/// The panel was left (:77-81).
fn left(state: AppState) {
    let r = state.rules;
    close_chooser(state);
    batch(|| {
        r.editor.set(None);
        r.hovered.set(None);
        r.pointer.set(None);
        r.pending.set(None);
    });
}

/// A chooser whose rule no longer shows, for a filter or a search, closes.
fn closes_what_is_hidden(state: AppState, items: Memo<Vec<Item>>) {
    let r = state.rules;
    effect(move || {
        let Some(lineage) = r.ending.get() else {
            return;
        };
        let shown = items.with(|items| {
            items
                .iter()
                .any(|item| matches!(item, Item::Rule(row) if row.rule.lineage_id == lineage))
        });
        if !shown {
            untrack(|| close_chooser(state));
        }
    });
}

/// Asks the book for its rules as of today (`reload`, :52-56). Only the
/// answer to the last question is kept, and the rules it lists are of the
/// book as it was when it was asked ([`rows_are_current`]). A refusal is
/// said, and what was shown stays (:58-61).
pub fn ask(state: AppState) {
    let r = state.rules;
    let ticket = r.asked.get_untracked() + 1;
    r.asked.set(ticket);
    let at = state.core.revision.get_untracked();
    let today = state.today.get_untracked();
    state.request(
        reply::REVIEW,
        json!({ "as_of": iso(today) }),
        move |answer| {
            if r.asked.get_untracked() != ticket {
                return;
            }
            batch(|| match answer {
                Ok(answer) => {
                    let read = reply::review(&answer);
                    r.review.set(Some(answer));
                    r.listed_at.set(at);
                    match read {
                        Ok(review) => reviewed(state, &review),
                        Err(_) => let_go_if_stale(state),
                    }
                }
                Err(failed) => {
                    r.said.set(Some(Said::error(failed.to_string())));
                    let_go_if_stale(state);
                }
            });
        },
    );
}

/// Whether the rules the list shows are of the book as it is: they were
/// asked for after the book's last write (`kit::rows::current`). Tracked.
pub fn rows_are_current(state: AppState) -> bool {
    current(state, state.rules.listed_at.get())
}

/// Whether a rule shown may be opened or ended: not while the rules shown
/// are stale ([`rows_are_current`]), nor while a write another panel sent
/// is in flight ([`elsewhere`]). Tracked.
pub fn rows_open(state: AppState) -> bool {
    rows_are_current(state) && !elsewhere(state)
}

/// A write another panel sent is in flight (`core::Status::writing_besides`),
/// which the core does before one sent now, on rules whose ids it may have
/// freed and given again (Sophie's answer, 10/12/2026). The list's own end,
/// one at a time, is not another's. Tracked.
pub fn elsewhere(state: AppState) -> bool {
    state.core.writing_besides(state.rules.saving.get())
}

/// The book's rules have come (`reviewed`, :62-72): the status line is
/// cleared, and a rule asked from UPCOMING is opened in the editor, as a
/// change from its day, or said to be gone. One asked before the book was
/// last written to is let go: its id may be another rule's since.
fn reviewed(state: AppState, review: &Review) {
    let r = state.rules;
    r.said.set(None);
    let Some(asked) = r.pending.get_untracked() else {
        return;
    };
    r.pending.set(None);
    if asked.revision != state.core.revision.get_untracked() {
        return;
    }
    match find_rule(review, asked.series_id) {
        Some(rule) => open_editor(state, rule, Some(asked.occurrence_on)),
        None => r.said.set(Some(Said::error(GONE))),
    }
}

/// A rule asked from UPCOMING is let go once the book has been written to
/// since: until then it waits for an answer that reads.
fn let_go_if_stale(state: AppState) {
    let r = state.rules;
    let revision = state.core.revision.get_untracked();
    if r.pending
        .with_untracked(|asked| asked.is_some_and(|asked| asked.revision != revision))
    {
        r.pending.set(None);
    }
}

/// The editor opens on `rule`, as a change from `from` when it is given,
/// in place of the list; the chooser and the card close (`openEditor`,
/// :110-116). Every way into the editor comes here: "edit", a click on a
/// row, and the rule asked from UPCOMING.
pub fn open_editor(state: AppState, rule: Rule, from: Option<NaiveDate>) {
    let r = state.rules;
    close_chooser(state);
    if within(r.inputs.panel) {
        state.keys.focus();
    }
    batch(|| {
        r.hovered.set(None);
        editor::load(state, &rule, from);
        r.editor.set(Some(Opened { rule, from }));
    });
}

/// Back to the list as it was, from the editor, with `note` said in a
/// snackbar for 12 seconds when there is one, and the rules asked for
/// again (`backToList`, :117-122).
pub fn back_to_list(state: AppState, note: Option<String>) {
    let r = state.rules;
    if within(r.inputs.editor) {
        state.keys.focus();
    }
    r.editor.set(None);
    if let Some(note) = note {
        state.confirm_for(note, RULES_NOTE);
    }
    ask(state);
}

/// What Escape does on the rules, when nothing took it first: an open
/// menu, a date field's calendar say, is closed by the toolkit first. In
/// the editor it goes back to the list, unless a write is in flight; on
/// the list it closes the end chooser.
pub fn escape(state: AppState, key: &KeyboardEvent) {
    if key.key != Key::Named(NamedKey::Escape)
        || key.is_default_prevented()
        || state.panel.get_untracked() != Panel::Rules
        || a_menu_is_open()
    {
        return;
    }
    let r = state.rules;
    if r.editor.with_untracked(Option::is_some) {
        key.prevent_default();
        editor::cancel(state);
    } else if r.ending.get_untracked().is_some() {
        key.prevent_default();
        close_chooser(state);
    }
}

/// The head (:370-420): RECURRING PAYMENTS and what the book has, faint,
/// what its rules move a month under them in faint monospace, the search,
/// and "+ new", filled while the book has no rule.
fn head(state: AppState, review: Memo<Option<Review>>, scales: Memo<Scales>) -> Div {
    let r = state.rules;
    let first = memo(move || {
        review.with(|review| {
            review
                .as_ref()
                .is_some_and(|review| review.rules.is_empty())
        })
    });
    let summed = memo(move || {
        review.with(|review| {
            review
                .as_ref()
                .map(|review| summary(&review.totals))
                .unwrap_or_default()
        })
    });
    let monthly = memo(move || {
        review.with(|review| {
            review
                .as_ref()
                .map(|review| scales.with(|scales| monthly_line(&review.monthly, scales)))
                .unwrap_or_default()
        })
    });
    // Each in a box that takes no room while it says nothing: a text cut
    // at its end draws its "…" even when it is empty.
    let unless_empty = |text: Memo<String>| {
        move |s: Style| {
            if text.with(String::is_empty) {
                s.hidden()
            } else {
                s
            }
        }
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .child(
            div()
                .flex_1()
                .min_w(0.0_f32)
                .flex()
                .flex_col()
                .gap(LINES_GAP)
                .whitespace_nowrap()
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(TITLE_GAP)
                        .child(section_label(Panel::Rules.title()).flex_none())
                        .child(
                            div()
                                .min_w(0.0_f32)
                                .flex()
                                .flex_row()
                                .dyn_style(unless_empty(summed))
                                .child(
                                    ui_text(move || summed.get(), FONT_SIZE - 3.0, TEXT_FAINT)
                                        .min_w(0.0_f32)
                                        .text_ellipsis(),
                                ),
                        ),
                )
                .child(
                    div()
                        .min_w(0.0_f32)
                        .flex()
                        .flex_row()
                        .dyn_style(unless_empty(monthly))
                        .child(
                            mono_text(move || monthly.get(), FONT_SIZE - 4.0, TEXT_FAINT)
                                .min_w(0.0_f32)
                                .text_ellipsis(),
                        ),
                ),
        )
        .child(search_field(r.search, SEARCH_HINT, r.inputs.search))
        .child(buttons::filled_while(
            state.keys,
            move || first.get(),
            NEW,
            || false,
            move || state.new_recurring(),
        ))
}

/// The filters, each with its count (:422-440).
fn filters(state: AppState, review: Memo<Option<Review>>) -> Div {
    let r = state.rules;
    chip_row(CHIPS_DOWN).children(Filter::ALL.map(|filter| {
        choice(
            state.keys,
            move || {
                review.with(|review| filter.label(review.as_ref().map(|review| &review.totals)))
            },
            move || r.filter.get() == filter,
            move || r.filter.set(filter),
            || false,
        )
    }))
}

/// The list (:468-773): each line kept while it shows, so a chooser keeps
/// what is typed in it when the book answers again. It scrolls, and keeps
/// clear of the scrollbar.
fn list(state: AppState, items: Memo<Vec<Item>>) -> Div {
    let keys = memo(move || {
        items.with(|items| {
            items
                .iter()
                .map(|item| item.key().to_owned())
                .collect::<Vec<String>>()
        })
    });
    div()
        .node_ref(state.rules.inputs.list)
        .flex_1()
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .pr(SCROLLBAR_ZONE)
        .flex()
        .flex_col()
        .gap(ROWS_GAP)
        .child(for_each(
            move || keys.get(),
            |key| key.clone(),
            move |key| item(state, items, key),
        ))
}

/// The line known by `key`, as the list has it now.
fn item(state: AppState, items: Memo<Vec<Item>>, key: String) -> Div {
    let known = key.clone();
    let this =
        memo(move || items.with(|items| items.iter().find(|item| item.key() == known).cloned()));
    match untrack(|| this.get()) {
        Some(Item::Header { what_if, .. }) => header(state, this, what_if),
        Some(Item::Rule(_)) => rule(state, this, key),
        Some(Item::Cancel { .. }) => cancel(this),
        Some(Item::Fixed { .. }) => fixed(this),
        None => div(),
    }
}

/// The row of `this`, while it is a rule's.
fn row_of(this: Memo<Option<Item>>) -> Option<RuleRow> {
    untrack(|| {
        this.with(|item| match item {
            Some(Item::Rule(row)) => Some(RuleRow::clone(row)),
            _ => None,
        })
    })
}

/// What `of` says of the row of `this`, tracked: nothing while it is not
/// a rule's.
fn of_row<T: Default>(this: Memo<Option<Item>>, of: impl Fn(&RuleRow) -> T) -> impl Fn() -> T {
    move || {
        this.with(|item| match item {
            Some(Item::Rule(row)) => of(row),
            _ => T::default(),
        })
    }
}

/// A group's header (:489-503): 22 high, its words at its foot, `purple`
/// for a what-if's; the ended rules' opens and folds them, with an arrow
/// after its words that points at them while they show and to the side
/// while they do not.
fn header(state: AppState, this: Memo<Option<Item>>, what_if: bool) -> Div {
    let r = state.rules;
    let toggles = memo(move || {
        this.with(|item| match item {
            Some(Item::Header { toggles, .. }) => *toggles,
            _ => None,
        })
    });
    let text = move || {
        this.with(|item| match item {
            Some(Item::Header { text, .. }) => text.clone(),
            _ => String::new(),
        })
    };
    div()
        .flex_none()
        .h(HEADER_H)
        .flex()
        .flex_row()
        .items_end()
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(ARROW_GAP)
                .dyn_style(move |s| {
                    if toggles.with(Option::is_some) {
                        s.cursor(CursorIcon::Pointer)
                    } else {
                        s
                    }
                })
                .on_click(move |_| {
                    if untrack(|| toggles.get()).is_some() {
                        r.show_ended.update(|open| *open = !*open);
                    }
                })
                .child(ui_text(
                    text,
                    FONT_SIZE - 3.0,
                    if what_if { PURPLE } else { TEXT_MUTED },
                ))
                .child(dyn_view(move || match toggles.get() {
                    Some(open) => {
                        let arrow = if open {
                            icons::EXPAND_MORE
                        } else {
                            icons::CHEVRON_RIGHT
                        };
                        untrack(|| sized_icon(arrow, ARROW_SIZE).text_color(color(TEXT_MUTED)))
                            .into_view()
                    }
                    None => fragment(Vec::<View>::new()),
                })),
        )
}

/// A what-if's cancel (:505-521): one line, cut with "…", in `purple`.
fn cancel(this: Memo<Option<Item>>) -> Div {
    let text = move || {
        this.with(|item| match item {
            Some(Item::Cancel { text, .. }) => text.clone(),
            _ => String::new(),
        })
    };
    div()
        .flex_none()
        .h(HEADER_H)
        .px(ROW_SIDE)
        .flex()
        .flex_row()
        .items_center()
        .whitespace_nowrap()
        .child(
            ui_text(text, FONT_SIZE - 3.0, PURPLE)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
}

/// A card's or a loan's rule, or an interest rule (:523-569): what it is,
/// which wraps, and under it that nothing edits it, faint, or what is
/// wrong with it, in `warnAmber`.
fn fixed(this: Memo<Option<Item>>) -> Div {
    let line = move || {
        this.with(|item| match item {
            Some(Item::Fixed { line, .. }) => line.clone(),
            _ => String::new(),
        })
    };
    let note = move || {
        this.with(|item| match item {
            Some(Item::Fixed { note, .. }) => note.clone(),
            _ => String::new(),
        })
    };
    let warned = move || this.with(|item| matches!(item, Some(Item::Fixed { warned: true, .. })));
    div()
        .flex_none()
        .px(ROW_SIDE)
        .py(FIXED_TOP)
        .flex()
        .flex_col()
        .gap(LINES_GAP)
        .child(ui_text(line, FONT_SIZE - 3.0, TEXT))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .whitespace_nowrap()
                .child(
                    ui_text(note, FONT_SIZE - 4.0, TEXT_FAINT)
                        .min_w(0.0_f32)
                        .text_ellipsis()
                        .dyn_style(move |s| {
                            s.text_color(color(if warned() { WARN_AMBER } else { TEXT_FAINT }))
                        }),
                ),
        )
}

/// The room a button takes for the widest of `labels`.
fn button_w(labels: &[&str]) -> f32 {
    let style = TextStyle::LABEL_MEDIUM.apply(Style::default());
    let widest = labels
        .iter()
        .map(|label| svg::measure_text(label, &style).0.ceil())
        .fold(0.0, f32::max);
    widest + 2.0 * BUTTON_SIDE
}

/// A rule's row (:571-771): `surfaceRaised` under the pointer and while
/// its chooser is open, outlined `purpleDim` for a what-if's, with its
/// name and badges, where its money goes and when, what is next and what
/// is wrong, its amount, what that comes to a month and its end, and its
/// "edit" and "end"; under them, its end chooser while it is open. A click
/// on it above its chooser opens the editor, but while a chooser is open.
/// While the rules shown are stale, or another panel's write is in flight
/// ([`rows_open`]), "edit" and "end" are off, and neither they nor a click
/// do anything.
fn rule(state: AppState, this: Memo<Option<Item>>, key: String) -> Div {
    let r = state.rules;
    let Some(first) = row_of(this) else {
        return div();
    };
    let lineage = first.rule.lineage_id;
    let what_if = first.rule.scenario_id.is_some();
    let ending = move || r.ending.get() == Some(lineage);
    let pointed_at = {
        let key = key.clone();
        move || {
            r.hovered
                .with(|hovered| hovered.as_deref() == Some(key.as_str()))
        }
    };
    let (entered, left) = (key.clone(), key);
    let custom = of_row(this, |row| row.custom);
    let chained = of_row(this, |row| row.rule.chain_len.is_some_and(|legs| legs != 0));
    let amount_colour = of_row(this, |row| match row.rule.direction {
        Direction::Out => Some(RED),
        Direction::In => Some(OK_GREEN),
        _ => None,
    });
    let end_tone = of_row(this, |row| Some(row.end_tone));
    let has_monthly = of_row(this, |row| row.monthly.is_some());
    let lines = div()
        .flex_1()
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .gap(LINES_GAP)
        .whitespace_nowrap()
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(LINE_GAP)
                .child(
                    ui_text(
                        of_row(this, |row| row.rule.description.clone()),
                        FONT_SIZE - 1.0,
                        TEXT,
                    )
                    .min_w(0.0_f32)
                    .text_ellipsis(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(0.0_f32)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(LINK_GAP)
                        .child(
                            div()
                                .flex_none()
                                .dyn_style(move |s| if chained() { s } else { s.hidden() })
                                .child(
                                    sized_icon(icons::INSERT_LINK, LINK_SIZE)
                                        .text_color(color(PURPLE)),
                                ),
                        )
                        .child(
                            ui_text(
                                of_row(this, |row| row.badges.clone()),
                                FONT_SIZE - 4.0,
                                PURPLE,
                            )
                            .flex_1()
                            .min_w(0.0_f32)
                            .text_ellipsis()
                            .dyn_style(move |s| {
                                s.text_color(color(if custom() { WARN_AMBER } else { PURPLE }))
                            }),
                        ),
                ),
        )
        .child(
            div().flex_none().flex().flex_row().child(
                ui_text(
                    of_row(this, |row| row.schedule.clone()),
                    FONT_SIZE - 4.0,
                    TEXT_FAINT,
                )
                .min_w(0.0_f32)
                .text_ellipsis(),
            ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .gap(LINE_GAP)
                .child(
                    mono_text(
                        of_row(this, |row| row.history.clone()),
                        FONT_SIZE - 4.0,
                        TEXT_FAINT,
                    )
                    .flex_none(),
                )
                .child(
                    ui_text(
                        of_row(this, |row| row.warning.clone()),
                        FONT_SIZE - 4.0,
                        WARN_AMBER,
                    )
                    .flex_1()
                    .min_w(0.0_f32)
                    .text_ellipsis(),
                ),
        );
    let figures = div()
        .flex_none()
        .w(AMOUNT_W)
        .flex()
        .flex_col()
        .items_end()
        .gap(LINES_GAP)
        .whitespace_nowrap()
        .child(
            mono_text(
                of_row(this, |row| row.amount.clone()),
                FONT_SIZE - 1.0,
                TEXT,
            )
            .dyn_style(move |s| s.text_color(color(amount_colour().unwrap_or(TEXT)))),
        )
        .child(
            mono_text(
                of_row(this, |row| row.monthly.clone().unwrap_or_default()),
                FONT_SIZE - 4.0,
                TEXT_FAINT,
            )
            .dyn_style(move |s| if has_monthly() { s } else { s.hidden() }),
        )
        .child(
            ui_text(of_row(this, |row| row.end.clone()), FONT_SIZE - 4.0, TEXT).dyn_style(
                move |s| {
                    let tone = match end_tone() {
                        Some(EndTone::NoEnd) => WARN_AMBER,
                        Some(EndTone::Ended) => TEXT_FAINT,
                        _ => TEXT,
                    };
                    s.text_color(color(tone))
                },
            ),
        );
    let held = move || !rows_open(state);
    let edit = buttons::tonal(state.keys, EDIT, held).on_click(move |_| {
        if !untrack(held)
            && let Some(row) = row_of(this)
        {
            open_editor(state, row.rule, None);
        }
    });
    // "end", and in its place while its chooser is open md3e's close icon,
    // both flipping the chooser; the keys go from the one hidden to the
    // one shown, however the chooser opened or closed.
    let flip = Binding::new(ending, move |open: bool| {
        if open {
            open_chooser(state, this);
        } else {
            close_chooser(state);
        }
    });
    let (end_ref, close_ref) = (node_ref(), node_ref());
    effect(move || {
        let open = ending();
        let (hidden, shown) = if open {
            (end_ref, close_ref)
        } else {
            (close_ref, end_ref)
        };
        if untrack(|| has_the_keys(hidden)) {
            shown.focus();
        }
    });
    let end_it = div()
        .flex_none()
        .flex()
        .flex_row()
        .child(
            div()
                .flex_none()
                .dyn_style(shown_while(move || !ending()))
                .child(buttons::toggle(state.keys, END, flip, held).node_ref(end_ref)),
        )
        .child(
            div().flex_none().dyn_style(shown_while(ending)).child(
                buttons::close_toggle(state.keys, CLOSE_END, flip, || false).node_ref(close_ref),
            ),
        );
    let actions = its_own(
        div()
            .flex_none()
            .min_w(button_w(&[EDIT]))
            .flex()
            .flex_row()
            .child(edit),
    )
    .gap(BUTTONS_GAP)
    .child(
        div()
            .flex_none()
            .min_w(button_w(&[END]))
            .flex()
            .flex_row()
            .child(end_it),
    );
    let row = div()
        .flex_none()
        .flex()
        .flex_col()
        .px(ROW_SIDE)
        .py(ROW_TOP)
        .rounded(ROW_RADIUS)
        .dyn_style(move |s| {
            if pointed_at() || ending() {
                s.bg(color(SURFACE_RAISED))
            } else {
                s
            }
        })
        .on_pointer_move(move |_| {
            if r.hovered
                .with_untracked(|hovered| hovered.as_deref() != Some(entered.as_str()))
            {
                r.hovered.set(Some(entered.clone()));
            }
        })
        .on_hover(move |over| {
            if !over
                && r.hovered
                    .with_untracked(|hovered| hovered.as_deref() == Some(left.as_str()))
            {
                r.hovered.set(None);
            }
        })
        .child(
            // What a click opens the editor from: not the chooser under it,
            // which a click that ends the rule closes before it is done.
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(COLUMNS_GAP)
                .dyn_style(move |s| {
                    if r.ending.with(Option::is_some) || held() {
                        s
                    } else {
                        s.cursor(CursorIcon::Pointer)
                    }
                })
                .on_click(move |_| {
                    if r.ending.get_untracked().is_none()
                        && !untrack(held)
                        && let Some(row) = row_of(this)
                    {
                        open_editor(state, row.rule, None);
                    }
                })
                .child(lines)
                .child(figures)
                .child(actions),
        )
        .child(chooser_slot(state, this, lineage));
    if what_if {
        row.border(1.0_f32).border_color(color(PURPLE_DIM))
    } else {
        row
    }
}

/// Under a rule's row, its end chooser while it is open, built again if
/// what it offers changes under it.
fn chooser_slot(state: AppState, this: Memo<Option<Item>>, lineage: i64) -> Div {
    let r = state.rules;
    let offers = memo(move || {
        this.with(|item| match item {
            Some(Item::Rule(row)) => Some((
                row.before_next,
                row.rule.current.until_on.is_some(),
                row.rule.chain_len,
            )),
            _ => None,
        })
    });
    div().flex_none().child(dyn_view(move || {
        let open = r.ending.get() == Some(lineage);
        let offers = offers.get();
        untrack(|| match (open, offers) {
            (true, Some(offers)) => chooser(state, this, offers).into_view(),
            _ => fragment(Vec::<View>::new()),
        })
    }))
}

/// The end chooser (:720-770): "before the next payment" while the day
/// before it is in the rule's newest part, the last payment's day, "end on
/// that date", which Enter in the day is too, "no end" while the rule has
/// an end, and for a chain that all its legs end together. Its buttons are
/// off while a write is in flight, another panel's included, and while the
/// rules shown are stale ([`rows_open`]).
fn chooser(
    state: AppState,
    this: Memo<Option<Item>>,
    (before_next, has_an_end, legs): (Option<NaiveDate>, bool, Option<i64>),
) -> Div {
    let r = state.rules;
    let day = memo(move || r.end_on.with(|text| typed(text)));
    let busy = move || r.saving.get() || !rows_open(state);
    let end_on_the_day = move || {
        if let Some(day) = untrack(|| day.get()) {
            end(state, this, Some(day));
        }
    };
    let chooser = div()
        .node_ref(r.inputs.chooser)
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(CHOOSER_GAP)
        .pt(CHOOSER_TOP);
    let chooser = match before_next {
        Some(before) => chooser.child(
            buttons::outlined(
                state.keys,
                format!("before the next payment ({})", dmy(before)),
                busy,
            )
            .on_click(move |_| end(state, this, Some(before))),
        ),
        None => chooser,
    };
    let chooser = chooser
        .child(
            date_field(r.end_on, state.today, move || {
                TextFieldStyle::new()
                    .label(LAST_PAYMENT)
                    .input_ref(r.inputs.end)
                    .on_submit(move |_| end_on_the_day())
            })
            .w(DATE_W),
        )
        .child(buttons::submit(
            state.keys,
            move || if r.saving.get() { SAVING } else { END_ON },
            move || day.with(Option::is_none) || busy(),
            end_on_the_day,
        ));
    let chooser = if has_an_end {
        chooser.child(
            buttons::outlined(state.keys, NO_END, busy).on_click(move |_| end(state, this, None)),
        )
    } else {
        chooser
    };
    match legs.filter(|legs| *legs > 1) {
        Some(legs) => chooser.child(ui_text(
            format!("ends all {legs} legs together"),
            FONT_SIZE - 4.0,
            TEXT_FAINT,
        )),
        None => chooser,
    }
}

/// "end": the chooser opens under the row of `this`, holding the day its
/// rule ends, or today, and any other closes (:707-716). Not while the
/// rules shown are stale, nor while another panel's write is in flight
/// ([`rows_open`]).
fn open_chooser(state: AppState, this: Memo<Option<Item>>) {
    let r = state.rules;
    if !untrack(|| rows_open(state)) {
        return;
    }
    let Some(row) = row_of(this) else {
        return;
    };
    let day = row
        .rule
        .current
        .until_on
        .unwrap_or(state.today.get_untracked());
    batch(|| {
        r.end_on.set(dmy(day));
        r.ending.set(Some(row.rule.lineage_id));
    });
}

/// The chooser closes, and gives the keys back to the window if it had
/// them.
pub fn close_chooser(state: AppState) {
    let r = state.rules;
    if r.ending.get_untracked().is_none() {
        return;
    }
    if within(r.inputs.chooser) {
        state.keys.focus();
    }
    r.ending.set(None);
}

/// Ends the rule of `this` on `until`, or takes its end away for none
/// (`endRule`, :338-349): one write at a time. Once it is done its chooser
/// closes, if it is still open, and a snackbar says so for 12 seconds
/// (`ended`, :350-360); a refusal is said on the status line. Another
/// rule's chooser, opened while the write was in flight, stays, where the
/// QML closed whichever was open (:355). Not while the rules shown are
/// stale, nor while another panel's write is in flight ([`rows_open`]):
/// the rule ended is the row's, by its id.
fn end(state: AppState, this: Memo<Option<Item>>, until: Option<NaiveDate>) {
    let r = state.rules;
    if !untrack(|| rows_open(state)) {
        return;
    }
    let Some(row) = row_of(this) else {
        return;
    };
    let Some(params) = end_params(&row.rule, until, state.today.get_untracked()) else {
        return;
    };
    let (description, lineage) = (row.rule.description, row.rule.lineage_id);
    write_once(
        state,
        r.saving,
        r.said,
        Write::Change,
        END_METHOD,
        params,
        move |_| {
            if r.ending.get_untracked() == Some(lineage) {
                close_chooser(state);
            }
            state.confirm_for(ended_note(&description, until), RULES_NOTE);
        },
    );
}

/// The card under the pointer (:776-848): everything about the rule under
/// it, a line each, in `surfaceRaised` with a line of `line` round it,
/// while no chooser and no editor is open. It is no wider than the panel
/// less 4 each side, and its lines wrap. It lets the pointer through.
fn card(state: AppState, items: Memo<Vec<Item>>, scales: Memo<Scales>) -> Div {
    let r = state.rules;
    let lines = memo(move || {
        if r.editor.with(Option::is_some) || r.ending.with(Option::is_some) {
            return Vec::new();
        }
        let Some(key) = r.hovered.get() else {
            return Vec::new();
        };
        items.with(|items| {
            items
                .iter()
                .find_map(|item| match item {
                    Item::Rule(row) if row.key == key => {
                        Some(scales.with(|scales| tip_lines(&row.rule, scales)))
                    }
                    _ => None,
                })
                .unwrap_or_default()
        })
    });
    tip::card(
        move || {
            r.pointer
                .get()
                .filter(|_| lines.with(|lines| !lines.is_empty()))
        },
        CARD_HANG,
        move || r.size.get(),
    )
    .child(dyn_view(move || {
        let lines = lines.get();
        untrack(|| {
            fragment(lines.into_iter().map(|line| {
                let colour = match line.tone {
                    Tone::Text => TEXT,
                    Tone::Faint => TEXT_FAINT,
                    Tone::Muted => TEXT_MUTED,
                    Tone::Warning => WARN_AMBER,
                    Tone::WhatIf => PURPLE,
                };
                if line.mono {
                    mono_text(line.text, FONT_SIZE - 4.0, colour)
                } else {
                    ui_text(line.text, FONT_SIZE - 4.0, colour)
                }
            }))
        })
    }))
}
