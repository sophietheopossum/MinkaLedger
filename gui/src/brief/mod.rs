//! The brief, BRIEF (`Panel::Brief`, the "brief" tab): the port of
//! modules/AnalysisPanel.qml. What the book says and what it cannot say,
//! as the core works it out (`analysis.brief`), which is handed to a
//! language model as it is: the core does the arithmetic a model does
//! badly, so what leaves the window is ready for conclusions
//! (AnalysisPanel.qml:7-17). It shows two figures in tiles, what recurs
//! each month and how low a projected balance goes, the expense accounts
//! whose latest month moved against their usual one, and what the book
//! cannot tell; "Copy for a model" puts the core's answer, all of it, on
//! the clipboard, and "Save…" has the core write it to a file chosen in the
//! desktop's file chooser (`kit::choose`, :82-101), the brief as of today
//! over six months: the file is byte for byte what a model is handed.
//!
//! The brief is asked for when the panel shows and has none, and again
//! whenever the book is written to while it shows; once the book is
//! written to while it is hidden it is let go, so that it is asked afresh
//! next time and never shown stale (:31-41). Refresh asks again. While it
//! is asked the panel says "reading the book…", under its head, with the
//! brief it had still under that (:50-57).
//!
//! What differs from the QML, each a default told to Sophie (8/12/2026,
//! and for Save…, 11/12/2026), or for the reason given:
//! - Save… is md3e's outlined button, and says "choosing…" while its
//!   chooser shows; it is off while another chooser shows too (:138-142);
//! - the chooser suggests a dated name with ".json" on it, where the QML's
//!   suggested none and added ".json" to a name typed without it (:85):
//!   the portal's chooser adds nothing, and the file is written by the
//!   name she confirmed, never one she did not see;
//! - a file chosen that is the book itself, or one SQLite keeps beside it,
//!   is refused before anything is written, in `warnAmber` on the line a
//!   save is said on, "that is this book's own file — choose another"
//!   (`kit::choose::books_own`), as the core refuses it (Sophie's pick,
//!   11/12/2026);
//! - "written to PATH" is `okGreen` and a failed save `warnAmber`, each on
//!   a line of its own under the head, where the QML said either in `text`
//!   on its one line (:98, :345-352); the core's refusal of a save is said
//!   there alone, not in the header too (`AppState::quiet`); the path is
//!   from her home, "~/…", as the back up tab's are, where the QML's was
//!   whole (:98);
//! - the tiles are md3e's outlined cards, filled `surfaceRaised` as the
//!   QML's boxes were, and outlined `red` when a balance goes below zero
//!   (:151-229); Refresh is md3e's outlined button and "Copy for a model"
//!   its filled one (:128-137);
//! - every date shows as 7/12/2026, the window's own (:120, :207, :218,
//!   :220), the limits' too, where the QML showed the core's 2026-12-07;
//!   the clipboard has the core's, as it wrote them;
//! - a limit that is "fatal" or "high" is `warnAmber`, for a warning is
//!   amber in her scheme, and a "medium" one `textMuted`, where the QML's
//!   were `red` and `warnAmber` (:327-329);
//! - "the brief is on the clipboard" is a snackbar (`AppState::confirm`);
//!   "reading the book…" and a refusal are on the panel's line, under its
//!   head, the refusal in `warnAmber`, where the QML's note was the last
//!   line of the panel in `text` (:345-352): the body scrolls, and a line
//!   at its end would scroll away from the button that asked;
//! - an answer that does not read is said in `warnAmber`
//!   (`kit::messages::faults`), and "Copy for a model" still copies it;
//! - the brief is asked again when the date turns while it shows, and let
//!   go when it turns while it is hidden, as when the book is written to:
//!   everything the window shows is as of today (`today.rs`), where the
//!   QML's brief stayed as of the day it was asked until the book moved;
//! - one month is "1 complete month" and "(only 1 month)", where the QML
//!   wrote "months" whatever the number (:121-122, :297);
//! - the body scrolls when it is taller than the window (:102-353).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! AnalysisPanel.qml.

pub mod model;
#[cfg(test)]
mod tests;

use crate::core::Reply;
use crate::frame::panel_box_headed;
use crate::kit::buttons::{self, SAVING};
use crate::kit::choose::{self, Ask, Asker, JSON_FILES, pretty};
use crate::kit::messages::{READING, Said, Write, fault, faults, status_line};
use crate::model::reply::{self, Brief, Limit, Usual};
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use chrono::NaiveDate;
use model::*;
use serde_json::Value;

/// Between the head's parts (:109), between the tiles (:148), inside a
/// tile and between its lines (:160-161).
const HEAD_GAP: f32 = 8.0;
const TILES_GAP: f32 = 10.0;
const TILE_INSIDE: f32 = 8.0;
const TILE_GAP: f32 = 2.0;
/// Between what the body holds, as in every QML panel (:105).
const BODY_GAP: f32 = 8.0;
/// A change's row: its parts 8 apart (:248), the account 130 wide, cut
/// with "…" (:250-251), the usual month and the latest 80 (:258, :271),
/// the change 90 (:279), each set at its right; rows 2 apart (:241).
const CHANGE_GAP: f32 = 8.0;
const CHANGE_ROWS_GAP: f32 = 2.0;
const ACCOUNT_W: f32 = 130.0;
const AMOUNT_W: f32 = 80.0;
const CHANGE_W: f32 = 90.0;
/// A limit's row: its severity 54 wide, then its detail, which wraps, 6
/// after it (:323-334); rows 3 apart (:316).
const SEVERITY_W: f32 = 54.0;
const LIMIT_GAP: f32 = 6.0;
const LIMIT_ROWS_GAP: f32 = 3.0;

/// What the brief holds (`AppState::brief`). Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Briefing {
    /// The core's answer, as it came (`brief`, :22): what the panel shows
    /// is read from it, and "Copy for a model" copies it.
    pub answer: Signal<Option<Value>>,
    /// The brief is being asked for (`note` is "reading the book…", :51).
    pub reading: Signal<bool>,
    /// Why it was not given the last time it was asked, in the core's
    /// words (`note`, :53).
    pub refused: Signal<Option<String>>,
    /// The panel's box.
    pub panel: NodeRef,
    /// The brief is being written to a file (`saving`, :24).
    pub saving: Signal<bool>,
    /// What the last save came to (`note`, :98).
    pub saved: Signal<Option<Said>>,
    /// Bumped when the brief is asked for and when it is let go: an answer
    /// to what was asked before is not kept.
    asked: Signal<u64>,
}

impl Briefing {
    /// The brief as it first is: none, nothing asked. Make it in the
    /// window's root.
    pub fn new() -> Briefing {
        Briefing {
            answer: signal(None),
            reading: signal(false),
            refused: signal(None),
            panel: node_ref(),
            saving: signal(false),
            saved: signal(None),
            asked: signal(0),
        }
    }
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let b = state.brief;
    let read = memo(move || b.answer.with(|answer| answer.as_ref().map(reply::brief)));
    let shown = memo(move || {
        read.with(|read| match read {
            Some(Ok(brief)) => Some(brief.clone()),
            _ => None,
        })
    });
    follows_the_book(state);
    panel_box_headed(head(state, shown))
        .node_ref(b.panel)
        .flex_1()
        .min_h(0.0_f32)
        .child(faults(move || vec![read.with(fault)]))
        .child(status_line(move || said(b)))
        .child(status_line(move || b.saved.get()))
        .child(choose::unavailable_line(state, WITHOUT_A_CHOOSER))
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .pr(SCROLLBAR_ZONE)
                .flex()
                .flex_col()
                .child(dyn_view(move || {
                    let brief = shown.get();
                    untrack(|| match brief {
                        Some(brief) => body(&brief).into_view(),
                        None => fragment(Vec::<View>::new()),
                    })
                })),
        )
}

/// What the panel's line says: "reading the book…" while the brief is
/// asked for, in `text`, or why it was not given, in `warnAmber`.
fn said(b: Briefing) -> Option<Said> {
    if b.reading.get() {
        Some(Said::plain(READING))
    } else {
        b.refused.get().map(Said::error)
    }
}

/// The head (:107-143): BRIEF, the months it looks back over in faint
/// monospace, then Refresh, "Copy for a model", which is on while there
/// is an answer to copy, and "Save…", which is on while there is one and
/// none is being written.
fn head(state: AppState, shown: Memo<Option<Brief>>) -> Div {
    let b = state.brief;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(section_label(Panel::Brief.title()).flex_none())
        // In a box of its own, which takes no room while there is no
        // brief: a text cut at its end draws its "…" even when it is
        // empty.
        .child(
            div()
                .min_w(0.0_f32)
                .flex()
                .flex_row()
                .dyn_style(move |s| if shown.with(Option::is_some) { s } else { s.hidden() })
                .child(
                    mono_text(
                        move || {
                            shown.with(|brief| {
                                brief
                                    .as_ref()
                                    .map(|brief| window_line(&brief.window))
                                    .unwrap_or_default()
                            })
                        },
                        FONT_SIZE - 3.0,
                        TEXT_FAINT,
                    )
                    .min_w(0.0_f32)
                    .text_ellipsis(),
                ),
        )
        .child(div().flex_1())
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, REFRESH, || false).on_click(move |_| ask(state)),
            ),
        )
        .child(
            div().flex_none().child(
                buttons::filled(state.keys, COPY, move || b.answer.with(Option::is_none))
                    .on_click(move |_| copy(state)),
            ),
        )
        .child(choose::button(
            state,
            Asker::Brief,
            move || if b.saving.get() { SAVING } else { SAVE },
            || false,
            move || b.answer.with(Option::is_none) || b.saving.get(),
            move || save(state),
        ))
}

/// What the brief shows of `brief`: the two tiles, the changes against the
/// usual month, if any, and what the book cannot tell.
fn body(brief: &Brief) -> Div {
    let changed = changes(&brief.usual);
    let lowest = lowest(&brief.outlook.accounts);
    let (committed, committed_colour) = committed_line(&brief.committed);
    let (low, low_colour) = lowest_line(lowest);
    let (outlook, outlook_colour) = outlook_line(lowest, brief.outlook.horizon);
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(BODY_GAP)
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .gap(TILES_GAP)
                .child(tile(
                    COMMITTED,
                    (committed, committed_colour),
                    (series_line(brief.series), TEXT_FAINT),
                    false,
                ))
                .child(tile(
                    LOWEST,
                    (low, low_colour),
                    (outlook, outlook_colour),
                    brief.outlook.goes_negative,
                )),
        )
        .child(changes_list(&changed))
        .child(limits(&brief.limits))
}

/// A tile (:151-228): md3e's outlined card, filled `surfaceRaised`, with
/// its title faint, its figure in monospace and a line under it, outlined
/// `red` while `alarm` says a balance goes below zero.
fn tile(
    title: &str,
    (figure, figure_colour): (String, u32),
    (note, note_colour): (String, u32),
    alarm: bool,
) -> Div {
    raised_card()
        .flex_1()
        .min_w(0.0_f32)
        .p(TILE_INSIDE)
        .gap(TILE_GAP)
        .dyn_style(move |s| if alarm { s.border_color(color(RED)) } else { s })
        .child(ui_text(title.to_owned(), FONT_SIZE - 4.0, TEXT_FAINT).flex_none())
        .child(mono_text(figure, FONT_SIZE + 1.0, figure_colour).flex_none())
        .child(ui_text(note, FONT_SIZE - 4.0, note_colour).flex_none())
}

/// The expense accounts that moved against their usual month, under
/// their title, or nothing, taking no room (:231-304).
fn changes_list(changed: &[Usual]) -> Div {
    if changed.is_empty() {
        return div().flex_none();
    }
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(BODY_GAP)
        .child(ui_text(AGAINST_THE_USUAL, FONT_SIZE - 3.0, TEXT_MUTED).flex_none())
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(CHANGE_ROWS_GAP)
                .children(changed.iter().map(change_row)),
        )
}

/// A column of `width` with `text` at its right.
fn at_right(width: f32, text: Text) -> Div {
    div()
        .flex_none()
        .w(width)
        .flex()
        .flex_row()
        .justify_end()
        .child(text.flex_none())
}

/// One account: its name, its usual month → its latest, the change, its
/// percentage, and how few months the usual one is of, if few (:244-302).
fn change_row(account: &Usual) -> Div {
    let (moved, moved_colour) = change(account);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(CHANGE_GAP)
        .whitespace_nowrap()
        .child(
            div().flex_none().w(ACCOUNT_W).flex().flex_row().child(
                ui_text(account.account.clone(), FONT_SIZE - 2.0, TEXT)
                    .min_w(0.0_f32)
                    .text_ellipsis(),
            ),
        )
        .child(at_right(
            AMOUNT_W,
            mono_text(account.median_monthly_decimal.clone(), FONT_SIZE - 2.0, TEXT_FAINT),
        ))
        .child(ui_text("→", FONT_SIZE - 2.0, TEXT_FAINT).flex_none())
        .child(at_right(
            AMOUNT_W,
            mono_text(account.latest_month_decimal.clone(), FONT_SIZE - 2.0, TEXT),
        ))
        .child(at_right(CHANGE_W, mono_text(moved, FONT_SIZE - 2.0, moved_colour)))
        .child(mono_text(percent(account.deviation_pct), FONT_SIZE - 3.0, TEXT_FAINT).flex_none())
        .children(
            few_months(account.months_observed)
                .map(|few| ui_text(few, FONT_SIZE - 4.0, WARN_AMBER).flex_none()),
        )
}

/// What the book cannot tell, under its title: each limit's severity, in
/// its colour, and its detail, which wraps (:306-343).
fn limits(limits: &[Limit]) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(BODY_GAP)
        .child(ui_text(CANNOT_TELL, FONT_SIZE - 3.0, TEXT_MUTED).flex_none())
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(LIMIT_ROWS_GAP)
                .children(limits.iter().map(|limit| {
                    div()
                        .flex_none()
                        .flex()
                        .flex_row()
                        .items_start()
                        .gap(LIMIT_GAP)
                        .child(
                            mono_text(
                                limit.severity.clone(),
                                FONT_SIZE - 4.0,
                                severity_colour(&limit.severity),
                            )
                            .flex_none()
                            .w(SEVERITY_W),
                        )
                        .child(
                            ui_text(detail(&limit.detail), FONT_SIZE - 3.0, TEXT_MUTED)
                                .flex_1()
                                .min_w(0.0_f32),
                        )
                })),
        )
}

/// The brief is asked for when the panel shows and has none, and while it
/// shows whenever the book is written to or the date turns; when either
/// happens while it is hidden it is let go (:31-41). One being asked for
/// already is not asked for again as the panel shows.
fn follows_the_book(state: AppState) {
    let b = state.brief;
    effect_with(move |before: Option<(bool, u64, NaiveDate)>| {
        let now = (
            state.panel.get() == Panel::Brief,
            state.core.revision.get(),
            state.today.get(),
        );
        let moved = before.is_some_and(|(_, revision, today)| (revision, today) != (now.1, now.2));
        untrack(|| {
            if now.0 {
                if moved || (b.answer.with(Option::is_none) && !b.reading.get()) {
                    ask(state);
                }
            } else if moved {
                let_go(b);
            }
        });
        now
    });
}

/// Asks the core for the brief, as of today (`load`, :50-57): "reading the
/// book…" until it answers, with what it had kept meanwhile. Its answer is
/// kept unless the brief was asked for again or let go since; a refusal
/// is said, and what was kept stays, as in the QML.
pub fn ask(state: AppState) {
    let b = state.brief;
    let ticket = b.asked.get_untracked() + 1;
    batch(|| {
        b.asked.set(ticket);
        b.reading.set(true);
        b.refused.set(None);
    });
    let today = state.today.get_untracked();
    state.request(reply::BRIEF, params(today), move |reply| {
        if b.asked.get_untracked() != ticket {
            return;
        }
        batch(|| {
            b.reading.set(false);
            match reply {
                Ok(answer) => b.answer.set(Some(answer)),
                Err(failed) => b.refused.set(Some(failed.to_string())),
            }
        });
    });
}

/// The brief is let go, and what was asked for with it: the book moved
/// while the panel was hidden (:40).
fn let_go(b: Briefing) {
    batch(|| {
        b.asked.update(|asked| *asked += 1);
        b.answer.set(None);
        b.reading.set(false);
        b.refused.set(None);
    });
}

/// "Copy for a model": the core's answer, all of it, on the clipboard,
/// and a snackbar that says so (:129-137).
fn copy(state: AppState) {
    let Some(answer) = state.brief.answer.get_untracked() else {
        return;
    };
    set_clipboard(ClipboardKind::Clipboard, for_a_model(&answer));
    state.confirm(COPIED);
}

/// "Save…" (:82-101): the chooser for a file to save the brief to, and,
/// once one is chosen, the core asked to write it there.
fn save(state: AppState) {
    let today = state.today.get_untracked();
    let ask = Ask::save(SAVE_TITLE)
        .filter(JSON_FILES.0, JSON_FILES.1)
        .name(save_name(today));
    state
        .chooser
        .ask(Asker::Brief, ask, move |path| save_to(state, path));
}

/// The brief as of today written by the core to `path`, unless a save is
/// in flight already (:89-99), or `path` is one of the book's own files,
/// which is said, and nothing is sent.
pub(crate) fn save_to(state: AppState, path: String) {
    let b = state.brief;
    if b.saving.get_untracked() {
        return;
    }
    if choose::books_own(state, &path) {
        b.saved.set(Some(Said::error(choose::BOOKS_OWN)));
        return;
    }
    batch(|| {
        b.saving.set(true);
        b.saved.set(None);
    });
    let today = state.today.get_untracked();
    state.quiet(reply::BRIEF, save_params(today, &path), move |answer| {
        saved(state, answer)
    });
}

/// What the core said of the save: where it wrote the brief, or why it did
/// not (:98), or that it stopped before it said (:43-46).
pub(crate) fn saved(state: AppState, answer: Reply) {
    let b = state.brief;
    let said = match answer {
        Ok(answer) => match reply::written(reply::BRIEF, &answer) {
            Ok(written) => {
                let home = state.places.with_untracked(|places| places.home.clone());
                Said::done(written_to(&pretty(&home, &written)))
            }
            Err(unread) => Said::error(unread.to_string()),
        },
        Err(failed) => Said::error(Write::Brief.failed(&failed)),
    };
    batch(|| {
        b.saving.set(false);
        b.saved.set(Some(said));
    });
}
