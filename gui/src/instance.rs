//! One MinkaLedger window in a session, and that window brought to the
//! front when MinkaLedger is started again.
//!
//! The QML had no such rule: a second launch opened a second window and a
//! second core on the same book. So the window claims
//! `$XDG_RUNTIME_DIR/minkaledger.lock` (`minka_instance`) before it works
//! out which book to open, as MinkaConf, MinkaMon and MinkaSyu's window
//! claim theirs. Only the window claims: a picture (`--shot`), the help and
//! a usage error end before it (`cli::run_as`), so they run beside an open
//! window and are never turned away.
//!
//! A launch that finds the lock held ends at once with status 0 and one
//! note ([`already_open`]). It opens no book, and the default book's
//! directory is not made for it. The window that holds the lock hears it
//! (`Event::TurnedAway`) and raises itself (`Instance::raise_on_launch`,
//! which every app with one window shares): a Wayland
//! client cannot activate its own window, so it asks the compositor, which
//! `minka_ipc::raise` does. That is `workspaces.get`, then
//! `windows.activate` for the window whose app id is `frame::APP_ID`,
//! unless that window is in front already, which an activate would
//! minimise.
//!
//! The window that is open keeps the book it was started with. A launch
//! that names another book is turned away all the same, and says what it
//! was given that was not used: its options, and `$MINKA_LEDGER_DB` when
//! that would have named its book.

use crate::cli::Options;
use crate::rail::LEDGER_DB;
use minka_instance::Claim;

/// The lock's name: `$XDG_RUNTIME_DIR/minkaledger.lock`.
pub const NAME: &str = "minkaledger";

/// Claims the lock for this process, which is then the one MinkaLedger of
/// the session, or learns that another holds it.
pub fn claim() -> Claim {
    minka_instance::claim(NAME)
}

/// What a launch says when a MinkaLedger is already open, and it ends: the
/// options it was given, if any, were not used, since the open window
/// keeps the book it was started with. Nor was `$MINKA_LEDGER_DB`, which
/// is named with them when it names a book (`variable`) and `--db` was not
/// given: the launch would have opened that book. So two at most are
/// named: `--db` or the variable, and `--default-book`, which the command
/// line takes with the variable and refuses with `--db` (`cli::parse`).
pub fn already_open(options: &Options, variable: bool) -> String {
    let book = if options.db.is_some() {
        Some("--db")
    } else {
        variable.then_some(LEDGER_DB)
    };
    let unused = match (book, options.default_book.then_some("--default-book")) {
        (None, None) => String::new(),
        (Some(one), None) | (None, Some(one)) => format!("; {one} was not used"),
        (Some(one), Some(other)) => format!("; {one} and {other} were not used"),
    };
    format!("a MinkaLedger is already open and raises its window, so this launch ends{unused}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli;
    use crate::core::tests::Scratch;
    use crate::frame::{self, Opening};
    use crate::rail::{Rail, World};
    use minka_instance::harness::{self, Holder, launched};
    use minka_ipc::fake::{Fake, assert_raised, raise_session, until};
    use serde_json::Value;
    use std::cell::Cell;
    use std::ffi::OsString;
    use std::io::Read;
    use std::path::Path;
    use std::process::{Command, Stdio};

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    /// In place of the window: a test that reaches it has failed.
    fn no_window(_: Opening) -> Result<(), String> {
        panic!("a window would have opened")
    }

    #[test]
    fn a_launch_that_is_turned_away_says_so_and_which_options_it_did_not_use() {
        assert_eq!(
            already_open(&Options::default(), false),
            "a MinkaLedger is already open and raises its window, so this launch ends"
        );
        let said = |db: bool, default_book, variable| {
            already_open(
                &Options {
                    db: db.then(|| "book.db".into()),
                    default_book,
                },
                variable,
            )
        };
        // Every launch that is turned away: the command line refuses --db
        // with --default-book before (`cli::parse`). As given: --db,
        // --default-book and whether MINKA_LEDGER_DB names a book.
        let cases = [
            ((false, false, false), ""),
            ((true, false, false), "; --db was not used"),
            ((false, true, false), "; --default-book was not used"),
            // The variable is named when it names a book, since the launch
            // would have opened that one: alone, and before the default
            // book it goes before.
            ((false, false, true), "; MINKA_LEDGER_DB was not used"),
            (
                (false, true, true),
                "; MINKA_LEDGER_DB and --default-book were not used",
            ),
            // With --db it would not have been used by this launch either,
            // so only the flag is named.
            ((true, false, true), "; --db was not used"),
        ];
        for ((db, default_book, variable), unused) in cases {
            assert_eq!(
                said(db, default_book, variable),
                format!(
                    "a MinkaLedger is already open and raises its window, so this launch \
                     ends{unused}"
                ),
                "{db} {default_book} {variable}"
            );
        }
        assert!(cli::parse(&args(&["--db", "book.db", "--default-book"])).is_err());
    }

    #[test]
    fn a_launch_that_finds_minkaledger_open_ends_with_status_0_and_asks_for_no_book() {
        // Before the rail: the default book is never asked for, so its
        // directory is not made for a launch that opens nothing.
        let (world, asked) = crate::rail::tests::world(None);
        for list in [&[][..], &["--default-book"][..], &["--db", "/try/book.db"][..]] {
            assert_eq!(
                cli::run_as(&args(list), &world, || Claim::Duplicate, no_window),
                0,
                "{list:?}"
            );
        }
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn a_picture_the_help_and_a_usage_error_never_claim() {
        let scratch = Scratch::new("no-claim");
        let png = scratch.0.join("refusal.png");
        let (world, _) = crate::rail::tests::world(None);
        let claims = Cell::new(0);
        let claim = || {
            claims.set(claims.get() + 1);
            Claim::Duplicate
        };
        // With no --today, so as of the local date (`today::local`): the
        // one test that draws so. What it checks, that the file is made and
        // nothing is claimed, is the same whatever the day.
        let shot = ["--shot", "refusal", png.to_str().unwrap()];
        assert_eq!(cli::run_as(&args(&shot), &world, claim, no_window), 0);
        assert!(png.is_file());
        assert_eq!(cli::run_as(&args(&["--help"]), &world, claim, no_window), 0);
        assert_eq!(cli::run_as(&args(&["--db"]), &world, claim, no_window), 2);
        assert_eq!(
            cli::run_as(&args(&["--default-bok"]), &world, claim, no_window),
            2
        );
        assert_eq!(claims.get(), 0);
        // The window is what claims, once.
        assert_eq!(cli::run_as(&[], &world, claim, no_window), 0);
        assert_eq!(claims.get(), 1);
    }

    /// A session with a MinkaLedger window, w7, focused or not, beside
    /// another app's, which is focused when MinkaLedger's is not.
    fn session(focused: bool) -> impl Fn(&Value) -> Option<Value> + Send + 'static {
        raise_session(frame::APP_ID, frame::TITLE, focused)
    }

    /// What a child says once its window would be open, before what it was
    /// opened with.
    const OPENED: &str = "minkaledger-test: opened with ";

    /// Not a test of its own: what [`child`] runs this test binary again
    /// for, and nothing without a role. It is MinkaLedger's command line
    /// with the real claim and the process's own world, in the runtime and
    /// data directories the test gave it, and never the real window or a
    /// core: in place of the window it says which book it was opened with.
    /// "hold" then stays where the window would run until its stdin
    /// closes, and "show" ends at once. "fail" is a window that cannot
    /// open, and "lost" a launch that does not know the directory it was
    /// started in and must not reach a window.
    #[test]
    fn in_a_child() {
        let Some((role, args)) = harness::role() else {
            return;
        };
        let said = |opening: &Opening| match &opening.rail {
            Rail::Book(book) => println!("{OPENED}{book}"),
            Rail::Refused => println!("{OPENED}no book"),
        };
        let status = match role.as_str() {
            "hold" => cli::run_as(&args, &World::process(), claim, |opening| {
                said(&opening);
                let _ = std::io::stdin().read_to_end(&mut Vec::new());
                Ok(())
            }),
            "show" => cli::run_as(&args, &World::process(), claim, |opening| {
                said(&opening);
                Ok(())
            }),
            // The window cannot open: what `frame::open` gives with no
            // compositor to open it on.
            "fail" => cli::run_as(&args, &World::process(), claim, |opening| {
                said(&opening);
                Err("the window could not run: no compositor".into())
            }),
            // The directory it was started in is not known, so a book named
            // by a path that is not absolute cannot be found.
            "lost" => {
                let mut world = World::process();
                world.cwd = Box::new(|| Err(std::io::Error::other("gone")));
                cli::run_as(&args, &world, claim, no_window)
            }
            _ => 9,
        };
        std::process::exit(status.into());
    }

    /// This test binary again, for [`in_a_child`] alone, as `role` with
    /// `args`: a MinkaLedger in a process of its own whose runtime
    /// directory and home are `home`, whose data directory is `home`/data,
    /// and whose session socket is the one a stand-in session of that
    /// directory listens on. Nothing of the session it is run from reaches
    /// it: not its lock, its compositor or a book its environment names.
    fn child(role: &str, home: &Path, args: &[&str]) -> Command {
        let mut command = harness::again("instance::tests::in_a_child", role, args);
        command
            .env("XDG_RUNTIME_DIR", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("HOME", home)
            .env("WAYLAND_DISPLAY", "test")
            .env_remove("MINKA_LEDGER_DB")
            .env_remove("MINKA_LEDGER_BIN")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY")
            .current_dir(home);
        command
    }

    /// A MinkaLedger that holds the lock of `home`, in a process of its
    /// own, once its window would be open.
    fn holding(home: &Path, args: &[&str]) -> Holder {
        Holder::start(
            &mut child("hold", home, args),
            OPENED,
            &home.join("minkaledger.lock"),
        )
    }

    /// A launch with `args` in `home`: its exit status, what it said and
    /// what it noted.
    fn launch(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        launched(&mut child("show", home, args))
    }

    #[test]
    fn a_second_launch_ends_at_once_and_the_first_raises_its_window() {
        let home = Scratch::new("second");
        let socket = home.0.join("shojiwm-test.sock");
        assert!(socket.as_os_str().len() < 108, "{socket:?} is too long");
        let server = Fake::at(socket, session(false));
        let holder = holding(&home.0, &["--db", "first.db"]);

        // The second names another book, which is not opened or made.
        let (status, said, noted) = launch(&home.0, &["--db", "second.db"]);
        assert_eq!(status, Some(0), "{noted}");
        assert!(!said.contains(OPENED), "no window: {said}");
        assert!(
            noted.contains(
                "minkaledger: a MinkaLedger is already open and raises its window, so this \
                 launch ends; --db was not used"
            ),
            "{noted}"
        );
        until("the raise", || server.received().len() >= 2);
        assert_raised(&server.received(), 1, "w7");
        // Nothing made a book: the window's stand-in starts no core.
        assert!(!home.0.join("first.db").exists());
        assert!(!home.0.join("second.db").exists());
        assert_eq!(holder.close(), Some(0));
        drop(server);
    }

    #[test]
    fn a_second_launch_whose_book_the_variable_names_says_the_variable_was_not_used() {
        let home = Scratch::new("second-env");
        let socket = home.0.join("shojiwm-test.sock");
        assert!(socket.as_os_str().len() < 108, "{socket:?} is too long");
        // In front already, so each raise is one request.
        let server = Fake::at(socket, session(true));
        let holder = holding(&home.0, &["--db", "first.db"]);
        let second = |variable: &str, args: &[&str]| {
            launched(child("show", &home.0, args).env("MINKA_LEDGER_DB", variable))
        };
        const TURNED_AWAY: &str =
            "minkaledger: a MinkaLedger is already open and raises its window, so this launch ends";

        // The variable names another book and no flag does: turned away,
        // and told that the variable was not used.
        let (status, said, noted) = second("other.db", &[]);
        assert_eq!(status, Some(0), "{noted}");
        assert!(!said.contains(OPENED), "no window: {said}");
        assert!(
            noted.contains(&format!("{TURNED_AWAY}; MINKA_LEDGER_DB was not used\n")),
            "{noted}"
        );
        // Set and empty, it names no book, so there is nothing to say.
        let (status, _, noted) = second("", &[]);
        assert_eq!(status, Some(0), "{noted}");
        assert!(noted.contains(&format!("{TURNED_AWAY}\n")), "{noted}");
        // With --db the launch would not have read the variable.
        let (status, _, noted) = second("other.db", &["--db", "named.db"]);
        assert_eq!(status, Some(0), "{noted}");
        assert!(
            noted.contains(&format!("{TURNED_AWAY}; --db was not used\n")),
            "{noted}"
        );

        until("the three raises", || server.received().len() >= 3);
        assert_eq!(
            server.methods(),
            ["workspaces.get", "workspaces.get", "workspaces.get"]
        );
        for book in ["first.db", "other.db", "named.db"] {
            assert!(!home.0.join(book).exists(), "{book} was made");
        }
        assert_eq!(holder.close(), Some(0));
        drop(server);
    }

    #[test]
    fn a_window_that_cannot_open_and_a_book_that_cannot_be_found_end_with_status_1() {
        let home = Scratch::new("status-1");
        // The window is reached and cannot open: status 1, and why is
        // noted.
        let (status, said, noted) = launched(&mut child("fail", &home.0, &["--db", "try.db"]));
        assert_eq!(status, Some(1), "{noted}");
        assert!(
            said.contains(&format!("{OPENED}{}", home.0.join("try.db").display())),
            "{said}"
        );
        assert!(
            noted.contains("minkaledger: the window could not run: no compositor\n"),
            "{noted}"
        );
        // The book's path cannot be made absolute: status 1 too, with the
        // lock claimed and no window reached.
        let (status, said, noted) = launched(&mut child("lost", &home.0, &["--db", "try.db"]));
        assert_eq!(status, Some(1), "{noted}");
        assert!(!said.contains(OPENED), "{said}");
        assert!(noted.contains("is not known: gone\n"), "{noted}");
        // Neither made the book: nothing here starts a core.
        assert!(!home.0.join("try.db").exists());
    }

    #[test]
    fn the_default_book_is_the_cores_own_and_its_directory_is_made_only_when_asked_for() {
        let home = Scratch::new("default");
        let data = home.0.join("data");

        // With nothing named there is no book, and the core's rule for the
        // default one was not run: it would have made the directory.
        let (status, said, noted) = launch(&home.0, &[]);
        assert_eq!(status, Some(0), "{noted}");
        assert!(said.contains(&format!("{OPENED}no book")), "{said}");
        assert!(!data.exists(), "{data:?} was made");

        // A variable that is set and empty names none either.
        let done = child("show", &home.0, &[])
            .env("MINKA_LEDGER_DB", "")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&done.stdout).contains(&format!("{OPENED}no book")));
        assert!(!data.exists());

        // --default-book: the core's own default path, under the data
        // directory. The directory is the core's to make; no book is, for
        // the window's stand-in starts no core.
        let (status, said, noted) = launch(&home.0, &["--default-book"]);
        assert_eq!(status, Some(0), "{noted}");
        let book = data.join("minka-ledger/book.db");
        assert!(
            said.contains(&format!("{OPENED}{}", book.display())),
            "{said}"
        );
        assert!(data.join("minka-ledger").is_dir());
        assert!(!book.exists());

        // The variable goes before the default, and --db before both; a
        // path that is not absolute is made so against where it started.
        let named = child("show", &home.0, &["--default-book"])
            .env("MINKA_LEDGER_DB", "env.db")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&named.stdout).into_owned();
        assert!(
            said.contains(&format!("{OPENED}{}", home.0.join("env.db").display())),
            "{said}"
        );
        let named = child("show", &home.0, &["--db", "named.db"])
            .env("MINKA_LEDGER_DB", "env.db")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&named.stdout).into_owned();
        assert!(
            said.contains(&format!("{OPENED}{}", home.0.join("named.db").display())),
            "{said}"
        );

        // Both at once is refused before anything is claimed or opened.
        let (status, said, noted) = launch(&home.0, &["--db", "x.db", "--default-book"]);
        assert_eq!(status, Some(2), "{noted}");
        assert!(!said.contains(OPENED), "{said}");
        assert!(noted.contains("usage: minkaledger"), "{noted}");
    }
}
