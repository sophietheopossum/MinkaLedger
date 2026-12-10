//! What the payments' thread pane makes of `link.chain`'s answer
//! (modules/PaymentsPanel.qml:958-1166): its title, the payments in the
//! order the money moved, a link as it is written, and where the money
//! ended up. Nothing here draws or asks the core.

use crate::kit::messages::n;
use crate::model::Scales;
use crate::model::reply::{Chain, Edge, Member, Residual};

/// What it says before the core has answered (:981), what it says of a
/// payment nothing is linked to (:998-999), the box of what the thread
/// left (:1025, :1058-1059) and the links' heading (:1131).
pub const THREAD_TITLE: &str = "THREAD";
pub const NOTHING_LINKED: &str =
    "Nothing linked to this one yet. Tick it and another payment in the list, then press Link.";
pub const ENDED_UP: &str = "WHERE IT ENDED UP";
pub const THROUGH: &str = "an account the money passed straight through nets to zero and is not \
                           listed";
pub const LINKS: &str = "LINKS";
/// What a link's button says, and once it is armed (:1150).
pub const UNLINK: &str = "unlink";
pub const UNLINK_ARMED: &str = "unlink?";

/// What unlinks two payments (:459).
pub const UNLINK_METHOD: &str = "link.delete";

/// "THREAD — 3 payments", once the core has said how many (:978-981).
pub fn title(chain: Option<&Chain>) -> String {
    match chain {
        Some(chain) => format!(
            "{THREAD_TITLE} — {}",
            n(chain.nodes.len() as i64, "payment", "payments")
        ),
        None => THREAD_TITLE.to_owned(),
    }
}

/// The payments, by date and then by id, not by how many links each is
/// from the one followed: the thread is a story of money moving, read in
/// the order it moved (:1067-1075).
pub fn in_order(chain: &Chain) -> Vec<&Member> {
    let mut members: Vec<&Member> = chain.nodes.iter().collect();
    members.sort_by_key(|member| (member.txn.occurred_on, member.txn.id));
    members
}

/// "#3 → #5", and the link's note after two spaces if it has one
/// (:1143-1144).
pub fn edge_words(edge: &Edge) -> String {
    let words = format!("#{} → #{}", edge.from, edge.to);
    match edge.note.as_deref() {
        Some(note) if !note.is_empty() => format!("{words}  {note}"),
        _ => words,
    }
}

/// What the thread left on an account: the amount, at its currency's
/// scale, with a `-` below zero, and "GBP  Savings" (:1037-1052).
pub fn left_on(residual: &Residual, scales: &Scales) -> (String, String) {
    (
        scales.format(residual.amount_minor, &residual.currency),
        format!("{}  {}", residual.currency, residual.account),
    )
}
