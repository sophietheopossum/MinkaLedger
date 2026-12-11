//! Backing the book up, BACK UP THIS BOOK (`Panel::Export`, the "back up"
//! tab): the port of modules/ExportPanel.qml. Of its three exports only one
//! is a backup, and the panel is laid out around that (:9-14): the
//! snapshot, `export.snapshot`, is SQLite's VACUUM INTO, a real book that
//! opens as this one; the JSON archive and the CSV under READABLE COPIES
//! can be read and handed over, and a book cannot be made again from
//! either.
//!
//! How to put a snapshot back is a procedure with an order to it, said
//! whole on the panel, for the obvious way corrupts the book while every
//! sign says it worked (:16-26, `model::RESTORE`).
//!
//! The snapshot never overwrites a file (:28-39): its name is dated and
//! counted, `minka-ledger-2026-12-11.db`, then `-2`, and so on, the
//! counter moving on after each backup (`model::Naming`), and the core's
//! refusal is the test of whether a file is there, for it checks just
//! before it writes. On its own name the panel takes the next and tries
//! again, up to the 99th; a name she chose is never renamed, and the
//! refusal is said with the next name offered as one button, "Write NAME
//! instead". The readable copies replace a file of the same name.
//!
//! Every chooser writes (:41-45): "Back up as…", "Write JSON to…" and
//! "Write CSV to…" open the desktop's file chooser on the name that would
//! be written anyway (`kit::choose`), and accepting it writes there. A
//! chosen backup's folder, name and extension are kept for the next
//! backup; a readable copy's folder alone, for their names are dated and
//! made again (:189-196). The window only hands the core the path.
//!
//! Each time the panel shows, the name is today's again if the day has
//! turned (:103-117), and what the panel said is cleared, as the QML's was
//! when it opened.
//!
//! What differs from the QML, each a default told to Sophie (11/12/2026),
//! or for the reason given:
//! - there is no Close: the tabs navigate (:393-398);
//! - each kind of write is off only while its own request is unanswered,
//!   where the QML had one `busy` for the three (:94-95): a CSV can be
//!   written while a snapshot of a large book is still being taken; and
//!   every write here is off while a file chooser of this tab's shows, so
//!   that what it comes to always finds its write free to go, and goes on
//!   while another tab's shows (11/12/2026);
//! - a file chosen that is the book itself, or one SQLite keeps beside it,
//!   is refused before anything is written, in `warnAmber` where what the
//!   write came to is said, "that is this book's own file — choose
//!   another" (`kit::choose::books_own`), as the core refuses it, where
//!   the QML had the book written over;
//! - what the panel said while it was hidden is not cleared as it shows:
//!   only what was there when it was left is. A chooser can be answered
//!   while another tab shows, and its write is said on this one;
//! - the name rolls over to the new day when the date turns while the
//!   panel shows, and no snapshot is in flight, where the QML waited until
//!   it was opened again (`today.rs`: the window is as of today);
//! - from and to are the kit's date fields, typed d/M/yyyy or ISO and sent
//!   as ISO, where the QML's took the core's form alone (:512-525); a
//!   readable copy's buttons are off while either holds what is not a date,
//!   and a copy chosen in the chooser by then says that nothing was written
//!   (`model::NOT_DATES`), where the QML sent the core what was typed;
//! - "redact text" and "include forecast (JSON)" are md3e's tonal toggles,
//!   `red` with `ground` on them while on, where the QML's were its buttons
//!   made primary (:526-540); the four write buttons are md3e's outlined
//!   ones, and "Back up now" its filled one, outlined while "Write NAME
//!   instead" shows, which is filled then, so that one button is filled;
//! - what went wrong is in `warnAmber`, where the QML's was `red`
//!   (:473-481, :579-587), as an error is amber in every app;
//! - a refusal of the core is said on the panel alone, not in the header
//!   too: the panel asks as `AppState::quiet` does, for its writes are to
//!   files and not to the book, which no other panel need hear of;
//! - the body scrolls when it is taller than the room under the tabs;
//! - with no folder for documents (`XDG_DOCUMENTS_DIR`, else ~/Documents)
//!   the panel writes into her home (`kit::choose::places_of`), where the
//!   QML would have offered a folder that is not there;
//! - a backup chosen in "/" is written there, where the QML wrote it into
//!   the folder it had (`Naming::adopt`, :180);
//! - a backup in flight as the date turns keeps its name, and the next is
//!   today's once it is answered.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! ExportPanel.qml.

pub mod model;
#[cfg(test)]
mod tests;

use crate::core::{Reply, State};
use crate::frame::{panel_box_headed, path_line};
use crate::kit::buttons;
use crate::kit::choose::{self, ALL_FILES, Ask, Asker, folder_of, pretty};
use crate::kit::date::{DATE_W, date_field, for_core};
use crate::kit::messages::{NO_CORE_TO_BACK_UP, Said, Write, status_line};
use crate::kit::rows::{beside, row, shown_while};
use crate::model::reply;
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Panel};
use crate::theme::*;
use crate::today::AsOf;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, divider};
use chrono::NaiveDate;
use model::*;

/// Between what the body holds (:380), and between a row's buttons
/// (:443, :545).
const BODY_GAP: f32 = 8.0;
const ROW_GAP: f32 = 8.0;

/// What the panel holds (`AppState::backup`). Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Backup {
    /// Where the backup goes and what it is called (:66, :74-81).
    pub naming: Signal<Naming>,
    /// Where the readable copies go (`sideFolder`, :67-71).
    pub side_folder: Signal<String>,
    /// Each kind's request is unanswered.
    pub backing_up: Signal<bool>,
    pub writing_json: Signal<bool>,
    pub writing_csv: Signal<bool>,
    /// What the last backup came to (`result`, `failed`, :86-87).
    pub result: Signal<Option<Said>>,
    /// The last backup was refused for its file is there, so the next name
    /// is offered (`collided`, :88-90).
    pub collided: Signal<bool>,
    /// What the last readable copy came to (`sideResult`, `sideFailed`,
    /// :92-93).
    pub side: Signal<Option<Said>>,
    /// The two toggles (`redact`, `withForecast`, :97-98).
    pub redact: Signal<bool>,
    pub forecast: Signal<bool>,
    /// What is typed in from and to (:512-525).
    pub from: Signal<String>,
    pub to: Signal<String>,
    /// What the panel says was there when it was last left: it is cleared
    /// as the panel shows again.
    seen: Signal<bool>,
}

impl Backup {
    /// As the window opens: no folder until the panel first shows. Make it
    /// in the window's root.
    pub fn new() -> Backup {
        Backup {
            naming: signal(Naming::default()),
            side_folder: signal(String::new()),
            backing_up: signal(false),
            writing_json: signal(false),
            writing_csv: signal(false),
            result: signal(None),
            collided: signal(false),
            side: signal(None),
            redact: signal(false),
            forecast: signal(false),
            from: signal(String::new()),
            to: signal(String::new()),
            seen: signal(false),
        }
    }

    /// Whether `copy`'s request is unanswered.
    pub fn writing(self, copy: Readable) -> Signal<bool> {
        match copy {
            Readable::Json => self.writing_json,
            Readable::Csv => self.writing_csv,
        }
    }

    /// From and to as the core takes them, each none when it is empty;
    /// none at all while either holds what is not a date. Tracked.
    fn dates(self) -> Option<(Option<String>, Option<String>)> {
        let day = |text: Signal<String>| {
            text.with(|text| {
                let text = text.trim();
                if text.is_empty() {
                    Some(None)
                } else {
                    for_core(text).map(Some)
                }
            })
        };
        Some((day(self.from)?, day(self.to)?))
    }
}

/// Her home, from which a path is shown. Tracked.
fn home(state: AppState) -> String {
    state.places.with(|places| places.home.clone())
}

/// Where the backup goes, as she would call it. Tracked.
fn shown_target(state: AppState) -> String {
    let home = home(state);
    state.backup.naming.with(|naming| pretty(&home, &naming.target()))
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let b = state.backup;
    follows_the_day(state);
    panel_box_headed(section_label(Panel::Export.title()).flex_none())
        .flex_1()
        .min_h(0.0_f32)
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .overflow_y_scroll()
                .pr(SCROLLBAR_ZONE)
                .flex()
                .flex_col()
                .gap(BODY_GAP)
                // At the top, for it governs both halves (:401-411).
                .child(status_line(move || {
                    (state.core.state.get() != State::Up).then(|| Said::error(NO_CORE_TO_BACK_UP))
                }))
                .child(choose::unavailable_line(state, WITHOUT_A_CHOOSER))
                .child(words(DESCRIPTION, TEXT))
                .child(words(RESTORE, TEXT_MUTED))
                .child(backup_row(state))
                .child(status_line(move || b.result.get()))
                .child(instead(state))
                // The line between the backup and the readable copies
                // (:493-497).
                .child(divider())
                .child(words(READABLE, TEXT_MUTED))
                .child(options(state))
                .child(copies(state))
                .child(div().flex_none().flex().flex_row().child(path_line(
                    move || {
                        let home = home(state);
                        b.side_folder.with(|folder| into(&pretty(&home, folder)))
                    },
                    TEXT_FAINT,
                )))
                .child(status_line(move || b.side.get())),
        )
}

/// Words that wrap, at `fontSize - 2` (:413-438, :499-507).
fn words(text: &'static str, hex: u32) -> Div {
    div().flex_none().child(ui_text(text, FONT_SIZE - 2.0, hex))
}

/// Whether the core runs. Tracked.
fn up(state: AppState) -> bool {
    state.core.state.get() == State::Up
}

/// "Back up now", "Back up as…" and where the backup goes (:440-471).
/// Both are off while a backup is in flight, while the core does not run
/// and while this tab's chooser shows ("Back up as…" while any shows);
/// "Back up now" while there is no folder too. "Back up now" is filled,
/// and outlined while "Write NAME instead" shows.
fn backup_row(state: AppState) -> Div {
    let b = state.backup;
    let off = move || b.backing_up.get() || !up(state) || state.chooser.holds(Panel::Export);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .child(buttons::filled_while(
            state.keys,
            move || !b.collided.get(),
            move || back_up_label(b.backing_up.get()),
            move || off() || b.naming.with(|naming| naming.target().is_empty()),
            move || back_up(state),
        ))
        .child(choose::button(
            state,
            Asker::Backup,
            || BACK_UP_AS,
            || false,
            off,
            move || back_up_as(state),
        ))
        // In faint monospace, cut in the middle as the QML's was
        // (:462-469, :570-577).
        .child(path_line(move || shown_target(state), TEXT_FAINT))
}

/// "Write NAME instead", once the core refused the backup's file for it is
/// there, which writes the next name (:483-491).
fn instead(state: AppState) -> Div {
    let b = state.backup;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .dyn_style(shown_while(move || b.collided.get()))
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || model::instead(&b.naming.with(Naming::name)),
                    move || {
                        b.backing_up.get() || !up(state) || state.chooser.holds(Panel::Export)
                    },
                )
                .on_click(move |_| back_up(state)),
            ),
        )
}

/// From, to and the two toggles (:509-541).
fn options(state: AppState) -> Div {
    let b = state.backup;
    row()
        .child(date_field(b.from, state.today, || TextFieldStyle::new().label(FROM)).w(DATE_W))
        .child(date_field(b.to, state.today, || TextFieldStyle::new().label(TO)).w(DATE_W))
        .child(beside(buttons::toggle(state.keys, REDACT, b.redact, || false)))
        .child(beside(buttons::toggle(state.keys, FORECAST, b.forecast, || false)))
}

/// The four ways to write a readable copy (:543-566). Each is off while a
/// copy of its kind is in flight, while the core does not run, while from
/// or to holds what is not a date and while this tab's chooser shows (the
/// two that choose while any shows); the two that write into the folder
/// while there is none.
fn copies(state: AppState) -> Div {
    let b = state.backup;
    let off = move |copy: Readable| {
        move || {
            b.writing(copy).get()
                || !up(state)
                || b.dates().is_none()
                || state.chooser.holds(Panel::Export)
        }
    };
    let into_the_folder = move |copy: Readable, label: &'static str| {
        let off = off(copy);
        div().flex_none().child(
            buttons::outlined(
                state.keys,
                move || if b.writing(copy).get() { WRITING } else { label },
                move || off() || b.side_folder.with(String::is_empty),
            )
            .on_click(move |_| write_copy(state, copy, None)),
        )
    };
    let chosen = move |copy: Readable, asker: Asker, label: &'static str| {
        choose::button(state, asker, move || label, || false, off(copy), move || {
            copy_as(state, copy, asker)
        })
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(ROW_GAP)
        .child(into_the_folder(Readable::Json, WRITE_JSON))
        .child(into_the_folder(Readable::Csv, WRITE_CSV))
        .child(chosen(Readable::Json, Asker::Json, JSON_TO))
        .child(chosen(Readable::Csv, Asker::Csv, CSV_TO))
}

/// Each time the panel shows it is made ready as the QML's `reset` made it
/// (:103-127), and while it shows its name rolls over as the date turns;
/// what it said when it was left is cleared as it shows again.
fn follows_the_day(state: AppState) {
    let b = state.backup;
    effect_with(move |before: Option<(bool, NaiveDate)>| {
        let now = (state.panel.get() == Panel::Export, state.today.get());
        untrack(|| match (before, now) {
            (Some((true, _)), (false, _)) => b.seen.set(true),
            (before, (true, today)) if before.is_none_or(|(shown, _)| !shown) => {
                shows(state, today)
            }
            (Some((true, was)), (true, today)) if was != today => roll(b, today),
            _ => {}
        });
        now
    });
}

/// The panel shows (`reset`, :103-127): each folder is the one for
/// documents if it has none yet, the name is today's if the day turned,
/// and what was said when it was left is cleared. A backup in flight keeps
/// its name.
pub(crate) fn shows(state: AppState, today: NaiveDate) {
    let b = state.backup;
    let documents = state.places.with_untracked(|places| places.documents.clone());
    batch(|| {
        b.naming.update(|naming| {
            if naming.folder.is_empty() {
                naming.folder = documents.clone();
            }
        });
        b.side_folder.update(|folder| {
            if folder.is_empty() {
                *folder = documents;
            }
        });
        roll(b, today);
        if b.seen.get_untracked() {
            b.seen.set(false);
            b.result.set(None);
            b.collided.set(false);
            b.side.set(None);
        }
    });
}

/// The backup's name is today's, unless one is in flight; the next name
/// offered goes with yesterday's.
fn roll(b: Backup, today: NaiveDate) {
    if b.backing_up.get_untracked() {
        return;
    }
    let before = b.naming.get_untracked();
    let mut naming = before.clone();
    naming.roll_to(today);
    if naming != before {
        batch(|| {
            b.naming.set(naming);
            b.collided.set(false);
        });
    }
}

/// "Back up now" (`snapshot`, :200-218): the backup is written to its
/// name, unless one is in flight already.
pub(crate) fn back_up(state: AppState) {
    let b = state.backup;
    if b.backing_up.get_untracked() || b.naming.with_untracked(|n| n.target().is_empty()) {
        return;
    }
    batch(|| {
        b.backing_up.set(true);
        b.result.set(None);
        b.collided.set(false);
    });
    step(state);
}

/// One try at the backup's name as it is now (`_snapshotStep`, :220-260).
fn step(state: AppState) {
    let target = state.backup.naming.with_untracked(Naming::target);
    let sent = target.clone();
    state.quiet(reply::SNAPSHOT, snapshot_params(&sent), move |reply| {
        backed_up(state, target, reply)
    });
}

/// What the core said of the backup sent to `target` (:222-259): written,
/// and the next backup does not open on that name; its file is there, and
/// on its own name the next is tried, on a name she chose or the 99th the
/// refusal is said and the next name offered; or why it was not written.
/// The name is then today's, if the date turned while it was in flight.
pub(crate) fn backed_up(state: AppState, target: String, reply: Reply) {
    let b = state.backup;
    let home = untrack(|| home(state));
    let refused_as_there = match &reply {
        Err(crate::core::Failed::Refused { code, message }) => already_exists(code, message),
        _ => false,
    };
    if refused_as_there {
        let mut naming = b.naming.get_untracked();
        let next = naming.taken();
        b.naming.set(naming);
        if next == Taken::TryNext {
            step(state);
            return;
        }
    }
    batch(|| {
        b.backing_up.set(false);
        b.seen.set(false);
        b.collided.set(refused_as_there);
        let said = match reply {
            _ if refused_as_there => Said::error(already_there(&pretty(&home, &target))),
            Ok(answer) => {
                b.naming.update(Naming::written);
                match reply::written(reply::SNAPSHOT, &answer) {
                    Ok(written) => Said::done(model::backed_up(&pretty(&home, &written))),
                    Err(unread) => Said::error(unread.to_string()),
                }
            }
            Err(failed) => Said::error(Write::Backup.failed(&failed)),
        };
        b.result.set(Some(said));
    });
    roll(b, state.today.get_untracked());
}

/// "Back up as…" (`openChooser("snapshot")`, :312-320, :362-372): the
/// chooser opens on the backup's folder and name, and the file chosen is
/// adopted and written at once, unless it is one of the book's own, which
/// is said, and nothing is adopted or sent.
fn back_up_as(state: AppState) {
    let b = state.backup;
    let naming = b.naming.get_untracked();
    let ask = Ask::save(BACKUP_TITLE)
        .filter(BACKUP_FILTER.0, BACKUP_FILTER.1)
        .filter(ALL_FILES.0, ALL_FILES.1)
        .name(naming.name())
        .folder(naming.folder);
    state.chooser.ask(Asker::Backup, ask, move |path| {
        // A name with no dot is written with ".db" added: the name written
        // is checked as well as the one chosen.
        let mut adopted = b.naming.get_untracked();
        adopted.adopt(&path);
        if choose::books_own(state, &path) || choose::books_own(state, &adopted.target()) {
            batch(|| {
                b.seen.set(false);
                b.collided.set(false);
                b.result.set(Some(Said::error(choose::BOOKS_OWN)));
            });
            return;
        }
        b.naming.set(adopted);
        back_up(state);
    });
}

/// "Write JSON to…" and "Write CSV to…" (:312-320, :362-372): the chooser
/// opens on the copies' folder and today's name, and the file chosen is
/// written at once, its folder kept for the next, unless it is one of the
/// book's own, which is said, and nothing is kept or sent.
fn copy_as(state: AppState, copy: Readable, asker: Asker) {
    let b = state.backup;
    let today = state.today.get_untracked();
    let (name, globs) = copy.filter();
    let ask = Ask::save(copy.title())
        .filter(name, globs)
        .filter(ALL_FILES.0, ALL_FILES.1)
        .name(copy.name(today))
        .folder(b.side_folder.get_untracked());
    state.chooser.ask(asker, ask, move |path| {
        if choose::books_own(state, &path) {
            batch(|| {
                b.seen.set(false);
                b.side.set(Some(Said::error(choose::BOOKS_OWN)));
            });
            return;
        }
        if let Some(folder) = folder_of(&path) {
            b.side_folder.set(folder);
        }
        write_copy(state, copy, Some(path));
    });
}

/// A readable copy written (`writeSide`, :278-308): to `path`, or by
/// today's name into the copies' folder, with from, to and the toggles as
/// they are, unless one of its kind is in flight or a date does not read,
/// which a path chosen in the chooser says (:360-361): its buttons are off
/// then, and the dates could be changed while the chooser showed.
pub(crate) fn write_copy(state: AppState, copy: Readable, path: Option<String>) {
    let b = state.backup;
    let busy = b.writing(copy);
    if busy.get_untracked() {
        return;
    }
    let Some(dates) = untrack(|| b.dates()) else {
        if path.is_some() {
            b.side.set(Some(Said::error(NOT_DATES)));
        }
        return;
    };
    let today = state.today.get_untracked();
    let path = path.unwrap_or_else(|| {
        format!("{}/{}", b.side_folder.get_untracked(), copy.name(today))
    });
    let forecast = b.forecast.get_untracked().then(|| AsOf::of(today).horizon);
    let params = copy_params(copy, &path, dates, b.redact.get_untracked(), forecast);
    batch(|| {
        busy.set(true);
        b.side.set(None);
    });
    state.quiet(copy.method(), params, move |reply| copied(state, copy, reply));
}

/// What the core said of a readable copy (:293-307): where it went and how
/// many lines or rows are in it, or why it was not written.
pub(crate) fn copied(state: AppState, copy: Readable, reply: Reply) {
    let b = state.backup;
    let home = untrack(|| home(state));
    let said = match reply {
        Ok(answer) => match reply::copied(copy.method(), copy.count(), &answer) {
            Ok((written, count)) => Said::done(wrote(copy, &pretty(&home, &written), count)),
            Err(unread) => Said::error(unread.to_string()),
        },
        Err(failed) => Said::error(Write::Export.failed(&failed)),
    };
    batch(|| {
        b.writing(copy).set(false);
        b.seen.set(false);
        b.side.set(Some(said));
    });
}
