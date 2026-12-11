//! The window and its frame: the header, the tabs and, under them, the
//! panels, one showing at a time.
//!
//! The QML's `shell.qml` is a column with 14 around it and 12 between its
//! parts (shell.qml:417-421): a header row with the app's name, the core's
//! last error, eight buttons and whether the core runs (shell.qml:423-524),
//! then the overview or a panel. This keeps those, and adds to the header
//! what the QML never showed: which book is open.
//!
//! The header is three lines here. The first is the QML's row but for its
//! buttons: the name, and "core up" or "core down". The second is the
//! book's absolute path. The third is the error line, which takes no room
//! while there is nothing to say: in the QML it stood in the row, between
//! the name and the buttons, where a line as long as the core's "cannot
//! open ..." has no room.
//!
//! The QML's eight buttons are md3e's tabs here, under the header, with
//! one more for the overview ([`tabs`]).
//!
//! The overview is `overview`'s: the accounts, the balance chart and what
//! is coming. The payment form, on "+ payment", is `entry`'s. The
//! recurring tab, every recurring payment as one rule, is `rules`'s, and
//! its "+ new" opens the form for a new recurring payment, `series`'s.
//! The scenarios, on "what if", are `scenarios`'s.
//! The account manager, which "edit" in ACCOUNTS opens, is `manager`'s, and
//! emptying the book, which its foot opens, `emptying`'s. The currencies,
//! which the new account form's "+ currency…" opens, are `currencies`'s,
//! and the brief, on "brief", is `brief`'s. The payments register, on
//! "payments", is `payments`'s, the backups, on "back up", `backup`'s,
//! and importing a statement, on "import", `import`'s. The graph, on
//! "graph", is `graph`'s.
//!
//! The window gives the panels the desktop's file chooser, through its
//! portal (`kit::choose::portal`), and the session's folders
//! (`kit::choose::session_places`). A picture and a test give neither: a
//! picture never reaches a chooser, and a test gives a stand-in.
//!
//! Over everything, at the foot of the window, is where a short
//! confirmation shows, md3e's snackbar (`AppState::confirm`).
//!
//! Escape is the window's, as the QML's `Shortcut` had it (shell.qml:393-415):
//! the window's box takes it from whatever has the focus, and can itself be
//! focused, so a click on what takes no focus of its own leaves the keys
//! with the window and not with nothing (`overview::escape`,
//! `rules::escape`, `graph::escape`). A menu takes the focus while it is
//! open and gives it to the window's box as it goes (`AppState::keys`).
//!
//! Sizes are logical pixels. One that is the QML's has its line in
//! `shell.qml`.

use crate::backup;
use crate::brief;
use crate::core::{Core, State, Status};
use crate::currencies;
use crate::emptying;
use crate::entry;
use crate::graph;
use crate::import;
use crate::kit::choose;
use crate::manager;
use crate::overview;
use crate::payments;
use crate::rail::{BookPath, Rail};
use crate::rules;
use crate::scenarios;
use crate::series;
use crate::state::{AppState, Destination, Panel, SeriesFrom};
use crate::theme::*;
use crate::today::{self, Clock};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TabsStyle, styled_tabs, tab};
use anti_webui_md3e::typography::TextStyle;
use std::ffi::OsString;
use std::rc::Rc;

/// The window's title (shell.qml:16).
pub const TITLE: &str = "MinkaLedger";
/// The app id. The dock and the bar look for the desktop entry of that
/// name, whatever its case, and show its icon (MinkaShell's
/// `bar::app_icon_path`); the entry is `dist/MinkaLedger.desktop`. The QML
/// sets none, so its window has Quickshell's.
pub const APP_ID: &str = "MinkaLedger";
/// The window's first size (shell.qml:27-28). As in the QML it has no
/// smallest and no largest size.
pub const WIDTH: i32 = 900;
pub const HEIGHT: i32 = 620;

/// Around everything in the window (shell.qml:420), and between its parts
/// (shell.qml:421).
const MARGIN: f32 = 14.0;
const GAP: f32 = 12.0;
/// The header's first line is as high as the QML's row, which is as high
/// as its buttons (modules/PushButton.qml:15), and its parts are as far
/// apart as a `RowLayout` puts them when it is told nothing
/// (shell.qml:423-424).
const HEADER_ROW_H: f32 = 30.0;
const HEADER_ROW_GAP: f32 = 5.0;
/// Between the header's lines, and between "book" and its path.
const HEADER_LINE_GAP: f32 = 4.0;
const BOOK_GAP: f32 = 6.0;

/// Inside a panel's box, and between what it holds: what every QML panel
/// has (modules/PaymentsPanel.qml:524-526).
const PANEL_MARGIN: f32 = 12.0;
const PANEL_GAP: f32 = 8.0;
/// The corners of a panel's box (modules/PaymentsPanel.qml:36).
const PANEL_RADIUS: f32 = 8.0;

/// What md3e keeps either side of a tab's label (anti-webui-md3e's
/// components/tabs.rs:288).
const TAB_SIDE: f32 = 16.0;

/// What the window is opened with.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// The book the rail gave, or none.
    pub rail: Rail,
    /// `$MINKA_LEDGER_BIN`: another core to run, if it is set.
    pub bin: Option<OsString>,
}

/// Opens the window and runs until it is closed, which ends the app as the
/// QML's `onClosed: Qt.quit()` does (shell.qml:26). The core then reads the
/// end of its stdin and exits by itself. The error is the toolkit's: no
/// compositor to open a window on, or no GPU to draw with.
pub fn open(opening: Opening) -> Result<(), String> {
    let Opening { rail, bin } = opening;
    App::new()
        .title(TITLE)
        .app_id(APP_ID)
        .size(WIDTH, HEIGHT)
        .run(move || {
            let start = move |status, book: &BookPath| Core::start(status, book, bin);
            let (state, root) = window(rail, Rc::new(today::local), start);
            state.chooser.attach(choose::portal());
            state.places.set(choose::session_places());
            root
        })
        .map_err(|e| format!("the window could not run: {e}"))
}

/// What the window's root builds, and its state. The state, the core and
/// the following of the date are made here, in the root, so they last as
/// long as the window and no panel owns them.
///
/// With a book, `start` starts the core on it, once, and the book is asked
/// for what the window shows. With none nothing is started and nothing is
/// asked: the window is the page that says no book was named.
fn window(
    rail: Rail,
    clock: Clock,
    start: impl FnOnce(Status, &BookPath) -> Rc<Core>,
) -> (AppState, Div) {
    install();
    let book = match rail {
        Rail::Book(book) => Some(book),
        Rail::Refused => None,
    };
    let state = AppState::new(book.clone(), clock());
    if let Some(book) = &book {
        state.attach(start(state.core, book));
        state.follow_book();
    }
    today::follow(state.today, clock);
    (state, root(state))
}

/// Everything in the window, for a state that is made already: the window
/// makes it over its core, a picture over the book it draws, and a test
/// over its stand-in. A window with a book has the place for its snackbars
/// too.
pub fn root(state: AppState) -> Div {
    let frame = window_box(state).gap(GAP).on_key_down(move |key| {
        overview::escape(state, key);
        rules::escape(state, key);
        graph::escape(state, key);
    });
    if state.book().is_none() {
        return frame.child(header(state)).child(refusal());
    }
    frame
        .child(header(state))
        .child(tabs(state))
        .child(panels(state))
        .child(state.snackbars.view())
}

/// The window's own box, which what it shows is laid out in, top to
/// bottom: Proustite's ground and text, in Roboto Flex at the window's
/// size, and `state`'s place for the keys when nothing else has them. The
/// texts take the font's own line height, as Qt's do, and none can be
/// selected, as none can in the QML. A list that scrolls has Proustite's
/// thumb, as in every Minka app, a popup's too. The window's root is one,
/// and so is the kit's page (`kit::gallery`), which shows its inputs as the
/// window will.
pub fn window_box(state: AppState) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p(MARGIN)
        .bg(color(GROUND))
        .text_color(color(TEXT))
        .scrollbar_color(scrollbar_fg())
        .font_family(FONT_FAMILY)
        .text_size(FONT_SIZE)
        .line_height(LineHeight::Normal)
        .select_none()
        .focusable()
        .node_ref(state.keys)
}

/// The header: the app's name and whether the core runs; under them the
/// book that is open; and under that the error line, while there is one.
fn header(state: AppState) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(HEADER_LINE_GAP)
        .child(
            div()
                .h(HEADER_ROW_H)
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(HEADER_ROW_GAP)
                .whitespace_nowrap()
                // The name, 4 above the window's text (shell.qml:425-430).
                .child(ui_text(TITLE, FONT_SIZE + 4.0, TEXT).flex_none())
                // What takes the room between (shell.qml:431).
                .child(div().flex_1())
                .child(core_state(state.core)),
        )
        .child(book_line(state.book()))
        .child(error_line(state.core))
}

/// Whether the core runs, at the header's right end: "core up" in
/// `textFaint`, "core down" in `warnAmber`, where the QML's was `red`
/// (shell.qml:518-523), as an error is amber in every app (her pick,
/// 7/12/2026), and "no core", faint, in a window that has no book and so
/// starts none.
fn core_state(core: Status) -> Text {
    let state = core.state;
    small_mono(
        move || match state.get() {
            State::Up => "core up",
            State::Down => "core down",
            State::None => "no core",
        },
        TEXT_FAINT,
    )
    .flex_none()
    .dyn_style(move |s| {
        s.text_color(color(if state.get() == State::Down {
            WARN_AMBER
        } else {
            TEXT_FAINT
        }))
    })
}

/// A book's path in two parts: its directory, and its file's name with the
/// slash before it. The panels' paths are cut so too ([`path_line`]).
pub(crate) fn parts_of(path: &str) -> (&str, &str) {
    path.rfind('/')
        .map_or(("", path), |slash| path.split_at(slash))
}

/// A path a panel shows, in monospace on one line, cut in the middle as
/// the header's book is ([`book_line`]): its folder `textFaint`, giving
/// way with "…" at its end, and its name, after its last slash, whole, in
/// `name`. It takes the room left in the row it is put in.
pub(crate) fn path_line(path: impl Fn() -> String + 'static, name: u32) -> Div {
    let path = memo(path);
    let part = move |second: bool| {
        move || {
            path.with(|path| {
                let (folder, name) = parts_of(path);
                if second { name } else { folder }.to_owned()
            })
        }
    };
    div()
        .flex_1()
        .min_w(0.0_f32)
        .flex()
        .flex_row()
        .whitespace_nowrap()
        .child(
            mono_text(part(false), FONT_SIZE - 2.0, TEXT_FAINT)
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(mono_text(part(true), FONT_SIZE - 2.0, name).flex_none())
}

/// The book that is open: "book" and its absolute path, or, with none
/// named, "no book" alone. It is one line. A path too long for the window
/// keeps its file's name, and its directory ends in "…" before it: the
/// toolkit cuts a line at its end (`text_ellipsis`) and has no cut in the
/// middle, so the directory is a text of its own that gives way and the
/// name one that does not. The slash between them is the name's, so it
/// stays: "…wi…/try.db" shows that a directory's name was cut, where
/// "…wi…try.db" would read as one file's name.
fn book_line(book: Option<BookPath>) -> Div {
    let line = div().flex_none().flex().flex_row().whitespace_nowrap();
    let Some(book) = book else {
        return line.child(small_mono("no book", TEXT_MUTED));
    };
    let (directory, name) = parts_of(book.as_str());
    line.child(
        div()
            .flex_none()
            .pr(BOOK_GAP)
            .child(small_mono("book", TEXT_FAINT)),
    )
    .child(
        small_mono(directory.to_owned(), TEXT_MUTED)
            .min_w(0.0_f32)
            .text_ellipsis(),
    )
    .child(small_mono(name.to_owned(), TEXT_MUTED).flex_none())
}

/// The error line: what the core refused last, or how it ended, in
/// `warnAmber` monospace, where the QML's was `red` (shell.qml:432-438):
/// errors are amber in every app (her pick, 7/12/2026). It takes no room
/// while there is nothing to say, and a line longer than the window is
/// wide wraps.
fn error_line(core: Status) -> Div {
    let error = core.error;
    div()
        .flex_none()
        .dyn_style(move |s| {
            if error.with(String::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(small_mono(move || error.get(), WARN_AMBER))
}

/// md3e's tabs under the header, 36 high in the compact size: one for the
/// overview and one for each of the QML's eight buttons, in its order
/// (shell.qml:439-517). The tab that shows has a `red` label and a `red`
/// bar under it: md3e's tabs have no fill.
///
/// What the QML's buttons did otherwise: the lit one read "Close" in place
/// of its name (shell.qml:440), and "+ payment" was filled `purpleDim`
/// while closed, as the one primary button (shell.qml:441). Here every
/// label stays its name, and none is marked apart.
///
/// A click on a tab shows its destination's own panel
/// ([`AppState::show`]). md3e hands the window every click on a tab, one
/// on the tab that is chosen already included: the tab sets the binding to
/// its index whatever the binding holds (anti-webui-widgets'
/// structure.rs:82-86, `TabsState::tab`), and a binding of two functions
/// hands every value it is set to to its setter (anti-webui-core's
/// reactive.rs:671-676). So the lit tab leads back from a panel that
/// lights it, and on its own panel changes nothing. md3e's Home and End
/// keys set the binding the same way, so Home with the overview's tab
/// chosen leads back to the overview too.
///
/// While the strip has room for nine tabs of one width, each with its
/// label and md3e's 16 either side ([`fixed_tabs_need`]), they share it
/// equally, as at the window's first size. In a narrower window they
/// would squeeze their labels together, so there md3e's scrollable tabs
/// take their place: each as wide as its label needs, in a row that
/// scrolls to the chosen tab. The strip is as wide as the window inside
/// its margins, whichever of the two it holds, so the width the choice is
/// made by does not move when it is made.
fn tabs(state: AppState) -> Div {
    let index = move || {
        let lit = state.lit();
        Destination::ALL
            .iter()
            .position(|to| *to == lit)
            .unwrap_or(0)
    };
    let go = move |at: usize| {
        if let Some(to) = Destination::ALL.get(at) {
            state.show(*to);
        }
    };
    // How wide the strip is, once it has been laid out. Until then the
    // tabs are the ones of one width, which the window's first size has
    // room for.
    let room = signal(None::<f32>);
    let scrolls = memo(move || room.get().is_some_and(|room| room < fixed_tabs_need()));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .on_resized(move |width, _| room.set_if_changed(Some(width)))
        .child(dyn_view(move || {
            let style = if scrolls.get() {
                TabsStyle::primary().scrollable()
            } else {
                TabsStyle::primary()
            };
            // Built untracked, so that the tabs are built again only when
            // the choice between the two changes, whatever building them
            // reads.
            untrack(|| {
                styled_tabs(
                    Destination::ALL.map(|to| tab(to.label())).to_vec(),
                    Binding::new(index, go),
                    style,
                )
            })
        }))
}

/// How wide nine tabs of one width have to be so that none squeezes its
/// label: nine times the widest label, with md3e's 16 either side of it.
/// The labels are measured in the style md3e sets them in at the compact
/// size (tabs.rs:229-233), each to the whole pixel above.
fn fixed_tabs_need() -> f32 {
    let style = TextStyle::COMPACT_LABEL.apply(Style::default());
    let widest = Destination::ALL
        .iter()
        .map(|to| svg::measure_text(to.label(), &style).0.ceil())
        .fold(0.0, f32::max);
    Destination::ALL.len() as f32 * (widest + 2.0 * TAB_SIDE)
}

/// Under the header: every page, each as big as this, one showing. They
/// are all built when the window opens, so what a panel holds lasts while
/// another shows.
fn panels(state: AppState) -> Div {
    div()
        .flex_1()
        .min_w(0.0_f32)
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .children(
            Panel::ALL
                .into_iter()
                .filter(|panel| page(*panel) == *panel)
                .map(|panel| self::panel(state, panel)),
        )
}

/// The page that shows `panel`: its own, but for the form for a new
/// recurring payment, which is one form however it was opened, so that
/// what is typed in it is in one place. It is built as the page of the
/// form opened from the rules.
fn page(panel: Panel) -> Panel {
    match panel {
        Panel::Series(_) => Panel::Series(SeriesFrom::Rules),
        panel => panel,
    }
}

/// A box as each QML panel is: `surface` with a line of `line` around it
/// and corners of 8 (modules/PaymentsPanel.qml:33-36, and the same lines
/// at the top of every other panel in modules/), 12 inside and 8 between
/// what it holds (PaymentsPanel.qml:524-526), headed with `title`. As high
/// as what it holds, as the QML's forms are (modules/EntryForm.qml:34-36).
pub(crate) fn panel_box(title: impl IntoTextSource) -> Div {
    panel_box_headed(section_label(title))
}

/// The same, headed with `head`: a title of another colour, or a row with
/// the title in it.
pub(crate) fn panel_box_headed(head: impl IntoView) -> Div {
    div()
        .flex()
        .flex_col()
        .p(PANEL_MARGIN)
        .gap(PANEL_GAP)
        .bg(color(SURFACE))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(PANEL_RADIUS)
        .child(head)
}

/// A panel's head as most are: its title, and at its far end `button`, the
/// one that leaves the panel or adds to it.
pub(crate) fn panel_head(title: impl IntoTextSource, button: Div) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .whitespace_nowrap()
        .child(section_label(title).flex_none())
        .child(div().flex_1())
        .child(div().flex_none().child(button))
}

/// The same, as high as the room under the header.
fn boxed(title: &'static str) -> Div {
    panel_box(title).flex_1().min_h(0.0_f32)
}

/// One page, hidden while another shows: the overview, which is three
/// boxes of its own (`overview`), the payment form (`entry`), the rules
/// (`rules`), the form for a new recurring payment (`series`),
/// the scenarios (`scenarios`), the account manager (`manager`), emptying
/// the book (`emptying`), the currencies (`currencies`), the brief
/// (`brief`), the payments register (`payments`), the backups (`backup`),
/// the import tab (`import`) or the graph (`graph`).
fn panel(state: AppState, panel: Panel) -> Div {
    let built = match panel {
        Panel::Overview => overview::overview(state),
        Panel::Entry => entry::panel(state),
        Panel::Rules => rules::panel(state),
        Panel::Series(_) => series::panel(state),
        Panel::Scenarios => scenarios::panel(state),
        Panel::Accounts => manager::panel(state),
        Panel::Danger => emptying::panel(state),
        Panel::Currencies => currencies::panel(state),
        Panel::Brief => brief::panel(state),
        Panel::Payments => payments::panel(state),
        Panel::Export => backup::panel(state),
        Panel::Import => import::panel(state),
        Panel::Graph => graph::panel(state),
    };
    built.dyn_style(move |s| {
        if page(state.panel.get()) == panel {
            s
        } else {
            s.hidden()
        }
    })
}

/// What the window says when no book was named, in three parts. First
/// what happened.
pub const REFUSED: [&str; 2] = [
    "No book was named, so none is open and no ledger core was started.",
    "MinkaLedger opens a book only when it is told which. Close this window and start it with one of:",
];
/// Then the three ways to name a book, each with the book it opens.
pub const REFUSAL_WAYS: [(&str, &str); 3] = [
    ("minkaledger --db <file>", "that book"),
    ("MINKA_LEDGER_DB=<file> minkaledger", "the same, from the environment"),
    (
        "minkaledger --default-book",
        "the default book: $XDG_DATA_HOME/minka-ledger/book.db, which is \
         ~/.local/share/minka-ledger/book.db when that is unset",
    ),
];
/// Then what opening a book does to it, since opening is not only reading:
/// the core makes a file that is not there, and migrates a book of an
/// older schema to its own, after which an older build refuses that book
/// (`minka_ledger::Book`). The page says so of `--default-book` by name:
/// the default book is the one an older MinkaLedger that is started
/// plainly opens, so the one such a build is most likely still used on.
pub const REFUSAL_OPENING: [&str; 2] = [
    "A file that is not there is made as a new, empty book.",
    "A book made by an older MinkaLedger is brought up to this one's format when it is opened, and the older one then refuses it. --default-book does that to the default book.",
];

/// Before each way of naming a book, and the width of its command's
/// column: the longest command, 34 letters of 12 px monospace, is 245
/// wide. What a way opens is beside its command while it has this much
/// room there, and under it in a window too narrow for that.
const WAY_INDENT: f32 = 28.0;
const WAY_COMMAND_W: f32 = 296.0;
const WAY_OPENS_MIN: f32 = 220.0;

/// The page a window with no book is: what happened, and what to pass.
/// Every line wraps inside the box, whatever the window's width. The ways
/// are in monospace, in two columns: the command, and the book it opens.
fn refusal() -> Div {
    let said = |line: &'static str| ui_text(line, FONT_SIZE, TEXT).flex_none();
    boxed("NO BOOK NAMED")
        .children(REFUSED.map(said))
        .children(REFUSAL_WAYS.map(|(command, opens)| {
            div()
                .flex_none()
                .flex()
                .flex_row()
                .flex_wrap()
                .pl(WAY_INDENT)
                .child(
                    div()
                        .w(WAY_COMMAND_W)
                        .min_w(0.0_f32)
                        .child(small_mono(command, TEXT_MUTED)),
                )
                .child(
                    div()
                        .flex_grow(1.0_f32)
                        .flex_basis(WAY_OPENS_MIN)
                        .min_w(0.0_f32)
                        .child(small_mono(opens, TEXT_MUTED)),
                )
        }))
        .children(REFUSAL_OPENING.map(said))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::answered_by;
    use crate::core::tests::{CANNOT_OPEN, STARTED, Scratch, book, fake_program, scratch};
    use crate::shot::seed;
    use crate::state::tests::{FIRST, answered, over_a_stand_in};
    use crate::today::tests::{Hand, day};
    use anti_webui::app::headless::{filled, first_frame, spread};
    use anti_webui::core::Ui;
    use anti_webui::core::channel::pump;
    use anti_webui::core::event::{
        KeyEvent, Modifiers, PointerButton, ScrollPhase, ScrollSource, WindowEvent,
    };
    use anti_webui::core::geometry::{PointF, RectI, Scale, SizeI};
    use anti_webui::core::scene::{GlyphRun, Quad, Scene};
    use anti_webui::core::tree::{NodeKind, with_doc};
    use minka_ipc::child::News;
    use minka_ipc::fake::until;
    use minka_ledger::Book;
    use std::cell::{Cell, RefCell};
    use std::path::Path;
    use std::time::{Duration, Instant};

    thread_local! {
        /// When the last click was: each is a second after it, so that no
        /// two are a double click.
        static CLICKED_AT: Cell<u32> = const { Cell::new(0) };
    }

    /// Whether the button that says `label`, the one text that does in the
    /// window, is off.
    pub(crate) fn is_off(label: &str) -> bool {
        with_doc(|d| {
            let found: Vec<bool> = d
                .nodes
                .iter()
                .filter(|(_, node)| {
                    node.visible && matches!(&node.kind, NodeKind::Text(text) if text.text == label)
                })
                .map(|(id, _)| {
                    d.ancestors(id)
                        .into_iter()
                        .any(|a| d.get(a).is_some_and(|n| n.is_disabled()))
                })
                .collect();
            assert_eq!(found.len(), 1, "{label:?} shows {} times", found.len());
            found[0]
        })
    }

    /// The window on a `Ui` with no window and no GPU.
    pub(crate) struct Open {
        pub(crate) ui: Ui,
        scale: f64,
        pub(crate) state: AppState,
    }

    impl Open {
        /// What `view` builds, in a window of this many logical pixels.
        pub(crate) fn built(
            scale: f64,
            width: i32,
            height: i32,
            view: impl FnOnce() -> (AppState, Div) + 'static,
        ) -> Open {
            let made: Rc<Cell<Option<AppState>>> = Rc::default();
            let out = made.clone();
            let mut ui = Ui::new(move || {
                let (state, root) = view();
                out.set(Some(state));
                root
            });
            let size = SizeI::new(
                (width as f64 * scale).round() as i32,
                (height as f64 * scale).round() as i32,
            );
            first_frame(&mut ui, size, Scale::from_f64(scale));
            Open {
                ui,
                scale,
                state: made.get().expect("the root ran"),
            }
        }

        /// The window, at the first width and `height` high, over the state
        /// and its stand-in core that `stand_in` makes; what the stand-in
        /// writes down, which `stand_in` gives with the state, comes back
        /// with it.
        pub(crate) fn over<T: 'static>(
            height: i32,
            stand_in: impl FnOnce() -> (AppState, T) + 'static,
        ) -> (Open, T) {
            let made: Rc<RefCell<Option<T>>> = Rc::default();
            let out = made.clone();
            let mut o = Open::built(1.0, WIDTH, height, move || {
                install();
                let (state, kept) = stand_in();
                *out.borrow_mut() = Some(kept);
                (state, root(state))
            });
            o.sync();
            let kept = made.borrow_mut().take().expect("the root ran");
            (o, kept)
        }

        /// The window at its first size over the fake core process
        /// `program` runs, showing `panel`, once the core has answered the
        /// window's first requests.
        pub(crate) fn over_the_fake(program: std::process::Command, panel: Panel) -> Open {
            let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
                install();
                let state = AppState::new(Some(book()), day(2026, 12, 5));
                state.attach(Core::start_from(state.core, &book(), program));
                state.follow_book();
                state.open(panel);
                (state, root(state))
            });
            let state = o.state;
            until("the first answers", || {
                pump();
                state.loaded.with_untracked(answered)
            });
            o.sync();
            o
        }

        /// The window at its first size over a stand-in core that answers
        /// at once.
        pub(crate) fn over_a_stand_in(scale: f64) -> Open {
            Open::over_a_stand_in_at(scale, WIDTH)
        }

        /// The same in a window `width` logical pixels wide.
        pub(crate) fn over_a_stand_in_at(scale: f64, width: i32) -> Open {
            Open::built(scale, width, HEIGHT, move || {
                install();
                let (state, _) = over_a_stand_in();
                state.follow_book();
                (state, root(state))
            })
        }

        /// Every text the window shows now, which leaves out what a hidden
        /// panel holds, with where it is in physical pixels.
        pub(crate) fn texts(&mut self) -> Vec<(String, RectI)> {
            self.ui.update();
            with_doc(|d| {
                d.nodes
                    .iter()
                    .filter(|(_, node)| node.visible)
                    .filter_map(|(id, node)| match &node.kind {
                        NodeKind::Text(text) => Some((text.text.clone(), d.window_rect(id)?)),
                        _ => None,
                    })
                    .collect()
            })
        }

        /// Whether a text that says exactly `line` shows.
        pub(crate) fn says(&mut self, line: &str) -> bool {
            self.texts().iter().any(|(text, _)| text == line)
        }

        /// Where the one text that says `line` is.
        pub(crate) fn text(&mut self, line: &str) -> RectI {
            let found: Vec<RectI> = self
                .texts()
                .into_iter()
                .filter(|(text, _)| text == line)
                .map(|(_, rect)| rect)
                .collect();
            assert_eq!(found.len(), 1, "{line:?} shows {} times", found.len());
            found[0]
        }

        /// Clicks the middle of `rect`, which is in physical pixels.
        pub(crate) fn click(&mut self, rect: RectI) {
            let position = PointF::new(
                rect.x as f32 + rect.width as f32 / 2.0,
                rect.y as f32 + rect.height as f32 / 2.0,
            );
            self.ui.handle_event(WindowEvent::PointerMoved {
                position,
                modifiers: Modifiers::default(),
            });
            self.ui.update();
            let time = CLICKED_AT.with(|at| {
                at.set(at.get() + 1_000);
                at.get()
            });
            for pressed in [true, false] {
                self.ui.handle_event(WindowEvent::PointerButton {
                    position,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                    time,
                });
                self.ui.update();
            }
            // Away again, so nothing is drawn as under the pointer.
            self.ui.handle_event(WindowEvent::PointerMoved {
                position: PointF::new(1.0, 1.0),
                modifiers: Modifiers::default(),
            });
            self.ui.update();
        }

        /// The pointer moved over the middle of `rect`, which is in
        /// physical pixels, and left there.
        pub(crate) fn point_at(&mut self, rect: RectI) {
            self.ui.handle_event(WindowEvent::PointerMoved {
                position: PointF::new(
                    rect.x as f32 + rect.width as f32 / 2.0,
                    rect.y as f32 + rect.height as f32 / 2.0,
                ),
                modifiers: Modifiers::default(),
            });
            self.ui.update();
        }

        /// The pointer moved away, where [`Open::click`] leaves it.
        pub(crate) fn point_away(&mut self) {
            self.point_at(RectI::new(0, 0, 2, 2));
        }

        /// The wheel turned `notches` notches over the middle of `rect`,
        /// which is in physical pixels: what scrolls there moves its
        /// content up by a positive number, down by one below zero.
        pub(crate) fn wheel(&mut self, rect: RectI, notches: f32) {
            self.ui.handle_event(WindowEvent::Scroll {
                position: PointF::new(
                    rect.x as f32 + rect.width as f32 / 2.0,
                    rect.y as f32 + rect.height as f32 / 2.0,
                ),
                delta_x: 0.0,
                delta_y: notches,
                modifiers: Modifiers::default(),
                source: ScrollSource::Wheel,
                phase: ScrollPhase::Single,
                time: 0,
            });
            self.sync();
        }

        /// Lays the window out again, with the popups it asked for let go:
        /// no platform shows them here, and what they hold works by the
        /// keys alone.
        pub(crate) fn sync(&mut self) {
            self.ui.update();
            drop(self.ui.take_requests());
            self.ui.update();
        }

        /// A key pressed and let go, held with `modifiers`, to what has the
        /// keys.
        pub(crate) fn key(&mut self, named: NamedKey, modifiers: Modifiers) {
            for pressed in [true, false] {
                self.ui.handle_event(WindowEvent::Key(KeyEvent {
                    key: Key::Named(named),
                    text: None,
                    modifiers,
                    pressed,
                    repeat: false,
                }));
            }
            self.sync();
        }

        /// `text` typed into what has the keys, a key at a time.
        pub(crate) fn type_in(&mut self, text: &str) {
            for c in text.chars() {
                for pressed in [true, false] {
                    self.ui.handle_event(WindowEvent::Key(KeyEvent {
                        key: Key::Character(c.to_string()),
                        text: pressed.then(|| c.to_string()),
                        modifiers: Modifiers::default(),
                        pressed,
                        repeat: false,
                    }));
                }
                self.sync();
            }
        }

        /// Clicks the one text that says exactly `line`.
        pub(crate) fn click_on(&mut self, line: &str) {
            let at = self.text(line);
            self.click(at);
            self.sync();
        }

        /// A frame long after everything that moves has stopped.
        pub(crate) fn settled(&mut self) -> Scene {
            let mut now = Instant::now();
            for _ in 0..3 {
                now += Duration::from_secs(2);
                self.ui.animate(now);
                self.ui.update();
            }
            self.ui.paint(now)
        }

        /// The colour the text at `rect` is drawn in, in a settled frame.
        pub(crate) fn drawn_in(&mut self, rect: RectI) -> Color {
            let scene = self.settled();
            let inside: Vec<Color> = runs_in(&scene, rect)
                .into_iter()
                .map(|run| run.color)
                .collect();
            // A text that wraps is a run to a line, all of one colour.
            assert!(!inside.is_empty(), "nothing is drawn in {rect:?}");
            assert!(inside.iter().all(|c| *c == inside[0]), "{inside:?}");
            inside[0]
        }

        /// The size, in physical pixels, the text at `rect` is drawn at, in
        /// a settled frame.
        pub(crate) fn sized(&mut self, rect: RectI) -> f32 {
            let scene = self.settled();
            let sizes: Vec<f32> = runs_in(&scene, rect).into_iter().map(|run| run.size).collect();
            assert!(!sizes.is_empty(), "nothing is drawn in {rect:?}");
            assert!(sizes.iter().all(|size| *size == sizes[0]), "{sizes:?}");
            sizes[0]
        }

        /// Where the text that says `line` is in a panel, under the header,
        /// whose error line may say it too: the lowest that says it.
        pub(crate) fn in_the_panel(&mut self, line: &str) -> RectI {
            self.texts()
                .into_iter()
                .filter(|(text, _)| text == line)
                .map(|(_, rect)| rect)
                .max_by_key(|rect| rect.y)
                .unwrap_or_else(|| panic!("{line:?} does not show"))
        }

        /// Where the one text `text` is that is on the line of the one text
        /// `anchor`: their middles at one height, give or take a few pixels.
        pub(crate) fn on_the_line_of(&mut self, anchor: &str, text: &str) -> RectI {
            let at = self.text(anchor);
            let middle = |r: &RectI| r.y + r.height / 2;
            let found: Vec<RectI> = self
                .texts()
                .into_iter()
                .filter(|(said, r)| said == text && (middle(r) - middle(&at)).abs() <= 4)
                .map(|(_, r)| r)
                .collect();
            assert_eq!(found.len(), 1, "{text:?} beside {anchor:?}: {found:?}");
            found[0]
        }

        /// Clicks the text `text` on the line of the text `anchor`, as a
        /// row's own button is clicked.
        pub(crate) fn click_beside(&mut self, anchor: &str, text: &str) {
            let at = self.on_the_line_of(anchor, text);
            self.click(at);
            self.sync();
        }

        /// Lets the snackbars shown and waiting go, each after its time:
        /// they show one at a time.
        pub(crate) fn snackbars_go(&mut self) {
            for _ in 0..8 {
                self.ui.tick(Instant::now() + Duration::from_secs(5));
                self.settled();
            }
        }

        /// The window at scale 1, `height` high, over the throwaway book
        /// `t`, read in this process (`core::answered_by`), as of
        /// 5/12/2026, showing `panel`.
        pub(crate) fn over_a_book(t: &Throwaway, height: i32, panel: Panel) -> Open {
            let answering = t.book.clone();
            let mut o = Open::built(1.0, WIDTH, height, move || {
                install();
                let state = AppState::new(Some(book()), day(2026, 12, 5));
                state.attach(Core::local(state.core, move |method, params| {
                    answered_by(&mut answering.borrow_mut(), method, params)
                }));
                state.follow_book();
                state.open(panel);
                (state, root(state))
            });
            o.sync();
            o
        }

        fn logical(&self, physical: i32) -> f64 {
            physical as f64 / self.scale
        }
    }

    // The boxes of a scene and of the layers in it, where they are in the
    // window, and the same for runs of text, each with where its first glyph
    // starts (`runs`): the toolkit's, which the other tests take from here.
    pub(crate) use anti_webui::app::headless::{first_glyphs as runs, quads};

    /// The runs of the text at `rect`: those that start in it, one to a
    /// line of the text.
    fn runs_in(scene: &Scene, rect: RectI) -> Vec<GlyphRun> {
        runs(scene)
            .into_iter()
            .filter(|(_, x, y)| {
                *x >= rect.x as f32 - 1.0
                    && *x < (rect.x + rect.width) as f32
                    && *y >= rect.y as f32
                    && *y <= (rect.y + rect.height) as f32
            })
            .map(|(run, _, _)| run)
            .collect()
    }

    /// How high md3e's tabs are in the compact size (anti-webui-md3e's
    /// components/tabs.rs:84-89).
    const TABS_H: i32 = 36;

    /// The window with no book named, `width` logical pixels wide.
    fn refused(scale: f64, width: i32) -> Open {
        let clock = Hand::at(day(2026, 12, 5)).clock();
        Open::built(scale, width, HEIGHT, move || {
            window(Rail::Refused, clock, |_, _| {
                panic!("a core would have been started")
            })
        })
    }

    /// The boxes filled with a token's colour.
    fn of(scene: &Scene, hex: u32) -> Vec<RectI> {
        filled(scene, color(hex))
    }

    /// A token's colour as a frame draws it.
    pub(crate) fn token(hex: u32) -> Color {
        color(hex).snapped()
    }

    /// A key pressed alone, and with Ctrl held.
    pub(crate) const NONE: Modifiers = Modifiers {
        shift: false,
        ctrl: false,
        alt: false,
        logo: false,
    };
    pub(crate) const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };

    /// A throwaway book, seeded as the pictures' is (`shot::seed`), in a
    /// directory of its own, which goes with it: the one kind of book a
    /// test writes to.
    pub(crate) struct Throwaway {
        pub(crate) book: Rc<RefCell<Book>>,
        pub(crate) dir: Scratch,
    }

    impl Throwaway {
        /// The book, in a directory named after `name`.
        pub(crate) fn seeded(name: &str) -> Throwaway {
            let dir = scratch(name);
            let mut book = Book::open(dir.0.join("book.db").to_str().unwrap()).unwrap();
            seed(&mut book).unwrap();
            Throwaway {
                book: Rc::new(RefCell::new(book)),
                dir,
            }
        }

        /// What the book answers to `method`, asked behind the window's
        /// back.
        pub(crate) fn call(&self, method: &str, params: serde_json::Value) -> serde_json::Value {
            self.book.borrow_mut().call(method, params).unwrap()
        }
    }

    #[test]
    fn with_no_book_the_window_says_so_starts_no_core_and_has_no_navigation() {
        let hand = Hand::at(day(2026, 12, 5));
        let clock = hand.clock();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            window(Rail::Refused, clock, |_, _| {
                panic!("a core would have been started")
            })
        });
        assert_eq!(STARTED.with(Cell::get), 0);
        assert_eq!(o.state.book(), None);
        assert_eq!(o.state.core.state.get_untracked(), State::None);
        // The header: the name, no book, no core, and no error. "no book"
        // stands alone: there is no book for a "book" before it to name.
        assert!(o.says(TITLE));
        assert!(o.says("no book"));
        assert!(!o.says("book"));
        assert_eq!(o.text("no book").x, MARGIN as i32);
        assert!(o.says("no core"));
        assert_eq!(o.state.core.error.get_untracked(), "");
        // The page: what happened, the three ways to name a book, and
        // what opening one does to it.
        assert!(o.says("NO BOOK NAMED"));
        for line in REFUSED.into_iter().chain(REFUSAL_OPENING) {
            assert!(o.says(line), "{line}");
        }
        for (way, (command, opens)) in ["--db <file>", "MINKA_LEDGER_DB=<file>", "--default-book"]
            .into_iter()
            .zip(REFUSAL_WAYS)
        {
            assert!(command.contains(way), "{way}");
            assert!(o.says(command), "{command}");
            assert!(o.says(opens), "{opens}");
        }
        // Of an older book, in words that name the flag it matters for.
        let older = REFUSAL_OPENING[1];
        assert!(older.contains("brought up to this one's format"), "{older}");
        assert!(older.contains("the older one then refuses it"), "{older}");
        assert!(older.contains("--default-book"), "{older}");
        // No navigation and no panel: nothing to go to without a book.
        for to in Destination::ALL {
            assert!(!o.says(to.label()), "{}", to.label());
        }
        assert!(!o.says("ACCOUNTS"));
        // Nothing was asked of a core that is not there, and nothing is
        // when the date turns.
        assert_eq!(o.state.loaded.get_untracked(), Default::default());
        hand.set(day(2026, 12, 6));
        o.ui.tick(Instant::now() + Duration::from_secs(61));
        assert_eq!(o.state.today.get_untracked(), day(2026, 12, 6));
        assert_eq!(STARTED.with(Cell::get), 0);
    }

    #[test]
    fn with_a_book_the_window_starts_one_core_on_it_and_asks_the_qmls_first_requests() {
        let scratch = Scratch::new("window");
        let program = fake_program(&scratch);
        let hand = Hand::at(day(2026, 12, 5));
        let clock = hand.clock();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            window(Rail::Book(book()), clock, move |status, book| {
                Core::start_from(status, book, program)
            })
        });
        assert_eq!(STARTED.with(Cell::get), 1);
        assert_eq!(o.state.core.state.get_untracked(), State::Up);
        until("the core's six answers", || {
            pump();
            o.state.loaded.with_untracked(answered)
        });
        // The fake was started with --db and the book's path, and nothing
        // else, and was asked the six in the QML's order.
        let lines = |file: &str| -> Vec<String> {
            std::fs::read_to_string(scratch.0.join(file))
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(lines("args"), ["--db", "/try/minka-ledger/book.db"]);
        assert_eq!(lines("methods"), FIRST);
        assert_eq!(lines("starts"), ["started"]);
        // The header shows the book and that its core runs.
        assert!(o.says("/try/minka-ledger"));
        assert!(o.says("/book.db"));
        assert!(o.says("core up"));
        assert!(!o.says("no book"));
        // The overview shows, as of the clock's day.
        for heading in ["ACCOUNTS", "BALANCE", "UPCOMING"] {
            assert!(o.says(heading), "{heading}");
        }
        assert!(o.says("5/12/2025  to  5/12/2027"));
        assert_eq!(STARTED.with(Cell::get), 1, "one core");
    }

    #[test]
    fn the_header_is_the_name_the_book_and_the_cores_state() {
        let mut o = Open::over_a_stand_in(1.0);
        // The name starts at the margin, and the state ends at the other.
        let name = o.text(TITLE);
        assert_eq!(name.x, MARGIN as i32);
        assert!(name.y >= MARGIN as i32 && name.y + name.height <= (MARGIN + HEADER_ROW_H) as i32);
        let state = o.text("core up");
        assert_eq!(state.x + state.width, WIDTH - MARGIN as i32);
        // Under them the book: its directory, then its name.
        let label = o.text("book");
        assert_eq!(label.x, MARGIN as i32);
        assert!(label.y >= (MARGIN + HEADER_ROW_H) as i32, "{label:?}");
        let directory = o.text("/try/minka-ledger");
        let file = o.text("/book.db");
        assert_eq!(directory.y, label.y);
        assert_eq!(file.x, directory.x + directory.width, "the name follows");
        // No error, so its line takes no room: the tabs start a gap under
        // the book's line, and a panel a gap under them.
        o.state.open(Panel::Graph);
        let book_end = label.y + label.height;
        let panel_top = quads(&o.settled())
            .into_iter()
            .filter(|q| q.background == token(SURFACE) && q.rect.width > 500)
            .map(|q| q.rect.y)
            .min();
        assert_eq!(panel_top, Some(book_end + GAP as i32 + TABS_H + GAP as i32));
        // In the tokens: the name `text`, the state `textFaint`, the path
        // `textMuted`.
        assert_eq!(o.drawn_in(name), token(TEXT));
        assert_eq!(o.drawn_in(state), token(TEXT_FAINT));
        assert_eq!(o.drawn_in(file), token(TEXT_MUTED));
    }

    #[test]
    fn a_refusal_and_the_cores_end_show_in_the_header_in_amber() {
        let mut o = Open::over_a_stand_in(1.0);
        let before = o.text("ACCOUNTS").y;
        // A refused write: the header says why, and the panel is a line
        // lower.
        o.state.write(
            "account.create",
            serde_json::json!({ "name": "Opening balances" }),
            |_| {},
        );
        let said = "Opening balances is the book's own name";
        let line = o.text(said);
        assert_eq!(line.x, MARGIN as i32);
        assert_eq!(o.drawn_in(line), token(WARN_AMBER));
        assert!(o.text("ACCOUNTS").y > before);
        // A request that is answered clears it.
        o.state.request("account.list", serde_json::json!({}), |_| {});
        assert!(!o.says(said));
        assert_eq!(o.text("ACCOUNTS").y, before);

        // The core ends: "core down" in amber, where the QML's was red
        // (shell.qml:518-523), and the error line in amber with the last
        // thing it wrote, as its last note.
        o.state.core.told(News::Stderr(CANNOT_OPEN.into()));
        o.state.core.told(News::Exited);
        assert!(!o.says("core up"));
        let down = o.text("core down");
        assert_eq!(o.drawn_in(down), token(WARN_AMBER));
        let end = format!("ledger core exited; its last note: {CANNOT_OPEN}");
        let line = o.text(&end);
        assert_eq!(o.drawn_in(line), token(WARN_AMBER));
        // It is longer than the window is wide, so it wraps inside it.
        assert!(line.width <= WIDTH - 2 * MARGIN as i32, "{line:?}");
    }

    #[test]
    fn a_path_too_long_for_the_window_keeps_its_name_and_its_directory_is_cut() {
        let deep = "/home/somebody/.cache/minka-ledger/a-directory-with-a-long-name/and-another-one-inside-it/try.db";
        let (directory, name) = parts_of(deep);
        assert_eq!(name, "/try.db");
        assert!(directory.ends_with("/and-another-one-inside-it"));
        assert_eq!(format!("{directory}{name}"), deep);
        let view = move || {
            install();
            let path = BookPath::of(Path::new(deep), || unreachable!()).unwrap();
            let state = AppState::new(Some(path), day(2026, 12, 5));
            (state, root(state))
        };
        // Wide enough: all of it shows, uncut.
        let mut wide = Open::built(1.0, WIDTH, HEIGHT, view);
        let whole = wide.text(directory);
        let file = wide.text(name);
        assert!(file.x + file.width <= WIDTH - MARGIN as i32);
        // Too narrow: the name is whole and ends inside the window, and
        // the directory has given way.
        let mut narrow = Open::built(1.0, 420, HEIGHT, view);
        let cut = narrow.text(directory);
        let kept = narrow.text(name);
        assert_eq!(kept.width, file.width);
        assert!(kept.x + kept.width <= 420 - MARGIN as i32, "{kept:?}");
        assert!(cut.width < whole.width, "{cut:?} and {whole:?}");
        assert_eq!(kept.x, cut.x + cut.width);
        // The directory's run ends in the mark, and has fewer letters.
        let scene = narrow.settled();
        let glyphs = |scene: &Scene, rect: RectI| -> usize {
            runs(scene)
                .iter()
                .filter(|(_, _, y)| *y >= rect.y as f32 && *y <= (rect.y + rect.height) as f32)
                .map(|(run, _, _)| run.glyphs.len())
                .sum()
        };
        let all = wide.settled();
        assert!(glyphs(&scene, cut) < glyphs(&all, whole));
    }

    #[test]
    fn the_parts_of_a_path_are_its_directory_and_its_name() {
        // The slash is the name's.
        assert_eq!(parts_of("/a/b/book.db"), ("/a/b", "/book.db"));
        assert_eq!(parts_of("/book.db"), ("", "/book.db"));
        assert_eq!(parts_of("book.db"), ("", "book.db"));
        assert_eq!(parts_of("/a/b/"), ("/a/b", "/"));
    }

    /// What a panel is headed with: its title, or the overview's three
    /// parts' names (shell.qml:552, :783, :1046).
    fn headings(panel: Panel) -> Vec<&'static str> {
        match panel {
            Panel::Overview => vec!["ACCOUNTS", "BALANCE", "UPCOMING"],
            _ => vec![panel.title()],
        }
    }

    #[test]
    fn each_panel_shows_its_title_and_no_other() {
        let mut o = Open::over_a_stand_in(1.0);
        for panel in Panel::ALL {
            o.state.open(panel);
            let shown = o.texts();
            for other in Panel::ALL {
                for heading in headings(other) {
                    let count = shown.iter().filter(|(text, _)| text == heading).count();
                    assert_eq!(
                        count,
                        usize::from(other == panel),
                        "{heading} of {other:?} while {panel:?} shows"
                    );
                }
            }
            // The panel is under the header: a box with its title 12 inside
            // its line, or the overview, whose ACCOUNTS starts 10 in from
            // its box's edge (shell.qml:546).
            let (heading, inset) = match panel {
                Panel::Overview => ("ACCOUNTS", overview::INSIDE),
                _ => (panel.title(), 1.0 + PANEL_MARGIN),
            };
            let title = o.text(heading);
            assert_eq!(title.x, (MARGIN + inset) as i32, "{panel:?}");
            // A hypothetical payment's form is headed in `purple`
            // (modules/SeriesForm.qml:322), and emptying the book in
            // `warnAmber` (Sophie's pick, 8/12/2026).
            let colour = match panel {
                Panel::Series(SeriesFrom::Scenario) => PURPLE,
                Panel::Danger => WARN_AMBER,
                _ => TEXT_MUTED,
            };
            assert_eq!(o.drawn_in(title), token(colour), "{panel:?}");
        }
        // The overview's title is no heading of it: the QML's overview has
        // none.
        o.state.open(Panel::Overview);
        assert!(!o.says(Panel::Overview.title()));
        // The box: `surface` with a line of `line`, to the window's margin.
        o.state.open(Panel::Graph);
        let scene = o.settled();
        let boxes: Vec<Quad> = quads(&scene)
            .into_iter()
            .filter(|q| q.background == token(SURFACE) && q.rect.width > 500)
            .collect();
        assert_eq!(boxes.len(), 1, "{boxes:?}");
        assert_eq!(boxes[0].border_widths, [1; 4]);
        assert_eq!(boxes[0].border_color, token(LINE));
        assert_eq!(boxes[0].radii, [PANEL_RADIUS; 4]);
        assert_eq!(boxes[0].rect.x, MARGIN as i32);
        assert_eq!(boxes[0].rect.width, WIDTH - 2 * MARGIN as i32);
        assert_eq!(boxes[0].rect.y + boxes[0].rect.height, HEIGHT - MARGIN as i32);
    }

    #[test]
    fn what_is_monospace_in_the_qml_is_monospace_here_and_the_rest_is_roboto_flex() {
        let mut o = Open::over_a_stand_in(1.0);
        // A refused write, so the header's error line shows.
        let error = "Opening balances is the book's own name";
        o.state.write(
            "account.create",
            serde_json::json!({ "name": "Opening balances" }),
            |_| {},
        );
        let scene = o.settled();
        let run_of = |o: &mut Open, line: &str| -> GlyphRun {
            let mut found = runs_in(&scene, o.text(line));
            assert_eq!(found.len(), 1, "{line:?} is {} runs", found.len());
            found.remove(0)
        };
        // The two fonts, each from a text long enough to tell by how its
        // letters are set. In monospace every letter is as wide as the
        // next (positions are not rounded, so the steps differ by a hair).
        // The label of an md3e tab is md3e's own Roboto Flex, whose letters
        // differ by pixels.
        let mono = run_of(&mut o, "core up");
        assert!(spread(&mono) < 0.05, "{}", spread(&mono));
        let flex = run_of(&mut o, "+ payment");
        assert!(spread(&flex) > 1.0, "{}", spread(&flex));
        assert!(mono.font != flex.font);
        // Monospace in the QML: the core's state and the error line
        // (shell.qml:518-523, :432-438), both 12 px. And what the QML does
        // not have: the book's line, path and all, and the overview's
        // stand-in.
        for line in ["core up", error, "book", "/try/minka-ledger", "/book.db"] {
            let run = run_of(&mut o, line);
            assert!(run.font == mono.font, "{line:?} is not in the monospace font");
            assert_eq!(run.size, 12.0, "{line:?}");
        }
        // And BALANCE's dates, 11 px (shell.qml:798-801).
        let range = "5/12/2025  to  5/12/2027";
        let run = run_of(&mut o, range);
        assert!(run.font == mono.font);
        assert_eq!(run.size, 11.0);
        for line in [error, "/try/minka-ledger", range] {
            let run = run_of(&mut o, line);
            assert!(spread(&run) < 0.05, "{line:?}: {}", spread(&run));
        }
        // Roboto Flex: the name, 17 px (shell.qml:425-430), the overview's
        // parts' names, 11 px (shell.qml:551-556), and every tab's label, in
        // md3e's compact label style, 13 px (anti-webui-md3e's
        // typography.rs:35).
        for (line, size) in [(TITLE, 17.0), ("ACCOUNTS", 11.0), ("UPCOMING", 11.0)]
            .into_iter()
            .chain(Destination::ALL.map(|to| (to.label(), 13.0)))
        {
            let run = run_of(&mut o, line);
            assert!(run.font == flex.font, "{line:?} is not in Roboto Flex");
            assert_eq!(run.size, size, "{line:?}");
        }
        let name = run_of(&mut o, TITLE);
        assert!(spread(&name) > 1.0, "{}", spread(&name));
    }

    #[test]
    fn the_refusal_page_wraps_inside_its_box_and_has_two_columns_while_there_is_room() {
        let ways = REFUSAL_WAYS.iter().flat_map(|(command, opens)| [*command, *opens]);
        let lines: Vec<&str> = ["NO BOOK NAMED"]
            .into_iter()
            .chain(REFUSED)
            .chain(ways)
            .chain(REFUSAL_OPENING)
            .collect();
        // The first size at both scales, and three narrower windows.
        for (scale, width) in [(1.0, WIDTH), (1.25, WIDTH), (1.0, 520), (1.0, 420), (1.0, 300)] {
            let mut o = refused(scale, width);
            let px = |logical: f32| (logical as f64 * scale).round() as i32;
            let scene = o.settled();
            let boxes: Vec<Quad> = quads(&scene)
                .into_iter()
                .filter(|q| q.background == token(SURFACE))
                .collect();
            assert_eq!(boxes.len(), 1, "{boxes:?}");
            assert_eq!(boxes[0].radii, [PANEL_RADIUS * scale as f32; 4]);
            // What the box has room for: inside its line and its margin.
            // A pixel either way where the scale is not whole: each edge
            // is rounded for itself.
            let page = boxes[0].rect;
            let inset = px(1.0 + PANEL_MARGIN);
            let slack = if scale == 1.0 { 0 } else { 1 };
            let (left, right) = (page.x + inset - slack, page.x + page.width - inset + slack);
            let bottom = page.y + page.height - inset + slack;
            let near = |a: i32, b: i32| (a - b).abs() <= slack;
            for line in &lines {
                let at = o.text(line);
                assert!(
                    at.x >= left && at.x + at.width <= right && at.y + at.height <= bottom,
                    "{width} wide at {scale}: {line:?} is at {at:?}, outside {left}..{right}"
                );
                // And every line of it ends there: one that did not wrap
                // would have its last letter past the edge.
                let runs = runs_in(&scene, at);
                assert!(!runs.is_empty(), "{line:?} is not drawn");
                for run in runs {
                    let last = run.glyphs.last().expect("a letter").x;
                    assert!(
                        last <= right as f32,
                        "{width} wide at {scale}: a letter of {line:?} is at {last}, past {right}"
                    );
                }
            }
            // The ways are monospace and the rest Roboto Flex, as the
            // header's "no core" and name are.
            let font_of = |o: &mut Open, line: &str| runs_in(&scene, o.text(line)).remove(0).font;
            let (mono, flex) = (font_of(&mut o, "no core"), font_of(&mut o, TITLE));
            assert!(mono != flex);
            for (command, opens) in REFUSAL_WAYS {
                assert!(font_of(&mut o, command) == mono, "{command}");
                assert!(font_of(&mut o, opens) == mono, "{opens}");
            }
            for line in REFUSED.into_iter().chain(REFUSAL_OPENING) {
                assert!(font_of(&mut o, line) == flex, "{line}");
            }
            // Two columns: every command starts at one place, 28 in, and
            // what it opens at another, the same for the three. Beside
            // its command while the window has the room, which the first
            // size has, and under it when not.
            let beside = width == WIDTH;
            let title = o.text("NO BOOK NAMED");
            let first = (o.text(REFUSAL_WAYS[0].0), o.text(REFUSAL_WAYS[0].1));
            for (command, opens) in REFUSAL_WAYS {
                let (command, opens) = (o.text(command), o.text(opens));
                let places = format!("{width} wide at {scale}: {command:?} and {opens:?}");
                assert!(near(command.x, title.x + px(WAY_INDENT)), "{places}");
                assert_eq!(command.x, first.0.x, "{places}");
                assert_eq!(opens.x, first.1.x, "{places}");
                if beside {
                    assert_eq!(opens.y, command.y, "{places}");
                    assert!(near(opens.x, command.x + px(WAY_COMMAND_W)), "{places}");
                    // The command is on one line of its column.
                    assert_eq!(command.height, first.0.height, "{places}");
                } else {
                    assert_eq!(opens.y, command.y + command.height, "{places}");
                    assert_eq!(opens.x, command.x, "{places}");
                }
            }
        }
    }

    #[test]
    fn the_tabs_are_the_overview_and_the_eight_and_the_one_that_shows_is_red() {
        let mut o = Open::over_a_stand_in(1.0);
        // Nine of one width across the window inside its margins, under
        // the header.
        let book = o.text("book");
        let mut at = MARGIN as i32;
        for to in Destination::ALL {
            let label = o.text(to.label());
            assert!(label.x >= at, "{}", to.label());
            assert!(label.y > book.y + book.height, "under the header");
            at = label.x + label.width;
        }
        assert!(at <= WIDTH - MARGIN as i32);
        // The strip they are in is md3e's compact one, 36 high: a gap
        // under the header, from margin to margin, with the labels inside
        // it and the panel a gap under it.
        let strip = RectI::new(
            MARGIN as i32,
            book.y + book.height + GAP as i32,
            WIDTH - 2 * MARGIN as i32,
            36,
        );
        let scene = o.settled();
        let strips: Vec<RectI> = of(&scene, GROUND)
            .into_iter()
            .filter(|r| r.height != HEIGHT)
            .collect();
        assert_eq!(strips, [strip]);
        for to in Destination::ALL {
            let label = o.text(to.label());
            assert!(
                label.y > strip.y && label.y + label.height < strip.y + strip.height,
                "{} at {label:?}",
                to.label()
            );
        }
        // The overview starts a gap under them: ACCOUNTS' box.
        let accounts: Vec<RectI> = of(&scene, SURFACE)
            .into_iter()
            .filter(|r| r.width == overview::ACCOUNTS_W as i32)
            .collect();
        assert_eq!(accounts.len(), 1, "{accounts:?}");
        assert_eq!(accounts[0].y, strip.y + strip.height + GAP as i32);
        // The overview shows: its label is `red`, the others `textMuted`.
        let label = o.text("overview");
        assert_eq!(o.drawn_in(label), token(RED));
        let label = o.text("graph");
        assert_eq!(o.drawn_in(label), token(TEXT_MUTED));
        // A click on a tab shows its panel.
        let graph = o.text("graph");
        o.click(graph);
        assert_eq!(o.state.panel.get_untracked(), Panel::Graph);
        assert!(o.says("GRAPH"));
        let label = o.text("graph");
        assert_eq!(o.drawn_in(label), token(RED));
        let label = o.text("overview");
        assert_eq!(o.drawn_in(label), token(TEXT_MUTED));
        // And the bar under it is `red`: 3 high, under that tab.
        let scene = o.settled();
        let bars: Vec<RectI> = of(&scene, RED).into_iter().filter(|r| r.height == 3).collect();
        assert_eq!(bars.len(), 1, "{bars:?}");
        let graph = o.text("graph");
        let middle = |rect: RectI| rect.x + rect.width / 2;
        assert!(
            (middle(bars[0]) - middle(graph)).abs() <= 2,
            "{:?} is not under {graph:?}",
            bars[0]
        );
        // Back to the overview by its tab.
        let overview = o.text("overview");
        o.click(overview);
        assert_eq!(o.state.panel.get_untracked(), Panel::Overview);
    }

    /// What the tabs take of the window at its first size, at scales 1 and
    /// 1.25: nine of one width, each wider than its label with md3e's 16
    /// either side. The numbers are printed for whoever runs this test with
    /// `--nocapture`.
    #[test]
    fn the_tabs_fit_the_window_at_its_first_size() {
        for scale in [1.0, 1.25] {
            let edge = (WIDTH as f64 * scale).round() as i32;
            let margin = (MARGIN as f64 * scale).round() as i32;
            let mut o = Open::over_a_stand_in(scale);
            let tab_width = (edge - 2 * margin) as f64 / 9.0;
            let mut tightest = f64::MAX;
            for to in Destination::ALL {
                let label = o.text(to.label());
                assert!(
                    label.width as f64 <= tab_width,
                    "{} is wider than its tab",
                    to.label()
                );
                // md3e keeps 16 either side of a tab's label, while there
                // is room for them.
                tightest = tightest.min(tab_width - label.width as f64 - 32.0 * scale);
            }
            assert!(tightest >= 0.0, "at {scale}: {tightest}");
            let panel_top = o.text("ACCOUNTS").y;
            println!(
                "tabs at {scale}: nine tabs of {:.1}, the tightest label has {:.1} to spare \
                 beyond its 16 a side, first panel title at {:.1}",
                tab_width / scale,
                tightest / scale,
                o.logical(panel_top),
            );
        }
    }

    /// The panels that light a tab whose own panel they are not, each with
    /// the tab it lights and that tab's own panel.
    const LIGHTING: [(Panel, Destination, Panel); 5] = [
        // Reached from the overview, and back to it (shell.qml:927, :935).
        (Panel::Accounts, Destination::Overview, Panel::Overview),
        (Panel::Currencies, Destination::Overview, Panel::Overview),
        (Panel::Danger, Destination::Overview, Panel::Overview),
        // The form for a new recurring payment, opened from the rules
        // (shell.qml:448) or from a scenario.
        (
            Panel::Series(SeriesFrom::Rules),
            Destination::Rules,
            Panel::Rules,
        ),
        (
            Panel::Series(SeriesFrom::Scenario),
            Destination::Scenarios,
            Panel::Scenarios,
        ),
    ];

    #[test]
    fn a_click_on_the_lit_tab_leads_back_from_a_panel_that_lights_it_and_on_its_own_does_nothing() {
        let mut o = Open::over_a_stand_in(1.0);
        // How many times the panel that shows has been set.
        let changes = Rc::new(Cell::new(0));
        let counted = changes.clone();
        let panel = o.state.panel;
        effect(move || {
            panel.get();
            counted.set(counted.get() + 1);
        });
        for (from, lit, back) in LIGHTING {
            o.state.open(from);
            assert!(o.says(from.title()), "{from:?}");
            // The tab it lights is the chosen one, in red.
            let label = o.text(lit.label());
            assert_eq!(o.drawn_in(label), token(RED), "{from:?}");
            // A click on it: the tab's own panel, and the same tab chosen.
            o.click(label);
            assert_eq!(o.state.panel.get_untracked(), back, "{from:?}");
            for heading in headings(back) {
                assert!(o.says(heading), "{from:?}: {heading}");
            }
            assert!(!o.says(from.title()), "{from:?}");
            let label = o.text(lit.label());
            assert_eq!(o.drawn_in(label), token(RED), "{from:?}");
            // Again, on its own panel: the panel is not set again.
            let before = changes.get();
            o.click(label);
            assert_eq!(o.state.panel.get_untracked(), back, "{from:?}");
            assert_eq!(changes.get(), before, "{from:?}");
        }
        // The same on the own panel of every destination.
        for to in Destination::ALL {
            o.state.open(to.panel());
            let before = changes.get();
            let label = o.text(to.label());
            o.click(label);
            assert_eq!(o.state.panel.get_untracked(), to.panel(), "{to:?}");
            assert_eq!(changes.get(), before, "{to:?}");
        }
    }

    /// Where the labels of the tabs are, left to right, with the runs of
    /// text that start in each, in a settled frame.
    fn labels(o: &mut Open) -> Vec<(RectI, Vec<GlyphRun>)> {
        let scene = o.settled();
        Destination::ALL
            .into_iter()
            .map(|to| {
                let at = o.text(to.label());
                (at, runs_in(&scene, at))
            })
            .collect()
    }

    /// Whether the labels are each as wide and as high as `whole` has
    /// them, one run each with as many glyphs and no other label's run
    /// starting in it, and each at least md3e's 16 and 16 from the one
    /// before, at `scale`: whole, and not squeezed together. Why not, if
    /// not.
    fn uncut(
        labels: &[(RectI, Vec<GlyphRun>)],
        whole: &[(RectI, Vec<GlyphRun>)],
        scale: f64,
    ) -> Result<(), String> {
        let glyphs =
            |runs: &[GlyphRun]| runs.iter().map(|run| run.glyphs.len()).collect::<Vec<_>>();
        let least = (2.0 * TAB_SIDE as f64 * scale).floor() as i32;
        let mut end = None;
        for (to, ((at, runs), (first, wanted))) in
            Destination::ALL.into_iter().zip(labels.iter().zip(whole))
        {
            let label = to.label();
            if (at.width, at.height) != (first.width, first.height) {
                return Err(format!("{label} is {at:?}, not as {first:?}"));
            }
            if glyphs(runs) != glyphs(wanted) {
                return Err(format!(
                    "{label} is runs of {:?}, not {:?}",
                    glyphs(runs),
                    glyphs(wanted)
                ));
            }
            if let Some(end) = end
                && at.x - end < least
            {
                return Err(format!(
                    "{label} at {at:?} is {} after the label before",
                    at.x - end
                ));
            }
            end = Some(at.x + at.width);
        }
        Ok(())
    }

    #[test]
    fn in_a_window_too_narrow_for_tabs_of_one_width_the_tabs_scroll_and_keep_their_labels_whole() {
        for scale in [1.0, 1.25] {
            let px = |logical: f64| logical * scale;
            // At the first size each label is one run, with its room.
            let mut wide = Open::over_a_stand_in(scale);
            let whole = labels(&mut wide);
            assert!(whole.iter().all(|(_, runs)| runs.len() == 1), "at {scale}");
            assert_eq!(uncut(&whole, &whole, scale), Ok(()), "at {scale}");
            // md3e's bar is 3 high, to the whole pixels it touches.
            let thin = px(3.0).floor() as i32..=px(3.0).ceil() as i32;
            for width in [700, 500] {
                let mut o = Open::over_a_stand_in_at(scale, width);
                // The strip, from margin to margin, to the whole pixels it
                // touches.
                let strip = (
                    px(MARGIN as f64).floor() as i32,
                    px((width - MARGIN as i32) as f64).ceil() as i32,
                );
                // Each tab chosen in turn, from the first to the last and
                // back.
                for chosen in Destination::ALL
                    .into_iter()
                    .chain(Destination::ALL.into_iter().rev())
                {
                    o.state.show(chosen);
                    let place = format!("{width} wide at {scale}, {chosen:?} chosen");
                    let now = labels(&mut o);
                    assert_eq!(uncut(&now, &whole, scale), Ok(()), "{place}");
                    // The chosen tab is in view: its label, and the bar
                    // under it, inside the strip.
                    let label = o.text(chosen.label());
                    assert!(
                        label.x >= strip.0 && label.x + label.width <= strip.1,
                        "{place}: {label:?}"
                    );
                    let scene = o.settled();
                    let bars: Vec<RectI> = of(&scene, RED)
                        .into_iter()
                        .filter(|r| thin.contains(&r.height))
                        .collect();
                    assert_eq!(bars.len(), 1, "{place}: {bars:?}");
                    assert!(
                        bars[0].x >= strip.0 && bars[0].x + bars[0].width <= strip.1,
                        "{place}: {bars:?}"
                    );
                    let middle = |rect: RectI| rect.x + rect.width / 2;
                    assert!(
                        (middle(bars[0]) - middle(label)).abs() <= 2,
                        "{place}: {bars:?} is not under {label:?}"
                    );
                    assert_eq!(o.drawn_in(label), token(RED), "{place}");
                }
                // A click on a tab in view shows its panel: the overview's
                // is chosen now, and the next tab is beside it.
                let entry = o.text("+ payment");
                o.click(entry);
                assert_eq!(
                    o.state.panel.get_untracked(),
                    Panel::Entry,
                    "{width} at {scale}"
                );
            }
        }
    }

    #[test]
    fn the_tabs_are_of_one_width_while_the_strip_has_room_for_them_and_scroll_in_less() {
        for scale in [1.0, 1.25] {
            let mut o = Open::over_a_stand_in(scale);
            // Measured in the window at this scale, as the window measures.
            let need = fixed_tabs_need();
            // Nine times the widest label, "+ payment", with md3e's 16 either
            // side of it.
            let widest = (o.text("+ payment").width as f64 / scale) as f32;
            assert!(
                (9.0 * (widest + 2.0 * TAB_SIDE)..=9.0 * (widest + 1.0 + 2.0 * TAB_SIDE))
                    .contains(&need),
                "{need} for {widest} at {scale}"
            );
            let whole = labels(&mut o);
            // The strip is the window less a margin either side, each a
            // whole number of pixels: at 1.25, 18 for 17.5. So there it can
            // be a pixel narrower than the window less its margins.
            let px = |logical: f64| (logical * scale).round() as i32;
            let strip = |width: i32| px(f64::from(width)) - 2 * px(f64::from(MARGIN));
            // The narrowest window they have room in, a pixel narrower, and
            // a pixel wider.
            let fits = (WIDTH / 2..WIDTH)
                .find(|&width| strip(width) as f64 / scale >= f64::from(need))
                .expect("room at the first size");
            println!("tabs of one width at {scale} from a window {fits} wide");
            for (width, one_width) in [
                (WIDTH, true),
                (fits + 1, true),
                (fits, true),
                (fits - 1, false),
            ] {
                let place = format!("{width} wide at {scale}");
                let mut o = Open::over_a_stand_in_at(scale, width);
                let now = labels(&mut o);
                assert_eq!(uncut(&now, &whole, scale), Ok(()), "{place}");
                // Tabs of one width have each label in the middle of its
                // ninth of the strip, from the margin; the scrolling ones
                // start 52 in (tabs.rs:14).
                let even = now.iter().enumerate().all(|(i, (at, _))| {
                    let middle = at.x + at.width / 2;
                    let ninth = px(f64::from(MARGIN)) + (2 * i as i32 + 1) * strip(width) / 18;
                    (middle - ninth).abs() <= 2
                });
                let middles: Vec<i32> = now.iter().map(|(at, _)| at.x + at.width / 2).collect();
                assert_eq!(even, one_width, "{place}: {middles:?}");
                // And the strip of the ones of one width is that wide.
                if one_width {
                    let scene = o.settled();
                    let rows: Vec<RectI> = of(&scene, GROUND)
                        .into_iter()
                        .filter(|r| r.height == px(TABS_H as f64))
                        .collect();
                    assert_eq!(rows.len(), 1, "{place}: {rows:?}");
                    assert_eq!(
                        (rows[0].x, rows[0].width),
                        (px(f64::from(MARGIN)), strip(width)),
                        "{place}"
                    );
                }
            }
        }
    }
}
