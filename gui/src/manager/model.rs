//! What the account manager makes of what the core answered, and what it
//! sends: a row for each account, what uses it, the requests its editors
//! and buttons make, and the words it says (modules/AccountAdmin.qml).
//! Nothing here draws.

use crate::core::Failed;
use crate::kit::messages::Write;
use crate::kit::money::{Amount, MoneyRule};
use crate::model::reply::{Account, Opening};
use crate::model::{Kind, Scales};
use crate::model::dates::dmy;
use crate::overview::new_account::model::taken;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// What an account nothing refers to says in place of its uses
/// (AccountAdmin.qml:254-256).
pub const UNUSED: &str = "unused";
/// What the name's field hints at while it is empty (AccountAdmin.qml:338).
pub const NAME_HINT: &str = "Current, Rent, Salary…";
/// What a name that is no more than spaces is refused with, under the name
/// (AccountAdmin.qml:125-129).
pub const NEEDS_A_NAME: &str = "An account needs a name.";
/// What the opening balance's field hints at while it is empty: blank is no
/// opening balance (AccountAdmin.qml:368).
pub const NO_OPENING: &str = "none";
/// The opening balance's day's label (AccountAdmin.qml:379).
pub const AS_AT: &str = "as at";
/// What the foot of the panel says (AccountAdmin.qml:430), with the
/// buttons by their words here: "rename" for the QML's "name", "opening"
/// for its "£".
pub const HELP: &str = "Hiding keeps every figure and can be undone. Only an account nothing \
                        refers to can be deleted. rename relabels an account, and its history and \
                        balances follow it; opening sets its opening balance, and blank removes \
                        it.";
/// The way to emptying the book, at the foot (AccountAdmin.qml:412).
pub const EMPTY_THIS_BOOK: &str = "empty this book…";

/// The words of the row's buttons: the QML's "name", "£", "hide" or "show"
/// and "×", which became "sure?" once armed (AccountAdmin.qml:270, :286,
/// :299, :309), in words (Sophie's pick, 8/12/2026).
pub const RENAME: &str = "rename";
pub const OPENING: &str = "opening";
pub const HIDE: &str = "hide";
pub const SHOW: &str = "show";
pub const DELETE: &str = "delete";
pub const SURE: &str = "sure?";

/// An account as its row shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: i64,
    pub name: String,
    /// The core's word for its kind: "asset", "equity" and the rest.
    pub kind: String,
    pub currency: String,
    /// Hidden: struck through and faint (AccountAdmin.qml:211, :249).
    pub closed: bool,
    /// What refers to it, or none when nothing does (`why`, :52-60).
    pub uses: Option<String>,
}

impl Row {
    /// Nothing refers to it, so it may be deleted (`removable`, :47-50).
    pub fn removable(&self) -> bool {
        self.uses.is_none()
    }

    /// The kind of account it is, of the four that may be made; none for
    /// the counterweight of opening balances, whose kind is equity.
    pub fn kind_of(&self) -> Option<Kind> {
        Kind::of(&self.kind)
    }

    /// Whether it may have an opening balance: an asset or a liability, as
    /// in the new account form (AccountAdmin.qml:280-285).
    pub fn holds(&self) -> bool {
        self.kind_of().is_some_and(Kind::holds)
    }

    /// What its opening balance's field is called: what is owed on a
    /// liability, and an asset's balance (AccountAdmin.qml:367).
    pub fn opening_label(&self) -> &'static str {
        match self.kind_of() {
            Some(Kind::Liability) => "owed",
            _ => "balance",
        }
    }

    /// How what is typed there is signed for the book: what is owed on a
    /// liability is below zero whatever is typed, an asset's is as typed
    /// (AccountAdmin.qml:97-98), the new account form's rule.
    pub fn opening_rule(&self) -> MoneyRule {
        self.kind_of().unwrap_or(Kind::Asset).opening_rule()
    }
}

/// What refers to `account`, or none when nothing does: "12 txn, 1
/// recurring", in the QML's order and words (`why`, :52-60).
pub fn uses(account: &Account) -> Option<String> {
    let bits: Vec<String> = [
        (account.postings, "txn"),
        (account.series, "recurring"),
        (account.rules, "rule"),
        (account.imports, "import"),
        (account.children, "child"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{count} {what}"))
    .collect();
    (!bits.is_empty()).then(|| bits.join(", "))
}

/// A row for every account but the book's own, the hidden ones too, in the
/// core's order, by kind and then name: the system accounts are not the
/// operator's to rename or remove, and the core refuses both
/// (AccountAdmin.qml:194-198).
pub fn rows(accounts: &[Account]) -> Vec<Row> {
    accounts
        .iter()
        .filter(|account| !account.system)
        .map(|account| Row {
            id: account.id,
            name: account.name.clone(),
            kind: account.kind.clone(),
            currency: account.currency.clone(),
            closed: account.closed,
            uses: uses(account),
        })
        .collect()
}

/// Which editor is open under a row: one at a time, in one row at a time,
/// as the row is only tall enough for one (`editingName`,
/// `editingOpening`, AccountAdmin.qml:41-44, :102-116).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Editor {
    Name,
    Opening,
}

/// The editor open, and the account it is under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Editing {
    pub id: i64,
    pub editor: Editor,
}

/// What a name typed comes to, against the name the account has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Named {
    /// No more than spaces: refused in the window (:125-129).
    Blank,
    /// The name it has, once the spaces at its ends are dropped: the editor
    /// closes, as the QML's did once the core had answered (:137-139), and
    /// nothing is written.
    Same,
    /// Another name, its spaces at its ends dropped, as the core drops them.
    New(String),
}

pub fn named(typed: &str, now: &str) -> Named {
    let name = typed.trim();
    if name.is_empty() {
        Named::Blank
    } else if name == now {
        Named::Same
    } else {
        Named::New(name.to_owned())
    }
}

/// What the status line says of an opening balance that came before
/// currency.list said how many decimal places its currency has: the editor
/// is not opened.
pub fn scale_not_known(code: &str) -> String {
    format!(
        "how many decimal places {code} has is not known yet, so its opening balance is not shown"
    )
}

/// What a rename sends (AccountAdmin.qml:133).
pub fn rename_params(id: i64, name: &str) -> Value {
    json!({ "id": id, "name": name })
}

/// The codes the core refuses a name with (src/lib.rs:629-677): another
/// account has it, the account is the book's own, the name is one the book
/// keeps, or it is blank.
pub const TAKEN: &str = "already_exists";
pub const NAME_REFUSALS: [&str; 3] = ["system_account", "reserved_name", "bad_params"];

/// What is said under the name when a rename failed, as `sent`: a name
/// another account has in the new account form's words, "there is already
/// an account named Current", where the core's name that account by its id
/// (`taken`); a name the core refuses otherwise in its words. None for a
/// failure that is not of the name, which the panel's status line says.
pub fn name_refusal(failed: &Failed, sent: &str) -> Option<String> {
    match failed {
        Failed::Refused { code, .. } if code == TAKEN => Some(taken(sent)),
        Failed::Refused { code, .. } if NAME_REFUSALS.contains(&code.as_str()) => {
            Some(Write::Change.failed(failed))
        }
        _ => None,
    }
}

/// What the opening balance's fields hold as the editor opens: the
/// opening balance, what is owed on a liability as its size, an asset's
/// with its sign, so that saving it unchanged keeps it (Sophie's pick,
/// 8/12/2026, where the QML showed the size of both and so turned an
/// overdrawn asset's about, :369-373); and its day, or today when it has
/// none (:381-384).
pub fn opening_fields(
    row: &Row,
    opening: Option<Opening>,
    scales: &Scales,
    today: NaiveDate,
) -> (String, String) {
    match opening {
        Some(opening) => {
            let minor = match row.kind_of() {
                Some(Kind::Liability) => opening.amount_minor.saturating_abs(),
                _ => opening.amount_minor,
            };
            (scales.format(minor, &row.currency), dmy(opening.occurred_on))
        }
        None => (String::new(), dmy(today)),
    }
}

/// What saving the opening balance sends, while it may be saved: the
/// amount read at the currency's scale, which currency.list has to have
/// told (`known`), and signed by the account's kind; blank is 0, which
/// removes the opening balance (:86-88); and the day, as the core takes
/// one, which has to be a date (the QML sent what was typed, :74-80).
pub fn opening_params(id: i64, amount: &Amount, known: bool, day: Option<String>) -> Option<Value> {
    let day = day?;
    let minor = match amount {
        Amount::Blank => 0,
        Amount::Ready(minor) if known => *minor,
        _ => return None,
    };
    Some(json!({ "id": id, "amount_minor": minor, "occurred_on": day }))
}

/// What hiding or showing sends (AccountAdmin.qml:148).
pub fn close_params(id: i64, closed: bool) -> Value {
    json!({ "id": id, "closed": closed })
}

/// What deleting sends (AccountAdmin.qml:159).
pub fn delete_params(id: i64) -> Value {
    json!({ "id": id })
}

/// What the snackbars say once the core has done it: the QML said nothing,
/// and only showed the list again.
pub fn renamed(name: &str) -> String {
    format!("{name}: renamed")
}

pub fn hidden_or_shown(name: &str, closed: bool) -> String {
    format!("{name}: {}", if closed { "hidden" } else { "shown" })
}

pub fn deleted(name: &str) -> String {
    format!("{name}: deleted")
}

pub fn opening_saved(name: &str, minor: i64) -> String {
    if minor == 0 {
        format!("{name}: opening balance removed")
    } else {
        format!("{name}: opening balance set")
    }
}
