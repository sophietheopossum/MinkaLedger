//! Where the graph's shapes are: the view's pan and zoom, the arrows'
//! lines and arcs and their heads, and what the pointer is over
//! (GraphPanel.qml:443-601, :829-855). In the picture's own coordinates,
//! the world, which the view's pan and zoom place in the canvas's logical
//! pixels, the screen; a pointer event's place, in the window's physical
//! pixels, is made logical by [`logical`]. Nothing here draws.

use super::layout::{Positions, Size};
use super::model::{Drawn, loose};
use std::f64::consts::TAU;

/// A place in the canvas, in the window's physical pixels from its
/// corner, as a pointer event gives it, in logical pixels at `scale`: the
/// QML's mouse coordinates.
pub fn logical(physical: (f32, f32), scale: f64) -> (f64, f64) {
    (f64::from(physical.0) / scale, f64::from(physical.1) / scale)
}

/// How the picture is placed in the canvas: a point of the world is at
/// `zoom` times itself plus the pan, in logical pixels (`zoom`, `panX`,
/// `panY`, :92-95).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub zoom: f64,
    pub pan_x: f64,
    pub pan_y: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

/// What a notch of the wheel zooms by (:1015), and how far a zoom goes
/// either way (:461).
pub const ZOOM_STEP: f64 = 1.15;
pub const ZOOM_LEAST: f64 = 0.2;
pub const ZOOM_MOST: f64 = 4.0;
/// How far fitting zooms in at most, and the room it leaves round the
/// picture, both ways together (:454-455).
pub const FIT_MOST: f64 = 1.6;
pub const FIT_ROOM: f64 = 90.0;

impl Viewport {
    /// Where a point of the canvas is in the world (`toWorldX`,
    /// `toWorldY`, :444-445).
    pub fn to_world(self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.pan_x) / self.zoom, (y - self.pan_y) / self.zoom)
    }

    /// Where a point of the world is in the canvas.
    pub fn to_screen(self, x: f64, y: f64) -> (f64, f64) {
        (x * self.zoom + self.pan_x, y * self.zoom + self.pan_y)
    }

    /// Whether it is as the picture started, which is when a new picture is
    /// fitted once it has had a moment to take shape (:323-324).
    pub fn untouched(&self) -> bool {
        self.zoom == 1.0 && self.pan_x == 0.0 && self.pan_y == 0.0
    }

    /// Zoomed by `factor` about the canvas's point `(x, y)`, which stays
    /// where it is, within [`ZOOM_LEAST`] and [`ZOOM_MOST`] (`zoomAt`,
    /// :460-467).
    pub fn zoomed_at(&self, x: f64, y: f64, factor: f64) -> Viewport {
        let next = (self.zoom * factor).clamp(ZOOM_LEAST, ZOOM_MOST);
        let (wx, wy) = self.to_world(x, y);
        Viewport {
            zoom: next,
            pan_x: x - wx * next,
            pan_y: y - wy * next,
        }
    }

    /// Panned by `(dx, dy)` logical pixels.
    pub fn panned(&self, dx: f64, dy: f64) -> Viewport {
        Viewport {
            pan_x: self.pan_x + dx,
            pan_y: self.pan_y + dy,
            ..*self
        }
    }

    /// The whole picture in a canvas of `size`, in the middle, as large as
    /// fits with [`FIT_ROOM`] round it, up to [`FIT_MOST`]; as it is when
    /// there is nothing (`fit`, :446-459).
    pub fn fitted(&self, at: &Positions, size: Size) -> Viewport {
        let n = at.x.len();
        if n == 0 {
            return *self;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for i in 0..n {
            x0 = x0.min(at.x[i] - at.r[i]);
            x1 = x1.max(at.x[i] + at.r[i]);
            y0 = y0.min(at.y[i] - at.r[i]);
            y1 = y1.max(at.y[i] + at.r[i]);
        }
        let bw = (x1 - x0).max(1.0) + FIT_ROOM;
        let bh = (y1 - y0).max(1.0) + FIT_ROOM;
        let zoom = (size.width / bw).min(size.height / bh).min(FIT_MOST);
        Viewport {
            zoom,
            pan_x: size.width / 2.0 - (x0 + x1) / 2.0 * zoom,
            pan_y: size.height / 2.0 - (y0 + y1) / 2.0 * zoom,
        }
    }
}

/// How far the head of an arrow stands off the node it arrives at (:487,
/// :532, :551).
pub const HEAD_GAP: f64 = 2.0;

/// An arrow's path, from rim to rim, in the world (`curve`, :518-558).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Straight {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    /// Part of the circle round `(cx, cy)` of radius `radius`: from angle
    /// `start` through `span`, positive clockwise on the screen, where y
    /// runs down; `(x1, y1)` and `(x2, y2)` are its ends.
    Arc {
        cx: f64,
        cy: f64,
        radius: f64,
        start: f64,
        span: f64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
}

/// Where a line between nodes `i` and `j` meets their rims, the second
/// [`HEAD_GAP`] off its rim (`ends`, :480-488): a straight arrow, and a link
/// that fused nothing.
pub fn rims(at: &Positions, i: usize, j: usize) -> (f64, f64, f64, f64) {
    let (dx, dy) = (at.x[j] - at.x[i], at.y[j] - at.y[i]);
    let d = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / d, dy / d);
    (
        at.x[i] + ux * at.r[i],
        at.y[i] + uy * at.r[i],
        at.x[j] - ux * (at.r[j] + HEAD_GAP),
        at.y[j] - uy * (at.r[j] + HEAD_GAP),
    )
}

/// The path of an arrow from node `i` to node `j` bent by `bend`: straight
/// with none, otherwise a circular arc whose height over the chord is the
/// bend times the distance between the centres, a half circle for a half,
/// trimmed to begin and end on the rims.
pub fn curve(at: &Positions, i: usize, j: usize, bend: f64) -> Curve {
    if bend == 0.0 {
        let (x1, y1, x2, y2) = rims(at, i, j);
        return Curve::Straight { x1, y1, x2, y2 };
    }
    let (dx, dy) = (at.x[j] - at.x[i], at.y[j] - at.y[i]);
    let d = (dx * dx + dy * dy).sqrt().max(1.0);
    // The height of the arc over the chord, signed, and the radius of the
    // circle it is part of.
    let h = bend * d;
    let radius = h.abs() / 2.0 + d * d / (8.0 * h.abs());
    // The chord's left-hand normal, and where the centre is along it.
    let (nx, ny) = (-dy / d, dx / d);
    let (mx, my) = ((at.x[i] + at.x[j]) / 2.0, (at.y[i] + at.y[j]) / 2.0);
    let off = h - h.signum() * radius;
    let (cx, cy) = (mx + nx * off, my + ny * off);
    let a1 = (at.y[i] - cy).atan2(at.x[i] - cx);
    let a2 = (at.y[j] - cy).atan2(at.x[j] - cx);
    let a_mid = (my + ny * h - cy).atan2(mx + nx * h - cx);
    // The way round that passes through the arc's own middle.
    let cw = ((a2 - a1) % TAU + TAU) % TAU;
    let mid = ((a_mid - a1) % TAU + TAU) % TAU;
    let sweep = if mid <= cw { cw } else { cw - TAU };
    // Each end trimmed to its node's rim: a chord of length r on a circle
    // of radius R subtends 2 asin(r / 2R).
    let trim1 = 2.0 * (at.r[i] / (2.0 * radius)).min(1.0).asin();
    let trim2 = 2.0 * ((at.r[j] + HEAD_GAP) / (2.0 * radius)).min(1.0).asin();
    let dir = if sweep < 0.0 { -1.0 } else { 1.0 };
    let start = a1 + dir * trim1;
    let span = sweep - dir * (trim1 + trim2);
    Curve::Arc {
        cx,
        cy,
        radius,
        start,
        span,
        x1: cx + radius * start.cos(),
        y1: cy + radius * start.sin(),
        x2: cx + radius * (start + span).cos(),
        y2: cy + radius * (start + span).sin(),
    }
}

impl Curve {
    /// The point a share `t` of the way along it (`along`, :559-564).
    pub fn along(&self, t: f64) -> (f64, f64) {
        match *self {
            Curve::Straight { x1, y1, x2, y2 } => (x1 + (x2 - x1) * t, y1 + (y2 - y1) * t),
            Curve::Arc {
                cx,
                cy,
                radius,
                start,
                span,
                ..
            } => {
                let a = start + span * t;
                (cx + radius * a.cos(), cy + radius * a.sin())
            }
        }
    }

    /// Where it ends, at the head.
    pub fn end(&self) -> (f64, f64) {
        match *self {
            Curve::Straight { x2, y2, .. } | Curve::Arc { x2, y2, .. } => (x2, y2),
        }
    }

    /// Where it starts: for a test.
    #[cfg(test)]
    pub fn start(&self) -> (f64, f64) {
        match *self {
            Curve::Straight { x1, y1, .. } | Curve::Arc { x1, y1, .. } => (x1, y1),
        }
    }

    /// The way it is going where it arrives, a unit vector (`arrival`,
    /// :565-575).
    pub fn arrival(&self) -> (f64, f64) {
        match *self {
            Curve::Straight { x1, y1, x2, y2 } => {
                let (dx, dy) = (x2 - x1, y2 - y1);
                let d = (dx * dx + dy * dy).sqrt().max(1.0);
                (dx / d, dy / d)
            }
            Curve::Arc { start, span, .. } => {
                let a = start + span;
                let dir = if span < 0.0 { -1.0 } else { 1.0 };
                (-a.sin() * dir, a.cos() * dir)
            }
        }
    }

    /// How long it is (:842-844).
    pub fn length(&self) -> f64 {
        match *self {
            Curve::Straight { x1, y1, x2, y2 } => ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt(),
            Curve::Arc { radius, span, .. } => radius * span.abs(),
        }
    }
}

/// An arrow's head: a small triangle on the rim of the node it arrives at,
/// pointing the way it arrives, 9 long for the arrow under the pointer or
/// chosen and 7 for the rest, over the root of the zoom (:829-839). The
/// tip first.
pub fn head(curve: &Curve, hot: bool, zoom: f64) -> [(f64, f64); 3] {
    let (ux, uy) = curve.arrival();
    let (x2, y2) = curve.end();
    let h = if hot { 9.0 } else { 7.0 } / zoom.sqrt();
    [
        (x2, y2),
        (x2 - ux * h - uy * h * 0.5, y2 - uy * h + ux * h * 0.5),
        (x2 - ux * h + uy * h * 0.5, y2 - uy * h - ux * h * 0.5),
    ]
}

/// How wide an arrow is drawn on the screen, the hot one wider (:820), and
/// a node's rim, lit or not, and a drop's target (:870, :873).
pub const ARROW_WIDTH: f64 = 1.2;
pub const HOT_ARROW_WIDTH: f64 = 2.2;
pub const RIM_WIDTH: f64 = 1.2;
pub const LIT_RIM_WIDTH: f64 = 2.0;
pub const TARGET_RIM_WIDTH: f64 = 3.0;
/// A link that fused nothing: 1 wide, dashed 4 and 4 (:794-796); and the
/// rim of a node of starts and ends, dashed 3 and 3 (:876-877). On the
/// screen.
pub const LOOSE_WIDTH: f64 = 1.0;
pub const LOOSE_DASHES: [f64; 2] = [4.0, 4.0];
pub const ENDS_DASHES: [f64; 2] = [3.0, 3.0];

/// The dots that run along the hot arrow from where the money left to
/// where it went, brighter and larger as they go (:840-855): one for each
/// 40 of its length, 3 to 10, none on one shorter than 8. Each is its
/// middle, its radius and how opaque it is, at `phase` (0 to 1).
pub fn flow(curve: &Curve, phase: f64, zoom: f64) -> Vec<(f64, f64, f64, f64)> {
    let len = curve.length();
    if len <= 8.0 {
        return Vec::new();
    }
    let count = (len / 40.0).round().clamp(3.0, 10.0) as usize;
    (0..count)
        .map(|i| {
            let t = (phase + i as f64 / count as f64) % 1.0;
            let (x, y) = curve.along(t);
            (x, y, (2.0 + 2.0 * t) / zoom.sqrt(), 0.35 + 0.65 * t)
        })
        .collect()
}

/// How far the flow moves each [`FLOW_EVERY`] (:440).
pub const FLOW_STEP: f64 = 0.018;
pub const FLOW_EVERY: std::time::Duration = std::time::Duration::from_millis(33);

/// The node under the canvas's point `(x, y)`, the last drawn first, but
/// `except`: within its rim on the screen and 3 past it (`hitNode`,
/// :470-479).
pub fn node_at(at: &Positions, view: &Viewport, x: f64, y: f64, except: Option<usize>) -> Option<usize> {
    (0..at.x.len()).rev().find(|&i| {
        if Some(i) == except {
            return false;
        }
        let (sx, sy) = view.to_screen(at.x[i], at.y[i]);
        let (dx, dy) = (x - sx, y - sy);
        dx * dx + dy * dy <= (at.r[i] * view.zoom + 3.0).powi(2)
    })
}

/// How near an arrow the pointer has to be, on the screen (:578).
pub const ARROW_REACH: f64 = 6.0;
/// How many straight pieces an arrow is taken as to find how near it is
/// (:584-586).
const PIECES: usize = 12;

/// The arrow nearest the canvas's point `(x, y)`, within [`ARROW_REACH`]
/// on the screen: the nearest of each arrow's twelve straight pieces, the
/// first of two as near (`hitEdge`, :576-601).
pub fn arrow_at(drawn: &Drawn, at: &Positions, view: &Viewport, x: f64, y: f64) -> Option<usize> {
    let (wx, wy) = view.to_world(x, y);
    let mut best = None;
    let mut nearest = ARROW_REACH / view.zoom;
    for (k, arrow) in drawn.arrows.iter().enumerate() {
        if arrow.from == arrow.to {
            continue;
        }
        let c = curve(at, arrow.from, arrow.to, drawn.bends[k]);
        let mut prev = c.along(0.0);
        for n in 1..=PIECES {
            let next = c.along(n as f64 / PIECES as f64);
            let (vx, vy) = (next.0 - prev.0, next.1 - prev.1);
            let len2 = vx * vx + vy * vy;
            if len2 >= 1.0 {
                let t = (((wx - prev.0) * vx + (wy - prev.1) * vy) / len2).clamp(0.0, 1.0);
                let (dx, dy) = (wx - (prev.0 + vx * t), wy - (prev.1 + vy * t));
                let d = (dx * dx + dy * dy).sqrt();
                if d < nearest {
                    nearest = d;
                    best = Some(k);
                }
            }
            prev = next;
        }
    }
    best
}

/// The links that fused nothing, each as the line to draw it along,
/// between two nodes that are not one (:797-804).
pub fn loose_lines(drawn: &Drawn, at: &Positions) -> Vec<(f64, f64, f64, f64)> {
    let n = at.x.len();
    drawn
        .links
        .iter()
        .filter_map(loose)
        .filter(|&(i, j)| i != j && i < n && j < n)
        .map(|(i, j)| rims(at, i, j))
        .collect()
}
