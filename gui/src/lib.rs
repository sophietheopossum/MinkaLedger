//! MinkaLedger's window, on AntiWebUI: a view over the ledger core.
//!
//! This crate is the port of the Quickshell app beside it (`../ui`:
//! `shell.qml`, `modules/`, `services/`), which is "the QML" in these
//! comments. A file and line they cite (`shell.qml:98`,
//! `modules/EntryForm.qml:335`, `services/Ledger.qml:94`) is of that tree;
//! `CoreProcess.qml` and `NdjsonRpc.qml` are MinkaLink's. The port is to
//! look and behave as the QML does, so a size or a word here that is the
//! QML's has the line it comes from.
//!
//! What is here so far is the window's skeleton, its overview, its first
//! four forms, the scenarios, the account manager, the panel that empties
//! the book, the currencies, the brief, the rules, the payments
//! register, the backups and the import tab. It opens over the
//! book that was named and no other (`rail.rs`), starts the core on it and
//! talks to it over its stdio (`core.rs`), and shows which book is open and
//! whether the core runs in its header (`frame.rs`). Under the header are
//! the navigation and the panels (`state.rs`). The overview (`overview/`)
//! shows the accounts, the balance chart of those chosen and what is
//! coming, from what the core answered to the window's first requests,
//! worked out in `model/`. Four forms write: the new account form in
//! ACCOUNTS and the occurrence editor, which a row of what is coming
//! opens, both on the overview, the payment form (`entry/`), and the form
//! for a new recurring payment (`series/`), which "+ new" on the recurring
//! tab opens. The "what if" tab is the scenarios (`scenarios/`), which
//! are switched on and off, made, deleted and changed there. "edit" in
//! ACCOUNTS opens the account manager (`manager/`), where accounts are
//! renamed, given an opening balance, hidden, shown again and deleted,
//! and from whose foot the book is emptied (`emptying/`). The new account
//! form's "+ currency…" opens the book's currencies (`currencies/`),
//! where one is added by its code and one nothing uses is removed. The
//! "brief" tab is what the book says and what it cannot say, worked out
//! by the core, to read and to copy for a language model (`brief/`).
//! The "recurring" tab is every recurring payment as one rule, to search,
//! to end and to open in its editor, which changes a rule for good or from
//! a date, says what the change will do as the core checks it, and undoes
//! the latest change (`rules/`, `rules/editor/`). The "payments" tab is
//! every payment, newest first, a page at a time, to search, to filter to
//! an account, to tick and link, and to open beside the list in the editor,
//! which corrects a payment's date, words, accounts and amounts or deletes
//! it (`payments/editor/`), or along its thread, which says where the money
//! of the payments linked ended up and takes a link away
//! (`payments/thread/`).
//! The "back up" tab writes a copy of the book that can be restored, and
//! the two readable copies that cannot (`backup/`). The "import" tab reads
//! a bank's CSV statement into a batch to review, row by row, before it is
//! committed to the book, and reverts one committed (`import/`). A file to
//! write to or to read is chosen in the desktop's own file chooser
//! (`kit::choose`), or a statement dropped on the import tab, and the core
//! writes it or reads it: the window reads and writes no file of hers.
//! The "graph" tab draws the payments of the last year as a graph of
//! visits to accounts, pulled into shape by a spring simulation, where a
//! visit dropped on another links the two payments that make them one
//! stop, and a link holding a visit together is taken away (`graph/`).
//! Everything shown is as of today, and moves when the date does
//! (`today.rs`), and every date shows as 7/12/2026 (`model::dates`). The
//! colours are Proustite's and the controls md3e's compact ones
//! (`theme.rs`).
//!
//! The inputs the forms are made of are in `kit/`: the money field, the
//! date field, the account and description pickers, the button pressed
//! twice, and what a panel says, on its status line or, for a short
//! confirmation, in a snackbar at the window's foot; `--shot kit` draws
//! them on a page of their own. The payment form, on "+ payment"
//! (`entry/`), records a payment, a chain of them or a conversion between
//! two currencies. The form for a new recurring payment (`series/`) makes
//! one, or a chain of them, from a preset rule or a typed one, in the book
//! or in a scenario.
//!
//! The core is a process of its own, the same binary under the name
//! `minka-ledger`, always started with `--db` and the book's absolute
//! path. When it exits nothing starts it again: the header says so, with
//! the last line the core wrote to its stderr, and every call fails from
//! then on.
//!
//! With no book named (`--db`, `$MINKA_LEDGER_DB` or `--default-book`) the
//! window opens none: it says so and what to pass, and starts no core.
//!
//! The command line (`cli.rs`): with no arguments the window opens, and
//! closing it ends the process. `--shot <view> <file.png>` draws the
//! window into a picture instead (`shot.rs`), with no window, no
//! compositor and no core process, over a book of its own that it reads in
//! this process. An argument it does not know is an error, so a mistyped
//! flag never opens the window.
//!
//! One window is open in a session at a time (`instance.rs`): the window
//! claims `$XDG_RUNTIME_DIR/minkaledger.lock`, a launch that finds it held
//! ends at once, and the window that holds it raises itself by asking the
//! compositor (`minka_ipc::raise`). A picture never claims.

mod backup;
mod brief;
mod cli;
mod core;
mod currencies;
mod emptying;
mod entry;
mod frame;
mod graph;
mod import;
mod instance;
mod kit;
mod manager;
mod model;
mod overview;
mod payments;
mod rail;
mod rules;
mod scenarios;
mod series;
mod shot;
mod state;
mod theme;
mod today;

use std::process::ExitCode;

/// What MinkaDE's one binary runs as `minkaledger`.
pub fn main() -> ExitCode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    ExitCode::from(cli::run(&args))
}
