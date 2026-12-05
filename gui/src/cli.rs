//! The command line: `minkaledger` opens the window, over the book that
//! `--db`, `$MINKA_LEDGER_DB` or `--default-book` names, and
//! `minkaledger --shot <view> <file.png>` draws the window into a picture
//! instead.
//!
//! The arguments are read strictly. One that is not known, a flag without
//! its value or a flag given twice is a usage error with exit status 2, and
//! nothing is started: a mistyped `--db` must never open the window on
//! another book.
//!
//! Only the window claims the one-instance lock (`instance.rs`), and before
//! it works out which book to open (`rail.rs`): a second launch ends at
//! once with status 0, and a picture, the help and a usage error never
//! claim, so they run beside an open window.
//!
//! This is also the one place that hands over the process's own world
//! (`rail::World::process`): its environment, the directory it was started
//! in, and the core's rule for where the default book is. Everything else
//! is handed a world, and a test hands in its own.

use crate::core;
use crate::frame::{self, Opening};
use crate::instance;
use crate::rail::{self, Rail, World};
use crate::shot::{self, SCALES, Shot, View};
use crate::state::{Nav, Panel};
use crate::today;
use chrono::NaiveDate;
use minka_instance::Claim;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

/// The usage text, but for the panels' names: [`usage`] is the whole of it.
const USAGE: &str = "\
usage: minkaledger [--db <file> | --default-book] [--nav <kind>]
       minkaledger --shot <view> <file.png> [--scale <n>] [--nav <kind>]
                   [--panel <name>] [--book <file>] [--today <date>]
       minkaledger --help

MinkaLedger's window. It opens the book that is named, and closing the
window ends it.

The book is the first of these that is given:

  --db <file>       this book
  MINKA_LEDGER_DB   the book this variable names, when it is set and not
                    empty
  --default-book    the default book: $XDG_DATA_HOME/minka-ledger/book.db,
                    which is ~/.local/share/minka-ledger/book.db when that
                    variable is unset. Its directory is made if it is not
                    there

With none of them the window opens no book: it says so, says what to pass,
and starts no ledger core. --db and --default-book together are refused. A
path that is not absolute is taken from the directory minkaledger was
started in, and the header shows the absolute path of the book that is
open. A book that is not there is made, empty, by the core; a book of an
older minka-ledger is brought up to this one's, after which the older one
no longer opens it.

The ledger core is a process of its own: $MINKA_LEDGER_BIN when that is set
and not empty, else this program under the name minka-ledger. It is always
started with --db and the book's absolute path. If it exits, the header says
so and shows the last line it wrote to its stderr, and it is not started
again: close the window and open it again.

One window is open in a session at a time: the window holds
$XDG_RUNTIME_DIR/minkaledger.lock. Started while one is open, minkaledger
ends at once with status 0 and that window comes to the front, with the
book it has; the options this one was given are not used, which it says.
--shot and --help open no window, so they run beside one that is open.

  --nav <kind>      where the navigation is: toggles (a row of toggle
                    buttons in the header; the one used when this is left
                    out), tabs (tabs under the header) or drawer (a column
                    on the left)

--shot draws the window into a PNG file and exits, for checking the look.
It opens no window, starts no ledger core, claims no lock and talks to no
compositor: what it shows of a book it reads in this process, from a book
of its own under $XDG_CACHE_HOME/minka-ledger (~/.cache/minka-ledger when
that variable is unset), never from the book --db, MINKA_LEDGER_DB or
--default-book would name.

  <view>            refusal: the window with no book named;
                    empty: the window over a new book;
                    seeded: the window over a small book that is always the
                    same: two accounts of your own in two currencies, what
                    they are paid from and into, six payments, one recurring
                    payment and one scenario;
                    stopped: the window once its core has exited because it
                    could not open its book
  <file.png>        where the picture goes. Its name has to end in .png. A
                    PNG file of that name is replaced; any other file of
                    that name is left as it is, and no picture is written
  --scale <n>       the output's scale, from 0.5 to 4; 1 when left out. The
                    window is 900x620 logical pixels, so 1.25 draws 1125x775
  --panel <name>    the panel that shows, overview when left out. Not for
                    refusal, which has no panels. The names:
                    @PANELS@
  --book <file>     for empty and seeded: make the picture's book here and
                    keep it, to open the window on afterwards with --db. The
                    file has to be inside $XDG_CACHE_HOME/minka-ledger, once
                    the links in its directory are followed, and must not be
                    there yet: a picture never opens a book that exists.
                    When it is left out the book is made in that directory,
                    as picture-<view>.db, and removed once it is drawn
  --today <date>    the date the picture is as of, as 2026-12-05; today's
                    when left out. With it, the same command draws the same
                    picture on any day

Exit status: 0 done, or a window was already open; 1 the window or the
picture failed; 2 usage, or a --book that may not be used.";

/// Where [`USAGE`] names the panels.
const PANELS: &str = "@PANELS@";

/// The usage text: [`USAGE`] with the names `--panel` takes where it marks
/// them. They are `Panel::names()`, so a panel is named here by being in
/// `Panel::ALL`, and they are set as the text around them is: after 20
/// spaces, in lines of no more than 76 letters.
pub fn usage() -> String {
    USAGE.replace(PANELS, &wrapped(&Panel::names(), 20, 76))
}

/// `list`, whose items have ", " between them, broken after a comma into
/// lines that are no longer than `width` once each starts after `indent`
/// spaces. The spaces of the first line are the caller's; the others get
/// theirs here.
fn wrapped(list: &str, indent: usize, width: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    for item in list.split(", ") {
        match lines.last_mut() {
            // Room for ", " and the item, and one letter over for the comma
            // that may follow it.
            Some(line) if indent + line.len() + 2 + item.len() < width => {
                line.push_str(", ");
                line.push_str(item);
            }
            Some(line) => {
                line.push(',');
                lines.push(item.to_owned());
            }
            None => lines.push(item.to_owned()),
        }
    }
    lines.join(&format!("\n{}", " ".repeat(indent)))
}

/// What the window is asked to open with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    /// `--db`: the book.
    pub db: Option<PathBuf>,
    /// `--default-book`: the default book, if nothing else names one.
    pub default_book: bool,
    /// `--nav`: where the navigation is, in place of the QML's row of
    /// toggle buttons.
    pub nav: Option<Nav>,
}

/// What the arguments ask for.
#[derive(Debug, PartialEq)]
pub enum Request {
    /// Open the window.
    Window(Options),
    /// Draw the window into a file.
    Shot(Shot),
    Help,
}

/// Reads the arguments after the program's name. The error says what is
/// wrong with them.
pub fn parse(args: &[OsString]) -> Result<Request, String> {
    let mut help = false;
    let mut options = Options::default();
    let mut shot: Option<(View, PathBuf)> = None;
    let mut scale: Option<f64> = None;
    let mut panel: Option<Panel> = None;
    let mut book: Option<PathBuf> = None;
    let mut today: Option<NaiveDate> = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        // What follows a flag, which has to be there.
        let mut value =
            |flag: &str, what: &str| rest.next().ok_or_else(|| format!("{flag} needs {what}"));
        let text = |given: &OsString, what: &str| {
            given
                .to_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("the {what} is not UTF-8"))
        };
        let once = |given: bool, flag: &str| {
            if given {
                Err(format!("{flag} is given twice"))
            } else {
                Ok(())
            }
        };
        match arg.to_str() {
            Some("--help" | "-h") => help = true,
            Some("--db") => {
                once(options.db.is_some(), "--db")?;
                options.db = Some(file(value("--db", "a book's file")?, "--db", "a book's file")?);
            }
            Some("--default-book") => {
                once(options.default_book, "--default-book")?;
                options.default_book = true;
            }
            Some("--nav") => {
                once(options.nav.is_some(), "--nav")?;
                let name = text(value("--nav", "a kind of navigation")?, "kind of navigation")?;
                options.nav = Some(Nav::named(&name).ok_or_else(|| {
                    format!("no navigation is named {name:?}; they are: {}", Nav::names())
                })?);
            }
            Some("--shot") => {
                once(shot.is_some(), "--shot")?;
                let name = text(value("--shot", "a view and a file")?, "view")?;
                let view = View::named(&name).ok_or_else(|| {
                    format!("no view is named {name:?}; the views are: {}", View::names())
                })?;
                let png = picture(value("--shot", "a file after the view")?)?;
                shot = Some((view, png));
            }
            Some("--scale") => {
                once(scale.is_some(), "--scale")?;
                let given = text(value("--scale", "a number")?, "scale")?;
                let wanted = given
                    .parse::<f64>()
                    .ok()
                    .filter(|scale| SCALES.contains(scale))
                    .ok_or_else(|| {
                        format!(
                            "--scale takes a number from {} to {}, not {given:?}",
                            SCALES.start(),
                            SCALES.end()
                        )
                    })?;
                scale = Some(wanted);
            }
            Some("--panel") => {
                once(panel.is_some(), "--panel")?;
                let name = text(value("--panel", "a panel's name")?, "panel")?;
                panel = Some(Panel::named(&name).ok_or_else(|| {
                    format!("no panel is named {name:?}; the panels are: {}", Panel::names())
                })?);
            }
            Some("--book") => {
                once(book.is_some(), "--book")?;
                book = Some(file(value("--book", "a book's file")?, "--book", "a book's file")?);
            }
            Some("--today") => {
                once(today.is_some(), "--today")?;
                let given = text(value("--today", "a date")?, "date")?;
                today = Some(today::from_iso(&given).ok_or_else(|| {
                    format!("--today takes a date as 2026-12-05, not {given:?}")
                })?);
            }
            _ => return Err(format!("unknown argument {:?}", arg.to_string_lossy())),
        }
    }
    if options.db.is_some() && options.default_book {
        return Err(
            "--db names a book and --default-book asks for the default one: give one of them"
                .into(),
        );
    }
    let Some((view, png)) = shot else {
        for (given, flag) in [
            (scale.is_some(), "--scale"),
            (panel.is_some(), "--panel"),
            (book.is_some(), "--book"),
            (today.is_some(), "--today"),
        ] {
            if given {
                return Err(format!("{flag} is only for --shot"));
            }
        }
        return Ok(if help {
            Request::Help
        } else {
            Request::Window(options)
        });
    };
    if options.db.is_some() || options.default_book {
        return Err(
            "--shot draws a book of its own and never the one --db or --default-book names; \
             --book says where it is made"
                .into(),
        );
    }
    if book.is_some() && !view.has_a_book() {
        return Err(format!(
            "--book is for a picture of a book, empty or seeded, and {} draws none",
            view.name()
        ));
    }
    if panel.is_some() && view == View::Refusal {
        return Err("--panel is not for refusal, which has no panels".into());
    }
    if help {
        return Ok(Request::Help);
    }
    Ok(Request::Shot(Shot {
        view,
        file: png,
        scale: scale.unwrap_or(1.0),
        nav: options.nav.unwrap_or_default(),
        panel: panel.unwrap_or_default(),
        book,
        today,
    }))
}

/// The file an argument names. An empty name is an error, and so is a name
/// spelt as a flag is, with one dash or with two: that is a file left out
/// with the next flag in its place, and taking it for the file would also
/// lose the flag. A dash alone is a name.
fn file(given: &OsString, flag: &str, what: &str) -> Result<PathBuf, String> {
    if given.is_empty() {
        return Err(format!("{flag} needs {what}, and the name given is empty"));
    }
    let bytes = given.as_encoded_bytes();
    if bytes.len() > 1 && bytes[0] == b'-' {
        return Err(format!(
            "{flag} needs {what}, and {:?} is spelt as a flag (a file of that name is ./{})",
            given.to_string_lossy(),
            given.to_string_lossy()
        ));
    }
    Ok(PathBuf::from(given))
}

/// The file a picture goes to: [`file`], whose name has to end in `.png`.
/// A picture is written in place of what is at its name, so a name that is
/// not a picture's is refused before anything is drawn or made: one given
/// by mistake, a book's above all, is then never replaced by a picture.
fn picture(given: &OsString) -> Result<PathBuf, String> {
    let png = file(given, "--shot", "a file")?;
    if !given.as_encoded_bytes().ends_with(b".png") {
        return Err(format!(
            "--shot writes a PNG picture, so its file's name has to end in .png, and {:?} does \
             not: a picture is never written over a file that is not one",
            given.to_string_lossy()
        ));
    }
    Ok(png)
}

/// Runs the command line and returns the exit status.
pub fn run(args: &[OsString]) -> u8 {
    run_as(args, &World::process(), instance::claim, frame::open)
}

/// [`run`], with the world, the claim of the one-instance lock and the
/// opening of the window handed in. `run` hands in the process's own
/// world, the session's lock and the real window; a test hands in its own,
/// so it never reads the environment it runs in, never claims the
/// session's lock and never opens a window or starts a core.
///
/// Only the window claims, and before the rail is asked which book to
/// open: for a launch that is turned away the default book's directory is
/// not made. A picture, the help and a usage error end without `claim`
/// being called.
pub(crate) fn run_as(
    args: &[OsString],
    world: &World,
    claim: impl FnOnce() -> Claim,
    open: impl FnOnce(Opening) -> Result<(), String>,
) -> u8 {
    let request = match parse(args) {
        Ok(request) => request,
        Err(why) => {
            minka_note::note!("minkaledger: {why}\n{}", usage());
            return 2;
        }
    };
    let done = match request {
        Request::Help => {
            let _ = writeln!(std::io::stdout().lock(), "{}", usage());
            return 0;
        }
        Request::Shot(shot) => match shot::write(&shot, world) {
            Ok(()) => Ok(()),
            Err(shot::Failed::Usage(why)) => {
                minka_note::note!("minkaledger: {why}");
                return 2;
            }
            Err(shot::Failed::Drawing(why)) => Err(why),
        },
        Request::Window(options) => {
            let held = match claim() {
                Claim::Primary(held) => held,
                Claim::Duplicate => {
                    // Only read: the default book is not asked for.
                    let variable = rail::named_by_variable(world).is_some();
                    minka_note::note!(
                        "minkaledger: {}",
                        instance::already_open(&options, variable)
                    );
                    return 0;
                }
            };
            opening(&options, world).and_then(|opening| {
                // From here on a launch that is turned away raises this
                // window.
                instance::raise_on_launch(held, minka_ipc::IpcClient::socket_path());
                open(opening)
            })
        }
    };
    match done {
        Ok(()) => 0,
        Err(e) => {
            minka_note::note!("minkaledger: {e}");
            1
        }
    }
}

/// What the window opens with, once this process is the one MinkaLedger of
/// the session: the book the rail gives, or none, which it notes either
/// way, and the core's program from `$MINKA_LEDGER_BIN`.
pub(crate) fn opening(options: &Options, world: &World) -> Result<Opening, String> {
    let rail = rail::resolve(options.db.as_deref(), options.default_book, world)?;
    match &rail {
        Rail::Book(book) => minka_note::note!("minkaledger: the book is {book}"),
        Rail::Refused => minka_note::note!(
            "minkaledger: no book was named (--db, MINKA_LEDGER_DB or --default-book), so none \
             is opened and no ledger core is started"
        ),
    }
    Ok(Opening {
        rail,
        nav: options.nav.unwrap_or_default(),
        bin: (world.var)(core::LEDGER_BIN),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::tests::Scratch;
    use crate::rail::tests::world;
    use crate::today::tests::day;
    use std::os::unix::ffi::OsStringExt;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    fn parsed(list: &[&str]) -> Result<Request, String> {
        parse(&args(list))
    }

    fn shot(view: View, file: &str) -> Shot {
        Shot {
            view,
            file: file.into(),
            scale: 1.0,
            nav: Nav::Toggles,
            panel: Panel::Overview,
            book: None,
            today: None,
        }
    }

    #[test]
    fn no_arguments_open_the_window_with_no_book_named() {
        assert_eq!(parsed(&[]), Ok(Request::Window(Options::default())));
        assert_eq!(Options::default().db, None);
        assert!(!Options::default().default_book);
    }

    #[test]
    fn the_book_and_the_navigation_are_carried_to_the_window() {
        assert_eq!(
            parsed(&["--db", "try.db"]),
            Ok(Request::Window(Options {
                db: Some("try.db".into()),
                ..Options::default()
            }))
        );
        assert_eq!(
            parsed(&["--default-book", "--nav", "drawer"]),
            Ok(Request::Window(Options {
                default_book: true,
                nav: Some(Nav::Drawer),
                ..Options::default()
            }))
        );
        assert_eq!(
            parsed(&["--nav", "tabs", "--db", "-"]),
            Ok(Request::Window(Options {
                db: Some("-".into()),
                nav: Some(Nav::Tabs),
                ..Options::default()
            }))
        );
    }

    #[test]
    fn db_and_default_book_together_are_refused() {
        for list in [
            &["--db", "try.db", "--default-book"][..],
            &["--default-book", "--db", "try.db"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.contains("give one of them"), "{why}");
        }
        // With status 2, and nothing claimed or opened.
        let (world, asked) = world(None);
        let status = run_as(
            &args(&["--db", "try.db", "--default-book"]),
            &world,
            || panic!("claimed"),
            |_| panic!("opened"),
        );
        assert_eq!(status, 2);
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn what_is_not_known_is_an_error_and_never_the_window() {
        for list in [
            &["--dbb", "x.db"][..],
            &["x.db"][..],
            &["--default"][..],
            &["--shot"][..],
            &["--shot", "empty"][..],
            &["--shot", "nothing", "a.png"][..],
            &["--nav"][..],
            &["--nav", "rail"][..],
            &["--db"][..],
            &["--db", ""][..],
            &["--db", "--default-book"][..],
            &["--db", "-x"][..],
            &["--shot", "empty", "--scale"][..],
            &["--shot", "empty", "a.png", "--scale", "9"][..],
            &["--shot", "empty", "a.png", "--scale", "big"][..],
            &["--shot", "empty", "a.png", "--panel", "nowhere"][..],
            &["--shot", "empty", "a.png", "--today", "5/12/2026"][..],
            &["--shot", "empty", "a.png", "--book"][..],
        ] {
            assert!(parsed(list).is_err(), "{list:?}");
            let (world, _) = world(None);
            assert_eq!(
                run_as(&args(list), &world, || panic!("claimed"), |_| panic!("opened")),
                2,
                "{list:?}"
            );
        }
        let odd = OsString::from_vec(b"--\xff".to_vec());
        assert!(parse(&[odd]).is_err());
    }

    #[test]
    fn a_flag_given_twice_is_an_error() {
        for list in [
            &["--db", "a.db", "--db", "b.db"][..],
            &["--default-book", "--default-book"][..],
            &["--nav", "tabs", "--nav", "tabs"][..],
            &["--shot", "empty", "a.png", "--shot", "empty", "b.png"][..],
            &["--shot", "empty", "a.png", "--scale", "1", "--scale", "2"][..],
            &["--shot", "empty", "a.png", "--panel", "graph", "--panel", "graph"][..],
            &["--shot", "empty", "a.png", "--today", "2026-12-05", "--today", "2026-12-05"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.ends_with("is given twice"), "{list:?}: {why}");
        }
    }

    #[test]
    fn a_shot_names_a_view_and_a_file_and_takes_its_options_in_any_order() {
        assert_eq!(
            parsed(&["--shot", "refusal", "a.png"]),
            Ok(Request::Shot(shot(View::Refusal, "a.png")))
        );
        for (name, view) in View::ALL {
            assert_eq!(
                parsed(&["--shot", name, "a.png"]),
                Ok(Request::Shot(shot(view, "a.png")))
            );
        }
        let all = Shot {
            scale: 1.25,
            nav: Nav::Drawer,
            panel: Panel::Graph,
            book: Some("b.db".into()),
            today: Some(day(2026, 12, 5)),
            ..shot(View::Seeded, "a.png")
        };
        assert_eq!(
            parsed(&[
                "--shot", "seeded", "a.png", "--scale", "1.25", "--nav", "drawer", "--panel",
                "graph", "--book", "b.db", "--today", "2026-12-05",
            ]),
            Ok(Request::Shot(all.clone()))
        );
        assert_eq!(
            parsed(&[
                "--today", "2026-12-05", "--book", "b.db", "--panel", "graph", "--nav", "drawer",
                "--scale", "1.25", "--shot", "seeded", "a.png",
            ]),
            Ok(Request::Shot(all))
        );
    }

    #[test]
    fn a_shot_takes_no_book_of_the_windows_and_its_options_are_only_its_own() {
        for list in [
            &["--shot", "empty", "a.png", "--db", "x.db"][..],
            &["--shot", "empty", "a.png", "--default-book"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.contains("--shot draws a book of its own"), "{why}");
        }
        for flag in [
            &["--scale", "2"][..],
            &["--panel", "graph"][..],
            &["--book", "b.db"][..],
            &["--today", "2026-12-05"][..],
        ] {
            let why = parsed(flag).unwrap_err();
            assert_eq!(why, format!("{} is only for --shot", flag[0]));
        }
        // A view that draws no book takes none, and refusal has no panels.
        for view in ["refusal", "stopped"] {
            let why = parsed(&["--shot", view, "a.png", "--book", "b.db"]).unwrap_err();
            assert!(why.contains("draws none"), "{why}");
        }
        assert!(parsed(&["--shot", "refusal", "a.png", "--panel", "graph"]).is_err());
        assert!(parsed(&["--shot", "stopped", "a.png", "--panel", "graph"]).is_ok());
    }

    #[test]
    fn help_is_asked_for_alone_or_beside_what_is_valid() {
        assert_eq!(parsed(&["--help"]), Ok(Request::Help));
        assert_eq!(parsed(&["-h"]), Ok(Request::Help));
        assert_eq!(parsed(&["--db", "x.db", "--help"]), Ok(Request::Help));
        assert_eq!(parsed(&["--shot", "empty", "a.png", "--help"]), Ok(Request::Help));
        assert!(parsed(&["--help", "--dbb"]).is_err());
    }

    #[test]
    fn the_usage_names_every_view_panel_and_navigation_and_the_rail() {
        let usage = usage();
        for (name, _) in View::ALL {
            assert!(usage.contains(&format!("{name}: ")), "{name}");
        }
        for (name, _) in Nav::ALL {
            assert!(usage.contains(name), "{name}");
        }
        // The panels' names are `Panel::names()`, wherever the lines break.
        assert!(!usage.contains(PANELS));
        let words: Vec<&str> = usage.split_whitespace().collect();
        let listed = format!("The names: {} ", Panel::names());
        assert!(words.join(" ").contains(&listed), "{usage}");
        assert_eq!(Panel::default().id(), "overview", "the one it says is shown");
        // Set as the rest is: no line longer than the others, and the
        // list's own lines under one another.
        assert!(usage.lines().all(|line| line.len() <= 76), "{usage}");
        assert!(
            usage.contains(
                "\n                    overview, payment, recurring, new-recurring,\
                 \n                    hypothetical, import, back-up, payments, graph, what-if,\
                 \n                    brief, currencies, empty-book\n"
            ),
            "{usage}"
        );
        assert_eq!(wrapped("a, bb, ccc, dddd", 2, 9), "a, bb,\n  ccc,\n  dddd");
        assert_eq!(wrapped("alone", 2, 3), "alone");
        assert!(usage.contains("With none of them the window opens no book"));
        assert!(usage.contains("--db and --default-book together are refused"));
        assert!(usage.contains("It is always\nstarted with --db and the book's absolute path"));
        assert!(usage.contains("One window is open in a session at a time"));
        assert!(usage.contains("900x620 logical pixels, so 1.25 draws 1125x775"));
        assert!(usage.contains("Its name has to end in .png"));
    }

    #[test]
    fn a_pictures_file_has_to_be_named_as_a_png_is() {
        for name in ["book.db", "out", "out.png.db", "out.PNG", "png", "out.png/", "out.png "] {
            let why = parsed(&["--shot", "refusal", name]).unwrap_err();
            assert!(why.contains("has to end in .png"), "{name}: {why}");
            assert!(why.contains(&format!("{name:?}")), "{name}: {why}");
        }
        for name in ["a.png", "./deep/in.here/a.png", ".png", "/abs/a.b.png"] {
            assert_eq!(
                parsed(&["--shot", "refusal", name]),
                Ok(Request::Shot(shot(View::Refusal, name))),
                "{name}"
            );
        }
        // A book named where the picture's file goes is refused by its
        // name, whatever the view: status 2, with the book as it was.
        let scratch = Scratch::new("cli-not-png");
        let book = scratch.0.join("book.db");
        drop(minka_ledger::Book::open(book.to_str().unwrap()).unwrap());
        let before = std::fs::read(&book).unwrap();
        assert!(before.starts_with(b"SQLite format 3\0"));
        let (world, _) = world(None);
        for (view, _) in View::ALL {
            let list = ["--shot", view, book.to_str().unwrap()];
            assert_eq!(
                run_as(&args(&list), &world, || panic!("claimed"), |_| panic!("opened")),
                2,
                "{view}"
            );
        }
        assert_eq!(std::fs::read(&book).unwrap(), before);
        // And a name that is no picture's makes no file.
        let out = scratch.0.join("out");
        let list = ["--shot", "refusal", out.to_str().unwrap()];
        assert_eq!(
            run_as(&args(&list), &world, || panic!("claimed"), |_| panic!("opened")),
            2
        );
        assert!(!out.exists());
    }

    /// What the window would be opened with, for the options `list` gives,
    /// in `world`.
    fn opened(list: &[&str], world: &World) -> Opening {
        let Ok(Request::Window(options)) = parsed(list) else {
            panic!("{list:?} asks for no window");
        };
        opening(&options, world).unwrap()
    }

    #[test]
    fn with_no_book_named_the_window_opens_on_the_refusal_and_asks_for_no_default() {
        let (world, asked) = world(None);
        assert_eq!(opened(&[], &world).rail, Rail::Refused);
        assert_eq!(opened(&["--nav", "tabs"], &world).rail, Rail::Refused);
        assert_eq!(asked.get(), 0);
        let (empty, asked) = self::world(Some(""));
        assert_eq!(opened(&[], &empty).rail, Rail::Refused);
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn the_window_opens_on_the_book_the_rail_gives_with_its_absolute_path() {
        let book = |opening: Opening| match opening.rail {
            Rail::Book(book) => book.as_str().to_owned(),
            Rail::Refused => panic!("no book"),
        };
        let (world, asked) = world(None);
        assert_eq!(
            book(opened(&["--default-book"], &world)),
            "/data/minka-ledger/book.db"
        );
        assert_eq!(asked.get(), 1);
        assert_eq!(book(opened(&["--db", "try.db"], &world)), "/started/here/try.db");

        let (world, asked) = self::world(Some("/env/book.db"));
        assert_eq!(book(opened(&[], &world)), "/env/book.db");
        assert_eq!(book(opened(&["--default-book"], &world)), "/env/book.db");
        assert_eq!(book(opened(&["--db", "/named.db"], &world)), "/named.db");
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn the_navigation_is_the_qmls_unless_another_is_asked_for_and_the_core_is_the_variables() {
        let mut world = world(None).0;
        assert_eq!(opened(&[], &world).nav, Nav::Toggles);
        assert_eq!(opened(&["--nav", "drawer"], &world).nav, Nav::Drawer);
        assert_eq!(opened(&[], &world).bin, None);
        world.var = Box::new(|key| match key {
            core::LEDGER_BIN => Some("/opt/try/minka-ledger".into()),
            _ => None,
        });
        assert_eq!(
            opened(&[], &world).bin,
            Some(OsString::from("/opt/try/minka-ledger"))
        );
    }

    #[test]
    fn a_book_whose_path_cannot_be_used_is_an_error_and_no_opening() {
        let mut world = world(None).0;
        world.cwd = Box::new(|| Err(std::io::Error::other("gone")));
        // The claim is the session's, so this stops before it would be
        // made: the rail is asked through `opening`. That the launch then
        // ends with status 1 is seen where a claim can be made, in a child
        // process (`instance.rs`,
        // `a_window_that_cannot_open_and_a_book_that_cannot_be_found_end_with_status_1`).
        let Ok(Request::Window(options)) = parsed(&["--db", "relative.db"]) else {
            panic!("a window");
        };
        assert!(opening(&options, &world).is_err());
    }
}
