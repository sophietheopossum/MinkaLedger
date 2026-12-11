//! `--shot`: the window drawn into a PNG file, for checking the look. It
//! builds the view tree the window builds (`frame::root`), with no window
//! and no compositor, starts no core process and claims no lock.
//!
//! What a picture shows of a book it reads in this process, through
//! `minka_ledger::Book`, before it draws: headless drawing has no event
//! loop to wait for a pipe with, so the book answers each of the window's
//! requests as it is made (`Core::local`) and the picture is drawn once,
//! settled. It is drawn at rest, as the window is seen once what moves by
//! itself as it opens has stopped ([`pixels`]).
//!
//! The book is the picture's own, never one the window would open. It is
//! made in `$XDG_CACHE_HOME/minka-ledger` (`~/.cache/minka-ledger` when
//! that variable is not an absolute path): as `picture-<view>.db`, removed
//! once the picture is drawn, or as the file `--book` names, which is
//! kept, for trying the window on afterwards. Either way the file must not
//! be there yet. `Book::open` makes a file that is absent and migrates a
//! book that is older, so a picture never opens a file that exists, and so
//! never changes a book: it makes the file itself first, empty and only
//! where nothing is ([`claim`]), and opens that. `--book` is refused
//! unless the file's directory, with every link and `..` in it followed,
//! is inside that place.
//!
//! The picture's own file is written in place of a PNG that is at its name
//! and of nothing else ([`Target`]). The command line takes only a name
//! that ends in `.png`; here a file that is there and does not start as a
//! PNG does is left as it is, and no picture is written. So a name given
//! by mistake, a book's above all, is never replaced by a picture.
//!
//! The views: `refusal` is the window with no book named; `empty` the
//! window over a new book; `seeded` the window over a small book that is
//! always the same ([`seed`]); `stopped` the window once its core has
//! exited because it could not open its book, which is drawn from what the
//! core says then and starts nothing. With `--today`, nothing a picture
//! shows depends on the day it is drawn.
//!
//! The `kit` views are not the window but the page of the inputs its forms
//! are made of (`kit::gallery`), over the same small book: `kit` each input
//! in its states, with "1,2" typed in the empty money field and a snackbar
//! shown; `kit-accounts` with the empty account picker given the focus and
//! "rent" typed, its list open and its first row lit; `kit-tab` with the
//! account picker that holds Card given the focus by Tab, its list open on
//! Card, the last row, lit; `kit-descriptions` with "C" typed in the
//! description picker, the book asked once the pause is over and Down
//! pressed, its list open on its first row; `kit-calendar` with the
//! calendar of the date field that holds a date open.
//!
//! The `payment-` views are the window on the payment form, over the same
//! small book, with the form filled in before the window is built, as its
//! draft would be after typing ([`Form`], [`fill`]): `payment-filled` a
//! payment ready to record; `payment-chain` a chain of two stops;
//! `payment-fx` a conversion with its rate; `payment-differ`,
//! `payment-twice`, `payment-currency` and `payment-stop-date` each of the
//! four hints; `payment-negative` an amount below zero; `payment-recording`
//! a payment whose write is in flight, its button so set by hand, since a
//! picture's book answers at once; `payment-refused` a chain the core
//! refused, recorded by Ctrl+Enter; `payment-picker` FROM's list open. The
//! empty form is `seeded --panel payment`.
//!
//! The `account-` and `occurrence-` views are the window on the overview,
//! over the same small book, with the new account form or the occurrence
//! editor open in it ([`Opened`], [`open_on_the_overview`]), and "+ account"
//! is in every picture of the overview: `account-form` the form as
//! "+ account" opens it; `account-asset` filled in for an asset in euros
//! with a balance to start with; `account-liability` for a liability, with
//! what is owed on it; `account-refused` with a name that is taken, which
//! Create sent and the core refused; `account-creating` the asset's while
//! its write is in flight, so set by hand. `occurrence-plain` the editor on
//! the rent's first slot; `occurrence-chain` on a chain's, a recurring
//! chain added to the book for it ([`card_top_up`]); `occurrence-what-if`
//! on the cheaper rent's, its scenario switched on; `occurrence-refused` on
//! the chain's, with an amount that would take its second leg below zero,
//! which Apply sent and the core refused; `occurrence-plain-refused` on the
//! rent's, which the core is told to record as paid before the window is
//! drawn, without the window hearing of it, and which "Record as paid" then
//! sends and the core refuses.
//!
//! The `series-` views are the window on the form for a new recurring
//! payment, over the same small book, filled in before the window is built
//! ([`Recurring`], [`fill_series`]), the dates of its rule asked of the book
//! as the form opens: `series-new` the form as "+ new" opens it;
//! `series-31st` monthly on the 31st, with its next five dates;
//! `series-weekly` weekly, on a Friday; `series-chain` a chain of two stops,
//! with its route; `series-ends-on` ending on a date; `series-ends-after`
//! ending after 24 payments, with the date of the last; `series-weekend`
//! monthly on the 5th, moved later off a weekend; `series-hypothetical` a
//! payment only in the scenario of the cheaper flat; `series-refused` a
//! custom rule that counts its payments, which the book would refuse and
//! the form does not send: its hint says why, and Ctrl+Enter makes
//! nothing; `series-creating` a payment whose write is in
//! flight, so set by hand. The recurring tab, with its "+ new", is
//! `seeded --panel recurring`, and the `rules` views below.
//!
//! The `scenario-` views are the window on the scenarios, over the same
//! small book with the chain of [`card_top_up`] and two scenarios more,
//! "Live with family", which cancels the rent, and "Holiday", which changes
//! nothing, and with a bus pass added to "A cheaper flat", which is
//! switched on ([`Scenarios`], [`fill_scenarios`]): `scenario-list` the
//! scenarios as the panel opens; `scenario-chosen` with "A cheaper flat"
//! chosen and its two changes; `scenario-armed` with its × armed;
//! `scenario-change-armed` with the bus pass's × armed; `scenario-hover`
//! with the pointer over the bus pass's line, which shows its ×;
//! `scenario-cancel`
//! with the payments it can cancel listed; `scenario-new` once "+ scenario"
//! is pressed; `scenario-empty` with "Holiday" chosen; `scenario-hypothetical`
//! once "Add a payment" is pressed for "A cheaper flat", which opens the form
//! for a new recurring payment for it; `scenario-refused` with a new
//! scenario named as one the book has, which Create sent and the core
//! refused.
//!
//! The `accounts` views are the window on the account manager, over the
//! same small book with two accounts more, made as the window makes them,
//! and one hidden ([`more_accounts`]): "Holiday fund", which nothing uses;
//! "Joint account", overdrawn from its opening balance; and "Cafés abroad",
//! hidden: `accounts` the manager as "edit" opens it; `accounts-rename`
//! Current's name changed to Savings, which Save sent and the core refused;
//! `accounts-owed` the card's opening balance open; `accounts-overdrawn` the
//! joint account's; `accounts-delete` the holiday fund's delete armed;
//! `accounts-refused` that delete pressed once a payment was recorded on the
//! holiday fund behind the window's back, which the core then refuses.
//!
//! The `emptying` views are the window on emptying the book, over the same
//! small book: `emptying-typed` with DELETE typed in its field, so "Empty
//! the book" is on; `emptying-done` as it is once the book is emptied, set
//! by hand, for a picture never empties its book: a book with nothing in
//! it, how many tables were cleared ([`SEED_TABLES`]) and where the copy
//! would be. The panel as it opens is `seeded --panel empty-book`, and over
//! a book that is empty already `empty --panel empty-book`.
//!
//! The `currencies-` views are the window on the book's currencies, over
//! the same small book, with what is done in it once it is laid out, as
//! someone at it would ([`Codes`], [`currency_pixels`]):
//! `currencies-known` with CHF typed, a code the ISO table knows;
//! `currencies-unknown` with XAU typed, Gold named and 4 decimal places
//! chosen; `currencies-existing` with eur typed, a code the book has;
//! `currencies-added` once CHF is added; `currencies-refused` with the ×
//! of US dollars pressed once a rate for them was stored behind the
//! window's back, which the core then refuses. The panel as it opens is
//! `seeded --panel currencies`.
//!
//! The `brief-` views are the window on the brief ([`Briefed`],
//! [`brief_pixels`]): `brief-usual` over the same small book with six
//! months of shopping, two of cafés, a monthly salary and no card payment
//! to come ([`more_months`]), so that two accounts moved against their
//! usual month and no balance goes below zero; `brief-reading` while the
//! brief is asked for, set by hand, for a picture's book answers at once;
//! `brief-choosing` with the chooser for "Save…" showing and
//! `brief-written` once the brief was written to a file, both set by hand,
//! for a picture never reaches a chooser and writes no file.
//! The brief of the small book is `seeded --panel brief`, and of a new one
//! `empty --panel brief`.
//!
//! The `backup-` views are the window on the backups, the "back up" tab,
//! over the same small book, with her home at /home/someone and its
//! Documents as the folder ([`PICTURE_PLACES`]), and what the panel says
//! set by hand through the panel's own handlers, from answers made up for
//! it, for a picture writes no file and never reaches a chooser
//! ([`Backed`], [`backup_pixels`]): `backup-done` once a backup was
//! written; `backup-there` once a backup to a file she chose was refused
//! for it is there; `backup-choosing` with the chooser for "Back up as…"
//! showing; `backup-copies` with from and to set and both toggles on;
//! `backup-csv` once a CSV was written, as many rows in it as the book
//! makes; `backup-no-chooser` once no chooser could be shown. The panel as
//! it opens is `seeded --panel back-up`.
//!
//! The `import-` views are the window on the import tab, over the same
//! small book, with her home at /home/someone, the statements in its
//! Downloads as the window has them, and what is done set through the
//! panel's own handlers, as clicks would ([`Imported`], [`import_pixels`]).
//! The picture writes the statements it reads into a folder of its own
//! beside its book, which the picture's core reads them from and which
//! goes once it is drawn; nothing reaches a chooser. `import-choosing`
//! with the chooser for "Choose file…" showing; `import-unmatched` with a
//! Starling statement no profile fits, its columns and the account
//! chosen; and over the book with a profile for Monzo's statements, two
//! import rules and October's statement committed behind the window's
//! back ([`more_imports`]): `import-matched` with November's statement,
//! which the profile fits; `import-which` the same over the book with a
//! second profile that reads the same columns into Savings
//! ([`second_profile`]), so that both fit and one is to be picked, and
//! `import-which-picked` with Savings' picked; `import-staged` with it
//! read, the café's row unticked; `import-pending` the same with two ticks
//! on their way, set by hand, for a picture's book answers at once;
//! `import-committed` once it is committed; `import-armed` the same with
//! Revert pressed once; `import-refused` with the batch committed behind
//! the window's back and Commit pressed, which the core refuses;
//! `import-one-file` with November's statement and two files dropped on
//! the tab. The tab as it opens is `seeded --panel import`.
//!
//! The `rules` views are the window on the rules, the "recurring" tab,
//! over the same small book with more recurring payments, a card's
//! interest and its minimum payment ([`more_rules`]), with what is done in
//! it once it is laid out, as someone at it would ([`Listed`],
//! [`rules_pixels`]): `rules` the list as the tab opens, every filter with
//! its count; `rules-ended` with "ended" chosen; `rules-search` with
//! "groceries" typed in the search; `rules-search-rent` with "rent" typed
//! in it, which finds the rent and, after it, the rules paid from Current;
//! `rules-ending` with the salary's end chooser open
//! and 28/6/2027 typed in it; `rules-refused` with the rent's chooser
//! open, 1/3/2027 typed, before its change from 1/4/2027, and Enter
//! pressed, which the core refuses; `rules-cards` scrolled to the list's
//! end, where the card and loan rules are. `--pointer` puts the pointer
//! somewhere once that is done, over a rule for its card.
//!
//! The `editor-` views are the rules' editor over the same book ([`Edited`]),
//! opened on a rule, changed, and checked by the core once the typing has
//! paused: `editor-plain` the phone's amount made 32.00 for the whole rule,
//! scrolled to its impact; `editor-whole` the salary's made 2600 for the
//! whole rule, as the form starts; `editor-from` the phone at 35 from
//! 20/5/2027, which splits it, scrolled to its impact; `editor-armed` the
//! salary, with a payment skipped and one moved, on the 6th for the whole
//! rule and Save pressed once, which removes the two and makes a payment
//! fall due; `editor-chain` the card top-up, a chain, its first hop made
//! 120; `editor-custom` a rule with legs of its own, which the editor does
//! not change the amounts of; `editor-undo` the phone with "undo change
//! from 20/3/2027" pressed once; `editor-refused` the gym on the 6th for the
//! whole rule, which its recorded payments stand in the way of; and
//! `editor-upcoming` the phone's editor opened from UPCOMING, with "Edit
//! rule…" pressed in the occurrence editor of its next payment.
//!
//! The `payments` views are the window on the payments register, the
//! "payments" tab, over the same small book with more payments
//! ([`more_payments`]), with what is done in it once it is laid out, as
//! someone at it would ([`Register`], [`payments_pixels`]): `payments` the
//! list as the tab opens; `payments-search` with "shop" typed in the
//! search; `payments-account` filtered to the travel card;
//! `payments-end` scrolled to the list's end, where the next page is
//! listed; `payments-ticked` with three payments ticked;
//! `payments-linked` with those three linked by "Link 3";
//! `payments-kept` with "shop" searched for and the cheese shop renamed
//! as the editor saves, so the search no longer finds it and it is kept
//! where it was; `payments-refused` with two ticked, one of them deleted
//! behind the window's back and "Link 2" pressed, which the core refuses;
//! `payments-editor` and `payments-thread` with the editor's pane open on
//! the cheese shop or the thread's on the card paid off, which is linked.
//! `--pointer` puts the pointer somewhere once that is
//! done, over a payment for its card.
//!
//! The `graph` views are the window on the graph over the same small book
//! with chains, two that meet, a payment back the other way and two that
//! only start and end ([`more_graph`]), the picture brought to rest and
//! fitted, as "fit" leaves it once it has stopped, and then what is done in
//! it, as someone at it would ([`Graphed`], [`graph_pixels`]): `graph` the
//! picture; `graph-node` with the visit to Current two chains meet at
//! clicked, and its side box; `graph-armed` the same with its first link's
//! unlink pressed once; `graph-arrow` with "Into savings" clicked;
//! `graph-menu` with the menu of a right-click on "Card paid off" open;
//! `graph-split` with the travel card's two visits pulled out of its
//! starts and ends; `graph-over-link` with the savings' two pulled out and
//! the later held over the earlier, which it would link;
//! `graph-over-refused` with the travel card's held over the other, whose
//! money arrives after it left; `graph-backwards` the same let go, which
//! links nothing and says why; `graph-zoomed` three notches closer over
//! Current's starts and ends, and dragged 80 left and 40 up. The tab as it
//! opens, fitted a moment after it is first drawn and then come to rest as
//! the window's does, is `seeded --panel graph`, over the seeded book alone.
//!
//! `--select`, `--copy` and `--pointer` ([`Acts`]) do in the window what
//! someone at it would before it is drawn, as the toolkit's own events:
//! click accounts in ACCOUNTS, a shift-click after the first, open an
//! account's copy menu, then put the pointer somewhere, over the chart for
//! its crosshair and readout.

use crate::backup::{self, model::Naming, model::Readable};
use crate::brief;
use crate::core::{Core, Failed as CoreFailed, answered_by};
use crate::emptying::model::{Counts, Emptied, FIELD_LABEL};
use crate::frame;
use crate::import::{self, model::Field};
use crate::kit::focus::give_the_keys;
use crate::kit::choose::{Asker, NO_PORTAL, Places};
use crate::kit::gallery::{Refs, gallery};
use crate::kit::pickers::PAUSE;
use crate::manager::{self, model::Editor};
use crate::model::lines::chart_account_ids;
use crate::model::reply;
use crate::model::rule::{Preset, Weekday, Weekend};
use crate::model::upcoming::group_upcoming;
use crate::overview::new_account::Kind;
use crate::overview::occurrence;
use crate::payments::{self, model::Pane};
use crate::rail::{BookPath, World};
use crate::scenarios::Armed;
use crate::series::Ends;
use crate::state::{AppState, Hypothetical, Panel, SeriesFrom};
use crate::theme;
use crate::today;
use anti_webui::app::headless;
use anti_webui::core::Ui;
use anti_webui::core::event::{
    Key, KeyEvent, Modifiers, NamedKey, PointerButton, ScrollPhase, ScrollSource, WindowEvent,
};
use anti_webui::core::geometry::{PointF, RectI, Scale};
use anti_webui::core::tree::{NodeKind, with_doc};
use anti_webui::prelude::{Div, NodeRef, untrack};
use chrono::NaiveDate;
use minka_ipc::child::News;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The scales a shot can be drawn at. The window is 900 by 620 logical
/// pixels, so these are pictures from 450 by 310 to 3600 by 2480.
pub const SCALES: std::ops::RangeInclusive<f64> = 0.5..=4.0;

/// What a picture is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The window with no book named.
    Refusal,
    /// The window over a new book.
    Empty,
    /// The window over the book [`seed`] makes.
    Seeded,
    /// The window once its core has exited, having said [`CANNOT_OPEN`].
    Stopped,
    /// The kit's page over the book [`seed`] makes, as it opens, with a
    /// snackbar shown.
    Kit,
    /// The same with the account picker's list open.
    KitAccounts,
    /// The same with the list of the account picker that holds an account
    /// open on that account, the picker given the focus by Tab.
    KitTab,
    /// The same with the description picker's list open.
    KitDescriptions,
    /// The same with a date field's calendar open.
    KitCalendar,
    /// The window over the book [`seed`] makes, on the payment form,
    /// filled in as [`Form`] says.
    Payment(Form),
    /// The window over the book [`seed`] makes, on the overview, with what
    /// [`Opened`] says open in it.
    Opened(Opened),
    /// The window over the book [`seed`] makes, on the form for a new
    /// recurring payment, filled in as [`Recurring`] says.
    Series(Recurring),
    /// The window over the book [`seed`] makes, with more scenarios, on
    /// the scenarios, as [`Scenarios`] says.
    WhatIf(Scenarios),
    /// The window over the book [`seed`] makes, with more accounts, on the
    /// account manager, as [`Admin`] says.
    Admin(Admin),
    /// The window over the book [`seed`] makes, on emptying the book, as
    /// [`Wipe`] says.
    Wipe(Wipe),
    /// The window over the book [`seed`] makes, on the currencies, as
    /// [`Codes`] says.
    Codes(Codes),
    /// The window over the book [`seed`] makes, on the brief, as
    /// [`Briefed`] says.
    Briefed(Briefed),
    /// The window over the book [`seed`] makes, with more recurring
    /// payments, on the rules, as [`Listed`] says.
    Rules(Listed),
    /// The window over the book [`seed`] makes, with more payments, on the
    /// payments register, as [`Register`] says.
    Payments(Register),
    /// The window over the book [`seed`] makes, on the backups, as
    /// [`Backed`] says.
    Backup(Backed),
    /// The window over the book [`seed`] makes, on the import tab, as
    /// [`Imported`] says.
    Import(Imported),
    /// The window over the book [`seed`] makes, with what [`more_graph`]
    /// adds, on the graph, as [`Graphed`] says.
    Graph(Graphed),
}

/// What the graph shows in a picture of it ([`graph_pixels`]), over the
/// seeded book with what [`more_graph`] adds, each once the picture has
/// come to rest and been fitted, as "fit" leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graphed {
    /// The picture.
    Rest,
    /// The visit to Current that two chains meet at chosen, with the side
    /// box.
    Node,
    /// The same with the first of its links' "unlink" pressed once.
    Armed,
    /// "Into savings" chosen.
    Arrow,
    /// The menu of a right-click on "Card paid off", whose start is inside
    /// a chain.
    Menu,
    /// The travel card's visits pulled out of its starts and ends: where
    /// "Holiday cash" arrives and "Coffee in Lisbon" leaves.
    Split,
    /// The savings' visits pulled out, and the one "Savings to card"
    /// leaves held over the one "Into savings" arrives at, which it links.
    OverLink,
    /// The travel card's visits pulled out, and the one "Coffee in Lisbon"
    /// leaves held over the one "Holiday cash" arrives at, after it.
    OverRefused,
    /// The same, let go: nothing is linked, and the line says why.
    Backwards,
    /// Three notches of the wheel closer over Current's starts and ends,
    /// and the canvas dragged 80 left and 40 up.
    Zoomed,
}

/// What the rules show in a picture of them ([`rules_pixels`]), over the
/// seeded book with what [`more_rules`] adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listed {
    /// The list as the tab opens.
    All,
    /// "ended" chosen.
    Ended,
    /// What it holds typed in the search: "groceries", or "rent".
    Search(&'static str),
    /// The salary's end chooser open, 28/6/2027 typed in it.
    Ending,
    /// The rent's chooser open, 1/3/2027 typed, before its change from
    /// 1/4/2027, and Enter pressed: the core's refusal on the status line.
    Refused,
    /// The list scrolled to its end: the card and loan rules.
    Cards,
    /// The editor, as [`Edited`] says.
    Editor(Edited),
}

/// What the rules' editor shows in a picture of it ([`rules_pixels`]),
/// over the seeded book with what [`more_rules`] adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edited {
    /// The phone, 32.00 for the whole rule, scrolled to its impact.
    Plain,
    /// The salary, 2600 for the whole rule, as the form starts.
    Whole,
    /// The phone, 35 from 20/5/2027, scrolled to its impact.
    From,
    /// The salary with a payment skipped and one moved, on the 6th for the
    /// whole rule, Save pressed once, scrolled to its foot.
    Armed,
    /// The card top-up, a chain, its first hop 120.
    Chain,
    /// "Split bill", a rule with legs of its own, renamed.
    Custom,
    /// The phone, undo pressed once, scrolled to its foot.
    Undo,
    /// The gym on the 6th for the whole rule, scrolled to its impact.
    Refused,
    /// The phone's editor opened from UPCOMING.
    Upcoming,
}

/// What the payments register shows in a picture of it
/// ([`payments_pixels`]), over the seeded book with what [`more_payments`]
/// adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    /// The list as the tab opens.
    All,
    /// "shop" typed in the search.
    Search,
    /// The list filtered to the travel card.
    Account,
    /// The list scrolled to its end, the next page listed.
    End,
    /// The market stall, the butcher and the cheese shop ticked: "Link 3".
    Ticked,
    /// Those three linked by "Link 3": the butcher's "⛓ 2".
    Linked,
    /// "shop" searched for and the cheese shop renamed by the editor: kept
    /// where it was, with "+1 edited".
    Kept,
    /// The market stall and the butcher ticked, the butcher deleted behind
    /// the window's back and "Link 2" pressed: refused.
    Refused,
    /// The editor's pane open on the cheese shop.
    Editor,
    /// The thread's pane open on the card paid off, which is linked.
    Thread,
    /// The editor on the cheese shop, renamed Fromagerie and its amount
    /// typed over with 12.50.
    EditTyped,
    /// The editor on the payment to the travel card, what arrived typed
    /// over with 120.00: the rate the two amounts make.
    EditFx,
    /// The editor on the cheese shop, sent to the travel card in euros
    /// instead: what arrived emptied, to be typed (Sophie's answer,
    /// 10/12/2026).
    EditEmptied,
    /// The editor on a payment of three legs ([`split_in`]), of which only
    /// the date and the words may be changed.
    EditLegs,
    /// The editor on the card paid off, which is linked, Delete pressed
    /// once: armed, and what deleting does.
    EditArmed,
    /// The editor on the cheese shop, renamed, deleted behind the window's
    /// back and Save pressed: refused.
    EditRefused,
    /// The editor on the card paid off, dated the day before the payment
    /// it is linked from and Save pressed: refused, for the link would run
    /// backwards (Sophie's answer, 11/12/2026).
    EditRedated,
    /// The thread of three ([`rest_back_in`]), the card paid off followed
    /// and its row scrolled into sight: where the money ended up.
    ThreadChain,
    /// The same with the first link's "unlink" pressed once: armed.
    ThreadArmed,
    /// The thread of the cheese shop, which nothing is linked to.
    ThreadAlone,
    /// Her scenario (10/12/2026): the editor on the cheese shop, the book's
    /// newest payment, renamed; from the recurring tab the cheese shop
    /// deleted and "Stamps" recorded, which the book gives its id; the
    /// payments tab shown again, whose look at the book has closed the
    /// editor and says so.
    Checked,
}

/// What the currencies panel shows in a picture of it
/// ([`currency_pixels`]), over the seeded book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codes {
    /// CHF typed: a code the ISO table knows, with its name and scale.
    Known,
    /// XAU typed, Gold named and 4 decimal places chosen: a code the table
    /// does not know.
    Unknown,
    /// eur typed: a code the book has.
    Existing,
    /// CHF added: the snackbar that says so, and its chip with a ×.
    Added,
    /// The × of US dollars pressed once a rate for them was stored behind
    /// the window's back: the core's refusal on the panel's line.
    Refused,
}

/// What the brief shows in a picture of it ([`brief_pixels`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Briefed {
    /// Over the seeded book with [`more_months`]: two accounts moved
    /// against their usual month, and no balance goes below zero.
    Usual,
    /// Over the seeded book while the brief is asked for, set by hand.
    Reading,
    /// Over the seeded book with [`more_months`], the chooser for "Save…"
    /// showing, set by hand.
    Choosing,
    /// The same, once the brief was written to a file, set by hand.
    Written,
}

/// What the backups show in a picture of them ([`backup_pixels`]), over
/// the seeded book, set by hand through the panel's own handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backed {
    /// Once a backup was written to its own name.
    Done,
    /// Once a backup to a file she chose was refused, for it is there.
    There,
    /// With the chooser for "Back up as…" showing.
    Choosing,
    /// With from and to set and both toggles on.
    Copies,
    /// Once a CSV was written into the folder.
    Csv,
    /// Once no chooser could be shown.
    NoChooser,
}

/// What the import tab shows in a picture of it ([`import_pixels`]), over
/// the seeded book, with what [`more_imports`] adds where it says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Imported {
    /// With the chooser for "Choose file…" showing, set by hand.
    Choosing,
    /// A Starling statement no profile fits, its date, amount and
    /// description columns chosen, and Current.
    Unmatched,
    /// With what [`more_imports`] adds: Monzo's November statement, which
    /// the profile fits.
    Matched,
    /// The same, with what [`second_profile`] adds too: both profiles fit,
    /// and neither is picked.
    Which,
    /// The same, with the second picked, as a click on its chip picks it.
    WhichPicked,
    /// The same, read, and the café's row unticked.
    Staged,
    /// The same, with Netflix's tick taken off on its way and Pret's
    /// queued behind it, set by hand.
    Pending,
    /// The same as `Staged`, committed.
    Committed,
    /// The same, with Revert pressed once.
    Armed,
    /// The same as `Staged`, committed behind the window's back, with
    /// Commit pressed, which the core refuses.
    Refused,
    /// The same as `Matched`, with two files dropped on the tab.
    OneFile,
}

/// Where a picture's backups go: a home that is no one's, and its
/// Documents.
pub const PICTURE_HOME: &str = "/home/someone";
pub const PICTURE_DOCUMENTS: &str = "/home/someone/Documents";

/// Them as the window takes them (`AppState::places`).
pub fn picture_places() -> Places {
    Places {
        home: PICTURE_HOME.into(),
        documents: PICTURE_DOCUMENTS.into(),
    }
}

/// What the account manager shows in a picture of it ([`admin_pixels`]),
/// over the seeded book with the accounts of [`more_accounts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admin {
    /// The manager as "edit" opens it.
    List,
    /// Current's name changed to Savings, saved: the core's refusal under
    /// the name.
    Rename,
    /// The card's opening balance open, what is owed on it.
    Owed,
    /// The joint account's opening balance open, below zero.
    Overdrawn,
    /// The holiday fund's delete armed.
    Delete,
    /// That delete pressed once a payment was recorded on the holiday fund
    /// behind the window's back: the core's refusal on the status line.
    Refused,
}

/// What emptying the book shows in a picture of it ([`wipe_pixels`]), over
/// the seeded book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wipe {
    /// DELETE typed in the field.
    Typed,
    /// As it is once the book is emptied, set by hand.
    Done,
}

/// What the scenarios panel shows in a picture of it ([`fill_scenarios`]),
/// over the seeded book with a chain and two scenarios more, as of the day
/// the picture is: "A cheaper flat", switched on, with the cheaper rent in
/// the rent's place and a bus pass; "Live with family", which cancels the
/// rent; and "Holiday", which changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenarios {
    /// The scenarios, none chosen.
    List,
    /// "A cheaper flat" chosen, with its changes.
    Chosen,
    /// The same with its × armed.
    Armed,
    /// The same with the bus pass's × armed.
    ChangeArmed,
    /// The same with the pointer over the bus pass's line: its × shows.
    Hover,
    /// The same with the payments it can cancel listed.
    Cancel,
    /// "+ scenario" pressed: a new scenario's name asked for, with the keys
    /// in it.
    Naming,
    /// "Holiday" chosen.
    Empty,
    /// "Add a payment" pressed for "A cheaper flat": the form for a new
    /// recurring payment, for one only in it.
    Hypothetical,
    /// A new scenario named "A cheaper flat", created: the core's refusal
    /// on the note line.
    Refused,
}

/// What the form for a new recurring payment holds in a picture of it
/// ([`fill_series`]). Each is over the seeded book, as of the day the
/// picture is, which is the form's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recurring {
    /// Nothing typed, as "+ new" opens it.
    New,
    /// The rent from Current, monthly on the 31st.
    Day31,
    /// The weekly shop, every Friday.
    Weekly,
    /// A chain from Current through Savings and the card to Groceries, on
    /// the 15th, the leg from the card less.
    Chain,
    /// The card paid from Current on the 20th, until 20/6/2027.
    EndsOn,
    /// Savings paid into on the 28th, 24 times.
    EndsAfter,
    /// The rent on the 5th, moved later when that is a weekend.
    Weekend,
    /// A smaller flat's rent, only in the scenario "A cheaper flat".
    Hypothetical,
    /// A custom rule that counts its payments, which the book would refuse:
    /// the form does not send it when Ctrl+Enter is pressed, and says why.
    Refused,
    /// The rent of `Day31` while its write is in flight.
    Creating,
}

/// What is open in a picture of the overview ([`open_on_the_overview`]),
/// over the seeded book, as of the day the picture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The new account form, as "+ account" opens it: empty, with the keys
    /// in its name.
    AccountForm,
    /// The form filled in for an asset in euros that starts with 250.
    AccountAsset,
    /// The form filled in for a liability, with what is owed on it.
    AccountLiability,
    /// The form with a name that is taken, created: the core's refusal is
    /// said in it.
    AccountRefused,
    /// The asset's form while its write is in flight.
    AccountCreating,
    /// The occurrence editor on the rent's first slot.
    OccurrencePlain,
    /// The editor on the first slot of a chain from Current through Savings
    /// to the card ([`card_top_up`]).
    OccurrenceChain,
    /// The editor on the cheaper rent's first slot, its scenario on.
    OccurrenceWhatIf,
    /// The chain's, with an amount that would take its second leg below
    /// zero, applied: the core's refusal is said in it.
    OccurrenceRefused,
    /// The rent's, recorded as paid once it had been recorded behind the
    /// window's back: the core's refusal is said in it.
    OccurrencePlainRefused,
}

/// What the payment form holds in a picture of it ([`fill`]). Each is
/// over the seeded book, as of the day the picture is, and the form's
/// date is that day's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A payment from Current to Groceries, ready to record.
    Filled,
    /// A chain from Current through Savings and Card to Groceries, the
    /// leg from Card later and less.
    Chain,
    /// Pounds from Current arriving as euros on the Travel card, with the
    /// rate the two amounts make.
    Conversion,
    /// FROM and TO the same account.
    Differ,
    /// A chain through the account it leaves.
    Twice,
    /// A chain through an account of another currency.
    OneCurrency,
    /// A chain whose stop has a date that is no date.
    StopDate,
    /// An amount below zero.
    Negative,
    /// The payment of `Filled` while its write is in flight.
    Recording,
    /// A chain whose stop is dated before the day it leaves, which the core
    /// refuses when Ctrl+Enter records it.
    Refused,
    /// FROM given the keys and "sa" typed in it, its list open.
    Picker,
}

impl View {
    /// Every view, with the name `--shot` takes for it.
    pub const ALL: [(&'static str, View); 131] = [
        ("refusal", View::Refusal),
        ("empty", View::Empty),
        ("seeded", View::Seeded),
        ("stopped", View::Stopped),
        ("kit", View::Kit),
        ("kit-accounts", View::KitAccounts),
        ("kit-tab", View::KitTab),
        ("kit-descriptions", View::KitDescriptions),
        ("kit-calendar", View::KitCalendar),
        ("payment-filled", View::Payment(Form::Filled)),
        ("payment-chain", View::Payment(Form::Chain)),
        ("payment-fx", View::Payment(Form::Conversion)),
        ("payment-differ", View::Payment(Form::Differ)),
        ("payment-twice", View::Payment(Form::Twice)),
        ("payment-currency", View::Payment(Form::OneCurrency)),
        ("payment-stop-date", View::Payment(Form::StopDate)),
        ("payment-negative", View::Payment(Form::Negative)),
        ("payment-recording", View::Payment(Form::Recording)),
        ("payment-refused", View::Payment(Form::Refused)),
        ("payment-picker", View::Payment(Form::Picker)),
        ("account-form", View::Opened(Opened::AccountForm)),
        ("account-asset", View::Opened(Opened::AccountAsset)),
        ("account-liability", View::Opened(Opened::AccountLiability)),
        ("account-refused", View::Opened(Opened::AccountRefused)),
        ("account-creating", View::Opened(Opened::AccountCreating)),
        ("occurrence-plain", View::Opened(Opened::OccurrencePlain)),
        ("occurrence-chain", View::Opened(Opened::OccurrenceChain)),
        ("occurrence-what-if", View::Opened(Opened::OccurrenceWhatIf)),
        (
            "occurrence-refused",
            View::Opened(Opened::OccurrenceRefused),
        ),
        (
            "occurrence-plain-refused",
            View::Opened(Opened::OccurrencePlainRefused),
        ),
        ("series-new", View::Series(Recurring::New)),
        ("series-31st", View::Series(Recurring::Day31)),
        ("series-weekly", View::Series(Recurring::Weekly)),
        ("series-chain", View::Series(Recurring::Chain)),
        ("series-ends-on", View::Series(Recurring::EndsOn)),
        ("series-ends-after", View::Series(Recurring::EndsAfter)),
        ("series-weekend", View::Series(Recurring::Weekend)),
        ("series-hypothetical", View::Series(Recurring::Hypothetical)),
        ("series-refused", View::Series(Recurring::Refused)),
        ("series-creating", View::Series(Recurring::Creating)),
        ("scenario-list", View::WhatIf(Scenarios::List)),
        ("scenario-chosen", View::WhatIf(Scenarios::Chosen)),
        ("scenario-armed", View::WhatIf(Scenarios::Armed)),
        (
            "scenario-change-armed",
            View::WhatIf(Scenarios::ChangeArmed),
        ),
        ("scenario-hover", View::WhatIf(Scenarios::Hover)),
        ("scenario-cancel", View::WhatIf(Scenarios::Cancel)),
        ("scenario-new", View::WhatIf(Scenarios::Naming)),
        ("scenario-empty", View::WhatIf(Scenarios::Empty)),
        (
            "scenario-hypothetical",
            View::WhatIf(Scenarios::Hypothetical),
        ),
        ("scenario-refused", View::WhatIf(Scenarios::Refused)),
        ("accounts", View::Admin(Admin::List)),
        ("accounts-rename", View::Admin(Admin::Rename)),
        ("accounts-owed", View::Admin(Admin::Owed)),
        ("accounts-overdrawn", View::Admin(Admin::Overdrawn)),
        ("accounts-delete", View::Admin(Admin::Delete)),
        ("accounts-refused", View::Admin(Admin::Refused)),
        ("emptying-typed", View::Wipe(Wipe::Typed)),
        ("emptying-done", View::Wipe(Wipe::Done)),
        ("currencies-known", View::Codes(Codes::Known)),
        ("currencies-unknown", View::Codes(Codes::Unknown)),
        ("currencies-existing", View::Codes(Codes::Existing)),
        ("currencies-added", View::Codes(Codes::Added)),
        ("currencies-refused", View::Codes(Codes::Refused)),
        ("brief-usual", View::Briefed(Briefed::Usual)),
        ("brief-reading", View::Briefed(Briefed::Reading)),
        ("brief-choosing", View::Briefed(Briefed::Choosing)),
        ("brief-written", View::Briefed(Briefed::Written)),
        ("rules", View::Rules(Listed::All)),
        ("rules-ended", View::Rules(Listed::Ended)),
        ("rules-search", View::Rules(Listed::Search("groceries"))),
        ("rules-search-rent", View::Rules(Listed::Search("rent"))),
        ("rules-ending", View::Rules(Listed::Ending)),
        ("rules-refused", View::Rules(Listed::Refused)),
        ("rules-cards", View::Rules(Listed::Cards)),
        ("editor-plain", View::Rules(Listed::Editor(Edited::Plain))),
        ("editor-whole", View::Rules(Listed::Editor(Edited::Whole))),
        ("editor-from", View::Rules(Listed::Editor(Edited::From))),
        ("editor-armed", View::Rules(Listed::Editor(Edited::Armed))),
        ("editor-chain", View::Rules(Listed::Editor(Edited::Chain))),
        ("editor-custom", View::Rules(Listed::Editor(Edited::Custom))),
        ("editor-undo", View::Rules(Listed::Editor(Edited::Undo))),
        ("editor-refused", View::Rules(Listed::Editor(Edited::Refused))),
        ("editor-upcoming", View::Rules(Listed::Editor(Edited::Upcoming))),
        ("payments", View::Payments(Register::All)),
        ("payments-search", View::Payments(Register::Search)),
        ("payments-account", View::Payments(Register::Account)),
        ("payments-end", View::Payments(Register::End)),
        ("payments-ticked", View::Payments(Register::Ticked)),
        ("payments-linked", View::Payments(Register::Linked)),
        ("payments-kept", View::Payments(Register::Kept)),
        ("payments-refused", View::Payments(Register::Refused)),
        ("payments-editor", View::Payments(Register::Editor)),
        ("payments-thread", View::Payments(Register::Thread)),
        ("payments-edit-typed", View::Payments(Register::EditTyped)),
        ("payments-edit-fx", View::Payments(Register::EditFx)),
        ("payments-edit-emptied", View::Payments(Register::EditEmptied)),
        ("payments-edit-legs", View::Payments(Register::EditLegs)),
        ("payments-edit-armed", View::Payments(Register::EditArmed)),
        ("payments-edit-refused", View::Payments(Register::EditRefused)),
        ("payments-edit-redated", View::Payments(Register::EditRedated)),
        ("payments-thread-chain", View::Payments(Register::ThreadChain)),
        ("payments-thread-armed", View::Payments(Register::ThreadArmed)),
        ("payments-thread-alone", View::Payments(Register::ThreadAlone)),
        ("payments-checked", View::Payments(Register::Checked)),
        ("backup-done", View::Backup(Backed::Done)),
        ("backup-there", View::Backup(Backed::There)),
        ("backup-choosing", View::Backup(Backed::Choosing)),
        ("backup-copies", View::Backup(Backed::Copies)),
        ("backup-csv", View::Backup(Backed::Csv)),
        ("backup-no-chooser", View::Backup(Backed::NoChooser)),
        ("import-choosing", View::Import(Imported::Choosing)),
        ("import-unmatched", View::Import(Imported::Unmatched)),
        ("import-matched", View::Import(Imported::Matched)),
        ("import-which", View::Import(Imported::Which)),
        ("import-which-picked", View::Import(Imported::WhichPicked)),
        ("import-staged", View::Import(Imported::Staged)),
        ("import-pending", View::Import(Imported::Pending)),
        ("import-committed", View::Import(Imported::Committed)),
        ("import-armed", View::Import(Imported::Armed)),
        ("import-refused", View::Import(Imported::Refused)),
        ("import-one-file", View::Import(Imported::OneFile)),
        ("graph", View::Graph(Graphed::Rest)),
        ("graph-node", View::Graph(Graphed::Node)),
        ("graph-armed", View::Graph(Graphed::Armed)),
        ("graph-arrow", View::Graph(Graphed::Arrow)),
        ("graph-menu", View::Graph(Graphed::Menu)),
        ("graph-split", View::Graph(Graphed::Split)),
        ("graph-over-link", View::Graph(Graphed::OverLink)),
        ("graph-over-refused", View::Graph(Graphed::OverRefused)),
        ("graph-backwards", View::Graph(Graphed::Backwards)),
        ("graph-zoomed", View::Graph(Graphed::Zoomed)),
    ];

    pub fn named(name: &str) -> Option<View> {
        View::ALL
            .iter()
            .find_map(|&(known, view)| (known == name).then_some(view))
    }

    pub fn name(self) -> &'static str {
        View::ALL
            .iter()
            .find_map(|&(name, view)| (view == self).then_some(name))
            .unwrap_or("")
    }

    /// The names `--shot` takes, for a usage error.
    pub fn names() -> String {
        View::ALL.map(|(name, _)| name).join(", ")
    }

    /// Whether the picture is of a book, which it then makes.
    pub fn has_a_book(self) -> bool {
        matches!(self, View::Empty | View::Seeded)
            || self.is_kit()
            || self.form().is_some()
            || self.opened().is_some()
            || self.recurring().is_some()
            || self.what_if().is_some()
            || self.admin().is_some()
            || self.wipe().is_some()
            || self.codes().is_some()
            || self.briefed().is_some()
            || self.listed().is_some()
            || self.register().is_some()
            || self.backed().is_some()
            || self.imported().is_some()
            || self.graphed().is_some()
    }

    /// What the graph shows, for a picture of it.
    pub fn graphed(self) -> Option<Graphed> {
        match self {
            View::Graph(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the import tab shows, for a picture of it.
    pub fn imported(self) -> Option<Imported> {
        match self {
            View::Import(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the backups show, for a picture of them.
    pub fn backed(self) -> Option<Backed> {
        match self {
            View::Backup(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the rules show, for a picture of them.
    pub fn listed(self) -> Option<Listed> {
        match self {
            View::Rules(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the payments register shows, for a picture of it.
    pub fn register(self) -> Option<Register> {
        match self {
            View::Payments(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the currencies panel shows, for a picture of it.
    pub fn codes(self) -> Option<Codes> {
        match self {
            View::Codes(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the brief shows, for a picture of it.
    pub fn briefed(self) -> Option<Briefed> {
        match self {
            View::Briefed(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the account manager shows, for a picture of it.
    pub fn admin(self) -> Option<Admin> {
        match self {
            View::Admin(shown) => Some(shown),
            _ => None,
        }
    }

    /// What emptying the book shows, for a picture of it.
    pub fn wipe(self) -> Option<Wipe> {
        match self {
            View::Wipe(shown) => Some(shown),
            _ => None,
        }
    }

    /// What the payment form holds, for a picture of it.
    pub fn form(self) -> Option<Form> {
        match self {
            View::Payment(form) => Some(form),
            _ => None,
        }
    }

    /// What is open on the overview, for a picture of it.
    pub fn opened(self) -> Option<Opened> {
        match self {
            View::Opened(opened) => Some(opened),
            _ => None,
        }
    }

    /// What the form for a new recurring payment holds, for a picture of
    /// it.
    pub fn recurring(self) -> Option<Recurring> {
        match self {
            View::Series(recurring) => Some(recurring),
            _ => None,
        }
    }

    /// What the scenarios panel shows, for a picture of it.
    pub fn what_if(self) -> Option<Scenarios> {
        match self {
            View::WhatIf(shown) => Some(shown),
            _ => None,
        }
    }

    /// Whether the picture is of the kit's page, not of the window.
    pub fn is_kit(self) -> bool {
        matches!(
            self,
            View::Kit
                | View::KitAccounts
                | View::KitTab
                | View::KitDescriptions
                | View::KitCalendar
        )
    }

    /// Whether its book is the one [`seed`] makes.
    fn is_seeded(self) -> bool {
        self == View::Seeded
            || self.is_kit()
            || self.form().is_some()
            || self.opened().is_some()
            || self.recurring().is_some()
            || self.what_if().is_some()
            || self.admin().is_some()
            || self.wipe().is_some()
            || self.codes().is_some()
            || self.briefed().is_some()
            || self.listed().is_some()
            || self.register().is_some()
            || self.backed().is_some()
            || self.imported().is_some()
            || self.graphed().is_some()
    }
}

/// A picture the command line asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub view: View,
    /// Where the PNG goes.
    pub file: PathBuf,
    /// The output's scale: physical pixels to a logical one.
    pub scale: f64,
    /// The panel that shows.
    pub panel: Panel,
    /// `--book`: where the picture's book is made and kept, in place of
    /// one that is removed once it is drawn.
    pub book: Option<PathBuf>,
    /// `--today`: the date the picture is as of, in place of today's.
    pub today: Option<NaiveDate>,
    /// `--select` and `--pointer`: what is done in the window before it is
    /// drawn.
    pub acts: Acts,
}

/// What a picture does in the window before it is drawn, as someone at it
/// would, through the toolkit's own events: clicks on accounts in ACCOUNTS
/// ([`Acts::select`]), a right-click on one that opens its copy menu
/// ([`Acts::copy`]), then the pointer put somewhere ([`Acts::pointer`]).
/// The picture is then drawn at rest, as every picture is, with the copy
/// menu open over it if it was opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acts {
    /// The accounts clicked, by name: the first with a click, every other
    /// with a shift-click, so the first is chosen alone and each other added
    /// to it, or taken out again.
    pub select: Vec<String>,
    /// The account right-clicked once the clicks are done, by name.
    pub copy: Option<String>,
    /// Where the pointer is put once that is done, in the window's logical
    /// pixels.
    pub pointer: Option<(f32, f32)>,
}

impl Acts {
    pub fn is_empty(&self) -> bool {
        self.select.is_empty() && self.copy.is_none() && self.pointer.is_none()
    }
}

/// Why no picture was written.
#[derive(Debug, PartialEq)]
pub enum Failed {
    /// What was asked for may not be done: exit status 2.
    Usage(String),
    /// The picture could not be drawn or written: exit status 1.
    Drawing(String),
}

/// The book the `stopped` view's core could not open: a file in a
/// directory that is not there.
pub const NOWHERE: &str = "/nowhere/book.db";

/// What the core says when it cannot open [`NOWHERE`], before it exits
/// with status 1 (`minka_ledger::main`): `cannot open <path>: ` and what
/// `Book::open` gives for it, which a test of the core's glue checks.
pub const CANNOT_OPEN: &str =
    "minka-ledger: cannot open /nowhere/book.db: unable to open database file: /nowhere/book.db";

/// The picture's size in physical pixels, and the scale as the toolkit
/// holds it (in 120ths, as Wayland's fractional scale is), so the two
/// agree.
pub fn size(scale: f64) -> (u32, u32, f64) {
    let scale = Scale::from_f64(scale).as_f64();
    let px = |logical: i32| (logical as f64 * scale).round() as u32;
    (px(frame::WIDTH), px(frame::HEIGHT), scale)
}

/// Where a picture's books are: `minka-ledger` in `$XDG_CACHE_HOME`, or in
/// `~/.cache` when that variable is not set to an absolute path, as the
/// XDG Base Directory spec has it.
pub fn cache_dir(world: &World) -> Result<PathBuf, String> {
    let absolute = |key: &str| {
        (world.var)(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    match (absolute("XDG_CACHE_HOME"), absolute("HOME")) {
        (Some(cache), _) => Ok(cache.join("minka-ledger")),
        (None, Some(home)) => Ok(home.join(".cache/minka-ledger")),
        (None, None) => Err(
            "neither XDG_CACHE_HOME nor HOME is an absolute path, so there is no place for a \
             picture's book"
                .into(),
        ),
    }
}

/// The file a picture's book is made as, if it may be: `named`, with every
/// link and `..` in its directory followed, when that directory is inside
/// `cache` and no file of that name is there. The error says which of
/// those it is not.
///
/// The directory is followed and not the file: a file that is there, a
/// link included, even one to nothing, is refused whatever it is, so
/// nothing is ever opened through a link.
pub fn book_in(cache: &Path, named: &Path, world: &World) -> Result<BookPath, String> {
    let whole = BookPath::of(named, &world.cwd)?;
    let whole = Path::new(whole.as_str());
    let outside = || {
        format!(
            "{} is not inside {}: a picture makes its book only there",
            named.display(),
            cache.display()
        )
    };
    if whole.as_os_str().as_encoded_bytes().ends_with(b"/") {
        return Err(format!("{} names a directory, not a book's file", named.display()));
    }
    let (Some(directory), Some(name)) = (whole.parent(), whole.file_name()) else {
        return Err(outside());
    };
    let place = cache.canonicalize().map_err(|e| {
        format!(
            "{}, where a picture makes its book, cannot be used: {e}",
            cache.display()
        )
    })?;
    let directory = directory
        .canonicalize()
        .map_err(|e| format!("the directory of {} cannot be used: {e}", named.display()))?;
    if !directory.starts_with(&place) {
        return Err(outside());
    }
    let file = directory.join(name);
    match std::fs::symlink_metadata(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{} cannot be looked at: {e}", file.display())),
        Ok(_) => return Err(there_already(&file)),
    }
    // Absolute already, so the directory it was started in is not asked.
    BookPath::of(&file, || Ok(PathBuf::new()))
}

/// What is said of a file that is where a picture's book would be made.
fn there_already(file: &Path) -> String {
    format!(
        "{} is there already: a picture makes its own book and never opens one that exists",
        file.display()
    )
}

/// Makes the file of a picture's book, empty, which `Book::open` then
/// opens as the new book it is. It is made only where nothing is, in one
/// step (`create_new`), so the look [`book_in`] took and the opening are
/// not two steps with room between them: of two pictures started together
/// one makes the file and the other is refused, and a link put at the name
/// in between is refused too, not opened through. The error for a file
/// that is there is `AlreadyExists`.
fn claim(book: &BookPath) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(book.as_str())
        .map(drop)
}

/// The first eight bytes of every PNG file.
const PNG_SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

/// What is where a picture is to go.
#[derive(Debug)]
enum Target {
    /// Nothing: the picture's file is made.
    Absent,
    /// A PNG file, held open: the picture goes into it, in place of what
    /// it holds.
    Png(File),
}

impl Target {
    /// Looks at where a picture is to go, before a book is made or
    /// anything drawn. A file that is there and does not start as every
    /// PNG does is refused, and so is one that cannot be read to see: a
    /// picture replaces a picture and nothing else. A link is followed, so
    /// what it leads to is what is looked at; a link to nothing is refused,
    /// since writing through it would make a file somewhere else.
    ///
    /// A file that is there is opened once, without cutting it, and the
    /// picture is written through the same handle ([`Target::put`]): what
    /// is replaced is the file that was looked at, whatever has been put
    /// at its name since.
    fn at(file: &Path) -> Result<Target, String> {
        let kept = |why: &str| format!("{} {why}, so it is not replaced", file.display());
        let mut there = match OpenOptions::new().read(true).write(true).open(file) {
            Ok(there) => there,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return match std::fs::symlink_metadata(file) {
                    Ok(_) => Err(format!(
                        "{} is a link to a file that is not there, and a picture is not written \
                         through one",
                        file.display()
                    )),
                    Err(_) => Ok(Target::Absent),
                };
            }
            Err(e) => {
                return Err(kept(&format!(
                    "is there and cannot be opened to see whether it is a picture ({e})"
                )));
            }
        };
        // A pipe or a device has no start to read.
        if !there.metadata().is_ok_and(|meta| meta.is_file()) {
            return Err(kept("is there and is not an ordinary file"));
        }
        let mut start = [0; PNG_SIGNATURE.len()];
        match there.read_exact(&mut start) {
            Ok(()) if start == PNG_SIGNATURE => Ok(Target::Png(there)),
            Ok(()) => Err(kept("is there and is not a PNG picture")),
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
                Err(kept("is there and is not a PNG picture"))
            }
            Err(e) => Err(kept(&format!(
                "is there and cannot be read to see whether it is a picture ({e})"
            ))),
        }
    }

    /// Writes the picture, `png`, the whole bytes of a PNG file: into the
    /// PNG that was there, cut to nothing first, or into a file made now
    /// at `file`. That one is made only where nothing is (`create_new`),
    /// so a file put there while the picture was drawn is not written
    /// over.
    fn put(self, file: &Path, png: &[u8]) -> io::Result<()> {
        let mut out = match self {
            Target::Png(mut there) => {
                there.set_len(0)?;
                there.rewind()?;
                there
            }
            Target::Absent => OpenOptions::new().write(true).create_new(true).open(file)?,
        };
        out.write_all(png)
    }
}

/// The small book the `seeded` view is over, made through the methods the
/// window itself calls. It is always the same, and every date in it is
/// written out, so with `--today 2026-12-05` the picture is too: three
/// accounts of one's own in two currencies, a savings account among them
/// that carries a balance into the chart's year and is paid into three
/// times in it; a card owed on; the four accounts they are paid from and
/// into; ten payments, two of them dated after that day, one a payment of
/// the card; the rent each month from January; and a scenario in which a
/// cheaper rent is paid in its place.
pub fn seed(book: &mut Book) -> Result<(), String> {
    let mut call = |method: &str, params: Value| {
        book.call(method, params)
            .map_err(|e| format!("the sample book could not be made: {method}: {e}"))
    };
    let id_of = |made: Value, what: &str| {
        made["id"]
            .as_i64()
            .ok_or_else(|| format!("the sample book could not be made: {what} has no id"))
    };
    let mut account = |name: &str, kind: &str, currency: &str, opening_minor: i64, on: &str| {
        let made = call(
            "account.create",
            json!({
                "name": name, "kind": kind, "currency": currency,
                "opening_minor": opening_minor, "opening_on": on,
            }),
        )?;
        id_of(made, name)
    };
    let current = account("Current", "asset", "GBP", 150_000, "2026-11-01")?;
    let travel = account("Travel card", "asset", "EUR", 20_000, "2026-11-01")?;
    let salary = account("Salary", "income", "GBP", 0, "2026-11-01")?;
    let rent = account("Rent", "expense", "GBP", 0, "2026-11-01")?;
    let groceries = account("Groceries", "expense", "GBP", 0, "2026-11-01")?;
    let cafes = account("Cafés abroad", "expense", "EUR", 0, "2026-11-01")?;
    let savings = account("Savings", "asset", "GBP", 50_000, "2025-06-01")?;
    let card = account("Card", "liability", "GBP", -12_000, "2026-10-15")?;
    let payments = [
        ("2026-03-28", "To savings", salary, savings, 25_000),
        ("2026-06-28", "To savings", salary, savings, 25_000),
        ("2026-09-28", "To savings", salary, savings, 25_000),
        ("2026-11-28", "Salary", salary, current, 250_000),
        ("2026-12-01", "Rent", current, rent, 90_000),
        ("2026-12-01", "Weekly shop", current, groceries, 4_250),
        ("2026-12-03", "Coffee in Lisbon", travel, cafes, 380),
        ("2026-12-04", "Bakery", current, groceries, 1_899),
        ("2026-12-09", "Weekly shop", current, groceries, 4_500),
        ("2026-12-20", "Card payment", current, card, 5_000),
    ];
    for (on, description, from, to, minor) in payments {
        call(
            "txn.create",
            json!({
                "occurred_on": on, "description": description,
                "postings": [
                    { "account_id": from, "amount_minor": -minor },
                    { "account_id": to, "amount_minor": minor },
                ],
            }),
        )?;
    }
    let monthly_rent = |minor: i64, description: &str| {
        json!({
            "description": description, "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
            "dtstart": "2027-01-01",
            "postings": [
                { "account_id": current, "amount_minor": -minor, "role": "primary" },
                { "account_id": rent, "amount_minor": minor, "role": "balancing" },
            ],
        })
    };
    let rents = call("series.create", monthly_rent(90_000, "Rent"))?;
    let rents = id_of(rents, "Rent")?;
    let what_if = call("scenario.create", json!({ "name": "A cheaper flat" }))?;
    let what_if = id_of(what_if, "A cheaper flat")?;
    let mut cheaper = monthly_rent(70_000, "Cheaper rent");
    cheaper["scenario_id"] = json!(what_if);
    cheaper["supersedes_id"] = json!(rents);
    call("series.create", cheaper)?;
    Ok(())
}

/// What a picture is drawn from, once its book is made.
enum Drawn {
    Refusal,
    Stopped,
    /// A book and where it is, shared with [`write`], which closes it once
    /// the picture is drawn.
    Book(BookPath, Rc<RefCell<Option<Book>>>),
}

/// The window's view tree for a picture.
fn view(drawn: Drawn, panel: Panel, today: NaiveDate) -> Div {
    frame::root(state_for(drawn, panel, today))
}

/// The picture's pixels, RGBA8 row by row, at the size [`size`] gives for
/// `scale`: the window at rest, as it is seen once what moves by itself as
/// it opens has stopped (`headless::render_rgba`). md3e's bar under
/// the chosen tab is one such: it is placed 24 wide before its label has
/// been measured, and springs from there to the label's width
/// (anti-webui-md3e's components/tabs.rs:111-137), so a first frame has it
/// at 24.
///
/// `acts` are done first: they are fed to the window as its events once it
/// is laid out, and the picture is drawn at rest after them
/// (`headless::render_settled_rgba`), with the copy menu drawn where a
/// platform with room for it puts it when it was opened
/// (`headless::render_with_popups_rgba`). An account that `acts` names and
/// ACCOUNTS does not show is an error, and no picture.
fn pixels(
    drawn: Drawn,
    panel: Panel,
    today: NaiveDate,
    scale: f64,
    acts: Acts,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (width, height, scale) = size(scale);
    let view = move || view(drawn, panel, today);
    if acts.is_empty() {
        return headless::render_rgba(width, height, scale, view);
    }
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let told = failed.clone();
    let menu = acts.copy.is_some();
    let drive = move |ui: &mut Ui| {
        if let Err(why) = act(ui, &acts, scale) {
            *told.borrow_mut() = Some(why);
        }
    };
    let rgba = if menu {
        headless::render_with_popups_rgba(width, height, scale, view, drive)?
    } else {
        headless::render_settled_rgba(width, height, scale, view, drive)?
    };
    match failed.borrow_mut().take() {
        Some(why) => Err(why.into()),
        None => Ok(rgba),
    }
}

/// Does `acts` in the window, laid out at `scale`.
fn act(ui: &mut Ui, acts: &Acts, scale: f64) -> Result<(), String> {
    let clicks = acts
        .select
        .iter()
        .enumerate()
        .map(|(i, name)| (name, PointerButton::Primary, i > 0))
        .chain(acts.copy.iter().map(|name| (name, PointerButton::Secondary, false)));
    for (i, (name, button, shift)) in clicks.enumerate() {
        let row = leftmost_text(name)
            .ok_or_else(|| format!("no account named {name:?} shows in ACCOUNTS"))?;
        let at = PointF::new(
            row.x as f32 + row.width as f32 / 2.0,
            row.y as f32 + row.height as f32 / 2.0,
        );
        let modifiers = Modifiers {
            shift,
            ..Modifiers::default()
        };
        ui.handle_event(WindowEvent::PointerMoved {
            position: at,
            modifiers,
        });
        ui.update();
        for pressed in [true, false] {
            ui.handle_event(WindowEvent::PointerButton {
                position: at,
                button,
                pressed,
                modifiers,
                // A second apart, so no two clicks are a double click.
                time: 1_000 * i as u32,
            });
            ui.update();
        }
    }
    if let Some((x, y)) = acts.pointer {
        let at = PointF::new((f64::from(x) * scale) as f32, (f64::from(y) * scale) as f32);
        ui.handle_event(WindowEvent::PointerMoved {
            position: at,
            modifiers: Modifiers::default(),
        });
        ui.update();
    }
    Ok(())
}

/// Where the text that says just `name` is, of those that show, in the
/// window's physical pixels, the one furthest to the left: for an account,
/// its row in ACCOUNTS, the overview's left-most box, for the legend says a
/// chosen account's name too; for a button, its label.
fn leftmost_text(name: &str) -> Option<RectI> {
    with_doc(|d| {
        d.nodes
            .iter()
            .filter(|(_, node)| node.visible)
            .filter_map(|(id, node)| match &node.kind {
                NodeKind::Text(text) if text.text == name => d.window_rect(id),
                _ => None,
            })
            .min_by_key(|rect| rect.x)
    })
}

/// The pixels of a picture of the kit's page (`kit::gallery`), at rest, as
/// [`pixels`] draws the window's, once what the view does in it is done:
/// for `kit`, "1,2" typed in the empty money field; for the others, what
/// opens their popup, with that popup drawn over it.
fn kit_pixels(
    drawn: Drawn,
    view: View,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (width, height, scale) = size(scale);
    let made: Rc<Cell<Option<Refs>>> = Rc::default();
    let out = made.clone();
    let page = move || {
        let state = state_for(drawn, Panel::Overview, today);
        let refs = Refs::new();
        out.set(Some(refs));
        gallery(state, refs, view == View::Kit)
    };
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let told = failed.clone();
    let drive = move |ui: &mut Ui| {
        let opened = match made.get() {
            Some(refs) => open_on_the_kit(ui, view, refs, scale),
            None => Err("the kit's page was not built".to_owned()),
        };
        if let Err(why) = opened {
            *told.borrow_mut() = Some(why);
        }
    };
    let rgba = headless::render_with_popups_rgba(width, height, scale, page, drive)?;
    match failed.borrow_mut().take() {
        Some(why) => Err(why.into()),
        None => Ok(rgba),
    }
}

/// Does on the kit's page, laid out at `scale`, what `view` shows, as
/// someone at it would: a click on the empty money field and "1,2" typed;
/// a click on the empty account picker and "rent" typed; Tab from the
/// page's box, which has the keys at first, until the account picker that
/// holds an account has them; a click on the description picker, "C"
/// typed, the pause the picker waits for and Down; or a click on the
/// calendar's button of the date field that holds a date, which is the
/// field's last 34 logical pixels, the icon's box of 32 two in from its
/// end, 36 high (anti-webui-md3e's text_field.rs:43-46, :647-668).
fn open_on_the_kit(ui: &mut Ui, view: View, refs: Refs, scale: f64) -> Result<(), String> {
    let middle = |node: NodeRef, what: &str| {
        node.rect()
            .map(|r| {
                PointF::new(
                    r.x as f32 + r.width as f32 / 2.0,
                    r.y as f32 + r.height as f32 / 2.0,
                )
            })
            .ok_or_else(|| format!("the kit's {what} was not laid out"))
    };
    match view {
        View::Kit => {
            press(ui, middle(refs.typed, "money field")?);
            type_in(ui, "1,2");
        }
        View::KitAccounts => {
            press(ui, middle(refs.to, "account picker")?);
            type_in(ui, "rent");
        }
        View::KitTab => {
            let has_the_keys =
                || with_doc(|d| d.state.focused.is_some() && d.state.focused == refs.from.get());
            for _ in 0..TABS_AT_MOST {
                if has_the_keys() {
                    break;
                }
                headless::press_key(ui, NamedKey::Tab);
            }
            if !has_the_keys() {
                return Err(format!(
                    "{TABS_AT_MOST} Tabs did not reach the kit's account picker"
                ));
            }
        }
        View::KitDescriptions => {
            press(ui, middle(refs.description, "description picker")?);
            type_in(ui, "C");
            ui.tick(Instant::now() + PAUSE + Duration::from_millis(20));
            ui.update();
            headless::press_key(ui, NamedKey::ArrowDown);
        }
        View::KitCalendar => {
            let field = refs
                .dated
                .rect()
                .ok_or_else(|| "the kit's date field was not laid out".to_owned())?;
            let px = |logical: f64| (logical * scale) as f32;
            press(
                ui,
                PointF::new(
                    field.x as f32 + field.width as f32 - px(18.0),
                    field.y as f32 + px(18.0),
                ),
            );
        }
        _ => {}
    }
    Ok(())
}

/// How many Tabs `kit-tab` presses at most on its way to the account
/// picker, the page's first input, which comes after the page's box.
const TABS_AT_MOST: usize = 4;

/// The pointer moved to `at`, in the window's physical pixels, and left
/// there.
fn point(ui: &mut Ui, at: PointF) {
    ui.handle_event(WindowEvent::PointerMoved {
        position: at,
        modifiers: Modifiers::default(),
    });
    ui.update();
}

/// A click at `at`, in the window's physical pixels, with the pointer
/// moved there first.
fn press(ui: &mut Ui, at: PointF) {
    point(ui, at);
    for pressed in [true, false] {
        ui.handle_event(WindowEvent::PointerButton {
            position: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
            time: 0,
        });
        ui.update();
    }
}

/// A key pressed and let go, held with `modifiers`, to what has the focus:
/// the toolkit's `headless::press_key`, with keys held.
fn key(ui: &mut Ui, named: NamedKey, modifiers: Modifiers) {
    for pressed in [true, false] {
        ui.handle_event(WindowEvent::Key(KeyEvent {
            key: Key::Named(named),
            text: None,
            modifiers,
            pressed,
            repeat: false,
        }));
    }
    ui.update();
}

/// `text` typed into what has the focus, a key at a time.
fn type_in(ui: &mut Ui, text: &str) {
    for c in text.chars() {
        for pressed in [true, false] {
            ui.handle_event(WindowEvent::Key(KeyEvent {
                key: Key::Character(c.to_string()),
                text: pressed.then(|| c.to_string()),
                modifiers: Modifiers::default(),
                pressed,
                repeat: false,
            }));
        }
        ui.update();
    }
}

/// The pixels of a picture of the payment form, at rest, as [`pixels`]
/// draws the window's: filled in as `form` says before the window is built
/// ([`fill`]), and with what is done in it once it is laid out, as someone
/// at it would: Ctrl+Enter for `Refused`, from the amount, which has the
/// keys as the form opens; for `Picker`, FROM given the keys and "sa"
/// typed, with its list drawn over the window.
fn payment_pixels(
    drawn: Drawn,
    form: Form,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (width, height, scale) = size(scale);
    let made: Rc<Cell<Option<AppState>>> = Rc::default();
    let out = made.clone();
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let told = failed.clone();
    let window = move || {
        let state = state_for(drawn, Panel::Entry, today);
        if let Err(why) = fill(state, form) {
            *told.borrow_mut() = Some(why);
        }
        out.set(Some(state));
        frame::root(state)
    };
    let drive = move |ui: &mut Ui| {
        let Some(state) = made.get() else {
            return;
        };
        match form {
            Form::Refused => {
                let ctrl = Modifiers {
                    ctrl: true,
                    ..Modifiers::default()
                };
                key(ui, NamedKey::Enter, ctrl);
            }
            Form::Picker => {
                state.payment.inputs.from.focus();
                ui.update();
                type_in(ui, "sa");
            }
            _ => {}
        }
    };
    let rgba = headless::render_with_popups_rgba(width, height, scale, window, drive)?;
    match failed.borrow_mut().take() {
        Some(why) => Err(why.into()),
        None => Ok(rgba),
    }
}

/// The pixels of a picture of the form for a new recurring payment, at
/// rest, as [`pixels`] draws the window's: filled in as `form` says before
/// the window is built ([`fill_series`]), the rule's dates asked of the
/// book as the form opens, and for `Refused`, Ctrl+Enter, from the
/// description, which has the keys as the form opens.
fn series_pixels(
    drawn: Drawn,
    form: Recurring,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let panel = Panel::Series(SeriesFrom::Rules);
    let set_up = move |state| fill_series(state, form);
    let drive = move |ui: &mut Ui, ()| {
        if form == Recurring::Refused {
            let ctrl = Modifiers {
                ctrl: true,
                ..Modifiers::default()
            };
            key(ui, NamedKey::Enter, ctrl);
        }
        Ok(())
    };
    settled_pixels((drawn, panel, today, scale), set_up, drive)
}

/// The pixels of a picture of `panel` at rest, as [`pixels`] draws the
/// window's, over `drawn` as of `today` at `scale`: what `set_up` does to
/// the window's state before the window is built, and what `drive` does,
/// with what `set_up` gave, once it is laid out, as someone at it would.
/// What either says went wrong fails the picture.
fn settled_pixels<T: Copy + 'static>(
    window: (Drawn, Panel, NaiveDate, f64),
    set_up: impl FnOnce(AppState) -> Result<T, String>,
    drive: impl FnOnce(&mut Ui, T) -> Result<(), String>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    driven_pixels(window, false, set_up, drive)
}

/// [`settled_pixels`], with the popups that are open once the window is
/// at rest drawn over it when `popups`, as `render_with_popups_rgba` draws
/// them.
fn driven_pixels<T: Copy + 'static>(
    (drawn, panel, today, scale): (Drawn, Panel, NaiveDate, f64),
    popups: bool,
    set_up: impl FnOnce(AppState) -> Result<T, String>,
    drive: impl FnOnce(&mut Ui, T) -> Result<(), String>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (width, height, scale) = size(scale);
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let (told, acted) = (failed.clone(), failed.clone());
    let made: Rc<Cell<Option<T>>> = Rc::default();
    let out = made.clone();
    let window = move || {
        let state = state_for(drawn, panel, today);
        match set_up(state) {
            Ok(set) => out.set(Some(set)),
            Err(why) => *told.borrow_mut() = Some(why),
        }
        frame::root(state)
    };
    let drive = move |ui: &mut Ui| {
        if let Some(set) = made.get()
            && let Err(why) = drive(ui, set)
        {
            *acted.borrow_mut() = Some(why);
        }
    };
    let rgba = if popups {
        headless::render_with_popups_rgba(width, height, scale, window, drive)?
    } else {
        headless::render_settled_rgba(width, height, scale, window, drive)?
    };
    match failed.borrow_mut().take() {
        Some(why) => Err(why.into()),
        None => Ok(rgba),
    }
}

/// Fills the form for a new recurring payment in as `form` says, over the
/// seeded book, on the form opened from the rules, or for `Hypothetical`
/// from the scenario "A cheaper flat".
fn fill_series(state: AppState, form: Recurring) -> Result<(), String> {
    let account = |name: &str| account_named(state, name);
    let s = state.series;
    let (current, rent) = (account("Current")?, account("Rent")?);
    let payment = |amount: &str, description: &str, from: i64, to: i64| {
        s.amount.set(amount.to_owned());
        s.description.set(description.to_owned());
        s.from.set(Some(from));
        s.to.set(Some(to));
    };
    match form {
        Recurring::New => {}
        Recurring::Day31 | Recurring::Creating => {
            payment("900", "Rent", current, rent);
            s.day.set("31".to_owned());
            s.saving.set(form == Recurring::Creating);
        }
        Recurring::Weekly => {
            payment("42.50", "Weekly shop", current, account("Groceries")?);
            s.preset.set(Preset::Weekly);
            s.weekday.set(Weekday::Fri);
        }
        Recurring::Chain => {
            payment("100", "Card top-up", current, account("Groceries")?);
            s.day.set("15".to_owned());
            s.add_stop(Some(account("Savings")?), "");
            s.add_stop(Some(account("Card")?), "99.50");
        }
        Recurring::EndsOn => {
            payment("150", "Card repayment", current, account("Card")?);
            s.day.set("20".to_owned());
            s.ends.set(Ends::OnDate);
            s.end_on.set("20/6/2027".to_owned());
        }
        Recurring::EndsAfter => {
            payment("100", "Savings plan", current, account("Savings")?);
            s.day.set("28".to_owned());
            s.ends.set(Ends::After);
            s.count.set("24".to_owned());
        }
        Recurring::Weekend => {
            payment("900", "Rent", current, rent);
            s.day.set("5".to_owned());
            s.weekend.set(Weekend::Later);
        }
        Recurring::Hypothetical => {
            let (scenario_id, name) = scenario_named(state, "A cheaper flat")?;
            state.new_hypothetical(Hypothetical { scenario_id, name });
            payment("700", "Smaller flat", current, rent);
        }
        Recurring::Refused => {
            payment("12", "Magazine", current, account("Groceries")?);
            s.preset.set(Preset::Custom);
            s.custom.set("FREQ=MONTHLY;BYMONTHDAY=1;COUNT=3".to_owned());
        }
    }
    Ok(())
}

/// The pixels of a picture of the scenarios, at rest, as [`pixels`] draws
/// the window's: what `shown` says made and chosen before the window is
/// built ([`fill_scenarios`]), and what is done once it is laid out, as
/// someone at it would: a click on "+ scenario" for `Naming`, on "Add a
/// payment" for `Hypothetical` and on Create for `Refused`, and for `Hover`
/// the pointer put over the bus pass.
fn scenario_pixels(
    drawn: Drawn,
    shown: Scenarios,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| fill_scenarios(state, shown);
    let drive = move |ui: &mut Ui, ()| {
        let (text, pressed) = match shown {
            Scenarios::Naming => ("+ scenario", true),
            Scenarios::Hypothetical => ("Add a payment", true),
            Scenarios::Refused => ("Create", true),
            Scenarios::Hover => ("Bus pass", false),
            _ => return Ok(()),
        };
        let at = leftmost_text(text).ok_or_else(|| format!("{text} does not show"))?;
        if pressed {
            press(ui, middle(at));
        } else {
            point(ui, middle(at));
        }
        Ok(())
    };
    settled_pixels((drawn, Panel::Scenarios, today, scale), set_up, drive)
}

/// How many of the seeded book's tables have something in them, which
/// emptying it would clear: what `emptying-done` says, as a test of
/// `emptying` finds emptying a seeded book does.
pub const SEED_TABLES: usize = 6;

/// What [`more_accounts`] made, by id.
struct MoreAccounts {
    holiday: i64,
    joint: i64,
}

/// Adds to the seeded book, through `state`'s core as the window writes:
/// "Holiday fund", an asset nothing uses, and "Joint account", an asset
/// that opened 45.00 overdrawn on 1/11/2026; and hides "Cafés abroad".
fn more_accounts(state: AppState) -> Result<MoreAccounts, String> {
    let made = |name: &str, kind: &str, opening: Option<(i64, &str)>| {
        let mut params = json!({ "name": name, "kind": kind, "currency": "GBP" });
        if let Some((minor, on)) = opening {
            params["opening_minor"] = json!(minor);
            params["opening_on"] = json!(on);
        }
        written(state, "account.create", params)?["id"]
            .as_i64()
            .ok_or_else(|| format!("{name} was made with no id"))
    };
    let holiday = made("Holiday fund", "asset", None)?;
    let joint = made("Joint account", "asset", Some((-4_500, "2026-11-01")))?;
    let cafes = account_named(state, "Cafés abroad")?;
    written(state, "account.close", json!({ "id": cafes, "closed": true }))?;
    Ok(MoreAccounts { holiday, joint })
}

/// The pixels of a picture of the account manager, at rest, as [`pixels`]
/// draws the window's: over the seeded book with [`more_accounts`], and
/// what is done once it is laid out, as someone at it would: for `Rename`,
/// "rename" on Current, Savings typed and Save pressed; for `Owed` and
/// `Overdrawn`, "opening" on the card or the joint account; for `Delete`,
/// the holiday fund's delete pressed once; for `Refused`, a payment
/// recorded on the holiday fund behind the window's back, as a quiet call,
/// and then its delete pressed twice. The pointer is taken away after a
/// press: the refusal's line in the header moves what is under it.
fn admin_pixels(
    drawn: Drawn,
    shown: Admin,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| {
        let more = more_accounts(state)?;
        if shown == Admin::Refused {
            let current = account_named(state, "Current")?;
            asked(
                state,
                "txn.create",
                json!({
                    "occurred_on": "2026-12-02", "description": "Deposit",
                    "postings": [
                        { "account_id": current, "amount_minor": -10_000 },
                        { "account_id": more.holiday, "amount_minor": 10_000 },
                    ],
                }),
            )?;
        }
        Ok((state, more.holiday, more.joint))
    };
    let drive = move |ui: &mut Ui, (state, holiday, joint): (AppState, i64, i64)| {
        match shown {
            Admin::List => {}
            Admin::Rename => {
                let current = account_named(state, "Current")?;
                manager::open_editor(state, current, Editor::Name);
                ui.update();
                type_in(ui, "Savings");
                let save = leftmost_text("Save").ok_or("Save does not show")?;
                press(ui, middle(save));
                point(ui, PointF::new(1.0, 1.0));
            }
            Admin::Owed => {
                let card = account_named(state, "Card")?;
                manager::open_editor(state, card, Editor::Opening);
            }
            Admin::Overdrawn => manager::open_editor(state, joint, Editor::Opening),
            Admin::Delete => state.manager.armed.set(Some(holiday)),
            Admin::Refused => {
                state.manager.armed.set(Some(holiday));
                ui.update();
                let sure = leftmost_text("sure?").ok_or("sure? does not show")?;
                press(ui, middle(sure));
                point(ui, PointF::new(1.0, 1.0));
            }
        }
        ui.update();
        Ok(())
    };
    settled_pixels((drawn, Panel::Accounts, today, scale), set_up, drive)
}

/// The middle of `rect`.
fn middle(rect: RectI) -> PointF {
    PointF::new(
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

/// The pixels of a picture of emptying the book, at rest, as [`pixels`]
/// draws the window's, over the seeded book, once what `shown` says is
/// done: for `Typed`, a click on the field and DELETE typed; for `Done`,
/// what the panel holds once the book is emptied, set by hand: a book with
/// nothing in it, the tables a seeded book's emptying clears, and a copy
/// beside the picture's book, named as the core names one, as of noon on
/// the picture's day.
fn wipe_pixels(
    drawn: Drawn,
    shown: Wipe,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let drive = move |ui: &mut Ui, state: AppState| {
        match shown {
            Wipe::Typed => {
                let field = leftmost_text(FIELD_LABEL)
                    .ok_or_else(|| format!("{FIELD_LABEL} does not show"))?;
                press(ui, middle(field));
                type_in(ui, "DELETE");
            }
            Wipe::Done => {
                let book = state.book().map(|book| book.as_str().to_owned()).unwrap_or_default();
                let directory = Path::new(&book).parent().unwrap_or(Path::new("/"));
                let backup = directory.join(format!(
                    "book-before-reset-{}-120000.db",
                    today.format("%Y%m%d")
                ));
                let e = state.emptying;
                e.holds.set(Some(Ok(Counts::default())));
                e.emptied.set(Some(Emptied {
                    tables: SEED_TABLES,
                    backup: backup.display().to_string(),
                }));
                ui.update();
            }
        }
        Ok(())
    };
    settled_pixels((drawn, Panel::Danger, today, scale), Ok, drive)
}

/// The pixels of a picture of the currencies, at rest, as [`pixels`] draws
/// the window's, over the seeded book, once what `shown` says is done, as
/// someone at it would: the code given the keys and typed in, for
/// `Unknown` with the name given them and typed in and the chip of 4
/// decimal places pressed, for `Added` with "Add currency" pressed; for
/// `Refused`, a rate between pounds and US dollars stored behind the
/// window's back, as a quiet call, and then the × of US dollars pressed.
/// The pointer is taken away after a press.
fn currency_pixels(
    drawn: Drawn,
    shown: Codes,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| {
        if shown == Codes::Refused {
            let rate = json!({ "base": "GBP", "quote": "USD", "as_of": "2026-12-01",
                               "rate": "1.27" });
            asked(state, "fx.put_rate", rate)?;
        }
        Ok(state)
    };
    let drive = move |ui: &mut Ui, state: AppState| {
        let c = state.currencies;
        let typed = |ui: &mut Ui, input: NodeRef, text: &str| {
            input.focus();
            ui.update();
            type_in(ui, text);
        };
        match shown {
            Codes::Known => typed(ui, c.inputs.code, "CHF"),
            Codes::Unknown => {
                typed(ui, c.inputs.code, "XAU");
                typed(ui, c.inputs.name, "Gold");
                let four = leftmost_text("4").ok_or("the chip of 4 does not show")?;
                press(ui, middle(four));
                point(ui, PointF::new(1.0, 1.0));
            }
            Codes::Existing => typed(ui, c.inputs.code, "eur"),
            Codes::Added => {
                typed(ui, c.inputs.code, "CHF");
                let add = leftmost_text("Add currency").ok_or("Add currency does not show")?;
                press(ui, middle(add));
                point(ui, PointF::new(1.0, 1.0));
            }
            Codes::Refused => {
                let chip = leftmost_text("USD 2dp").ok_or("USD's chip does not show")?;
                press(ui, trailing_icon(chip, scale));
                point(ui, PointF::new(1.0, 1.0));
            }
        }
        ui.update();
        Ok(())
    };
    settled_pixels((drawn, Panel::Currencies, today, scale), set_up, drive)
}

/// The middle of an md3e input chip's trailing icon, its ×, in the
/// window's physical pixels, for the chip whose label is at `label`: 4
/// after the label and 18 wide (anti-webui-md3e's components/chip.rs).
pub(crate) fn trailing_icon(label: RectI, scale: f64) -> PointF {
    let after = ((4.0 + 18.0 / 2.0) * scale) as f32;
    PointF::new(
        (label.x + label.width) as f32 + after,
        label.y as f32 + label.height as f32 / 2.0,
    )
}

/// The pixels of a picture of the brief, at rest, as [`pixels`] draws the
/// window's: for `Usual`, `Choosing` and `Written`, over the seeded book
/// with [`more_months`], the chooser showing or the brief written as set
/// by hand; for `Reading`, over the seeded book, with the brief it was
/// given let go and "reading the book…" said, set by hand once it is laid
/// out.
fn brief_pixels(
    drawn: Drawn,
    shown: Briefed,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state: AppState| {
        if shown != Briefed::Reading {
            more_months(state)?;
        }
        match shown {
            Briefed::Choosing => state.chooser.shows.set(Some(Asker::Brief)),
            Briefed::Written => {
                let path = format!("{PICTURE_DOCUMENTS}/{}", brief::model::save_name(today));
                brief::saved(state, Ok(json!({ "written": path })));
            }
            Briefed::Usual | Briefed::Reading => {}
        }
        Ok(state)
    };
    let drive = move |ui: &mut Ui, state: AppState| {
        if shown == Briefed::Reading {
            let b = state.brief;
            b.answer.set(None);
            b.reading.set(true);
            ui.update();
        }
        Ok(())
    };
    settled_pixels((drawn, Panel::Brief, today, scale), set_up, drive)
}

/// The pixels of a picture of the backups, at rest, as [`pixels`] draws the
/// window's, over the seeded book, with what `shown` says set by hand
/// through the panel's own handlers once the panel has its folder and
/// today's name: the answers they are given are made up here, for a
/// picture writes no file, but for a CSV's rows, which the book counts as
/// it would for the file. Nothing reaches a chooser.
fn backup_pixels(
    drawn: Drawn,
    shown: Backed,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state: AppState| {
        backup::shows(state, today);
        let b = state.backup;
        match shown {
            Backed::Done => {
                let target = b.naming.with_untracked(Naming::target);
                let answer = json!({ "written": target });
                backup::backed_up(state, target, Ok(answer));
            }
            Backed::There => {
                let chosen = format!("{PICTURE_HOME}/Backups/before the move.db");
                b.naming.update(|naming| naming.adopt(&chosen));
                let refused = CoreFailed::Refused {
                    code: "io".into(),
                    message: format!("{chosen} already exists"),
                };
                backup::backed_up(state, chosen, Err(refused));
            }
            Backed::Choosing => state.chooser.shows.set(Some(Asker::Backup)),
            Backed::Copies => {
                b.from.set("1/11/2026".into());
                b.to.set("30/11/2026".into());
                b.redact.set(true);
                b.forecast.set(true);
            }
            Backed::Csv => {
                let made = asked(state, reply::EXPORT_CSV, json!({}))?;
                let csv = made["csv"]
                    .as_str()
                    .ok_or_else(|| format!("{} gave no csv", reply::EXPORT_CSV))?;
                let rows = csv.lines().count().saturating_sub(1);
                let written = format!("{PICTURE_DOCUMENTS}/{}", Readable::Csv.name(today));
                let answer = json!({ "written": written, "rows": rows });
                backup::copied(state, Readable::Csv, Ok(answer));
            }
            Backed::NoChooser => state.chooser.failed.set(Some(NO_PORTAL.into())),
        }
        Ok(())
    };
    settled_pixels((drawn, Panel::Export, today, scale), set_up, |_, ()| Ok(()))
}

/// Where a picture's statements are, as the window has them: her
/// Downloads.
pub const PICTURE_DOWNLOADS: &str = "/home/someone/Downloads";

/// The statements a picture of the import tab reads, by their names and
/// as a bank writes them: Monzo's for November, which overlaps October's
/// by two lines and has an amount that is not one, and Starling's, whose
/// columns no profile has.
const MONZO_NOVEMBER: (&str, &str) = (
    "monzo-2026-11.csv",
    "Date,Description,Amount,Balance
28/10/2026,SALARY ACME LTD,2500.00,3112.40
30/10/2026,TESCO STORES 3345,-42.15,3070.25
02/11/2026,NETFLIX.COM,-10.99,3059.26
04/11/2026,TESCO STORES 3345,-61.30,2997.96
09/11/2026,CAFE NERO 0112,-3.45,2994.51
11/11/2026,AMAZON MARKETPLACE,refund pending,2994.51
14/11/2026,PRET A MANGER,-6.20,2988.31
28/11/2026,SALARY ACME LTD,2500.00,5488.31
",
);
const STARLING: (&str, &str) = (
    "starling-statement-2026-11.csv",
    "Date,Counter Party,Reference,Type,Amount (GBP),Balance (GBP),Spending Category,Notes
03/11/2026,Octopus Energy,OCTOPUS-1182,DIRECT DEBIT,-84.20,1415.80,BILLS,
06/11/2026,Waitrose,WAITROSE 0442,CARD,-27.35,1388.45,GROCERIES,
12/11/2026,J Smith,RENT NOV,FASTER PAYMENT,-650.00,738.45,GENERAL,
",
);
/// October's, which [`more_imports`] commits behind the window's back.
const MONZO_OCTOBER: (&str, &str) = (
    "monzo-2026-10.csv",
    "Date,Description,Amount,Balance
27/10/2026,TESCO STORES 3345,-38.60,612.40
28/10/2026,SALARY ACME LTD,2500.00,3112.40
30/10/2026,TESCO STORES 3345,-42.15,3070.25
",
);

/// The folder beside a picture's book that its statements are written
/// to, made for the picture, which takes the statements and itself away
/// when it goes.
struct Statements {
    dir: PathBuf,
    written: Vec<PathBuf>,
}

impl Statements {
    /// The folder `<book>.statements`, which must not be there yet, with
    /// November's and Starling's statements in it.
    fn beside(book: &BookPath) -> Result<Statements, String> {
        let dir = PathBuf::from(format!("{}.statements", book.as_str()));
        std::fs::create_dir(&dir)
            .map_err(|e| format!("{} could not be made: {e}", dir.display()))?;
        let mut made = Statements {
            dir,
            written: Vec::new(),
        };
        for (name, text) in [MONZO_NOVEMBER, STARLING] {
            let path = made.dir.join(name);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| format!("{} could not be made: {e}", path.display()))?;
            made.written.push(path.clone());
            file.write_all(text.as_bytes())
                .map_err(|e| format!("{} could not be written: {e}", path.display()))?;
        }
        Ok(made)
    }
}

impl Drop for Statements {
    fn drop(&mut self) {
        for path in &self.written {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_dir(&self.dir);
    }
}

/// `params` with a path the window has in [`PICTURE_DOWNLOADS`] made the
/// statement's of that name in `dir`, as the picture's core reads it.
fn read_from(dir: &Path, mut params: Value) -> Value {
    let name = params
        .get("path")
        .and_then(Value::as_str)
        .and_then(|path| path.strip_prefix(PICTURE_DOWNLOADS))
        .and_then(|rest| rest.strip_prefix('/'))
        .map(str::to_owned);
    if let Some(name) = name {
        params["path"] = json!(dir.join(name).to_string_lossy());
    }
    params
}

/// The pixels of a picture of the import tab, at rest, as [`pixels`] draws
/// the window's, over the seeded book, for all but `Choosing` and
/// `Unmatched` with what [`more_imports`] adds, once what `shown` says is
/// done through the panel's own handlers, as clicks would: a statement
/// chosen; its columns and its account chosen; a profile picked; "Read the
/// file" and a click on the café's row; Commit; two files dropped. The
/// chooser showing, Revert pressed once and the ticks on their way are set
/// by hand, and the commit the core refuses is made behind the window's
/// back first. The statements are written beside the picture's book
/// ([`Statements`]), and the picture's core reads one from there where the
/// window has it in [`PICTURE_DOWNLOADS`]. Nothing reaches a chooser.
fn import_pixels(
    drawn: Drawn,
    shown: Imported,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (path, book) = match &drawn {
        Drawn::Book(path, book) => (path.clone(), book.clone()),
        _ => return Err("the import views are of a book".into()),
    };
    let statements = Statements::beside(&path)?;
    let dir = statements.dir.clone();
    let set_up = move |state: AppState| {
        state.attach(Core::local(state.core, move |method, params| {
            let params = read_from(&dir, params);
            match book.borrow_mut().as_mut() {
                Some(book) => answered_by(book, method, params),
                None => Err(json!({
                    "code": "closed",
                    "message": CoreFailed::NotRunning.to_string(),
                })),
            }
        }));
        match shown {
            Imported::Choosing => state.chooser.shows.set(Some(Asker::Import)),
            Imported::Unmatched => {}
            Imported::Which | Imported::WhichPicked => {
                more_imports(state)?;
                second_profile(state)?;
            }
            _ => more_imports(state)?,
        }
        Ok(state)
    };
    let drive = move |ui: &mut Ui, state: AppState| {
        let i = state.import;
        let downloaded = |(name, _): (&str, &str)| format!("{PICTURE_DOWNLOADS}/{name}");
        let row = |description: &str| {
            i.rows
                .with_untracked(|rows| {
                    rows.iter()
                        .find(|row| row.description == description)
                        .map(|row| row.id)
                })
                .ok_or_else(|| format!("the review shows no row {description:?}"))
        };
        match shown {
            Imported::Choosing => {}
            Imported::Unmatched => {
                import::chosen(state, downloaded(STARLING));
                i.map.update(|map| {
                    map.set(Field::Date, "Date");
                    map.set(Field::Amount, "Amount (GBP)");
                    map.set(Field::Description, "Counter Party");
                });
                i.into.set(Some(account_named(state, "Current")?));
            }
            Imported::Matched | Imported::Which => {
                import::chosen(state, downloaded(MONZO_NOVEMBER))
            }
            Imported::WhichPicked => {
                import::chosen(state, downloaded(MONZO_NOVEMBER));
                ui.update();
                let savings = i
                    .fits
                    .with_untracked(|fits| fits.get(1).copied())
                    .ok_or("the statement fits no second profile")?;
                i.profile.set(Some(savings));
            }
            Imported::OneFile => {
                import::chosen(state, downloaded(MONZO_NOVEMBER));
                ui.update();
                let two = [downloaded(MONZO_NOVEMBER), downloaded(MONZO_OCTOBER)];
                import::dropped(state, &two.map(PathBuf::from));
            }
            Imported::Staged
            | Imported::Pending
            | Imported::Committed
            | Imported::Armed
            | Imported::Refused => {
                import::chosen(state, downloaded(MONZO_NOVEMBER));
                ui.update();
                import::read_file(state);
                ui.update();
                import::tick(state, row("CAFE NERO 0112")?);
                ui.update();
                match shown {
                    Imported::Pending => {
                        // The first on its way first, so that the queue
                        // waits behind it: a core in this process answers
                        // at once.
                        let (netflix, pret) = (row("NETFLIX.COM")?, row("PRET A MANGER")?);
                        i.sending.set(true);
                        i.queue.set(vec![(netflix, false), (pret, false)]);
                    }
                    Imported::Committed => import::commit(state),
                    Imported::Armed => {
                        import::commit(state);
                        i.armed.set(true);
                    }
                    Imported::Refused => {
                        let batch = i.batch.get_untracked().ok_or("November was not read")?;
                        written(state, reply::IMPORT_COMMIT, json!({ "batch_id": batch }))?;
                        ui.update();
                        import::commit(state);
                    }
                    _ => {}
                }
            }
        }
        ui.update();
        Ok(())
    };
    let rgba = settled_pixels((drawn, Panel::Import, today, scale), set_up, drive);
    drop(statements);
    rgba
}

/// Adds to the seeded book, through `state`'s core as the window writes:
/// the profile Monzo, which reads a statement of Current by its Date,
/// Amount and Description; two import rules, TESCO to Groceries for money
/// going out and SALARY to Salary for money coming in; and October's
/// statement, staged with the profile, filed by the rules and committed.
fn more_imports(state: AppState) -> Result<(), String> {
    let id = |name: &str| account_named(state, name);
    let current = id("Current")?;
    let profile = written(
        state,
        reply::CREATE_PROFILE,
        json!({
            "name": "Monzo", "date_format": "%d/%m/%Y", "account_id": current,
            "mapping": { "date": "Date", "amount": "Amount", "description": "Description" },
        }),
    )?;
    let profile = profile["id"]
        .as_i64()
        .ok_or("the profile was made with no id")?;
    for (name, pattern, sign, far) in [
        ("Tesco", "TESCO", -1, id("Groceries")?),
        ("Salary", "SALARY", 1, id("Salary")?),
    ] {
        written(
            state,
            "import.create_rule",
            json!({ "name": name, "pattern": pattern, "sign": sign, "set_far_account_id": far }),
        )?;
    }
    let (name, text) = MONZO_OCTOBER;
    let staged = written(
        state,
        reply::STAGE,
        json!({ "profile_id": profile, "csv": text, "source_name": name }),
    )?;
    let batch = staged["batch_id"]
        .as_i64()
        .ok_or("October was staged with no batch")?;
    written(state, reply::CATEGORISE, json!({ "batch_id": batch }))?;
    written(state, reply::IMPORT_COMMIT, json!({ "batch_id": batch }))?;
    Ok(())
}

/// Adds to what [`more_imports`] adds, through `state`'s core as the
/// window writes: the profile "Monzo savings", which reads the same
/// columns as Monzo into Savings, as a second account at one bank would.
fn second_profile(state: AppState) -> Result<(), String> {
    let savings = account_named(state, "Savings")?;
    written(
        state,
        reply::CREATE_PROFILE,
        json!({
            "name": "Monzo savings", "date_format": "%d/%m/%Y", "account_id": savings,
            "mapping": { "date": "Date", "amount": "Amount", "description": "Description" },
        }),
    )?;
    Ok(())
}

/// Adds to the seeded book, through `state`'s core as the window writes:
/// the weekly shop on a day of each month from June to November 2026,
/// more in November; coffee abroad in October and November, less in
/// November; a salary of 2500.00 into Current on the 28th of each month
/// from 28/12/2026; and it takes the card payment of 20/12/2026 out. So
/// two accounts moved against their usual month, one on two months alone,
/// and no account that moves before the horizon goes below zero.
fn more_months(state: AppState) -> Result<(), String> {
    let id = |name: &str| account_named(state, name);
    let (current, groceries) = (id("Current")?, id("Groceries")?);
    let (travel, cafes, salary) = (id("Travel card")?, id("Cafés abroad")?, id("Salary")?);
    let paid = |on: &str, description: &str, from: i64, to: i64, minor: i64| {
        written(
            state,
            "txn.create",
            json!({
                "occurred_on": on, "description": description,
                "postings": [
                    { "account_id": from, "amount_minor": -minor },
                    { "account_id": to, "amount_minor": minor },
                ],
            }),
        )
        .map(drop)
    };
    for (on, minor) in [
        ("2026-06-12", 4_000),
        ("2026-07-10", 4_200),
        ("2026-08-14", 3_800),
        ("2026-09-11", 4_100),
        ("2026-10-09", 3_950),
        ("2026-11-13", 9_500),
    ] {
        paid(on, "Weekly shop", current, groceries, minor)?;
    }
    paid("2026-10-03", "Coffee in Porto", travel, cafes, 3_000)?;
    paid("2026-11-07", "Coffee in Lisbon", travel, cafes, 500)?;
    written(
        state,
        "series.create",
        json!({
            "description": "Salary", "rrule": "FREQ=MONTHLY;BYMONTHDAY=28",
            "dtstart": "2026-12-28",
            "postings": [
                { "account_id": current, "amount_minor": 250_000, "role": "primary" },
                { "account_id": salary, "amount_minor": -250_000, "role": "balancing" },
            ],
        }),
    )?;
    let listed = asked(state, "txn.list", json!({ "from": "2026-12-20", "to": "2026-12-20" }))?;
    let card_payment = listed
        .as_array()
        .and_then(|txns| {
            txns.iter()
                .find(|txn| txn["description"] == "Card payment")
                .and_then(|txn| txn["id"].as_i64())
        })
        .ok_or("the sample book has no card payment on 20/12/2026")?;
    written(state, "txn.delete", json!({ "id": card_payment })).map(drop)
}

/// The pixels of a picture of the rules, at rest, as [`pixels`] draws the
/// window's, over the seeded book with what [`more_rules`] adds, once what
/// `shown` says is done, as someone at it would: a click on "ended 1";
/// "groceries" or "rent" typed in the search, given the keys; the salary's "end" pressed and
/// 28/6/2027 typed in its chooser's day, emptied first; the same on the
/// rent with 1/3/2027, and Enter; the list scrolled to its end; or the
/// editor opened and changed as [`Edited`] says ([`edit`]). Then the
/// pointer is put at `pointer`, in the window's logical pixels, or taken
/// away after a press.
fn rules_pixels(
    drawn: Drawn,
    shown: Listed,
    today: NaiveDate,
    scale: f64,
    pointer: Option<(f32, f32)>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| {
        let made = more_rules(state)?;
        if let Listed::Editor(edited) = shown {
            before_editing(state, edited)?;
        }
        Ok((state, made))
    };
    let drive = move |ui: &mut Ui, (state, made): (AppState, MoreRules)| {
        let r = state.rules;
        let ending = |ui: &mut Ui, name: &str, lineage: i64, day: &str| -> Result<(), String> {
            let end = on_the_row_of(name, crate::rules::model::END)
                .ok_or_else(|| format!("no rule named {name:?} shows with its end"))?;
            press(ui, middle(end));
            if r.ending.get_untracked() != Some(lineage) {
                return Err(format!("the end chooser of {name:?} did not open"));
            }
            r.end_on.set(String::new());
            r.inputs.end.focus();
            ui.update();
            type_in(ui, day);
            Ok(())
        };
        let mut pressed = false;
        match shown {
            Listed::All => {}
            Listed::Ended => {
                let chip = leftmost_text("ended 1").ok_or("no chip says \"ended 1\"")?;
                press(ui, middle(chip));
                pressed = true;
            }
            Listed::Search(typed) => {
                r.inputs.search.focus();
                ui.update();
                type_in(ui, typed);
            }
            Listed::Ending => {
                ending(ui, "Salary", made.salary, "28/6/2027")?;
                pressed = true;
            }
            Listed::Refused => {
                ending(ui, "Rent", made.rent, "1/3/2027")?;
                key(ui, NamedKey::Enter, Modifiers::default());
                pressed = true;
            }
            Listed::Cards => {
                r.inputs.list.scroll_to(0.0, 100_000.0);
                ui.update();
            }
            Listed::Editor(edited) => pressed = edit(ui, state, edited)?,
        }
        match pointer {
            Some((x, y)) => point(
                ui,
                PointF::new((f64::from(x) * scale) as f32, (f64::from(y) * scale) as f32),
            ),
            None if pressed => point(ui, PointF::new(1.0, 1.0)),
            None => {}
        }
        ui.update();
        Ok(())
    };
    // The editor opened from UPCOMING starts on the overview.
    let panel = match shown {
        Listed::Editor(Edited::Upcoming) => Panel::Overview,
        _ => Panel::Rules,
    };
    settled_pixels((drawn, panel, today, scale), set_up, drive)
}

/// What the book has, or the window shows, before the editor is opened as
/// `edited` says: for `Armed`, the salary's payment of 5/2/2027 skipped and
/// that of 5/3/2027 moved to 8/3/2027 at 2,500.00; for `Custom`, "Split
/// bill", 60.00 from Current on the 10th of each month from 10/12/2026, 40.00
/// of it to Groceries and 20.00 to Savings; for `Upcoming`, the occurrence
/// editor on the phone's next payment in UPCOMING.
fn before_editing(state: AppState, edited: Edited) -> Result<(), String> {
    match edited {
        Edited::Armed => {
            let as_of = today::iso(state.today.get_untracked());
            let review = asked(state, reply::REVIEW, json!({ "as_of": as_of }))?;
            let review = reply::review(&review).map_err(|why| why.to_string())?;
            let salary = review
                .rules
                .iter()
                .find(|rule| rule.description == "Salary")
                .and_then(|rule| rule.current.ids.first().copied())
                .ok_or("the book has no salary")?;
            written(
                state,
                "series.override",
                json!({ "series_id": salary, "occurrence_on": "2027-02-05", "action": "skip" }),
            )?;
            written(
                state,
                "series.override",
                json!({ "series_id": salary, "occurrence_on": "2027-03-05", "action": "amend",
                        "moved_to": "2027-03-08", "amount_minor": 250_000 }),
            )
            .map(drop)
        }
        Edited::Custom => {
            let id = |name: &str| account_named(state, name);
            let (current, groceries, savings) = (id("Current")?, id("Groceries")?, id("Savings")?);
            written(
                state,
                "series.create",
                json!({
                    "description": "Split bill", "rrule": "FREQ=MONTHLY;BYMONTHDAY=10",
                    "dtstart": "2026-12-10",
                    "postings": [
                        { "account_id": current, "amount_minor": -6_000, "role": "primary" },
                        { "account_id": groceries, "amount_minor": 4_000, "role": "balancing" },
                        { "account_id": savings, "amount_minor": 2_000, "role": "other" },
                    ],
                }),
            )
            .map(drop)
        }
        Edited::Upcoming => open_row(state, "Phone"),
        _ => Ok(()),
    }
}

/// Opens the rules' editor and changes what `edited` says, as someone at it
/// would, lets the pause before its check run out, so that the core checks
/// the change, then presses Save or undo once for `Armed` and `Undo`, and
/// scrolls the form to its foot where the impact is what is drawn. Says
/// whether a button was pressed.
fn edit(ui: &mut Ui, state: AppState, edited: Edited) -> Result<bool, String> {
    use crate::rules::editor::model as editor;
    let f = state.rules.form;
    let name = match edited {
        Edited::Plain | Edited::From | Edited::Undo | Edited::Upcoming => "Phone",
        Edited::Whole | Edited::Armed => "Salary",
        Edited::Chain => "Card top-up",
        Edited::Custom => "Split bill",
        Edited::Refused => "Gym",
    };
    if edited == Edited::Upcoming {
        let at = leftmost_text("Edit rule…").ok_or("\"Edit rule…\" does not show")?;
        press(ui, middle(at));
    } else {
        let review = state.rules.review.get_untracked().ok_or("the rules were not read")?;
        let rule = reply::review(&review)
            .map_err(|why| why.to_string())?
            .rules
            .into_iter()
            .find(|rule| rule.description == name)
            .ok_or_else(|| format!("no rule named {name:?}"))?;
        crate::rules::open_editor(state, rule, None);
    }
    ui.update();
    let opened = state.rules.editor.with_untracked(|opened| {
        opened.as_ref().map(|opened| opened.rule.description.clone())
    });
    if opened.as_deref() != Some(name) {
        return Err(format!("the editor did not open on {name:?}"));
    }
    match edited {
        Edited::Plain => {
            f.mode.set(editor::Mode::Whole);
            f.amounts.set(vec!["32.00".to_owned()]);
        }
        Edited::Whole => {
            f.mode.set(editor::Mode::Whole);
            f.amounts.set(vec!["2600".to_owned()]);
        }
        Edited::From => {
            f.from.set("20/5/2027".to_owned());
            f.amounts.set(vec!["35".to_owned()]);
        }
        Edited::Armed | Edited::Refused => {
            f.mode.set(editor::Mode::Whole);
            f.schedule.day.set("6".to_owned());
        }
        Edited::Chain => f.amounts.update(|amounts| {
            if let Some(first) = amounts.first_mut() {
                *first = "120".to_owned();
            }
        }),
        Edited::Custom => f.description.set("Split bills".to_owned()),
        Edited::Undo | Edited::Upcoming => {}
    }
    ui.update();
    ui.tick(Instant::now() + editor::PAUSE + Duration::from_millis(50));
    ui.update();
    if f.check.with_untracked(Option::is_none) {
        return Err(format!("the change to {name:?} was not checked"));
    }
    let to_the_foot = |ui: &mut Ui| {
        f.inputs.form.scroll_to(0.0, 100_000.0);
        ui.update();
    };
    let pressed = match edited {
        Edited::Armed | Edited::Undo => {
            to_the_foot(ui);
            let label = match edited {
                Edited::Armed => "Save",
                _ => "undo change from 20/3/2027",
            };
            let at = leftmost_text(label).ok_or_else(|| format!("{label:?} does not show"))?;
            press(ui, middle(at));
            if !f.armed.get_untracked() && !f.undo_armed.get_untracked() {
                return Err(format!("{label:?} did not ask again"));
            }
            true
        }
        Edited::Upcoming => true,
        _ => false,
    };
    if matches!(
        edited,
        Edited::Plain | Edited::From | Edited::Armed | Edited::Undo | Edited::Refused
    ) {
        to_the_foot(ui);
    }
    Ok(pressed)
}

/// Where the button labelled `label` is on the row of the rule named
/// `name`, in the window's physical pixels: the first such label at or
/// under the name, of those that show.
fn on_the_row_of(name: &str, label: &str) -> Option<RectI> {
    let named = leftmost_text(name)?;
    with_doc(|d| {
        d.nodes
            .iter()
            .filter(|(_, node)| node.visible)
            .filter_map(|(id, node)| match &node.kind {
                NodeKind::Text(text) if text.text == label => d.window_rect(id),
                _ => None,
            })
            .filter(|rect| rect.y >= named.y)
            .min_by_key(|rect| rect.y)
    })
}

/// The rules of [`more_rules`] a picture of them ends, by their lineage.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MoreRules {
    pub(crate) rent: i64,
    pub(crate) salary: i64,
}

/// What a book answers to a method and its parameters, or why it did not:
/// the window's core, or a `Book` in a test.
pub(crate) type Call<'a> = &'a mut dyn FnMut(&str, Value) -> Result<Value, String>;

/// [`more_rules_in`] through `state`'s core, as the window writes, as of
/// the day the window is.
pub(crate) fn more_rules(state: AppState) -> Result<MoreRules, String> {
    let as_of = state.today.get_untracked();
    more_rules_in(
        &mut |method: &str, params: Value| {
            if method.ends_with(".list") {
                asked(state, method, params)
            } else {
                written(state, method, params)
            }
        },
        as_of,
    )
}

/// Adds to the seeded book, through `call`, with `as_of` the day it is
/// for what is changed from a date:
/// - the chain of [`card_top_up`];
/// - "Phone", 25.00 from Current to Groceries on the 20th of each month
///   from 20/10/2026, its first two recorded, 20/1/2027 skipped, 20/2/2027
///   amended to 28.00 for roaming, and changed to 30.00 from 20/3/2027;
/// - "Salary", 2500.00 from Salary into Current on the 5th of each month
///   from 5/11/2026, paid the Friday before when the 5th is at a weekend:
///   as of Saturday 5/12/2026 that day's is due, paid on 4/12/2026 and not
///   recorded;
/// - "Gym", 35.00 from Current to Groceries on the 5th of each month from
///   5/8/2026 to 5/10/2026, all three recorded, so ended;
/// - the rent changed to 950.00 from 1/4/2027, and cancelled in a scenario
///   "Live with family";
/// - the card's interest, 24.9% effective, charged to an account "Card
///   interest" on the 12th from 12/11/2026, with a grace period, and its
///   minimum payment from Current, 3% of the statement and at least 25.00,
///   25 days after it.
pub(crate) fn more_rules_in(call: Call<'_>, as_of: NaiveDate) -> Result<MoreRules, String> {
    let as_of = today::iso(as_of);
    let accounts = call("account.list", json!({}))?;
    let id = |name: &str| {
        accounts
            .as_array()
            .and_then(|accounts| {
                accounts
                    .iter()
                    .find(|account| account["name"] == name)
                    .and_then(|account| account["id"].as_i64())
            })
            .ok_or_else(|| format!("the sample book has no account named {name:?}"))
    };
    let (current, savings, card) = (id("Current")?, id("Savings")?, id("Card")?);
    let (groceries, earned) = (id("Groceries")?, id("Salary")?);
    let made = |made: Value, what: &str| {
        made["id"]
            .as_i64()
            .ok_or_else(|| format!("{what} has no id"))
    };
    let monthly =
        |description: &str, day: u32, from_on: &str, (from, to, minor): (i64, i64, i64)| {
            json!({
                "description": description, "rrule": format!("FREQ=MONTHLY;BYMONTHDAY={day}"),
                "dtstart": from_on,
                "postings": [
                    { "account_id": from, "amount_minor": -minor, "role": "primary" },
                    { "account_id": to, "amount_minor": minor, "role": "balancing" },
                ],
            })
        };
    let record = |series_id: i64, on: &str| json!({ "series_id": series_id, "occurrence_on": on });
    let from = |id: i64, on: &str, minor: i64| {
        json!({
            "id": id, "as_of": as_of, "mode": "from", "from_on": on, "amounts": [minor],
        })
    };
    call("series.create_chain", top_up(current, savings, card))?;
    let phone = monthly("Phone", 20, "2026-10-20", (current, groceries, 2_500));
    let phone = made(call("series.create", phone)?, "the phone")?;
    call("series.record", record(phone, "2026-10-20"))?;
    call("series.record", record(phone, "2026-11-20"))?;
    call(
        "series.override",
        json!({ "series_id": phone, "occurrence_on": "2027-01-20", "action": "skip" }),
    )?;
    call(
        "series.override",
        json!({
            "series_id": phone, "occurrence_on": "2027-02-20", "action": "amend",
            "amount_minor": 2_800, "description": "roaming",
        }),
    )?;
    call("series.revise", from(phone, "2027-03-20", 3_000))?;
    let mut salary = monthly("Salary", 5, "2026-11-05", (earned, current, 250_000));
    salary["weekend_rule"] = json!("before");
    let salary = made(call("series.create", salary)?, "the salary")?;
    let mut gym = monthly("Gym", 5, "2026-08-05", (current, groceries, 3_500));
    gym["until_on"] = json!("2026-10-05");
    let gym = made(call("series.create", gym)?, "the gym")?;
    for on in ["2026-08-05", "2026-09-05", "2026-10-05"] {
        call("series.record", record(gym, on))?;
    }
    let rent = call("series.list", json!({}))?
        .as_array()
        .and_then(|rows| {
            rows.iter()
                .find(|row| row["description"] == "Rent" && row["scenario_id"].is_null())
                .and_then(|row| row["id"].as_i64())
        })
        .ok_or("the sample book has no rent")?;
    let family = call("scenario.create", json!({ "name": "Live with family" }))?;
    let family = made(family, "Live with family")?;
    call(
        "series.create",
        json!({
            "description": "cancelled: Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
            "dtstart": "2027-01-01", "scenario_id": family, "supersedes_id": rent,
            "postings": [],
        }),
    )?;
    call("series.revise", from(rent, "2027-04-01", 95_000))?;
    let charged = call(
        "account.create",
        json!({ "name": "Card interest", "kind": "expense", "currency": "GBP" }),
    )?;
    let charged = made(charged, "Card interest")?;
    let interest = call(
        "interest.create_rule",
        json!({
            "account_id": card, "counter_account_id": charged, "shape": "revolving",
            "capitalise_rrule": "FREQ=MONTHLY;BYMONTHDAY=12",
            "capitalise_dtstart": "2026-11-12", "grace_period": true,
            "quoted_rate": "24.9", "rate_basis": "effective",
        }),
    )?;
    let interest = made(interest, "the card's interest")?;
    call(
        "payment.create_rule",
        json!({
            "account_id": card, "from_account_id": current, "amount_kind": "pct_of_statement",
            "pct": "3", "floor_minor": 2_500, "rrule": "FREQ=MONTHLY;BYMONTHDAY=7",
            "dtstart": "2027-01-07", "interest_rule_id": interest, "due_offset_days": 25,
        }),
    )?;
    Ok(MoreRules { rent, salary })
}

/// What the picture's book answers to `method`, asked through `state`'s
/// core as the window asks: as a write, which the window hears of, or as a
/// quiet read. The book answers before the call returns.
fn answered(state: AppState, method: &str, params: Value, write: bool) -> Result<Value, String> {
    let got: Rc<RefCell<Option<Result<Value, String>>>> = Rc::default();
    let kept = got.clone();
    let named = method.to_owned();
    let hear = move |reply: crate::core::Reply| {
        *kept.borrow_mut() = Some(reply.map_err(|failed| format!("{named}: {failed}")));
    };
    if write {
        state.write(method, params, hear);
    } else {
        state.quiet(method, params, hear);
    }
    let answer = got.borrow_mut().take();
    answer.unwrap_or_else(|| Err(format!("{method} was not answered")))
}

fn written(state: AppState, method: &str, params: Value) -> Result<Value, String> {
    answered(state, method, params, true)
}

fn asked(state: AppState, method: &str, params: Value) -> Result<Value, String> {
    answered(state, method, params, false)
}

/// The payments a picture of the register ticks, in the order it ticks
/// them, which is not the order they are linked in.
const TICKED: [&str; 3] = ["Cheese shop", "Market stall", "Butcher"];

/// The pixels of a picture of the payments register, at rest, as
/// [`pixels`] draws the window's, over the seeded book with what
/// [`more_payments`] adds, once what `shown` says is done, as someone at it
/// would: "shop" typed in the search, given the keys; the travel card
/// chosen in the filter; the list scrolled to its end, and again once the
/// next page has come; clicks on rows, which tick them, and on "Link N";
/// for `Kept`, "shop" typed and the cheese shop renamed Fromagerie as the
/// editor saves a payment ([`payments::keeping`], [`payments::saved`]); for
/// `Refused`, the butcher deleted behind the window's back once it is
/// ticked; a pane opened, and in the editor what is typed over typed,
/// with all the field held chosen first, Delete or Save pressed, or in the
/// thread an "unlink" pressed, as [`Register`] says. Then the pointer is
/// put at `pointer`, in the window's logical pixels, or taken away after a
/// press.
fn payments_pixels(
    drawn: Drawn,
    shown: Register,
    today: NaiveDate,
    scale: f64,
    pointer: Option<(f32, f32)>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| Ok((state, more_payments(state)?));
    let drive = move |ui: &mut Ui, (state, made): (AppState, MorePayments)| {
        let p = state.payments;
        let tick = |ui: &mut Ui, name: &str| -> Result<(), String> {
            let row = leftmost_text(name)
                .ok_or_else(|| format!("no payment named {name:?} shows"))?;
            press(ui, middle(row));
            Ok(())
        };
        let link = |ui: &mut Ui, ticked: usize| -> Result<(), String> {
            let label = payments::model::link_label(ticked);
            let button =
                leftmost_text(&label).ok_or_else(|| format!("no button says {label:?}"))?;
            press(ui, middle(button));
            Ok(())
        };
        let search = |ui: &mut Ui| {
            p.inputs.search.focus();
            ui.update();
            type_in(ui, "shop");
        };
        let e = p.edit;
        let retype = |ui: &mut Ui, input: NodeRef, held, text: &str| {
            give_the_keys(input, held);
            ui.update();
            type_in(ui, text);
        };
        let press_on = |ui: &mut Ui, label: &str| -> Result<(), String> {
            let at = leftmost_text(label).ok_or_else(|| format!("nothing says {label:?}"))?;
            press(ui, middle(at));
            Ok(())
        };
        let call = &mut |method: &str, params: Value| {
            if method.ends_with(".list") {
                asked(state, method, params)
            } else {
                written(state, method, params)
            }
        };
        let open = |ui: &mut Ui, pane: Pane| {
            payments::open_pane(state, pane);
            ui.update();
        };
        let mut pressed = false;
        match shown {
            Register::All => {}
            Register::Search => search(ui),
            Register::Account => p.account.set(Some(made.travel)),
            Register::End => {
                for _ in 0..2 {
                    p.inputs.list.scroll_to(0.0, 100_000.0);
                    ui.update();
                }
            }
            Register::Ticked | Register::Linked => {
                for name in TICKED {
                    tick(ui, name)?;
                }
                if shown == Register::Linked {
                    link(ui, TICKED.len())?;
                }
                pressed = true;
            }
            Register::Kept => {
                search(ui);
                let keeping = payments::keeping(state, made.cheese);
                let stored = written(
                    state,
                    "txn.update",
                    json!({ "id": made.cheese, "description": "Fromagerie" }),
                )?;
                payments::saved(state, keeping, &stored);
            }
            Register::Refused => {
                tick(ui, "Market stall")?;
                tick(ui, "Butcher")?;
                asked(state, "txn.delete", json!({ "id": made.butcher }))?;
                link(ui, 2)?;
                pressed = true;
            }
            Register::Editor => payments::open_pane(state, Pane::Edit(made.cheese)),
            Register::Thread => payments::open_pane(state, Pane::Thread(made.paid_off)),
            Register::EditTyped => {
                open(ui, Pane::Edit(made.cheese));
                e.description.set("Fromagerie".into());
                retype(ui, e.inputs.amount, e.amount, "12.50");
            }
            Register::EditFx => {
                let fx = p
                    .rows
                    .with_untracked(|rows| {
                        rows.iter()
                            .find(|row| row.description == "To the travel card")
                            .map(|row| row.id)
                    })
                    .ok_or("the payment to the travel card is not listed")?;
                open(ui, Pane::Edit(fx));
                retype(ui, e.inputs.arrives, e.arrives, "120.00");
            }
            Register::EditEmptied => {
                open(ui, Pane::Edit(made.cheese));
                e.to.set(Some(made.travel));
            }
            Register::EditLegs => {
                let split = split_in(call)?;
                ui.update();
                open(ui, Pane::Edit(split));
            }
            Register::EditArmed => {
                open(ui, Pane::Edit(made.paid_off));
                press_on(ui, payments::editor::model::DELETE)?;
                pressed = true;
            }
            Register::EditRefused => {
                open(ui, Pane::Edit(made.cheese));
                e.description.set("Fromagerie".into());
                asked(state, "txn.delete", json!({ "id": made.cheese }))?;
                ui.update();
                press_on(ui, "Save")?;
                pressed = true;
            }
            Register::EditRedated => {
                open(ui, Pane::Edit(made.paid_off));
                retype(ui, e.inputs.date, e.date, "24/11/2026");
                press_on(ui, "Save")?;
                pressed = true;
            }
            Register::ThreadChain | Register::ThreadArmed => {
                rest_back_in(call, &made)?;
                ui.update();
                open(ui, Pane::Thread(made.paid_off));
                // The row followed, which the payment added takes under the
                // list's foot, scrolled into sight.
                let at = p
                    .rows
                    .with_untracked(|rows| rows.iter().position(|row| row.id == made.paid_off))
                    .ok_or("the card paid off is not listed")?;
                anti_webui::prelude::scroll_row_into_view(
                    p.inputs.list,
                    at,
                    crate::kit::register::ROW_H,
                );
                ui.update();
                if shown == Register::ThreadArmed {
                    press_on(ui, payments::thread::model::UNLINK)?;
                    pressed = true;
                }
            }
            Register::ThreadAlone => payments::open_pane(state, Pane::Thread(made.cheese)),
            Register::Checked => {
                open(ui, Pane::Edit(made.cheese));
                e.description.set("Fromagerie".into());
                state.open(Panel::Rules);
                ui.update();
                written(state, "txn.delete", json!({ "id": made.cheese }))?;
                let current = account_in(call, "Current")?;
                let groceries = account_in(call, "Groceries")?;
                let again = written(
                    state,
                    "txn.create",
                    payment("2026-12-04", "Stamps", current, groceries, 250),
                )?;
                if again["id"].as_i64() != Some(made.cheese) {
                    return Err("the book did not give the cheese shop's id again".into());
                }
                state.open(Panel::Payments);
                ui.update();
            }
        }
        ui.update();
        match pointer {
            Some((x, y)) => point(
                ui,
                PointF::new((f64::from(x) * scale) as f32, (f64::from(y) * scale) as f32),
            ),
            None if pressed => point(ui, PointF::new(1.0, 1.0)),
            None => {}
        }
        ui.update();
        Ok(())
    };
    settled_pixels((drawn, Panel::Payments, today, scale), set_up, drive)
}

/// What [`more_payments_in`] made, by id.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MorePayments {
    /// The travel card, an account of the seeded book's.
    pub(crate) travel: i64,
    /// Two of the three bought at the market on 2/12/2026, the second and
    /// the third made.
    pub(crate) butcher: i64,
    pub(crate) cheese: i64,
    /// The second of the two payments linked.
    pub(crate) paid_off: i64,
}

/// How many weekly shops [`more_payments_in`] adds: with the rest, more
/// than a page.
pub(crate) const WEEKLY_SHOPS: usize = 72;

/// [`more_payments_in`] through `state`'s core, as the window writes.
pub(crate) fn more_payments(state: AppState) -> Result<MorePayments, String> {
    more_payments_in(&mut |method: &str, params: Value| {
        if method.ends_with(".list") {
            asked(state, method, params)
        } else {
            written(state, method, params)
        }
    })
}

/// Adds to the seeded book, through `call`, more payments than a page of
/// the register holds:
/// - a weekly shop from Current to Groceries every Saturday of the
///   [`WEEKLY_SHOPS`] weeks to 21/11/2026, 35.00 to 54.99;
/// - "From savings", 300.00 from Savings to Current on 25/11/2026, linked
///   to "Card paid off", 120.00 from Current to the card the same day;
/// - "To the travel card", 100.00 from Current converted to 117.12 on the
///   travel card on 30/11/2026;
/// - three bought at the market on 2/12/2026, from Current to Groceries:
///   "Market stall" 8.20, "Butcher" 14.75 and "Cheese shop" 9.30.
pub(crate) fn more_payments_in(call: Call<'_>) -> Result<MorePayments, String> {
    let (current, groceries) = (account_in(call, "Current")?, account_in(call, "Groceries")?);
    let savings = account_in(call, "Savings")?;
    let (travel, card) = (account_in(call, "Travel card")?, account_in(call, "Card")?);
    let made = |made: Value, what: &str| {
        made["id"]
            .as_i64()
            .ok_or_else(|| format!("{what} has no id"))
    };
    let last = NaiveDate::from_ymd_opt(2026, 11, 21).ok_or("no 21/11/2026")?;
    for week in 0..WEEKLY_SHOPS {
        let on = last - chrono::Days::new(7 * week as u64);
        let minor = 3_500 + (week as i64 * 211) % 2_000;
        call(
            "txn.create",
            payment(&today::iso(on), "Weekly shop", current, groceries, minor),
        )?;
    }
    let from_savings = call(
        "txn.create",
        payment("2026-11-25", "From savings", savings, current, 30_000),
    )?;
    let from_savings = made(from_savings, "From savings")?;
    let paid_off = call(
        "txn.create",
        payment("2026-11-25", "Card paid off", current, card, 12_000),
    )?;
    let paid_off = made(paid_off, "Card paid off")?;
    call(
        payments::LINK_METHOD,
        json!({ "from_txn": from_savings, "to_txn": paid_off, "on": "2026-11-25" }),
    )?;
    call(
        "txn.convert",
        json!({
            "occurred_on": "2026-11-30", "description": "To the travel card",
            "from_account": current, "from_minor": 10_000,
            "to_account": travel, "to_minor": 11_712,
        }),
    )?;
    let mut market = Vec::new();
    for (description, minor) in [("Market stall", 820), ("Butcher", 1_475), ("Cheese shop", 930)] {
        let bought = call(
            "txn.create",
            payment("2026-12-02", description, current, groceries, minor),
        )?;
        market.push(made(bought, description)?);
    }
    Ok(MorePayments {
        travel,
        butcher: market[1],
        cheese: market[2],
        paid_off,
    })
}

/// The pixels of a picture of the graph at rest, as [`pixels`] draws the
/// window's, over the seeded book with what [`more_graph`] adds: the
/// picture brought to rest and fitted, as "fit" leaves it once it has
/// stopped, and then what `shown` says done with the pointer, through the
/// toolkit's own events. The menu is drawn over the window, open.
fn graph_pixels(
    drawn: Drawn,
    shown: Graphed,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| Ok((state, more_graph(state)?));
    let drive = move |ui: &mut Ui, (state, made): (AppState, MoreGraph)| {
        graph_acts(ui, state, made, shown, size(scale).2)
    };
    let menu = shown == Graphed::Menu;
    driven_pixels((drawn, Panel::Graph, today, scale), menu, set_up, drive)
}

/// What [`graph_pixels`] does in the window, laid out at `scale`.
fn graph_acts(
    ui: &mut Ui,
    state: AppState,
    made: MoreGraph,
    shown: Graphed,
    scale: f64,
) -> Result<(), String> {
    use crate::graph::model::{Group, Side};
    let t = state.graph;
    ui.update();
    if t.picture.with_untracked(|p| p.drawn().nodes.is_empty()) {
        return Err("the graph drew nothing".into());
    }
    let still = || {
        t.picture.update(|p| {
            while !p.settled() {
                p.step();
            }
            p.fit();
        });
    };
    still();
    ui.update();
    let canvas = t.canvas.rect().ok_or("the graph's canvas is not laid out")?;
    let at = |(x, y): (f64, f64)| {
        PointF::new(
            canvas.x as f32 + (x * scale) as f32,
            canvas.y as f32 + (y * scale) as f32,
        )
    };
    let arrow = |description: &str| {
        t.picture
            .with_untracked(|p| {
                p.drawn()
                    .arrows
                    .iter()
                    .position(|a| a.raw.description == description)
            })
            .ok_or_else(|| format!("no arrow is {description:?}"))
    };
    let visit = |account: &str, txn: i64| {
        t.picture
            .with_untracked(|p| {
                p.drawn().nodes.iter().position(|n| {
                    n.group == Group::Visit && n.account == account && n.txn_ids.contains(&txn)
                })
            })
            .ok_or_else(|| format!("no visit to {account} has payment {txn}"))
    };
    let split = |description: &str, side: Side| -> Result<(), String> {
        let k = arrow(description)?;
        t.picture.update(|p| p.toggle_split(k, side));
        still();
        Ok(())
    };
    let screen = |i: usize| t.picture.with_untracked(|p| p.on_screen(i));
    let on_arrow = |k: usize| {
        t.picture
            .with_untracked(|p| p.on_arrow(k))
            .ok_or_else(|| format!("no point of arrow {k} is clear of the rest"))
    };
    // Each press a second after the one before, so that none is a double
    // click.
    let mut time = 0;
    let mut button = |ui: &mut Ui, at: PointF, button: PointerButton, pressed: bool| {
        time += 1_000;
        ui.handle_event(WindowEvent::PointerButton {
            position: at,
            button,
            pressed,
            modifiers: Modifiers::default(),
            time,
        });
        ui.update();
    };
    let mut drag = |ui: &mut Ui, from: (f64, f64), to: (f64, f64), let_go: bool| {
        point(ui, at(from));
        button(ui, at(from), PointerButton::Primary, true);
        for n in 1..=4 {
            let f = f64::from(n) / 4.0;
            point(ui, at((from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f)));
        }
        if let_go {
            button(ui, at(to), PointerButton::Primary, false);
        }
    };
    let mut held = false;
    match shown {
        Graphed::Rest => {}
        Graphed::Node | Graphed::Armed => {
            let met = visit("Current", made.into_savings)?;
            press(ui, at(screen(met)));
            ui.update();
            if shown == Graphed::Armed {
                let unlink = leftmost_text(payments::thread::model::UNLINK)
                    .ok_or("no link through the visit says unlink")?;
                press(ui, middle(unlink));
            }
        }
        Graphed::Arrow => press(ui, at(on_arrow(arrow("Into savings")?)?)),
        Graphed::Menu => {
            let on = at(on_arrow(arrow("Card paid off")?)?);
            point(ui, on);
            button(ui, on, PointerButton::Secondary, true);
            button(ui, on, PointerButton::Secondary, false);
        }
        Graphed::Split => {
            split("Holiday cash", Side::End)?;
            split("Coffee in Lisbon", Side::Start)?;
        }
        Graphed::OverLink => {
            split("Into savings", Side::End)?;
            split("Savings to card", Side::Start)?;
            let onto = visit("Savings", made.into_savings)?;
            let from = visit("Savings", made.savings_to_card)?;
            drag(ui, screen(from), screen(onto), false);
            held = true;
        }
        Graphed::OverRefused | Graphed::Backwards => {
            split("Holiday cash", Side::End)?;
            split("Coffee in Lisbon", Side::Start)?;
            let onto = visit("Travel card", made.holiday)?;
            let from = t
                .picture
                .with_untracked(|p| {
                    p.drawn().nodes.iter().position(|n| {
                        n.group == Group::Visit && n.account == "Travel card" && n.txn_ids != [made.holiday]
                    })
                })
                .ok_or("the travel card's other visit is not drawn")?;
            let let_go = shown == Graphed::Backwards;
            drag(ui, screen(from), screen(onto), let_go);
            held = !let_go;
        }
        Graphed::Zoomed => {
            let current = t
                .picture
                .with_untracked(|p| {
                    p.drawn()
                        .nodes
                        .iter()
                        .position(|n| n.group == Group::Ends && n.account == "Current")
                })
                .ok_or("Current's starts and ends are not drawn")?;
            let on = at(screen(current));
            point(ui, on);
            for _ in 0..3 {
                ui.handle_event(WindowEvent::Scroll {
                    position: on,
                    delta_x: 0.0,
                    delta_y: -1.0,
                    modifiers: Modifiers::default(),
                    source: ScrollSource::Wheel,
                    phase: ScrollPhase::Single,
                    time: 0,
                });
                ui.update();
            }
            let size = t.picture.with_untracked(|p| p.size());
            let empty = [
                (size.width - 6.0, size.height - 6.0),
                (size.width - 6.0, 6.0),
                (6.0, size.height - 6.0),
                (6.0, 6.0),
            ]
            .into_iter()
            .find(|&(x, y)| {
                t.picture
                    .with_untracked(|p| p.node_at(x, y).is_none() && p.arrow_at(x, y).is_none())
            })
            .ok_or("no corner of the canvas is empty")?;
            drag(ui, empty, (empty.0 - 80.0, empty.1 - 40.0), true);
        }
    }
    ui.update();
    if !held {
        point(ui, PointF::new(1.0, 1.0));
    }
    Ok(())
}

/// What [`more_graph_in`] made: the payments, by their ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MoreGraph {
    /// "From savings" and "Card paid off", linked.
    pub(crate) from_savings: i64,
    pub(crate) paid_off: i64,
    /// "Bonus" and "Expenses back", each linked to "Into savings".
    pub(crate) bonus: i64,
    pub(crate) back: i64,
    pub(crate) into_savings: i64,
    /// "Refund", from Groceries back to Current.
    pub(crate) refund: i64,
    /// "Holiday cash", from Current converted onto the travel card.
    pub(crate) holiday: i64,
    /// "Savings to card".
    pub(crate) savings_to_card: i64,
}

/// [`more_graph_in`] through `state`'s core, as the window writes.
pub(crate) fn more_graph(state: AppState) -> Result<MoreGraph, String> {
    more_graph_in(&mut |method: &str, params: Value| {
        if method.ends_with(".list") {
            asked(state, method, params)
        } else {
            written(state, method, params)
        }
    })
}

/// Adds to the seeded book, through `call`, what the graph draws as more
/// than a payment from one account to another:
/// - a chain: "From savings", 300.00 from Savings to Current on
///   25/11/2026, linked to "Card paid off", 120.00 from Current to the
///   card the same day;
/// - two chains that meet: "Bonus", 200.00, and "Expenses back", 45.00,
///   from Salary to Current on 27/11/2026, each linked to "Into savings",
///   245.00 from Current to Savings on 29/11/2026;
/// - "Refund", 12.00 from Groceries back to Current on 5/12/2026, the
///   other way from the shops;
/// - "Holiday cash", 60.00 from Current converted to 70.00 on the travel
///   card on 6/12/2026, after "Coffee in Lisbon" left it on 3/12/2026;
/// - "Savings to card", 60.00 from Savings to the card on 8/12/2026, after
///   "Into savings" arrived there.
pub(crate) fn more_graph_in(call: Call<'_>) -> Result<MoreGraph, String> {
    let (current, groceries) = (account_in(call, "Current")?, account_in(call, "Groceries")?);
    let (savings, salary) = (account_in(call, "Savings")?, account_in(call, "Salary")?);
    let (travel, card) = (account_in(call, "Travel card")?, account_in(call, "Card")?);
    let mut paid = |on: &str, description: &str, from: i64, to: i64, minor: i64| {
        call("txn.create", payment(on, description, from, to, minor))?["id"]
            .as_i64()
            .ok_or_else(|| format!("{description} has no id"))
    };
    let from_savings = paid("2026-11-25", "From savings", savings, current, 30_000)?;
    let paid_off = paid("2026-11-25", "Card paid off", current, card, 12_000)?;
    let bonus = paid("2026-11-27", "Bonus", salary, current, 20_000)?;
    let back = paid("2026-11-27", "Expenses back", salary, current, 4_500)?;
    let into_savings = paid("2026-11-29", "Into savings", current, savings, 24_500)?;
    let refund = paid("2026-12-05", "Refund", groceries, current, 1_200)?;
    let savings_to_card = paid("2026-12-08", "Savings to card", savings, card, 6_000)?;
    let holiday = call(
        "txn.convert",
        json!({
            "occurred_on": "2026-12-06", "description": "Holiday cash",
            "from_account": current, "from_minor": 6_000,
            "to_account": travel, "to_minor": 7_000,
        }),
    )?["id"]
        .as_i64()
        .ok_or("Holiday cash has no id")?;
    for (from, to) in [(from_savings, paid_off), (bonus, into_savings), (back, into_savings)] {
        call(
            payments::LINK_METHOD,
            json!({ "from_txn": from, "to_txn": to }),
        )?;
    }
    Ok(MoreGraph {
        from_savings,
        paid_off,
        bonus,
        back,
        into_savings,
        refund,
        holiday,
        savings_to_card,
    })
}

/// What `txn.create` is sent for a payment of `minor` from account `from`
/// to account `to` on `on`, ISO, described as `description`.
pub(crate) fn payment(on: &str, description: &str, from: i64, to: i64, minor: i64) -> Value {
    json!({
        "occurred_on": on, "description": description,
        "postings": [
            { "account_id": from, "amount_minor": -minor },
            { "account_id": to, "amount_minor": minor },
        ],
    })
}

/// The id of the account named `name`, through `call`.
pub(crate) fn account_in(call: Call<'_>, name: &str) -> Result<i64, String> {
    call("account.list", json!({}))?
        .as_array()
        .and_then(|accounts| {
            accounts
                .iter()
                .find(|account| account["name"] == name)
                .and_then(|account| account["id"].as_i64())
        })
        .ok_or_else(|| format!("the sample book has no account named {name:?}"))
}

/// Adds to what [`more_payments_in`] made, through `call`, "Rest back to
/// savings", 180.00 from Current to Savings on 26/11/2026, linked from
/// "Card paid off": a thread of three, through which Current nets to
/// zero, Savings gives 120.00 and the card is paid 120.00. Its id.
pub(crate) fn rest_back_in(call: Call<'_>, made: &MorePayments) -> Result<i64, String> {
    let (current, savings) = (account_in(call, "Current")?, account_in(call, "Savings")?);
    let rest = call(
        "txn.create",
        payment(
            "2026-11-26",
            "Rest back to savings",
            current,
            savings,
            18_000,
        ),
    )?["id"]
        .as_i64()
        .ok_or("Rest back to savings has no id")?;
    call(
        payments::LINK_METHOD,
        json!({ "from_txn": made.paid_off, "to_txn": rest, "on": "2026-11-26" }),
    )?;
    Ok(rest)
}

/// Adds to the seeded book, through `call`, "Market and savings", a
/// payment of three legs on 3/12/2026: 45.00 from Current, 15.00 of it to
/// Groceries and 30.00 to Savings. Its id.
fn split_in(call: Call<'_>) -> Result<i64, String> {
    let current = account_in(call, "Current")?;
    let (groceries, savings) = (account_in(call, "Groceries")?, account_in(call, "Savings")?);
    call(
        "txn.create",
        json!({
            "occurred_on": "2026-12-03", "description": "Market and savings",
            "postings": [
                { "account_id": current, "amount_minor": -4_500 },
                { "account_id": groceries, "amount_minor": 1_500 },
                { "account_id": savings, "amount_minor": 3_000 },
            ],
        }),
    )?["id"]
        .as_i64()
        .ok_or_else(|| "Market and savings has no id".to_owned())
}

/// What [`more_scenarios`] made, by id.
struct MoreScenarios {
    flat: i64,
    bus_pass: i64,
    holiday: i64,
}

/// Adds to the seeded book, through `state`'s core as the window writes:
/// the chain of [`card_top_up`]; a bus pass, 45.00 from Current to Groceries
/// on the 3rd of each month from 1/1/2027, in "A cheaper flat"; a scenario
/// "Live with family" that cancels the rent; and a scenario "Holiday" with
/// no change. "A cheaper flat" is switched on.
fn more_scenarios(state: AppState) -> Result<MoreScenarios, String> {
    card_top_up(state)?;
    let (current, groceries) = (
        account_named(state, "Current")?,
        account_named(state, "Groceries")?,
    );
    let (flat, _) = scenario_named(state, "A cheaper flat")?;
    let rent = asked(state, "series.list", json!({}))?
        .as_array()
        .and_then(|rows| {
            rows.iter()
                .find(|row| row["description"] == "Rent" && row["scenario_id"].is_null())
                .and_then(|row| row["id"].as_i64())
        })
        .ok_or("the sample book has no rent")?;
    let id = |made: Value, what: &str| {
        made["id"]
            .as_i64()
            .ok_or_else(|| format!("{what} has no id"))
    };
    let bus_pass = id(
        written(
            state,
            "series.create",
            json!({
                "description": "Bus pass", "rrule": "FREQ=MONTHLY;BYMONTHDAY=3",
                "dtstart": "2027-01-01", "scenario_id": flat,
                "postings": [
                    { "account_id": current, "amount_minor": -4_500, "role": "primary" },
                    { "account_id": groceries, "amount_minor": 4_500, "role": "balancing" },
                ],
            }),
        )?,
        "the bus pass",
    )?;
    let family = id(
        written(
            state,
            "scenario.create",
            json!({ "name": "Live with family" }),
        )?,
        "Live with family",
    )?;
    written(
        state,
        "series.create",
        json!({
            "description": "cancelled: Rent", "rrule": "FREQ=MONTHLY;BYMONTHDAY=1",
            "dtstart": "2027-01-01", "scenario_id": family, "supersedes_id": rent,
            "postings": [],
        }),
    )?;
    let holiday = id(
        written(state, "scenario.create", json!({ "name": "Holiday" }))?,
        "Holiday",
    )?;
    state.toggle_scenario(flat);
    Ok(MoreScenarios {
        flat,
        bus_pass,
        holiday,
    })
}

/// Makes the scenarios [`more_scenarios`] makes, over the seeded book, and
/// chooses, arms or opens in the panel what `shown` says.
fn fill_scenarios(state: AppState, shown: Scenarios) -> Result<(), String> {
    let more = more_scenarios(state)?;
    let w = state.what_if;
    match shown {
        Scenarios::List | Scenarios::Naming => {}
        Scenarios::Chosen | Scenarios::Hypothetical | Scenarios::Hover => {
            w.chosen.set(Some(more.flat))
        }
        Scenarios::Armed => {
            w.chosen.set(Some(more.flat));
            w.armed.set(Some(Armed::Scenario(more.flat)));
        }
        Scenarios::ChangeArmed => {
            w.chosen.set(Some(more.flat));
            w.armed.set(Some(Armed::Change(more.bus_pass)));
        }
        Scenarios::Cancel => {
            w.chosen.set(Some(more.flat));
            w.cancelling.set(true);
        }
        Scenarios::Empty => w.chosen.set(Some(more.holiday)),
        Scenarios::Refused => {
            w.naming.set(true);
            w.name.set("A cheaper flat".to_owned());
        }
    }
    Ok(())
}

/// The id and the name of the scenario named `name` in the sample book.
fn scenario_named(state: AppState, name: &str) -> Result<(i64, String), String> {
    state
        .loaded
        .with_untracked(|loaded| {
            reply::scenarios(loaded.scenarios.as_ref()?)
                .ok()?
                .into_iter()
                .find(|scenario| scenario.name == name)
                .map(|scenario| (scenario.id, scenario.name))
        })
        .ok_or_else(|| format!("the sample book has no scenario named {name:?}"))
}

/// The pixels of a picture of the overview with what `opened` says open in
/// it, at rest, as [`pixels`] draws the window's: the form filled in, or
/// the occurrence opened, before the window is built
/// ([`open_on_the_overview`]), and what is done once it is laid out, as
/// someone at it would: a click on "+ account" for `AccountForm`, on Create
/// for `AccountRefused`, on Apply for `OccurrenceRefused` and on "Record as
/// paid" for `OccurrencePlainRefused`.
fn opened_pixels(
    drawn: Drawn,
    opened: Opened,
    today: NaiveDate,
    scale: f64,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let set_up = move |state| open_on_the_overview(state, opened);
    let drive = move |ui: &mut Ui, ()| {
        let button = match opened {
            Opened::AccountForm => "+ account",
            Opened::AccountRefused => "Create",
            Opened::OccurrenceRefused => "Apply",
            Opened::OccurrencePlainRefused => "Record as paid",
            _ => return Ok(()),
        };
        let at = leftmost_text(button).ok_or_else(|| format!("{button} does not show"))?;
        press(ui, middle(at));
        Ok(())
    };
    settled_pixels((drawn, Panel::Overview, today, scale), set_up, drive)
}

/// Opens on the overview what `opened` says, over the seeded book.
fn open_on_the_overview(state: AppState, opened: Opened) -> Result<(), String> {
    let a = state.account;
    let account = |name: &str, kind: Kind, currency: &str, opening: &str| {
        a.shown.set(true);
        a.name.set(name.to_owned());
        a.kind.set(kind);
        a.currency.set(currency.to_owned());
        a.opening.set(opening.to_owned());
    };
    match opened {
        Opened::AccountForm => {}
        Opened::AccountAsset | Opened::AccountCreating => {
            account("Holiday fund", Kind::Asset, "EUR", "250");
            a.creating.set(opened == Opened::AccountCreating);
        }
        Opened::AccountLiability => account("Loan", Kind::Liability, "GBP", "1,200.50"),
        Opened::AccountRefused => account("Current", Kind::Asset, "GBP", ""),
        Opened::OccurrencePlain => open_row(state, "Rent")?,
        Opened::OccurrencePlainRefused => {
            open_row(state, "Rent")?;
            record_behind_the_windows_back(state)?;
        }
        Opened::OccurrenceChain | Opened::OccurrenceRefused => {
            card_top_up(state)?;
            open_row(state, "Card top-up")?;
            if opened == Opened::OccurrenceRefused {
                state.editing.amount.set("0.20".to_owned());
            }
        }
        Opened::OccurrenceWhatIf => {
            let (what_if, _) = scenario_named(state, "A cheaper flat")?;
            state.toggle_scenario(what_if);
            open_row(state, "Cheaper rent")?;
        }
    }
    Ok(())
}

/// Records as paid the occurrence the editor holds, as a quiet call, which
/// moves nothing the window shows: the editor stays open on it, and the
/// core refuses to record it again.
fn record_behind_the_windows_back(state: AppState) -> Result<(), String> {
    let held = untrack(|| state.editing.occurrence()).ok_or("the editor holds no occurrence")?;
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let told = failed.clone();
    state.quiet(
        "series.record",
        json!({ "series_id": held.series_id, "occurrence_on": today::iso(held.occurrence_on) }),
        move |reply| {
            if let Err(failed) = reply {
                *told.borrow_mut() = Some(format!("the rent could not be recorded: {failed}"));
            }
        },
    );
    let failed = failed.borrow_mut().take();
    failed.map_or(Ok(()), Err)
}

/// Opens in the occurrence editor the first of UPCOMING's rows of
/// `description` that opens it, as a click on that row would: UPCOMING's
/// rows as the overview works them out, with no account chosen.
fn open_row(state: AppState, description: &str) -> Result<(), String> {
    let row = state.loaded.with_untracked(|loaded| {
        let projection = reply::projection(loaded.projection.as_ref()?).ok()?;
        let charted = chart_account_ids(&[], &loaded.open_accounts());
        group_upcoming(
            &projection.occurrences,
            &charted,
            state.today.get_untracked(),
            &loaded.scales(),
        )
        .into_iter()
        .find(|row| row.editable && row.description == description)
    });
    let row = row.ok_or_else(|| format!("UPCOMING has no row of {description:?} to open"))?;
    occurrence::open(state, row.rep);
    Ok(())
}

/// Adds to the book a recurring chain, "Card top-up", from Current through
/// Savings to the card, on the 15th of each month from 15/12/2026, 100.00
/// on its first leg and 99.50 on its second, a fee taken on the way: the
/// seeded book has none, and a picture or a test of a chain's occurrence
/// needs one. Written through `state`'s core, as the window writes.
pub(crate) fn card_top_up(state: AppState) -> Result<(), String> {
    let id = |name: &str| account_named(state, name);
    let (current, savings, card) = (id("Current")?, id("Savings")?, id("Card")?);
    let failed: Rc<RefCell<Option<String>>> = Rc::default();
    let told = failed.clone();
    state.write(
        "series.create_chain",
        top_up(current, savings, card),
        move |reply| {
            if let Err(failed) = reply {
                *told.borrow_mut() = Some(format!("the sample chain could not be made: {failed}"));
            }
        },
    );
    let failed = failed.borrow_mut().take();
    failed.map_or(Ok(()), Err)
}

/// The chain of [`card_top_up`], from `current` through `savings` to
/// `card`.
fn top_up(current: i64, savings: i64, card: i64) -> Value {
    json!({
        "description": "Card top-up", "rrule": "FREQ=MONTHLY;BYMONTHDAY=15",
        "dtstart": "2026-12-15", "from_account": current,
        "hops": [
            { "to_account": savings, "amount_minor": 10_000 },
            { "to_account": card, "amount_minor": 9_950 },
        ],
    })
}

/// The id of the open account named `name` in the sample book.
fn account_named(state: AppState, name: &str) -> Result<i64, String> {
    state
        .loaded
        .with_untracked(|loaded| {
            loaded
                .open_accounts()
                .into_iter()
                .find(|account| account.name == name)
                .map(|account| account.account_id)
        })
        .ok_or_else(|| format!("the sample book shows no account named {name:?}"))
}

/// Fills the payment form in as `form` says, over the seeded book.
fn fill(state: AppState, form: Form) -> Result<(), String> {
    let account = |name: &str| account_named(state, name);
    let p = state.payment;
    let (current, groceries) = (account("Current")?, account("Groceries")?);
    let payment = |amount: &str, description: &str, from: i64, to: i64| {
        p.amount.set(amount.to_owned());
        p.description.set(description.to_owned());
        p.from.set(Some(from));
        p.to.set(Some(to));
    };
    match form {
        Form::Filled | Form::Recording => {
            payment("42.50", "Weekly shop", current, groceries);
            p.saving.set(form == Form::Recording);
        }
        Form::Chain => {
            payment("120", "Card top-up", current, groceries);
            p.add_stop(Some(account("Savings")?), "", "");
            p.add_stop(Some(account("Card")?), "8/12/2026", "119.50");
        }
        Form::Conversion => {
            payment(
                "100",
                "To the travel card",
                current,
                account("Travel card")?,
            );
            p.arrives.set("117.12".to_owned());
        }
        Form::Differ => payment("10", "Weekly shop", current, current),
        Form::Twice => {
            payment("10", "Weekly shop", current, groceries);
            p.add_stop(Some(current), "", "");
        }
        Form::OneCurrency => {
            payment("10", "Weekly shop", current, groceries);
            p.add_stop(Some(account("Travel card")?), "", "");
        }
        Form::StopDate => {
            payment("10", "Weekly shop", current, groceries);
            p.add_stop(Some(account("Savings")?), "32/12/2026", "");
        }
        Form::Negative => payment("-5", "Refund", current, groceries),
        Form::Refused => {
            payment("50", "Card top-up", current, account("Card")?);
            p.add_stop(Some(account("Savings")?), "1/12/2026", "");
        }
        Form::Picker => {}
    }
    Ok(())
}

/// The window's state for a picture, settled: every request the window
/// makes as it opens is answered before this returns.
fn state_for(drawn: Drawn, panel: Panel, today: NaiveDate) -> AppState {
    theme::install();
    let state = match drawn {
        Drawn::Refusal => AppState::new(None, today),
        Drawn::Stopped => {
            // As the core's news would leave it (`core::Status::told`).
            // The book is only named: nothing opens it.
            let nowhere = BookPath::of(Path::new(NOWHERE), || Ok(PathBuf::new()))
                .expect("an absolute path");
            let state = AppState::new(Some(nowhere), today);
            state.core.started();
            state.core.told(News::Stderr(CANNOT_OPEN.into()));
            state.core.told(News::Exited);
            state
        }
        Drawn::Book(path, book) => {
            let state = AppState::new(Some(path), today);
            state.attach(Core::local(state.core, move |method, params| {
                match book.borrow_mut().as_mut() {
                    Some(book) => answered_by(book, method, params),
                    None => Err(json!({
                        "code": "closed",
                        "message": CoreFailed::NotRunning.to_string(),
                    })),
                }
            }));
            state.places.set(picture_places());
            state.follow_book();
            state
        }
    };
    state.open(panel);
    state
}

/// Removes a book's file and the two SQLite keeps beside it while it is
/// open. One that is not there is not an error.
fn remove(book: &BookPath) -> Result<(), String> {
    for suffix in ["", "-wal", "-shm"] {
        let file = format!("{book}{suffix}");
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{file} could not be removed: {e}")),
        }
    }
    Ok(())
}

/// Draws the shot and writes its file. The error says what failed.
pub fn write(shot: &Shot, world: &World) -> Result<(), Failed> {
    let today = shot.today.unwrap_or_else(today::local);
    // First of all, so that for a file that may not be replaced no book is
    // made and nothing is drawn.
    let target = Target::at(&shot.file).map_err(Failed::Drawing)?;
    // The book, and whether it is removed once the picture is drawn.
    let book = if shot.view.has_a_book() {
        let cache = cache_dir(world).map_err(Failed::Drawing)?;
        // A file that is where the book would be made is refused as a
        // `--book` that may not be used is, or, for the picture's own
        // name, as what another picture left or is using.
        let (path, kept, taken): (_, _, fn(String) -> Failed) = match &shot.book {
            Some(named) => (
                book_in(&cache, named, world).map_err(Failed::Usage)?,
                true,
                Failed::Usage,
            ),
            None => {
                std::fs::create_dir_all(&cache)
                    .map_err(|e| Failed::Drawing(format!("{} cannot be made: {e}", cache.display())))?;
                let named = cache.join(format!("picture-{}.db", shot.view.name()));
                let left: fn(String) -> Failed = |why| {
                    Failed::Drawing(format!(
                        "{why}. It is left from a picture that was interrupted, or one is being \
                         drawn now; remove it once none is"
                    ))
                };
                (book_in(&cache, &named, world).map_err(left)?, false, left)
            }
        };
        claim(&path).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => taken(there_already(Path::new(path.as_str()))),
            _ => Failed::Drawing(format!("{path} could not be made: {e}")),
        })?;
        // From here the file is this picture's, to remove if it does not
        // become a book.
        let mut book = Book::open(path.as_str()).map_err(|e| {
            let _ = remove(&path);
            Failed::Drawing(format!("{path} could not be made: {e}"))
        })?;
        let seeded = if shot.view.is_seeded() {
            seed(&mut book)
        } else {
            Ok(())
        };
        if let Err(why) = seeded {
            drop(book);
            // Half a sample is no book to keep, wherever it was made.
            let _ = remove(&path);
            return Err(Failed::Drawing(why));
        }
        Some((path, Rc::new(RefCell::new(Some(book))), kept))
    } else {
        None
    };
    let drawn = match (shot.view, &book) {
        (View::Refusal, _) => Drawn::Refusal,
        (View::Stopped, _) => Drawn::Stopped,
        (_, Some((path, book, _))) => Drawn::Book(path.clone(), book.clone()),
        (_, None) => return Err(Failed::Drawing("the picture's book was not made".into())),
    };
    let (width, height, _) = size(shot.scale);
    let rendered = if shot.view.is_kit() {
        kit_pixels(drawn, shot.view, today, shot.scale)
    } else if let Some(form) = shot.view.form() {
        payment_pixels(drawn, form, today, shot.scale)
    } else if let Some(opened) = shot.view.opened() {
        opened_pixels(drawn, opened, today, shot.scale)
    } else if let Some(form) = shot.view.recurring() {
        series_pixels(drawn, form, today, shot.scale)
    } else if let Some(shown) = shot.view.what_if() {
        scenario_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.admin() {
        admin_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.wipe() {
        wipe_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.codes() {
        currency_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.briefed() {
        brief_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.listed() {
        rules_pixels(drawn, shown, today, shot.scale, shot.acts.pointer)
    } else if let Some(shown) = shot.view.register() {
        payments_pixels(drawn, shown, today, shot.scale, shot.acts.pointer)
    } else if let Some(shown) = shot.view.backed() {
        backup_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.imported() {
        import_pixels(drawn, shown, today, shot.scale)
    } else if let Some(shown) = shot.view.graphed() {
        graph_pixels(drawn, shown, today, shot.scale)
    } else {
        pixels(drawn, shot.panel, today, shot.scale, shot.acts.clone())
    }
    .map_err(|e| format!("the {} view could not be drawn: {e}", shot.view.name()));
    // The book is closed before its file is removed or left for the
    // window, so SQLite has folded its log into the one file.
    let tidied = match book {
        Some((path, book, kept)) => {
            book.borrow_mut().take();
            if kept { Ok(()) } else { remove(&path) }
        }
        None => Ok(()),
    };
    let rgba = rendered.map_err(Failed::Drawing)?;
    tidied.map_err(Failed::Drawing)?;
    let unwritten = |e: &dyn std::fmt::Display| {
        Failed::Drawing(format!("{} could not be written: {e}", shot.file.display()))
    };
    let png = headless::encode_png(width, height, &rgba).map_err(|e| unwritten(&e))?;
    target.put(&shot.file, &png).map_err(|e| unwritten(&e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::tests::{STARTED, Scratch};
    use crate::frame::tests::{Open, quads};
    use crate::theme::{RED, color};
    use crate::today::tests::day;
    use anti_webui::core::geometry::RectI;
    use minka_ipc::fake::names_in;
    use std::cell::Cell;
    use std::ffi::OsString;
    use std::os::unix::fs::symlink;

    /// A world whose cache directory is `scratch`/cache, started in
    /// `scratch`, with no book named and no default one: a picture asks
    /// for neither.
    fn world_in(scratch: &Scratch) -> World {
        let (cache, cwd) = (scratch.0.join("cache"), scratch.0.clone());
        World {
            var: Box::new(move |key| match key {
                "XDG_CACHE_HOME" => Some(cache.clone().into_os_string()),
                _ => None,
            }),
            cwd: Box::new(move || Ok(cwd.clone())),
            default_book: Box::new(|| panic!("a picture asked for the default book")),
        }
    }

    /// The place for a picture's books in `scratch`, made.
    fn place(scratch: &Scratch) -> PathBuf {
        let place = scratch.0.join("cache/minka-ledger");
        std::fs::create_dir_all(&place).unwrap();
        place
    }

    /// The day every picture here is as of, so two pictures of one view
    /// are the same whatever day the tests run on.
    fn as_of() -> NaiveDate {
        day(2026, 12, 5)
    }

    fn shot(view: View, file: PathBuf) -> Shot {
        Shot {
            view,
            file,
            scale: 1.0,
            panel: Panel::Overview,
            book: None,
            today: Some(as_of()),
            acts: Acts::default(),
        }
    }

    /// A ledger book made at `file` and closed: what the one file holds.
    fn a_book_at(file: &Path) -> Vec<u8> {
        drop(Book::open(file.to_str().unwrap()).unwrap());
        let bytes = std::fs::read(file).unwrap();
        assert!(bytes.starts_with(b"SQLite format 3\0"), "{file:?} is no book");
        bytes
    }

    /// `--shot <view> <file> --today <date>` as the command line runs it,
    /// in `world`: the exit status. As of the day `shot` gives, so what it
    /// draws can be compared with what `write` drew.
    fn status_of(world: &World, view: View, file: &Path) -> u8 {
        let today = crate::today::iso(as_of());
        let args = [
            "--shot",
            view.name(),
            file.to_str().unwrap(),
            "--today",
            today.as_str(),
        ]
        .map(OsString::from);
        crate::cli::run_as(&args, world, || panic!("claimed"), |_| panic!("opened"))
    }

    #[test]
    fn the_place_for_a_pictures_books_is_the_cache_directorys() {
        let with = |cache: Option<&str>, home: Option<&str>| {
            let (cache, home) = (cache.map(OsString::from), home.map(OsString::from));
            cache_dir(&World {
                var: Box::new(move |key| match key {
                    "XDG_CACHE_HOME" => cache.clone(),
                    "HOME" => home.clone(),
                    _ => None,
                }),
                cwd: Box::new(|| unreachable!()),
                default_book: Box::new(|| unreachable!()),
            })
        };
        assert_eq!(
            with(Some("/c"), Some("/h")),
            Ok(PathBuf::from("/c/minka-ledger"))
        );
        assert_eq!(
            with(None, Some("/h")),
            Ok(PathBuf::from("/h/.cache/minka-ledger"))
        );
        // A path that is not absolute is not a cache directory.
        assert_eq!(
            with(Some("cache"), Some("/h")),
            Ok(PathBuf::from("/h/.cache/minka-ledger"))
        );
        assert_eq!(with(Some(""), Some("/h")), Ok(PathBuf::from("/h/.cache/minka-ledger")));
        assert!(with(None, None).is_err());
        assert!(with(Some("cache"), Some("home")).is_err());
    }

    #[test]
    fn a_book_inside_the_place_that_is_not_there_yet_may_be_made() {
        let scratch = Scratch::new("book-in");
        let (world, place) = (world_in(&scratch), place(&scratch));
        let named = place.join("try.db");
        assert_eq!(
            book_in(&place, &named, &world).unwrap().as_str(),
            named.to_str().unwrap()
        );
        // In a directory inside it too, and by a path that is not absolute.
        std::fs::create_dir(place.join("deeper")).unwrap();
        assert_eq!(
            book_in(&place, Path::new("cache/minka-ledger/deeper/try.db"), &world)
                .unwrap()
                .as_str(),
            place.join("deeper/try.db").to_str().unwrap()
        );
        // `..` that stays inside is followed.
        assert_eq!(
            book_in(&place, &place.join("deeper/../try.db"), &world)
                .unwrap()
                .as_str(),
            named.to_str().unwrap()
        );
        // Nothing was made by asking.
        assert_eq!(names_in(&place), ["deeper"]);
    }

    #[test]
    fn a_book_outside_the_place_is_refused() {
        let scratch = Scratch::new("book-out");
        let (world, place) = (world_in(&scratch), place(&scratch));
        std::fs::create_dir(scratch.0.join("elsewhere")).unwrap();
        let outside = [
            scratch.0.join("elsewhere/try.db"),
            // Beside the place, and above it.
            scratch.0.join("cache/try.db"),
            scratch.0.join("try.db"),
            // A name that only starts as the place's does.
            scratch.0.join("cache/minka-ledger-other.db"),
        ];
        for named in outside {
            let why = book_in(&place, &named, &world).unwrap_err();
            assert!(why.contains("is not inside"), "{named:?}: {why}");
        }
        // The place itself is no file in it, nor is a directory's name.
        assert!(book_in(&place, &place, &world).is_err());
        let why = book_in(&place, &place.join("deeper/"), &world).unwrap_err();
        assert!(why.contains("names a directory"), "{why}");
        // A directory that is not there cannot hold a book.
        let why = book_in(&place, &place.join("missing/try.db"), &world).unwrap_err();
        assert!(why.contains("cannot be used"), "{why}");
        // Nor can a place that is not there.
        let gone = scratch.0.join("no-cache/minka-ledger");
        assert!(book_in(&gone, &gone.join("try.db"), &world).is_err());
    }

    #[test]
    fn dot_dot_out_of_the_place_is_refused() {
        let scratch = Scratch::new("book-dots");
        let (world, place) = (world_in(&scratch), place(&scratch));
        std::fs::create_dir(scratch.0.join("elsewhere")).unwrap();
        for named in [
            place.join("../try.db"),
            place.join("../../elsewhere/try.db"),
            PathBuf::from("cache/minka-ledger/../../elsewhere/try.db"),
        ] {
            let why = book_in(&place, &named, &world).unwrap_err();
            assert!(why.contains("is not inside"), "{named:?}: {why}");
        }
        assert_eq!(names_in(&scratch.0.join("elsewhere")), [""; 0]);
    }

    #[test]
    fn a_link_out_of_the_place_is_refused() {
        let scratch = Scratch::new("book-link");
        let (world, place) = (world_in(&scratch), place(&scratch));
        let elsewhere = scratch.0.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("real.db"), b"somebody's book").unwrap();
        // A directory in the place that is a link out of it.
        symlink(&elsewhere, place.join("out")).unwrap();
        let why = book_in(&place, &place.join("out/try.db"), &world).unwrap_err();
        assert!(why.contains("is not inside"), "{why}");
        // A file in the place that is a link to a book outside it, and one
        // that is a link to nothing: both are there already.
        symlink(elsewhere.join("real.db"), place.join("linked.db")).unwrap();
        symlink(elsewhere.join("not-there.db"), place.join("dangling.db")).unwrap();
        for name in ["linked.db", "dangling.db"] {
            let why = book_in(&place, &place.join(name), &world).unwrap_err();
            assert!(why.contains("is there already"), "{name}: {why}");
        }
        // And so is a book that is really there.
        std::fs::write(place.join("kept.db"), b"a book").unwrap();
        let why = book_in(&place, &place.join("kept.db"), &world).unwrap_err();
        assert!(why.contains("is there already"), "{why}");
        // Nothing was written through any of them.
        assert_eq!(names_in(&elsewhere), ["real.db"]);
        assert_eq!(
            std::fs::read(elsewhere.join("real.db")).unwrap(),
            b"somebody's book"
        );
        assert_eq!(std::fs::read(place.join("kept.db")).unwrap(), b"a book");
    }

    #[test]
    fn a_place_that_is_a_link_is_followed_and_what_is_beside_its_target_refused() {
        let scratch = Scratch::new("book-place-link");
        let world = world_in(&scratch);
        let real = scratch.0.join("real-place");
        std::fs::create_dir_all(&real).unwrap();
        std::fs::create_dir(scratch.0.join("cache")).unwrap();
        let place = scratch.0.join("cache/minka-ledger");
        symlink(&real, &place).unwrap();
        assert_eq!(
            book_in(&place, &place.join("try.db"), &world).unwrap().as_str(),
            real.join("try.db").to_str().unwrap()
        );
        assert!(book_in(&place, &scratch.0.join("try.db"), &world).is_err());
    }

    #[test]
    fn a_shot_with_a_book_that_may_not_be_used_is_a_usage_error_and_draws_nothing() {
        let scratch = Scratch::new("shot-refused");
        let (world, place) = (world_in(&scratch), place(&scratch));
        let png = scratch.0.join("out.png");
        std::fs::write(place.join("kept.db"), b"a book").unwrap();
        for named in [
            scratch.0.join("try.db"),
            place.join("../try.db"),
            place.join("kept.db"),
        ] {
            let asked = Shot {
                book: Some(named.clone()),
                ..shot(View::Empty, png.clone())
            };
            assert!(
                matches!(write(&asked, &world), Err(Failed::Usage(_))),
                "{named:?}"
            );
        }
        assert!(!png.exists());
        assert!(!scratch.0.join("try.db").exists());
        assert_eq!(names_in(&place), ["kept.db"]);
        assert_eq!(std::fs::read(place.join("kept.db")).unwrap(), b"a book");
        // And with status 2 from the command line, as of the same day.
        let today = crate::today::iso(as_of());
        let args: Vec<OsString> = [
            "--shot",
            "empty",
            png.to_str().unwrap(),
            "--book",
            scratch.0.join("try.db").to_str().unwrap(),
            "--today",
            today.as_str(),
        ]
        .map(OsString::from)
        .to_vec();
        let status = crate::cli::run_as(&args, &world, || panic!("claimed"), |_| panic!("opened"));
        assert_eq!(status, 2);
    }

    #[test]
    fn a_picture_of_a_book_makes_its_own_reads_it_here_and_removes_it() {
        let scratch = Scratch::new("shot-book");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        for view in [View::Empty, View::Seeded] {
            let png = scratch.0.join(format!("{}.png", view.name()));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()));
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            // The place was made, and nothing is left in it.
            assert_eq!(names_in(&place), [""; 0], "{view:?}");
        }
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn a_book_that_is_named_is_made_there_and_kept_and_not_made_twice() {
        let scratch = Scratch::new("shot-kept");
        let (world, place) = (world_in(&scratch), place(&scratch));
        let png = scratch.0.join("seeded.png");
        let asked = Shot {
            book: Some(place.join("try.db")),
            ..shot(View::Seeded, png.clone())
        };
        assert_eq!(write(&asked, &world), Ok(()));
        assert!(png.is_file());
        // Closed: SQLite has left the one file.
        assert_eq!(names_in(&place), ["try.db"]);
        // It is the sample: the core's own methods read it back.
        let mut book = Book::open(place.join("try.db").to_str().unwrap()).unwrap();
        let count = |book: &mut Book, method: &str, params: Value| {
            book.call(method, params).unwrap().as_array().unwrap().len()
        };
        assert_eq!(count(&mut book, "scenario.list", json!({})), 1);
        assert_eq!(count(&mut book, "currency.list", json!({})), 4);
        assert_eq!(
            count(&mut book, "series.list", json!({})),
            2,
            "the rent, and the what-if's"
        );
        assert_eq!(count(&mut book, "txn.list", json!({})), 14, "ten, and four openings");
        let balances = book
            .call("account.balances", json!({ "as_of": "2026-12-05" }))
            .unwrap();
        let of_kind = |kind: &str| -> Vec<Value> {
            balances
                .as_array()
                .unwrap()
                .iter()
                .filter(|account| account["kind"] == kind)
                .map(|account| {
                    json!([account["name"], account["currency"], account["balance_minor"]])
                })
                .collect()
        };
        // The three of one's own, with what was paid by 5/12/2026: the
        // payments of the 9th and the 20th are not in it.
        assert_eq!(
            of_kind("asset"),
            [
                json!(["Current", "GBP", 150_000 + 250_000 - 90_000 - 4_250 - 1_899]),
                json!(["Savings", "GBP", 50_000 + 3 * 25_000]),
                json!(["Travel card", "EUR", 20_000 - 380]),
            ]
        );
        assert_eq!(of_kind("liability"), [json!(["Card", "GBP", -12_000])]);
        // And the four they are paid from and into.
        assert_eq!(of_kind("income"), [json!(["Salary", "GBP", -250_000 - 3 * 25_000])]);
        assert_eq!(
            of_kind("expense"),
            [
                json!(["Cafés abroad", "EUR", 380]),
                json!(["Groceries", "GBP", 4_250 + 1_899]),
                json!(["Rent", "GBP", 90_000]),
            ]
        );
        drop(book);
        // The same command again: the book is there, so it is refused.
        std::fs::remove_file(&png).unwrap();
        assert!(matches!(write(&asked, &world), Err(Failed::Usage(_))));
        assert!(!png.exists());
    }

    #[test]
    fn a_picture_left_by_one_that_was_interrupted_is_not_drawn_over() {
        let scratch = Scratch::new("shot-left");
        let (world, place) = (world_in(&scratch), place(&scratch));
        std::fs::write(place.join("picture-empty.db"), b"left").unwrap();
        let png = scratch.0.join("empty.png");
        let Err(Failed::Drawing(why)) = write(&shot(View::Empty, png.clone()), &world) else {
            panic!("drawn over a file that was there");
        };
        assert!(why.contains("is there already"), "{why}");
        assert!(why.contains("remove it once none is"), "{why}");
        assert_eq!(std::fs::read(place.join("picture-empty.db")).unwrap(), b"left");
        assert!(!png.exists());
    }

    #[test]
    fn a_pictures_book_is_made_only_where_nothing_is() {
        let scratch = Scratch::new("book-claim");
        let place = place(&scratch);
        let elsewhere = scratch.0.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("real.db"), b"somebody's book").unwrap();
        let book = |name: &str| BookPath::of(&place.join(name), || unreachable!()).unwrap();
        // Nothing is there: the file is made, empty.
        assert!(claim(&book("new.db")).is_ok());
        assert_eq!(std::fs::read(place.join("new.db")).unwrap(), b"");
        // That file, another, a link to a book and a link to nothing: each
        // is there already, so none is taken.
        std::fs::write(place.join("taken.db"), b"a book").unwrap();
        symlink(elsewhere.join("real.db"), place.join("linked.db")).unwrap();
        symlink(elsewhere.join("not-there.db"), place.join("dangling.db")).unwrap();
        for name in ["new.db", "taken.db", "linked.db", "dangling.db"] {
            let refused = claim(&book(name)).unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::AlreadyExists, "{name}: {refused}");
        }
        // And each is left as it was: nothing was cut, and nothing was
        // made through a link.
        assert_eq!(std::fs::read(place.join("new.db")).unwrap(), b"");
        assert_eq!(std::fs::read(place.join("taken.db")).unwrap(), b"a book");
        assert_eq!(
            std::fs::read(elsewhere.join("real.db")).unwrap(),
            b"somebody's book"
        );
        assert_eq!(names_in(&elsewhere), ["real.db"]);
        for name in ["linked.db", "dangling.db"] {
            let link = place.join(name).symlink_metadata().unwrap();
            assert!(link.file_type().is_symlink(), "{name}");
        }
    }

    #[test]
    fn a_file_that_is_no_picture_is_never_replaced_by_one() {
        let scratch = Scratch::new("shot-not-png");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        // A ledger book under a picture's name and one under its own, a
        // text, a file that starts as a PNG does and stops short, and an
        // empty file.
        let kept: Vec<(PathBuf, Vec<u8>)> = [
            ("really-a-book.png", None),
            ("book.db", None),
            ("notes.png", Some(&b"not a picture"[..])),
            ("short.png", Some(&PNG_SIGNATURE[..7])),
            ("empty.png", Some(&b""[..])),
        ]
        .into_iter()
        .map(|(name, bytes)| {
            let file = scratch.0.join(name);
            let bytes = match bytes {
                Some(bytes) => {
                    std::fs::write(&file, bytes).unwrap();
                    bytes.to_vec()
                }
                None => a_book_at(&file),
            };
            (file, bytes)
        })
        .collect();
        for (_, view) in View::ALL {
            for (file, _) in &kept {
                let Err(Failed::Drawing(why)) = write(&shot(view, file.clone()), &world) else {
                    panic!("{view:?} was drawn over {file:?}");
                };
                assert!(
                    why.starts_with(&format!("{} is there and is not a PNG picture", file.display())),
                    "{why}"
                );
                assert!(why.ends_with("so it is not replaced"), "{why}");
            }
        }
        // With status 1 from the command line, where the name is a
        // picture's.
        assert_eq!(status_of(&world, View::Seeded, &kept[0].0), 1);
        assert_eq!(status_of(&world, View::Refusal, &kept[2].0), 1);
        // Every file is as it was, and nothing was made for a picture
        // that was not to be: no book, and no place for one.
        for (file, bytes) in &kept {
            assert_eq!(&std::fs::read(file).unwrap(), bytes, "{file:?}");
        }
        assert!(!place.exists(), "{:?}", names_in(&scratch.0));
        assert_eq!(STARTED.with(Cell::get), 0);
    }

    #[test]
    fn a_picture_is_not_written_through_a_link_to_what_is_no_picture() {
        let scratch = Scratch::new("shot-link");
        let world = world_in(&scratch);
        let book = scratch.0.join("book.db");
        let before = a_book_at(&book);
        // A link named as a picture is, to a book.
        let link = scratch.0.join("x.png");
        symlink(&book, &link).unwrap();
        let Err(Failed::Drawing(why)) = write(&shot(View::Refusal, link.clone()), &world) else {
            panic!("drawn over a book through a link");
        };
        assert!(why.contains("x.png is there and is not a PNG picture"), "{why}");
        assert_eq!(status_of(&world, View::Stopped, &link), 1);
        assert_eq!(std::fs::read(&book).unwrap(), before);
        assert_eq!(std::fs::read_link(&link).unwrap(), book);
        // A link to nothing: the file it names is not made.
        let dangling = scratch.0.join("y.png");
        symlink(scratch.0.join("not-there.db"), &dangling).unwrap();
        let Err(Failed::Drawing(why)) = write(&shot(View::Refusal, dangling.clone()), &world)
        else {
            panic!("written through a link to nothing");
        };
        assert!(why.contains("y.png is a link to a file that is not there"), "{why}");
        assert_eq!(status_of(&world, View::Refusal, &dangling), 1);
        assert!(!scratch.0.join("not-there.db").exists());
        assert!(dangling.symlink_metadata().unwrap().file_type().is_symlink());
        // A directory of a picture's name is no picture either.
        let directory = scratch.0.join("z.png");
        std::fs::create_dir(&directory).unwrap();
        assert!(matches!(
            write(&shot(View::Refusal, directory.clone()), &world),
            Err(Failed::Drawing(_))
        ));
        assert_eq!(names_in(&directory), [""; 0]);
        assert_eq!(names_in(&scratch.0), ["book.db", "x.png", "y.png", "z.png"]);
    }

    #[test]
    fn a_picture_is_made_where_nothing_is_and_replaces_a_picture() {
        let scratch = Scratch::new("shot-png");
        let world = world_in(&scratch);
        // Nothing is there: the file is made.
        let png = scratch.0.join("out.png");
        assert_eq!(write(&shot(View::Refusal, png.clone()), &world), Ok(()));
        let refusal = std::fs::read(&png).unwrap();
        assert!(refusal.starts_with(&PNG_SIGNATURE));
        // A PNG is there: it is replaced.
        assert_eq!(write(&shot(View::Stopped, png.clone()), &world), Ok(()));
        let stopped = std::fs::read(&png).unwrap();
        assert!(stopped.starts_with(&PNG_SIGNATURE));
        assert_ne!(stopped, refusal);
        // Whole: nothing of a longer picture is left after the new one.
        let mut longer = PNG_SIGNATURE.to_vec();
        longer.resize(2 * stopped.len(), 0xAB);
        std::fs::write(&png, &longer).unwrap();
        assert_eq!(write(&shot(View::Stopped, png.clone()), &world), Ok(()));
        assert_eq!(std::fs::read(&png).unwrap(), stopped);
        // Through a link to a picture, that picture is replaced and the
        // link stays.
        let link = scratch.0.join("link.png");
        symlink(&png, &link).unwrap();
        assert_eq!(write(&shot(View::Refusal, link.clone()), &world), Ok(()));
        assert_eq!(std::fs::read(&png).unwrap(), refusal);
        assert_eq!(std::fs::read_link(&link).unwrap(), png);
        // And from the command line, with status 0.
        assert_eq!(status_of(&world, View::Stopped, &png), 0);
        assert_eq!(std::fs::read(&png).unwrap(), stopped);
    }

    #[test]
    fn a_picture_that_fails_ends_with_status_1() {
        let scratch = Scratch::new("shot-status");
        let (world, place) = (world_in(&scratch), place(&scratch));
        // What a picture that was interrupted left stops the next one of
        // its view.
        std::fs::write(place.join("picture-empty.db"), b"left").unwrap();
        let png = scratch.0.join("empty.png");
        assert_eq!(status_of(&world, View::Empty, &png), 1);
        assert!(!png.exists());
        assert_eq!(std::fs::read(place.join("picture-empty.db")).unwrap(), b"left");
        // The same for a view that it does not stop: status 0.
        assert_eq!(status_of(&world, View::Seeded, &png), 0);
        assert!(png.is_file());
    }

    #[test]
    fn the_views_that_draw_no_book_need_no_place_for_one() {
        let scratch = Scratch::new("shot-bookless");
        let world = World {
            var: Box::new(|_| None),
            cwd: Box::new(|| unreachable!()),
            default_book: Box::new(|| unreachable!()),
        };
        for view in [View::Refusal, View::Stopped] {
            let png = scratch.0.join(format!("{}.png", view.name()));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()));
            assert!(png.is_file());
        }
        // A view of a book does need one.
        let png = scratch.0.join("empty.png");
        assert!(matches!(
            write(&shot(View::Empty, png), &world),
            Err(Failed::Drawing(_))
        ));
        assert_eq!(STARTED.with(Cell::get), 0);
        assert!(!Path::new("/nowhere").exists());
    }

    /// The view of a picture on a `Ui` with no GPU, to read what it shows.
    fn shown(drawn: impl FnOnce() -> Drawn + 'static, panel: Panel) -> Open {
        shown_at(1.0, drawn, panel)
    }

    /// The same at `scale`.
    fn shown_at(scale: f64, drawn: impl FnOnce() -> Drawn + 'static, panel: Panel) -> Open {
        Open::built(scale, frame::WIDTH, frame::HEIGHT, move || {
            let state = state_for(drawn(), panel, day(2026, 12, 5));
            (state, frame::root(state))
        })
    }

    #[test]
    fn the_stopped_view_is_the_header_after_the_cores_exit() {
        let mut o = shown(|| Drawn::Stopped, Panel::Overview);
        assert!(o.says("core down"));
        assert!(o.says(&format!("ledger core exited; its last note: {CANNOT_OPEN}")));
        assert!(o.says("/nowhere"));
        assert!(o.says("/book.db"));
        // Nothing was read, for nothing answered: the overview is its three
        // parts with nothing in them, and says of no reply that it did not
        // read.
        assert_eq!(o.state.loaded.get_untracked(), Default::default());
        for heading in ["ACCOUNTS", "BALANCE", "UPCOMING"] {
            assert!(o.says(heading), "{heading}");
        }
        assert!(!said_unread(&mut o), "{:?}", o.texts());
        assert_eq!(STARTED.with(Cell::get), 0);
        assert!(!Path::new("/nowhere").exists());
    }

    #[test]
    fn the_seeded_view_shows_what_the_sample_book_answers() {
        let scratch = Scratch::new("shown-seeded");
        let file = place(&scratch).join("try.db");
        let path = BookPath::of(&file, || unreachable!()).unwrap();
        let mut book = Book::open(path.as_str()).unwrap();
        seed(&mut book).unwrap();
        let book = Rc::new(RefCell::new(Some(book)));
        let (given, named) = (book.clone(), path.clone());
        let mut o = shown(move || Drawn::Book(named, given), Panel::Overview);
        assert!(o.says("core up"));
        assert!(o.says("/try.db"));
        assert!(o.says("5/12/2025  to  5/12/2027"));
        assert!(!said_unread(&mut o), "{:?}", o.texts());
        // ACCOUNTS: every open account the book itself answers, with its
        // balance as of the day, in pounds and euros, both 2 digits.
        let mut book = book.borrow_mut().take().expect("the book");
        let balances = book
            .call("account.balances", json!({ "as_of": "2026-12-05" }))
            .unwrap();
        let open = balances.as_array().unwrap();
        // The eight that were made, and the two the book keeps for the
        // opening balances, one to a currency.
        assert_eq!(open.len(), 10);
        for account in open {
            let name = account["name"].as_str().unwrap();
            let figure = minka_ledger::money::format_minor(account["balance_minor"].as_i64().unwrap(), 2);
            assert!(o.says(name), "{name}: {:?}", o.texts());
            assert!(o.says(&figure), "{name} {figure}: {:?}", o.texts());
        }
        // BALANCE: the totals, a line to a kind and a currency, and the
        // scenario's chip.
        for line in ["all assets · EUR", "all assets · GBP", "total liabilities · GBP", "A cheaper flat"] {
            assert!(o.says(line), "{line}: {:?}", o.texts());
        }
        // UPCOMING: the shop of the 9th, in the book already, first.
        for line in ["9/12/2026", "Weekly shop   Current → Groceries", "recorded", "-45.00"] {
            assert!(o.says(line), "{line}: {:?}", o.texts());
        }
    }

    #[test]
    fn the_scenario_views_make_and_choose_what_they_say() {
        let scratch = Scratch::new("shown-scenarios");
        let place = place(&scratch);
        for (i, shown) in [
            Scenarios::List,
            Scenarios::Chosen,
            Scenarios::Armed,
            Scenarios::ChangeArmed,
            Scenarios::Hover,
            Scenarios::Cancel,
            Scenarios::Empty,
            Scenarios::Refused,
        ]
        .into_iter()
        .enumerate()
        {
            let file = place.join(format!("scenarios-{i}.db"));
            let path = BookPath::of(&file, || unreachable!()).unwrap();
            let mut book = Book::open(path.as_str()).unwrap();
            seed(&mut book).unwrap();
            let book = Rc::new(RefCell::new(Some(book)));
            let mut o = Open::built(1.0, frame::WIDTH, frame::HEIGHT, move || {
                let state = state_for(Drawn::Book(path, book), Panel::Scenarios, day(2026, 12, 5));
                fill_scenarios(state, shown).unwrap();
                (state, frame::root(state))
            });
            let w = o.state.what_if;
            // The four scenarios, the cheaper flat on, with its two changes,
            // the cheaper rent by its own description, and the rent that
            // "Live with family" cancels.
            for line in [
                "A cheaper flat",
                "2 changes",
                "Cheaper rent, in place of Rent",
                "-700.00",
                "cancels Rent",
                "Bus pass",
                "-45.00",
                "Live with family",
                "1 change",
                "Holiday",
                "no changes yet — it will do nothing",
            ] {
                assert!(o.says(line), "{shown:?}: {line}");
            }
            assert_eq!(o.state.scenarios_on.get_untracked().len(), 1, "{shown:?}");
            let flat = w.chosen.get_untracked();
            match shown {
                Scenarios::List | Scenarios::Refused => assert_eq!(flat, None),
                _ => assert!(o.says("Add a payment"), "{shown:?}"),
            }
            match shown {
                Scenarios::Armed => assert!(o.says("delete?")),
                Scenarios::ChangeArmed => assert!(o.says("take out?")),
                // The chain by its first leg, and not the rent, which the
                // cheaper flat replaces already.
                Scenarios::Cancel => {
                    for line in ["which recurring payment goes away entirely?", "Card top-up"] {
                        assert!(o.says(line), "{line}");
                    }
                    assert!(!o.says("Rent"));
                }
                Scenarios::Refused => assert!(o.says("Create")),
                _ => {}
            }
        }
    }

    /// Whether the window says of a reply that it did not read.
    fn said_unread(o: &mut Open) -> bool {
        o.texts()
            .iter()
            .any(|(text, _)| text.starts_with("could not read"))
    }

    #[test]
    fn the_empty_view_is_a_new_book_with_nothing_in_it_but_its_currencies() {
        let scratch = Scratch::new("shown-empty");
        let file = place(&scratch).join("try.db");
        let path = BookPath::of(&file, || unreachable!()).unwrap();
        let book = Rc::new(RefCell::new(Some(Book::open(path.as_str()).unwrap())));
        let (given, named) = (book.clone(), path.clone());
        let mut o = shown(move || Drawn::Book(named, given), Panel::Graph);
        // The panel that was asked for shows.
        assert!(o.says("GRAPH"));
        assert!(!o.says("ACCOUNTS"));
        let mut o = {
            let (given, named) = (book.clone(), path.clone());
            shown(move || Drawn::Book(named, given), Panel::Overview)
        };
        // Every reply read, and nothing in any: no account, so no line and
        // no legend, nothing coming and no scenario.
        assert!(!said_unread(&mut o), "{:?}", o.texts());
        let loaded = o.state.loaded.get_untracked();
        assert_eq!(loaded.balances, Some(json!([])));
        assert_eq!(loaded.scenarios, Some(json!([])));
        let texts: Vec<String> = o.texts().into_iter().map(|(text, _)| text).collect();
        assert!(
            !texts
                .iter()
                .any(|text| text.starts_with("all assets") || text.starts_with("total liabilities")),
            "{texts:?}"
        );
        assert!(o.says("5/12/2025  to  5/12/2027"));
        book.borrow_mut().take();
    }

    #[test]
    fn the_account_manager_and_emptying_views_draw_and_leave_no_book_and_no_copy() {
        let scratch = Scratch::new("shot-admin");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        for (name, view) in View::ALL {
            if view.admin().is_none() && view.wipe().is_none() {
                continue;
            }
            let png = scratch.0.join(format!("{name}.png"));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()), "{name}");
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            // The book was the picture's, and went; no copy was made of it,
            // for the picture of an emptied book is set by hand.
            assert_eq!(names_in(&place), [""; 0], "{name}");
        }
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn the_payments_views_draw_and_leave_no_book() {
        let scratch = Scratch::new("shot-payments");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        let mut drawn = 0;
        for (name, view) in View::ALL {
            if view.register().is_none() {
                continue;
            }
            assert!(view.has_a_book() && view.is_seeded(), "{name}");
            let png = scratch.0.join(format!("{name}.png"));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()), "{name}");
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            assert_eq!(names_in(&place), [""; 0], "{name}");
            drawn += 1;
        }
        assert_eq!(drawn, 21);
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn the_currencies_brief_rules_and_backup_views_draw_and_leave_no_book() {
        let scratch = Scratch::new("shot-codes");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        for (name, view) in View::ALL {
            if view.codes().is_none()
                && view.briefed().is_none()
                && view.listed().is_none()
                && view.backed().is_none()
            {
                continue;
            }
            let png = scratch.0.join(format!("{name}.png"));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()), "{name}");
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            assert_eq!(names_in(&place), [""; 0], "{name}");
        }
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn the_import_views_draw_and_leave_no_book_and_no_statement() {
        let scratch = Scratch::new("shot-import");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        let mut drawn = 0;
        for (name, view) in View::ALL {
            if view.imported().is_none() {
                continue;
            }
            assert!(view.has_a_book() && view.is_seeded(), "{name}");
            let png = scratch.0.join(format!("{name}.png"));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()), "{name}");
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            // The book, and the statements written beside it, are gone.
            assert_eq!(names_in(&place), [""; 0], "{name}");
            drawn += 1;
        }
        assert_eq!(drawn, 11);
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn the_graph_views_draw_and_leave_no_book() {
        let scratch = Scratch::new("shot-graph");
        let (world, place) = (world_in(&scratch), scratch.0.join("cache/minka-ledger"));
        let mut drawn = 0;
        for (name, view) in View::ALL {
            if view.graphed().is_none() {
                continue;
            }
            assert!(view.has_a_book() && view.is_seeded(), "{name}");
            let png = scratch.0.join(format!("{name}.png"));
            assert_eq!(write(&shot(view, png.clone()), &world), Ok(()), "{name}");
            assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
            assert_eq!(names_in(&place), [""; 0], "{name}");
            drawn += 1;
        }
        assert_eq!(drawn, 10);
        assert_eq!(STARTED.with(Cell::get), 0, "no core process");
    }

    #[test]
    fn a_pictures_core_reads_a_statement_from_where_the_picture_wrote_it() {
        let dir = Path::new("/cache/minka-ledger/picture.db.statements");
        assert_eq!(
            read_from(
                dir,
                json!({ "path": "/home/someone/Downloads/monzo-2026-11.csv" })
            ),
            json!({ "path": "/cache/minka-ledger/picture.db.statements/monzo-2026-11.csv" })
        );
        // Anything else is as it was asked.
        for params in [
            json!({ "path": "/home/someone/Documents/x.csv" }),
            json!({ "path": "/home/someone/Downloads" }),
            json!({ "batch_id": 2 }),
        ] {
            assert_eq!(read_from(dir, params.clone()), params);
        }
    }

    #[test]
    fn the_views_are_named_as_shot_takes_them() {
        for (name, view) in View::ALL {
            assert_eq!(View::named(name), Some(view));
            assert_eq!(view.name(), name);
        }
        assert_eq!(View::named("full"), None);
        assert_eq!(
            View::names(),
            "refusal, empty, seeded, stopped, kit, kit-accounts, kit-tab, kit-descriptions, \
             kit-calendar, payment-filled, payment-chain, payment-fx, payment-differ, \
             payment-twice, payment-currency, payment-stop-date, payment-negative, \
             payment-recording, payment-refused, payment-picker, account-form, account-asset, \
             account-liability, account-refused, account-creating, occurrence-plain, \
             occurrence-chain, occurrence-what-if, occurrence-refused, occurrence-plain-refused, \
             series-new, series-31st, series-weekly, series-chain, series-ends-on, \
             series-ends-after, series-weekend, series-hypothetical, series-refused, \
             series-creating, scenario-list, scenario-chosen, scenario-armed, \
             scenario-change-armed, scenario-hover, scenario-cancel, scenario-new, \
             scenario-empty, scenario-hypothetical, scenario-refused, accounts, \
             accounts-rename, accounts-owed, accounts-overdrawn, accounts-delete, \
             accounts-refused, emptying-typed, emptying-done, currencies-known, \
             currencies-unknown, currencies-existing, currencies-added, currencies-refused, \
             brief-usual, brief-reading, brief-choosing, brief-written, rules, rules-ended, rules-search, rules-search-rent, \
             rules-ending, rules-refused, rules-cards, editor-plain, editor-whole, editor-from, \
             editor-armed, editor-chain, editor-custom, editor-undo, editor-refused, \
             editor-upcoming, payments, payments-search, payments-account, payments-end, \
             payments-ticked, payments-linked, payments-kept, payments-refused, \
             payments-editor, payments-thread, payments-edit-typed, payments-edit-fx, \
             payments-edit-emptied, payments-edit-legs, payments-edit-armed, \
             payments-edit-refused, payments-edit-redated, \
             payments-thread-chain, payments-thread-armed, payments-thread-alone, \
             payments-checked, backup-done, backup-there, backup-choosing, backup-copies, \
             backup-csv, backup-no-chooser, import-choosing, import-unmatched, \
             import-matched, import-which, import-which-picked, import-staged, import-pending, \
             import-committed, import-armed, import-refused, import-one-file, graph, graph-node, \
             graph-armed, graph-arrow, graph-menu, graph-split, graph-over-link, \
             graph-over-refused, graph-backwards, graph-zoomed"
        );
        // The views of what `keep` keeps, in their order.
        let views = |keep: fn(&View) -> bool| -> Vec<View> {
            View::ALL
                .map(|(_, view)| view)
                .into_iter()
                .filter(keep)
                .collect()
        };
        // The currencies' and the brief's are of the seeded book, and of
        // nothing else.
        let codes = views(|view| view.codes().is_some());
        let briefed = views(|view| view.briefed().is_some());
        assert_eq!((codes.len(), briefed.len()), (5, 4));
        assert!(codes.iter().chain(&briefed).all(|view| {
            view.has_a_book()
                && view.is_seeded()
                && !view.is_kit()
                && view.form().is_none()
                && view.opened().is_none()
                && view.recurring().is_none()
                && view.what_if().is_none()
                && view.admin().is_none()
                && view.wipe().is_none()
        }));
        assert!(codes.iter().all(|view| view.briefed().is_none()));
        // The rules' and their editor's are of the seeded book, and of
        // nothing else.
        let listed = views(|view| view.listed().is_some());
        assert_eq!(listed.len(), 16);
        assert!(listed.iter().all(|view| {
            view.has_a_book()
                && view.is_seeded()
                && !view.is_kit()
                && view.form().is_none()
                && view.opened().is_none()
                && view.recurring().is_none()
                && view.what_if().is_none()
                && view.admin().is_none()
                && view.wipe().is_none()
                && view.codes().is_none()
                && view.briefed().is_none()
        }));
        // The account manager's and emptying the book's are of the seeded
        // book, and of nothing else.
        let admin = views(|view| view.admin().is_some());
        let wipe = views(|view| view.wipe().is_some());
        assert_eq!((admin.len(), wipe.len()), (6, 2));
        assert!(admin.iter().chain(&wipe).all(|view| {
            view.has_a_book()
                && view.is_seeded()
                && !view.is_kit()
                && view.form().is_none()
                && view.opened().is_none()
                && view.recurring().is_none()
                && view.what_if().is_none()
        }));
        assert!(admin.iter().all(|view| view.wipe().is_none()));
        // The scenarios' are of the seeded book, and of nothing else.
        let what_if = views(|view| view.what_if().is_some());
        assert_eq!(what_if.len(), 10);
        assert!(what_if.iter().all(|view| {
            view.has_a_book()
                && view.is_seeded()
                && !view.is_kit()
                && view.form().is_none()
                && view.opened().is_none()
                && view.recurring().is_none()
        }));
        // The form for a new recurring payment's are of the seeded book,
        // and of nothing else.
        let recurring = views(|view| view.recurring().is_some());
        assert_eq!(recurring.len(), 10);
        assert!(recurring.iter().all(|view| {
            view.has_a_book()
                && view.is_seeded()
                && !view.is_kit()
                && view.form().is_none()
                && view.opened().is_none()
        }));
        // Those with a form or the occurrence editor open on the overview
        // are of the seeded book too, and are neither the kit's nor the
        // payment form's.
        let opened = views(|view| view.opened().is_some());
        assert_eq!(opened.len(), 10);
        assert!(opened.iter().all(|view| {
            view.has_a_book() && view.is_seeded() && !view.is_kit() && view.form().is_none()
        }));
        // The payment form's views are of the seeded book, and of nothing
        // else.
        let forms = views(|view| view.form().is_some());
        assert_eq!(forms.len(), 11);
        assert!(
            forms
                .iter()
                .all(|view| view.has_a_book() && view.is_seeded() && !view.is_kit())
        );
        let kits = views(|view| view.is_kit());
        assert_eq!(kits.len(), 5);
        assert!(
            kits.iter()
                .all(|view| view.has_a_book() && view.is_seeded())
        );
        assert_eq!(size(1.0), (900, 620, 1.0));
        assert_eq!(size(1.25), (1125, 775, 1.25));
    }

    /// Where a settled frame of the stopped view has md3e's bar under the
    /// chosen tab, in physical pixels: its one box of `red`.
    fn settled_bar(scale: f64, panel: Panel) -> RectI {
        let red = color(RED).snapped();
        let bars: Vec<RectI> = quads(&shown_at(scale, || Drawn::Stopped, panel).settled())
            .into_iter()
            .filter(|q| q.background == red && !q.rect.is_empty())
            .map(|q| q.rect)
            .collect();
        assert_eq!(bars.len(), 1, "{panel:?} at {scale}: {bars:?}");
        bars[0]
    }

    /// In a picture, the bar under the chosen tab is where a settled frame
    /// of the same view has it and as wide, at scales 1 and 1.25, with the
    /// overview's tab chosen and with the graph's: as wide as its label,
    /// not the 24 logical pixels md3e places it at first. And `write`
    /// writes these pixels.
    ///
    /// It renders on the GPU, so it is left out of `cargo test` and run
    /// alone, in Mesa's software renderer, as MinkaShot's pixel tests are.
    /// There every device of the one headless adapter draws in that
    /// adapter's GL context (wgpu-hal's gles backend), and a picture drawn
    /// while other tests draw can come out wrong:
    ///
    /// ```sh
    /// env -u WAYLAND_DISPLAY WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 \
    ///     __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json \
    ///     cargo test -p minkaledger -- --ignored shot::tests::render
    /// ```
    #[test]
    #[ignore = "renders on the GPU: run alone, as the comment says"]
    fn render_the_bar_under_the_chosen_tab_is_where_a_settled_frame_has_it() {
        for scale in [1.0, 1.25] {
            for panel in [Panel::Overview, Panel::Graph] {
                let place = format!("{panel:?} at {scale}");
                let bar = settled_bar(scale, panel);
                assert!(
                    f64::from(bar.width) > 24.0 * scale + 2.0,
                    "{place}: {bar:?}"
                );
                let (width, _, _) = size(scale);
                let rgba = pixels(Drawn::Stopped, panel, as_of(), scale, Acts::default()).unwrap();
                // The bar's lowest row, under its rounded top: where it is
                // `red`, and nothing else on that row is.
                let y = (bar.y + bar.height - 1) as u32;
                let red: Vec<i32> = (0..width)
                    .filter(|&x| {
                        let at = ((y * width + x) * 4) as usize;
                        rgba[at..at + 4] == [255, 0, 0, 255]
                    })
                    .map(|x| x as i32)
                    .collect();
                println!(
                    "{place}: the frame's bar is {bar:?}; the picture's row {y} is red at {:?} to \
                     {:?}, {} pixels",
                    red.first(),
                    red.last(),
                    red.len()
                );
                assert_eq!(red.first(), Some(&bar.x), "{place}");
                assert_eq!(red.last(), Some(&(bar.x + bar.width - 1)), "{place}");
                assert_eq!(red.len() as i32, bar.width, "{place}: one run");
            }
        }
        // `write` writes these pixels.
        let scratch = Scratch::new("shot-at-rest");
        let png = scratch.0.join("stopped.png");
        assert_eq!(
            write(&shot(View::Stopped, png.clone()), &world_in(&scratch)),
            Ok(())
        );
        let (width, height, _) = size(1.0);
        let drawn = pixels(Drawn::Stopped, Panel::Overview, as_of(), 1.0, Acts::default()).unwrap();
        let encoded = headless::encode_png(width, height, &drawn).unwrap();
        assert!(
            std::fs::read(&png).unwrap() == encoded,
            "not the picture at rest"
        );
    }
}
