//! What the graph draws, worked out from `link.graph`'s answer: the
//! core's visits with the starts and ends of chains collapsed into one
//! node per account, unless split; the arrows between them, bent where two
//! visits have arrows both ways; which two payments a drop links; and the
//! words of the side box, the card and the menu (GraphPanel.qml:147-217,
//! :499-517, :603-688, :1055-1057). Nothing here draws or moves.
//!
//! A node is found again after the book is asked again by its [`Place`],
//! the QML's `keysOf` (:175-179): a shared node by its account, a visit by
//! its account and any one of its payments.

use crate::model::Scales;
use crate::model::dates::dmy;
use crate::model::reply::{Graph, GraphEdge, GraphLink, GraphNode};
use chrono::NaiveDate;
use std::collections::{BTreeSet, HashMap};

/// How many payments the tab asks for, the newest of the window (:133).
pub const LIMIT: i64 = 400;

/// What the tab asks `link.graph` for: the newest [`LIMIT`] payments since
/// `from`, the first day of the year the balance chart looks back over,
/// as the QML's window was (shell.qml:917-919, GraphPanel.qml:132-136).
pub fn asked(from: NaiveDate) -> serde_json::Value {
    serde_json::json!({ "limit": LIMIT, "from": crate::today::iso(from) })
}

/// Which end of an arrow: the visit its money left, or the one it arrived
/// at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Start,
    End,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::Start, Side::End];

    pub fn word(self) -> &'static str {
        match self {
            Side::Start => "start",
            Side::End => "end",
        }
    }
}

/// The visits pulled out of the node their account's starts and ends are
/// collapsed into, each by a payment of the visit and the side it was
/// split at (`splits`, "start:<txn>" and "end:<txn>", :73-74). They last
/// while the window is open, and are not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Splits(BTreeSet<(Side, i64)>);

impl Splits {
    /// Whether the core's visit `node` is split at `side`: a visit fused
    /// out of several payments is, if any of them is (`isSplit`,
    /// :181-188).
    pub fn of(&self, node: &GraphNode, side: Side) -> bool {
        node.txn_ids.iter().any(|txn| self.0.contains(&(side, *txn)))
    }

    /// How many are split: for a test.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Whether the core's visit `node` is where a chain starts: nothing
/// arrives at it (`isStart`, :184).
pub fn is_start(node: &GraphNode) -> bool {
    !node.shared && node.inbound == 0
}

/// Whether it is where a chain ends: nothing leaves it (`isEnd`, :185).
pub fn is_end(node: &GraphNode) -> bool {
    !node.shared && node.outbound == 0
}

/// What a drawn node is (`group`, :222, :225).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// An income or an expense account, one node for all its payments.
    Kind,
    /// One visit to an account, of one payment or of several fused by
    /// links.
    Visit,
    /// Where an account's chains start and end: every visit there that
    /// nothing arrives at or nothing leaves, unless split.
    Ends,
}

/// A node as it is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub account_id: i64,
    pub account: String,
    pub kind: String,
    pub currency: String,
    /// An income or expense account, or a collapsed start and end: no
    /// visit, so nothing is dropped on it.
    pub shared: bool,
    pub group: Group,
    /// The payments that touch it, in the order of their ids.
    pub txn_ids: Vec<i64>,
    /// Its arrows in and out, as drawn.
    pub inbound: i64,
    pub outbound: i64,
}

/// An arrow as it is drawn: the core's, `raw`, whose `from` and `to` are
/// the core's nodes, from drawn node `from` to drawn node `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrow {
    pub raw: GraphEdge,
    pub from: usize,
    pub to: usize,
}

impl Arrow {
    pub fn txn_id(&self) -> i64 {
        self.raw.txn_id
    }

    /// A payment that turns into another currency on its way (:774).
    pub fn converts(&self) -> bool {
        self.raw.to_currency.is_some()
    }
}

/// What is drawn: the nodes and arrows, the links, those that fused
/// nothing with their ends among the drawn nodes, and the bend of each
/// arrow ([`bends`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub nodes: Vec<Node>,
    pub arrows: Vec<Arrow>,
    pub links: Vec<GraphLink>,
    pub bends: Vec<f64>,
}

/// A link that fused no visit and has two nodes to be drawn between
/// (`loose`, :153-156): its two drawn nodes.
pub fn loose(link: &GraphLink) -> Option<(usize, usize)> {
    if link.shared {
        return None;
    }
    Some((link.from_node?, link.to_node?))
}

/// The core's visits with the starts and ends of chains collapsed into
/// one node per account, unless `splits` pulls one out (`collapse`,
/// :211-253). A shared node takes the place of the first of its account's
/// visits, and holds every payment of each.
pub fn collapse(graph: &Graph, splits: &Splits) -> Drawn {
    let mut nodes: Vec<Node> = Vec::new();
    let mut map = Vec::with_capacity(graph.nodes.len());
    let mut ends: HashMap<i64, usize> = HashMap::new();
    for raw in &graph.nodes {
        let collapsed = (is_start(raw) && !splits.of(raw, Side::Start))
            || (is_end(raw) && !splits.of(raw, Side::End));
        if !collapsed {
            map.push(nodes.len());
            nodes.push(Node {
                account_id: raw.account_id,
                account: raw.account.clone(),
                kind: raw.kind.clone(),
                currency: raw.currency.clone(),
                shared: raw.shared,
                group: if raw.shared { Group::Kind } else { Group::Visit },
                txn_ids: raw.txn_ids.clone(),
                inbound: 0,
                outbound: 0,
            });
            continue;
        }
        let at = *ends.entry(raw.account_id).or_insert_with(|| {
            nodes.push(Node {
                account_id: raw.account_id,
                account: raw.account.clone(),
                kind: raw.kind.clone(),
                currency: raw.currency.clone(),
                shared: true,
                group: Group::Ends,
                txn_ids: Vec::new(),
                inbound: 0,
                outbound: 0,
            });
            nodes.len() - 1
        });
        map.push(at);
        for txn in &raw.txn_ids {
            if !nodes[at].txn_ids.contains(txn) {
                nodes[at].txn_ids.push(*txn);
            }
        }
    }
    let mut arrows = Vec::with_capacity(graph.edges.len());
    for raw in &graph.edges {
        let (from, to) = (map[raw.from], map[raw.to]);
        nodes[from].outbound += 1;
        nodes[to].inbound += 1;
        arrows.push(Arrow {
            raw: raw.clone(),
            from,
            to,
        });
    }
    for node in &mut nodes {
        node.txn_ids.sort_unstable();
    }
    let links = graph
        .links
        .iter()
        .map(|link| match loose(link) {
            Some((from, to)) => GraphLink {
                from_node: Some(map[from]),
                to_node: Some(map[to]),
                ..link.clone()
            },
            None => link.clone(),
        })
        .collect();
    let bends = bends(&arrows);
    Drawn {
        nodes,
        arrows,
        links,
        bends,
    }
}

/// How far each arrow bows to its left, as a share of the distance
/// between the centres of its two nodes (`bendsFor`, :499-517). Where two
/// nodes have arrows both ways between them, every arrow between them is a
/// half circle, so the two ways close into a circle with a node at each
/// end of its diameter: -0.5. Every other arrow is straight, 0, and
/// several the same way lie on one another.
pub fn bends(arrows: &[Arrow]) -> Vec<f64> {
    let mut ways: HashMap<(usize, usize), (bool, bool)> = HashMap::new();
    for arrow in arrows.iter().filter(|arrow| arrow.from != arrow.to) {
        let pair = (arrow.from.min(arrow.to), arrow.from.max(arrow.to));
        let way = ways.entry(pair).or_default();
        if arrow.from < arrow.to {
            way.0 = true;
        } else {
            way.1 = true;
        }
    }
    arrows
        .iter()
        .map(|arrow| {
            let pair = (arrow.from.min(arrow.to), arrow.from.max(arrow.to));
            match ways.get(&pair) {
                Some((true, true)) if arrow.from != arrow.to => LOOP_BEND,
                _ => 0.0,
            }
        })
        .collect()
}

/// The bend of an arrow of a pair with arrows both ways (:514).
pub const LOOP_BEND: f64 = -0.5;

/// Whether an arrow of bend `bend` is one of a loop's (:366, :387).
pub fn in_loop(bend: f64) -> bool {
    bend.abs() >= 0.5
}

/// A name for a drawn node's place that lasts while the book is asked
/// again (`keysOf`, :173-179).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// The node of an account's starts and ends.
    Ends(i64),
    /// An income or expense account.
    Shared(i64),
    /// A visit, by its account and one of its payments.
    Visit { account: i64, txn: i64 },
}

/// The names of a node's place: one for a shared node, and one for each
/// payment of a visit, so that a visit fused out of two keeps either's.
pub fn places(node: &Node) -> Vec<Place> {
    match node.group {
        Group::Ends => vec![Place::Ends(node.account_id)],
        Group::Kind => vec![Place::Shared(node.account_id)],
        Group::Visit => node
            .txn_ids
            .iter()
            .map(|&txn| Place::Visit {
                account: node.account_id,
                txn,
            })
            .collect(),
    }
}

/// An arrow, by the payment it is and the accounts it runs between, which
/// last while the book is asked again where its index does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArrowKey {
    pub txn_id: i64,
    pub from_account: i64,
    pub to_account: i64,
}

impl ArrowKey {
    pub fn of(drawn: &Drawn, arrow: usize) -> ArrowKey {
        let a = &drawn.arrows[arrow];
        ArrowKey {
            txn_id: a.raw.txn_id,
            from_account: drawn.nodes[a.from].account_id,
            to_account: drawn.nodes[a.to].account_id,
        }
    }

    /// The arrow it names in `drawn`: the one of its payment between its
    /// accounts, else its payment's first, else none, when the payment is
    /// no longer drawn.
    pub fn find(self, drawn: &Drawn) -> Option<usize> {
        (0..drawn.arrows.len())
            .find(|&k| ArrowKey::of(drawn, k) == self)
            .or_else(|| {
                drawn
                    .arrows
                    .iter()
                    .position(|arrow| arrow.raw.txn_id == self.txn_id)
            })
    }
}

/// What right-clicking an arrow can do to one of its ends (`sideState`,
/// :189-197).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideState {
    /// The end is an income or expense account: never.
    Kind,
    /// The visit is inside a chain, so it is a node of its own already.
    Mid,
    /// Collapsed into its account's starts and ends: it may be split.
    Shared,
    /// Pulled out: it may be put back.
    Split,
}

impl SideState {
    /// Whether the menu's item does something (`can`, :1046).
    pub fn can(self) -> bool {
        matches!(self, SideState::Shared | SideState::Split)
    }
}

/// What `side` of arrow `arrow` is, `graph` being the core's answer it was
/// drawn from.
pub fn side_state(graph: &Graph, splits: &Splits, arrow: &Arrow, side: Side) -> SideState {
    let raw = &graph.nodes[match side {
        Side::Start => arrow.raw.from,
        Side::End => arrow.raw.to,
    }];
    if raw.shared {
        return SideState::Kind;
    }
    let collapses = match side {
        Side::Start => is_start(raw),
        Side::End => is_end(raw),
    };
    if !collapses {
        SideState::Mid
    } else if splits.of(raw, side) {
        SideState::Split
    } else {
        SideState::Shared
    }
}

/// The menu's item for `side` as the QML wrote it (:1055-1057): "split
/// start", "rejoin end", and what stops one that cannot be done, which
/// md3e's menu says in two parts ([`menu_label`], [`menu_reason`]). For a
/// test, which checks those against the QML's words.
#[cfg(test)]
pub fn menu_words(side: Side, state: SideState) -> String {
    match menu_reason(state) {
        Some(why) => format!("{}  ({why})", menu_label(side, state)),
        None => menu_label(side, state),
    }
}

/// What the menu's item for `side` does: "split start", "rejoin end"
/// (:1055).
pub fn menu_label(side: Side, state: SideState) -> String {
    let verb = if state == SideState::Split {
        "rejoin"
    } else {
        "split"
    };
    format!("{verb} {}", side.word())
}

/// Why the menu's item cannot be done, when it cannot (:1056-1057): the
/// md3e menu says it under the item, which is off.
pub fn menu_reason(state: SideState) -> Option<&'static str> {
    match state {
        SideState::Mid => Some("inside a chain"),
        SideState::Kind => Some("shared account"),
        SideState::Shared | SideState::Split => None,
    }
}

/// `splits` with `side` of `arrow` pulled out of its account's starts and
/// ends, or put back (`toggleSplit`, :198-209). A visit fused out of
/// several payments is put back whole.
pub fn toggled(graph: &Graph, splits: &Splits, arrow: &Arrow, side: Side) -> Splits {
    let raw = &graph.nodes[match side {
        Side::Start => arrow.raw.from,
        Side::End => arrow.raw.to,
    }];
    let mut next = splits.clone();
    if splits.of(raw, side) {
        for txn in &raw.txn_ids {
            next.0.remove(&(side, *txn));
        }
    } else {
        next.0.insert((side, arrow.raw.txn_id));
    }
    next
}

/// Whether a visit dropped on another can be fused with it: two visits,
/// not shared nodes, to the same account (`canFuse`, :631-635).
pub fn can_fuse(drawn: &Drawn, a: usize, b: usize) -> bool {
    if a == b || a >= drawn.nodes.len() || b >= drawn.nodes.len() {
        return false;
    }
    let (na, nb) = (&drawn.nodes[a], &drawn.nodes[b]);
    !na.shared && !nb.shared && na.account_id == nb.account_id
}

/// A payment touching a node: its arrow in or out (`paymentsAt`,
/// :607-614).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Touch {
    txn: i64,
    on: NaiveDate,
    arrives: bool,
}

fn touches(drawn: &Drawn, node: usize) -> Vec<Touch> {
    let mut out = Vec::new();
    for arrow in &drawn.arrows {
        let (txn, on) = (arrow.raw.txn_id, arrow.raw.occurred_on);
        if arrow.to == node {
            out.push(Touch {
                txn,
                on,
                arrives: true,
            });
        }
        if arrow.from == node {
            out.push(Touch {
                txn,
                on,
                arrives: false,
            });
        }
    }
    out
}

/// What `link.create` is sent: the payment the money came by, then the
/// one it went on by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    pub from_txn: i64,
    pub to_txn: i64,
}

impl Pair {
    pub fn params(self) -> serde_json::Value {
        serde_json::json!({ "from_txn": self.from_txn, "to_txn": self.to_txn })
    }
}

/// Why two visits give no pair to link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoPair {
    /// No two payments: the QML sent nothing and said nothing (:625, :640).
    None,
    /// Every arrival paired with a departure would link a payment to one
    /// made before it. The closest such pair: the day the money arrives and
    /// the day it leaves.
    Backwards { arrives: NaiveDate, leaves: NaiveDate },
}

/// The two payments to link when visit `a` is dropped on visit `b`
/// (`linkPair`, :603-630): one that arrived at the account and one that
/// left it, closest in time, so that the link says what a chain says, the
/// money came here and then went on; failing such a pair, the two closest
/// in time, the older first. The QML scored each pair as 0 for an arrival
/// and a departure and 100000 for two of a kind, plus the days between
/// them, and took the first of the lowest.
///
/// A link runs forward in time (Sophie's pick, 11/12/2026): a pair whose
/// money would arrive after the day it leaves is not linked, and the core
/// refuses one too (`link::create`). Two of a kind are linked the older
/// first, which is always forward, and only when the two visits have no
/// arrival and departure to pair at all, as the QML linked them: where
/// every such pair runs backwards, nothing is linked, and the closest of
/// them says why, rather than two arrivals or two departures being linked
/// in their place (Sophie's answer, 11/12/2026).
pub fn link_pair(drawn: &Drawn, a: usize, b: usize) -> Result<Pair, NoPair> {
    let (at_a, at_b) = (touches(drawn, a), touches(drawn, b));
    let mut best: Option<(i64, Pair)> = None;
    let mut backwards: Option<(i64, NaiveDate, NaiveDate)> = None;
    // Whether an arrival and a departure pair forward.
    let mut onward = false;
    for p in &at_a {
        for q in &at_b {
            if p.txn == q.txn {
                continue;
            }
            let days = (p.on - q.on).num_days().abs();
            let score = if p.arrives != q.arrives { 0 } else { 100_000 } + days;
            let (from, to) = if p.arrives && !q.arrives {
                (p, q)
            } else if !p.arrives && q.arrives {
                (q, p)
            } else if p.on <= q.on {
                (p, q)
            } else {
                (q, p)
            };
            if from.on > to.on {
                if backwards.is_none_or(|(least, _, _)| score < least) {
                    backwards = Some((score, from.on, to.on));
                }
                continue;
            }
            onward = onward || p.arrives != q.arrives;
            if best.is_none_or(|(least, _)| score < least) {
                best = Some((
                    score,
                    Pair {
                        from_txn: from.txn,
                        to_txn: to.txn,
                    },
                ));
            }
        }
    }
    match (best, backwards) {
        (Some((_, pair)), None) => Ok(pair),
        (Some((_, pair)), Some(_)) if onward => Ok(pair),
        (_, Some((_, arrives, leaves))) => Err(NoPair::Backwards { arrives, leaves }),
        (None, None) => Err(NoPair::None),
    }
}

/// What dropping visit `dragged` on node `target` comes to (:975-989).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dropped {
    /// Nothing: no drop, or no two payments to link.
    Nothing,
    /// These two payments are linked.
    Link(Pair),
    /// Nothing is linked, for this reason, which the tab says.
    Refused(String),
}

/// What a drop of `dragged` on `target` does: links the pair
/// [`link_pair`] gives when the two can be fused, and otherwise says why
/// not, in the QML's words (:978-988) or, for a pair that would run
/// backwards, in the tab's.
pub fn dropped(drawn: &Drawn, dragged: usize, target: usize) -> Dropped {
    if dragged == target || dragged >= drawn.nodes.len() || target >= drawn.nodes.len() {
        return Dropped::Nothing;
    }
    let (from, onto) = (&drawn.nodes[dragged], &drawn.nodes[target]);
    if can_fuse(drawn, dragged, target) {
        return match link_pair(drawn, dragged, target) {
            Ok(pair) => Dropped::Link(pair),
            Err(NoPair::None) => Dropped::Nothing,
            Err(NoPair::Backwards { arrives, leaves }) => Dropped::Refused(format!(
                "these visits cannot be one: the money arrives at {} on {}, after it leaves on {}, \
                 and a link runs forward in time",
                onto.account,
                dmy(arrives),
                dmy(leaves)
            )),
        };
    }
    if onto.shared || from.shared {
        let shared = if onto.shared { onto } else { from };
        return Dropped::Refused(if shared.group == Group::Ends {
            format!(
                "that {} node is where chains start and end: right-click the arrow and split its \
                 start or end first",
                shared.account
            )
        } else {
            format!(
                "only visits can be joined: {} is a shared {} node",
                shared.account, shared.kind
            )
        });
    }
    Dropped::Refused(format!(
        "these are visits to different accounts ({} and {}) and cannot be one",
        from.account, onto.account
    ))
}

/// How big a node is drawn: as its traffic, 7 and 3 for each arrow in or
/// out, up to 44 (`radiusOf`, :148-152).
pub fn radius(node: &Node) -> f64 {
    (7.0 + 3.0 * (node.inbound + node.outbound) as f64).min(44.0)
}

/// What a node is, in the card and the side box (`kindWord`, :666-672).
pub fn kind_word(node: &Node) -> String {
    match node.group {
        Group::Ends => {
            let what = if node.inbound > 0 && node.outbound > 0 {
                "start and end"
            } else if node.outbound > 0 {
                "start"
            } else {
                "end"
            };
            format!("where chains {what}, {} account", node.kind)
        }
        Group::Kind => format!("{} account", node.kind),
        Group::Visit => format!("visit to {} account", node.kind),
    }
}

/// The card's second line for a node (:1109-1110).
pub fn node_card(node: &Node) -> String {
    format!(
        "{} · {} in, {} out",
        kind_word(node),
        node.inbound,
        node.outbound
    )
}

/// The side box's line under a node's name (:1176-1180).
pub fn node_line(node: &Node) -> String {
    format!(
        "{}, {} · {} in, {} out",
        kind_word(node),
        node.currency,
        node.inbound,
        node.outbound
    )
}

/// The caption under a node's name (:895-902): for a node of starts and
/// ends, how many chains start and end there, its arrows out and in; for a
/// visit of several payments, how many.
pub fn caption(node: &Node) -> String {
    match node.group {
        Group::Ends => {
            let mut said = String::new();
            if node.outbound > 0 {
                said.push_str(&format!("{} start", node.outbound));
            }
            if node.inbound > 0 && node.outbound > 0 {
                said.push_str(" · ");
            }
            if node.inbound > 0 {
                said.push_str(&format!("{} end", node.inbound));
            }
            said.push_str(" here");
            said
        }
        _ if !node.shared && node.txn_ids.len() > 1 => {
            format!("{} payments", node.txn_ids.len())
        }
        _ => String::new(),
    }
}

/// What moved along an arrow, and what it turned into (`edgeAmount`,
/// :658-662).
pub fn amount(arrow: &Arrow, scales: &Scales) -> String {
    let raw = &arrow.raw;
    let head = scales.format_with(raw.amount_minor, &raw.currency);
    match (&raw.to_currency, raw.to_minor) {
        (Some(code), Some(minor)) => format!("{head} → {}", scales.format_with(minor, code)),
        _ => head,
    }
}

/// From which account to which (`edgeRoute`, :663-665).
pub fn route(drawn: &Drawn, arrow: &Arrow) -> String {
    format!(
        "{} → {}",
        drawn.nodes[arrow.from].account, drawn.nodes[arrow.to].account
    )
}

/// How many links a payment has, after the QML's chain sign (:1306-1308).
pub fn links_words(links: i64) -> String {
    format!("{links} link{}", if links == 1 { "" } else { "s" })
}

/// A payment through a node, in the side box (`nodePayments`, :673-683).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Through {
    pub txn_id: i64,
    pub occurred_on: NaiveDate,
    pub description: String,
    pub amount: String,
    pub route: String,
    /// It leaves the node, where the others arrive.
    pub leaves: bool,
}

/// The payments through node `node`, one for each arrow in or out, by date
/// and then by id.
pub fn through(drawn: &Drawn, node: usize, scales: &Scales) -> Vec<Through> {
    let mut rows: Vec<Through> = drawn
        .arrows
        .iter()
        .filter(|arrow| arrow.from == node || arrow.to == node)
        .map(|arrow| Through {
            txn_id: arrow.raw.txn_id,
            occurred_on: arrow.raw.occurred_on,
            description: arrow.raw.description.clone(),
            amount: amount(arrow, scales),
            route: route(drawn, arrow),
            leaves: arrow.from == node,
        })
        .collect();
    rows.sort_by_key(|row| (row.occurred_on, row.txn_id));
    rows
}

/// The links that hold a fused visit together: both their payments among
/// the node's (`nodeLinks`, :684-688).
pub fn holding(drawn: &Drawn, node: usize) -> Vec<&GraphLink> {
    let ids = &drawn.nodes[node].txn_ids;
    drawn
        .links
        .iter()
        .filter(|link| ids.contains(&link.from_txn) && ids.contains(&link.to_txn))
        .collect()
}

/// A link in the side box: the two payments and its note (:1250-1251).
pub fn link_words(link: &GraphLink) -> String {
    match &link.note {
        Some(note) if !note.is_empty() => {
            format!("#{} → #{}  {note}", link.from_txn, link.to_txn)
        }
        _ => format!("#{} → #{}", link.from_txn, link.to_txn),
    }
}

/// The side box's words under a visit that no link holds (:1272-1285).
pub fn one_visit(node: &Node) -> String {
    format!(
        "One visit, one payment. Drag it onto another visit to {} to say they were the same stop.",
        node.account
    )
}

/// The side box's words under an arrow (:1319-1320).
pub const EACH_END: &str = "Each end is one visit to that account. To make this payment part of \
                            a chain, drag one of its ends onto the visit the chain already passes \
                            through.";

/// What the tab says how to use it with: shorter than the QML's, "drag a
/// visit onto another visit to the same account to link · right-click an
/// arrow to split its start or end · wheel zooms · double-click fits"
/// (:724), which was cut at the window's first size, so that it shows
/// whole there, "double-click fits" included (Sophie's answer,
/// 11/12/2026). A visit dropped on one to another account says why it
/// cannot be one with it ([`dropped`]).
pub const HINT: &str = "drag a visit onto another to link · right-click an arrow to split · wheel \
                        zooms · double-click fits";

/// What the picture says when there is nothing to draw (:786).
pub const NOTHING: &str = "no payments in this window";

/// How many payments are drawn, of how many, since when (:714-715).
pub fn counted(shown: i64, total: i64, since: Option<NaiveDate>) -> String {
    match since {
        Some(day) => format!("{shown} of {total} payments  since {}", dmy(day)),
        None => format!("{shown} of {total} payments"),
    }
}

/// What a node is drawn in, by its account's kind (`colourOf`,
/// :157-164): the view gives each its token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Income,
    Expense,
    Liability,
    Other,
}

pub fn tone(node: &Node) -> Tone {
    match node.kind.as_str() {
        "income" => Tone::Income,
        "expense" => Tone::Expense,
        "liability" => Tone::Liability,
        _ => Tone::Other,
    }
}
