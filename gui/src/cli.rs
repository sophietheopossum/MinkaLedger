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
use crate::shot::{self, Acts, SCALES, Shot, View};
use crate::state::Panel;
use crate::today;
use chrono::NaiveDate;
use minka_instance::Claim;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

/// The usage text, but for the panels' names: [`usage`] is the whole of it.
const USAGE: &str = "\
usage: minkaledger [--db <file> | --default-book]
       minkaledger --shot <view> <file.png> [--scale <n>]
                   [--panel <name>] [--book <file>] [--today <date>]
                   [--select <names>] [--copy <name>] [--pointer <x>,<y>]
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

--shot draws the window into a PNG file and exits, for checking the look.
It opens no window, starts no ledger core, claims no lock and talks to no
compositor: what it shows of a book it reads in this process, from a book
of its own under $XDG_CACHE_HOME/minka-ledger (~/.cache/minka-ledger when
that variable is unset), never from the book --db, MINKA_LEDGER_DB or
--default-book would name.

  <view>            refusal: the window with no book named;
                    empty: the window over a new book;
                    seeded: the window over a small book that is always the
                    same: three accounts of your own in two currencies, a
                    card owed on, what they are paid from and into, ten
                    payments, the rent each month and a scenario with a
                    cheaper rent;
                    stopped: the window once its core has exited because it
                    could not open its book;
                    kit: not the window, but the inputs its forms are made
                    of, each in its states, over the same small book as
                    seeded, with 1,2 typed in an amount and a confirmation
                    shown at the foot;
                    kit-accounts: the same with the account picker's list
                    open, rent typed in it;
                    kit-tab: the same with the list of the account picker
                    that holds Card open on it, reached by Tab;
                    kit-descriptions: the same with the description
                    picker's list open, C typed in it;
                    kit-calendar: the same with a date field's calendar
                    open;
                    payment-filled: the window over the same book on the
                    payment form, filled in and ready to record;
                    payment-chain: the same with a chain of two stops;
                    payment-fx: the same with pounds arriving as euros;
                    payment-differ: the same with from and to one account;
                    payment-twice: the same with a chain through the
                    account it leaves;
                    payment-currency: the same with a chain through
                    another currency;
                    payment-stop-date: the same with a stop's date that is
                    no date;
                    payment-negative: the same with an amount below zero;
                    payment-recording: the same while it is recorded;
                    payment-refused: the same with a chain the ledger core
                    refused;
                    payment-picker: the same with the from account's list
                    open, sa typed in it. The empty form is seeded with
                    --panel payment;
                    account-form: the window over the same book on the
                    overview, the new account form open as + account
                    opens it;
                    account-asset: the same filled in for an asset in
                    euros with a balance to start with;
                    account-liability: the same for a liability, with
                    what is owed on it;
                    account-refused: the same with a name that is taken,
                    which the ledger core refused;
                    account-creating: the same while it is made;
                    occurrence-plain: the window over the same book on the
                    overview, the rent's first occurrence open in its
                    editor;
                    occurrence-chain: the same with a chain's, a recurring
                    chain added to the book for it;
                    occurrence-what-if: the same with the cheaper rent's,
                    its scenario switched on;
                    occurrence-refused: the same with the chain's and a
                    change to it the ledger core refused;
                    occurrence-plain-refused: the same with the rent's,
                    recorded as paid where the ledger core had recorded it
                    already;
                    series-new: the window over the same book on the form
                    for a new recurring payment, as + new opens it;
                    series-31st: the same with the rent, monthly on the
                    31st, and its next five dates;
                    series-weekly: the same with a payment every Friday;
                    series-chain: the same with a chain of two stops;
                    series-ends-on: the same ending on a date;
                    series-ends-after: the same ending after 24 payments;
                    series-weekend: the same with a date moved off a
                    weekend;
                    series-hypothetical: the same with a payment only in a
                    scenario;
                    series-refused: the same with a rule that says COUNT,
                    which the form does not send;
                    series-creating: the same while it is created. The
                    recurring tab is seeded with --panel recurring;
                    scenario-list: the window over the same book with
                    more scenarios, on the scenarios, one of them on;
                    scenario-chosen: the same with one chosen and its
                    changes;
                    scenario-armed: the same with its delete armed;
                    scenario-change-armed: the same with a change's
                    taking out armed;
                    scenario-hover: the same with the pointer over a
                    change, whose × shows;
                    scenario-cancel: the same with the payments it can
                    cancel listed;
                    scenario-new: the same with a new scenario's name
                    asked for;
                    scenario-empty: the same with one that changes
                    nothing chosen;
                    scenario-hypothetical: the window on the form for a
                    new recurring payment, opened for a scenario;
                    scenario-refused: the same as scenario-new with a
                    name the ledger core refused;
                    accounts: the window over the same book with two
                    accounts more and one hidden, on the account manager;
                    accounts-rename: the same with a new name the ledger
                    core refused;
                    accounts-owed: the same with the card's opening
                    balance open;
                    accounts-overdrawn: the same with the opening balance
                    of an account opened overdrawn open;
                    accounts-delete: the same with a delete armed;
                    accounts-refused: the same with a delete the ledger
                    core refused;
                    emptying-typed: the window over the same book on
                    emptying the book, DELETE typed;
                    emptying-done: the same once the book is emptied, as
                    that is set by hand. Emptying the book as it opens is
                    seeded with --panel empty-book;
                    currencies-known: the window over the same book on
                    its currencies, a code the ISO table knows typed;
                    currencies-unknown: the same with a code it does not
                    know, named and given its decimal places;
                    currencies-existing: the same with a code the book
                    has;
                    currencies-added: the same once a currency is added;
                    currencies-refused: the same with a removal the
                    ledger core refused. The currencies as they open are
                    seeded with --panel currencies;
                    brief-usual: the window over the same book with more
                    months of payments, on the brief, two accounts moved
                    against their usual month;
                    brief-reading: the same book's brief while it is
                    asked for, as that is set by hand;
                    brief-choosing: brief-usual with the file chooser
                    for Save… showing, as that is set by hand;
                    brief-written: brief-usual once the brief was saved
                    to a file, as that is set by hand. The brief of the
                    same book is seeded with --panel brief;
                    rules: the window over the same book with more
                    recurring payments, a card's interest and its
                    minimum payment, on the rules, the recurring tab;
                    rules-ended: the same with the ended rules chosen;
                    rules-search: the same with groceries searched for;
                    rules-search-rent: the same with rent searched for,
                    the rent first;
                    rules-ending: the same with the salary's end
                    chooser open and a day typed in it;
                    rules-refused: the same with an end the ledger core
                    refused;
                    rules-cards: the same scrolled to the card and loan
                    rules;
                    editor-plain: the same with the phone's rule open in
                    the editor, its amount changed for the whole rule,
                    at the change's impact;
                    editor-whole: the salary's amount changed for the
                    whole rule, as the editor starts;
                    editor-from: the phone's changed from a date, which
                    splits it, at the impact;
                    editor-armed: the salary, adjusted, on another day,
                    Save pressed once;
                    editor-chain: a chain's first hop changed;
                    editor-custom: a rule with legs of its own;
                    editor-undo: the phone's, undo pressed once;
                    editor-refused: a change its recorded payments stand
                    in the way of;
                    editor-upcoming: the editor opened from UPCOMING;
                    payments: the window over the same book with more
                    payments than a page, two linked and a conversion,
                    on the payments register;
                    payments-search: the same with shop searched for;
                    payments-account: the same filtered to the travel
                    card;
                    payments-end: the same scrolled to the list's end;
                    payments-ticked: the same with three payments
                    ticked;
                    payments-linked: the same with those three linked;
                    payments-kept: the same with shop searched for and
                    a payment renamed out of the search, kept;
                    payments-refused: the same with a link the ledger
                    core refused;
                    payments-editor: the same with the editor's pane
                    open;
                    payments-thread: the same with the thread's pane
                    open;
                    payments-edit-typed: the same with the editor on
                    a payment renamed and its amount typed over;
                    payments-edit-fx: the same with the editor on the
                    conversion, what arrived typed over;
                    payments-edit-emptied: the same with the editor on
                    a payment sent to an account in another currency,
                    what arrived emptied;
                    payments-edit-legs: the same with the editor on a
                    payment of three legs;
                    payments-edit-armed: the same with the editor on a
                    linked payment, Delete pressed once;
                    payments-edit-refused: the same with the editor's
                    Save refused, the payment deleted behind its back;
                    payments-edit-redated: the same with the editor's
                    Save refused, a link that would run backwards;
                    payments-thread-chain: the same with the thread of
                    three payments open;
                    payments-thread-armed: the same with its first
                    link's unlink pressed once;
                    payments-thread-alone: the same with the thread of
                    a payment nothing is linked to open;
                    payments-checked: the same with the editor closed
                    on showing the tab again, its payment deleted from
                    another tab and its id given to another;
                    backup-done: the window over the seeded book on the
                    backups, once a backup was written, as that is set
                    by hand: no picture writes a file. The backups as
                    they open are seeded with --panel back-up;
                    backup-there: the same once a backup to a chosen
                    file was refused, for the file is there;
                    backup-choosing: the same with the file chooser for
                    Back up as… showing;
                    backup-copies: the same with from and to set and
                    both toggles on;
                    backup-csv: the same once a CSV was written;
                    backup-no-chooser: the same once no file chooser
                    could be shown;
                    import-choosing: the window over the seeded book on
                    the import tab, with the file chooser for Choose
                    file… showing. The tab as it opens is seeded with
                    --panel import;
                    import-unmatched: the same with a statement no
                    profile fits, its columns and its account chosen;
                    import-matched: the same with a profile, two import
                    rules and October's statement committed, and
                    November's statement, which the profile fits;
                    import-which: the same with a second profile that
                    fits it, into Savings, and neither picked;
                    import-which-picked: the same with Savings' picked;
                    import-staged: import-matched with it read and a row
                    unticked;
                    import-pending: the same with two ticks on their way;
                    import-committed: the same once it is committed;
                    import-armed: the same with Revert pressed once;
                    import-refused: import-staged committed behind the
                    window's back and Commit pressed, which the core
                    refuses;
                    import-one-file: import-matched with two files
                    dropped on the tab;
                    graph: the window over the seeded book with chains,
                    two that meet and a payment back, on the graph, at
                    rest and fitted. The tab as it opens is seeded with
                    --panel graph;
                    graph-node: the same with a visit two chains meet at
                    clicked;
                    graph-armed: the same with its first unlink pressed
                    once;
                    graph-arrow: the same with a payment's arrow
                    clicked;
                    graph-menu: the same with an arrow's menu open;
                    graph-split: the same with the travel card's two
                    visits pulled out of its starts and ends;
                    graph-over-link: the same with one visit held over
                    another it would link to;
                    graph-over-refused: the same with one held over
                    another whose money arrives after it left;
                    graph-backwards: the same let go;
                    graph-zoomed: the same zoomed in and panned
  <file.png>        where the picture goes. Its name has to end in .png. A
                    PNG file of that name is replaced; any other file of
                    that name is left as it is, and no picture is written
  --scale <n>       the output's scale, from 0.5 to 4; 1 when left out. The
                    window is 900x620 logical pixels, so 1.25 draws 1125x775
  --panel <name>    the panel that shows, overview when left out. Not for
                    refusal or the kit's views, which have no panels, nor
                    the payment views, which show the payment form, nor
                    the account and occurrence views, which show the
                    overview, nor the series views, which show the form
                    for a new recurring payment, nor the scenario views,
                    which show the scenarios, nor the accounts and
                    emptying views, which show the account manager and
                    emptying the book, nor the currencies, brief, rules,
                    payments, backup, import and graph views, which show
                    those. The names:
                    @PANELS@
  --book <file>     for empty, seeded, the kit's, the payment, the account,
                    the occurrence, the series, the scenario, the accounts,
                    the emptying, the currencies, the brief, the rules,
                    the payments, the backup, the import and the graph
                    views: make the picture's book here and keep it, to
                    open the window on afterwards with --db. The file has
                    to be inside $XDG_CACHE_HOME/minka-ledger, once the
                    links in its directory are followed, and must not be
                    there yet: a picture never opens a book that exists.
                    When it is left out the book is made in that
                    directory, as picture-<view>.db, and removed once it
                    is drawn
  --today <date>    the date the picture is as of, as 2026-12-05; today's
                    when left out. With it, the same command draws the same
                    picture on any day
  --select <names>  for empty and seeded, on the overview: the accounts to
                    click in ACCOUNTS before the picture is drawn, by their
                    names with commas between them. The first is clicked,
                    and every other one shift-clicked
  --copy <name>     for empty and seeded, on the overview: the account whose
                    copy menu is open in the picture, opened by a
                    right-click on it once any accounts are clicked
  --pointer <x>,<y> for empty, seeded, the rules and the payments views:
                    where the pointer is put before the picture is drawn,
                    once any accounts are clicked and a menu opened, or
                    what the rules or payments view does is done, in the
                    window's logical pixels, as 600,300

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
    let mut select: Option<Vec<String>> = None;
    let mut copy: Option<String> = None;
    let mut pointer: Option<(f32, f32)> = None;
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
            Some("--select") => {
                once(select.is_some(), "--select")?;
                let given = text(value("--select", "accounts' names")?, "names")?;
                let names: Vec<String> = given.split(',').map(str::to_owned).collect();
                if names.iter().any(String::is_empty) {
                    return Err(format!(
                        "--select takes accounts' names with commas between them, not {given:?}"
                    ));
                }
                select = Some(names);
            }
            Some("--copy") => {
                once(copy.is_some(), "--copy")?;
                let name = text(value("--copy", "an account's name")?, "name")?;
                if name.is_empty() {
                    return Err("--copy needs an account's name, and the name given is empty".into());
                }
                copy = Some(name);
            }
            Some("--pointer") => {
                once(pointer.is_some(), "--pointer")?;
                let given = text(value("--pointer", "a place in the window")?, "place")?;
                pointer = Some(place(&given).ok_or_else(|| {
                    format!(
                        "--pointer takes a place inside the window as x,y in its logical pixels, \
                         from 0,0 to {},{}, not {given:?}",
                        frame::WIDTH,
                        frame::HEIGHT
                    )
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
            (select.is_some(), "--select"),
            (copy.is_some(), "--copy"),
            (pointer.is_some(), "--pointer"),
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
    // A view that draws something of its own takes none of the flags for a
    // picture of the window.
    let own = if view.is_kit() {
        Some(("the window", "the kit's inputs"))
    } else if view.form().is_some() {
        Some(("the window as it opens", "the payment form filled in"))
    } else if view.opened().is_some() {
        Some(("the window as it opens", "the overview with a form open"))
    } else if view.recurring().is_some() {
        Some((
            "the window as it opens",
            "the form for a new recurring payment filled in",
        ))
    } else if view.what_if().is_some() {
        Some(("the window as it opens", "the scenarios"))
    } else if view.admin().is_some() {
        Some(("the window as it opens", "the account manager"))
    } else if view.wipe().is_some() {
        Some(("the window as it opens", "emptying the book"))
    } else if view.codes().is_some() {
        Some(("the window as it opens", "the currencies"))
    } else if view.briefed().is_some() {
        Some(("the window as it opens", "the brief"))
    } else if view.backed().is_some() {
        Some(("the window as it opens", "the backups"))
    } else if view.imported().is_some() {
        Some(("the window as it opens", "the import tab"))
    } else if view.graphed().is_some() {
        Some(("the window as it opens", "the graph"))
    } else {
        None
    };
    // The rules and payments views put the pointer where they are told,
    // for the card a rule or a payment shows under it, and take none of
    // the other flags.
    let own = own
        .or_else(|| {
            view.listed()
                .map(|_| ("the window as it opens", "the rules"))
        })
        .or_else(|| {
            view.register()
                .map(|_| ("the window as it opens", "the payments"))
        });
    let points = view.listed().is_some() || view.register().is_some();
    if let Some((window, drawn)) = own {
        for (given, flag) in [
            (panel.is_some(), "--panel"),
            (select.is_some(), "--select"),
            (copy.is_some(), "--copy"),
            (pointer.is_some() && !points, "--pointer"),
        ] {
            if given {
                return Err(format!(
                    "{flag} is for a picture of {window}, and {} is of {drawn}",
                    view.name()
                ));
            }
        }
    }
    for (given, flag) in [
        (select.is_some(), "--select"),
        (copy.is_some(), "--copy"),
        (pointer.is_some(), "--pointer"),
    ] {
        if given && !view.has_a_book() {
            return Err(format!(
                "{flag} is for a picture of a book, empty or seeded, and {} draws none",
                view.name()
            ));
        }
    }
    for (given, flag) in [(select.is_some(), "--select"), (copy.is_some(), "--copy")] {
        if given && panel.is_some_and(|panel| panel != Panel::Overview) {
            return Err(format!(
                "{flag} clicks accounts in ACCOUNTS, which only the overview shows"
            ));
        }
    }
    if help {
        return Ok(Request::Help);
    }
    Ok(Request::Shot(Shot {
        view,
        file: png,
        scale: scale.unwrap_or(1.0),
        panel: panel.unwrap_or_default(),
        book,
        today,
        acts: Acts {
            select: select.unwrap_or_default(),
            copy,
            pointer,
        },
    }))
}

/// A place in the window as `--pointer` takes it: `x,y`, in logical
/// pixels, inside the window at its first size.
fn place(given: &str) -> Option<(f32, f32)> {
    let (x, y) = given.split_once(',')?;
    let inside = |text: &str, end: i32| {
        text.trim()
            .parse::<f32>()
            .ok()
            .filter(|at| at.is_finite() && (0.0..end as f32).contains(at))
    };
    Some((inside(x, frame::WIDTH)?, inside(y, frame::HEIGHT)?))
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
                held.raise_on_launch(
                    minka_ipc::IpcClient::socket_path(),
                    instance::NAME,
                    frame::APP_ID,
                );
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
            panel: Panel::Overview,
            book: None,
            today: None,
            acts: Acts::default(),
        }
    }

    #[test]
    fn no_arguments_open_the_window_with_no_book_named() {
        assert_eq!(parsed(&[]), Ok(Request::Window(Options::default())));
        assert_eq!(Options::default().db, None);
        assert!(!Options::default().default_book);
    }

    #[test]
    fn the_book_is_carried_to_the_window() {
        assert_eq!(
            parsed(&["--db", "try.db"]),
            Ok(Request::Window(Options {
                db: Some("try.db".into()),
                ..Options::default()
            }))
        );
        assert_eq!(
            parsed(&["--default-book"]),
            Ok(Request::Window(Options {
                default_book: true,
                ..Options::default()
            }))
        );
        assert_eq!(
            parsed(&["--db", "-"]),
            Ok(Request::Window(Options {
                db: Some("-".into()),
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
    fn there_is_no_choice_of_navigation_and_nav_is_a_usage_error() {
        for list in [
            &["--nav", "tabs"][..],
            &["--nav", "toggles"][..],
            &["--db", "try.db", "--nav", "drawer"][..],
            &["--default-book", "--nav", "tabs"][..],
            &["--shot", "seeded", "a.png", "--nav", "tabs"][..],
        ] {
            assert_eq!(
                parsed(list),
                Err("unknown argument \"--nav\"".to_owned()),
                "{list:?}"
            );
            // With status 2, and nothing claimed, opened or asked for.
            let (world, asked) = world(None);
            assert_eq!(
                run_as(&args(list), &world, || panic!("claimed"), |_| panic!("opened")),
                2,
                "{list:?}"
            );
            assert_eq!(asked.get(), 0, "{list:?}");
        }
        assert!(!usage().contains("--nav"));
        assert!(!usage().contains("navigation"));
    }

    #[test]
    fn a_flag_given_twice_is_an_error() {
        for list in [
            &["--db", "a.db", "--db", "b.db"][..],
            &["--default-book", "--default-book"][..],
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
            panel: Panel::Graph,
            book: Some("b.db".into()),
            today: Some(day(2026, 12, 5)),
            ..shot(View::Seeded, "a.png")
        };
        assert_eq!(
            parsed(&[
                "--shot", "seeded", "a.png", "--scale", "1.25", "--panel", "graph", "--book",
                "b.db", "--today", "2026-12-05",
            ]),
            Ok(Request::Shot(all.clone()))
        );
        assert_eq!(
            parsed(&[
                "--today", "2026-12-05", "--book", "b.db", "--panel", "graph", "--scale", "1.25",
                "--shot", "seeded", "a.png",
            ]),
            Ok(Request::Shot(all))
        );
    }

    #[test]
    fn a_shot_of_a_book_can_click_accounts_and_put_the_pointer_before_it_is_drawn() {
        let acts = |select: &[&str], pointer: Option<(f32, f32)>| Acts {
            select: select.iter().map(|name| name.to_string()).collect(),
            copy: None,
            pointer,
        };
        assert_eq!(
            parsed(&[
                "--shot", "seeded", "a.png", "--select", "Current,Travel card", "--pointer",
                "600,300.5",
            ]),
            Ok(Request::Shot(Shot {
                acts: acts(&["Current", "Travel card"], Some((600.0, 300.5))),
                ..shot(View::Seeded, "a.png")
            }))
        );
        // A name with a comma in it is one account's for --copy.
        assert_eq!(
            parsed(&["--shot", "seeded", "a.png", "--copy", "Savings, joint"]),
            Ok(Request::Shot(Shot {
                acts: Acts {
                    copy: Some("Savings, joint".into()),
                    ..Acts::default()
                },
                ..shot(View::Seeded, "a.png")
            }))
        );
        assert!(parsed(&["--shot", "seeded", "a.png", "--copy", ""]).is_err());
        assert_eq!(
            parsed(&["--pointer", "0,0", "--shot", "empty", "a.png", "--panel", "overview"]),
            Ok(Request::Shot(Shot {
                acts: acts(&[], Some((0.0, 0.0))),
                ..shot(View::Empty, "a.png")
            }))
        );
        // A view of no book has no accounts and no chart.
        for list in [
            &["--shot", "refusal", "a.png", "--select", "Current"][..],
            &["--shot", "stopped", "a.png", "--copy", "Current"][..],
            &["--shot", "stopped", "a.png", "--pointer", "10,10"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.contains("draws none"), "{list:?}: {why}");
        }
        // Accounts are clicked on the overview; the pointer goes anywhere.
        for flag in ["--select", "--copy"] {
            let why = parsed(&["--shot", "seeded", "a.png", "--panel", "graph", flag, "Current"])
                .unwrap_err();
            assert!(why.contains("only the overview shows"), "{why}");
        }
        assert!(parsed(&["--shot", "seeded", "a.png", "--panel", "graph", "--pointer", "1,1"]).is_ok());
        for names in ["", "Current,", ",Current", "a,,b"] {
            let why = parsed(&["--shot", "seeded", "a.png", "--select", names]).unwrap_err();
            assert!(why.contains("with commas between them"), "{names:?}: {why}");
        }
        // Inside the window at its first size, 900 by 620.
        for place in ["600", "600,", "x,1", "-1,5", "900,5", "5,620", "NaN,5", "inf,5", "1;2"] {
            let why = parsed(&["--shot", "seeded", "a.png", "--pointer", place]).unwrap_err();
            assert!(why.starts_with("--pointer takes a place inside the window"), "{place:?}: {why}");
        }
        assert!(parsed(&["--shot", "seeded", "a.png", "--pointer", "899.5,619"]).is_ok());
        // The rules views put the pointer where they are told, too.
        let Ok(Request::Shot(rules)) =
            parsed(&["--shot", "rules", "a.png", "--pointer", "300,200"])
        else {
            panic!("rules with --pointer was refused");
        };
        assert_eq!(
            (rules.view.name(), rules.acts.pointer),
            ("rules", Some((300.0, 200.0)))
        );
        // And the payments views.
        let Ok(Request::Shot(payments)) =
            parsed(&["--shot", "payments-search", "a.png", "--pointer", "300,200"])
        else {
            panic!("payments-search with --pointer was refused");
        };
        assert_eq!(
            (payments.view.name(), payments.acts.pointer),
            ("payments-search", Some((300.0, 200.0)))
        );
        // The kit's pages are no window: no panel, no account, no pointer.
        for list in [
            &["--shot", "kit", "a.png", "--panel", "graph"][..],
            &["--shot", "kit-accounts", "a.png", "--panel", "overview"][..],
            &["--shot", "kit", "a.png", "--select", "Current"][..],
            &["--shot", "kit-calendar", "a.png", "--copy", "Current"][..],
            &["--shot", "kit-descriptions", "a.png", "--pointer", "10,10"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.ends_with("is of the kit's inputs"), "{list:?}: {why}");
        }
        // The payment form's are of the window, on the form filled in.
        for list in [
            &["--shot", "payment-filled", "a.png", "--panel", "payment"][..],
            &["--shot", "payment-chain", "a.png", "--select", "Current"][..],
            &["--shot", "payment-fx", "a.png", "--copy", "Current"][..],
            &["--shot", "payment-picker", "a.png", "--pointer", "10,10"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(
                why.ends_with("is of the payment form filled in"),
                "{list:?}: {why}"
            );
        }
        // Those of the overview with a form open, on the overview.
        for list in [
            &["--shot", "account-form", "a.png", "--panel", "overview"][..],
            &["--shot", "account-refused", "a.png", "--select", "Current"][..],
            &["--shot", "occurrence-plain", "a.png", "--copy", "Current"][..],
            &["--shot", "occurrence-chain", "a.png", "--pointer", "10,10"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(
                why.ends_with("is of the overview with a form open"),
                "{list:?}: {why}"
            );
        }
        // The scenarios', on the scenarios.
        for list in [
            &["--shot", "scenario-list", "a.png", "--panel", "what-if"][..],
            &["--shot", "scenario-chosen", "a.png", "--select", "Current"][..],
            &["--shot", "scenario-new", "a.png", "--pointer", "1,1"][..],
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.ends_with("is of the scenarios"), "{list:?}: {why}");
        }
        // The account manager's and emptying the book's, on those.
        for (list, drawn) in [
            (&["--shot", "accounts", "a.png", "--panel", "accounts"][..], "the account manager"),
            (&["--shot", "accounts-owed", "a.png", "--select", "Current"][..], "the account manager"),
            (&["--shot", "emptying-typed", "a.png", "--panel", "empty-book"][..], "emptying the book"),
            (&["--shot", "emptying-done", "a.png", "--pointer", "1,1"][..], "emptying the book"),
            (&["--shot", "currencies-known", "a.png", "--panel", "currencies"][..], "the currencies"),
            (&["--shot", "currencies-refused", "a.png", "--copy", "Current"][..], "the currencies"),
            (&["--shot", "brief-usual", "a.png", "--panel", "brief"][..], "the brief"),
            (&["--shot", "brief-reading", "a.png", "--select", "Current"][..], "the brief"),
            (&["--shot", "rules", "a.png", "--panel", "recurring"][..], "the rules"),
            (&["--shot", "rules-ending", "a.png", "--copy", "Current"][..], "the rules"),
            (&["--shot", "payments", "a.png", "--panel", "payments"][..], "the payments"),
            (&["--shot", "payments-kept", "a.png", "--select", "Current"][..], "the payments"),
            (&["--shot", "backup-done", "a.png", "--panel", "back-up"][..], "the backups"),
            (&["--shot", "backup-csv", "a.png", "--pointer", "1,1"][..], "the backups"),
            (&["--shot", "import-staged", "a.png", "--panel", "import"][..], "the import tab"),
            (&["--shot", "import-one-file", "a.png", "--select", "Current"][..], "the import tab"),
            (&["--shot", "graph", "a.png", "--panel", "graph"][..], "the graph"),
            (&["--shot", "graph-zoomed", "a.png", "--pointer", "1,1"][..], "the graph"),
        ] {
            let why = parsed(list).unwrap_err();
            assert!(why.ends_with(&format!("is of {drawn}")), "{list:?}: {why}");
        }
        assert_eq!(
            parsed(&["--shot", "occurrence-what-if", "a.png", "--book", "o.db"]),
            Ok(Request::Shot(Shot {
                book: Some("o.db".into()),
                ..shot(View::Opened(crate::shot::Opened::OccurrenceWhatIf), "a.png")
            }))
        );
        assert_eq!(
            parsed(&["--shot", "payment-refused", "a.png", "--book", "p.db"]),
            Ok(Request::Shot(Shot {
                book: Some("p.db".into()),
                ..shot(View::Payment(crate::shot::Form::Refused), "a.png")
            }))
        );
        assert_eq!(
            parsed(&[
                "--shot", "kit-calendar", "a.png", "--scale", "1.25", "--book", "k.db",
                "--today", "2026-12-05",
            ]),
            Ok(Request::Shot(Shot {
                scale: 1.25,
                book: Some("k.db".into()),
                today: Some(day(2026, 12, 5)),
                ..shot(View::KitCalendar, "a.png")
            }))
        );
        for flag in ["--select", "--copy", "--pointer"] {
            let why = parsed(&[flag, "1,1"]).unwrap_err();
            assert_eq!(why, format!("{flag} is only for --shot"));
            let why =
                parsed(&["--shot", "seeded", "a.png", flag, "1,1", flag, "1,1"]).unwrap_err();
            assert!(why.ends_with("is given twice"), "{why}");
        }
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
    fn the_usage_names_every_view_and_panel_and_the_rail() {
        let usage = usage();
        for (name, _) in View::ALL {
            assert!(usage.contains(&format!("{name}: ")), "{name}");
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
                 \n                    brief, accounts, currencies, empty-book\n"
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
    fn the_cores_program_is_the_variables_when_it_is_set() {
        let mut world = world(None).0;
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
