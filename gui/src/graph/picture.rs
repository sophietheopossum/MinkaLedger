//! Everything the graph tab holds of its picture, and what the pointer
//! does to it, as data: the core's answer, the visits split, what is
//! drawn, the simulation, the pan and zoom, what is chosen, what the
//! pointer is over, and a drag, a pan or a right-click's menu in progress
//! (GraphPanel.qml:61-112, :132-145, :913-1018). The view feeds it the
//! pointer in the canvas's logical pixels and draws what it holds; a drop
//! that links comes back from [`Picture::released`] for the view to send.
//!
//! What is chosen is kept by what it is, a node by its place and an arrow
//! by its payment and accounts, so that the side box goes on describing
//! the same thing after the book is asked again, where the QML kept the
//! arrow chosen by its index and could then describe another payment.

use super::layout::{
    DRAG_WARMTH, DROP_WARMTH, RELOAD_WARMTH, SHAKE_WARMTH, Sim, Size, placed, step,
};
use super::model::{
    ArrowKey, Drawn, Dropped, Place, Side, SideState, Splits, collapse, dropped, places, side_state,
    toggled,
};
use super::shape::{Viewport, ZOOM_STEP, arrow_at, curve, node_at};
use crate::model::reply::Graph;

/// What is chosen, which the side box describes (`selectedNode`,
/// `selectedEdge`, :100-101).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    Node(Place),
    Arrow(ArrowKey),
}

/// Which button a press is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Primary,
    Secondary,
}

/// The menu a right-click on an arrow opens: the arrow, and the canvas's
/// point it was opened at (`menuEdge`, `menuX`, `menuY`, :75-78).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Menu {
    pub arrow: usize,
    pub at: (f64, f64),
}

/// How far a press has to move, across and down together, to be a drag
/// or a pan rather than a click (:950, :957).
pub const MOVED: f64 = 3.0;

/// A press in progress: a node held, or the canvas panned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    None,
    Node(usize),
    Pan,
}

/// The tab's picture.
#[derive(Clone, Debug)]
pub struct Picture {
    /// The core's answer it was drawn from (`rawNodes`, `rawEdges`, :64-65).
    graph: Graph,
    /// The visits pulled out of their account's starts and ends.
    splits: Splits,
    /// What is drawn.
    drawn: Drawn,
    /// Where each node is.
    sim: Sim,
    /// The pan and zoom.
    view: Viewport,
    /// The canvas.
    size: Size,
    chosen: Option<Chosen>,
    /// Where what is chosen is drawn, by its index now: worked out when it
    /// is chosen and when what is drawn is worked out again, and not each
    /// time a node or an arrow asks whether it is the one.
    chosen_at: Option<usize>,
    /// The node and the arrow under the pointer (:98-99).
    hover_node: Option<usize>,
    hover_arrow: Option<usize>,
    menu: Option<Menu>,
    held: Held,
    /// The node under a dragged visit, which it would be dropped on
    /// (`dropTarget`, :103).
    target: Option<usize>,
    pressed_at: (f64, f64),
    last: (f64, f64),
    moved: bool,
    /// Whether the picture is to be fitted once it has taken shape
    /// (`settleThenFit`, :323-324, :430-434).
    fit_due: bool,
    /// How many times what is drawn has been worked out, so that what is
    /// worked out from it is worked out again only when it changed.
    generation: u64,
}

impl Picture {
    /// An empty picture in a canvas of `size`.
    pub fn new(size: Size) -> Picture {
        Picture {
            graph: Graph::default(),
            splits: Splits::default(),
            drawn: Drawn::default(),
            sim: Sim::default(),
            view: Viewport::default(),
            size,
            chosen: None,
            chosen_at: None,
            hover_node: None,
            hover_arrow: None,
            menu: None,
            held: Held::None,
            target: None,
            pressed_at: (0.0, 0.0),
            last: (0.0, 0.0),
            moved: false,
            fit_due: false,
            generation: 0,
        }
    }

    /// How many times what is drawn has been worked out: it changes when
    /// the book is asked again, a visit is split or rejoined, and on a
    /// shake, and at no other time.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn drawn(&self) -> &Drawn {
        &self.drawn
    }

    pub fn sim(&self) -> &Sim {
        &self.sim
    }

    pub fn view(&self) -> &Viewport {
        &self.view
    }

    pub fn size(&self) -> Size {
        self.size
    }

    /// What the core answered, drawn: every node of the same place where it
    /// was, a new one beside what it is joined to, what was chosen still
    /// chosen if it is still drawn, and the simulation warmed (`load`,
    /// `rebuild`, :132-145, :255-326). The splits stay.
    pub fn load(&mut self, graph: Graph) {
        self.graph = graph;
        self.rebuild();
    }

    /// What is drawn worked out again from the core's answer and the
    /// splits (:255-326).
    fn rebuild(&mut self) {
        let was = self.chosen_node().map(|i| places(&self.drawn.nodes[i]));
        let drawn = collapse(&self.graph, &self.splits);
        self.sim = placed(Some((&self.drawn, &self.sim)), &drawn, self.size, &self.view);
        self.drawn = drawn;
        self.generation += 1;
        self.settle_pointer(was);
        self.sim.warm(RELOAD_WARMTH);
        if self.view.untouched() && !self.drawn.nodes.is_empty() {
            self.fit_due = true;
        }
    }

    /// What the pointer was over goes with the nodes and arrows it was over
    /// by index (:307-314), and so does a drag or a menu in progress, whose
    /// node or arrow is no longer that index. A visit chosen whose payment
    /// it was chosen by has left it, unlinked, stays chosen by another of
    /// those it held, `was`, if one is still a visit's. What is chosen is
    /// let go when it is no longer drawn.
    fn settle_pointer(&mut self, was: Option<Vec<Place>>) {
        self.hover_node = None;
        self.hover_arrow = None;
        self.target = None;
        self.menu = None;
        if self.held != Held::Pan {
            self.held = Held::None;
        }
        self.chosen_at = self.found();
        if self.chosen_at.is_none() {
            let still = was.and_then(|was| {
                self.drawn
                    .nodes
                    .iter()
                    .map(places)
                    .find(|now| was.iter().any(|place| now.contains(place)))
            });
            self.choose(still.and_then(|now| now.first().copied()).map(Chosen::Node));
        }
    }

    /// "shake": every node placed again from nothing, fully warm
    /// (`relayout`, :328-333).
    pub fn shake(&mut self) {
        self.drawn = Drawn::default();
        self.chosen_at = None;
        self.sim = Sim::default();
        self.rebuild();
        self.sim.warm(SHAKE_WARMTH);
    }

    /// The menu's item for `side` of arrow `arrow`: pulled out of its
    /// account's starts and ends, or put back, and drawn again; nothing
    /// when that end can be neither (`toggleSplit`, :198-209, :1068-1073).
    /// The menu closes.
    pub fn toggle_split(&mut self, arrow: usize, side: Side) {
        self.menu = None;
        let Some(a) = self.drawn.arrows.get(arrow) else {
            return;
        };
        if !side_state(&self.graph, &self.splits, a, side).can() {
            return;
        }
        self.splits = toggled(&self.graph, &self.splits, a, side);
        self.rebuild();
    }

    /// What the menu says it can do to `side` of `arrow`.
    pub fn side_state(&self, arrow: usize, side: Side) -> Option<SideState> {
        let a = self.drawn.arrows.get(arrow)?;
        Some(side_state(&self.graph, &self.splits, a, side))
    }

    /// One step of the simulation, while it is warm. The visit a held
    /// visit is over, which it would be dropped on, is held still as the
    /// held one is: it stays under the pointer, and the drop links what she
    /// sees there (Sophie's answer, 11/12/2026), where the QML's held visit
    /// pushed it away. It is let go as the pointer leaves it, and on the
    /// drop, a press called off and a picture drawn again, which each leave
    /// no visit to drop on. The rest of the picture steps as ever.
    pub fn step(&mut self) {
        if self.sim.settled() {
            return;
        }
        let target = self.dragged().and(self.target);
        if let Some(target) = target {
            self.sim.held[target] = true;
        }
        step(&mut self.sim, &self.drawn, self.size);
        if let Some(target) = target {
            self.sim.held[target] = false;
        }
    }

    /// Whether it has come to rest.
    pub fn settled(&self) -> bool {
        self.sim.settled()
    }

    /// The whole picture in the canvas (`fit`, :446-459): "fit", a double
    /// click, the side box opening or closing, and a moment after a new
    /// picture.
    pub fn fit(&mut self) {
        self.fit_due = false;
        self.view = self.view.fitted(&self.sim.at, self.size);
    }

    /// Whether a new picture waits to be fitted ([`super::layout::FIT_AFTER`]
    /// after it was drawn): the view fits it then, unless it was panned or
    /// zoomed meanwhile.
    pub fn fit_due(&self) -> bool {
        self.fit_due
    }

    /// The canvas is now `size`: home moves with it.
    pub fn resize(&mut self, size: Size) {
        self.size = size;
    }

    /// A notch of the wheel at the canvas's point `(x, y)`, zooming in
    /// when `closer` (:1014-1016).
    pub fn wheel(&mut self, x: f64, y: f64, closer: bool) {
        let factor = if closer { ZOOM_STEP } else { 1.0 / ZOOM_STEP };
        self.zoom_at(x, y, factor);
    }

    /// Zoomed by `factor` about the canvas's point `(x, y)`, as a pinch
    /// does.
    pub fn zoom_at(&mut self, x: f64, y: f64, factor: f64) {
        self.fit_due = false;
        self.view = self.view.zoomed_at(x, y, factor);
    }

    /// The node under the canvas's point `(x, y)`.
    pub fn node_at(&self, x: f64, y: f64) -> Option<usize> {
        node_at(&self.sim.at, &self.view, x, y, None)
    }

    /// The arrow under it, when no node is.
    pub fn arrow_at(&self, x: f64, y: f64) -> Option<usize> {
        if self.node_at(x, y).is_some() {
            return None;
        }
        arrow_at(&self.drawn, &self.sim.at, &self.view, x, y)
    }

    /// A press at the canvas's point `(x, y)`, the `clicks`th in a row
    /// (:923-944, :1017). The secondary button on an arrow, not on a node,
    /// opens the menu there. The primary holds the node under it, or else
    /// starts to pan; a second press in a row fits the picture instead.
    /// Any press closes the menu.
    pub fn press(&mut self, button: Button, x: f64, y: f64, clicks: u32) {
        self.menu = None;
        if button == Button::Secondary {
            if let Some(arrow) = self.arrow_at(x, y) {
                self.menu = Some(Menu { arrow, at: (x, y) });
            }
            return;
        }
        if clicks >= 2 {
            self.held = Held::None;
            self.fit();
            return;
        }
        self.pressed_at = (x, y);
        self.last = (x, y);
        self.moved = false;
        match node_at(&self.sim.at, &self.view, x, y, None) {
            Some(i) => {
                self.held = Held::Node(i);
                self.sim.held[i] = true;
            }
            None => self.held = Held::Pan,
        }
    }

    /// The pointer moved to the canvas's point `(x, y)` (:945-969): a held
    /// node follows it, and once it has gone [`MOVED`] from where it was
    /// pressed, the node under it is where it would be dropped, while the
    /// pointer is in the canvas, where the QML's took one beyond its edge
    /// too (:951); a pan moves the picture; otherwise what is under it is
    /// what it is over. Whether anything drawn changed: a move from nothing
    /// to nothing changes nothing, as the QML painted again only when what
    /// the pointer was over changed (:959-965).
    pub fn moved(&mut self, x: f64, y: f64) -> bool {
        let went = (x - self.pressed_at.0).abs() + (y - self.pressed_at.1).abs() > MOVED;
        let changed = match self.held {
            Held::Node(i) => {
                let (wx, wy) = self.view.to_world(x, y);
                self.sim.at.x[i] = wx;
                self.sim.at.y[i] = wy;
                self.moved = self.moved || went;
                self.target = if self.moved && self.inside(x, y) {
                    node_at(&self.sim.at, &self.view, x, y, Some(i))
                } else {
                    None
                };
                self.sim.warm(DRAG_WARMTH);
                true
            }
            Held::Pan => {
                self.view = self.view.panned(x - self.last.0, y - self.last.1);
                self.fit_due = false;
                self.moved = self.moved || went;
                true
            }
            Held::None => {
                let over = (self.node_at(x, y), self.arrow_at(x, y));
                let changed = over != (self.hover_node, self.hover_arrow);
                (self.hover_node, self.hover_arrow) = over;
                changed
            }
        };
        self.last = (x, y);
        changed
    }

    /// Whether the canvas's point `(x, y)` is in the canvas: a press keeps
    /// the pointer wherever it goes, and a visit there, past an edge, is
    /// not drawn to be dropped on.
    fn inside(&self, x: f64, y: f64) -> bool {
        (0.0..self.size.width).contains(&x) && (0.0..self.size.height).contains(&y)
    }

    /// The press ended at the canvas's point `(x, y)` (:970-1006). A node
    /// that moved is dropped where it is, which may link two payments; one
    /// that did not is chosen, or no longer chosen. A pan that did not
    /// move chooses the arrow under it, or none, or no longer the one
    /// chosen.
    pub fn released(&mut self, x: f64, y: f64) -> Dropped {
        let mut outcome = Dropped::Nothing;
        match self.held {
            Held::Node(i) => {
                self.sim.held[i] = false;
                if self.moved {
                    if let Some(target) = self.target {
                        outcome = dropped(&self.drawn, i, target);
                    }
                } else {
                    let place = places(&self.drawn.nodes[i]).first().copied();
                    let again = self.chosen_node() == Some(i);
                    self.choose(if again { None } else { place.map(Chosen::Node) });
                }
                self.target = None;
                self.sim.warm(DROP_WARMTH);
            }
            Held::Pan => {
                if !self.moved {
                    let under = arrow_at(&self.drawn, &self.sim.at, &self.view, x, y);
                    self.choose(match under {
                        Some(k) if Some(k) != self.chosen_arrow() => {
                            Some(Chosen::Arrow(ArrowKey::of(&self.drawn, k)))
                        }
                        _ => None,
                    });
                }
            }
            Held::None => {}
        }
        self.held = Held::None;
        outcome
    }

    /// The press ended without its release: the window lost the keyboard
    /// in the middle of it, and the release the toolkit then gives is not
    /// one. A visit held is let go where it is and links nothing, a pan
    /// stops, and nothing is chosen, where the QML's MouseArea was
    /// cancelled, not released, and linked nothing.
    pub fn call_off(&mut self) {
        if let Held::Node(i) = self.held {
            self.sim.held[i] = false;
            self.sim.warm(DROP_WARMTH);
        }
        self.target = None;
        self.held = Held::None;
    }

    /// The pointer left the canvas: it is over nothing, unless a press is
    /// in progress (:1007-1013).
    pub fn left(&mut self) {
        if self.held == Held::None {
            self.hover_node = None;
            self.hover_arrow = None;
        }
    }

    /// The side box's "close": nothing is chosen (:1166).
    pub fn close_side(&mut self) {
        self.choose(None);
    }

    /// What is chosen, by what it is.
    pub fn chosen(&self) -> Option<Chosen> {
        self.chosen
    }

    fn chosen_index(&self) -> Option<usize> {
        self.chosen_at
    }

    /// `chosen` is chosen, and where it is drawn is worked out.
    fn choose(&mut self, chosen: Option<Chosen>) {
        self.chosen = chosen;
        self.chosen_at = self.found();
    }

    /// Where what is chosen is drawn now, looked for.
    fn found(&self) -> Option<usize> {
        match self.chosen? {
            Chosen::Node(place) => self
                .drawn
                .nodes
                .iter()
                .position(|node| places(node).contains(&place)),
            Chosen::Arrow(key) => key.find(&self.drawn),
        }
    }

    /// The node chosen, by its index now.
    pub fn chosen_node(&self) -> Option<usize> {
        match self.chosen? {
            Chosen::Node(_) => self.chosen_index(),
            Chosen::Arrow(_) => None,
        }
    }

    /// The arrow chosen, by its index now.
    pub fn chosen_arrow(&self) -> Option<usize> {
        match self.chosen? {
            Chosen::Arrow(_) => self.chosen_index(),
            Chosen::Node(_) => None,
        }
    }

    /// Whether the side box shows (`sideOpen`, :112).
    pub fn side_open(&self) -> bool {
        self.chosen_index().is_some()
    }

    /// The node under the pointer.
    pub fn hover_node(&self) -> Option<usize> {
        self.hover_node
    }

    /// The arrow under the pointer.
    pub fn hover_arrow(&self) -> Option<usize> {
        self.hover_arrow
    }

    /// The arrow drawn last and brightest, with dots running along it: the
    /// one under the pointer, else the one chosen (:808).
    pub fn hot(&self) -> Option<usize> {
        self.hover_arrow.or_else(|| self.chosen_arrow())
    }

    /// The node being dragged.
    pub fn dragged(&self) -> Option<usize> {
        match self.held {
            Held::Node(i) => Some(i),
            _ => None,
        }
    }

    /// Whether the canvas is being panned.
    pub fn panning(&self) -> bool {
        self.held == Held::Pan
    }

    /// The node a dragged visit is over, and whether dropping it there
    /// would link (:863, :869): the QML asked only whether the two could
    /// be fused, and a pair that would run backwards is refused as well.
    pub fn target(&self) -> Option<(usize, bool)> {
        let dragged = self.dragged()?;
        let target = self.target?;
        let links = matches!(dropped(&self.drawn, dragged, target), Dropped::Link(_));
        Some((target, links))
    }

    /// Whether node `i` is drawn lit: under the pointer, chosen or dragged
    /// (:862).
    pub fn lit(&self, i: usize) -> bool {
        self.hover_node == Some(i) || self.chosen_node() == Some(i) || self.dragged() == Some(i)
    }

    /// The menu open, if one is (:1024).
    pub fn menu(&self) -> Option<Menu> {
        self.menu.filter(|menu| menu.arrow < self.drawn.arrows.len())
    }

    /// The menu is closed without a choice.
    pub fn close_menu(&mut self) {
        self.menu = None;
    }

    /// How an arrow is coloured (`edgeColour`, :768-775).
    pub fn arrow_tone(&self, k: usize) -> ArrowTone {
        let arrow = &self.drawn.arrows[k];
        let touches = |node: Option<usize>| node.is_some_and(|n| arrow.from == n || arrow.to == n);
        if self.chosen_arrow() == Some(k) {
            ArrowTone::Chosen
        } else if self.hot() == Some(k) {
            ArrowTone::Hot
        } else if touches(self.hover_node) || touches(self.chosen_node()) {
            ArrowTone::Near
        } else if arrow.converts() {
            ArrowTone::Converts
        } else {
            ArrowTone::Plain
        }
    }

    /// Where node `i` is on the screen, in the canvas's logical pixels.
    pub fn on_screen(&self, i: usize) -> (f64, f64) {
        self.view.to_screen(self.sim.at.x[i], self.sim.at.y[i])
    }

    /// Where on the screen, in the canvas's logical pixels, a click finds
    /// arrow `k`: the point of it nearest its middle that no node and no
    /// nearer arrow covers, where a test or a picture points at it.
    pub fn on_arrow(&self, k: usize) -> Option<(f64, f64)> {
        let arrow = self.drawn.arrows.get(k)?;
        let c = curve(&self.sim.at, arrow.from, arrow.to, self.drawn.bends[k]);
        (0..=20)
            .map(|n| 0.5 + if n % 2 == 0 { 1.0 } else { -1.0 } * f64::from(n / 2 + n % 2) / 42.0)
            .map(|t| {
                let (x, y) = c.along(t);
                self.view.to_screen(x, y)
            })
            .find(|&(x, y)| self.arrow_at(x, y) == Some(k))
    }

    /// Node `i` put at the world's point `(x, y)`, still: for a test.
    #[cfg(test)]
    pub fn put(&mut self, i: usize, x: f64, y: f64) {
        self.sim.at.x[i] = x;
        self.sim.at.y[i] = y;
        self.sim.vx[i] = 0.0;
        self.sim.vy[i] = 0.0;
    }

    /// The simulation cooled to rest at once: for a test.
    #[cfg(test)]
    pub fn rest(&mut self) {
        self.sim.alpha = 0.0;
    }

    /// The view set as it is given: for a test.
    #[cfg(test)]
    pub fn set_view(&mut self, view: Viewport) {
        self.view = view;
        self.fit_due = false;
    }
}

/// How an arrow is coloured (:768-775): the hot one in `purple`, one of
/// the node under the pointer or chosen in `textMuted`, a conversion in
/// `warnAmber`, the rest in `line`. The view gives each its token. The
/// arrow chosen is a tone of its own, `red`, where the QML drew it hot:
/// red marks what is chosen (Sophie's pick, 28/11/2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowTone {
    Chosen,
    Hot,
    Near,
    Converts,
    Plain,
}
