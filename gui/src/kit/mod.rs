//! The inputs the window's forms are made of (slices 7 to 12 of the port
//! build those forms), each the QML's, on md3e's components in Proustite's
//! colours and the compact sizes:
//!
//! - [`money`]: an amount, read by the core's rule at its currency's scale,
//!   and what each form makes of it, across two currencies too;
//! - [`date`]: a date, shown and typed as 7/12/2026, taken as 2026-12-07
//!   too, with a calendar, and how wide a list's column of dates is;
//! - [`pickers`]: the account picker and the description picker;
//! - [`stops`]: a chain's stops, for the payment form and for a recurring
//!   payment's;
//! - [`route`]: what both forms check of the accounts a payment visits;
//! - [`schedule`]: a recurring payment's rule, as the form for a new one
//!   and the rules' editor choose it;
//! - [`chips`]: a choice of one of a few values;
//! - [`rows`]: fields side by side, a panel's search, and what in a list's
//!   row takes its own clicks;
//! - [`arm`]: the button pressed twice, which arms and then acts, tonal,
//!   filled where it is the button a form is for, or in the error colours
//!   for what cannot be taken back;
//! - [`buttons`]: the forms' small buttons, the one a panel is for, filled
//!   while it is, the close icon a toggle gives its place to, and a dense
//!   list's icons and ticks;
//! - [`tip`]: a box drawn by the pointer, the chart's readout, and the card
//!   the rules and the payments hang by a row, placed by one rule;
//! - [`messages`]: a form's writes, one at a time, a panel's status line,
//!   what each says when the core stops mid-write, and the window's
//!   snackbars (`AppState::confirm`);
//! - [`focus`]: where the keys are, and giving them to an input;
//! - [`choose`]: the desktop's file chooser, one at a time, the buttons
//!   that open it, and the session's places, from which a path is shown;
//! - [`register`]: a dense register's list, its box, and its rows' date
//!   and amount, the payments register's and the import tab's;
//! - [`redate`]: what a panel says when the core refuses a payment's new
//!   date for turning one of its links round.
//!
//! Nothing here decides what is written to the book: `messages` sends a
//! form's write as the form made it. The kit's own call to the core is the
//! description picker's question, `txn.descriptions`, which only reads.
//!
//! [`gallery`] lays the inputs out on one page, for `--shot kit` and the
//! tests: the window itself does not show it.

// Parts of these are for forms not built yet: until those are, such a part
// is used by the kit's tests and nothing else.
#[allow(dead_code)]
pub mod arm;
pub mod buttons;
pub mod chips;
pub mod choose;
pub mod date;
pub mod focus;
pub mod gallery;
#[allow(dead_code)]
pub mod messages;
#[allow(dead_code)]
pub mod money;
pub mod pickers;
pub mod redate;
pub mod register;
pub mod route;
pub mod rows;
pub mod schedule;
pub mod stops;
#[cfg(test)]
mod tests;
pub mod tip;
