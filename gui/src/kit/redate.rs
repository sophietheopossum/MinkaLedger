//! A payment's new date that the core refuses because it would turn one
//! of the payment's links round, so that it ran backwards in time: a link
//! runs forward (Sophie's pick, 11/12/2026), and the core refuses such a
//! date as it refuses a backwards link, `backwards_link`, writing nothing
//! (`link::redated`, which `txn.update` and `account.set_opening` ask).
//! The panel that sent it, the payments' editor or the account manager's
//! opening balance, says so on its status line, in `warnAmber`, in the
//! window's words and with its days as the window writes them: the link,
//! by its two payments, the day the payment would have and the other's
//! (Sophie's answer, 11/12/2026). Which link it is and the other's day
//! are the book's, from `link.chain` for the payment, asked once the
//! refusal has come: the reply's code says what the refusal is, and the
//! core's words stay the core's. The window's header does not say it as
//! well (`AppState::write_owning`). The payment keeps its date.

use crate::core::Failed;
use crate::kit::messages::{Said, Write};
use crate::model::dates::dmy;
use crate::model::reply::{self, Chain};
use crate::state::AppState;
use anti_webui::prelude::*;
use chrono::NaiveDate;
use serde_json::{Value, json};

/// What the core answers a write that would make a link run backwards:
/// a link asked for so, or a new date that turns one round.
pub const BACKWARDS_LINK: &str = "backwards_link";

/// The link of payment `txn` that dating it `on` would turn round, as the
/// core finds it, in the window's words: "#17 → #19 would run backwards:
/// #17 would be dated 20/12/2026, after #19 on 10/12/2026; unlink them
/// first". A link from it to a payment dated before `on`, or to it from
/// one dated after `on`, that runs forward, or within the day, at the day
/// `chain` has it on; a link backwards already is not held against it, as
/// the core leaves those alone. Of several, the one whose other payment
/// has the lowest id. None when `chain` has no such link of `txn`.
pub fn turned_round(chain: &Chain, txn: i64, on: NaiveDate) -> Option<String> {
    let day = |id: i64| {
        chain
            .nodes
            .iter()
            .find(|member| member.txn.id == id)
            .map(|member| member.txn.occurred_on)
    };
    let now = day(txn)?;
    chain
        .edges
        .iter()
        .filter_map(|edge| {
            let (other, from_on, to_on) = if edge.from == txn {
                (edge.to, now, day(edge.to)?)
            } else if edge.to == txn {
                (edge.from, day(edge.from)?, now)
            } else {
                return None;
            };
            let (turned, side, other_on) = if edge.from == txn {
                (on > to_on, "after", to_on)
            } else {
                (from_on > on, "before", from_on)
            };
            (from_on <= to_on && turned).then_some((other, edge.from, edge.to, side, other_on))
        })
        .min_by_key(|&(other, from, ..)| (other, from))
        .map(|(other, from, to, side, other_on)| {
            format!(
                "#{from} → #{to} would run backwards: #{txn} would be dated {}, {side} #{other} on \
                 {}; unlink them first",
                dmy(on),
                dmy(other_on)
            )
        })
}

/// What a panel says on `said` of its write `sent`, which dates payment
/// `txn` (`occurred_on`) and which the core refused as `failed`: a link
/// the new day would turn round (`backwards_link`) in the window's words
/// ([`turned_round`]), once `link.chain` has said which; any other
/// refusal, and one whose link the chain does not show, as the panel says
/// any (`Write::Change`). The write is sent owning `backwards_link`
/// (`AppState::write_owning`), so the header leaves that refusal to the
/// panel and shows any other. The chain's answer says nothing once the
/// panel has sent another write, `busy`, or said something since, or is no
/// longer on the payment, as `still` says.
pub fn said_of(
    state: AppState,
    busy: Signal<bool>,
    said: Signal<Option<Said>>,
    still: impl Fn() -> bool + 'static,
    txn: i64,
    sent: &Value,
    failed: Failed,
) {
    let words = Write::Change.failed(&failed);
    let backwards = matches!(&failed, Failed::Refused { code, .. } if code == BACKWARDS_LINK);
    let Some(on) = asked_on(sent).filter(|_| backwards) else {
        said.set(Some(Said::error(words)));
        return;
    };
    // Quietly: a chain not read leaves the core's words, which the header
    // has not shown.
    state.quiet(reply::CHAIN, json!({ "txn_id": txn }), move |answer| {
        if busy.get_untracked() || said.with_untracked(Option::is_some) || !still() {
            return;
        }
        let named = answer
            .ok()
            .and_then(|answer| reply::chain(&answer).ok())
            .and_then(|chain| turned_round(&chain, txn, on));
        said.set(Some(Said::error(named.unwrap_or(words))));
    });
}

/// The day a write asks for, from what it sends (`occurred_on`, as the
/// core writes a day).
fn asked_on(params: &Value) -> Option<NaiveDate> {
    params["occurred_on"].as_str()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::reply::{Edge, Member, Txn};
    use crate::today::tests::day;

    /// A thread of the payments `days`, each by its id and day, the first
    /// asked for, and the links `links`, each from one to another.
    fn chain(days: &[(i64, NaiveDate)], links: &[(i64, i64)]) -> Chain {
        Chain {
            root: days[0].0,
            nodes: days
                .iter()
                .map(|&(id, on)| Member {
                    txn: Txn {
                        id,
                        occurred_on: on,
                        description: format!("payment {id}"),
                        payee: None,
                        source: "manual".into(),
                        links: 0,
                        postings: Vec::new(),
                    },
                    depth: None,
                    is_root: id == days[0].0,
                })
                .collect(),
            edges: links
                .iter()
                .map(|&(from, to)| Edge {
                    from,
                    to,
                    note: None,
                })
                .collect(),
            residual: Vec::new(),
            truncated: false,
        }
    }

    #[test]
    fn the_link_a_new_date_turns_round_is_named_by_its_payments_and_days() {
        // 17 on 10/12, linked to 18 on 12/12 and 19 on 15/12, and from 12
        // on 1/12; and to 8 on 2/12, which runs backwards already.
        let c = chain(
            &[
                (17, day(2026, 12, 10)),
                (18, day(2026, 12, 12)),
                (19, day(2026, 12, 15)),
                (12, day(2026, 12, 1)),
                (8, day(2026, 12, 2)),
            ],
            &[(17, 19), (17, 18), (12, 17), (17, 8)],
        );
        let named = |txn: i64, on: NaiveDate| turned_round(&c, txn, on);
        // Past both it leads to: the one of the lower id is named.
        assert_eq!(
            named(17, day(2026, 12, 20)).as_deref(),
            Some(
                "#17 → #18 would run backwards: #17 would be dated 20/12/2026, after #18 on \
                 12/12/2026; unlink them first"
            )
        );
        assert_eq!(
            named(17, day(2026, 12, 13)).as_deref(),
            Some(
                "#17 → #18 would run backwards: #17 would be dated 13/12/2026, after #18 on \
                 12/12/2026; unlink them first"
            )
        );
        // Before the one that leads to it.
        assert_eq!(
            named(17, day(2026, 11, 30)).as_deref(),
            Some(
                "#12 → #17 would run backwards: #17 would be dated 30/11/2026, before #12 on \
                 1/12/2026; unlink them first"
            )
        );
        assert_eq!(
            named(19, day(2026, 12, 9)).as_deref(),
            Some(
                "#17 → #19 would run backwards: #19 would be dated 9/12/2026, before #17 on \
                 10/12/2026; unlink them first"
            )
        );
        // The same days are forward, and the link to 8, backwards already,
        // is held against neither end.
        for (txn, on) in [
            (17, day(2026, 12, 1)),
            (17, day(2026, 12, 12)),
            (17, day(2026, 12, 3)),
            (19, day(2026, 12, 10)),
            (8, day(2026, 11, 1)),
            (8, day(2026, 12, 31)),
        ] {
            assert_eq!(named(txn, on), None, "#{txn} on {on}");
        }
        // A payment the thread does not hold.
        assert_eq!(named(99, day(2026, 12, 20)), None);
    }

    #[test]
    fn the_day_asked_for_is_read_from_what_is_sent() {
        assert_eq!(
            asked_on(&json!({ "id": 3, "occurred_on": "2026-11-20" })),
            Some(day(2026, 11, 20))
        );
        assert_eq!(asked_on(&json!({ "id": 3 })), None);
        assert_eq!(asked_on(&json!({ "occurred_on": "20/11/2026" })), None);
    }
}
