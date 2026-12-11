//! What the graph's canvas draws, and the GPU canvas that draws it
//! (GraphPanel.qml:777-881): the links that fuse nothing dashed, the
//! arrows with their heads, the hot one last with its dots, and the
//! circles, each worked out from the picture as a list of marks in the
//! canvas's logical pixels ([`sketch`]) and drawn as quads whose pixels a
//! shader works out, arcs as short straight pieces ([`Quads`]). The names
//! under the circles are the tab's, as text over the canvas.
//!
//! The QML drew in the world with its context scaled by the zoom, its line
//! widths divided by it, so a line is as wide on the screen at any zoom;
//! the marks here are on the screen already, and so are their widths and
//! dashes.
//!
//! Colours are Proustite's tokens. Where the QML drew the arrow chosen in
//! `purple`, as it drew the one under the pointer, the arrow chosen and the
//! rim of the circle chosen are `red`, for red marks what is chosen; the
//! arrow under the pointer stays `purple`, which only says what the
//! pointer is over. A drop that would not link is ringed in `warnAmber`,
//! where the QML's was `red`: a warning is amber in her scheme (Sophie's
//! picks, 28/11/2026 and 7/12/2026). One that would is ringed in
//! `okGreen` only while a link can be written: while a write is in flight
//! a drop links nothing, and the visit it would link to is drawn as any
//! other.

use super::model::{Group, Node, Tone, tone};
use super::picture::{ArrowTone, Picture};
use super::shape::{
    ARROW_WIDTH, Curve, ENDS_DASHES, HOT_ARROW_WIDTH, LIT_RIM_WIDTH, LOOSE_DASHES, LOOSE_WIDTH,
    RIM_WIDTH, TARGET_RIM_WIDTH, Viewport, curve, flow, head, loose_lines,
};
use crate::theme::*;
use anti_webui::gpu::{GpuFrame, GpuInit, GpuPaint, wgpu};
use std::rc::Rc;

/// A shape the canvas draws, in its logical pixels, with its colours as a
/// token and how much of it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// A disc of radius `r` filled with `fill`, its rim `rim` wide in
    /// `stroke`, in dashes `dash` long where that is more than nothing.
    Disc {
        x: f64,
        y: f64,
        r: f64,
        rim: f64,
        dash: f64,
        fill: (u32, f32),
        stroke: u32,
    },
    /// A straight piece of line `width` wide, in dashes `dash` long where
    /// that is more than nothing.
    Line {
        from: (f64, f64),
        to: (f64, f64),
        width: f64,
        dash: f64,
        colour: u32,
    },
    /// A filled triangle: an arrow's head.
    Head { points: [(f64, f64); 3], colour: u32 },
}

/// Everything the canvas draws at a moment, in the order it is drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    pub marks: Vec<Mark>,
}

/// A node's colour, by its account's kind (`colourOf`, :157-164).
pub fn node_hex(node: &Node) -> u32 {
    match tone(node) {
        Tone::Income => OK_GREEN,
        Tone::Expense => RED_DIM,
        Tone::Liability => WARN_AMBER,
        Tone::Other => PURPLE,
    }
}

/// An arrow's colour (`edgeColour`, :768-775), with the arrow chosen
/// `red`.
pub fn arrow_hex(tone: ArrowTone) -> u32 {
    match tone {
        ArrowTone::Chosen => RED,
        ArrowTone::Hot => PURPLE,
        ArrowTone::Near => TEXT_MUTED,
        ArrowTone::Converts => WARN_AMBER,
        ArrowTone::Plain => LINE,
    }
}

/// How much of its colour a circle is filled with (:866): a shared node's
/// 0.4, one under the pointer, chosen or dragged 0.45, the rest 0.28.
pub fn fill_alpha(node: &Node, lit: bool) -> f32 {
    if node.shared {
        0.4
    } else if lit {
        0.45
    } else {
        0.28
    }
}

/// What the canvas draws of `picture`, the dots along the hot arrow at
/// `phase` (:777-881), with nothing ringed as a link while nothing may be
/// written (`held`). Nothing when there is nothing to draw: the tab says
/// so in words.
pub fn sketch(picture: &Picture, phase: f64, held: bool) -> Sketch {
    let drawn = picture.drawn();
    let at = &picture.sim().at;
    let view = *picture.view();
    let mut marks = Vec::new();
    if drawn.nodes.is_empty() {
        return Sketch { marks };
    }
    let screen = |(x, y): (f64, f64)| view.to_screen(x, y);
    // Links that fuse nothing: dashed (:793-805).
    for (x1, y1, x2, y2) in loose_lines(drawn, at) {
        marks.push(Mark::Line {
            from: screen((x1, y1)),
            to: screen((x2, y2)),
            width: LOOSE_WIDTH,
            dash: LOOSE_DASHES[0],
            colour: TEXT_FAINT,
        });
    }
    // The arrows, the hot one last so that it is on top (:807-856).
    let hot = picture.hot();
    let order = (0..drawn.arrows.len())
        .filter(|&k| Some(k) != hot)
        .chain(hot.filter(|&k| k < drawn.arrows.len()));
    for k in order {
        let arrow = &drawn.arrows[k];
        if arrow.from == arrow.to {
            continue;
        }
        let is_hot = Some(k) == hot;
        let colour = arrow_hex(picture.arrow_tone(k));
        let c = curve(at, arrow.from, arrow.to, drawn.bends[k]);
        let width = if is_hot { HOT_ARROW_WIDTH } else { ARROW_WIDTH };
        line_of(&mut marks, &c, &view, width, colour);
        marks.push(Mark::Head {
            points: head(&c, is_hot, view.zoom).map(screen),
            colour,
        });
        if is_hot {
            for (x, y, r, alpha) in flow(&c, phase, view.zoom) {
                let (x, y) = screen((x, y));
                marks.push(Mark::Disc {
                    x,
                    y,
                    r: r * view.zoom,
                    rim: 0.0,
                    dash: 0.0,
                    fill: (colour, alpha as f32),
                    stroke: colour,
                });
            }
        }
    }
    // The circles (:858-881).
    let target = picture.target();
    for (i, node) in drawn.nodes.iter().enumerate() {
        let lit = picture.lit(i);
        let hex = node_hex(node);
        let (rim, stroke) = match target {
            Some((t, links)) if t == i && !(links && held) => {
                (TARGET_RIM_WIDTH, if links { OK_GREEN } else { WARN_AMBER })
            }
            _ if picture.chosen_node() == Some(i) => (LIT_RIM_WIDTH, RED),
            _ if lit => (LIT_RIM_WIDTH, TEXT),
            _ => (RIM_WIDTH, hex),
        };
        let (x, y) = screen((at.x[i], at.y[i]));
        marks.push(Mark::Disc {
            x,
            y,
            r: at.r[i] * view.zoom,
            rim,
            dash: if node.group == Group::Ends {
                ENDS_DASHES[0]
            } else {
                0.0
            },
            fill: (hex, fill_alpha(node, lit)),
            stroke,
        });
    }
    // The drop target's ring again, last and just outside it and the visit
    // held over it, which is drawn over the target's own rim once it holds
    // still under the pointer.
    if let (Some(dragged), Some((t, links))) = (picture.dragged(), target)
        && t < drawn.nodes.len()
        && !(links && held)
    {
        let (x, y) = screen((at.x[t], at.y[t]));
        marks.push(Mark::Disc {
            x,
            y,
            r: at.r[t].max(at.r[dragged]) * view.zoom + (LIT_RIM_WIDTH + TARGET_RIM_WIDTH) / 2.0 + 1.0,
            rim: TARGET_RIM_WIDTH,
            dash: 0.0,
            fill: (OK_GREEN, 0.0),
            stroke: if links { OK_GREEN } else { WARN_AMBER },
        });
    }
    Sketch { marks }
}

/// Curve `c` as straight pieces on the screen: an arc in pieces about 6
/// pixels long, 4 to 48 of them.
fn line_of(marks: &mut Vec<Mark>, c: &Curve, view: &Viewport, width: f64, colour: u32) {
    let pieces = match *c {
        Curve::Straight { .. } => 1,
        Curve::Arc { radius, span, .. } => {
            ((span.abs() * radius * view.zoom / 6.0).ceil() as usize).clamp(4, 48)
        }
    };
    let screen = |(x, y): (f64, f64)| view.to_screen(x, y);
    let mut from = screen(c.along(0.0));
    for n in 1..=pieces {
        let to = screen(c.along(n as f64 / pieces as f64));
        marks.push(Mark::Line {
            from,
            to,
            width,
            dash: 0.0,
            colour,
        });
        from = to;
    }
}

/// Where a sketch of `n` nodes draws their circles, for a test: each
/// circle's middle and radius on the screen and the colour of its rim, in
/// the order of the nodes. The drop target's ring outside the circles,
/// which fills nothing, is not one of them.
#[cfg(test)]
pub fn circles(sketch: &Sketch, n: usize) -> Vec<(f64, f64, f64, u32)> {
    let discs: Vec<(f64, f64, f64, u32)> = sketch
        .marks
        .iter()
        .filter_map(|mark| match *mark {
            Mark::Disc {
                x,
                y,
                r,
                rim,
                stroke,
                fill: (_, alpha),
                ..
            } if rim > 0.0 && alpha > 0.0 => Some((x, y, r, stroke)),
            _ => None,
        })
        .collect();
    discs[discs.len().saturating_sub(n)..].to_vec()
}

/// What the canvas is handed: the sketch, compared by what it holds, so
/// that the canvas is drawn again only when something in it moved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Painted(pub Rc<Sketch>);

/// One quad: a disc with a rim, a straight piece of line, or a triangle,
/// in the canvas's pixels, premultiplied. Twenty floats: `a` (two points),
/// `b` (a third point, a size and a rim's width), `c` (the kind and a
/// dash's length), the fill and the stroke.
const FLOATS: usize = 20;

const SHADER: &str = r#"
struct U { size: vec4<f32> }
@group(0) @binding(0) var<uniform> u: U;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) px: vec2<f32>,
    @location(1) @interpolate(flat) a: vec4<f32>,
    @location(2) @interpolate(flat) b: vec4<f32>,
    @location(3) @interpolate(flat) c: vec4<f32>,
    @location(4) @interpolate(flat) fill: vec4<f32>,
    @location(5) @interpolate(flat) stroke: vec4<f32>,
}

@vertex
fn vs(
    @builtin(vertex_index) v: u32,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) c: vec4<f32>,
    @location(3) fill: vec4<f32>,
    @location(4) stroke: vec4<f32>,
) -> Out {
    var lo: vec2<f32>;
    var hi: vec2<f32>;
    if (c.x < 0.5) {
        let reach = b.z + b.w + 1.5;
        lo = a.xy - vec2<f32>(reach);
        hi = a.xy + vec2<f32>(reach);
    } else if (c.x < 1.5) {
        lo = min(a.xy, a.zw) - vec2<f32>(b.z + 1.5);
        hi = max(a.xy, a.zw) + vec2<f32>(b.z + 1.5);
    } else {
        lo = min(min(a.xy, a.zw), b.xy) - vec2<f32>(1.5);
        hi = max(max(a.xy, a.zw), b.xy) + vec2<f32>(1.5);
    }
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let px = mix(lo, hi, corners[v]);
    var out: Out;
    out.position = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.0, 1.0);
    out.px = px;
    out.a = a;
    out.b = b;
    out.c = c;
    out.fill = fill;
    out.stroke = stroke;
    return out;
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.000001), 0.0, 1.0);
    return length(pa - ba * h);
}

fn turn(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    if (in.c.x < 0.5) {
        let d = length(in.px - in.a.xy);
        let r = in.b.z;
        let inside = clamp(r - d + 0.5, 0.0, 1.0);
        var rim = clamp(in.b.w * 0.5 - abs(d - r) + 0.5, 0.0, 1.0);
        if (in.b.w <= 0.0) {
            rim = 0.0;
        }
        if (in.c.y > 0.0) {
            let along = (atan2(in.px.y - in.a.y, in.px.x - in.a.x) + 3.14159265) * r;
            if (fract(along / (2.0 * in.c.y)) > 0.5) {
                rim = 0.0;
            }
        }
        let s = in.stroke * rim;
        return s + in.fill * inside * (1.0 - s.a);
    } else if (in.c.x < 1.5) {
        let d = segment(in.px, in.a.xy, in.a.zw);
        var on = clamp(in.b.z - d + 0.5, 0.0, 1.0);
        if (in.c.y > 0.0) {
            let way = in.a.zw - in.a.xy;
            let along = dot(in.px - in.a.xy, way) / max(length(way), 0.000001);
            if (fract(along / (2.0 * in.c.y)) > 0.5) {
                on = 0.0;
            }
        }
        return in.stroke * on;
    }
    let p = in.px;
    let p0 = in.a.xy;
    let p1 = in.a.zw;
    let p2 = in.b.xy;
    let d = min(min(segment(p, p0, p1), segment(p, p1, p2)), segment(p, p2, p0));
    let s0 = turn(p1 - p0, p - p0);
    let s1 = turn(p2 - p1, p - p1);
    let s2 = turn(p0 - p2, p - p2);
    let inside = (s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0) || (s0 <= 0.0 && s1 <= 0.0 && s2 <= 0.0);
    let signed = select(d, -d, inside);
    return in.fill * clamp(0.5 - signed, 0.0, 1.0);
}
"#;

/// The canvas's painter: a pipeline that draws every mark as an instanced
/// quad, and the buffer of quads, grown when a sketch needs more.
pub struct Quads {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    quads: Option<(wgpu::Buffer, usize)>,
    floats: Vec<f32>,
}

fn premultiplied(hex: u32, alpha: f32) -> [f32; 4] {
    color_alpha(hex, alpha).premultiplied()
}

impl Quads {
    fn quad(&mut self, a: [f32; 4], b: [f32; 4], c: [f32; 2], fill: [f32; 4], stroke: [f32; 4]) {
        self.floats.extend(a);
        self.floats.extend(b);
        self.floats.extend([c[0], c[1], 0.0, 0.0]);
        self.floats.extend(fill);
        self.floats.extend(stroke);
    }

    /// The quads of `sketch`, in pixels of `scale`.
    fn fill_from(&mut self, sketch: &Sketch, scale: f64) {
        self.floats.clear();
        let px = |(x, y): (f64, f64)| ((x * scale) as f32, (y * scale) as f32);
        let size = |v: f64| (v * scale) as f32;
        let none = [0.0; 4];
        for mark in &sketch.marks {
            match *mark {
                Mark::Disc {
                    x,
                    y,
                    r,
                    rim,
                    dash,
                    fill,
                    stroke,
                } => {
                    let (x, y) = px((x, y));
                    self.quad(
                        [x, y, 0.0, 0.0],
                        [0.0, 0.0, size(r), size(rim)],
                        [0.0, size(dash)],
                        premultiplied(fill.0, fill.1),
                        premultiplied(stroke, 1.0),
                    );
                }
                Mark::Line {
                    from,
                    to,
                    width,
                    dash,
                    colour,
                } => {
                    let (from, to) = (px(from), px(to));
                    self.quad(
                        [from.0, from.1, to.0, to.1],
                        [0.0, 0.0, size(width / 2.0), 0.0],
                        [1.0, size(dash)],
                        none,
                        premultiplied(colour, 1.0),
                    );
                }
                Mark::Head { points, colour } => {
                    let [tip, left, right] = points.map(px);
                    self.quad(
                        [tip.0, tip.1, left.0, left.1],
                        [right.0, right.1, 0.0, 0.0],
                        [2.0, 0.0],
                        premultiplied(colour, 1.0),
                        none,
                    );
                }
            }
        }
    }
}

fn bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

impl GpuPaint for Quads {
    type Props = Painted;

    fn new(gpu: &GpuInit<'_>) -> Self {
        let device = gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("graph"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("graph"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("graph"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("graph"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            })),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: (FLOATS * 4) as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4
                    ],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("graph"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("graph"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        Quads {
            pipeline,
            uniforms,
            bind,
            quads: None,
            floats: Vec::new(),
        }
    }

    fn render(&mut self, painted: &Painted, frame: &mut GpuFrame<'_>) {
        self.fill_from(&painted.0, f64::from(frame.scale));
        let count = self.floats.len() / FLOATS;
        if count > 0 {
            if self.quads.as_ref().is_none_or(|(_, room)| *room < count) {
                let room = count.next_power_of_two().max(64);
                let buffer = frame.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("graph quads"),
                    size: (room * FLOATS * 4) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.quads = Some((buffer, room));
            }
            let (buffer, _) = self.quads.as_ref().expect("just made");
            frame.queue.write_buffer(buffer, 0, &bytes(&self.floats));
            let size = [frame.size.0 as f32, frame.size.1 as f32, 0.0, 0.0];
            frame.queue.write_buffer(&self.uniforms, 0, &bytes(&size));
        }
        let mut pass = frame.begin_pass(Some(wgpu::Color::TRANSPARENT));
        let Some((buffer, _)) = self.quads.as_ref().filter(|_| count > 0) else {
            return;
        };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, 0..count as u32);
    }
}
