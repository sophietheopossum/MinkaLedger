//! Which book the window opens: the rail that keeps it off a book nobody
//! named.
//!
//! Up to 12/12/2026 the core opened `~/.local/share/minka-ledger/book.db`
//! whenever it was started with neither `--db` nor `$MINKA_LEDGER_DB`, and
//! opening a book with a newer build migrates it. The QML window passed
//! `--db` only when `$MINKA_LEDGER_DB` was set (services/Ledger.qml:22,
//! :75), so started plainly it opened that default book. The core now
//! refuses as this window does (`book_named` in the core's `lib.rs`). This
//! window opens a book only when one is named, in this order:
//!
//! 1. `--db <file>`;
//! 2. `$MINKA_LEDGER_DB`, when it is set and not empty;
//! 3. the default book, and only when `--default-book` is given.
//!
//! With none of them there is no book ([`Rail::Refused`]): the window shows a
//! page that says so and what to pass, and starts no core.
//!
//! The default book is where the core says it is (`minka_ledger::
//! default_db_path`), so the rule is written once. That function makes the
//! book's directory, so it is called only once `--default-book` has been
//! given and neither of the first two named a book.
//!
//! A path is made absolute before it is used, against the directory the
//! window was started in, and that is the path the core is started with and
//! the header shows. Nothing is looked up for that: a link in it stays a
//! link and `..` stays `..`, as the core would open them.

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// A book's file: an absolute path that is UTF-8. Only [`resolve`] makes
/// one for the window, so a core is never started on anything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookPath(String);

impl BookPath {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The path of a file, made absolute against `cwd` if it is not. The
    /// core reads its arguments as text, and so does `minka_ledger::Book`,
    /// so a path that is not UTF-8 is refused here.
    pub fn of(path: &Path, cwd: impl FnOnce() -> io::Result<PathBuf>) -> Result<BookPath, String> {
        if path.as_os_str().is_empty() {
            return Err("the book's path is empty".into());
        }
        let whole = if path.is_absolute() {
            path.to_owned()
        } else {
            let cwd = cwd().map_err(|e| {
                format!(
                    "{} is not an absolute path, and the directory this was started in is not \
                     known: {e}",
                    path.display()
                )
            })?;
            cwd.join(path)
        };
        // Drops `.` and doubled slashes and reads no file. `..` is kept.
        let whole = std::path::absolute(&whole)
            .map_err(|e| format!("{} cannot be made an absolute path: {e}", path.display()))?;
        match whole.into_os_string().into_string() {
            Ok(text) => Ok(BookPath(text)),
            Err(odd) => Err(format!(
                "the book's path is not UTF-8, which the core cannot be given: {}",
                odd.to_string_lossy()
            )),
        }
    }
}

impl fmt::Display for BookPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What the rail comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rail {
    /// The book that was named.
    Book(BookPath),
    /// No book was named: the window says so and starts no core.
    Refused,
}

/// Reads a variable of the environment, by its name.
pub type Var = Box<dyn Fn(&str) -> Option<OsString>>;
/// Gives the directory the process was started in.
pub type Cwd = Box<dyn Fn() -> io::Result<PathBuf>>;

/// What the window reads of the process it runs in. The command line hands
/// in the process's own ([`World::process`]) and a test its own, so no test
/// reads the environment it runs in or makes the default book's directory.
pub struct World {
    pub var: Var,
    pub cwd: Cwd,
    /// Where the default book is. The core's makes the book's directory.
    pub default_book: Box<dyn Fn() -> String>,
}

impl World {
    /// The process's own: its environment, its directory and the core's
    /// rule for the default book.
    pub fn process() -> World {
        World {
            var: Box::new(|key| std::env::var_os(key)),
            cwd: Box::new(std::env::current_dir),
            default_book: Box::new(minka_ledger::default_db_path),
        }
    }
}

/// The variable that names a book, which the core reads too.
pub const LEDGER_DB: &str = "MINKA_LEDGER_DB";

/// The book `$MINKA_LEDGER_DB` names: none when it is unset or empty.
pub fn named_by_variable(world: &World) -> Option<PathBuf> {
    (world.var)(LEDGER_DB)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
}

/// Which book the window opens: see the top of this file. `db` is what
/// `--db` named and `default_book` whether `--default-book` was given; the
/// command line refuses the two together before this is asked.
pub fn resolve(db: Option<&Path>, default_book: bool, world: &World) -> Result<Rail, String> {
    let named = match db {
        Some(db) => Some(db.to_owned()),
        None => named_by_variable(world),
    };
    let path = match named {
        Some(path) => path,
        None if default_book => PathBuf::from((world.default_book)()),
        None => return Ok(Rail::Refused),
    };
    BookPath::of(&path, &world.cwd).map(Rail::Book)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::Cell;
    use std::os::unix::ffi::OsStringExt;
    use std::rc::Rc;

    /// A world with `$MINKA_LEDGER_DB` as given and no other variable,
    /// started in /started/here, whose default book is
    /// /data/minka-ledger/book.db. `asked` counts how often the default
    /// book was asked for, which for the core's own rule is how often its
    /// directory would have been made.
    pub(crate) fn world(ledger_db: Option<&str>) -> (World, Rc<Cell<usize>>) {
        let asked = Rc::new(Cell::new(0));
        let counted = asked.clone();
        let ledger_db = ledger_db.map(OsString::from);
        let world = World {
            var: Box::new(move |key| match key {
                LEDGER_DB => ledger_db.clone(),
                _ => None,
            }),
            cwd: Box::new(|| Ok(PathBuf::from("/started/here"))),
            default_book: Box::new(move || {
                counted.set(counted.get() + 1);
                "/data/minka-ledger/book.db".into()
            }),
        };
        (world, asked)
    }

    fn book(path: &str) -> Rail {
        Rail::Book(BookPath(path.into()))
    }

    #[test]
    fn with_no_book_named_there_is_none_and_the_default_is_never_asked_for() {
        let (world, asked) = world(None);
        assert_eq!(resolve(None, false, &world), Ok(Rail::Refused));
        assert_eq!(asked.get(), 0, "its directory would have been made");
    }

    #[test]
    fn an_empty_variable_names_no_book() {
        let (world, asked) = world(Some(""));
        assert_eq!(resolve(None, false, &world), Ok(Rail::Refused));
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn default_book_alone_is_the_cores_default_path() {
        let (world, asked) = world(None);
        assert_eq!(
            resolve(None, true, &world),
            Ok(book("/data/minka-ledger/book.db"))
        );
        assert_eq!(asked.get(), 1);
        // An empty variable is no book, so the default is still the one.
        let (world, asked) = self::world(Some(""));
        assert_eq!(
            resolve(None, true, &world),
            Ok(book("/data/minka-ledger/book.db"))
        );
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn the_variable_names_the_book_and_goes_before_the_default() {
        let (world, asked) = world(Some("/try/book.db"));
        assert_eq!(resolve(None, false, &world), Ok(book("/try/book.db")));
        assert_eq!(resolve(None, true, &world), Ok(book("/try/book.db")));
        assert_eq!(asked.get(), 0, "the default was not needed, so not asked");
    }

    #[test]
    fn db_goes_before_the_variable() {
        let (world, asked) = world(Some("/try/book.db"));
        assert_eq!(
            resolve(Some(Path::new("/named/book.db")), false, &world),
            Ok(book("/named/book.db"))
        );
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn a_path_is_made_absolute_against_where_the_window_was_started() {
        let (world, _) = world(None);
        let named = |path: &str| resolve(Some(Path::new(path)), false, &world);
        assert_eq!(named("book.db"), Ok(book("/started/here/book.db")));
        assert_eq!(named("./try/./book.db"), Ok(book("/started/here/try/book.db")));
        // Nothing is looked up: `..` stays, as the core would open it.
        assert_eq!(named("../book.db"), Ok(book("/started/here/../book.db")));
        assert_eq!(named("/abs//book.db"), Ok(book("/abs/book.db")));
        // The variable's and the default's are made absolute the same way.
        let (relative, _) = self::world(Some("env.db"));
        assert_eq!(
            resolve(None, false, &relative),
            Ok(book("/started/here/env.db"))
        );
        let mut homeless = self::world(None).0;
        homeless.default_book = Box::new(|| "./.local/share/minka-ledger/book.db".into());
        assert_eq!(
            resolve(None, true, &homeless),
            Ok(book("/started/here/.local/share/minka-ledger/book.db"))
        );
        for rail in [named("book.db"), named("/abs/book.db"), named("../x.db")] {
            let Ok(Rail::Book(path)) = rail else {
                panic!("{rail:?}");
            };
            assert!(Path::new(path.as_str()).is_absolute(), "{path}");
        }
    }

    #[test]
    fn a_relative_path_with_no_known_directory_is_an_error() {
        let mut world = world(None).0;
        world.cwd = Box::new(|| Err(io::Error::other("gone")));
        let refused = resolve(Some(Path::new("book.db")), false, &world).unwrap_err();
        assert!(refused.contains("is not known: gone"), "{refused}");
        // An absolute one needs no directory.
        assert_eq!(
            resolve(Some(Path::new("/abs/book.db")), false, &world),
            Ok(book("/abs/book.db"))
        );
    }

    #[test]
    fn a_path_that_is_not_utf8_or_is_empty_is_an_error() {
        let (world, _) = world(None);
        let odd = PathBuf::from(OsString::from_vec(b"/try/\xff.db".to_vec()));
        let refused = resolve(Some(&odd), false, &world).unwrap_err();
        assert!(refused.contains("not UTF-8"), "{refused}");
        assert_eq!(
            BookPath::of(Path::new(""), || Ok(PathBuf::from("/x"))),
            Err("the book's path is empty".into())
        );
    }
}
