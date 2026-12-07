//! The inputs the window's forms are made of (slices 7 to 12 of the port
//! build those forms), each the QML's, on md3e's components in Proustite's
//! colours and the compact sizes:
//!
//! - [`money`]: an amount, read by the core's rule at its currency's scale,
//!   and what each form makes of it;
//! - [`date`]: a date, shown and typed as 7/12/2026, taken as 2026-12-07
//!   too, with a calendar;
//! - [`pickers`]: the account picker and the description picker;
//! - [`arm`]: the button pressed twice, which arms and then acts;
//! - [`buttons`]: the forms' small buttons;
//! - [`messages`]: a form's writes, one at a time, a panel's status line,
//!   what each says when the core stops mid-write, and the window's
//!   snackbars (`AppState::confirm`);
//! - [`focus`]: where the keys are, and giving them to an input.
//!
//! Nothing here decides what is written to the book: `messages` sends a
//! form's write as the form made it. The kit's own call to the core is the
//! description picker's question, `txn.descriptions`, which only reads.
//!
//! [`gallery`] lays them all out on one page, for `--shot kit` and the
//! tests: the window itself does not show it.

// The forms that use the kit come with their panels: until they do, what
// only they will use is used by the kit's tests and nothing else.
#[allow(dead_code)]
pub mod arm;
#[allow(dead_code)]
pub mod buttons;
#[allow(dead_code)]
pub mod date;
#[allow(dead_code)]
pub mod focus;
pub mod gallery;
#[allow(dead_code)]
pub mod messages;
#[allow(dead_code)]
pub mod money;
#[allow(dead_code)]
pub mod pickers;
#[cfg(test)]
mod tests;
