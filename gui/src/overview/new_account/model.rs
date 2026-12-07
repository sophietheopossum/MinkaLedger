//! What the new account form makes of what is typed in it
//! (shell.qml:572-705): what each kind of account asks of it, whether
//! Create may be pressed, what the opening balance comes to, the request
//! Create sends, and what the form says when the core refuses it. Nothing
//! here draws or asks the core.
//!
//! The opening balance is read at the scale of the currency chosen, and
//! read again whenever the currency or the kind changes, so "100" typed
//! against pounds for an account then made in yen goes to the book as 100
//! yen and never as 10000. The QML asked the core to read it as Create was
//! pressed (`money.parse`, shell.qml:673-694); here it is read as it is
//! typed, as every amount in the window is (`kit::money`). An opening
//! balance typed leaves Create off until currency.list has said the
//! currency's scale (`Scales::known`).

use crate::core::Failed;
use crate::kit::messages::Write;
use crate::kit::money::{Amount, MoneyRule, OPENING, OWED, amount};
use crate::model::{Kind, Scales};
use crate::today::iso;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// What the form makes of a kind of account (`crate::model::Kind`), whose
/// buttons are in the order of [`Kind::ALL`] (shell.qml:607).
impl Kind {
    /// What the opening balance's field is called (shell.qml:655-657).
    pub fn opening_label(self) -> &'static str {
        match self {
            Kind::Liability => "currently owed (optional)",
            _ => "starting balance (optional)",
        }
    }

    /// How what is typed there is signed: what is owed on a liability is
    /// below zero whatever is typed, and an asset's balance is as typed
    /// (shell.qml:675-678, :689-691).
    pub fn opening_rule(self) -> MoneyRule {
        match self {
            Kind::Liability => OWED,
            _ => OPENING,
        }
    }
}

/// The kind and the currency a new account has until others are chosen
/// (shell.qml:703-704). Both stay chosen after an account is made.
pub const FIRST_KIND: Kind = Kind::Expense;
pub const FIRST_CURRENCY: &str = "GBP";

/// What the name's field hints at while it is empty (shell.qml:598).
pub const NAME_HINT: &str = "Current, Rent, Salary…";

/// What the form holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    pub name: String,
    pub kind: Kind,
    pub currency: String,
    /// The opening balance, as typed: used only for a kind that holds
    /// money.
    pub opening: String,
}

/// What the form makes of what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// The opening balance, signed for the book; blank for a kind that
    /// holds no money, whatever is typed.
    pub opening: Amount,
    /// Whether Create may be pressed: a name that is more than spaces, and
    /// an opening balance that is blank or read at a scale currency.list
    /// told.
    pub complete: bool,
    /// What Create sends, while it may be pressed.
    pub request: Option<Value>,
}

/// What the form makes of `typed`, with the currencies' `scales`, as of
/// `today`, which an opening balance is dated (`opening_on`,
/// shell.qml:692).
///
/// The name is sent with the spaces at its ends dropped (a default told to
/// Sophie, 7/12/2026), where the QML sent it as typed (shell.qml:670) and
/// the core stored the spaces; so a name of nothing but spaces is no name.
/// An opening balance typed is sent with its day, zero too, as the QML did
/// (:673-692): the core writes nothing for zero.
pub fn check(typed: &Typed, scales: &Scales, today: NaiveDate) -> Checked {
    let name = typed.name.trim();
    let opening = if typed.kind.holds() {
        amount(
            &typed.opening,
            scales.digits(&typed.currency),
            typed.kind.opening_rule(),
        )
    } else {
        Amount::Blank
    };
    let read = match opening {
        Amount::Blank => Some(None),
        Amount::Ready(minor) if scales.known(&typed.currency).is_some() => Some(Some(minor)),
        Amount::Ready(_) | Amount::Unready | Amount::Refused(_) => None,
    };
    let complete = !name.is_empty() && read.is_some();
    let request = read.filter(|_| complete).map(|opening| {
        let mut params = json!({
            "name": name,
            "kind": typed.kind.word(),
            "currency": typed.currency,
        });
        if let Some(minor) = opening {
            params["opening_minor"] = json!(minor);
            params["opening_on"] = json!(iso(today));
        }
        params
    });
    Checked {
        opening,
        complete,
        request,
    }
}

/// What Create says (shell.qml:663).
pub fn create_label(creating: bool) -> &'static str {
    if creating { "Creating…" } else { "Create" }
}

/// What the snackbar says once the account `name` is made: the QML said
/// nothing, and only hid the form.
pub fn created(name: &str) -> String {
    format!("{name}: account created")
}

/// How the core refuses a name the book has already: its database's own
/// words, with the code it gives every failure of its database
/// (`account.create`, src/lib.rs:487-491; account.name is UNIQUE).
pub const TAKEN: (&str, &str) = ("sql", "UNIQUE constraint failed: account.name");
/// The code of its refusal of a name the book keeps for an account of its
/// own, which it says in words of its own (src/lib.rs:481-486).
pub const RESERVED: &str = "reserved_name";

/// What the form says of a name that is taken, the name as it was sent:
/// the core's words are its database's.
pub fn taken(name: &str) -> String {
    format!("there is already an account named {name}")
}

/// What the form says when Create failed, and whether it is of the name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub words: String,
    /// A refusal of the name: a name taken, or one the book keeps.
    pub of_the_name: bool,
}

/// What the form says of `failed`, Create's failure for `name`, the name as
/// it was sent. A name taken is said in the window's words ([`taken`]),
/// where the core's are its database's; that refusal and the core's
/// refusal of a name the book keeps are of the name. Anything else is in
/// the core's words, or the window's when the core stopped or was not
/// running (`Write::failed`). Only that one refusal of the database is
/// worded again: another of its failures, of another table or another
/// rule, is said as the core says it.
pub fn refusal(failed: &Failed, name: &str) -> Refusal {
    let (words, of_the_name) = match failed {
        Failed::Refused { code, message } if (code.as_str(), message.as_str()) == TAKEN => {
            (taken(name), true)
        }
        Failed::Refused { code, .. } => (Write::Change.failed(failed), code == RESERVED),
        Failed::Stopped | Failed::NotRunning => (Write::Change.failed(failed), false),
    };
    Refusal { words, of_the_name }
}
