//! The desktop's file chooser, as the window's panels ask for it
//! (`AppState::chooser`): the fork's `anti_webui::shell::file_chooser`,
//! which shows the chooser the desktop's portal is set to, GTK's here, as a
//! window of its own (Sophie's pick, 11/12/2026). The QML had Qt's
//! `FileDialog` in each panel (modules/ExportPanel.qml:346-372,
//! modules/AnalysisPanel.qml:82-100, modules/ImportPanel.qml:155-160).
//! Every chooser but the import tab's asks for a file to save to; that
//! one asks for a file to open ([`Ask::open`]).
//!
//! One chooser shows at a time in the window. The button that opened it
//! says "choosing…" and is off until it is closed, and so is every other
//! button that opens one ([`button`]), each as wide as the wider of its
//! words and "choosing…", so that it does not move what is beside it as
//! its words change. A chooser holds the writes of its own tab alone
//! ([`Chooser::holds`]), which its answer starts afresh: every other
//! tab's writes go on while it shows.
//! What it came to goes to the panel that asked, whichever tab shows by
//! then: a path is handed to what the panel gave with its question, a
//! cancel changes nothing, and when no chooser could be shown, or it ended
//! without a choice, each panel that opens one says so in `warnAmber`,
//! with what still works there ([`unavailable_line`]), until a chooser
//! shows again.
//!
//! The window never reads or writes a chosen file itself: the panel hands
//! the path to the core, which does, as in the QML. A path chosen to write
//! to that is one of the open book's own files, the book or what SQLite
//! keeps beside it, is refused before anything is asked, and said
//! ([`books_own`]), as the core refuses it (`minka_ledger::books_own_file`,
//! Sophie's pick, 11/12/2026): the chooser's "Replace?" would otherwise
//! have the book written over.
//!
//! What shows the chooser is a [`Picker`]: the portal's in the window
//! ([`portal`]), a stand-in in the tests, and none in a picture, which
//! never reaches a chooser: a picture of "choosing…" sets it so.
//!
//! Where a chooser opens before anything is chosen, and from where a path
//! is shown, are the session's places ([`Places`], `AppState::places`):
//! her home, from which a path she would call "~/…" is shown ([`pretty`]),
//! and the folder for documents.

use super::buttons;
use super::messages::{Said, status_line};
use crate::state::{AppState, Panel};
use anti_webui::core::reactive::Owner;
use anti_webui::prelude::*;
use anti_webui::shell::ServiceError;
use anti_webui::shell::file_chooser::{self, Chosen, Filter, Open, Save};
use std::rc::Rc;

/// What the button that opened the chooser says while it shows.
pub const CHOOSING: &str = "choosing…";

/// What the window answers a question with while it has no chooser: in a
/// test that gave none, and in a picture.
pub const NO_CHOOSER: &str = "this window has no file chooser";

/// Why the portal's chooser could not be shown: nothing answers for the
/// portal on the session bus, or what answers has no file chooser.
pub const NO_PORTAL: &str = "no desktop portal answers on the session bus";
pub const NO_FILE_CHOOSER: &str = "the desktop's portal has no file chooser";

/// The filter every chooser lists last (modules/ExportPanel.qml:355-359,
/// modules/ImportPanel.qml:158), and the one for JSON, which the brief's
/// chooser lists alone (modules/AnalysisPanel.qml:87) and the JSON
/// archive's first (ExportPanel.qml:357); each a name and its globs.
pub const ALL_FILES: (&str, &[&str]) = ("All files (*)", &["*"]);
pub const JSON_FILES: (&str, &[&str]) = ("JSON (*.json)", &["*.json"]);

/// Where a panel's chooser opens before anything is chosen, and from where
/// a path is shown (`AppState::places`): her home, and the folder for
/// documents. The window gives the session's ([`session_places`]), a test
/// and a picture their own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    pub home: String,
    pub documents: String,
}

/// The places of a session: `home` is `$HOME`; the folder for documents is
/// `XDG_DOCUMENTS_DIR` in `user_dirs`, the text of `user-dirs.dirs`, with
/// `$HOME` in it read as `home`, else `home`/Documents, as Qt's
/// `StandardPaths.DocumentsLocation` is; and `home` itself when that is not
/// a folder (`is_dir`), where the QML would write into a folder that is not
/// there (ExportPanel.qml:65-66, :129-134).
pub fn places_of(home: &str, user_dirs: Option<&str>, is_dir: impl Fn(&str) -> bool) -> Places {
    let named = user_dirs.and_then(|text| {
        text.lines().find_map(|line| {
            let value = line.trim().strip_prefix("XDG_DOCUMENTS_DIR=")?;
            let value = value.trim().trim_matches('"');
            let value = match value.strip_prefix("$HOME") {
                Some(rest) => format!("{home}{rest}"),
                None => value.to_owned(),
            };
            value.starts_with('/').then_some(value)
        })
    });
    let documents = named.unwrap_or_else(|| format!("{home}/Documents"));
    let documents = documents.trim_end_matches('/').to_owned();
    Places {
        home: home.to_owned(),
        documents: if is_dir(&documents) {
            documents
        } else {
            home.to_owned()
        },
    }
}

/// The session's places: `$HOME`, and the folder for documents as
/// `$XDG_CONFIG_HOME/user-dirs.dirs` (or ~/.config's) names it
/// ([`places_of`]). For the window: a test and a picture give their own.
pub fn session_places() -> Places {
    let home = std::env::var("HOME").unwrap_or_default();
    let config = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|config| config.starts_with('/'))
        .unwrap_or_else(|| format!("{home}/.config"));
    let user_dirs = std::fs::read_to_string(format!("{config}/user-dirs.dirs")).ok();
    places_of(&home, user_dirs.as_deref(), |path| {
        std::path::Path::new(path).is_dir()
    })
}

/// A path as she would call the place: under her home it starts "~"
/// (`pretty`, ExportPanel.qml:162-167).
pub fn pretty(home: &str, path: &str) -> String {
    match path.strip_prefix(home) {
        Some(rest) if !home.is_empty() && rest.starts_with('/') => format!("~{rest}"),
        _ => path.to_owned(),
    }
}

/// The folder of a path she chose, where the next chooser opens: none for
/// a path with its only slash first, or none (`adoptSide`,
/// ExportPanel.qml:189-196).
pub fn folder_of(path: &str) -> Option<String> {
    path.rfind('/')
        .filter(|slash| *slash > 0)
        .map(|slash| path[..slash].to_owned())
}

/// A path's file name, what follows its last slash
/// (modules/ImportPanel.qml:98, :180).
pub fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The buttons that open a chooser, each by the panel and the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// "Back up as…" (modules/ExportPanel.qml:452-459).
    Backup,
    /// "Write JSON to…" (ExportPanel.qml:556-560).
    Json,
    /// "Write CSV to…" (ExportPanel.qml:561-565).
    Csv,
    /// The brief's "Save…" (modules/AnalysisPanel.qml:138-142).
    Brief,
    /// The import tab's "Choose file…" (modules/ImportPanel.qml:177).
    Import,
}

impl Asker {
    /// The tab its button is on, whose writes its chooser holds.
    pub fn panel(self) -> Panel {
        match self {
            Asker::Backup | Asker::Json | Asker::Csv => Panel::Export,
            Asker::Brief => Panel::Brief,
            Asker::Import => Panel::Import,
        }
    }
}

/// What a path chosen to write to says when it is one of the open book's
/// own files ([`books_own`]): nothing is asked of the core.
pub const BOOKS_OWN: &str = "that is this book's own file — choose another";

/// Whether `path`, chosen to write to, is one of the open book's own files:
/// the book, or its -wal, -shm or -journal file, by the core's own rule
/// (`minka_ledger::books_own_file`). A panel says [`BOOKS_OWN`] in
/// `warnAmber` and asks nothing.
pub fn books_own(state: AppState, path: &str) -> bool {
    state
        .book()
        .is_some_and(|book| minka_ledger::books_own_file(book.as_str(), path))
}

/// Whether a chooser asks for a file to save to or for one to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Save,
    Open,
}

/// What the chooser is asked: a file to save to ([`Ask::save`]), or one
/// to open ([`Ask::open`]), the fork's `file_chooser::save` and
/// `file_chooser::open`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub mode: Mode,
    pub title: String,
    /// Each filter's name and its globs, in the order the chooser lists
    /// them.
    pub filters: Vec<(String, Vec<String>)>,
    /// The name it suggests, which only a chooser to save to has.
    pub name: Option<String>,
    /// The folder it starts in.
    pub folder: Option<String>,
}

impl Ask {
    /// A file to save to, the chooser headed `title`.
    pub fn save(title: impl Into<String>) -> Ask {
        Ask {
            mode: Mode::Save,
            title: title.into(),
            filters: Vec::new(),
            name: None,
            folder: None,
        }
    }

    /// A file to open, the chooser headed `title`.
    pub fn open(title: impl Into<String>) -> Ask {
        Ask {
            mode: Mode::Open,
            ..Ask::save(title)
        }
    }

    pub fn filter(mut self, name: &str, globs: &[&str]) -> Ask {
        self.filters
            .push((name.to_owned(), globs.iter().map(|g| (*g).to_owned()).collect()));
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Ask {
        self.name = Some(name.into());
        self
    }

    /// The folder it starts in; none for an empty one.
    pub fn folder(mut self, folder: impl Into<String>) -> Ask {
        let folder = folder.into();
        self.folder = (!folder.is_empty()).then_some(folder);
        self
    }

    fn to_filters(&self) -> Vec<Filter> {
        self.filters
            .iter()
            .map(|(name, globs)| {
                globs
                    .iter()
                    .fold(Filter::new(name.clone()), |f, g| f.glob(g))
            })
            .collect()
    }

    /// As the fork's chooser takes a question to save to.
    pub fn to_save(&self) -> Save {
        Save {
            title: self.title.clone(),
            filters: self.to_filters(),
            current_name: self.name.clone(),
            current_folder: self.folder.clone().map(Into::into),
        }
    }

    /// As the fork's chooser takes a question to open, with the label of
    /// the button that takes a file left to the chooser.
    pub fn to_open(&self) -> Open {
        Open {
            title: self.title.clone(),
            filters: self.to_filters(),
            current_folder: self.folder.clone().map(Into::into),
            accept_label: None,
        }
    }
}

/// What the chooser came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A file's path, which is the core's to read or to write.
    Chosen(String),
    Cancelled,
    /// Why no chooser was shown, or why it gave no file.
    Failed(String),
}

/// Where what a chooser came to is handed, once, on the UI thread.
pub type Answering = Box<dyn FnOnce(Answer)>;

/// Shows a chooser for what is asked, and hands what it came to to the
/// answer it is given.
pub type Picker = Rc<dyn Fn(Ask, Answering)>;

/// The portal's chooser (`anti_webui::shell::file_chooser`): what the
/// window shows. A path that is not UTF-8 cannot be put in a request to
/// the core, so it is said as a failure, and so is a portal that is not
/// there or has no chooser, in the window's words.
pub fn portal() -> Picker {
    Rc::new(|ask: Ask, answer: Answering| {
        let asked = match ask.mode {
            Mode::Save => file_chooser::save(ask.to_save()),
            Mode::Open => file_chooser::open(ask.to_open()),
        };
        asked.then(move |came| {
            answer(match came {
                Ok(Chosen::File(path)) => match path.into_os_string().into_string() {
                    Ok(path) => Answer::Chosen(path),
                    Err(path) => Answer::Failed(not_utf8(&path.to_string_lossy())),
                },
                Ok(Chosen::Cancelled) => Answer::Cancelled,
                Err(ServiceError::Unavailable) => Answer::Failed(NO_PORTAL.into()),
                Err(ServiceError::Unsupported) => Answer::Failed(NO_FILE_CHOOSER.into()),
                Err(why) => Answer::Failed(why.to_string()),
            })
        });
    })
}

/// Why a path the chooser gave cannot be handed to the core.
pub fn not_utf8(path: &str) -> String {
    format!("it gave {path}, whose name is not UTF-8, which the core cannot be given")
}

/// What the window asks with when it has no chooser: it says so at once.
fn none() -> Picker {
    Rc::new(|_, answer: Answering| answer(Answer::Failed(NO_CHOOSER.into())))
}

/// The window's chooser and what it is doing (`AppState::chooser`).
/// Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Chooser {
    /// Which button's chooser shows, while one does.
    pub shows: Signal<Option<Asker>>,
    /// Why the last chooser could not be used, until one is.
    pub failed: Signal<Option<String>>,
    picker: Signal<Picker>,
    /// The window's root, where what the chooser comes to is heard, so
    /// that it is heard whatever was built and let go since it was asked.
    owner: Option<Owner>,
}

impl Chooser {
    /// With no chooser yet. Make it in the window's root.
    pub fn new() -> Chooser {
        Chooser {
            shows: signal(None),
            failed: signal(None),
            picker: signal(none()),
            owner: Owner::current(),
        }
    }

    /// Sets what shows a chooser: the portal's in the window, a stand-in in
    /// a test.
    pub fn attach(self, picker: Picker) {
        self.picker.update_untracked(|kept| *kept = picker);
    }

    /// Whether `asker`'s chooser shows. Tracked.
    pub fn choosing(self, asker: Asker) -> bool {
        self.shows.get() == Some(asker)
    }

    /// Whether a chooser shows. Tracked.
    pub fn busy(self) -> bool {
        self.shows.with(Option::is_some)
    }

    /// Whether the chooser that shows was opened on `panel`, whose writes
    /// it holds: what it comes to starts afresh there. Tracked.
    pub fn holds(self, panel: Panel) -> bool {
        self.shows
            .with(|shows| shows.is_some_and(|asker| asker.panel() == panel))
    }

    /// Shows a chooser for `ask`, opened by `asker`, unless one shows
    /// already: `chosen` is then handed the path chosen, if one is. A
    /// cancel changes nothing but that the chooser no longer shows; a
    /// failure is kept in [`Chooser::failed`].
    pub fn ask(self, asker: Asker, ask: Ask, chosen: impl FnOnce(String) + 'static) {
        if self.shows.get_untracked().is_some() {
            return;
        }
        self.shows.set(Some(asker));
        let (shows, failed) = (self.shows, self.failed);
        let answer = Box::new(move |answer: Answer| {
            let path = batch(|| {
                shows.set(None);
                match answer {
                    Answer::Chosen(path) => {
                        failed.set(None);
                        Some(path)
                    }
                    Answer::Cancelled => {
                        failed.set(None);
                        None
                    }
                    Answer::Failed(why) => {
                        failed.set(Some(why));
                        None
                    }
                }
            });
            if let Some(path) = path {
                chosen(path);
            }
        });
        let picker = self.picker.with_untracked(Rc::clone);
        match self.owner {
            Some(owner) if owner.is_alive() => owner.with(|| picker(ask, answer)),
            _ => picker(ask, answer),
        }
    }
}

/// A button that opens `asker`'s chooser with `act`, saying `label`:
/// md3e's filled button while `primary` says so, outlined otherwise
/// (`buttons::filled_while`). While its chooser shows it says
/// [`CHOOSING`], and it is as wide as the wider of that and what `label`
/// says as it is built, so that it moves nothing beside it as its words
/// change; what `label` says later is no wider, as "Saving…" is not. It
/// is off while any chooser shows, and while `off` says so.
pub fn button(
    state: AppState,
    asker: Asker,
    label: impl Fn() -> &'static str + Clone + 'static,
    primary: impl Fn() -> bool + 'static,
    off: impl Fn() -> bool + Clone + 'static,
    act: impl Fn() + Clone + 'static,
) -> Div {
    let chooser = state.chooser;
    // Outlined, it has a line round it.
    let wide = buttons::wide_enough(&[untrack(&label), CHOOSING]) + 2.0 * buttons::OUTLINE;
    buttons::filled_while_at_least(
        state.keys,
        primary,
        move || {
            if chooser.choosing(asker) {
                CHOOSING
            } else {
                label()
            }
        },
        move || chooser.busy() || off(),
        act,
        wide,
    )
}

/// What a panel that opens a chooser says while none can be used: why, and
/// `still`, what works there without one, in `warnAmber` on a status line.
pub fn unavailable_line(state: AppState, still: &'static str) -> Div {
    let failed = state.chooser.failed;
    status_line(move || failed.get().map(|why| Said::error(unavailable(&why, still))))
}

/// The words of [`unavailable_line`].
pub fn unavailable(why: &str, still: &str) -> String {
    format!("The file chooser could not be used: {why}. {still}")
}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::backup::model as backup;
    use crate::brief::model as brief;
    use crate::core::tests::book as named_book;
    use crate::core::{Core, answered_by};
    use crate::frame::tests::{Open, Throwaway, is_off, token};
    use crate::import::model as import;
    use crate::model::reply;
    use crate::rail::BookPath;
    use crate::state::tests::{Asked, asked_for};
    use crate::theme::*;
    use crate::today::tests::day;
    use serde_json::Value;
    use std::cell::RefCell;
    use anti_webui::core::geometry::RectI;
    use std::path::PathBuf;

    /// Her home in a test, as in a picture.
    pub(crate) const HOME: &str = "/home/someone";

    /// A chooser a test answers: it keeps each question, and each answer
    /// to give, until the test gives it.
    #[derive(Clone, Default)]
    pub(crate) struct Fake {
        pub(crate) asked: Rc<RefCell<Vec<Ask>>>,
        waiting: Rc<RefCell<Vec<Answering>>>,
    }

    impl Fake {
        /// A stand-in, given to `state`'s chooser.
        pub(crate) fn on(state: AppState) -> Fake {
            let fake = Fake::default();
            let kept = fake.clone();
            state
                .chooser
                .attach(Rc::new(move |ask: Ask, answer: Answering| {
                    kept.asked.borrow_mut().push(ask);
                    kept.waiting.borrow_mut().push(answer);
                }));
            fake
        }

        /// Answers the oldest question not answered yet.
        pub(crate) fn answer(&self, answer: Answer) {
            let first = self.waiting.borrow_mut().remove(0);
            first(answer);
        }

        /// How many questions wait for an answer.
        pub(crate) fn waiting(&self) -> usize {
            self.waiting.borrow().len()
        }
    }

    /// A panel that opens a chooser, in a window over a throwaway book, as
    /// of 5/12/2026, tall enough that nothing scrolls, with her home at
    /// [`HOME`] and the folder for documents `documents`: what the core is
    /// asked is written down, and the chooser is a [`Fake`].
    pub(crate) struct Shown {
        pub(crate) o: Open,
        pub(crate) asked: Asked,
        pub(crate) chooser: Fake,
    }

    impl Shown {
        pub(crate) fn over(t: &Throwaway, panel: Panel, documents: &str) -> Shown {
            Shown::naming(t, panel, documents, named_book())
        }

        /// The same, with the window's book named as the throwaway is,
        /// where [`Shown::over`] names one that is not there.
        pub(crate) fn over_its_book(t: &Throwaway, panel: Panel, documents: &str) -> Shown {
            let book = BookPath::of(&t.dir.0.join("book.db"), || unreachable!()).unwrap();
            Shown::naming(t, panel, documents, book)
        }

        fn naming(t: &Throwaway, panel: Panel, documents: &str, book: BookPath) -> Shown {
            let answering = t.book.clone();
            let documents = documents.to_owned();
            let (o, (asked, chooser)) = Open::over(900, move || {
                let state = AppState::new(Some(book), day(2026, 12, 5));
                let asked = Asked::default();
                let kept = asked.clone();
                state.attach(Core::local(state.core, move |method, params| {
                    kept.borrow_mut().push((method.to_owned(), params.clone()));
                    answered_by(&mut answering.borrow_mut(), method, params)
                }));
                state.places.set(Places {
                    home: HOME.into(),
                    documents,
                });
                let chooser = Fake::on(state);
                state.follow_book();
                state.open(panel);
                (state, (asked, chooser))
            });
            Shown { o, asked, chooser }
        }

        /// What the core was asked `method` with, each time.
        pub(crate) fn sent(&self, method: &str) -> Vec<Value> {
            asked_for(&self.asked, method)
        }
    }

    /// A folder of its own in the test's directory, and its path.
    pub(crate) fn folder(t: &Throwaway, name: &str) -> (PathBuf, String) {
        let dir = t.dir.0.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.to_str().unwrap().to_owned();
        (dir, path)
    }

    #[test]
    fn a_question_is_the_toolkits_as_it_was_asked() {
        let ask = Ask::save("Where to write the backup")
            .filter("SQLite book", &["*.db"])
            .filter("All files", &["*"])
            .name("minka-ledger-2026-12-11.db")
            .folder("/home/someone/Documents");
        assert_eq!(
            ask.to_save(),
            Save::new("Where to write the backup")
                .filter(Filter::new("SQLite book").glob("*.db"))
                .filter(Filter::new("All files").glob("*"))
                .name("minka-ledger-2026-12-11.db")
                .folder("/home/someone/Documents")
        );
        let ask = Ask::save("Where to write the CSV").filter("CSV", &["*.csv", "*.CSV"]);
        assert_eq!(
            ask.to_save(),
            Save::new("Where to write the CSV").filter(Filter::new("CSV").glob("*.csv").glob("*.CSV"))
        );
        // An empty folder is none: the chooser picks its own.
        assert_eq!(Ask::save("x").folder("").folder, None);
    }

    #[test]
    fn a_question_to_open_is_the_toolkits_open_and_names_no_file() {
        let ask = Ask::open("Choose a bank export")
            .filter("CSV files (*.csv)", &["*.csv"])
            .filter("All files (*)", &["*"])
            .folder("/home/someone/Downloads");
        assert_eq!(ask.mode, Mode::Open);
        assert_eq!(
            ask.to_open(),
            file_chooser::Open::new("Choose a bank export")
                .filter(Filter::new("CSV files (*.csv)").glob("*.csv"))
                .filter(Filter::new("All files (*)").glob("*"))
                .folder("/home/someone/Downloads")
        );
        assert_eq!(Ask::save("x").mode, Mode::Save);
        assert_eq!(Ask::open("x").to_open(), file_chooser::Open::new("x"));
    }

    #[test]
    fn a_path_under_her_home_is_shown_from_it() {
        assert_eq!(pretty(HOME, "/home/someone/Documents/a.db"), "~/Documents/a.db");
        assert_eq!(pretty(HOME, "/home/someone2/a.db"), "/home/someone2/a.db");
        assert_eq!(pretty(HOME, HOME), HOME);
        assert_eq!(pretty("", "/a.db"), "/a.db");
        assert_eq!(folder_of("/home/someone/x.csv"), Some(HOME.to_owned()));
        assert_eq!(folder_of("/x.csv"), None);
        assert_eq!(folder_of("x.csv"), None);
        assert_eq!(base_name("/a/b/c d.csv"), "c d.csv");
        assert_eq!(base_name("c.csv"), "c.csv");
    }

    #[test]
    fn the_folder_for_documents_is_the_sessions_or_her_home() {
        let all = |_: &str| true;
        let user_dirs = "# written by xdg-user-dirs-update\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\n\
                         XDG_DOCUMENTS_DIR=\"$HOME/Papers/\"\n";
        assert_eq!(
            places_of(HOME, Some(user_dirs), all),
            Places {
                home: HOME.into(),
                documents: "/home/someone/Papers".into()
            }
        );
        let absolute = "XDG_DOCUMENTS_DIR=\"/data/docs\"\n";
        assert_eq!(places_of(HOME, Some(absolute), all).documents, "/data/docs");
        // None named, or named so that it is no path: ~/Documents.
        assert_eq!(places_of(HOME, None, all).documents, "/home/someone/Documents");
        let relative = "XDG_DOCUMENTS_DIR=\"docs\"\n";
        assert_eq!(places_of(HOME, Some(relative), all).documents, "/home/someone/Documents");
        // Not a folder: her home.
        assert_eq!(places_of(HOME, None, |_| false).documents, HOME);
    }

    #[test]
    fn one_chooser_shows_at_a_time_and_every_button_that_opens_one_is_off() {
        let t = Throwaway::seeded("choose-one");
        let (_, docs) = folder(&t, "Documents");
        let mut s = Shown::over(&t, Panel::Export, &docs);
        for label in [backup::BACK_UP_AS, backup::JSON_TO, backup::CSV_TO] {
            assert!(!is_off(label), "{label:?} is off at rest");
        }
        s.o.click_on(backup::BACK_UP_AS);
        assert_eq!(s.chooser.waiting(), 1);
        assert_eq!(s.o.state.chooser.shows.get_untracked(), Some(Asker::Backup));
        // The button that opened it says so, and it and every other button
        // that opens one are off, on every tab; nothing writes meanwhile.
        assert!(s.o.says(CHOOSING) && !s.o.says(backup::BACK_UP_AS));
        for label in [CHOOSING, backup::JSON_TO, backup::CSV_TO] {
            assert!(is_off(label), "{label:?} is on while a chooser shows");
        }
        for label in [
            backup::JSON_TO,
            backup::CSV_TO,
            backup::BACK_UP_NOW,
            backup::WRITE_JSON,
            backup::WRITE_CSV,
        ] {
            s.o.click_on(label);
        }
        assert_eq!(s.chooser.waiting(), 1);
        assert!(s.asked.borrow().iter().all(|(method, _)| !method.starts_with("export.")));
        s.o.state.open(Panel::Brief);
        s.o.sync();
        assert!(is_off(brief::SAVE), "the brief's Save… is on while a chooser shows");
        s.o.click_on(brief::SAVE);
        s.o.state.open(Panel::Import);
        s.o.sync();
        assert!(is_off(import::CHOOSE_FILE), "Choose file… is on while a chooser shows");
        s.o.click_on(import::CHOOSE_FILE);
        assert_eq!(s.chooser.waiting(), 1);
        // Straight to the seam: refused too.
        s.o.state
            .chooser
            .ask(Asker::Csv, Ask::save("x"), |_| panic!("a second chooser"));
        assert_eq!(s.chooser.waiting(), 1);
        // A cancel changes nothing but that it no longer shows, and each
        // is on again.
        let before = s.o.state.backup.naming.get_untracked();
        s.chooser.answer(Answer::Cancelled);
        s.o.sync();
        assert_eq!(s.o.state.chooser.shows.get_untracked(), None);
        assert_eq!(s.o.state.chooser.failed.get_untracked(), None);
        assert_eq!(s.o.state.backup.naming.get_untracked(), before);
        assert!(s.asked.borrow().iter().all(|(method, _)| !method.starts_with("export.")));
        assert!(!is_off(import::CHOOSE_FILE));
        s.o.state.open(Panel::Brief);
        s.o.sync();
        assert!(!is_off(brief::SAVE));
        s.o.state.open(Panel::Export);
        s.o.sync();
        assert!(s.o.says(backup::BACK_UP_AS) && !s.o.says(CHOOSING));
        assert!(!is_off(backup::BACK_UP_AS));
        s.o.click_on(backup::CSV_TO);
        assert_eq!(s.chooser.waiting(), 1);
    }

    #[test]
    fn what_a_chooser_comes_to_goes_to_the_panel_that_asked_whichever_shows() {
        let t = Throwaway::seeded("choose-elsewhere");
        let (dir, docs) = folder(&t, "Documents");
        let mut s = Shown::over(&t, Panel::Export, &docs);
        s.o.click_on(backup::BACK_UP_AS);
        // She goes to the overview while the chooser shows, and chooses there.
        s.o.state.open(Panel::Overview);
        s.o.sync();
        let chosen = dir.join("while away.db");
        s.chooser
            .answer(Answer::Chosen(chosen.to_str().unwrap().to_owned()));
        s.o.sync();
        assert!(chosen.is_file());
        // What it came to is said on the tab when she comes back to it.
        s.o.state.open(Panel::Export);
        s.o.sync();
        assert!(s.o.says(&backup::backed_up(chosen.to_str().unwrap())));
        // And cleared once she has seen it and left.
        s.o.state.open(Panel::Overview);
        s.o.sync();
        s.o.state.open(Panel::Export);
        s.o.sync();
        assert_eq!(s.o.state.backup.result.get_untracked(), None);
    }

    #[test]
    fn with_no_chooser_each_panel_says_so_and_what_still_works() {
        let t = Throwaway::seeded("choose-none");
        let (dir, docs) = folder(&t, "Documents");
        let mut s = Shown::over(&t, Panel::Export, &docs);
        s.o.click_on(backup::BACK_UP_AS);
        let why = "the desktop has no file chooser's portal";
        s.chooser.answer(Answer::Failed(why.into()));
        s.o.sync();
        let line = unavailable(why, backup::WITHOUT_A_CHOOSER);
        let at = s.o.text(&line);
        assert_eq!(s.o.drawn_in(at), token(WARN_AMBER));
        // The backup still writes to its own name.
        s.o.click_on(backup::BACK_UP_NOW);
        assert!(dir.join("minka-ledger-2026-12-05.db").is_file());
        // The brief and the import tab say it too, with what works there.
        s.o.state.open(Panel::Import);
        s.o.sync();
        assert!(s.o.says(&unavailable(why, import::WITHOUT_A_CHOOSER)));
        s.o.state.open(Panel::Brief);
        s.o.sync();
        assert!(s.o.says(&unavailable(why, brief::WITHOUT_A_CHOOSER)));
        // Until a chooser is used again.
        s.o.click_on(brief::SAVE);
        s.chooser.answer(Answer::Cancelled);
        s.o.sync();
        assert!(!s.o.says(&unavailable(why, brief::WITHOUT_A_CHOOSER)));
    }

    #[test]
    fn a_window_given_no_chooser_says_it_has_none() {
        // A test or a picture that attaches no stand-in: the question is
        // answered at once, and nothing else happens.
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state
            .chooser
            .ask(Asker::Backup, Ask::save("x"), |_| panic!("chosen"));
        assert_eq!(state.chooser.shows.get_untracked(), None);
        assert_eq!(state.chooser.failed.get_untracked().as_deref(), Some(NO_CHOOSER));
    }

    #[test]
    fn a_button_that_opens_a_chooser_moves_nothing_beside_it_as_its_words_change() {
        // Nothing is written: the backups' folder is only shown.
        let t = Throwaway::seeded("choose-width");
        let mut s = Shown::over(&t, Panel::Brief, &format!("{HOME}/Documents"));
        let middle = |r: RectI| r.x * 2 + r.width;
        // Each button that opens a chooser, on its tab, with what is
        // beside it: "choosing…" is in the middle of where its words were,
        // and what is beside it stays where it was. The backup's name is
        // the end of its path, which follows "Back up as…".
        for (panel, label, beside) in [
            (Panel::Brief, brief::SAVE, &[brief::COPY, brief::REFRESH][..]),
            (
                Panel::Export,
                backup::BACK_UP_AS,
                &[backup::BACK_UP_NOW, "/minka-ledger-2026-12-05.db"][..],
            ),
            (Panel::Export, backup::JSON_TO, &[backup::WRITE_CSV, backup::CSV_TO][..]),
            (Panel::Export, backup::CSV_TO, &[backup::JSON_TO][..]),
            (Panel::Import, import::CHOOSE_FILE, &[][..]),
        ] {
            s.o.state.open(panel);
            s.o.sync();
            let words = s.o.text(label);
            let around: Vec<RectI> = beside.iter().map(|b| s.o.text(b)).collect();
            s.o.click_on(label);
            let choosing = s.o.text(CHOOSING);
            assert!(
                (middle(choosing) - middle(words)).abs() <= 1,
                "{label:?}: {words:?} then {choosing:?}"
            );
            let now: Vec<RectI> = beside.iter().map(|b| s.o.text(b)).collect();
            assert_eq!(now, around, "beside {label:?}");
            s.chooser.answer(Answer::Cancelled);
            s.o.sync();
            assert_eq!(s.o.text(label), words);
        }
        // The brief's says "Saving…" while it writes, and moves nothing
        // either.
        s.o.state.open(Panel::Brief);
        s.o.sync();
        let save = s.o.text(brief::SAVE);
        let around = (s.o.text(brief::COPY), s.o.text(brief::REFRESH));
        s.o.state.brief.saving.set(true);
        s.o.sync();
        let saving = s.o.text(buttons::SAVING);
        assert!((middle(saving) - middle(save)).abs() <= 1, "{save:?} then {saving:?}");
        assert_eq!((s.o.text(brief::COPY), s.o.text(brief::REFRESH)), around);
    }

    #[test]
    fn a_path_too_long_for_its_line_gives_way_in_its_folder_and_keeps_its_name() {
        // A folder for documents deeper than the window is wide: the
        // backup's path and the copies' folder are cut before the name,
        // which shows whole, in the window.
        let t = Throwaway::seeded("choose-long-path");
        let deep = format!("{HOME}/Documents/{}", "a folder with a long name/".repeat(8));
        let deep = deep.trim_end_matches('/').to_owned();
        let mut s = Shown::over(&t, Panel::Export, &deep);
        let texts = s.o.texts();
        let shown = |whole: bool, words: &str| {
            texts
                .iter()
                .find(|(text, _)| if whole { text == words } else { text.starts_with(words) })
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("{words:?} does not show"))
        };
        // How wide a name is, whole, in the line's monospace.
        let style = Style::default()
            .font_family(MONO_FAMILY)
            .text_size(FONT_SIZE - 2.0)
            .line_height(LineHeight::Normal);
        // The copies' line is a folder: its name is the slash at its end.
        for (folder, words) in [
            ("~/Documents/a folder", "/minka-ledger-2026-12-05.db"),
            ("into ~/Documents/a folder", "/"),
        ] {
            let (folder, name) = (shown(false, folder), shown(true, words));
            assert!(name.x >= folder.x + folder.width - 1, "{folder:?} then {name:?}");
            assert!(name.x + name.width <= crate::frame::WIDTH, "{name:?} is cut");
            let whole = svg::measure_text(words, &style).0;
            assert!(name.width as f32 + 1.0 >= whole, "{words:?} is {name:?}, not {whole} wide");
        }
    }

    #[test]
    fn a_chooser_holds_the_writes_of_its_own_tab_alone() {
        let t = Throwaway::seeded("choose-own-tab");
        let (dir, docs) = folder(&t, "Documents");
        let mut s = Shown::over(&t, Panel::Brief, &docs);
        s.o.click_on(brief::SAVE);
        assert!(s.o.state.chooser.holds(Panel::Brief));
        assert!(!s.o.state.chooser.holds(Panel::Export));
        // On the back up tab, the brief's chooser holds no write; only what
        // would open a second chooser is off.
        s.o.state.open(Panel::Export);
        s.o.sync();
        let writes = [backup::BACK_UP_NOW, backup::WRITE_JSON, backup::WRITE_CSV];
        for label in writes {
            assert!(!is_off(label), "{label:?} is off while another tab's chooser shows");
        }
        for label in [backup::BACK_UP_AS, backup::JSON_TO, backup::CSV_TO] {
            assert!(is_off(label), "{label:?} would open a second chooser");
        }
        s.o.click_on(backup::BACK_UP_NOW);
        assert!(dir.join("minka-ledger-2026-12-05.db").is_file());
        s.o.click_on(backup::WRITE_CSV);
        assert!(dir.join("minka-ledger-2026-12-05.csv").is_file());
        assert_eq!(s.chooser.waiting(), 1);
        // The tab's own chooser holds every write of the tab.
        s.chooser.answer(Answer::Cancelled);
        s.o.sync();
        s.o.click_on(backup::BACK_UP_AS);
        assert!(s.o.state.chooser.holds(Panel::Export));
        for label in writes {
            assert!(is_off(label), "{label:?} is on while its tab's chooser shows");
        }
    }

    #[test]
    fn a_file_chosen_to_write_to_that_is_the_books_own_is_refused_and_nothing_is_sent() {
        let t = Throwaway::seeded("choose-books-own");
        let (_, docs) = folder(&t, "Documents");
        let at = t.dir.0.clone();
        let (book, wal) = (at.join("book.db"), at.join("book.db-wal"));
        assert!(wal.is_file(), "the book keeps a -wal beside it");
        std::os::unix::fs::symlink(&at, at.join("through")).unwrap();
        let through = at.join("through").join("book.db");
        let before = (std::fs::read(&book).unwrap(), std::fs::read(&wal).unwrap());
        let mut s = Shown::over_its_book(&t, Panel::Export, &docs);
        let writes = |s: &Shown| {
            s.asked
                .borrow()
                .iter()
                .filter(|(_, params)| params.get("path").is_some())
                .map(|(method, _)| method.clone())
                .collect::<Vec<_>>()
        };
        let state = s.o.state;
        let (result, side, saved) = (state.backup.result, state.backup.side, state.brief.saved);
        let said: [(Panel, &str, Signal<Option<Said>>); 4] = [
            (Panel::Export, backup::BACK_UP_AS, result),
            (Panel::Export, backup::JSON_TO, side),
            (Panel::Export, backup::CSV_TO, side),
            (Panel::Brief, brief::SAVE, saved),
        ];
        for (panel, label, said) in &said {
            state.open(*panel);
            s.o.sync();
            for own in [&book, &wal, &through] {
                s.o.click_on(label);
                s.chooser.answer(Answer::Chosen(own.to_str().unwrap().to_owned()));
                s.o.sync();
                let what = said.get_untracked();
                assert_eq!(what, Some(Said::error(BOOKS_OWN)), "{label:?} {own:?}");
                let line = s.o.in_the_panel(BOOKS_OWN);
                assert_eq!(s.o.drawn_in(line), token(WARN_AMBER));
                assert!(writes(&s).is_empty(), "{label:?} sent {own:?}");
            }
        }
        // A backup's name with no dot is written with ".db" added: "book" is the book.
        state.open(Panel::Export);
        s.o.sync();
        s.o.click_on(backup::BACK_UP_AS);
        s.chooser.answer(Answer::Chosen(at.join("book").to_str().unwrap().to_owned()));
        s.o.sync();
        assert_eq!(result.get_untracked(), Some(Said::error(BOOKS_OWN)), "book, as book.db");
        assert!(writes(&s).is_empty(), "book sent as book.db");
        assert_eq!((std::fs::read(&book).unwrap(), std::fs::read(&wal).unwrap()), before);
        assert_eq!(state.backup.naming.get_untracked().folder, docs, "nothing adopted");
        // Another name in the same folder is sent, and written.
        let others = ["other.db", "other.json", "other.csv", "brief.json"];
        for ((panel, label, said), other) in said.iter().zip(others) {
            state.open(*panel);
            s.o.sync();
            let other = at.join(other);
            s.o.click_on(label);
            s.chooser.answer(Answer::Chosen(other.to_str().unwrap().to_owned()));
            s.o.sync();
            assert!(other.is_file(), "{label:?}: {:?}", said.get_untracked());
        }
        assert_eq!(
            writes(&s),
            [reply::SNAPSHOT, reply::BUNDLE, reply::EXPORT_CSV, reply::BRIEF]
        );
    }
}
