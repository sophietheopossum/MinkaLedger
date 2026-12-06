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
//! What is here so far is the window's skeleton. It opens over the book
//! that was named and no other (`rail.rs`), starts the core on it and
//! talks to it over its stdio (`core.rs`), and shows which book is open and
//! whether the core runs in its header (`frame.rs`). Under the header are
//! the navigation and the panels (`state.rs`), each of which is only its
//! title yet; the overview stands in with what the core answered to the
//! window's first requests. What the overview is to show is worked out
//! from those answers in `model/`: UPCOMING's rows, the balance chart's
//! lines and how it draws them, and the sidebar's figures. Everything
//! shown is as of today, and moves when the date does (`today.rs`). The
//! colours are Proustite's and the controls md3e's compact ones
//! (`theme.rs`).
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

mod cli;
mod core;
mod frame;
mod instance;
// Only the tests read the model yet: the overview that shows it is still to
// come. In the tests every part of it is read, and one that is not is said.
#[cfg_attr(not(test), allow(dead_code))]
mod model;
mod rail;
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
