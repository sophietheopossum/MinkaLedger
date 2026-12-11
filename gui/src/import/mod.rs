//! Importing a bank's statement, IMPORT A STATEMENT (`Panel::Import`, the
//! "import" tab): the port of modules/ImportPanel.qml. A file is chosen in
//! the desktop's chooser or dropped on the tab; the core reads its headers
//! (`import.peek`), and a profile of the book whose columns are among them
//! is taken to read it (:52-74), or, when more than one's are, picked
//! from them. With none, the columns are said by hand,
//! and saved as a profile named after the file (:76-91, :188-254). "Read
//! the file" stages it and has the import rules file its rows (:93-114):
//! nothing is written to the ledger until Commit, and Revert takes back
//! exactly what a commit made (:6-11). What it makes of the core's answers
//! and what it says are `model`'s.
//!
//! The review lists every row of the file (:279-386): its mark, ✓ ticked,
//! · not, = in the book already, ! unreadable; its date; its description,
//! or why it could not be read; the account its other side goes to, or
//! "unclassified"; and its amount, at the scale of the profile's currency,
//! which the core read it at and which a line over the list names: the
//! core's rows carry no currency (`importer::rows`). A click on a row that
//! can be ticked ticks it or unticks it (`import.set_row`, :356-382).
//!
//! One write is in flight at a time (Sophie's rule): a profile saved, the
//! file read, Commit and Revert are `busy` (:37-40), and while one is the
//! others are off. Ticks are sent one at a time, each once the last is
//! answered, where the QML sent each at once (:362-382): a row clicked
//! while one is on its way joins a queue, in the order they were clicked,
//! once at most, and shows the tick it will have at once, with "…" after
//! it. A row's tick the core confirms is put in the row as it is
//! answered, and the rows are asked again once the queue is empty.
//! Commit, Revert, "Start again" and the chooser wait for the queue too.
//!
//! The core does what it is sent in order, so a write sent while another
//! panel's is in flight is done after it (`core::Status::writing_besides`,
//! Sophie's answer, 10/12/2026). While one is, every write here is off, a
//! row ticks nothing, a tick queued waits, and the note says that it waits
//! for the book, in the panel's faint words. A batch's rows are made by
//! this tab alone and their ids are the book's for good, so no other
//! panel's write moves them; the rows are asked again as the tab shows,
//! and whenever the book is written to while it does, once nothing of the
//! tab's own is in flight.
//!
//! What differs from the QML, each a default told to Sophie (11/12/2026),
//! or for the reason given:
//! - a file dropped on the tab is read as a chosen one is, which a faint
//!   line under "Choose file…" offers, "or drop a CSV here" (Sophie's
//!   pick, 11/12/2026); more than one dropped at once is said, "one file at
//!   a time", in `warnAmber` on a line of its own, and nothing is read; a
//!   drop the tab does not take, while a write of its own is in flight, a
//!   tick is queued or its own chooser shows, says so on that line, in
//!   `textFaint`, with what held it;
//! - when two or more profiles fit a file, none is taken by itself, where
//!   the QML took the first by name (:62-71): two accounts at one bank write
//!   the same columns, and the importer asks which (migrations/
//!   0001_init.sql:370-371; Sophie's pick, 11/12/2026). They are md3e's
//!   filter chips, each its name and the account it reads into, and "Read
//!   the file" is off until one is picked; another file lets the pick go.
//!   A profile taken by itself is named with its account in the note, and
//!   the line over the review names it too;
//! - the mapping is set afresh for each file, and the account the rows
//!   belong to with it, where the QML kept the last file's columns and
//!   account chosen (:36, :44, :52-74);
//! - the columns are md3e's filter chips, one for each header, `red` with
//!   `ground` on the one chosen, where the QML's were its buttons made
//!   primary (:218-234); under a field a column is chosen for are the
//!   values its first rows have there, which `import.peek` gives and the
//!   QML never showed;
//! - "Save profile" takes the next free name, "NAME (2)", "NAME (3)" and
//!   on, where a profile has the file's name already, where the QML was
//!   refused by the core; a name the core refuses as taken all the same
//!   is tried again with the next, up to the 99th. ".csv" is taken off the
//!   end of the name alone, in any case, where the QML took out the first
//!   ".csv" anywhere in it (:251);
//! - a peek starts afresh: what the last file showed goes as the new one
//!   is asked for, and an answer for a file chosen before the last is
//!   dropped, where the QML kept the last file's headers and profile when
//!   the new one could not be read (:56-57);
//! - "Start again" also lets the profile go, where the QML kept it, and
//!   offered "Read the file" with no file (:258, :393-398); it is off while
//!   a write is in flight, where the QML's was on, and a late answer to the
//!   read could open the review again;
//! - the review fills the room under the note, where the QML's was 210
//!   high (:282), and its rows are 34 high and dense, as the payments
//!   register's are, where the QML's were 22 (:297): the description over
//!   the account its other side goes to;
//! - a row's date is d/M/yyyy; "!" and what went wrong are `warnAmber`,
//!   where the QML's were `red` (:314, :332), as an error is amber in every
//!   app;
//! - each count is said in its one form or its many ("1 row in the
//!   file", "1 transaction created"), where the QML always said the many;
//!   Commit says the rows it found in the book as it wrote and left out
//!   (`duplicates`), and the read says how many rows the import rules
//!   filed (`matched`), when there are any; the QML said neither;
//! - Revert is the kit's button pressed twice, in the error colours; it
//!   takes back what a commit made, which no other button here does;
//! - Commit is off once the batch in hand is committed, until Revert takes
//!   it back, where the QML's stayed on and the core refused it again
//!   (:391); a refusal of the core that says it is committed turns it off
//!   too;
//! - the path shows as her home's, cut in the middle when it is long: the
//!   folder gives way and the file's name stays whole, where the QML showed
//!   the name alone (:178-184);
//! - the chooser opens in the folder of the last file chosen or dropped,
//!   as the QML's `FileDialog`, which stayed, opened where it was left.
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! ImportPanel.qml.

pub mod model;
#[cfg(test)]
mod tests;

use crate::core::Failed;
use crate::frame::{panel_box_headed, path_line};
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons::{self, SAVING};
use crate::kit::chips::{chip_row, choice};
use crate::kit::choose::{self, ALL_FILES, Ask, Asker, base_name, folder_of, pretty};
use crate::kit::messages::{Said, WAITING, Write, faults, status_line};
use crate::kit::pickers::{account_picker, offered};
use crate::kit::register::{
    LIST_INSIDE, ROW_H, ROW_RADIUS, ROW_SIDE, amount_cell, boxed, date_cell,
};
use crate::kit::rows::{FLOATED_LABEL, shown_while};
use crate::model::reply::{self, ImportProfile, ImportRow, Peeked, Unreadable};
use crate::model::reply::accounts as read_accounts;
use crate::overview::{SCROLLBAR_ZONE, list as rows_list};
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::TextFieldStyle;
use model::*;
use serde_json::{Value, json};
use std::path::PathBuf;

/// Between the head's parts (:168), between the parts of the panel's
/// body (:165), and between a row's buttons (:389).
const HEAD_GAP: f32 = 8.0;
const BODY_GAP: f32 = 8.0;
const ROW_GAP: f32 = 8.0;
/// How high the kit's buttons are, which the head's title and path are
/// set in the middle of, over "or drop a CSV here", 2 under "Choose
/// file…".
const BUTTON_H: f32 = 28.0;
const UNDER_GAP: f32 = 2.0;
/// Between the mapping's lines and between a field's caption and its
/// columns (:191, :209); the captions are 80 wide (:211).
const MAP_GAP: f32 = 6.0;
const CAPTION_W: f32 = 80.0;
/// How high a chip is (md3e's), which a caption is set in the middle of.
const CHIP_H: f32 = 32.0;
/// The account picker is 220 wide (:241).
const PICKER_W: f32 = 220.0;
/// The review is the kit's register's list (`kit::register`): its box
/// (:283-290), and its rows 34 high, as the payments register's are, with
/// their date's and amount's columns. A row's parts are 8 apart (:307),
/// and its mark's column is wide enough for a tick on its way, "✓…"
/// (:309).
const MARK_W: f32 = 24.0;

/// The inputs the panel gives the keys to, or a test finds.
#[derive(Clone, Copy)]
pub struct Inputs {
    pub into: NodeRef,
}

/// What the panel holds (`AppState::import`), which lasts while another
/// panel shows, as the QML's did while it was hidden. Signals, so it is
/// `Copy`.
#[derive(Clone, Copy)]
pub struct Import {
    /// The file chosen or dropped (`path`, :27).
    pub path: Signal<String>,
    /// What the core read of it (`headers`, `sample`, `totalLines`,
    /// :28-30); none until it has answered.
    pub peeked: Signal<Option<Peeked>>,
    /// The book's profiles, in its order (`profiles`, :31).
    pub profiles: Signal<Vec<ImportProfile>>,
    /// The profile the file is read with (`profileId`, :32).
    pub profile: Signal<Option<i64>>,
    /// The profiles that fit the file, by their ids in the book's order;
    /// when two or more do, none is `profile` until one is picked.
    pub fits: Signal<Vec<i64>>,
    /// The batch the file was read into (`batchId`, :33), and its rows
    /// (`rows`, :34).
    pub batch: Signal<Option<i64>>,
    pub rows: Signal<Vec<ImportRow>>,
    /// What the panel said last (`note`, :35).
    pub note: Signal<Option<Said>>,
    /// The account the rows belong to (`intoAccount`, :36).
    pub into: Signal<Option<i64>>,
    /// A profile saved, the file read, Commit or Revert is in flight
    /// (`busy`, :37-40), and which, in the words a drop it holds says.
    pub busy: Signal<bool>,
    doing: Signal<&'static str>,
    /// The batch in hand is committed: Commit is off until Revert takes
    /// it back.
    pub committed: Signal<bool>,
    /// The ticks clicked and not yet answered, in the order they were
    /// clicked, each the tick it is to be (`pendingRows`, :41); the first
    /// is on its way while `sending` says so.
    pub queue: Signal<Vec<(i64, bool)>>,
    pub sending: Signal<bool>,
    /// The mapping being built (`map`, :44).
    pub map: Signal<Mapping>,
    /// Revert is pressed once.
    pub armed: Signal<bool>,
    /// Why the last answer that did not read did not.
    pub fault: Signal<Option<Unreadable>>,
    /// What the last drop came to when nothing was read: why, in
    /// `warnAmber`, or what held it, in `textFaint`.
    pub dropped: Signal<Option<Said>>,
    /// The folder of the last file chosen or dropped, where the chooser
    /// opens.
    pub folder: Signal<String>,
    pub inputs: Inputs,
    /// The peek asked last: an answer to an earlier one is dropped.
    peeks: Signal<u64>,
    /// The book's revision and the batch the profiles and the rows were
    /// last asked for at; none since the tab was left.
    followed: Signal<Option<(u64, Option<i64>)>>,
}

impl Import {
    /// As the window opens: nothing chosen. Make it in the window's root.
    pub fn new() -> Import {
        Import {
            path: signal(String::new()),
            peeked: signal(None),
            profiles: signal(Vec::new()),
            profile: signal(None),
            fits: signal(Vec::new()),
            batch: signal(None),
            rows: signal(Vec::new()),
            note: signal(None),
            into: signal(None),
            busy: signal(false),
            doing: signal(""),
            committed: signal(false),
            queue: signal(Vec::new()),
            sending: signal(false),
            map: signal(Mapping::default()),
            armed: signal(false),
            fault: signal(None),
            dropped: signal(None),
            folder: signal(String::new()),
            inputs: Inputs { into: node_ref() },
            peeks: signal(0),
            followed: signal(None),
        }
    }

    /// Whether a tick is queued or on its way. Tracked.
    fn ticking(self) -> bool {
        self.sending.get() || self.queue.with(|queue| !queue.is_empty())
    }

    /// Whether a write of the tab's own is in flight. Tracked.
    fn own(self) -> bool {
        self.busy.get() || self.sending.get()
    }

    /// The profile the file is read with, as the book listed it. Tracked.
    fn profile_shown(self) -> Option<ImportProfile> {
        let id = self.profile.get()?;
        self.profiles
            .with(|profiles| profiles.iter().find(|profile| profile.id == id).cloned())
    }
}

/// The name of the account `id`, as the book has it, closed or not; none
/// while the book has not listed its accounts. Tracked.
fn account_name(state: AppState, id: Option<i64>) -> Option<String> {
    let id = id?;
    state.loaded.with(|loaded| {
        let accounts = read_accounts(loaded.accounts.as_ref()?).ok()?;
        accounts
            .into_iter()
            .find(|account| account.id == id)
            .map(|account| account.name)
    })
}

/// The profile `id` as its chip names it, with the account it reads into
/// (`model::profile_label`). Tracked.
fn label_of(state: AppState, id: i64) -> String {
    let profile = state
        .import
        .profiles
        .with(|profiles| profiles.iter().find(|profile| profile.id == id).cloned());
    match profile {
        Some(profile) => profile_label(
            &profile.name,
            account_name(state, profile.account_id).as_deref(),
        ),
        None => String::new(),
    }
}

/// A write another panel sent is in flight, which the core does before
/// one sent now (`core::Status::writing_besides`). Tracked.
pub fn elsewhere(state: AppState) -> bool {
    state.core.writing_besides(state.import.own())
}

/// Whether a write here can be sent: none of the tab's is in flight, no
/// tick is queued, no other panel's write is in flight and the tab's own
/// chooser does not show, whose answer starts afresh. Another tab's
/// chooser holds nothing here. Tracked.
fn writes_held(state: AppState) -> bool {
    let i = state.import;
    i.busy.get() || i.ticking() || elsewhere(state) || state.chooser.holds(Panel::Import)
}

/// Whether a click on a row ticks nothing: a write of the tab's other
/// than a tick, or another panel's, is in flight, or the tab's own
/// chooser shows. Tracked.
fn rows_held(state: AppState) -> bool {
    state.import.busy.get() || elsewhere(state) || state.chooser.holds(Panel::Import)
}

/// What holds a file dropped on the tab now, in the words its line says,
/// if anything does: a write of the tab's in flight, a tick queued, as
/// "Choose file…" is off then, or the tab's own chooser showing, whose
/// answer would follow it. Tracked.
fn drop_held(state: AppState) -> Option<&'static str> {
    let i = state.import;
    if i.busy.get() {
        Some(i.doing.get())
    } else if i.ticking() {
        Some(HELD_TICKING)
    } else if state.chooser.holds(Panel::Import) {
        Some(HELD_CHOOSING)
    } else {
        None
    }
}

/// Whether another file can be chosen or dropped: no write of the tab's
/// is in flight and no tick is queued (`enabled: !root.busy`, :177).
/// Tracked.
fn choosing_held(state: AppState) -> bool {
    let i = state.import;
    i.busy.get() || i.ticking()
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let i = state.import;
    follows_the_book(state);
    sends_the_ticks(state);
    panel_box_headed(head(state))
        .flex_1()
        .min_h(0.0_f32)
        .on_drop_files(move |paths, _| dropped(state, paths))
        .drag_over(|s| s.border_color(color(RED)))
        .child(status_line(move || i.dropped.get()))
        .child(faults(move || vec![i.fault.get()]))
        .child(choose::unavailable_line(state, WITHOUT_A_CHOOSER))
        .child(upper(state))
        .child(status_line(move || {
            if elsewhere(state) && !i.path.with(String::is_empty) {
                Some(Said::faint(WAITING))
            } else {
                i.note.get()
            }
        }))
        .child(review(state))
}

/// The title, "Choose file…" with "or drop a CSV here" under it, faint,
/// and the file chosen (:167-185), the title and the file in the middle of
/// the button's height.
fn head(state: AppState) -> Div {
    let i = state.import;
    let beside = |what: Div| div().h(BUTTON_H).flex().flex_row().items_center().child(what);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(beside(div().child(section_label(Panel::Import.title()))).flex_none())
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(UNDER_GAP)
                .child(choose::button(
                    state,
                    Asker::Import,
                    || CHOOSE_FILE,
                    move || i.path.with(String::is_empty),
                    move || choosing_held(state),
                    move || choose_file(state),
                ))
                .child(ui_text(OR_DROP, FONT_SIZE - 3.0, TEXT_FAINT).flex_none()),
        )
        .child(beside(file_line(state)).flex_1().min_w(0.0_f32))
}

/// The file chosen, in monospace on one line, from her home: its folder
/// `textFaint`, giving way with "…" at its end when the line is too long,
/// and its name `text`, whole, as the QML's name was (:178-184). Nothing
/// while no file is chosen (:180), where an empty folder would still be
/// cut to "…".
fn file_line(state: AppState) -> Div {
    let i = state.import;
    path_line(
        move || {
            let home = state.places.with(|places| places.home.clone());
            i.path.with(|path| pretty(&home, path))
        },
        TEXT,
    )
    .dyn_style(shown_while(move || i.path.with(|path| !path.is_empty())))
}

/// Whether the mapping shows: the file has headers, no profile fits it
/// or reads it, and it is not read yet (:189). Tracked.
fn mapping_shows(i: Import) -> bool {
    i.peeked.with(|peeked| {
        peeked
            .as_ref()
            .is_some_and(|peeked| !peeked.headers.is_empty())
    }) && i.fits.with(Vec::is_empty)
        && i.profile.get().is_none()
        && i.batch.get().is_none()
}

/// Whether the profiles that fit the file are offered to pick from: two
/// or more fit, and it is not read yet. Tracked.
fn which_shows(i: Import) -> bool {
    i.fits.with(|fits| fits.len() > 1) && i.batch.get().is_none()
}

/// Whether "Read the file" shows: a profile reads the file, or one is to
/// be picked, and it is not read yet. Tracked.
fn read_shows(i: Import) -> bool {
    (i.profile.get().is_some() || which_shows(i)) && i.batch.get().is_none()
}

/// The mapping, or the profiles to pick from, and "Read the file", until
/// the file is read: as tall as they are, and scrolling when the room
/// under the head is less.
fn upper(state: AppState) -> Div {
    let i = state.import;
    div()
        .flex_grow(0.0_f32)
        .flex_shrink(1.0_f32)
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .pr(SCROLLBAR_ZONE)
        .flex()
        .flex_col()
        .gap(BODY_GAP)
        .dyn_style(shown_while(move || mapping_shows(i) || read_shows(i)))
        .child(mapping(state))
        .child(which(state))
        .child(read_row(state))
}

/// The profiles that fit the file, when two or more do: why none is taken,
/// in `warnAmber` until one is picked and `textMuted` after, and an md3e
/// filter chip for each, in the book's order, its name and the account it
/// reads into, the one picked `red`.
fn which(state: AppState) -> Div {
    let i = state.import;
    let fits = memo(move || i.fits.get());
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(MAP_GAP)
        .dyn_style(shown_while(move || which_shows(i)))
        .child(
            div().flex_none().child(
                ui_text(
                    move || which_account(fits.with(Vec::len)),
                    FONT_SIZE - 2.0,
                    WARN_AMBER,
                )
                .dyn_style(move |s| {
                    let picked = i.profile.get().is_some();
                    s.text_color(color(if picked { TEXT_MUTED } else { WARN_AMBER }))
                }),
            ),
        )
        .child(chip_row(MAP_GAP).child(dyn_view(move || {
            let fits = fits.get();
            untrack(|| {
                fragment(fits.into_iter().map(|id| {
                    choice(
                        state.keys,
                        move || label_of(state, id),
                        move || i.profile.get() == Some(id),
                        move || i.profile.set(Some(id)),
                        move || i.busy.get(),
                    )
                }))
            })
        })))
}

/// The mapping (:188-254): why it shows, a row of the file's columns for
/// each field, and the account the rows belong to with "Save profile".
fn mapping(state: AppState) -> Div {
    let i = state.import;
    let headers = memo(move || {
        i.peeked
            .with(|peeked| peeked.as_ref().map(|peeked| peeked.headers.clone()))
            .unwrap_or_default()
    });
    Field::ALL
        .into_iter()
        .fold(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(MAP_GAP)
                .dyn_style(shown_while(move || mapping_shows(i)))
                .child(
                    div()
                        .flex_none()
                        .child(ui_text(NO_PROFILE, FONT_SIZE - 2.0, WARN_AMBER)),
                ),
            |column, field| column.child(field_row(state, headers, field)),
        )
        .child(profile_row(state))
}

/// A field's caption, `textFaint` (:210-217), a chip for each of the
/// file's columns, the one chosen for it `red` (:218-234), and under them
/// what the file's first rows have in the column chosen, `textFaint`.
fn field_row(state: AppState, headers: Memo<Vec<String>>, field: Field) -> Div {
    let i = state.import;
    let sample = memo(move || {
        i.map.with(|map| {
            let header = map.get(field)?;
            i.peeked.with(|peeked| {
                let peeked = peeked.as_ref()?;
                let values = sample_of(&peeked.headers, &peeked.sample, header);
                (!values.is_empty()).then(|| values.join("  ·  "))
            })
        })
    });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .items_start()
                .gap(MAP_GAP)
                .child(
                    div()
                        .flex_none()
                        .w(CAPTION_W)
                        .h(CHIP_H)
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(ui_text(field.caption(), FONT_SIZE - 2.0, TEXT_FAINT)),
                )
                .child(
                    chip_row(MAP_GAP)
                        .flex_1()
                        .min_w(0.0_f32)
                        .child(dyn_view(move || {
                            let headers = headers.get();
                            untrack(|| {
                                fragment(headers.into_iter().map(|header| {
                                    let (mine, chosen) = (header.clone(), header.clone());
                                    choice(
                                        state.keys,
                                        header,
                                        move || {
                                            i.map.with(|map| map.get(field) == Some(mine.as_str()))
                                        },
                                        move || i.map.update(|map| map.set(field, &chosen)),
                                        move || i.busy.get(),
                                    )
                                }))
                            })
                        })),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .pl(CAPTION_W + MAP_GAP)
                .dyn_style(shown_while(move || sample.with(Option::is_some)))
                .child(
                    mono_text(
                        move || sample.get().unwrap_or_default(),
                        FONT_SIZE - 3.0,
                        TEXT_FAINT,
                    )
                    .min_w(0.0_f32)
                    .text_ellipsis(),
                ),
        )
}

/// The account the rows belong to, the kit's account picker, 220 wide
/// (:240-245), and "Save profile" (:246-252), off until a date and an
/// amount column and the account are chosen, and while a write is.
fn profile_row(state: AppState) -> Div {
    let i = state.import;
    let off =
        move || !i.map.with(Mapping::complete) || i.into.get().is_none() || writes_held(state);
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(MAP_GAP)
        .pt(FLOATED_LABEL)
        .child(
            div().flex_none().w(PICKER_W).child(
                account_picker(
                    offered(state.open_accounts(), false),
                    i.into,
                    i.inputs.into,
                    TextFieldStyle::new().label(INTO_LABEL),
                )
                .w_full(),
            ),
        )
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || {
                        if i.busy.get() {
                            SAVING
                        } else {
                            SAVE_PROFILE
                        }
                    },
                    off,
                )
                .on_click(move |_| save_profile(state)),
            ),
        )
}

/// "Read the file", and what it does not do yet (:256-267), while a
/// profile reads the file, or one is to be picked, and it is not read. It
/// is off until a profile reads it.
fn read_row(state: AppState) -> Div {
    let i = state.import;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .dyn_style(shown_while(move || read_shows(i)))
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || {
                        if i.busy.get() {
                            READING_FILE
                        } else {
                            READ_FILE
                        }
                    },
                    move || i.profile.get().is_none() || writes_held(state),
                )
                .on_click(move |_| read_file(state)),
            ),
        )
        .child(ui_text(NOTHING_WRITTEN, FONT_SIZE - 2.0, TEXT_FAINT))
}

/// The currency the review's amounts are at the scale of, the name of the
/// profile that read them so, once the book has listed it, and the account
/// it reads into, once the book has listed that. Tracked.
fn read_in(state: AppState) -> Option<(String, String, Option<String>)> {
    state.import.profile_shown().map(|profile| {
        let account = account_name(state, profile.account_id);
        (profile.currency, profile.name, account)
    })
}

/// The review, once the file is read (:278-400): which currency its
/// amounts are in, the rows, and Commit, Revert and "Start again".
fn review(state: AppState) -> Div {
    let i = state.import;
    let scales = state.scales();
    let read = memo(move || read_in(state));
    let shown = memo(move || {
        let currency = read.with(|read| read.as_ref().map(|(code, ..)| code.clone()));
        let currency = currency.unwrap_or_default();
        i.rows.with(|rows| {
            i.queue
                .with(|queue| scales.with(|scales| lines(rows, queue, &currency, scales)))
        })
    });
    div()
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .gap(MAP_GAP)
        .dyn_style(shown_while(move || i.batch.get().is_some()))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_row()
                .dyn_style(shown_while(move || read.with(Option::is_some)))
                .child(
                    ui_text(
                        move || {
                            read.with(|read| {
                                read.as_ref()
                                    .map(|(code, name, account)| {
                                        amounts_in(code, name, account.as_deref())
                                    })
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
        .child(
            boxed()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_col()
                .p(LIST_INSIDE - 1.0)
                .child(rows_list(
                    move || shown.with(Vec::len),
                    ROW_H,
                    move |at| row(state, shown, at),
                )),
        )
        .child(review_buttons(state))
}

/// Commit, filled, off once the batch is committed; Revert, pressed twice,
/// in the error colours; and "Start again", outlined (:388-400).
fn review_buttons(state: AppState) -> Div {
    let i = state.import;
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .child(
            div().flex_none().child(
                buttons::filled(
                    state.keys,
                    move || if i.busy.get() { WORKING } else { COMMIT },
                    move || i.committed.get() || writes_held(state),
                )
                .on_click(move |_| commit(state)),
            ),
        )
        .child(
            div().flex_none().child(arming_button(
                Arming::new(REVERT, REVERT_ARMED)
                    .warning(state.keys)
                    .disabled_when(move || writes_held(state)),
                i.armed,
                move || revert(state),
            )),
        )
        .child(
            div().flex_none().child(
                buttons::outlined(state.keys, START_AGAIN, move || choosing_held(state))
                    .on_click(move |_| start_again(state)),
            ),
        )
}

/// The `at`th row of the review (:293-384): its mark, its date, its words
/// over the account its other side goes to, and its amount. `surface`
/// under the pointer (:298); a click ticks or unticks it while it can be
/// ticked and nothing holds the rows ([`rows_held`]), and the pointer is
/// a hand over it then (:360-361).
fn row(state: AppState, shown: Memo<Vec<Line>>, at: usize) -> Div {
    let line = memo(move || shown.with(|lines| lines.get(at).cloned()));
    let of = move |f: fn(&Line) -> String| {
        move || line.with(|line| line.as_ref().map(f).unwrap_or_default())
    };
    let hex = move |f: fn(&Line) -> u32, or: u32| {
        move |s: Style| s.text_color(color(line.with(|line| line.as_ref().map_or(or, f))))
    };
    let clickable = move || {
        line.with(|line| {
            line.as_ref()
                .is_some_and(|line| line.toggles && line.pending.is_none())
        }) && !rows_held(state)
    };
    let words = div()
        .flex_1()
        .min_w(0.0_f32)
        .flex()
        .flex_col()
        .child(
            div().flex_none().flex().flex_row().child(
                ui_text(of(|line| line.words.clone()), FONT_SIZE - 2.0, TEXT)
                    .min_w(0.0_f32)
                    .text_ellipsis()
                    .dyn_style(hex(|line| line.words_hex, TEXT)),
            ),
        )
        .child(
            div().flex_none().flex().flex_row().child(
                ui_text(of(|line| line.far.clone()), FONT_SIZE - 4.0, TEXT_MUTED)
                    .min_w(0.0_f32)
                    .text_ellipsis()
                    .dyn_style(hex(|line| line.far_hex, TEXT_MUTED)),
            ),
        );
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_GAP)
        .px(ROW_SIDE)
        .rounded(ROW_RADIUS)
        .whitespace_nowrap()
        .hover(|s| s.bg(color(SURFACE)))
        .dyn_style(move |s| {
            if clickable() {
                s.cursor(CursorIcon::Pointer)
            } else {
                s
            }
        })
        .on_click(move |_| {
            if untrack(clickable)
                && let Some(line) = untrack(|| line.get())
            {
                tick(state, line.id);
            }
        })
        .child(
            div().flex_none().w(MARK_W).child(
                mono_text(of(|line| line.mark.clone()), FONT_SIZE - 1.0, TEXT_FAINT)
                    .dyn_style(hex(|line| line.mark_hex, TEXT_FAINT)),
            ),
        )
        .child(date_cell(of(|line| line.date.clone())))
        .child(words)
        .child(amount_cell(
            mono_text(of(|line| line.amount.clone()), FONT_SIZE - 2.0, OK_GREEN)
                .dyn_style(hex(|line| line.amount_hex, OK_GREEN)),
        ))
}

/// The tab follows the book while it shows: the profiles, and the rows of
/// the batch under review, are asked for as it shows, and again whenever
/// the book is written to or the batch changes while it shows, once
/// nothing of the tab's own is in flight or queued (`loadProfiles`,
/// `loadRows`, :46-50, :111, :116-120, :129, :140, :380).
fn follows_the_book(state: AppState) {
    let i = state.import;
    effect_with(move |was_shown: Option<bool>| {
        let shown = state.panel.get() == Panel::Import;
        if !shown {
            if was_shown == Some(true) {
                untrack(|| i.followed.set(None));
            }
            return shown;
        }
        let at = (state.core.revision.get(), i.batch.get());
        let own = i.busy.get() || i.ticking();
        if !own && untrack(|| i.followed.get()) != Some(at) {
            untrack(|| ask(state, at));
        }
        shown
    });
}

/// Asks for the profiles, and the rows of `batch`, at `revision`.
fn ask(state: AppState, (revision, batch): (u64, Option<i64>)) {
    let i = state.import;
    i.followed.set(Some((revision, batch)));
    state.request(reply::IMPORT_PROFILES, json!({}), move |answer| {
        if let Ok(answer) = answer {
            match reply::import_profiles(&answer) {
                Ok(profiles) => i.profiles.set(profiles),
                Err(why) => i.fault.set(Some(why)),
            }
        }
    });
    if let Some(batch_id) = batch {
        state.request(
            reply::IMPORT_ROWS,
            json!({ "batch_id": batch_id }),
            move |answer| {
                if i.batch.get_untracked() != Some(batch_id) {
                    return;
                }
                if let Ok(answer) = answer {
                    match reply::import_rows(&answer) {
                        Ok(rows) => i.rows.set(rows),
                        Err(why) => i.fault.set(Some(why)),
                    }
                }
            },
        );
    }
}

/// Sends the queued ticks, one at a time: whenever none is on its way,
/// one is queued, and no other panel's write is in flight.
fn sends_the_ticks(state: AppState) {
    let i = state.import;
    effect(move || {
        let free = !i.sending.get()
            && !state.core.writing_besides(false)
            && i.queue.with(|queue| !queue.is_empty());
        if free {
            untrack(|| send_tick(state));
        }
    });
}

/// "Choose file…" (:155-160, :177): the desktop's chooser, for a CSV
/// file, or any, in the folder of the last file chosen.
fn choose_file(state: AppState) {
    let i = state.import;
    let ask = Ask::open(CHOOSER_TITLE)
        .filter(CSV_FILES.0, CSV_FILES.1)
        .filter(ALL_FILES.0, ALL_FILES.1)
        .folder(i.folder.get_untracked());
    state
        .chooser
        .ask(Asker::Import, ask, move |path| chosen(state, path));
}

/// Files dropped on the tab: one is read as a chosen one is; more are
/// said, in `warnAmber` on a line of their own, and nothing is read.
/// Nothing is taken while a write of the tab's is in flight or a tick
/// queued, as "Choose file…" is off then, nor while the tab's own chooser
/// shows, whose answer would follow; that line says so, in `textFaint`.
/// Another tab's chooser holds nothing here.
pub fn dropped(state: AppState, paths: &[PathBuf]) {
    let i = state.import;
    if paths.is_empty() {
        return;
    }
    if let Some(why) = untrack(|| drop_held(state)) {
        let paths: Vec<String> = paths
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let names: Vec<&str> = paths.iter().map(|path| base_name(path)).collect();
        i.dropped.set(Some(Said::faint(not_taken(&names, why))));
        return;
    }
    match paths {
        [one] => match one.to_str() {
            Some(path) => chosen(state, path.to_owned()),
            None => i
                .dropped
                .set(Some(Said::error(not_utf8_dropped(&one.to_string_lossy())))),
        },
        _ => i.dropped.set(Some(Said::error(ONE_FILE))),
    }
}

/// A file chosen or dropped (`peek`, :52-74): what the last one showed
/// goes, the mapping and the account with it, and the core reads its
/// headers; a profile that fits them alone reads it, and of two or more
/// that fit, the one picked.
pub fn chosen(state: AppState, path: String) {
    let i = state.import;
    let peek = i.peeks.get_untracked() + 1;
    batch(|| {
        if let Some(folder) = folder_of(&path) {
            i.folder.set(folder);
        }
        i.peeks.set(peek);
        i.path.set(path.clone());
        let_go(i);
    });
    state.request(reply::PEEK, json!({ "path": path }), move |answer| {
        if i.peeks.get_untracked() != peek {
            return;
        }
        batch(|| match answer {
            Err(failed) => i.note.set(Some(Said::error(failed.to_string()))),
            Ok(answer) => match reply::peeked(&answer) {
                Err(why) => i.fault.set(Some(why)),
                Ok(peeked) => {
                    let fits: Vec<(i64, String, Option<i64>)> =
                        i.profiles.with_untracked(|profiles| {
                            fitting(profiles, &peeked.headers)
                                .into_iter()
                                .map(|p| (p.id, p.name.clone(), p.account_id))
                                .collect()
                        });
                    let alone = match fits.as_slice() {
                        [(id, name, account)] => {
                            Some((*id, name.clone(), untrack(|| account_name(state, *account))))
                        }
                        _ => None,
                    };
                    let note = peeked_note(
                        peeked.total_lines,
                        alone
                            .as_ref()
                            .map(|(_, name, account)| (name.as_str(), account.as_deref())),
                    );
                    i.note.set(Some(Said::plain(note)));
                    i.profile.set(alone.map(|(id, ..)| id));
                    i.fits.set(fits.into_iter().map(|(id, ..)| id).collect());
                    i.peeked.set(Some(peeked));
                }
            },
        })
    });
}

/// "Save profile" (`createProfile`, :76-91, :251): the mapping saved for
/// the account chosen, named after the file, or the next free name.
fn save_profile(state: AppState) {
    let i = state.import;
    let Some(into) = i.into.get_untracked() else {
        return;
    };
    if untrack(|| writes_held(state)) || !i.map.with_untracked(Mapping::complete) {
        return;
    }
    let name = profile_name(&i.path.get_untracked());
    let first = i
        .profiles
        .with_untracked(|profiles| free_number(&name, profiles, 1));
    make_profile(state, name, first, into);
}

/// Sends the profile as its `n`th name, and the next when the core says
/// that name is taken, up to the [`NAMES_AT_MOST`]th.
fn make_profile(state: AppState, name: String, n: u32, into: i64) {
    let i = state.import;
    let params = json!({
        "name": numbered(&name, n),
        "date_format": DATE_FORMAT,
        "account_id": into,
        "mapping": i.map.with_untracked(Mapping::to_json),
    });
    i.doing.set(HELD_SAVING);
    i.busy.set(true);
    state.write(reply::CREATE_PROFILE, params, move |answer| {
        batch(|| {
            i.busy.set(false);
            match answer {
                Ok(answer) => match reply::profile_made(&answer) {
                    Ok(id) => {
                        i.profile.set(Some(id));
                        i.note.set(Some(Said::plain(PROFILE_SAVED)));
                    }
                    Err(why) => i.fault.set(Some(why)),
                },
                Err(failed) if name_taken(&failed) && n < NAMES_AT_MOST => {
                    let next = i
                        .profiles
                        .with_untracked(|profiles| free_number(&name, profiles, n + 1));
                    make_profile(state, name, next.max(n + 1), into);
                }
                Err(failed) => said_failed(state, &failed),
            }
        })
    });
}

/// A write the tab sends: `busy` while it is in flight, `doing` saying
/// what it does, and what the core answered handed to `done`, or what
/// went wrong said on the note, after `failed` has seen it.
fn send(
    state: AppState,
    doing: &'static str,
    (method, params): (&str, Value),
    done: impl FnOnce(Value) + 'static,
    failed: impl FnOnce(&Failed) + 'static,
) {
    let i = state.import;
    i.doing.set(doing);
    i.busy.set(true);
    state.write(method, params, move |answer| {
        batch(|| {
            i.busy.set(false);
            match answer {
                Ok(answer) => done(answer),
                Err(why) => {
                    failed(&why);
                    said_failed(state, &why);
                }
            }
        })
    });
}

/// What went wrong with a write, on the note: the core's refusal, or the
/// QML's words when it stopped before it answered (:144-153).
fn said_failed(state: AppState, failed: &Failed) {
    state
        .import
        .note
        .set(Some(Said::error(Write::Change.failed(failed))));
}

/// "Read the file" (`stage`, :93-114): the file staged with the profile,
/// and then filed by the import rules; `busy` until both are answered.
pub fn read_file(state: AppState) {
    let i = state.import;
    let Some(profile) = i.profile.get_untracked() else {
        return;
    };
    if untrack(|| writes_held(state)) || i.batch.get_untracked().is_some() {
        return;
    }
    let path = i.path.get_untracked();
    let params = json!({
        "profile_id": profile,
        "path": path,
        "source_name": base_name(&path),
    });
    i.doing.set(HELD_READING);
    i.busy.set(true);
    state.write(reply::STAGE, params, move |answer| {
        batch(|| match answer {
            Ok(answer) => match reply::staged(&answer) {
                Ok(staged) => {
                    i.batch.set(Some(staged.batch_id));
                    i.note.set(Some(Said::plain(staged_note(&staged, 0))));
                    categorise(state, staged);
                }
                Err(why) => {
                    i.busy.set(false);
                    i.fault.set(Some(why));
                }
            },
            Err(failed) => {
                i.busy.set(false);
                said_failed(state, &failed);
            }
        })
    });
}

/// The staged batch filed by the import rules (:107-112): a refusal is
/// said on the note, and the rows are asked for either way.
fn categorise(state: AppState, staged: reply::Staged) {
    let i = state.import;
    let params = json!({ "batch_id": staged.batch_id });
    state.write(reply::CATEGORISE, params, move |answer| {
        batch(|| {
            i.busy.set(false);
            match answer {
                Ok(answer) => match reply::categorised(&answer) {
                    Ok(filed) if filed > 0 => {
                        i.note.set(Some(Said::plain(staged_note(&staged, filed))));
                    }
                    Ok(_) => {}
                    Err(why) => i.fault.set(Some(why)),
                },
                Err(failed) => said_failed(state, &failed),
            }
        })
    });
}

/// A click on a row that can be ticked (:362-382): its tick, the other
/// way, joins the queue, unless the row is in it already.
pub fn tick(state: AppState, id: i64) {
    let i = state.import;
    let Some(accepted) = i
        .rows
        .with_untracked(|rows| rows.iter().find(|row| row.id == id).map(|row| row.accepted))
    else {
        return;
    };
    let mut added = false;
    i.queue
        .update(|queue| added = enqueue(queue, id, !accepted));
    if added {
        i.armed.set(false);
        send_tick(state);
    }
}

/// Sends the first tick of the queue, if none is on its way and no other
/// panel's write is in flight; each answer sends the next. A tick the
/// core confirms is put in its row; one it refuses is said and dropped,
/// and the rest go on; when the core stopped, or is not running, the
/// queue is let go, and the note says so (:144-153).
fn send_tick(state: AppState) {
    let i = state.import;
    if i.sending.get_untracked() || untrack(|| state.core.writing_besides(false)) {
        return;
    }
    let Some((id, accepted)) = i.queue.with_untracked(|queue| queue.first().copied()) else {
        return;
    };
    i.sending.set(true);
    let params = json!({ "id": id, "accepted": accepted });
    state.write(reply::SET_ROW, params, move |answer| {
        batch(|| {
            i.sending.set(false);
            let gone = |queue: &mut Vec<(i64, bool)>| queue.retain(|(queued, _)| *queued != id);
            match answer {
                Ok(answer) => {
                    if let Err(why) = reply::row_set(&answer) {
                        i.fault.set(Some(why));
                    }
                    i.queue.update(gone);
                    i.rows.update(|rows| {
                        if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                            row.accepted = accepted;
                        }
                    });
                }
                Err(failed @ (Failed::Stopped | Failed::NotRunning)) => {
                    i.queue.set(Vec::new());
                    said_failed(state, &failed);
                }
                Err(failed) => {
                    i.queue.update(gone);
                    said_failed(state, &failed);
                }
            }
        });
        send_tick(state);
    });
}

/// Commit (:122-131): the ticked rows written as payments, unless the
/// batch is committed already. Once it is, or the core refuses it as
/// committed, Commit is off until Revert takes it back.
pub fn commit(state: AppState) {
    let i = state.import;
    let Some(batch_id) = i.batch.get_untracked() else {
        return;
    };
    if i.committed.get_untracked() || untrack(|| writes_held(state)) {
        return;
    }
    i.armed.set(false);
    send(
        state,
        HELD_COMMITTING,
        (reply::IMPORT_COMMIT, json!({ "batch_id": batch_id })),
        move |answer| match reply::import_committed(&answer) {
            Ok(committed) => {
                i.committed.set(true);
                i.note.set(Some(Said::plain(committed_note(&committed))));
            }
            Err(why) => i.fault.set(Some(why)),
        },
        move |failed| {
            if matches!(failed, Failed::Refused { code, .. } if code == ALREADY_COMMITTED) {
                i.committed.set(true);
            }
        },
    );
}

/// Revert, pressed the second time (:133-142): what the batch's commit
/// wrote taken out of the book.
fn revert(state: AppState) {
    let i = state.import;
    let Some(batch_id) = i.batch.get_untracked() else {
        return;
    };
    if untrack(|| writes_held(state)) {
        return;
    }
    send(
        state,
        HELD_REVERTING,
        (reply::IMPORT_REVERT, json!({ "batch_id": batch_id })),
        move |answer| match reply::import_reverted(&answer) {
            Ok(removed) => {
                i.committed.set(false);
                i.note.set(Some(Said::plain(reverted_note(removed))));
            }
            Err(why) => i.fault.set(Some(why)),
        },
        |_| {},
    );
}

/// "Start again" (:393-398): the file, its profile, its batch and what
/// was said let go; a peek still unanswered is dropped.
fn start_again(state: AppState) {
    let i = state.import;
    if untrack(|| choosing_held(state)) {
        return;
    }
    batch(|| {
        i.peeks.update(|peeks| *peeks += 1);
        i.path.set(String::new());
        let_go(i);
    });
}

/// What the last file showed and what was said of it let go, as another
/// file is chosen or dropped or "Start again" is pressed: its headers, the
/// profiles that fit it and the one that reads it, its batch, its rows
/// and whether it is committed, the mapping and the account the rows
/// belong to, Revert's first press, the note, and what a drop said.
fn let_go(i: Import) {
    i.peeked.set(None);
    i.profile.set(None);
    i.fits.set(Vec::new());
    i.batch.set(None);
    i.committed.set(false);
    i.rows.set(Vec::new());
    i.note.set(None);
    i.map.set(Mapping::default());
    i.into.set(None);
    i.armed.set(false);
    i.fault.set(None);
    i.dropped.set(None);
}
