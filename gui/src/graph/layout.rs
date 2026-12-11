//! Where the graph's nodes are: a spring simulation with a bias, not a
//! time axis (Sophie's pick, 4/9/2026), ported from GraphPanel.qml's
//! `rebuild` and `step` (:255-333, :335-421) with its constants as they
//! are, each with its line. Springs along the arrows, a push between every
//! two nodes, a pull toward home for the shared nodes, income leftwards and
//! expense rightwards, and a weak one toward the middle for the rest;
//! cooled by `alpha`, which a reload, a drag and a shake warm up again, so
//! the picture moves when there is a reason to and then stops.
//!
//! One step is the QML's one tick, 16 ms apart ([`TICK`]), and nothing in
//! it is random: the same nodes, arrows and positions give the same
//! positions after it. Positions are in the world (`shape`), in which the
//! canvas's middle is home before any pan or zoom.

use super::model::{Drawn, Group, Node, Place, in_loop, loose, places, radius};
use super::shape::Viewport;
use std::collections::HashMap;
use std::time::Duration;

/// The canvas the picture is drawn in, in logical pixels: where home is,
/// and what fitting fits into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// Each node's middle and radius, by its index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Positions {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub r: Vec<f64>,
}

/// The simulation: where each node is and how it moves, which node is held
/// by the pointer, and how warm it is (`sim`, `alpha`, `tick`, :84-90).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sim {
    pub at: Positions,
    pub vx: Vec<f64>,
    pub vy: Vec<f64>,
    pub held: Vec<bool>,
    pub alpha: f64,
    /// How many steps it has taken.
    pub ticks: u64,
}

/// How far apart its steps are (:423-427).
pub const TICK: Duration = Duration::from_millis(16);
/// It steps while warmer than this (:426).
pub const SETTLED: f64 = 0.01;
/// What each step leaves of the warmth (:419).
pub const COOLING: f64 = 0.975;
/// How warm a reload leaves it at least (:322), a shake (:332), a drag as
/// it moves (:952) and a drop (:996).
pub const RELOAD_WARMTH: f64 = 0.6;
pub const SHAKE_WARMTH: f64 = 1.0;
pub const DRAG_WARMTH: f64 = 0.15;
pub const DROP_WARMTH: f64 = 0.1;
/// How long after a new picture it is fitted (:430-434).
pub const FIT_AFTER: Duration = Duration::from_millis(900);

/// The golden angle, on which nodes with nothing placed to start beside
/// are put round the middle, so that no two are on one ray (:290).
const GOLDEN: f64 = 2.399963;

/// Where a shared node wants to be across the canvas: income at 0.08 of
/// its width, expense at 0.92, the rest in the middle (`homeX`, :165-171).
pub fn home_x(node: &Node, width: f64) -> f64 {
    match node.kind.as_str() {
        "income" => width * 0.08,
        "expense" => width * 0.92,
        _ => width * 0.5,
    }
}

impl Sim {
    /// The number of nodes.
    pub fn len(&self) -> usize {
        self.at.x.len()
    }

    /// Whether it has come to rest: it does not step again until something
    /// warms it (:426).
    pub fn settled(&self) -> bool {
        self.alpha <= SETTLED
    }

    /// At least `warmth` warm.
    pub fn warm(&mut self, warmth: f64) {
        self.alpha = self.alpha.max(warmth);
    }
}

/// The simulation for `drawn` in a canvas of `size` under `view`, each node
/// where the node of the same place was in `before`, of `was`
/// (`rebuild`, :255-306). A node with no place before starts beside the
/// first node it has an arrow to that has one, on the side facing the
/// middle of the canvas, so that a visit split out of a node at the edge
/// is born on the screen; failing that, on a spiral round the middle, a
/// shared node at its home side. Nothing is born on another, and the
/// springs have a way to pull. Every node starts still, none is held, and
/// it is as warm as `was` was.
pub fn placed(was: Option<(&Drawn, &Sim)>, drawn: &Drawn, size: Size, view: &Viewport) -> Sim {
    let mut old: HashMap<Place, (f64, f64)> = HashMap::new();
    if let Some((before, sim)) = was {
        for (i, node) in before.nodes.iter().enumerate().take(sim.len()) {
            for place in places(node) {
                old.insert(place, (sim.at.x[i], sim.at.y[i]));
            }
        }
    }
    let n = drawn.nodes.len();
    let mut at = Positions {
        x: Vec::with_capacity(n),
        y: Vec::with_capacity(n),
        r: Vec::with_capacity(n),
    };
    let mut done = Vec::with_capacity(n);
    for node in &drawn.nodes {
        let kept = places(node).iter().find_map(|place| old.get(place).copied());
        done.push(kept.is_some());
        let (x, y) = kept.unwrap_or((0.0, 0.0));
        at.x.push(x);
        at.y.push(y);
        at.r.push(radius(node));
    }
    let (cx, cy) = (size.width / 2.0, size.height / 2.0);
    let mut k = 0_usize;
    for i in 0..n {
        if done[i] {
            continue;
        }
        let near = drawn.arrows.iter().find_map(|arrow| {
            if arrow.from == i && done[arrow.to] {
                Some(arrow.to)
            } else if arrow.to == i && done[arrow.from] {
                Some(arrow.from)
            } else {
                None
            }
        });
        let angle = k as f64 * GOLDEN;
        let spread = 12.0 * ((k + 1) as f64).sqrt();
        if let Some(near) = near {
            let (wx, wy) = view.to_world(cx, cy);
            let turn = if k % 2 == 1 { 0.5 } else { -0.5 };
            let inward = (wy - at.y[near]).atan2(wx - at.x[near]) + turn;
            at.x[i] = at.x[near] + inward.cos() * (at.r[near] + 60.0);
            at.y[i] = at.y[near] + inward.sin() * (at.r[near] + 60.0);
        } else {
            let node = &drawn.nodes[i];
            let hx = if node.shared {
                home_x(node, size.width)
            } else {
                cx
            };
            let wide = if node.shared { 0.4 } else { 1.0 };
            at.x[i] = hx + angle.cos() * spread * wide;
            at.y[i] = cy + angle.sin() * spread;
        }
        done[i] = true;
        k += 1;
    }
    Sim {
        at,
        vx: vec![0.0; n],
        vy: vec![0.0; n],
        held: vec![false; n],
        alpha: was.map_or(0.0, |(_, sim)| sim.alpha),
        ticks: was.map_or(0, |(_, sim)| sim.ticks),
    }
}

/// One step of the simulation of `drawn` in a canvas of `size` (`step`,
/// :335-421). Nothing moves with no nodes, and it does not cool.
pub fn step(sim: &mut Sim, drawn: &Drawn, size: Size) {
    let n = sim.len();
    if n == 0 {
        return;
    }
    let a = sim.alpha;
    let (x, y, r) = (&sim.at.x, &sim.at.y, &sim.at.r);
    let mut fx = vec![0.0_f64; n];
    let mut fy = vec![0.0_f64; n];
    // Every two push each other apart, strongly enough that unrelated nodes
    // keep clear of each other; the springs are long to match, so a chain
    // is not pulled taut across the gap (:344-356).
    for i in 0..n {
        for j in (i + 1)..n {
            let (mut dx, mut dy) = (x[j] - x[i], y[j] - y[i]);
            let mut d2 = dx * dx + dy * dy;
            if d2 < 1.0 {
                dx = if i % 2 == 1 { 1.0 } else { -1.0 };
                dy = if j % 2 == 1 { 1.0 } else { -1.0 };
                d2 = 2.0;
            }
            let d = d2.sqrt();
            let push = (6500.0 * (1.0 + (r[i] + r[j]) / 30.0) / d2).min(160.0);
            fx[i] -= dx / d * push;
            fy[i] -= dy / d * push;
            fx[j] += dx / d * push;
            fy[j] += dy / d * push;
        }
    }
    // A spring along each arrow, resting at 100 past the two radii and
    // pulling 0.04 of what it is off; the two ends of a loop at 18 and 0.14,
    // as the circle between them is drawn on their distance, and a loose
    // one is a large empty ring. Each of a pair's arrows pulls (:357-371).
    for (k, arrow) in drawn.arrows.iter().enumerate() {
        let (i, j) = (arrow.from, arrow.to);
        if i == j {
            continue;
        }
        let (dx, dy) = (x[j] - x[i], y[j] - y[i]);
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let looped = in_loop(drawn.bends.get(k).copied().unwrap_or(0.0));
        let rest = if looped { 18.0 } else { 100.0 } + r[i] + r[j];
        let pull = (d - rest) * if looped { 0.14 } else { 0.04 };
        fx[i] += dx / d * pull;
        fy[i] += dy / d * pull;
        fx[j] -= dx / d * pull;
        fy[j] -= dy / d * pull;
    }
    // A link that fused nothing holds its two nodes at 150 past their radii,
    // pulling 0.02 (:372-381).
    for (i, j) in drawn.links.iter().filter_map(loose) {
        if i == j || i >= n || j >= n {
            continue;
        }
        let (dx, dy) = (x[j] - x[i], y[j] - y[i]);
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let pull = (d - (150.0 + r[i] + r[j])) * 0.02;
        fx[i] += dx / d * pull;
        fy[i] += dy / d * pull;
        fx[j] -= dx / d * pull;
        fy[j] -= dy / d * pull;
    }
    // A loop's circle is a shape on the picture as a node is: every other
    // node inside the disc on the line between its two ends is pushed out
    // over its rim and 14 past, by 0.12 of how far in it is, and the loop's
    // ends feel a quarter of it the other way, so a crowded loop shrinks a
    // little rather than shoving everything else off the picture (:382-404).
    for (k, arrow) in drawn.arrows.iter().enumerate() {
        let looped = in_loop(drawn.bends.get(k).copied().unwrap_or(0.0));
        if !looped || arrow.from > arrow.to {
            continue;
        }
        let (i, j) = (arrow.from, arrow.to);
        let (mx, my) = ((x[i] + x[j]) / 2.0, (y[i] + y[j]) / 2.0);
        let rim = ((x[j] - x[i]).powi(2) + (y[j] - y[i]).powi(2)).sqrt() / 2.0;
        for q in 0..n {
            if q == i || q == j {
                continue;
            }
            let (dx, dy) = (x[q] - mx, y[q] - my);
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let keep = rim + r[q] + 14.0;
            if dist >= keep {
                continue;
            }
            let out = (keep - dist) * 0.12;
            fx[q] += dx / dist * out;
            fy[q] += dy / dist * out;
            fx[i] -= dx / dist * out * 0.25;
            fy[i] -= dy / dist * out * 0.25;
            fx[j] -= dx / dist * out * 0.25;
            fy[j] -= dy / dist * out * 0.25;
        }
    }
    // Home: a node of starts and ends pulled across by 0.02, an income or
    // expense node by 0.12, a visit by 0.003, and each toward the middle's
    // height by 0.004 (:405-411).
    let cy = size.height / 2.0;
    for (i, node) in drawn.nodes.iter().enumerate().take(n) {
        let g = match node.group {
            Group::Ends => 0.02,
            _ if node.shared => 0.12,
            _ => 0.003,
        };
        fx[i] += (home_x(node, size.width) - x[i]) * g;
        fy[i] += (cy - y[i]) * 0.004;
    }
    // Each moves by what it was moving with and the force times the
    // warmth, damped to 0.55 of that; a held node stays where the pointer
    // has it (:412-418).
    for i in 0..n {
        if sim.held[i] {
            sim.vx[i] = 0.0;
            sim.vy[i] = 0.0;
            continue;
        }
        sim.vx[i] = (sim.vx[i] + fx[i] * a) * 0.55;
        sim.vy[i] = (sim.vy[i] + fy[i] * a) * 0.55;
        sim.at.x[i] += sim.vx[i];
        sim.at.y[i] += sim.vy[i];
    }
    sim.alpha = a * COOLING;
    sim.ticks += 1;
}

/// How many steps are due after `elapsed` since the last was taken, and
/// what is left over toward the next: the view steps at [`TICK`]s, however
/// its frames fall, so a picture moves alike on any screen.
pub fn due(elapsed: Duration) -> (u32, Duration) {
    let tick = TICK.as_nanos();
    let steps = elapsed.as_nanos() / tick;
    let left = elapsed.as_nanos() % tick;
    (
        u32::try_from(steps).unwrap_or(u32::MAX),
        Duration::from_nanos(u64::try_from(left).unwrap_or(0)),
    )
}
