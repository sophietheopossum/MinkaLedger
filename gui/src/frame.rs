//! The window and its frame: the header, the navigation and, under them,
//! the panels, one showing at a time.
//!
//! The QML's `shell.qml` is a column with 14 around it and 12 between its
//! parts (shell.qml:417-421): a header row with the app's name, the core's
//! last error, eight buttons and whether the core runs (shell.qml:423-524),
//! then the overview or a panel. This keeps those, and adds to the header
//! what the QML never showed: which book is open.
//!
//! The header is three lines here. The first is the QML's row: the name,
//! the navigation when it is the row of buttons, and "core up" or "core
//! down". The second is the book's absolute path. The third is the error
//! line, which takes no room while there is nothing to say: in the QML it
//! stood in the row, between the name and the buttons, where a line as
//! long as the core's "cannot open ..." has no room.
//!
//! No panel has anything in it yet but its title. The overview stands in
//! with what the core answered to the window's first requests, so the
//! window shows that it reads the book it names.
//!
//! The navigation is built three ways while Sophie picks one from their
//! pictures (`state::Nav`), each in a function of its own: [`toggles`],
//! [`tabs`] and [`drawer`]. Each is md3e's control in its compact size, and
//! each marks the destination that shows as md3e marks it.
//!
//! Sizes are logical pixels. One that is the QML's has its line in
//! `shell.qml`.

use crate::core::{Core, State, Status};
use crate::rail::{BookPath, Rail};
use crate::state::{AppState, Destination, Nav, Panel};
use crate::theme::*;
use crate::today::{self, AsOf, Clock, iso};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    ButtonSize, ButtonStyle, DrawerItemStyle, TabsStyle, styled_drawer_item, styled_tabs,
    styled_toggle_button, tab, vertical_divider,
};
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

/// The drawer's items are this wide, and this far apart, as MinkaConf's
/// are apart. The longest label is 63 wide at md3e's compact 13 px, after
/// 12 and before 16, which leaves it 33 to spare.
const DRAWER_ITEM_W: f32 = 124.0;
const DRAWER_GAP: f32 = 4.0;

/// What the window is opened with.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// The book the rail gave, or none.
    pub rail: Rail,
    /// Where the navigation is.
    pub nav: Nav,
    /// `$MINKA_LEDGER_BIN`: another core to run, if it is set.
    pub bin: Option<OsString>,
}

/// Opens the window and runs until it is closed, which ends the app as the
/// QML's `onClosed: Qt.quit()` does (shell.qml:26). The core then reads the
/// end of its stdin and exits by itself. The error is the toolkit's: no
/// compositor to open a window on, or no GPU to draw with.
pub fn open(opening: Opening) -> Result<(), String> {
    let Opening { rail, nav, bin } = opening;
    App::new()
        .title(TITLE)
        .app_id(APP_ID)
        .size(WIDTH, HEIGHT)
        .run(move || {
            let start = move |status, book: &BookPath| Core::start(status, book, bin);
            window(rail, nav, Rc::new(today::local), start).1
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
    nav: Nav,
    clock: Clock,
    start: impl FnOnce(Status, &BookPath) -> Rc<Core>,
) -> (AppState, Div) {
    install();
    let book = match rail {
        Rail::Book(book) => Some(book),
        Rail::Refused => None,
    };
    let state = AppState::new(nav, book.clone(), clock());
    if let Some(book) = &book {
        state.attach(start(state.core, book));
        state.follow_book();
    }
    today::follow(state.today, clock);
    (state, root(state))
}

/// Everything in the window, for a state that is made already: the window
/// makes it over its core, a picture over the book it draws, and a test
/// over its stand-in. The texts take the font's own line height, as Qt's
/// do, and none can be selected, as none can in the QML.
pub fn root(state: AppState) -> Div {
    let frame = div()
        .size_full()
        .flex()
        .flex_col()
        .p(MARGIN)
        .gap(GAP)
        .bg(color(GROUND))
        .text_color(color(TEXT))
        .font_family(FONT_FAMILY)
        .text_size(FONT_SIZE)
        .line_height(LineHeight::Normal)
        .select_none();
    if state.book().is_none() {
        return frame.child(header(state, None)).child(refusal());
    }
    match state.nav {
        Nav::Toggles => frame
            .child(header(state, Some(toggles(state))))
            .child(panels(state)),
        Nav::Tabs => frame
            .child(header(state, None))
            .child(tabs(state))
            .child(panels(state)),
        Nav::Drawer => frame.child(header(state, None)).child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_row()
                .gap(GAP)
                .child(drawer(state))
                .child(panels(state)),
        ),
    }
}

/// The header: the app's name and whether the core runs, with `buttons`
/// between them when the navigation is the row of buttons; under them the
/// book that is open; and under that the error line, while there is one.
fn header(state: AppState, buttons: Option<Div>) -> Div {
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
                .children(buttons)
                .child(core_state(state.core)),
        )
        .child(book_line(state.book()))
        .child(error_line(state.core))
}

/// Whether the core runs, at the header's right end: "core up" in
/// `textFaint` or "core down" in `red` (shell.qml:518-523), and "no core",
/// faint, in a window that has no book and so starts none.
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
            RED
        } else {
            TEXT_FAINT
        }))
    })
}

/// A book's path in two parts: its directory, and its file's name with the
/// slash before it.
fn parts_of(path: &str) -> (&str, &str) {
    path.rfind('/')
        .map_or(("", path), |slash| path.split_at(slash))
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

/// The error line: what the core refused last, or how it ended, in `red`
/// monospace (shell.qml:432-438). It takes no room while there is nothing
/// to say, and a line longer than the window is wide wraps.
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
        .child(small_mono(move || error.get(), RED))
}

/// Candidate `toggles`: the QML's arrangement, a row of buttons in the
/// header (shell.qml:439-517), each md3e's tonal toggle button in its
/// smallest compact size, 28 high. A button opens its panel, and the one
/// that is lit closes what shows. The lit one is filled `red` with a
/// `ground` label; the others are `line` with a `text` label.
///
/// What the QML's buttons did otherwise: the lit one read "Close" in place
/// of its name (shell.qml:440), and "+ payment" was filled `purpleDim`
/// while closed, as the one primary button (shell.qml:441). Here the fill
/// says which is open and every label stays its name.
fn toggles(state: AppState) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEADER_ROW_GAP)
        .children(Destination::BUTTONS.map(|to| {
            styled_toggle_button(
                to.label(),
                Binding::new(move || state.lit() == to, move |_| state.toggle(to)),
                ButtonStyle::tonal().size(ButtonSize::ExtraSmall),
            )
        }))
}

/// Candidate `tabs`: md3e's tabs under the header, 36 high in the compact
/// size, one for the overview and one for each of the QML's eight, all of
/// one width. The tab that shows has a `red` label and a `red` bar under
/// it: md3e's tabs have no fill.
fn tabs(state: AppState) -> Div {
    let index = move || {
        let lit = state.lit();
        Destination::ALL
            .iter()
            .position(|to| *to == lit)
            .unwrap_or(0)
    };
    styled_tabs(
        Destination::ALL.map(|to| tab(to.label())).to_vec(),
        Binding::new(index, move |at: usize| {
            if let Some(to) = Destination::ALL.get(at) {
                state.show(*to);
            }
        }),
        TabsStyle::primary(),
    )
}

/// Candidate `drawer`: a column on the left, as MinkaConf has, of md3e's
/// drawer items in their compact size, 36 high, for the overview and each
/// of the QML's eight, with md3e's line down its right side. The one that
/// shows is filled `red` with a `ground` label; the others' labels are
/// `textMuted`.
fn drawer(state: AppState) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_row()
        .gap(GAP)
        .child(
            div()
                .w(DRAWER_ITEM_W)
                .flex_none()
                .flex()
                .flex_col()
                .gap(DRAWER_GAP)
                .whitespace_nowrap()
                .children(Destination::ALL.map(|to| {
                    styled_drawer_item(to.label(), move || state.lit() == to, DrawerItemStyle::new())
                        .on_click(move |_| state.show(to))
                })),
        )
        .child(vertical_divider())
}

/// Under the header: every panel, each as big as this, one showing. They
/// are all built when the window opens, so what a panel holds lasts while
/// another shows.
fn panels(state: AppState) -> Div {
    div()
        .flex_1()
        .min_w(0.0_f32)
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .children(Panel::ALL.map(|panel| self::panel(state, panel)))
}

/// A box as each QML panel is: `surface` with a line of `line` around it
/// and corners of 8 (modules/PaymentsPanel.qml:33-36, and the same lines
/// at the top of every other panel in modules/), 12 inside and 8 between
/// what it holds (PaymentsPanel.qml:524-526), headed with `title`.
fn boxed(title: &'static str) -> Div {
    div()
        .flex_1()
        .min_h(0.0_f32)
        .flex()
        .flex_col()
        .p(PANEL_MARGIN)
        .gap(PANEL_GAP)
        .bg(color(SURFACE))
        .border(1.0_f32)
        .border_color(color(LINE))
        .rounded(PANEL_RADIUS)
        .child(section_label(title))
}

/// One panel: its box and its title, hidden while another shows. Nothing
/// is in it yet, but for the overview's stand-in.
fn panel(state: AppState, panel: Panel) -> Div {
    let page = boxed(panel.title()).dyn_style(move |s| {
        if state.panel.get() == panel {
            s
        } else {
            s.hidden()
        }
    });
    match panel {
        Panel::Overview => page.child(first_answers(state)),
        _ => page,
    }
}

/// Where the method's name ends and what it answered starts, in the
/// overview's stand-in: the longest name, `forecast.project`, is 16
/// letters of 12 px monospace.
const METHOD_W: f32 = 140.0;

/// What stands where the overview will: the dates the window asks the
/// book with, and what the core answered to each of its first six
/// requests (`AppState::refresh`), a line to a request.
fn first_answers(state: AppState) -> Div {
    let dates = move || {
        let as_of = AsOf::of(state.today.get());
        format!(
            "as of {}, history from {}, projection to {}",
            iso(as_of.today),
            iso(as_of.history_from),
            iso(as_of.horizon)
        )
    };
    div()
        .flex()
        .flex_col()
        .gap(HEADER_LINE_GAP)
        .child(small_mono(dates, TEXT))
        .children((0..6).map(|at| {
            let method = state.loaded.with_untracked(|loaded| loaded.lines()[at].0);
            div()
                .flex()
                .flex_row()
                .child(div().w(METHOD_W).flex_none().child(small_mono(method, TEXT_FAINT)))
                .child(small_mono(
                    move || state.loaded.with(|loaded| loaded.lines()[at].1.clone()),
                    TEXT_MUTED,
                ))
        }))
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
    use crate::core::tests::{CANNOT_OPEN, STARTED, Scratch, book, fake_program};
    use crate::state::SeriesFrom;
    use crate::state::tests::{FIRST, over_a_stand_in};
    use crate::today::tests::{Hand, day};
    use anti_webui::core::Ui;
    use anti_webui::core::channel::pump;
    use anti_webui::core::event::{Modifiers, PointerButton, WindowEvent};
    use anti_webui::core::geometry::{PointF, RectI, Scale, SizeI};
    use anti_webui::core::scene::{GlyphRun, Primitive, Quad, Scene};
    use anti_webui::core::tree::{NodeKind, with_doc};
    use minka_ipc::child::News;
    use minka_ipc::fake::until;
    use std::cell::Cell;
    use std::path::Path;
    use std::time::{Duration, Instant};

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
            let scale_of = Scale::from_f64(scale);
            ui.handle_event(WindowEvent::Resized {
                size: SizeI::new(
                    (width as f64 * scale).round() as i32,
                    (height as f64 * scale).round() as i32,
                ),
                scale: scale_of,
            });
            ui.handle_event(WindowEvent::Focused(true));
            ui.update();
            ui.animate(Instant::now());
            ui.update();
            Open {
                ui,
                scale,
                state: made.get().expect("the root ran"),
            }
        }

        /// The window at its first size over a stand-in core that answers
        /// at once, with the navigation `nav`.
        pub(crate) fn over_a_stand_in(nav: Nav, scale: f64) -> Open {
            Open::built(scale, WIDTH, HEIGHT, move || {
                install();
                let (state, _) = over_a_stand_in(nav);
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

        /// The box a text that says `line` is the label of: what it is
        /// directly in.
        pub(crate) fn control(&mut self, line: &str) -> RectI {
            self.ui.update();
            with_doc(|d| {
                let label = d
                    .nodes
                    .iter()
                    .find(|(_, node)| {
                        node.visible
                            && matches!(&node.kind, NodeKind::Text(text) if text.text == line)
                    })
                    .map(|(id, _)| id)
                    .expect("the label");
                let parent = d.nodes[label].parent.expect("it is in something");
                d.window_rect(parent).expect("laid out")
            })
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
            for pressed in [true, false] {
                self.ui.handle_event(WindowEvent::PointerButton {
                    position,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                    time: 0,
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

        fn logical(&self, physical: i32) -> f64 {
            physical as f64 / self.scale
        }
    }

    /// The boxes of a scene and of the layers in it, where they are in the
    /// window.
    pub(crate) fn quads(scene: &Scene) -> Vec<Quad> {
        let mut all = Vec::new();
        for p in &scene.primitives {
            match p {
                Primitive::Quad(q) => all.push(q.clone()),
                Primitive::Layer(l) => all.extend(quads(&l.content).into_iter().map(|mut q| {
                    q.rect = q.rect.translate(l.origin.x, l.origin.y);
                    q
                })),
                _ => {}
            }
        }
        all
    }

    /// The same for runs of text: each with where its first glyph starts.
    pub(crate) fn runs(scene: &Scene) -> Vec<(GlyphRun, f32, f32)> {
        let mut all = Vec::new();
        for p in &scene.primitives {
            match p {
                Primitive::Glyphs(g) => {
                    let (x, y) = g
                        .glyphs
                        .first()
                        .map_or((0.0, 0.0), |first| (first.x, first.y));
                    all.push((g.clone(), x, y));
                }
                Primitive::Layer(l) => all.extend(
                    runs(&l.content)
                        .into_iter()
                        .map(|(g, x, y)| (g, x + l.origin.x as f32, y + l.origin.y as f32)),
                ),
                _ => {}
            }
        }
        all
    }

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

    /// How uneven a run's letters are set: the widest step from one glyph
    /// to the next, less the narrowest. Nothing in a monospace font, and
    /// pixels in a proportional one.
    fn spread(run: &GlyphRun) -> f32 {
        let steps: Vec<f32> = run.glyphs.windows(2).map(|g| g[1].x - g[0].x).collect();
        assert!(steps.len() > 3, "{} glyphs", run.glyphs.len());
        let widest = steps.iter().copied().fold(f32::MIN, f32::max);
        let narrowest = steps.iter().copied().fold(f32::MAX, f32::min);
        widest - narrowest
    }

    /// The window with no book named, `width` logical pixels wide.
    fn refused(scale: f64, width: i32) -> Open {
        let clock = Hand::at(day(2026, 12, 5)).clock();
        Open::built(scale, width, HEIGHT, move || {
            window(Rail::Refused, Nav::Toggles, clock, |_, _| {
                panic!("a core would have been started")
            })
        })
    }

    /// The boxes filled with a token's colour.
    fn of(scene: &Scene, hex: u32) -> Vec<RectI> {
        quads(scene)
            .into_iter()
            .filter(|q| q.background == color(hex).snapped() && !q.rect.is_empty())
            .map(|q| q.rect)
            .collect()
    }

    fn token(hex: u32) -> Color {
        color(hex).snapped()
    }

    #[test]
    fn with_no_book_the_window_says_so_starts_no_core_and_has_no_navigation() {
        let hand = Hand::at(day(2026, 12, 5));
        let clock = hand.clock();
        let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
            window(Rail::Refused, Nav::Toggles, clock, |_, _| {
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
        assert!(!o.says("OVERVIEW"));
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
            window(Rail::Book(book()), Nav::Toggles, clock, move |status, book| {
                Core::start_from(status, book, program)
            })
        });
        assert_eq!(STARTED.with(Cell::get), 1);
        assert_eq!(o.state.core.state.get_untracked(), State::Up);
        until("the core's six answers", || {
            pump();
            o.state.loaded.with_untracked(|loaded| {
                loaded
                    .lines()
                    .iter()
                    .all(|(_, said)| said != crate::state::NO_ANSWER)
            })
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
        // The overview stands in with what was answered.
        assert!(o.says("OVERVIEW"));
        assert!(o.says("as of 2026-12-05, history from 2025-12-05, projection to 2027-12-05"));
        assert!(o.says("0 open accounts"));
        assert_eq!(STARTED.with(Cell::get), 1, "one core");
    }

    #[test]
    fn the_header_is_the_name_the_book_and_the_cores_state() {
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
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
        // No error, so its line takes no room: the panel starts a gap
        // under the book's line.
        let title = o.text("OVERVIEW");
        let book_end = label.y + label.height;
        assert_eq!(title.y, book_end + GAP as i32 + 1 + PANEL_MARGIN as i32);
        // In the tokens: the name `text`, the state `textFaint`, the path
        // `textMuted`.
        assert_eq!(o.drawn_in(name), token(TEXT));
        assert_eq!(o.drawn_in(state), token(TEXT_FAINT));
        assert_eq!(o.drawn_in(file), token(TEXT_MUTED));
    }

    #[test]
    fn a_refusal_and_the_cores_end_show_in_the_header_in_red() {
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
        let before = o.text("OVERVIEW").y;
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
        assert_eq!(o.drawn_in(line), token(RED));
        assert!(o.text("OVERVIEW").y > before);
        // A request that is answered clears it.
        o.state.request("account.list", serde_json::json!({}), |_| {});
        assert!(!o.says(said));
        assert_eq!(o.text("OVERVIEW").y, before);

        // The core ends: "core down" in red, and the error line with the
        // last thing it wrote, as its last note.
        o.state.core.told(News::Stderr(CANNOT_OPEN.into()));
        o.state.core.told(News::Exited);
        assert!(!o.says("core up"));
        let down = o.text("core down");
        assert_eq!(o.drawn_in(down), token(RED));
        let end = format!("ledger core exited; its last note: {CANNOT_OPEN}");
        let line = o.text(&end);
        assert_eq!(o.drawn_in(line), token(RED));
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
            // The drawer, so the header's first line is short at any width.
            let state = AppState::new(Nav::Drawer, Some(path), day(2026, 12, 5));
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

    #[test]
    fn each_panel_shows_its_title_and_no_other() {
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
        for panel in Panel::ALL {
            o.state.open(panel);
            let shown = o.texts();
            for other in Panel::ALL {
                let count = shown.iter().filter(|(text, _)| text == other.title()).count();
                assert_eq!(
                    count,
                    usize::from(other == panel),
                    "{other:?} while {panel:?} shows"
                );
            }
            // The panel is the box under the header: its title 12 inside.
            let title = o.text(panel.title());
            assert_eq!(title.x, (MARGIN + 1.0 + PANEL_MARGIN) as i32);
            assert_eq!(o.drawn_in(title), token(TEXT_MUTED));
        }
        // The box: `surface` with a line of `line`, to the window's margin.
        o.state.open(Panel::Payments);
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
    fn the_toggles_are_the_qmls_eight_buttons_and_the_lit_one_closes() {
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
        // Eight, in the QML's order from left to right, in the header's
        // first line, each md3e's smallest compact button.
        let mut at = 0;
        for to in Destination::BUTTONS {
            let button = o.control(to.label());
            assert_eq!(button.height, 28, "{}", to.label());
            assert!(button.x >= at, "{} is after the one before", to.label());
            assert!(button.y >= MARGIN as i32 && button.y + 28 <= (MARGIN + HEADER_ROW_H) as i32);
            at = button.x + button.width;
        }
        assert!(!o.says("overview"), "the overview has no button");
        // They end before the core's state, inside the window.
        let state = o.text("core up");
        assert_eq!(at + HEADER_ROW_GAP as i32, state.x);
        // None is lit over the overview: every label is `text`.
        for to in Destination::BUTTONS {
            let label = o.text(to.label());
            assert_eq!(o.drawn_in(label), token(TEXT), "{}", to.label());
        }

        // A click opens the panel and lights the button: its label is
        // `ground`, on `red`.
        let graph = o.control("graph");
        o.click(graph);
        assert_eq!(o.state.panel.get_untracked(), Panel::Graph);
        assert!(o.says("GRAPH"));
        let label = o.text("graph");
        assert_eq!(o.drawn_in(label), token(GROUND));
        let label = o.text("payments");
        assert_eq!(o.drawn_in(label), token(TEXT));
        // Another button: its panel takes the place.
        let payments = o.control("payments");
        o.click(payments);
        assert_eq!(o.state.panel.get_untracked(), Panel::Payments);
        let label = o.text("graph");
        assert_eq!(o.drawn_in(label), token(TEXT));
        // The lit one closes it.
        let payments = o.control("payments");
        o.click(payments);
        assert_eq!(o.state.panel.get_untracked(), Panel::Overview);
        // "recurring" is lit by the form for a new rule as well.
        o.state.open(Panel::Series(SeriesFrom::Rules));
        let label = o.text("recurring");
        assert_eq!(o.drawn_in(label), token(GROUND));
    }

    #[test]
    fn a_lit_toggle_is_filled_red_and_the_others_line() {
        // What each of the eight buttons is filled with, in a settled
        // frame: the colour of the one box that is where the button is.
        fn fills(o: &mut Open) -> Vec<(Destination, Color)> {
            let scene = o.settled();
            Destination::BUTTONS
                .into_iter()
                .map(|to| {
                    let button = o.control(to.label());
                    let filled: Vec<Quad> = quads(&scene)
                        .into_iter()
                        .filter(|q| q.rect == button)
                        .collect();
                    assert_eq!(filled.len(), 1, "{}: {filled:?}", to.label());
                    (to, filled[0].background)
                })
                .collect()
        }
        let lit_is = |o: &mut Open, lit: Option<Destination>| {
            for (to, fill) in fills(o) {
                let wanted = if Some(to) == lit { RED } else { LINE };
                assert_eq!(fill, token(wanted), "{} while {lit:?} is lit", to.label());
            }
        };
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
        // Over the overview none is lit: each is `line`.
        lit_is(&mut o, None);
        // The one whose panel shows is `red`, and only that one.
        let graph = o.control("graph");
        o.click(graph);
        lit_is(&mut o, Some(Destination::Graph));
        let payments = o.control("payments");
        o.click(payments);
        lit_is(&mut o, Some(Destination::Payments));
        // The form for a new rule lights "recurring".
        o.state.open(Panel::Series(SeriesFrom::Rules));
        lit_is(&mut o, Some(Destination::Rules));
        // Closed by its own button, none is lit again.
        let recurring = o.control("recurring");
        o.click(recurring);
        lit_is(&mut o, None);
    }

    #[test]
    fn what_is_monospace_in_the_qml_is_monospace_here_and_the_rest_is_roboto_flex() {
        let mut o = Open::over_a_stand_in(Nav::Toggles, 1.0);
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
        // The label of an md3e button is md3e's own Roboto Flex, whose
        // letters differ by pixels.
        let mono = run_of(&mut o, "core up");
        assert!(spread(&mono) < 0.05, "{}", spread(&mono));
        let flex = run_of(&mut o, "+ payment");
        assert!(spread(&flex) > 1.0, "{}", spread(&flex));
        assert!(mono.font != flex.font);
        // Monospace in the QML: the core's state and the error line
        // (shell.qml:518-523, :432-438), both 12 px. And what the QML does
        // not have: the book's line, path and all, and the overview's
        // stand-in.
        for line in [
            "core up",
            error,
            "book",
            "/try/minka-ledger",
            "/book.db",
            "as of 2026-12-05, history from 2025-12-05, projection to 2027-12-05",
            "account.balances",
            "0 open accounts",
        ] {
            let run = run_of(&mut o, line);
            assert!(run.font == mono.font, "{line:?} is not in the monospace font");
            assert_eq!(run.size, 12.0, "{line:?}");
        }
        for line in [error, "/try/minka-ledger", "account.balances"] {
            let run = run_of(&mut o, line);
            assert!(spread(&run) < 0.05, "{line:?}: {}", spread(&run));
        }
        // Roboto Flex: the name, 17 px (shell.qml:425-430), a panel's title,
        // 11 px (modules/EntryForm.qml:334-339), and every button's label.
        for (line, size) in [(TITLE, 17.0), ("OVERVIEW", 11.0)]
            .into_iter()
            .chain(Destination::BUTTONS.map(|to| (to.label(), 12.0)))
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
        let mut o = Open::over_a_stand_in(Nav::Tabs, 1.0);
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
        assert_eq!(
            o.text("OVERVIEW").y,
            strip.y + strip.height + GAP as i32 + 1 + PANEL_MARGIN as i32
        );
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

    #[test]
    fn the_drawer_is_the_overview_and_the_eight_down_the_left_and_the_one_that_shows_is_filled_red() {
        let mut o = Open::over_a_stand_in(Nav::Drawer, 1.0);
        // Nine items, 36 high and 4 apart, from the margin, under the
        // header.
        let book = o.text("book");
        let top = book.y + book.height + GAP as i32;
        for (i, to) in Destination::ALL.into_iter().enumerate() {
            let item = o.control(to.label());
            assert_eq!(
                item,
                RectI::new(MARGIN as i32, top + i as i32 * 40, DRAWER_ITEM_W as i32, 36),
                "{}",
                to.label()
            );
        }
        // The overview shows: its item is filled `red`, its label `ground`.
        let scene = o.settled();
        let lit: Vec<RectI> = of(&scene, RED).into_iter().filter(|r| r.height == 36).collect();
        assert_eq!(lit, [o.control("overview")]);
        let label = o.text("overview");
        assert_eq!(o.drawn_in(label), token(GROUND));
        let label = o.text("graph");
        assert_eq!(o.drawn_in(label), token(TEXT_MUTED));
        // A click on an item shows its panel, right of the column.
        let graph = o.control("graph");
        o.click(graph);
        assert_eq!(o.state.panel.get_untracked(), Panel::Graph);
        let title = o.text("GRAPH");
        assert!(title.x > MARGIN as i32 + DRAWER_ITEM_W as i32 + 2 * GAP as i32);
        let scene = o.settled();
        let lit: Vec<RectI> = of(&scene, RED).into_iter().filter(|r| r.height == 36).collect();
        assert_eq!(lit, [o.control("graph")]);
        let overview = o.control("overview");
        o.click(overview);
        assert_eq!(o.state.panel.get_untracked(), Panel::Overview);
    }

    /// What each navigation takes of the window at its first size, at
    /// scales 1 and 1.25: every destination is there and inside the
    /// window. The numbers are printed for whoever runs this test with
    /// `--nocapture`.
    #[test]
    fn every_navigation_fits_the_window_at_its_first_size() {
        for scale in [1.0, 1.25] {
            let edge = (WIDTH as f64 * scale).round() as i32;
            let margin = (MARGIN as f64 * scale).round() as i32;

            let mut o = Open::over_a_stand_in(Nav::Toggles, scale);
            let first = o.control("+ payment");
            let last = o.control("brief");
            let state = o.text("core up");
            let name = o.text(TITLE);
            let row = last.x + last.width - first.x;
            let spare = first.x - (name.x + name.width);
            assert!(spare > 0, "the buttons do not reach the name: {spare}");
            assert!(state.x + state.width <= edge - margin + 1);
            let panel_top = o.text("OVERVIEW").y;
            println!(
                "toggles at {scale}: row {:.1} wide ({:.1} to {:.1} of {WIDTH}), {:.1} spare \
                 after the name, first panel title at {:.1}",
                o.logical(row),
                o.logical(first.x),
                o.logical(last.x + last.width),
                o.logical(spare),
                o.logical(panel_top),
            );

            let mut o = Open::over_a_stand_in(Nav::Tabs, scale);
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
            let panel_top = o.text("OVERVIEW").y;
            println!(
                "tabs at {scale}: nine tabs of {:.1}, the tightest label has {:.1} to spare \
                 beyond its 16 a side, first panel title at {:.1}",
                tab_width / scale,
                tightest / scale,
                o.logical(panel_top),
            );

            let mut o = Open::over_a_stand_in(Nav::Drawer, scale);
            let last = o.control("brief");
            let mut tightest = f64::MAX;
            for to in Destination::ALL {
                let (item, label) = (o.control(to.label()), o.text(to.label()));
                // md3e's compact item ends 16 after its label.
                let room = (item.x + item.width - label.x - label.width) as f64 - 16.0 * scale;
                assert!(room >= 0.0, "{} does not fit its item: {room}", to.label());
                tightest = tightest.min(room);
            }
            let title = o.text("OVERVIEW");
            assert!(last.y + last.height <= (HEIGHT as f64 * scale) as i32 - margin);
            println!(
                "drawer at {scale}: items {:.1} wide ending {:.1} down of {HEIGHT}, the \
                 tightest label has {:.1} to spare, first panel title at x {:.1} y {:.1}",
                o.logical(last.width),
                o.logical(last.y + last.height),
                tightest / scale,
                o.logical(title.x),
                o.logical(title.y),
            );
        }
    }
}
