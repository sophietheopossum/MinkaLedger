//! The overview in a window with no GPU, over the seeded picture's book
//! (`shot::seed`) read in this process, as of 5/12/2026: its sizes against
//! the QML's, what a click, a shift-click, Escape and a right-click do, the
//! chart drawn where the model places it, the readout under the pointer,
//! UPCOMING's rows, the scenarios' chips, and each part with a reply that
//! has not come or does not read.

use super::*;
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book};
use crate::frame::tests::{Open, quads, runs};
use crate::frame::{self, HEIGHT, WIDTH};
use crate::model::chart::{Chart, PAD_LEFT, PAD_RIGHT, PAD_TOP, Plot, readout_at, strokes};
use crate::model::dates::{WIDEST, dmy};
use crate::model::upcoming::Tone;
use crate::shot::seed;
use crate::state::Loaded;
use crate::state::tests::nothing_coming;
use crate::today::tests::day;
use anti_webui::app::headless::{popups_shown, press_key};
use anti_webui::core::event::WindowEvent;
use anti_webui::core::geometry::PointI;
use anti_webui::core::platform::{PlatformRequest, PopupParams};
use anti_webui::core::scene::{PathPaint, Primitive, Scene};
use anti_webui::core::svg::kurbo::PathEl;
use anti_webui::core::tree::NodeKind;
use minka_ledger::Book;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The window over the seeded book, and what has to outlive it.
pub(crate) struct Seeded {
    pub(crate) o: Open,
    scale: f64,
    _book: Rc<RefCell<Option<Book>>>,
    _scratch: Scratch,
}

/// The window at its first size and `scale`, over the seeded book made in
/// a directory of its own named `name`.
pub(crate) fn seeded(name: &str, scale: f64) -> Seeded {
    let scratch = Scratch::new(name);
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    seed(&mut book).unwrap();
    let book = Rc::new(RefCell::new(Some(book)));
    let answering = book.clone();
    let o = Open::built(scale, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| {
            answering
                .borrow_mut()
                .as_mut()
                .expect("the book")
                .call(method, params)
                .map_err(|e| json!({ "code": e.code, "message": e.message }))
        }));
        state.follow_book();
        (state, frame::root(state))
    });
    Seeded {
        o,
        scale,
        _book: book,
        _scratch: scratch,
    }
}

/// What the window's core answers to `method`, which it is asked as a
/// quiet call: the header is left as it is.
pub(crate) fn call(o: &Open, method: &str, params: Value) -> Value {
    let got: Rc<RefCell<Option<crate::core::Reply>>> = Rc::default();
    let kept = got.clone();
    o.state.quiet(method, params, move |reply| {
        *kept.borrow_mut() = Some(reply)
    });
    let reply = got.borrow_mut().take().expect("answered at once");
    reply.unwrap_or_else(|failed| panic!("{method}: {failed}"))
}

/// The window over a stand-in core that answers each method as `answer`
/// says, at scale 1.
fn over(answer: impl Fn(&str, &Value) -> Value + 'static) -> Open {
    Open::built(1.0, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| {
            Ok(answer(method, &params))
        }));
        state.follow_book();
        (state, frame::root(state))
    })
}

/// The reply of `o`'s core that `slot` keeps, read by `read`.
fn answered<T>(
    o: &Open,
    slot: fn(&Loaded) -> &Option<Value>,
    read: fn(&Value) -> Result<T, Unreadable>,
) -> T {
    let loaded = o.state.loaded.get_untracked();
    read(slot(&loaded).as_ref().expect("answered")).expect("it reads")
}

impl Seeded {
    /// An account's id, as the book answered it.
    fn id(&self, name: &str) -> i64 {
        answered(&self.o, |l| &l.balances, reply::balances)
            .iter()
            .find(|account| account.name == name)
            .unwrap_or_else(|| panic!("no account {name}"))
            .account_id
    }

    /// What the model makes of what was answered, for the selection now.
    fn model(&self) -> (Vec<Line>, Vec<UpcomingRow>, Scales) {
        let o = &self.o;
        let selected = o.state.selected.get_untracked();
        let scales = Scales::of(&answered(o, |l| &l.currencies, reply::currencies));
        let projection = answered(o, |l| &l.projection, reply::projection);
        let window = AsOf::of(day(2026, 12, 5));
        let balances = answered(o, |l| &l.balances, reply::balances);
        let lines = Sources {
            window,
            balances: &balances,
            history: &answered(o, |l| &l.history, reply::history),
            projected: &projection.balances,
        }
        .chart_lines(&selected);
        let charted = chart_account_ids(&selected, &balances);
        let rows = group_upcoming(&projection.occurrences, &charted, window.today, &scales);
        (lines, rows, scales)
    }
}

/// Where the text that says `said` and is furthest to the left shows, in
/// physical pixels: for an account, its row in ACCOUNTS.
fn leftmost(o: &mut Open, said: &str) -> RectI {
    o.texts()
        .into_iter()
        .filter(|(text, _)| text == said)
        .map(|(_, rect)| rect)
        .min_by_key(|rect| rect.x)
        .unwrap_or_else(|| panic!("{said:?} does not show"))
}

/// How many texts that say `said` show.
fn count(o: &mut Open, said: &str) -> usize {
    o.texts().iter().filter(|(text, _)| text == said).count()
}

fn centre(rect: RectI) -> PointF {
    PointF::new(
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

thread_local! {
    /// When the last press was, so that no two are a double click.
    static PRESSED_AT: Cell<u32> = const { Cell::new(0) };
}

/// A press and release of `button` in the middle of `rect`, with shift held
/// or not.
fn press(o: &mut Open, rect: RectI, button: PointerButton, shift: bool) {
    let position = centre(rect);
    let modifiers = Modifiers {
        shift,
        ..Modifiers::default()
    };
    o.ui.handle_event(WindowEvent::PointerMoved {
        position,
        modifiers,
    });
    o.ui.update();
    for pressed in [true, false] {
        let time = PRESSED_AT.with(|at| {
            at.set(at.get() + 1_000);
            at.get()
        });
        o.ui.handle_event(WindowEvent::PointerButton {
            position,
            button,
            pressed,
            modifiers,
            time,
        });
        o.ui.update();
    }
}

/// A click on the account named `name` in ACCOUNTS, with shift or not.
fn pick(o: &mut Open, name: &str, shift: bool) {
    let row = leftmost(o, name);
    press(o, row, PointerButton::Primary, shift);
}

fn key(o: &mut Open, named: NamedKey) {
    press_key(&mut o.ui, named);
}

/// The overview's three boxes, left to right and top to bottom: those of
/// `surface` that are not the window's or a panel's.
pub(crate) fn boxes(scene: &Scene) -> Vec<RectI> {
    let mut found: Vec<RectI> = quads(scene)
        .into_iter()
        .filter(|q| q.background == color(SURFACE).snapped() && q.border_widths != [0; 4])
        .map(|q| q.rect)
        .collect();
    found.sort_by_key(|rect| (rect.y, rect.x));
    found
}

/// The chart's box, in physical pixels: where its vectors start.
pub(crate) fn chart_box(o: &mut Open) -> RectI {
    o.ui.update();
    with_doc(|d| {
        d.nodes
            .iter()
            .filter(|(_, node)| node.visible && matches!(node.kind, NodeKind::Svg(_)))
            .filter_map(|(id, _)| d.window_rect(id))
            .next()
            .expect("the chart")
    })
}

/// A shape the scene strokes or fills: its points where they are drawn, in
/// window physical pixels, its colour and its dashes.
#[derive(Debug)]
struct Drawn {
    points: Vec<(f64, f64)>,
    /// The box around its curves: its middle, and half its width.
    middle: (f64, f64),
    reach: f64,
    colour: Color,
    stroked: bool,
    dashes: Option<Vec<f32>>,
}

fn drawn(scene: &Scene) -> Vec<Drawn> {
    fn walk(scene: &Scene, dx: f64, dy: f64, out: &mut Vec<Drawn>) {
        for p in &scene.primitives {
            match p {
                Primitive::Path(path) => {
                    let t = path.transform;
                    let at = |x: f64, y: f64| {
                        (t.a * x + t.c * y + t.e + dx, t.b * x + t.d * y + t.f + dy)
                    };
                    let points = path
                        .geometry
                        .path()
                        .elements()
                        .iter()
                        .filter_map(|el| match el {
                            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(at(p.x, p.y)),
                            _ => None,
                        })
                        .collect();
                    let PathPaint::Color(colour) = &path.paint else {
                        continue;
                    };
                    let bounds = path.geometry.bounds();
                    let (lo, hi) = (at(bounds.x0, bounds.y0), at(bounds.x1, bounds.y1));
                    out.push(Drawn {
                        points,
                        middle: ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0),
                        reach: (hi.0 - lo.0) / 2.0,
                        colour: colour.snapped(),
                        stroked: path.stroke.is_some(),
                        dashes: path
                            .stroke
                            .as_ref()
                            .and_then(|s| s.dashes.as_ref().map(|d| d.to_vec())),
                    });
                }
                Primitive::Layer(l) => walk(
                    &l.content,
                    dx + f64::from(l.origin.x),
                    dy + f64::from(l.origin.y),
                    out,
                ),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(scene, 0.0, 0.0, &mut out);
    out
}

/// Whether two lists of points are the same to a hundredth of a pixel.
fn same(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01)
}

/// What the chart is, laid out: where its box starts in physical pixels,
/// and its plot in logical ones.
fn plot_of(s: &mut Seeded) -> ((f64, f64), Plot) {
    let rect = chart_box(&mut s.o);
    (
        (f64::from(rect.x), f64::from(rect.y)),
        Plot {
            width: f64::from(rect.width) / s.scale,
            height: f64::from(rect.height) / s.scale,
        },
    )
}

#[test]
fn the_overview_is_laid_out_as_the_qmls() {
    for scale in [1.0, 1.25] {
        let mut s = seeded(&format!("overview-layout-{scale}"), scale);
        let px = |logical: f32| (f64::from(logical) * scale).round() as i32;
        let near = |a: i32, b: i32| (a - b).abs() <= 1;
        let scene = s.o.settled();
        let found = boxes(&scene);
        assert_eq!(found.len(), 3, "at {scale}: {found:?}");
        let (accounts, balance, upcoming) = (found[0], found[1], found[2]);
        let at = format!("at {scale}: {found:?}");
        // ACCOUNTS: 260 wide at the window's margin (shell.qml:420, :538).
        assert!(near(accounts.x, px(14.0)), "{at}");
        assert!(near(accounts.width, px(ACCOUNTS_W)), "{at}");
        // BALANCE: 12 to its right, to the other margin.
        assert!(near(balance.x, accounts.x + accounts.width + px(GAP)), "{at}");
        assert!(near(balance.x + balance.width, px(WIDTH as f32 - 14.0)), "{at}");
        assert_eq!((balance.y, balance.height), (accounts.y, accounts.height), "{at}");
        // UPCOMING: 150 high under both, 12 below them, to the bottom
        // margin, as wide as the window inside its margins.
        assert!(near(upcoming.height, px(UPCOMING_H)), "{at}");
        assert!(near(upcoming.y, accounts.y + accounts.height + px(GAP)), "{at}");
        assert!(near(upcoming.y + upcoming.height, px(HEIGHT as f32 - 14.0)), "{at}");
        assert!(near(upcoming.x, accounts.x), "{at}");
        assert!(near(upcoming.x + upcoming.width, balance.x + balance.width), "{at}");
        // What each holds starts 10 in from its edge (shell.qml:546, :777,
        // :1042): the names of the three, and ACCOUNTS' first row 6 under
        // its name's row, 30 high.
        let heading = s.o.text("ACCOUNTS");
        assert!(near(heading.x, accounts.x + px(INSIDE)), "{at}: {heading:?}");
        let middle = heading.y + heading.height / 2;
        assert!(
            (middle - (accounts.y + px(INSIDE) + px(accounts::HEAD_H) / 2)).abs() <= 1,
            "{at}: {heading:?}"
        );
        let name = s.o.text("BALANCE");
        assert!(near(name.x, balance.x + px(INSIDE)), "{at}: {name:?}");
        let name = s.o.text("UPCOMING");
        assert!(near(name.x, upcoming.x + px(INSIDE)), "{at}: {name:?}");
        assert!(near(name.y, upcoming.y + px(INSIDE)), "{at}: {name:?}");
        // The accounts, 26 apart, from 46 under the box's edge, each name 6
        // in from the row's edge (shell.qml:732, :737). The list puts its
        // rows a whole number of pixels apart: at 1.25, 33 for 32.5.
        let rows_top = f64::from(accounts.y) + (f64::from(INSIDE + accounts::HEAD_H) + 6.0) * scale;
        let order: Vec<String> = answered(&s.o, |l| &l.balances, reply::balances)
            .iter()
            .map(|account| account.name.clone())
            .collect();
        for account in ["Current", "Savings", "Travel card", "Card"] {
            let k = order.iter().position(|name| name == account).unwrap();
            let rect = leftmost(&mut s.o, account);
            let expected = rows_top + (k as f64 + 0.5) * f64::from(px(accounts::ROW_H));
            let middle = f64::from(rect.y) + f64::from(rect.height) / 2.0;
            assert!((middle - expected).abs() <= 2.0, "{at}: {account} at {rect:?}, not {expected}");
            assert!(near(rect.x, accounts.x + px(INSIDE + 6.0)), "{at}: {account} {rect:?}");
        }
    }
}

#[test]
fn a_click_chooses_an_account_and_a_shift_click_adds_one_or_takes_it_away() {
    let mut s = seeded("overview-pick", 1.0);
    let (savings, current, card) = (s.id("Savings"), s.id("Current"), s.id("Card"));
    assert!(s.o.says("totals · click an account, shift-click for more"));
    let (name, figure) = (leftmost(&mut s.o, "Savings"), leftmost(&mut s.o, "1250.00"));
    pick(&mut s.o, "Savings", false);
    assert_eq!(s.o.state.selected.get_untracked(), [savings]);
    // The chart draws it alone, named without its currency
    // (shell.qml:832-834), and BALANCE says how to go on.
    assert_eq!(count(&mut s.o, "Savings"), 2, "its row and the legend");
    assert!(s.o.says("shift-click to add or remove, Esc for totals"));
    // Its row is filled `surfaceRaised` (shell.qml:733-734), as wide as the
    // list.
    let row = leftmost(&mut s.o, "Savings");
    let scene = s.o.settled();
    let filled: Vec<RectI> = quads(&scene)
        .into_iter()
        .filter(|q| q.background == color(SURFACE_RAISED).snapped())
        .map(|q| q.rect)
        .collect();
    assert_eq!(filled.len(), 1, "{filled:?}");
    assert_eq!(filled[0].height, accounts::ROW_H as i32);
    assert!(filled[0].y <= row.y && row.y + row.height <= filled[0].y + filled[0].height);
    assert_eq!(filled[0].width, (ACCOUNTS_W - 2.0 * INSIDE) as i32);
    // It is edged in `red`, 1 px all round, and that edge alone is: the
    // fill on `surface` is 1.06:1, and showed barely at all.
    let edged: Vec<(RectI, [i32; 4])> = quads(&scene)
        .into_iter()
        .filter(|q| q.border_color == color(RED).snapped() && q.border_widths != [0; 4])
        .map(|q| (q.rect, q.border_widths))
        .collect();
    assert_eq!(edged, [(filled[0], [1; 4])]);
    // Its name and its balance stay where they were: the edge comes out of
    // the row's padding.
    assert_eq!(row, name);
    assert_eq!(leftmost(&mut s.o, "1250.00"), figure);
    // A shift-click adds one, at the end.
    pick(&mut s.o, "Current", true);
    assert_eq!(s.o.state.selected.get_untracked(), [savings, current]);
    assert!(s.o.says("Savings · GBP") && s.o.says("Current · GBP"));
    // Another takes one away; a click chooses one alone again.
    pick(&mut s.o, "Savings", true);
    assert_eq!(s.o.state.selected.get_untracked(), [current]);
    pick(&mut s.o, "Card", false);
    assert_eq!(s.o.state.selected.get_untracked(), [card]);
    // UPCOMING follows the chart: what is coming on the card alone is its
    // payment, money arriving on it (shell.qml:215-216).
    let (_, rows, _) = s.model();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].amount_text.as_str(), rows[0].tone), ("50.00", Tone::In));
    assert!(s.o.says("Card payment   Current → Card"));
    assert!(!s.o.says("Rent   Current → Rent"));
}

#[test]
fn escape_chooses_none_unless_a_shown_field_is_typed_in_or_another_panel_shows() {
    let scratch = Scratch::new("overview-escape");
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    seed(&mut book).unwrap();
    let book = Rc::new(RefCell::new(Some(book)));
    let answering = book.clone();
    // A field below the window's parts, as a panel's would be, which can be
    // hidden while it keeps the focus.
    let field_shows: Rc<Cell<Option<Signal<bool>>>> = Rc::default();
    let made = field_shows.clone();
    let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| {
            answering
                .borrow_mut()
                .as_mut()
                .expect("the book")
                .call(method, params)
                .map_err(|e| json!({ "code": e.code, "message": e.message }))
        }));
        state.follow_book();
        let shows = signal(true);
        made.set(Some(shows));
        let field = text_input().w(200.0_f32).h(20.0_f32).dyn_style(move |s| {
            if shows.get() { s } else { s.hidden() }
        });
        (state, frame::root(state).child(field))
    });
    let shows = field_shows.get().unwrap();
    let chosen = |o: &Open| o.state.selected.get_untracked();
    // A click on an account, which takes no focus of its own: the window
    // has the keys, and Escape goes back to the totals.
    pick(&mut o, "Savings", false);
    assert_eq!(chosen(&o).len(), 1);
    key(&mut o, NamedKey::Escape);
    assert_eq!(chosen(&o), [0_i64; 0]);
    // While the field is typed in, Escape is the field's.
    pick(&mut o, "Savings", false);
    let field = with_doc(|d| {
        d.nodes
            .iter()
            .filter(|(_, node)| node.visible && node.is_edit())
            .find_map(|(id, _)| d.window_rect(id))
            .expect("the field")
    });
    press(&mut o, field, PointerButton::Primary, false);
    key(&mut o, NamedKey::Escape);
    assert_eq!(chosen(&o).len(), 1, "typed in");
    // Hidden, it keeps the focus but is not typed in (shell.qml:401-412).
    shows.set(false);
    o.ui.update();
    key(&mut o, NamedKey::Escape);
    assert_eq!(chosen(&o), [0_i64; 0]);
    // Another panel: Escape leaves the overview's choice alone.
    pick(&mut o, "Savings", false);
    o.state.open(Panel::Payments);
    key(&mut o, NamedKey::Escape);
    assert_eq!(chosen(&o).len(), 1, "on another panel");
    o.state.open(Panel::Overview);
    key(&mut o, NamedKey::Escape);
    assert_eq!(chosen(&o), [0_i64; 0]);
    drop(o);
    drop(book);
}

/// The menus asked for since the last look.
fn menus_shown(o: &mut Open) -> Vec<PopupParams> {
    popups_shown(&mut o.ui)
}

/// `menu` laid out where a platform with room for it puts it: under the
/// point it hangs from.
fn placed(o: &mut Open, menu: &PopupParams) {
    o.ui.handle_event(WindowEvent::PopupConfigured {
        id: menu.id,
        origin: PointI::new(menu.anchor.x, menu.anchor.y + menu.anchor.height),
        size: menu.wanted,
    });
    o.settled();
}

#[test]
fn a_right_click_offers_the_balance_three_ways_at_the_pointer_and_copies_the_one_chosen() {
    for scale in [1.0, 1.25] {
        let mut s = seeded(&format!("overview-copy-{scale}"), scale);
        s.o.ui.take_requests();
        let row = leftmost(&mut s.o, "Current");
        press(&mut s.o, row, PointerButton::Secondary, false);
        // A right-click chooses nothing.
        assert_eq!(s.o.state.selected.get_untracked(), [0_i64; 0]);
        let shown = menus_shown(&mut s.o);
        assert_eq!(shown.len(), 1, "at {scale}");
        // It hangs from the point that was clicked.
        let at = centre(row);
        assert_eq!(
            shown[0].anchor,
            RectI::new(at.x.round() as i32, at.y.round() as i32, 1, 1),
            "at {scale}"
        );
        placed(&mut s.o, &shown[0]);
        // The three forms, each the text it copies (shell.qml:45-53).
        for form in ["3038.51 GBP", "Current  3038.51 GBP"] {
            assert!(s.o.says(form), "at {scale}: {form}");
        }
        assert_eq!(count(&mut s.o, "3038.51"), 2, "the row's balance and the first form");
        // The second, chosen from the keys: it goes on the clipboard, and
        // the menu closes.
        s.o.ui.take_requests();
        key(&mut s.o, NamedKey::ArrowDown);
        key(&mut s.o, NamedKey::ArrowDown);
        key(&mut s.o, NamedKey::Enter);
        let copied: Vec<(ClipboardKind, String)> = s
            .o
            .ui
            .take_requests()
            .into_iter()
            .filter_map(|r| match r {
                PlatformRequest::SetClipboard { kind, text } => Some((kind, text)),
                _ => None,
            })
            .collect();
        assert_eq!(copied, [(ClipboardKind::Clipboard, "3038.51 GBP".to_owned())]);
        s.o.settled();
        assert!(!s.o.says("Current  3038.51 GBP"), "at {scale}: closed");
    }
}

#[test]
fn a_right_click_on_another_account_while_the_menu_is_open_only_closes_it() {
    // md3e's menus take a press outside them for themselves: the QML let a
    // right-click through to the row under it (shell.qml:1133-1142).
    let mut s = seeded("overview-copy-again", 1.0);
    let row = leftmost(&mut s.o, "Current");
    press(&mut s.o, row, PointerButton::Secondary, false);
    let shown = menus_shown(&mut s.o);
    placed(&mut s.o, &shown[0]);
    assert!(s.o.says("Current  3038.51 GBP"));
    let other = leftmost(&mut s.o, "Savings");
    press(&mut s.o, other, PointerButton::Secondary, false);
    assert!(menus_shown(&mut s.o).is_empty());
    s.o.settled();
    assert!(!s.o.says("Current  3038.51 GBP"));
    assert!(!s.o.says("Savings  1250.00 GBP"));
    // A second right-click opens it.
    press(&mut s.o, other, PointerButton::Secondary, false);
    assert_eq!(menus_shown(&mut s.o).len(), 1);
}

#[test]
fn once_the_copy_menu_has_gone_escape_goes_back_to_the_totals_however_it_went() {
    // The menu has the focus while it is open. As it goes it gives it to
    // the window, so that Escape reaches the window's handler, as the
    // QML's Shortcut did whatever had the focus (shell.qml:393-415, :791).
    let mut s = seeded("overview-copy-escape", 1.0);
    let savings = s.id("Savings");
    for went in ["chosen", "escape", "a press outside it"] {
        pick(&mut s.o, "Savings", false);
        assert_eq!(s.o.state.selected.get_untracked(), [savings], "{went}");
        let row = leftmost(&mut s.o, "Current");
        press(&mut s.o, row, PointerButton::Secondary, false);
        let shown = menus_shown(&mut s.o);
        assert_eq!(shown.len(), 1, "{went}");
        placed(&mut s.o, &shown[0]);
        assert!(s.o.says("Current  3038.51 GBP"), "{went}");
        match went {
            "chosen" => {
                key(&mut s.o, NamedKey::ArrowDown);
                key(&mut s.o, NamedKey::Enter);
            }
            "escape" => key(&mut s.o, NamedKey::Escape),
            _ => {
                let elsewhere = s.o.text("BALANCE");
                press(&mut s.o, elsewhere, PointerButton::Primary, false);
            }
        }
        s.o.settled();
        assert!(!s.o.says("Current  3038.51 GBP"), "{went}: closed");
        // The key or the press that closed it was the menu's alone.
        assert_eq!(s.o.state.selected.get_untracked(), [savings], "{went}");
        key(&mut s.o, NamedKey::Escape);
        assert_eq!(s.o.state.selected.get_untracked(), [0_i64; 0], "{went}");
    }
}

#[test]
fn the_chart_draws_its_axis_today_and_each_line_where_the_model_places_them() {
    for scale in [1.0, 1.25] {
        let mut s = seeded(&format!("overview-chart-{scale}"), scale);
        let scene = s.o.settled();
        let ((x0, y0), plot) = plot_of(&mut s);
        let at = |points: &[(f64, f64)]| -> Vec<(f64, f64)> {
            points
                .iter()
                .map(|&(x, y)| (x0 + x * scale, y0 + y * scale))
                .collect()
        };
        let shapes = drawn(&scene);
        let found = |points: &[(f64, f64)], colour: Color, stroked: bool| {
            shapes
                .iter()
                .any(|d| d.stroked == stroked && d.colour == colour.snapped() && same(&d.points, &at(points)))
        };
        let (lines, _, _) = s.model();
        assert_eq!(lines.len(), 3, "the totals: euros, pounds and what is owed");
        let chart = Chart::of(&lines, day(2026, 12, 5));
        // The zero axis across the plot, and today's line down it, in
        // `line` (ForecastChart.qml:243-275).
        let zero = chart.zero_y(plot);
        assert!(found(&[(PAD_LEFT, zero), (plot.width - PAD_RIGHT, zero)], color(LINE), true), "at {scale}");
        let today = chart.today_x(plot).expect("today is inside the chart");
        assert!(found(&[(today, PAD_TOP), (today, plot.floor())], color(LINE), true), "at {scale}");
        // Each line's history in its colour and its projection faded, and
        // its end's dot (ForecastChart.qml:277-307). The euros have nothing
        // coming, so no projection to stroke; the pounds and the card have.
        let mut projected = 0;
        for (i, line) in lines.iter().enumerate() {
            let hex = chart.stroke_colour(i).unwrap();
            let (past, future) = chart.halves(line);
            assert!(strokes(&past), "{}", line.label);
            assert!(found(&chart.placed(line, &past, plot), color(hex), true), "at {scale}: {}", line.label);
            if strokes(&future) {
                projected += 1;
                assert!(
                    found(
                        &chart.placed(line, &future, plot),
                        color_alpha(hex, plot::FADED),
                        true
                    ),
                    "at {scale}: {}",
                    line.label
                );
            }
            let (x, y, end) = chart.end_dot(i, plot).unwrap();
            let (cx, cy) = (x0 + x * scale, y0 + y * scale);
            let dot = shapes.iter().any(|d| {
                !d.stroked
                    && d.colour == color(end).snapped()
                    && (d.middle.0 - cx).abs() < 0.05
                    && (d.middle.1 - cy).abs() < 0.05
                    && (d.reach - plot::END_DOT * scale).abs() < 0.05
            });
            assert!(dot, "at {scale}: the end of {}", line.label);
        }
        assert_eq!(projected, 2, "at {scale}");
        // The two dates under it, and "today" (ForecastChart.qml:253-274).
        for said in ["5/12/2025", "1/12/2027", "today"] {
            assert!(s.o.says(said), "at {scale}: {said}");
        }
        // Nothing dashed while the pointer is away.
        assert!(shapes.iter().all(|d| d.dashes.is_none()));
    }
}

#[test]
fn under_the_pointer_the_chart_reads_the_day_and_each_lines_balance_on_it() {
    for scale in [1.0, 1.25] {
        let mut s = seeded(&format!("overview-readout-{scale}"), scale);
        s.o.settled();
        let ((x0, y0), plot) = plot_of(&mut s);
        let (lines, _, scales) = s.model();
        let chart = Chart::of(&lines, day(2026, 12, 5));
        // A pointer a third of the way across a day's width after 30/6/2026,
        // 40 down the chart.
        let on = day(2026, 6, 30);
        let x = chart.x(on, plot) + (chart.x(day(2026, 7, 1), plot) - chart.x(on, plot)) / 3.0;
        let pointer = (x, 40.0);
        s.o.ui.handle_event(WindowEvent::PointerMoved {
            position: PointF::new((x0 + x * scale) as f32, (y0 + 40.0 * scale) as f32),
            modifiers: Modifiers::default(),
        });
        let scene = s.o.settled();
        // The day, and each line's balance on it in its currency
        // (ForecastChart.qml:180-196, :364-397).
        assert!(s.o.says("30/6/2026"), "at {scale}: {:?}", s.o.texts());
        // Every total has a point on the window's first day, so each has a
        // row (shell.qml:318-324).
        let rows = chart.readout(on);
        assert_eq!(rows.len(), 3);
        for row in &rows {
            let figure = row.figure(&scales);
            assert!(s.o.says(&figure), "at {scale}: {figure}");
        }
        assert_eq!(count(&mut s.o, "all assets"), 2);
        // The crosshair: dashed 2 and 3 on the day's own x, and a dot on
        // each line at what it held (ForecastChart.qml:309-331).
        let hx = x0 + chart.x(on, plot) * scale;
        let shapes = drawn(&scene);
        let dashed: Vec<&Drawn> = shapes.iter().filter(|d| d.dashes.is_some()).collect();
        assert_eq!(dashed.len(), 1, "at {scale}");
        assert!(
            same(&dashed[0].points, &[(hx, y0 + PAD_TOP * scale), (hx, y0 + plot.floor() * scale)]),
            "at {scale}: {:?}",
            dashed[0].points
        );
        assert_eq!(dashed[0].colour, color(TEXT_FAINT).snapped());
        assert_eq!(chart.marks(on, plot).len(), 3);
        // The readout's box: 12 past the pointer, kept inside the chart.
        let tips: Vec<RectI> = quads(&scene)
            .into_iter()
            .filter(|q| q.background == color(SURFACE_RAISED).snapped())
            .map(|q| q.rect)
            .collect();
        assert_eq!(tips.len(), 1, "at {scale}: {tips:?}");
        let size = (f64::from(tips[0].width) / scale, f64::from(tips[0].height) / scale);
        let (tx, ty) = readout_at(pointer, size, (plot.width, plot.height));
        assert!((f64::from(tips[0].x) - (x0 + tx * scale)).abs() <= 1.0, "at {scale}: {tips:?}");
        assert!((f64::from(tips[0].y) - (y0 + ty * scale)).abs() <= 1.0, "at {scale}: {tips:?}");
        // Away from the chart, it goes.
        s.o.ui.handle_event(WindowEvent::PointerMoved {
            position: PointF::new(2.0, 2.0),
            modifiers: Modifiers::default(),
        });
        s.o.settled();
        assert!(!s.o.says("30/6/2026"), "at {scale}");
    }
}

/// That `rows`, the first of UPCOMING's, show as the model says, in its
/// order: on each line the date, the text, the tag and the amount, each in
/// its colour, and each line a row's height under the one before. The
/// dates are written d/M/yyyy, each at the right of the column of dates, so
/// every one ends where the first does.
fn shown_as_the_models(o: &mut Open, rows: &[UpcomingRow]) {
    let pitch = upcoming::row_height();
    let mut last = None;
    let mut ends = None;
    for row in rows {
        let date = o.text(&dmy(row.value_on));
        assert_eq!(o.drawn_in(date), color(row.date_colour()).snapped(), "{}", row.text());
        let end = date.x + date.width;
        let first = *ends.get_or_insert(end);
        assert!(
            (end - first).abs() <= 1,
            "{}: ends at {end}, not {first}",
            row.text()
        );
        // The rest of the row is on its line.
        let line = date.y + date.height / 2;
        let on_line: Vec<(String, RectI)> = o
            .texts()
            .into_iter()
            .filter(|(_, rect)| (rect.y + rect.height / 2 - line).abs() <= 1 && rect.x > date.x)
            .collect();
        let find = |said: &str| on_line.iter().find(|(text, _)| text == said).map(|(_, rect)| *rect);
        let amount = find(&row.amount_text).unwrap_or_else(|| panic!("{on_line:?}"));
        assert!(find(&row.text()).is_some(), "{on_line:?}");
        assert_eq!(o.drawn_in(amount), color(row.tone.colour()).snapped(), "{}", row.text());
        if let Some((tag, hex)) = row.tag() {
            let tag = find(tag).unwrap_or_else(|| panic!("{on_line:?}"));
            assert_eq!(o.drawn_in(tag), color(hex).snapped(), "{}", row.text());
        }
        // Each a row's height under the one before.
        if let Some(before) = last {
            assert_eq!(f64::from(line - before), f64::from(pitch));
        }
        last = Some(line);
    }
}

#[test]
fn upcomings_rows_are_the_models_in_its_order_with_its_colours() {
    let mut s = seeded("overview-upcoming", 1.0);
    s.o.settled();
    let (_, rows, _) = s.model();
    assert_eq!(rows.len(), 14);
    shown_as_the_models(&mut s.o, &rows[..5]);
    // Dates of three widths among them, 9/12/2026, 20/12/2026 and
    // 1/1/2027: the longest fills the column, which is as wide as the
    // widest date, and the shorter end where it ends.
    let said: Vec<String> = rows[..5].iter().map(|row| dmy(row.value_on)).collect();
    for (date, width) in [("9/12/2026", 9), ("20/12/2026", 10), ("1/1/2027", 8)] {
        assert!(said.iter().any(|said| said == date), "{said:?}");
        assert_eq!(date.len(), width);
    }
    let widest = s.o.text("20/12/2026");
    let column = f64::from(upcoming::date_width()) * s.scale;
    assert!(
        (f64::from(widest.width) - column).abs() <= 1.0,
        "{widest:?} in {column}"
    );
    assert_eq!(WIDEST.len(), 10);
    let narrow = s.o.text("1/1/2027");
    assert!(narrow.x > widest.x, "{narrow:?} {widest:?}");
    assert!((narrow.x + narrow.width - widest.x - widest.width).abs() <= 1);
    // The shop of the 9th first, in the book already; then the card's
    // payment, from one charted account to another; then the rent.
    assert_eq!(rows[0].tag(), Some(("recorded", TEXT_FAINT)));
    assert_eq!(rows[1].tone, Tone::Plain);
    assert!(rows[2..].iter().all(|row| row.text() == "Rent   Current → Rent"));
}

/// A leg of what a stand-in core projects: the slot of recurring payment
/// `series_id` on `on.0`, its money moving on `on.1`, in which `account`
/// (its id, name and currency) moves by `minor`.
fn leg(series_id: i64, description: &str, on: (&str, &str), account: (i64, &str, &str), minor: i64) -> Value {
    json!({ "kind": "series", "series_id": series_id, "occurrence_on": on.0, "value_on": on.1,
            "description": description, "account_id": account.0, "account": account.1,
            "currency": account.2, "amount_minor": minor, "chain_id": null, "chain_seq": null,
            "chain_len": null, "txn_id": null, "scenario_id": null, "amended": false })
}

#[test]
fn upcoming_draws_a_due_a_moved_a_chained_a_converted_and_a_what_if_row_as_the_model_says() {
    // The seeded book has none of these: a stand-in core projects one of
    // each (shell.qml:257-268, :1083, :1089-1093, :1103-1108).
    const CURRENT: (i64, &str, &str) = (1, "Current", "GBP");
    const TRAVEL: (i64, &str, &str) = (2, "Travel card", "EUR");
    const POCKET: (i64, &str, &str) = (4, "Pocket", "GBP");
    const RENT: (i64, &str, &str) = (5, "Rent", "GBP");
    let mut legs = vec![
        // Owed on the 2nd and not recorded: due.
        leg(7, "Phone", ("2026-12-02", "2026-12-02"), CURRENT, -2_000),
        leg(7, "Phone", ("2026-12-02", "2026-12-02"), (3, "Phone", "GBP"), 2_000),
        // Saturday's rent, paid on the Monday.
        leg(4, "Rent", ("2026-12-12", "2026-12-14"), CURRENT, -90_000),
        leg(4, "Rent", ("2026-12-12", "2026-12-14"), RENT, 90_000),
        // Pounds into euros.
        leg(9, "To euros", ("2026-12-20", "2026-12-20"), CURRENT, -10_000),
        leg(9, "To euros", ("2026-12-20", "2026-12-20"), TRAVEL, 11_500),
        // A what-if's.
        leg(10, "Cheaper rent", ("2026-12-28", "2026-12-28"), CURRENT, -70_000),
        leg(10, "Cheaper rent", ("2026-12-28", "2026-12-28"), RENT, 70_000),
    ];
    for what_if in &mut legs[6..] {
        what_if["scenario_id"] = json!(1);
    }
    // Two hops of a chain, through the pocket.
    for (seq, (from, into)) in [(CURRENT, POCKET), (POCKET, (6, "Kid", "GBP"))].into_iter().enumerate() {
        for (account, minor) in [(from, -5_000), (into, 5_000)] {
            let mut hop = leg(11 + seq as i64, "Pocket money", ("2026-12-15", "2026-12-15"), account, minor);
            hop["chain_id"] = json!(2);
            hop["chain_seq"] = json!(seq);
            hop["chain_len"] = json!(2);
            legs.push(hop);
        }
    }
    let projected = json!(legs);
    let currency = |code: &str| json!({ "code": code, "minor_digits": 2, "name": code,
                                        "accounts": 1, "postings": 0, "is_display": true });
    let currencies = json!([currency("GBP"), currency("EUR")]);
    let mut o = over(move |method, params| match method {
        "account.balances" => json!([
            { "account_id": 1, "name": "Current", "kind": "asset", "currency": "GBP",
              "balance_minor": 100_000 },
            { "account_id": 2, "name": "Travel card", "kind": "asset", "currency": "EUR",
              "balance_minor": 20_000 },
            { "account_id": 4, "name": "Pocket", "kind": "asset", "currency": "GBP",
              "balance_minor": 0 },
        ]),
        "currency.list" => currencies.clone(),
        "forecast.project" => json!({ "occurrences": projected.clone(), "balances": [],
                                      "as_of": params["as_of"], "horizon": params["horizon"] }),
        _ => json!([]),
    });
    let balances = answered(&o, |l| &l.balances, reply::balances);
    let scales = Scales::of(&answered(&o, |l| &l.currencies, reply::currencies));
    let projection = answered(&o, |l| &l.projection, reply::projection);
    let charted = chart_account_ids(&[], &balances);
    let rows = group_upcoming(&projection.occurrences, &charted, day(2026, 12, 5), &scales);
    assert_eq!(rows.len(), 5);
    assert!(rows[0].due);
    assert!(rows[1].moved && !rows[1].due);
    assert_eq!(rows[2].chain_len, 2);
    assert_eq!(rows[3].amount_text, "100.00 GBP → 115.00 EUR");
    assert!(rows[4].hypothetical);
    o.settled();
    shown_as_the_models(&mut o, &rows);
}

/// Where the one text that says `said` inside `within` is.
fn inside(o: &mut Open, said: &str, within: RectI) -> RectI {
    let found: Vec<RectI> = o
        .texts()
        .into_iter()
        .filter(|(text, rect)| text == said && holds(within, *rect))
        .map(|(_, rect)| rect)
        .collect();
    assert_eq!(found.len(), 1, "{said:?} shows {} times in {within:?}", found.len());
    found[0]
}

/// Whether `rect` is all inside `outer`.
fn holds(outer: RectI, rect: RectI) -> bool {
    outer.x <= rect.x
        && rect.x + rect.width <= outer.x + outer.width
        && outer.y <= rect.y
        && rect.y + rect.height <= outer.y + outer.height
}

#[test]
fn a_figure_below_zero_is_red_wherever_the_overview_writes_it() {
    // In ACCOUNTS (shell.qml:748-750), the legend (shell.qml:838-843) and
    // the readout (ForecastChart.qml:394), each beside one that is not.
    let mut s = seeded("overview-red", 1.0);
    let scene = s.o.settled();
    let (lines, _, scales) = s.model();
    // ACCOUNTS: the card is owed on, the current account is not.
    let owed = s.o.text("-120.00");
    assert_eq!(s.o.drawn_in(owed), color(RED).snapped());
    let held = s.o.text("3038.51");
    assert_eq!(s.o.drawn_in(held), color(TEXT).snapped());
    // The legend: where each line ends, the pounds' and the card's below
    // zero.
    let balance = boxes(&scene)[1];
    let chips = legend(&lines, &[], &scales);
    assert!(chips.iter().any(|chip| chip.end_colour == RED));
    assert!(chips.iter().any(|chip| chip.end_colour != RED));
    for chip in &chips {
        let end = inside(&mut s.o, &chip.end, balance);
        assert_eq!(s.o.drawn_in(end), color(chip.end_colour).snapped(), "{}", chip.label);
    }
    // The readout on 1/3/2027, after the card's payment: what is owed on
    // it, and the euros.
    let ((x0, y0), plot) = plot_of(&mut s);
    let chart = Chart::of(&lines, day(2026, 12, 5));
    let on = day(2027, 3, 1);
    let x = chart.x(on, plot) + (chart.x(day(2027, 3, 2), plot) - chart.x(on, plot)) / 3.0;
    s.o.ui.handle_event(WindowEvent::PointerMoved {
        position: PointF::new((x0 + x) as f32, (y0 + 40.0) as f32),
        modifiers: Modifiers::default(),
    });
    s.o.settled();
    let rows = chart.readout(on);
    assert!(rows.iter().any(|row| row.figure_colour() == RED));
    assert!(rows.iter().any(|row| row.figure_colour() != RED));
    for row in &rows {
        let figure = s.o.text(&row.figure(&scales));
        assert_eq!(s.o.drawn_in(figure), color(row.figure_colour()).snapped(), "{}", row.label);
    }
}

#[test]
fn a_list_that_scrolls_has_proustites_thumb_and_what_it_shows_keeps_clear_of_it() {
    for scale in [1.0, 1.25] {
        let mut s = seeded(&format!("overview-scroll-{scale}"), scale);
        let px = |logical: f32| (f64::from(logical) * scale).round() as i32;
        let scene = s.o.settled();
        let found = boxes(&scene);
        let (accounts, upcoming) = (found[0], found[2]);
        let thumbs: Vec<RectI> = quads(&scene)
            .into_iter()
            .filter(|q| q.background == scrollbar_fg().snapped())
            .map(|q| q.rect)
            .collect();
        let thumb_in = |list: RectI| thumbs.iter().copied().find(|thumb| holds(list, *thumb));
        // A year of payments is more than UPCOMING's 150 have room for, so
        // it has a bar, with Proustite's thumb.
        assert!(thumb_in(upcoming).is_some(), "at {scale}: {thumbs:?}");
        // At 1 every account fits: no bar, and the balances end 6 in from
        // their rows' edge, as the QML's (shell.qml:738).
        if scale == 1.0 {
            assert_eq!(thumb_in(accounts), None, "{thumbs:?}");
            let held = s.o.text("3038.51");
            let edge = accounts.x + accounts.width - px(INSIDE + 6.0);
            assert!((held.x + held.width - edge).abs() <= 1, "{held:?} {accounts:?}");
        }
        // In a list with a bar, nothing it shows reaches the bar's 12. The
        // list starts 2 above the thumb while it is scrolled to its start.
        for list in [accounts, upcoming] {
            let Some(thumb) = thumb_in(list) else {
                continue;
            };
            let clear = list.x + list.width - px(INSIDE) - px(SCROLLBAR_ZONE);
            for (said, rect) in s.o.texts() {
                if holds(list, rect) && rect.y >= thumb.y - px(2.0) {
                    assert!(
                        rect.x + rect.width <= clear + 1,
                        "at {scale}: {said:?} at {rect:?}, the thumb at {thumb:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn each_reply_is_read_on_its_own_and_one_that_has_not_come_is_none() {
    // shell.qml:137-153: each request sets its own property, so an answer
    // the window cannot use leaves the others as they are.
    let state = AppState::new(Some(named_book()), day(2026, 12, 5));
    let read = Read::of(state);
    let now = move || {
        untrack(|| {
            (
                read.balances.get(),
                read.history.get(),
                read.scenarios.get(),
                read.currencies.get(),
                read.projection.get(),
            )
        })
    };
    assert_eq!(now(), (None, None, None, None, None));
    let gbp = |accounts: i64| {
        json!({ "code": "GBP", "minor_digits": 2, "name": "Pound", "accounts": accounts,
                "postings": 0, "is_display": true })
    };
    state.loaded.set(Loaded {
        balances: Some(json!([])),
        currencies: Some(json!([gbp(0)])),
        projection: Some(json!({ "occurrences": [], "balances": [], "as_of": "2026-12-05",
                                 "horizon": "2027-12-05" })),
        ..Loaded::default()
    });
    let (balances, history, scenarios, currencies, projection) = now();
    assert_eq!(balances, Some(Ok(vec![])));
    assert_eq!((history, scenarios), (None, None));
    assert_eq!(currencies.unwrap().unwrap()[0].code, "GBP");
    assert_eq!(projection.unwrap().unwrap().horizon, day(2027, 12, 5));
    // Each that does not read is its own error, naming its method, and
    // the others are as they would be alone: two read, one not come.
    state.loaded.set(Loaded {
        balances: Some(json!([{ "account_id": 1, "name": "Current", "kind": "asset",
                                "currency": "GBP", "balance_minor": 303_851 }])),
        scenarios: Some(json!([{ "id": 1 }])),
        currencies: Some(json!([gbp(1)])),
        projection: Some(json!({ "occurrences": [], "balances": [] })),
        ..Loaded::default()
    });
    let (balances, history, scenarios, currencies, projection) = now();
    assert_eq!(
        scenarios.unwrap().unwrap_err().to_string(),
        "scenario.list: [0].name is missing"
    );
    assert_eq!(
        projection.unwrap().unwrap_err().to_string(),
        "forecast.project: as_of is missing"
    );
    assert_eq!(balances.unwrap().unwrap()[0].balance_minor, 303_851);
    assert_eq!(currencies.unwrap().unwrap()[0].minor_digits, 2);
    assert_eq!(history, None);
}

#[test]
fn a_scenarios_chip_switches_it_on_and_its_payments_come_and_go() {
    let mut s = seeded("overview-chip", 1.0);
    s.o.settled();
    let what_if = s
        .o
        .state
        .loaded
        .get_untracked()
        .scenarios
        .and_then(|list| list[0]["id"].as_i64())
        .unwrap();
    assert!(!s.o.says("what-if"));
    let chip = s.o.text("A cheaper flat");
    press(&mut s.o, chip, PointerButton::Primary, false);
    assert_eq!(s.o.state.scenarios_on.get_untracked(), [what_if]);
    let scene = s.o.settled();
    // The projection counts it: its rents are in UPCOMING in place of the
    // book's, marked.
    let (_, rows, _) = s.model();
    assert_eq!(rows.len(), 14);
    assert_eq!(rows.iter().filter(|row| row.hypothetical).count(), 12);
    assert!(rows.iter().all(|row| row.amount_text != "-900.00"));
    assert!(s.o.says("what-if"));
    assert!(!s.o.says("-900.00"));
    // On, the chip is filled `red` (Proustite's `selected_container`).
    let label = s.o.text("A cheaper flat");
    let filled = quads(&scene).into_iter().any(|q| {
        q.background == color(RED).snapped()
            && q.rect.x <= label.x
            && label.x + label.width <= q.rect.x + q.rect.width
            && q.rect.y <= label.y
            && label.y + label.height <= q.rect.y + q.rect.height
    });
    assert!(filled);
    // And off again.
    let chip = s.o.text("A cheaper flat");
    press(&mut s.o, chip, PointerButton::Primary, false);
    assert_eq!(s.o.state.scenarios_on.get_untracked(), [0_i64; 0]);
    s.o.settled();
    assert!(!s.o.says("what-if"));
}

#[test]
fn a_name_too_long_for_its_row_is_cut_with_an_ellipsis_before_its_balance() {
    // shell.qml:740-746: `elide: Text.ElideRight`.
    let long = "A savings account with a name far too long for the sidebar";
    let mut o = over(move |method, params| match method {
        "account.balances" => json!([{ "account_id": 1, "name": long, "kind": "asset",
                                       "currency": "GBP", "balance_minor": 303_851 }]),
        "forecast.project" => nothing_coming(params),
        _ => json!([]),
    });
    let (name, figure) = (o.text(long), o.text("3038.51"));
    // It gives way to the balance, which is whole, 5 after it on its line.
    let middle = |rect: RectI| rect.y + rect.height / 2;
    assert!((middle(name) - middle(figure)).abs() <= 1, "{name:?} {figure:?}");
    assert!(name.x + name.width + ROW_SPACING as i32 <= figure.x, "{name:?} {figure:?}");
    assert!(figure.x + figure.width <= (14.0 + ACCOUNTS_W - INSIDE) as i32, "{figure:?}");
    // And is drawn as fewer letters than it has, the last of them "…".
    let scene = o.settled();
    let drawn: usize = runs(&scene)
        .into_iter()
        .filter(|(_, x, y)| *x >= name.x as f32 - 1.0 && *y >= name.y as f32 && *y <= (name.y + name.height) as f32 && *x < figure.x as f32)
        .map(|(run, _, _)| run.glyphs.len())
        .sum();
    assert!(drawn > 5 && drawn < long.chars().count(), "{drawn}");
}

#[test]
fn each_part_stands_on_its_own_when_a_reply_has_not_come_or_does_not_read() {
    // Nothing answered: the three parts and nothing in them.
    let mut o = Open::built(1.0, WIDTH, HEIGHT, || {
        install();
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        (state, frame::root(state))
    });
    for heading in ["ACCOUNTS", "BALANCE", "UPCOMING"] {
        assert!(o.says(heading));
    }
    assert!(!o.texts().iter().any(|(text, _)| text.starts_with("could not read")));
    // The balances do not read: each part that needs them says so, and the
    // scenarios, which did read, have their chip.
    let scenario = json!([{ "id": 1, "name": "A cheaper flat", "note": null,
                             "series_count": 0, "supersedes_count": 0 }]);
    let gbp = json!([{ "code": "GBP", "minor_digits": 2, "name": "Pound", "accounts": 1,
                       "postings": 0, "is_display": true }]);
    let (scenarios, currencies) = (scenario.clone(), gbp.clone());
    let mut o = over(move |method, params| match method {
        "account.balances" => json!([{ "account_id": 1 }]),
        "scenario.list" => scenarios.clone(),
        "currency.list" => currencies.clone(),
        "forecast.project" => nothing_coming(params),
        _ => json!([]),
    });
    let said = "could not read account.balances: [0].name is missing";
    assert_eq!(count(&mut o, said), 3, "{:?}", o.texts());
    assert!(o.says("A cheaper flat"));
    // The currencies do not read: ACCOUNTS writes its balances at 2 digits,
    // as before they are known, and says so; UPCOMING and BALANCE too.
    let mut o = over(move |method, params| match method {
        "account.balances" => json!([{ "account_id": 1, "name": "Yen", "kind": "asset",
                                       "currency": "JPY", "balance_minor": 12_345 }]),
        "currency.list" => json!({ "JPY": 0 }),
        "forecast.project" => nothing_coming(params),
        _ => json!([]),
    });
    assert!(o.says("Yen"));
    assert!(o.says("123.45"));
    let said = "could not read currency.list: the answer is not a list";
    assert_eq!(count(&mut o, said), 3, "{:?}", o.texts());
    // In amber monospace, as the header's error line is.
    let line = leftmost(&mut o, said);
    assert_eq!(o.drawn_in(line), color(WARN_AMBER).snapped());
}
