//! The accounts a payment visits, from FROM through each stop to TO, as
//! the payment form and the form for a new recurring payment both check
//! them (`route`, modules/EntryForm.qml:82-100, modules/SeriesForm.qml:73-84):
//! whether each is chosen, whether the money moves at every step, whether
//! it stays in FROM's currency, the line that names them, and the two
//! hints both forms give of them.
//!
//! An account is chosen only while it is among the open accounts, and
//! while its picker's field holds no search that no row was taken for
//! (`kit::pickers::account_picker_telling`).

use super::stops::Stop;
use crate::model::reply::Balance;

/// The hints a form gives of its route (EntryForm.qml:556-571,
/// SeriesForm.qml:666-673).
pub const DIFFER: &str = "from and to must differ";
pub const TWICE: &str = "the same account twice in a row";

/// A payment's route, over the open accounts.
pub struct Route<'a> {
    accounts: &'a [Balance],
    /// Every account the money visits, in order, each while it is open,
    /// and none for one that is not.
    pub ids: Vec<Option<i64>>,
    /// FROM's, TO's or a stop's field holds a search no row was taken for.
    pub searching: bool,
}

impl<'a> Route<'a> {
    /// FROM, then each stop's account, then TO, over the open `accounts`;
    /// `from_untaken` and `to_untaken` say that FROM's or TO's field holds
    /// a search no row was taken for, as a stop's `untaken` does.
    pub fn of(
        (from, from_untaken): (Option<i64>, bool),
        stops: &[Stop],
        (to, to_untaken): (Option<i64>, bool),
        accounts: &'a [Balance],
    ) -> Route<'a> {
        let open = |id: Option<i64>| {
            id.filter(|id| accounts.iter().any(|account| account.account_id == *id))
        };
        Route {
            accounts,
            ids: std::iter::once(from)
                .chain(stops.iter().map(|stop| stop.account))
                .chain(std::iter::once(to))
                .map(open)
                .collect(),
            searching: from_untaken || to_untaken || stops.iter().any(|stop| stop.untaken),
        }
    }

    fn open(&self, id: Option<i64>) -> Option<&'a Balance> {
        id.and_then(|id| self.accounts.iter().find(|a| a.account_id == id))
    }

    /// The currency of the open account `id`.
    pub fn currency(&self, id: Option<i64>) -> Option<String> {
        self.open(id).map(|account| account.currency.clone())
    }

    /// The name of the open account `id`, "…" for none.
    fn name(&self, id: Option<i64>) -> &'a str {
        self.open(id).map_or("…", |account| account.name.as_str())
    }

    pub fn first(&self) -> Option<i64> {
        self.ids[0]
    }

    pub fn last(&self) -> Option<i64> {
        self.ids[self.ids.len() - 1]
    }

    /// Whether it passes through a stop.
    pub fn chain(&self) -> bool {
        self.ids.len() > 2
    }

    /// Whether every account on it is chosen.
    pub fn chosen(&self) -> bool {
        self.ids.iter().all(Option::is_some)
    }

    /// Whether the money moves at every step: consecutive accounts differ.
    /// FROM and TO may be one in a chain, money that goes out and comes
    /// back (EntryForm.qml:84-86).
    pub fn moves(&self) -> bool {
        self.ids.windows(2).all(|pair| pair[0] != pair[1])
    }

    /// Whether every account chosen is in FROM's currency.
    pub fn one_currency(&self) -> bool {
        let from = self.currency(self.first());
        self.ids
            .iter()
            .all(|&id| id.is_none() || self.currency(id) == from)
    }

    /// "Current → Savings → Card", "…" for an account not chosen
    /// (`routeText`, EntryForm.qml:100, SeriesForm.qml:84).
    pub fn text(&self) -> String {
        self.ids
            .iter()
            .map(|&id| self.name(id))
            .collect::<Vec<&str>>()
            .join(" → ")
    }

    /// What a chain that comes back to where it started says
    /// (EntryForm.qml:479-483, SeriesForm.qml:507-511).
    pub fn round_trip(&self) -> Option<String> {
        (self.chain() && self.chosen() && self.first() == self.last()).then(|| {
            format!(
                "a round trip: leaves and comes back to {}",
                self.name(self.first())
            )
        })
    }

    /// The hint both forms give first, if it applies: FROM and TO one, for
    /// a payment with no stop, or one account twice in a row in a chain.
    pub fn hint(&self) -> Option<&'static str> {
        if !self.chain() && self.first().is_some() && self.first() == self.last() {
            Some(DIFFER)
        } else if self.chain() && self.chosen() && !self.moves() {
            Some(TWICE)
        } else {
            None
        }
    }
}
