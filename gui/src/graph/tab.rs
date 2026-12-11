//! The tab itself (modules/GraphPanel.qml:690-1335): its head, the
//! picture and what the pointer does on it, the card by the pointer, the
//! menu of a right-click on an arrow, the side box of what is chosen
//! (`side`), and the line of notes at its foot.
//!
//! The head (:700-744) says GRAPH, how many payments are drawn of how many
//! since when, how to use it, and has "fit" and "shake". The QML's "Done"
//! is not here: the tabs are how the window goes elsewhere.
//!
//! The picture (:751-1018) is a GPU canvas (`paint`), which of the ways
//! the toolkit offers to draw it costs the least each tick (`bench`), with
//! the names under the circles as text over it, and keeps everything it
//! holds in a [`Picture`]. Its simulation steps while the tab shows and it
//! has not come to rest, one step each 16 ms of the frames' time
//! (`layout::due`), at most [`STEPS_AT_MOST`] a frame, and it is fitted
//! [`FIT_AFTER`] after a new picture, as the QML's timers did (:423-434),
//! and again in the canvas's new size when the side box opens or closes
//! (:112-114) and when the line of notes at the foot shows, goes or wraps
//! onto more lines or fewer in front of her, which the QML's did not
//! (:1330-1338): not for the faint line that says the tab waits for
//! another tab's write, and not as she comes back to the tab.
//! The dots along the hot arrow move a step each 33 ms while an arrow is
//! under the pointer or chosen (:436-441); at rest, they are all that
//! moves, and the picture is not worked out again for them, nor for a
//! pointer that moves from nothing to nothing.
//!
//! The pointer (:913-1018): a drag of a circle moves it, and its drop on
//! a visit to the same account links the two payments that make them one
//! stop; a drag of the empty canvas pans; the wheel zooms about the
//! pointer, as does a pinch, which the QML had not; a double click fits;
//! a click chooses a circle or an arrow, or lets it go; a right-click on
//! an arrow opens md3e's menu at the pointer, where the QML drew a box of
//! its own (:1022-1080). Escape closes the menu first, as md3e's menus
//! do, and then the side box, as it clears the overview's selection
//! (shell.qml:393-415), where the QML's Escape did nothing on a panel. A
//! press the window loses the keyboard in the middle of is called off, and
//! a visit held then links nothing.
//!
//! One write is in flight at a time (`saving`, :82), and none is sent
//! while another tab's is (`core::Status::writing_besides`): a drop then
//! links nothing and the line at the foot says the tab waits, as the
//! payments register and the rules list do. When the core stops with a
//! write in flight the line says what the QML said (:121-128). The book is
//! asked again while the tab shows whenever it was written to and when the
//! date turns (:115-130), and what is chosen stays chosen by what it is
//! (`picture`).

use super::layout::{FIT_AFTER, Size, due};
use super::model::{
    Dropped, HINT, NOTHING, Node, Pair, Side, amount, asked, caption, counted, menu_label,
    menu_reason, node_card, radius, route,
};
use super::paint::{Painted, Quads, Sketch, sketch};
use super::picture::{Button, Picture};
use super::shape::{FLOW_EVERY, FLOW_STEP, ZOOM_STEP, logical};
use super::side;
use crate::core::Status;
use crate::kit::buttons;
use crate::kit::focus::a_menu_is_open;
use crate::kit::messages::{Said, WAITING, Write, status_line, write_once};
use crate::kit::register::boxed;
use crate::kit::rows::shown_while;
use crate::kit::tip::{Hang, card};
use crate::model::dates::dmy;
use crate::model::reply::{self, Graph};
use crate::state::{AppState, Panel};
use crate::theme::*;
use crate::today::AsOf;
use anti_webui::core::geometry::Affine;
use anti_webui::core::reactive::{effect_with, on_cleanup};
use anti_webui::prelude::*;
use anti_webui_md3e::components as md3e;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// What links two payments, and what unlinks them (:641, :652).
pub const LINK_METHOD: &str = "link.create";
pub const UNLINK_METHOD: &str = "link.delete";

/// The head's buttons (:729-738).
pub const FIT: &str = "fit";
pub const SHAKE: &str = "shake";

/// Between the parts of the head (:702) and between the picture and the
/// side box (:747).
const HEAD_GAP: f32 = 8.0;
const PICTURE_GAP: f32 = 10.0;
/// The side box's width (:1130).
pub const SIDE_W: f32 = 260.0;
/// The most steps of the simulation one frame takes, however late it
/// comes: the QML's timer fired once for a late tick, not once for each
/// it missed.
pub const STEPS_AT_MOST: u32 = 4;
/// How far a touchpad scrolls, in logical pixels, for a step of the zoom:
/// the QML zoomed a step for each event (:1014-1016), which a touchpad
/// sends dozens of a second.
const TOUCHPAD_STEP: f64 = 40.0;
/// How the card hangs from the pointer (:1085-1086): 16 right of it and
/// down from it, or above it where there is no room under it.
const CARD_HANG: Hang = Hang {
    right: 16.0,
    down: 16.0,
    up: 32.0,
};

/// What the tab holds, which lasts while another tab shows, as the QML's
/// panel did while it was hidden.
#[derive(Clone, Copy)]
pub struct Tab {
    /// The picture, changed in place as the simulation steps and the
    /// pointer moves.
    pub picture: Signal<Picture>,
    /// A link or an unlink is on its way (`saving`, :82).
    pub saving: Signal<bool>,
    /// What the line at the foot says (`note`, :81).
    pub said: Signal<Option<Said>>,
    /// The link whose "unlink" is armed, by its two payments.
    pub armed: Signal<Option<(i64, i64)>>,
    /// Where the menu hangs from, in the window's physical pixels.
    pub menu_at: Signal<Option<RectI>>,
    /// Where the pointer is over the canvas, in its logical pixels.
    pub pointer: Signal<Option<(f64, f64)>>,
    /// How far along their arrow the dots are (`flowPhase`, :110).
    pub flow: Signal<f64>,
    /// The canvas, which the wheel's point is found from.
    pub canvas: NodeRef,
    /// What the book answered before the canvas had a size, drawn once it
    /// has one.
    waiting: Signal<Option<Graph>>,
    /// The last time the book was asked, so that an older answer is let go.
    asked: Signal<u64>,
    /// The side box opened or closed: the picture is fitted into the
    /// canvas once the canvas has its new size.
    refit: Signal<bool>,
    /// How tall the line of notes at the foot was laid out when the canvas
    /// last had a size while the tab showed, 0 while it said nothing:
    /// when it has shown, gone or wrapped otherwise since, the canvas is
    /// shorter or taller, and the picture is fitted into it again. None
    /// until the canvas has had a size since the tab last showed.
    foot: Signal<Option<f32>>,
    /// The line at the foot, measured as the canvas is.
    line: NodeRef,
    core: Status,
}

impl Tab {
    pub fn new(core: Status) -> Tab {
        Tab {
            picture: signal(Picture::new(Size {
                width: 0.0,
                height: 0.0,
            })),
            saving: signal(false),
            said: signal(None),
            armed: signal(None),
            menu_at: signal(None),
            pointer: signal(None),
            flow: signal(0.0),
            canvas: node_ref(),
            waiting: signal(None),
            asked: signal(0),
            refit: signal(false),
            foot: signal(None),
            line: node_ref(),
            core,
        }
    }

    /// A write another tab sent is in flight: one sent now would be done
    /// after it, on a book the picture may no longer show. Tracked.
    pub fn elsewhere(self) -> bool {
        self.core.writing_besides(self.saving.get())
    }

    /// Nothing may be written: the tab's own write is in flight, or
    /// another tab's. Tracked.
    pub fn held(self) -> bool {
        self.saving.get() || self.elsewhere()
    }

    /// What the line at the foot says: that the tab waits while another
    /// tab's write is in flight, or else what it was told to. Tracked.
    pub fn foot_line(self) -> Option<Said> {
        if self.elsewhere() {
            Some(Said::faint(WAITING))
        } else {
            self.said.get()
        }
    }

    /// How tall the line of notes at the foot is laid out now, 0 while it
    /// says nothing; none while it says that the tab waits for another
    /// tab's write instead, which comes and goes by itself in a moment and
    /// is left out. Tracked.
    fn foot_height(self) -> Option<f32> {
        if self.elsewhere() {
            None
        } else if self.said.with(Option::is_none) {
            Some(0.0)
        } else {
            self.line.logical_rect().map(|rect| rect.height)
        }
    }
}

/// The tab, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let t = state.graph;
    follows_the_book(state);
    runs(state);
    fits_round_the_side(state);
    forgets_the_foot_while_hidden(state);
    calls_off_a_press_the_window_loses(state);
    crate::frame::panel_box_headed(head(state))
        .flex_1()
        .min_h(0.0_f32)
        .child(
            div()
                .flex_1()
                .min_h(0.0_f32)
                .flex()
                .flex_row()
                .gap(PICTURE_GAP)
                .child(picture_box(state))
                .child(side::side(state)),
        )
        .child(status_line(move || t.foot_line()).node_ref(t.line))
}

/// Escape on the tab, once md3e's menu has had it: the side box closes.
pub fn escape(state: AppState, key: &KeyboardEvent) {
    if key.key != Key::Named(NamedKey::Escape)
        || key.is_default_prevented()
        || state.panel.get_untracked() != Panel::Graph
        || a_menu_is_open()
    {
        return;
    }
    let t = state.graph;
    if t.picture.with_untracked(Picture::side_open) {
        key.prevent_default();
        t.picture.update(Picture::close_side);
    }
}

/// The book is asked while the tab shows: as it shows, whenever it was
/// written to, and when the date turns (:115-130). As the tab shows, what
/// the line at the foot said goes at once: the answer would take it away
/// a moment later, once the canvas had been measured with it, and its
/// going would fit the picture again (`forgets_the_foot_while_hidden`).
fn follows_the_book(state: AppState) {
    effect_with(move |before: Option<(bool, u64, chrono::NaiveDate)>| {
        let now = (
            state.panel.get() == Panel::Graph,
            state.core.revision.get(),
            state.today.get(),
        );
        if now.0 && before != Some(now) {
            let shown = !before.is_some_and(|before| before.0);
            untrack(|| {
                if shown {
                    state.graph.said.set(None);
                }
                ask(state);
            });
        }
        now
    });
    // What is chosen goes, and with it whatever was armed under it.
    let t = state.graph;
    let chosen = memo(move || t.picture.with(Picture::chosen));
    effect(move || {
        chosen.with(|_| ());
        t.armed.set(None);
    });
}

/// `link.graph`, for the payments since the first day of the year the
/// balance chart looks back over (:132-145, shell.qml:917-919): drawn,
/// and the line cleared; or what went wrong said.
fn ask(state: AppState) {
    let t = state.graph;
    let round = t.asked.get_untracked() + 1;
    t.asked.set(round);
    let from = AsOf::of(state.today.get_untracked()).history_from;
    state.request(reply::GRAPH, asked(from), move |answer| {
        if t.asked.get_untracked() != round {
            return;
        }
        let read = answer
            .map_err(|failed| failed.to_string())
            .and_then(|value| reply::graph(&value).map_err(|why| format!("could not read {why}")));
        batch(|| match read {
            Ok(graph) => {
                t.said.set(None);
                if t.picture.with_untracked(|p| p.size().width > 0.0) {
                    t.picture.update(|p| p.load(graph));
                } else {
                    t.waiting.set(Some(graph));
                }
            }
            Err(why) => t.said.set(Some(Said::error(why))),
        });
    });
}

/// What the frames do while the tab shows: the simulation's steps, the
/// fit after a new picture, and the dots along the hot arrow.
#[derive(Default)]
struct Frames {
    /// Whether the tab is still there: a frame asked for is run even after
    /// the window that asked for it has gone, and then does nothing.
    there: bool,
    /// Whether a frame is asked for.
    running: bool,
    /// The time of the last frame, and what was left over from it toward
    /// the next step: none as they start, so the first frame takes no step,
    /// however long ago the last ran.
    last: Option<Instant>,
    left: Duration,
    flow_left: Duration,
    /// When the picture of a generation is to be fitted.
    fit_at: Option<(u64, Instant)>,
}

/// Whether the picture needs frames: it moves, waits to be fitted, or has
/// dots running along an arrow.
fn moving(picture: &Picture) -> bool {
    !picture.settled() || picture.fit_due() || picture.hot().is_some()
}

/// Frames are asked for while the tab shows and the picture moves, and
/// stop when it rests or the tab is left.
fn runs(state: AppState) {
    let t = state.graph;
    let frames: Rc<RefCell<Frames>> = Rc::new(RefCell::new(Frames {
        there: true,
        ..Frames::default()
    }));
    let gone = frames.clone();
    on_cleanup(move || gone.borrow_mut().there = false);
    effect(move || {
        let wanted = state.panel.get() == Panel::Graph && t.picture.with(moving);
        let mut f = frames.borrow_mut();
        if wanted && !f.running {
            f.running = true;
            f.last = None;
            f.left = Duration::ZERO;
            drop(f);
            next_frame(state, frames.clone());
        }
    });
}

fn next_frame(state: AppState, frames: Rc<RefCell<Frames>>) {
    request_frame(move |now| {
        let t = state.graph;
        let (steps, flows, fit) = {
            let mut f = frames.borrow_mut();
            if !f.there {
                return;
            }
            if state.panel.get_untracked() != Panel::Graph {
                f.running = false;
                return;
            }
            let elapsed = f
                .last
                .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
            f.last = Some(now);
            let (steps, left) = due(elapsed + f.left);
            f.left = if steps > STEPS_AT_MOST {
                Duration::ZERO
            } else {
                left
            };
            let mut flows = 0;
            if t.picture.with_untracked(|p| p.hot().is_some()) {
                f.flow_left += elapsed;
                while f.flow_left >= FLOW_EVERY {
                    f.flow_left -= FLOW_EVERY;
                    flows += 1;
                }
            } else {
                f.flow_left = Duration::ZERO;
            }
            let (due_fit, generation, settled) = t
                .picture
                .with_untracked(|p| (p.fit_due(), p.generation(), p.settled()));
            let fit = if due_fit {
                match f.fit_at {
                    Some((g, at)) if g == generation => now >= at,
                    _ => {
                        f.fit_at = Some((generation, now + FIT_AFTER));
                        false
                    }
                }
            } else {
                f.fit_at = None;
                false
            };
            // At rest a step moves nothing, and the picture is left alone:
            // what moves then is the dots, which only the canvas reads.
            let steps = if settled { 0 } else { steps.min(STEPS_AT_MOST) };
            (steps, flows, fit)
        };
        batch(|| {
            if steps > 0 || fit {
                t.picture.update(|p| {
                    for _ in 0..steps {
                        p.step();
                    }
                    if fit {
                        p.fit();
                    }
                });
            }
            if flows > 0 {
                t.flow
                    .update(|phase| *phase = (*phase + FLOW_STEP * f64::from(flows)) % 1.0);
            }
        });
        let more = t.picture.with_untracked(moving);
        if more {
            next_frame(state, frames);
        } else {
            frames.borrow_mut().running = false;
        }
    });
}

/// A press the window loses the keyboard in the middle of is called off
/// before the toolkit ends it with a release where the pointer last was
/// (`Ui::cancel_press`), which would drop a visit held over another and
/// link the two, where the QML's press was cancelled and linked nothing.
fn calls_off_a_press_the_window_loses(state: AppState) {
    let t = state.graph;
    effect(move || {
        if window_active() {
            return;
        }
        untrack(|| {
            if t.picture.with(|p| p.dragged().is_some() || p.panning()) {
                t.picture.update(Picture::call_off);
            }
        });
    });
}

/// The side box opening or closing fits the picture into what is left of
/// the width (`onSideOpenChanged`, :112-114), once the canvas has its new
/// size.
fn fits_round_the_side(state: AppState) {
    let t = state.graph;
    let open = memo(move || t.picture.with(Picture::side_open));
    effect_with(move |before: Option<bool>| {
        let now = open.get();
        if before.is_some_and(|before| before != now) {
            t.refit.set(true);
        }
        now
    });
}

/// How tall the line at the foot was is let go while another tab shows, so
/// that it is measured afresh once the tab shows again, and what the line
/// said then has gone already (`follows_the_book`): coming back to the tab
/// fits nothing, and the picture is as she left it, zoomed or not; only a
/// line that shows, goes or wraps otherwise in front of her fits it again
/// (Sophie's pick, 11/12/2026).
fn forgets_the_foot_while_hidden(state: AppState) {
    let t = state.graph;
    effect(move || {
        if state.panel.get() != Panel::Graph {
            t.foot.set(None);
        }
    });
}

/// The head (:700-744).
fn head(state: AppState) -> Div {
    let t = state.graph;
    let counts = move || {
        let since = AsOf::of(state.today.get()).history_from;
        t.picture
            .with(|p| counted(p.graph().payments, p.graph().total, Some(since)))
    };
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(HEAD_GAP)
        .whitespace_nowrap()
        .child(section_label(Panel::Graph.title()).flex_none())
        .child(mono_text(counts, FONT_SIZE - 3.0, TEXT_FAINT).flex_none())
        .child(
            ui_text(HINT, FONT_SIZE - 4.0, TEXT_FAINT)
                .flex_1()
                .min_w(0.0_f32)
                .text_ellipsis(),
        )
        .child(
            buttons::outlined(state.keys, FIT, || false)
                .flex_none()
                .on_click(move |_| t.picture.update(Picture::fit)),
        )
        .child(
            buttons::outlined(state.keys, SHAKE, || false)
                .flex_none()
                .on_click(move |_| t.picture.update(Picture::shake)),
        )
}

/// A point of the canvas, in its logical pixels, from a point of the
/// window, in physical ones.
fn on_canvas(t: Tab, at: PointF) -> Option<(f64, f64)> {
    let rect = t.canvas.rect()?;
    let scale = untrack(window_scale).as_f64();
    Some(logical(
        (at.x - rect.x as f32, at.y - rect.y as f32),
        scale,
    ))
}

/// What the canvas draws now: the picture, with the dots along the hot
/// arrow where they are, and the visit a held one would link to not ringed
/// as a link while nothing may be written, for a drop then links nothing.
/// Tracked.
pub fn sketched(t: Tab) -> Sketch {
    let (phase, held) = (t.flow.get(), t.held());
    t.picture.with(|p| sketch(p, phase, held))
}

/// The picture's box (:751-759): `ground`, a line of `line` round it,
/// corners of 5, with the canvas in it, the names over the canvas, the
/// words when there is nothing to draw, the card and the menu.
fn picture_box(state: AppState) -> Div {
    let t = state.graph;
    let room = signal((0.0_f32, 0.0_f32));
    boxed()
        .relative()
        .flex_1()
        .min_w(0.0_f32)
        .min_h(0.0_f32)
        .overflow_hidden()
        .on_resized(move |width, height| room.set_if_changed((width, height)))
        .child(canvas(state))
        .child(names(state))
        .child(
            div()
                .absolute()
                .left(0.0_f32)
                .top(0.0_f32)
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .pointer_events_none()
                .dyn_style(shown_while(move || {
                    t.picture.with(|p| p.drawn().nodes.is_empty())
                }))
                .child(ui_text(NOTHING, FONT_SIZE - 1.0, TEXT_FAINT)),
        )
        .child(tip(state, room))
        .child(menu(state))
}

/// The canvas, and what the pointer does on it (:913-1018).
fn canvas(state: AppState) -> GpuCanvas {
    let t = state.graph;
    let press = move |e: &PointerEvent| {
        if e.button != Some(PointerButton::Primary) {
            return;
        }
        let scale = untrack(window_scale).as_f64();
        let (x, y) = logical((e.local.x, e.local.y), scale);
        t.picture
            .update(|p| p.press(Button::Primary, x, y, e.click_count));
    };
    let moved = move |e: &PointerEvent| {
        let scale = untrack(window_scale).as_f64();
        let (x, y) = logical((e.local.x, e.local.y), scale);
        batch(|| {
            t.pointer.set(Some((x, y)));
            if t.picture.update_untracked(|p| p.moved(x, y)) {
                t.picture.notify();
            }
        });
    };
    let released = move |e: &PointerEvent| {
        if e.button != Some(PointerButton::Primary) {
            return;
        }
        let scale = untrack(window_scale).as_f64();
        let (x, y) = logical((e.local.x, e.local.y), scale);
        match t.picture.update(|p| p.released(x, y)) {
            Dropped::Link(pair) => link(state, pair),
            Dropped::Refused(words) => t.said.set(Some(Said::hint(words))),
            Dropped::Nothing => {}
        }
    };
    let right = move |e: &PointerEvent| {
        if e.button != Some(PointerButton::Secondary) {
            return;
        }
        let scale = untrack(window_scale).as_f64();
        let (x, y) = logical((e.local.x, e.local.y), scale);
        let opened = t.picture.update(|p| {
            p.press(Button::Secondary, x, y, 1);
            p.menu().is_some()
        });
        if opened {
            let (x, y) = (e.position.x.round() as i32, e.position.y.round() as i32);
            t.menu_at.set(Some(RectI::new(x, y, 1, 1)));
        }
    };
    let wheel = move |e: &ScrollEvent| {
        let Some((x, y)) = pointer_position().and_then(|at| on_canvas(t, at)) else {
            return;
        };
        e.stop_propagation();
        let scale = untrack(window_scale).as_f64();
        match e.source {
            ScrollSource::Wheel if e.delta_y != 0.0 => {
                t.picture.update(|p| p.wheel(x, y, e.delta_y < 0.0));
            }
            ScrollSource::Wheel => {}
            _ => {
                let steps = -f64::from(e.delta_y) / scale / TOUCHPAD_STEP;
                if steps != 0.0 {
                    t.picture.update(|p| p.zoom_at(x, y, ZOOM_STEP.powf(steps)));
                }
            }
        }
    };
    let pinch = move |e: &PinchEvent| {
        let scale = untrack(window_scale).as_f64();
        let (x, y) = logical((e.local.x, e.local.y), scale);
        e.stop_propagation();
        if e.scale > 0.0 && e.scale != 1.0 {
            t.picture.update(|p| p.zoom_at(x, y, f64::from(e.scale)));
        }
    };
    gpu_canvas::<Quads>(move || Painted(Rc::new(sketched(t))))
        .node_ref(t.canvas)
        .absolute()
        .left(0.0_f32)
        .top(0.0_f32)
        .w_full()
        .h_full()
        .on_resized(move |width, height| {
            if width <= 0.0 || height <= 0.0 {
                return;
            }
            let size = Size {
                width: f64::from(width),
                height: f64::from(height),
            };
            let (waiting, refit) = (t.waiting.get_untracked(), t.refit.get_untracked());
            // The line of notes at the foot shown, gone or wrapped otherwise
            // since the canvas last had a size (Sophie's answer,
            // 11/12/2026), where the QML fitted nothing; a new picture still
            // to be fitted is fitted at its time, once it has taken shape,
            // in the size the canvas has then.
            let foot = untrack(|| t.foot_height());
            let moved = t
                .foot
                .get_untracked()
                .zip(foot)
                .is_some_and(|(was, now)| was != now);
            batch(|| {
                t.picture.update(|p| {
                    p.resize(size);
                    if let Some(graph) = waiting {
                        p.load(graph);
                    }
                    if refit || (moved && !p.fit_due()) {
                        p.fit();
                    }
                });
                t.waiting.set(None);
                t.refit.set(false);
                if foot.is_some() {
                    t.foot.set(foot);
                }
            });
        })
        .on_pointer_down(press)
        .on_pointer_move(moved)
        .on_pointer_up(released)
        .on_aux_click(right)
        .on_hover(move |inside| {
            if !inside {
                batch(|| {
                    t.pointer.set(None);
                    t.picture.update(Picture::left);
                });
            }
        })
        .on_scroll(wheel)
        .on_pinch(pinch)
        .dyn_style(move |s| {
            let cursor = t.picture.with(|p| {
                if p.dragged().is_some() || p.panning() {
                    CursorIcon::Grabbing
                } else if p.hover_node().is_some() {
                    CursorIcon::Grab
                } else if p.hover_arrow().is_some() {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                }
            });
            s.cursor(cursor)
        })
}

/// The names under the circles, and the captions under those
/// (:883-907): always on a shared node and on one 16 or more across,
/// otherwise only on one under the pointer, chosen or dragged, and on
/// every one at a zoom of 0.9 and closer, so that a year of small visits
/// is not a year of words on top of one another. They are sized in the
/// world, as the QML's were, the smaller the closer it zooms, and so grow
/// on the screen more slowly than the circles.
fn names(state: AppState) -> Svg {
    let t = state.graph;
    let generation = memo(move || t.picture.with(Picture::generation));
    svg()
        .absolute()
        .left(0.0_f32)
        .top(0.0_f32)
        .w_full()
        .h_full()
        .pointer_events_none()
        .child(dyn_view(move || {
            generation.with(|_| ());
            let nodes = untrack(|| t.picture.with(|p| p.drawn().nodes.clone()));
            untrack(|| {
                fragment(
                    nodes
                        .into_iter()
                        .enumerate()
                        .map(|(i, node)| name(t, i, &node).into_view())
                        .collect::<Vec<View>>(),
                )
            })
        }))
}

/// How big a node's name is in the world at `zoom` (:891).
fn name_size(busy: bool, zoom: f64) -> f32 {
    let base = if busy { FONT_SIZE - 2.0 } else { FONT_SIZE - 4.0 };
    (f64::from(base) / zoom.sqrt()).round() as f32
}

/// The name of node `i`, and its caption.
fn name(t: Tab, i: usize, node: &Node) -> svg::Group {
    let busy = node.shared || radius(node) >= 16.0;
    let lit = move || t.picture.with(|p| p.lit(i));
    let zoom = memo(move || t.picture.with(|p| p.view().zoom));
    let size = memo(move || name_size(busy, zoom.get()));
    let said = caption(node);
    let mut group = svg::group()
        .dyn_transform(move || {
            t.picture.with(|p| {
                let at = &p.sim().at;
                if i >= at.x.len() {
                    return Affine::IDENTITY;
                }
                let view = p.view();
                let (x, y) = view.to_screen(at.x[i], at.y[i] + at.r[i] + 3.0);
                Affine::translation(x, y).then_apply(&Affine::scaling(view.zoom, view.zoom))
            })
        })
        .dyn_style(shown_while(move || busy || lit() || zoom.get() >= 0.9))
        .child(
            svg::text(node.account.clone())
                .anchor(svg::TextAnchor::Middle)
                .baseline(svg::TextBaseline::Hanging)
                .font_family(FONT_FAMILY)
                .dyn_style(move |s| {
                    let hex = if busy || lit() { TEXT } else { TEXT_MUTED };
                    s.text_size(size.get()).fill(color(hex))
                }),
        );
    if !said.is_empty() {
        group = group.child(
            svg::group()
                .dyn_transform(move || Affine::translation(0.0, f64::from(size.get()) + 1.0))
                .child(
                    svg::text(said)
                        .anchor(svg::TextAnchor::Middle)
                        .baseline(svg::TextBaseline::Hanging)
                        .font_family(MONO_FAMILY)
                        .fill(color(TEXT_FAINT))
                        .dyn_style(move |s| s.text_size((size.get() - 2.0).max(6.0))),
                ),
        );
    }
    group
}

/// What the card by the pointer says (:1083-1131): of the arrow under
/// it, its words, its date and amount, and from where to where; of the
/// circle under it, its account and what it is. None while a circle is
/// dragged or the canvas panned.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub title: String,
    pub line: String,
    pub route: Option<String>,
}

fn card_of(picture: &Picture, scales: &crate::model::Scales) -> Option<Card> {
    if picture.dragged().is_some() || picture.panning() {
        return None;
    }
    let drawn = picture.drawn();
    if let Some(k) = picture.hover_arrow().filter(|&k| k < drawn.arrows.len()) {
        let arrow = &drawn.arrows[k];
        return Some(Card {
            title: arrow.raw.description.clone(),
            line: format!("{}  {}", dmy(arrow.raw.occurred_on), amount(arrow, scales)),
            route: Some(route(drawn, arrow)),
        });
    }
    let i = picture.hover_node().filter(|&i| i < drawn.nodes.len())?;
    let node = &drawn.nodes[i];
    Some(Card {
        title: node.account.clone(),
        line: node_card(node),
        route: None,
    })
}

/// The card by the pointer, as the payments' and the rules' cards are
/// (`kit::tip::card`): `surfaceRaised`, a line of `line` round it.
fn tip(state: AppState, room: Signal<(f32, f32)>) -> Div {
    let t = state.graph;
    let scales = state.scales();
    let key = memo(move || {
        t.picture.with(|p| {
            (
                p.generation(),
                p.hover_node(),
                p.hover_arrow(),
                p.dragged().is_some() || p.panning(),
            )
        })
    });
    let shown = memo(move || {
        key.with(|_| ());
        let scales = scales.get();
        untrack(|| t.picture.with(|p| card_of(p, &scales)))
    });
    let of = move |f: fn(&Card) -> String| move || shown.with(|c| c.as_ref().map(f).unwrap_or_default());
    card(
        move || {
            shown
                .with(Option::is_some)
                .then(|| t.pointer.get())
                .flatten()
                .map(|(x, y)| (x + 1.0, y + 1.0))
        },
        CARD_HANG,
        move || room.get(),
    )
    .child(ui_text(of(|c| c.title.clone()), FONT_SIZE - 2.0, TEXT))
    .child(mono_text(of(|c| c.line.clone()), FONT_SIZE - 4.0, TEXT_MUTED))
    .child(
        ui_text(
            of(|c| c.route.clone().unwrap_or_default()),
            FONT_SIZE - 4.0,
            TEXT_FAINT,
        )
        .dyn_style(shown_while(move || {
            shown.with(|c| c.as_ref().is_some_and(|c| c.route.is_some()))
        })),
    )
}

/// The menu a right-click on an arrow opens (:1022-1080), md3e's, at the
/// pointer: "split start" and "split end", or "rejoin" for an end pulled
/// out, each off where it cannot be done, with why under it, as the QML
/// greyed it with why after it.
fn menu(state: AppState) -> View {
    let t = state.graph;
    let open = memo(move || t.picture.with(|p| p.menu().map(|m| m.arrow)));
    let last = signal(None::<(usize, u64)>);
    effect(move || {
        if let Some(arrow) = open.get() {
            let generation = untrack(|| t.picture.with(Picture::generation));
            last.set_if_changed(Some((arrow, generation)));
        }
    });
    dyn_view(move || {
        let Some((arrow, _)) = last.get() else {
            return fragment(Vec::<View>::new());
        };
        untrack(|| {
            let items = Side::BOTH
                .iter()
                .filter_map(|&side| {
                    let state_now = t.picture.with(|p| p.side_state(arrow, side))?;
                    let mut item = md3e::menu_item(menu_label(side, state_now))
                        .disabled_when(move || !state_now.can())
                        .on_click(move || {
                            batch(|| {
                                t.picture.update(|p| p.toggle_split(arrow, side));
                                state.keys.focus();
                            })
                        });
                    if let Some(why) = menu_reason(state_now) {
                        item = item.supporting(why);
                    }
                    Some(item)
                })
                .collect::<Vec<_>>();
            md3e::styled_menu(
                move || open.get() == Some(arrow),
                move || {
                    t.picture.update(Picture::close_menu);
                    state.keys.focus();
                },
                vec![items],
                md3e::MenuStyle::new().at(t.menu_at),
            )
            .into_view()
        })
    })
}

/// A drop that links (:636-646): `link.create` with the pair, unless a
/// write is in flight, the tab's or another's, when nothing is sent, as
/// the QML sent nothing while its own was (:637-638).
fn link(state: AppState, pair: Pair) {
    let t = state.graph;
    if untrack(|| t.held()) {
        return;
    }
    write_once(
        state,
        t.saving,
        t.said,
        Write::Change,
        LINK_METHOD,
        pair.params(),
        |_| {},
    );
}

/// A link of the side box taken away (:647-656), by its two payments.
pub fn unlink(state: AppState, (from, to): (i64, i64)) {
    let t = state.graph;
    if untrack(|| t.held()) {
        return;
    }
    write_once(
        state,
        t.saving,
        t.said,
        Write::Change,
        UNLINK_METHOD,
        json!({ "from_txn": from, "to_txn": to }),
        |_| {},
    );
}
