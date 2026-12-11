//! The graph tab (modules/GraphPanel.qml): the payments as a graph of
//! visits to accounts, drawn like a notes graph. Circles are the places
//! money was, arrows the payments that moved it, pulled into shape by a
//! spring simulation (GraphPanel.qml:5-46).
//!
//! A node is one visit to an account, not an account and not a payment: a
//! payment no link touches is two nodes and an arrow, and a link between
//! two payments that touch the same account fuses their visits into one,
//! so a chain is its arrows joined end to end (the core's `link.graph`).
//! Income and expense accounts are one shared node each. The starts and
//! ends of chains are collapsed into one node per account, captioned with
//! how many start and end there, and a right-click on an arrow splits its
//! start or its end back out, or rejoins it, for as long as the window is
//! open. Dropping a visit on another visit to the same account links the
//! two payments that make them one stop; a link runs forward in time
//! (Sophie's pick, 11/12/2026).
//!
//! What is drawn, and why, is worked out in [`model`]; where the nodes
//! are, in [`layout`]; where the arrows run and what the pointer is over,
//! in [`shape`]; and everything the tab holds of the picture, with what the
//! pointer does to it, in [`picture`]. The canvas draws it in [`paint`],
//! the tab around it is `tab`'s, and the box of what is chosen `side`'s.

pub mod layout;
pub mod model;
pub mod paint;
pub mod picture;
pub mod shape;
mod side;
mod tab;
#[cfg(test)]
mod bench;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tab_tests;

pub use tab::{Tab, escape, panel};
