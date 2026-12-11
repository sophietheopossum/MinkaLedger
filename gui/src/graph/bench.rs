//! What drawing the graph costs, measured to choose how the tab draws it.
//! The tab draws it the `gpu` way, which costs the least, and the bench
//! draws that way through the tab's own painter (`paint`), so that it
//! measures what the window does.
//!
//! A heavy book's window, about 400 payments (`tests::sample`), laid out by
//! the simulation, warmed again whenever it cools below a half so that its
//! nodes and arrows keep moving, is drawn tick after tick in each of the
//! ways the toolkit offers, every tick going through the toolkit as a
//! window's frame does: the positions handed to the view (which works out
//! again what reads them), the update (styles and layout), the paint, and
//! the renderer's drawing into a window of the first size, 900 by 620,
//! rasterising included, and the wait for it to be drawn. The ways:
//!
//! - `each`: an svg shape for every arrow, head and node, each re-pathed
//!   from the positions on every tick, under a group whose transform is the
//!   view;
//! - `kinds`: one svg path for all the arrows, heads, fills or rims of a
//!   colour, re-pathed on every tick;
//! - `moved`: the arrows and heads as in `kinds`, and each node a circle
//!   that never changes, moved by a transform held to whole pixels, whose
//!   coverage the rasteriser keeps from one frame to the next;
//! - `gpu`: the tab's canvas, a `gpu_canvas` drawing every arrow, head and
//!   node as a quad whose pixels a shader works out, arcs as short straight
//!   pieces, from the picture as the tab sketches it.
//!
//! Every way writes the names under the nodes in the same way, as svg text
//! each moved by a transform, all of them, as the QML does at zoom 0.9 and
//! closer (GraphPanel.qml:883-907); `names` is those alone, with no shape,
//! for what every way costs at least.
//!
//! Not run with the tests:
//!
//! cargo test --profile release-fast -p minkaledger graph::bench -- --ignored --nocapture
//!
//! Through the lean wrapper's `soft`, the window is drawn by llvmpipe, so
//! what a GPU would do is the CPU's too here.

use super::layout::{Positions, Size};
use super::model::{Drawn, Group, Splits, caption, collapse, radius};
use super::paint::{Painted, Quads, arrow_hex, fill_alpha, node_hex, sketch};
use super::picture::{ArrowTone, Picture};
use super::shape::{ARROW_WIDTH, Curve, ENDS_DASHES, RIM_WIDTH, Viewport, curve, head};
use super::tests::sample;
use crate::theme::*;
use anti_webui::core::Ui;
use anti_webui::core::event::WindowEvent;
use anti_webui::core::geometry::{Affine, Scale, SizeI};
use anti_webui::core::svg::kurbo::{self, BezPath, Shape as _};
use anti_webui::gpu::{gpu_canvas, wgpu};
use anti_webui::prelude::*;
use anti_webui::wgpu::{Gpu, Offscreen, Renderer};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The window at its first size, and the graph's box in it under the
/// header and the tabs.
const WINDOW: (f64, f64) = (900.0, 620.0);
const ABOVE: f64 = 80.0;
const BOX: Size = Size {
    width: 900.0,
    height: 540.0,
};
const PAYMENTS: usize = 400;
const TICKS: usize = 300;
/// Ticks run before the timing starts, so that the first frames' work
/// (shaping the names, making the pipelines) is not counted.
const WARM_UP: usize = 20;
/// Below this the simulation is shaken again, to keep everything moving.
const KEEP_ABOVE: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// The names alone, and no shape: what every way costs at least.
    Names,
    Each,
    Kinds,
    Moved,
    Gpu,
}

impl Way {
    const ALL: [Way; 5] = [Way::Names, Way::Each, Way::Kinds, Way::Moved, Way::Gpu];

    fn name(self) -> &'static str {
        match self {
            Way::Names => "names",
            Way::Each => "each",
            Way::Kinds => "kinds",
            Way::Moved => "moved",
            Way::Gpu => "gpu",
        }
    }
}

/// What a tick hands the view: where every node is and the view.
#[derive(Clone)]
struct Shown {
    at: Rc<Positions>,
    view: Viewport,
}

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.at, &other.at) && self.view == other.view
    }
}

/// An arrow's colour at rest, as the tab draws it (:774).
fn at_rest(drawn: &Drawn, k: usize) -> u32 {
    arrow_hex(if drawn.arrows[k].converts() {
        ArrowTone::Converts
    } else {
        ArrowTone::Plain
    })
}

/// The view as a transform of the world.
fn world(view: &Viewport) -> Affine {
    Affine {
        a: view.zoom,
        b: 0.0,
        c: 0.0,
        d: view.zoom,
        e: view.pan_x,
        f: view.pan_y,
    }
}

fn arrow_into(path: &mut BezPath, c: &Curve) {
    match *c {
        Curve::Straight { x1, y1, x2, y2 } => {
            path.move_to((x1, y1));
            path.line_to((x2, y2));
        }
        Curve::Arc {
            cx,
            cy,
            radius,
            start,
            span,
            x1,
            y1,
            ..
        } => {
            path.move_to((x1, y1));
            kurbo::Arc::new((cx, cy), (radius, radius), start, span, 0.0)
                .to_cubic_beziers(0.1, |a, b, p| path.curve_to(a, b, p));
        }
    }
}

fn head_into(path: &mut BezPath, c: &Curve, zoom: f64) {
    let [tip, left, right] = head(c, false, zoom);
    path.move_to(tip);
    path.line_to(left);
    path.line_to(right);
    path.close_path();
}

/// The arrows `ks` as one path, and their heads as another.
fn arrows_path(drawn: &Drawn, shown: &Shown, ks: &[usize], heads: bool) -> BezPath {
    let mut path = BezPath::new();
    for &k in ks {
        let arrow = &drawn.arrows[k];
        let c = curve(&shown.at, arrow.from, arrow.to, drawn.bends[k]);
        if heads {
            head_into(&mut path, &c, shown.view.zoom);
        } else {
            arrow_into(&mut path, &c);
        }
    }
    path
}

fn circles_path(at: &Positions, nodes: &[usize]) -> BezPath {
    let mut path = BezPath::new();
    for &i in nodes {
        path.extend(kurbo::Circle::new((at.x[i], at.y[i]), at.r[i]).path_elements(0.1));
    }
    path
}

/// The arrows drawn, those from a node to itself left out (:813), in two
/// lots by colour.
fn arrow_lots(drawn: &Drawn) -> Vec<(u32, Vec<usize>)> {
    let mut lots: Vec<(u32, Vec<usize>)> = Vec::new();
    for (k, arrow) in drawn.arrows.iter().enumerate() {
        if arrow.from == arrow.to {
            continue;
        }
        let hex = at_rest(drawn, k);
        match lots.iter_mut().find(|(h, _)| *h == hex) {
            Some((_, ks)) => ks.push(k),
            None => lots.push((hex, vec![k])),
        }
    }
    lots
}

/// The nodes in lots that are filled alike, and in lots whose rims are
/// drawn alike.
type Lots = Vec<((u32, u32, bool), Vec<usize>)>;

fn node_lots(drawn: &Drawn) -> Lots {
    let mut lots: Lots = Vec::new();
    for (i, node) in drawn.nodes.iter().enumerate() {
        let key = (
            node_hex(node),
            (fill_alpha(node, false) * 100.0) as u32,
            node.group == Group::Ends,
        );
        match lots.iter_mut().find(|(k, _)| *k == key) {
            Some((_, nodes)) => nodes.push(i),
            None => lots.push((key, vec![i])),
        }
    }
    lots
}

fn rimmed(shape: svg::Shape, hex: u32, dashed: bool) -> svg::Shape {
    let shape = shape
        .stroke(color(hex))
        .stroke_width(RIM_WIDTH as f32)
        .non_scaling_stroke();
    if dashed {
        shape.dash_array(ENDS_DASHES.map(|d| d as f32))
    } else {
        shape
    }
}

/// The names under the nodes, and the captions under those (:883-907),
/// each moved to its node on the screen.
fn names(drawn: &Rc<Drawn>, shown: Signal<Shown>) -> Vec<View> {
    let mut words = Vec::new();
    for (i, node) in drawn.nodes.iter().enumerate() {
        let busy = node.shared || node.inbound + node.outbound >= 3;
        let size = if busy { FONT_SIZE - 2.0 } else { FONT_SIZE - 4.0 };
        let mut group = svg::group()
            .dyn_transform(move || {
                shown.with(|s| {
                    let (x, y) = s.view.to_screen(s.at.x[i], s.at.y[i] + s.at.r[i] + 3.0);
                    Affine::translation(x, y)
                })
            })
            .child(
                svg::text(node.account.clone())
                    .anchor(svg::TextAnchor::Middle)
                    .baseline(svg::TextBaseline::Hanging)
                    .font_family(FONT_FAMILY)
                    .text_size(size)
                    .fill(color(TEXT)),
            );
        let said = caption(node);
        if !said.is_empty() {
            group = group.child(
                svg::text(said)
                    .at(0.0, size + 1.0)
                    .anchor(svg::TextAnchor::Middle)
                    .baseline(svg::TextBaseline::Hanging)
                    .font_family(MONO_FAMILY)
                    .text_size((size - 2.0).max(6.0))
                    .fill(color(TEXT_FAINT)),
            );
        }
        words.push(group.into_view());
    }
    words
}

fn canvas() -> Svg {
    svg()
        .absolute()
        .left(0.0_f32)
        .top(0.0_f32)
        .w(BOX.width as f32)
        .h(BOX.height as f32)
}

/// `each`: a shape for everything, each re-pathed on every tick.
fn each(drawn: &Rc<Drawn>, shown: Signal<Shown>) -> Vec<View> {
    let mut shapes = Vec::new();
    for (k, arrow) in drawn.arrows.iter().enumerate() {
        if arrow.from == arrow.to {
            continue;
        }
        let hex = at_rest(drawn, k);
        let d = drawn.clone();
        shapes.push(
            svg::path(move || shown.with(|s| arrows_path(&d, s, &[k], false)))
                .fill_none()
                .stroke(color(hex))
                .stroke_width(ARROW_WIDTH as f32)
                .non_scaling_stroke()
                .into_view(),
        );
        let d = drawn.clone();
        shapes.push(
            svg::path(move || shown.with(|s| arrows_path(&d, s, &[k], true)))
                .fill(color(hex))
                .into_view(),
        );
    }
    for (i, node) in drawn.nodes.iter().enumerate() {
        let circle = svg::path(move || shown.with(|s| circles_path(&s.at, &[i])))
            .fill(color_alpha(node_hex(node), fill_alpha(node, false)));
        shapes.push(rimmed(circle, node_hex(node), node.group == Group::Ends).into_view());
    }
    vec![
        svg::group()
            .dyn_transform(move || shown.with(|s| world(&s.view)))
            .children(shapes)
            .into_view(),
    ]
}

/// `kinds`' and `moved`'s arrows: a path for the arrows of a colour, and
/// one for their heads.
fn arrows_by_kind(drawn: &Rc<Drawn>, shown: Signal<Shown>) -> Vec<View> {
    let mut shapes = Vec::new();
    for (hex, ks) in arrow_lots(drawn) {
        let (d, lines) = (drawn.clone(), ks.clone());
        shapes.push(
            svg::path(move || shown.with(|s| arrows_path(&d, s, &lines, false)))
                .fill_none()
                .stroke(color(hex))
                .stroke_width(ARROW_WIDTH as f32)
                .non_scaling_stroke()
                .into_view(),
        );
        let d = drawn.clone();
        shapes.push(
            svg::path(move || shown.with(|s| arrows_path(&d, s, &ks, true)))
                .fill(color(hex))
                .into_view(),
        );
    }
    shapes
}

/// `kinds`: a path for each lot of nodes filled alike and one for their
/// rims.
fn kinds(drawn: &Rc<Drawn>, shown: Signal<Shown>) -> Vec<View> {
    let mut shapes = arrows_by_kind(drawn, shown);
    for ((hex, alpha, dashed), nodes) in node_lots(drawn) {
        let lot = nodes.clone();
        shapes.push(
            svg::path(move || shown.with(|s| circles_path(&s.at, &lot)))
                .fill(color_alpha(hex, alpha as f32 / 100.0))
                .into_view(),
        );
        let rims = svg::path(move || shown.with(|s| circles_path(&s.at, &nodes))).fill_none();
        shapes.push(rimmed(rims, hex, dashed).into_view());
    }
    vec![
        svg::group()
            .dyn_transform(move || shown.with(|s| world(&s.view)))
            .children(shapes)
            .into_view(),
    ]
}

/// `moved`: each node a circle about the origin that never changes, put in
/// its place by a transform held to the window's whole pixels at `scale`.
fn moved(drawn: &Rc<Drawn>, shown: Signal<Shown>, scale: f64) -> Vec<View> {
    let arrows = svg::group()
        .dyn_transform(move || shown.with(|s| world(&s.view)))
        .children(arrows_by_kind(drawn, shown))
        .into_view();
    let mut circles = vec![arrows];
    for (i, node) in drawn.nodes.iter().enumerate() {
        let circle = svg::circle(0.0, 0.0, radius(node))
            .fill(color_alpha(node_hex(node), fill_alpha(node, false)));
        circles.push(
            svg::group()
                .dyn_transform(move || {
                    shown.with(|s| {
                        let (x, y) = s.view.to_screen(s.at.x[i], s.at.y[i]);
                        let whole = |v: f64| (v * scale).round() / scale;
                        Affine::translation(whole(x), whole(y))
                            .then_apply(&Affine::scaling(s.view.zoom, s.view.zoom))
                    })
                })
                .child(rimmed(circle, node_hex(node), node.group == Group::Ends))
                .into_view(),
        );
    }
    circles
}

// ---- the timing ----

/// A tick's times: the simulation's step, the positions handed to the
/// view and the update, the paint, the renderer's recording (the svg
/// shapes' rasterising, which is the CPU's on any machine, and a canvas's
/// drawing), its submission, and the wait for what it sent.
#[derive(Clone, Copy, Default)]
struct Tick {
    step: Duration,
    update: Duration,
    paint: Duration,
    record: Duration,
    submit: Duration,
    wait: Duration,
}

impl Tick {
    fn total(&self) -> Duration {
        self.step + self.update + self.paint + self.record + self.submit + self.wait
    }
}

/// The window of `way`: the svg ways draw from `shown`, the `gpu` way from
/// the picture, as the tab does, and every way writes the names from
/// `shown`.
fn view_of(
    way: Way,
    drawn: &Rc<Drawn>,
    shown: Signal<Shown>,
    pictured: Signal<Picture>,
    scale: f64,
) -> View {
    let graph: View = match way {
        Way::Gpu => {
            gpu_canvas::<Quads>(move || Painted(Rc::new(pictured.with(|p| sketch(p, 0.0, false)))))
                .absolute()
                .left(0.0_f32)
                .top(0.0_f32)
                .w(BOX.width as f32)
                .h(BOX.height as f32)
                .into_view()
        }
        _ => canvas()
            .children(match way {
                Way::Names => Vec::new(),
                Way::Each => each(drawn, shown),
                Way::Kinds => kinds(drawn, shown),
                _ => moved(drawn, shown, scale),
            })
            .into_view(),
    };
    div()
        .w(WINDOW.0 as f32)
        .h(WINDOW.1 as f32)
        .bg(color(GROUND))
        .child(div().h(ABOVE as f32))
        .child(
            div()
                .relative()
                .w(BOX.width as f32)
                .h(BOX.height as f32)
                .child(graph)
                .child(canvas().children(names(drawn, shown))),
        )
        .into_view()
}

/// Where the view leaves what the ticks set: the positions and view the
/// svg ways and the names draw from, and the picture the canvas does.
type Slot = Rc<RefCell<Option<(Signal<Shown>, Signal<Picture>)>>>;

/// The ticks of `way` at `scale`, and how many nodes moved by a whole
/// pixel or more on each, or nothing where there is no GPU to draw with.
fn ticks(way: Way, scale: f64) -> Option<(Vec<Tick>, Vec<usize>)> {
    crate::theme::install();
    let gpu = match Gpu::headless() {
        Ok(gpu) => gpu,
        Err(e) => {
            eprintln!("no GPU to draw with: {e}");
            return None;
        }
    };
    let mut picture = Picture::new(BOX);
    picture.load(sample(PAYMENTS));
    for _ in 0..120 {
        picture.step();
    }
    picture.fit();
    picture.shake();
    let drawn = Rc::new(picture.drawn().clone());
    let first = Shown {
        at: Rc::new(picture.sim().at.clone()),
        view: *picture.view(),
    };
    let slot: Slot = Rc::default();
    let mut ui = {
        let (slot, drawn) = (slot.clone(), drawn.clone());
        Ui::new(move || {
            let (shown, pictured) = (signal(first), signal(picture));
            *slot.borrow_mut() = Some((shown, pictured));
            view_of(way, &drawn, shown, pictured, scale)
        })
    };
    let (shown, pictured) = slot.borrow().expect("the view was built");
    let (w, h) = ((WINDOW.0 * scale).round() as u32, (WINDOW.1 * scale).round() as u32);
    ui.handle_event(WindowEvent::Resized {
        size: SizeI::new(w as i32, h as i32),
        scale: Scale::from_f64(scale),
    });
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = Renderer::new(&gpu.device, format);
    let target = Offscreen::new(&gpu, format, w, h);
    let mut now = Instant::now();
    let mut times = Vec::with_capacity(TICKS);
    let mut moved = Vec::with_capacity(TICKS);
    let mut last = pictured.with_untracked(|p| p.sim().at.clone());
    for tick in 0..WARM_UP + TICKS {
        now += Duration::from_millis(16);
        let t0 = Instant::now();
        let (at, view) = pictured.update_untracked(|p| {
            p.step();
            if p.sim().alpha < KEEP_ABOVE {
                p.shake();
            }
            (p.sim().at.clone(), *p.view())
        });
        let t1 = Instant::now();
        shown.set(Shown {
            at: Rc::new(at.clone()),
            view,
        });
        pictured.notify();
        ui.update();
        let t2 = Instant::now();
        let scene = ui.paint(now);
        let t3 = Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.render(&gpu.device, &gpu.queue, &mut encoder, &target.view, &scene);
        let t4 = Instant::now();
        gpu.queue.submit([encoder.finish()]);
        let t5 = Instant::now();
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let t6 = Instant::now();
        if tick >= WARM_UP {
            times.push(Tick {
                step: t1 - t0,
                update: t2 - t1,
                paint: t3 - t2,
                record: t4 - t3,
                submit: t5 - t4,
                wait: t6 - t5,
            });
            let zoom = view.zoom * scale;
            moved.push(
                (0..at.x.len())
                    .filter(|&i| {
                        (at.x[i] - last.x[i]).abs() * zoom >= 1.0
                            || (at.y[i] - last.y[i]).abs() * zoom >= 1.0
                    })
                    .count(),
            );
        }
        last = at;
    }
    if way == Way::Gpu {
        // What the canvas drew is in the window: the middle of a node.
        let pixels = target.read_rgba(&gpu);
        let (x, y) = pictured.with_untracked(|p| p.on_screen(0));
        let (x, y) = ((x * scale) as u32, ((y + ABOVE) * scale) as u32);
        let at = ((y.min(h - 1) * w + x.min(w - 1)) * 4) as usize;
        eprintln!("gpu: the first node's middle is {:?}", &pixels[at..at + 4]);
    }
    Some((times, moved))
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

#[test]
#[ignore = "a benchmark, run with --ignored in release-fast"]
fn drawing_the_graph() {
    let graph = sample(PAYMENTS);
    let drawn = collapse(&graph, &Splits::default());
    eprintln!(
        "{} payments, {} nodes, {} arrows; {TICKS} ticks after {WARM_UP}; window {}x{}",
        graph.edges.len(),
        drawn.nodes.len(),
        drawn.arrows.len(),
        WINDOW.0,
        WINDOW.1
    );
    eprintln!(
        "{:<6} {:>5} | {:>8} {:>8} {:>8} | {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} | moved",
        "way", "scale", "median", "p95", "worst", "step", "update", "paint", "record", "submit",
        "wait"
    );
    for scale in [1.0, 1.25] {
        for way in Way::ALL {
            let Some((times, moved)) = std::thread::spawn(move || ticks(way, scale))
                .join()
                .expect("the benchmark ran")
            else {
                return;
            };
            let mut totals: Vec<Duration> = times.iter().map(Tick::total).collect();
            totals.sort();
            let p95 = totals[totals.len() * 95 / 100];
            let phase = |f: fn(&Tick) -> Duration| ms(median(times.iter().map(f).collect()));
            let mut moving = moved.clone();
            moving.sort();
            eprintln!(
                "{:<6} {:>5} | {:>8.2} {:>8.2} {:>8.2} | {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>7.2} \
                 {:>7.2} | {}..{} of {}",
                way.name(),
                scale,
                ms(totals[totals.len() / 2]),
                ms(p95),
                ms(*totals.last().expect("ticks were run")),
                phase(|t| t.step),
                phase(|t| t.update),
                phase(|t| t.paint),
                phase(|t| t.record),
                phase(|t| t.submit),
                phase(|t| t.wait),
                moving[0],
                moving[moving.len() / 2],
                drawn.nodes.len(),
            );
        }
    }
}
