//! The kit's inputs in a window with no GPU: what the keys, the pointer and
//! the clock do to them, and what they say.

use super::arm::{Arming, arming_button};
use super::buttons::{filled_while, row_tick};
use super::date::{NOT_A_DATE, date_field, for_core};
use super::gallery::{Refs, gallery};
use super::messages::{RULES_NOTE, Said, Write, status_line};
use super::money::{Amount, COMMA, PAYMENT, SWAP, money_field, reading};
use super::pickers::{Ask, Choice, PAUSE, Suggesting, Used, account_picker, description_picker};
use crate::core::Core;
use crate::core::tests::{Scratch, book as named_book};
use crate::frame::tests::Open;
use crate::frame::{HEIGHT, WIDTH};
use crate::shot::seed;
use crate::state::AppState;
use crate::theme::*;
use crate::today::tests::day;
use anti_webui::app::headless::{first_frame, glyph_runs, quads};
use anti_webui::core::Ui;
use anti_webui::core::event::{Key, KeyEvent, Modifiers, PointerButton, WindowEvent};
use anti_webui::core::geometry::{PointF, PointI, RectI, Scale, SizeI};
use anti_webui::core::platform::{PlatformRequest, PopupParams};
use anti_webui::core::scene::Scene;
use anti_webui::core::tree::{NodeKind, with_doc};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ButtonStyle, TextFieldStyle, styled_button};
use chrono::NaiveDate;
use minka_ledger::Book;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A window of the window's first size at scale 1, with what `view` builds
/// in it, 20 in from its edges, under a box that takes the focus when
/// nothing else does; and the popups it shows, each shown as soon as it is
/// asked for, where a platform with room for it puts it, and gone when it
/// is closed.
struct Window {
    ui: Ui,
    popups: Vec<PopupParams>,
    /// When the next click is, so no two are a double click.
    time: u32,
}

impl Window {
    fn new(view: impl FnOnce() -> Div + 'static) -> Window {
        let mut ui = Ui::new(move || {
            install();
            div()
                .size_full()
                .p(20.0_f32)
                .flex()
                .flex_col()
                .gap(20.0_f32)
                .focusable()
                .child(view())
        });
        first_frame(&mut ui, SizeI::new(WIDTH, HEIGHT), Scale::ONE);
        let mut w = Window {
            ui,
            popups: Vec::new(),
            time: 0,
        };
        w.settle();
        w
    }

    /// Answers what the window asked of the platform about popups.
    fn sync(&mut self) {
        self.ui.update();
        for request in self.ui.take_requests() {
            match request {
                PlatformRequest::ShowPopup(p) | PlatformRequest::UpdatePopup(p) => {
                    let origin = place(&p);
                    self.ui.handle_event(WindowEvent::PopupConfigured {
                        id: p.id,
                        origin,
                        size: p.wanted,
                    });
                    self.popups.retain(|open| open.id != p.id);
                    self.popups.push(p);
                }
                PlatformRequest::ClosePopup(id) => self.popups.retain(|open| open.id != id),
                _ => {}
            }
        }
        self.ui.update();
        assert!(
            self.popups.len() <= 1,
            "{} popups open at once",
            self.popups.len()
        );
    }

    /// Plays frames until it is at rest, and gives what the popup that is
    /// open shows, if one is.
    fn settle(&mut self) -> Option<Scene> {
        self.sync();
        let start = Instant::now();
        let mut frame = None;
        for t in (0..=1500).step_by(8) {
            let now = start + Duration::from_millis(t);
            self.ui.animate(now);
            self.sync();
            frame = Some(self.ui.paint_frame(now));
        }
        let id = self.popups.first()?.id;
        frame?
            .popups
            .into_iter()
            .find(|(popup, _)| *popup == id)
            .map(|(_, scene)| scene)
    }

    /// The window at rest, without its popups.
    fn scene(&mut self) -> Scene {
        self.settle();
        self.ui.paint(Instant::now() + Duration::from_secs(2))
    }

    fn open(&mut self) -> bool {
        self.sync();
        !self.popups.is_empty()
    }

    /// Where the open popup's content is in the window: its top left.
    fn content(&self) -> (f32, f32) {
        let p = self.popups.first().expect("a popup");
        let at = place(p);
        ((at.x + p.geometry.x) as f32, (at.y + p.geometry.y) as f32)
    }

    /// The middle of the open list's row `i`: md3e's compact rows, 32
    /// high, 2 apart and 2 in from the list's top.
    fn row(&self, i: usize) -> (f32, f32) {
        let (x, y) = self.content();
        (x + 30.0, y + 2.0 + i as f32 * 34.0 + 16.0)
    }

    fn pointer_at(&mut self, x: f32, y: f32) {
        self.ui.handle_event(WindowEvent::PointerMoved {
            position: PointF::new(x, y),
            modifiers: Modifiers::default(),
        });
        self.sync();
    }

    fn click(&mut self, x: f32, y: f32) {
        self.pointer_at(x, y);
        self.time += 1_000;
        for pressed in [true, false] {
            self.ui.handle_event(WindowEvent::PointerButton {
                position: PointF::new(x, y),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
                time: self.time,
            });
            self.sync();
        }
    }

    /// Two clicks at one point 100 ms apart, which the toolkit counts as a
    /// double click.
    fn double_click(&mut self, x: f32, y: f32) {
        self.pointer_at(x, y);
        self.time += 1_000;
        for time in [self.time, self.time + 100] {
            for pressed in [true, false] {
                self.ui.handle_event(WindowEvent::PointerButton {
                    position: PointF::new(x, y),
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                    time,
                });
                self.sync();
            }
        }
        self.time += 100;
    }

    /// A click in the middle of what `node` is.
    fn click_on(&mut self, node: NodeRef) {
        self.sync();
        let r = node.rect().expect("laid out");
        self.click(
            r.x as f32 + r.width as f32 / 2.0,
            r.y as f32 + r.height as f32 / 2.0,
        );
    }

    /// A click where nothing takes the focus but the window's box.
    fn click_away(&mut self) {
        self.click(5.0, 600.0);
    }

    fn key(&mut self, named: NamedKey) {
        for pressed in [true, false] {
            self.ui.handle_event(WindowEvent::Key(KeyEvent {
                key: Key::Named(named),
                text: None,
                modifiers: Modifiers::default(),
                pressed,
                repeat: false,
            }));
        }
        self.sync();
    }

    /// Types `text` into what has the focus, a key at a time.
    fn type_in(&mut self, text: &str) {
        for c in text.chars() {
            for pressed in [true, false] {
                self.ui.handle_event(WindowEvent::Key(KeyEvent {
                    key: Key::Character(c.to_string()),
                    text: pressed.then(|| c.to_string()),
                    modifiers: Modifiers::default(),
                    pressed,
                    repeat: false,
                }));
            }
            self.sync();
        }
    }

    /// Runs the timers due this long from now.
    fn wait(&mut self, ms: u64) {
        self.ui.tick(Instant::now() + Duration::from_millis(ms));
        self.sync();
    }

    /// Every text that shows.
    fn texts(&mut self) -> Vec<String> {
        self.sync();
        with_doc(|d| {
            d.nodes
                .iter()
                .filter(|(_, node)| node.visible)
                .filter_map(|(_, node)| match &node.kind {
                    NodeKind::Text(text) => Some(text.text.clone()),
                    _ => None,
                })
                .collect()
        })
    }

    fn says(&mut self, line: &str) -> bool {
        self.texts().iter().any(|text| text == line)
    }
}

/// What a view hands out of the window it is built in, once it is.
type Made<T> = Rc<Cell<Option<T>>>;

/// Where a platform with room for it puts popup `p`, as `headless` does:
/// where the toolkit says, or under its anchor.
fn place(p: &PopupParams) -> PointI {
    if let Some(at) = p.position {
        return at;
    }
    PointI::new(
        p.anchor.x - p.geometry.x,
        p.anchor.bottom() + p.gap - p.geometry.y,
    )
}

/// What the input `node` holds.
fn typed_in(node: NodeRef) -> String {
    with_doc(|d| {
        node.get()
            .and_then(|id| d.get(id))
            .and_then(|node| node.edit())
            .map(|edit| edit.text.clone())
            .expect("an input")
    })
}

/// What of the input `node`'s text is selected, from where to where, in
/// bytes.
fn selected_in(node: NodeRef) -> (usize, usize) {
    with_doc(|d| {
        node.get()
            .and_then(|id| d.get(id))
            .and_then(|node| node.edit())
            .map(|edit| edit.selection_range())
            .expect("an input")
    })
}

/// The ring the keys draw on the row they are on, if a row has it: md3e's
/// focus ring, `text` in Proustite (`focus_indicator`).
fn ring(scene: &Scene) -> bool {
    quads(scene)
        .iter()
        .any(|q| q.border_color == color(TEXT).snapped() && q.border_widths[0] > 0)
}

/// The rows of a list: md3e's menu's boxes, `surface` in Proustite
/// (`surface_container_low`), or `red` for the one chosen already
/// (`tertiary_container`), 4 in from the list's sides.
fn rows(scene: &Scene, list_width: i32) -> Vec<(i32, Color)> {
    quads(scene)
        .into_iter()
        .filter(|q| q.rect.width == list_width - 8)
        .filter(|q| {
            q.background == color(SURFACE).snapped() || q.background == color(RED).snapped()
        })
        .map(|q| (q.rect.y, q.background))
        .collect()
}

/// Which of a list's rows the keys are on, counted from the top: the one
/// md3e's focus ring is drawn on.
fn lit_row(scene: &Scene, list_width: i32) -> Option<usize> {
    let ring = quads(scene)
        .into_iter()
        .find(|q| q.border_color == color(TEXT).snapped() && q.border_widths[0] > 0)?;
    let middle = ring.rect.y + ring.rect.height / 2;
    rows(scene, list_width)
        .iter()
        .position(|&(y, _)| (y..y + 32).contains(&middle))
}

/// Whether the input `node` has the keys.
fn has_the_keys(node: NodeRef) -> bool {
    with_doc(|d| d.state.focused.is_some() && d.state.focused == node.get())
}

/// How many state layers a scene draws: one on a row under the pointer.
fn state_layers(scene: &Scene) -> usize {
    use anti_webui::core::scene::Primitive;
    scene
        .primitives
        .iter()
        .map(|p| match p {
            Primitive::Shader(_) => 1,
            Primitive::Layer(l) => state_layers(&l.content),
            _ => 0,
        })
        .sum()
}

fn choice(id: i64, name: &str, kind: &str) -> Choice {
    Choice {
        account_id: id,
        name: name.into(),
        kind: kind.into(),
    }
}

/// An account picker of `accounts`, and what it chose, and its input.
fn account_page(accounts: Vec<Choice>) -> (Window, Signal<Option<i64>>, NodeRef) {
    let made: Made<(Signal<Option<i64>>, NodeRef)> = Rc::default();
    let out = made.clone();
    let w = Window::new(move || {
        let (chosen, input) = (signal(None), node_ref());
        out.set(Some((chosen, input)));
        account_picker(
            move || accounts.clone(),
            chosen,
            input,
            TextFieldStyle::new().label("from"),
        )
    });
    let (chosen, input) = made.get().expect("built");
    (w, chosen, input)
}

#[test]
fn typing_rent_then_enter_picks_rent_not_current_account() {
    // The plan's case, AccountPicker.qml:183-188: account 1 has "rent" in
    // its name.
    let (mut w, chosen, input) = account_page(vec![
        choice(1, "Current account", "asset"),
        choice(2, "Rent", "expense"),
    ]);
    assert_eq!(typed_in(input), "");
    w.click_on(input);
    let list = w.settle().expect("the list opens with the focus");
    assert_eq!(rows(&list, 280).len(), 2);
    assert!(ring(&list), "the first row is the one Enter takes");
    w.type_in("rent");
    let list = w.settle().expect("the list");
    assert_eq!(rows(&list, 280).len(), 2);
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(2));
    assert_eq!(typed_in(input), "Rent");
    assert!(!w.open(), "a row taken closes the list");
    // The name taken is chosen whole in the field: what is typed next
    // searches afresh.
    w.type_in("cur");
    assert_eq!(typed_in(input), "cur");
    assert!(w.open());
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(1));
    assert_eq!(typed_in(input), "Current account");
}

#[test]
fn the_account_picker_is_led_by_the_keys_not_the_pointer_and_shows_its_choice_when_left() {
    let (mut w, chosen, input) = account_page(vec![
        choice(1, "Current account", "asset"),
        choice(2, "Rent", "expense"),
        choice(3, "Rentals in", "income"),
    ]);
    w.click_on(input);
    w.type_in("rent");
    let layers = state_layers(&w.settle().expect("the list"));
    // The pointer resting on the third row, Current account, lights it and
    // leaves the keys' row where it was.
    let (x, y) = w.row(2);
    w.pointer_at(x, y);
    let list = w.settle().expect("the list");
    assert_eq!(state_layers(&list), layers + 1, "the row under the pointer");
    w.key(NamedKey::ArrowDown);
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3), "the second, Rentals in");
    // Left, the field shows what is chosen; back in it, the search starts
    // empty, every account offered, the chosen one marked in red and lit,
    // so that Enter would keep it.
    w.click_away();
    assert_eq!(typed_in(input), "Rentals in");
    w.click_on(input);
    assert_eq!(typed_in(input), "");
    let list = w.settle().expect("the list");
    let found = rows(&list, 280);
    assert_eq!(found.len(), 3);
    assert_eq!(
        found.iter().map(|(_, c)| *c).collect::<Vec<_>>(),
        [color(SURFACE), color(SURFACE), color(RED)].map(Color::snapped)
    );
    assert_eq!(lit_row(&list, 280), Some(2));
    // Up moves off it; Escape closes and chooses nothing.
    w.key(NamedKey::ArrowUp);
    w.key(NamedKey::Escape);
    assert!(!w.open());
    assert_eq!(chosen.get_untracked(), Some(3));
    w.click_away();
    assert_eq!(typed_in(input), "Rentals in");
    // A click takes a row.
    w.click_on(input);
    w.settle();
    let (x, y) = w.row(1);
    w.click(x, y);
    assert_eq!(chosen.get_untracked(), Some(2));
    assert_eq!(typed_in(input), "Rent");
    // Chosen from outside, it shows that one.
    w.click_away();
    chosen.set(Some(1));
    w.sync();
    assert_eq!(typed_in(input), "Current account");
    chosen.set(None);
    w.sync();
    assert_eq!(typed_in(input), "");
}

/// Accounts with Card among them, the third.
fn with_card() -> Vec<Choice> {
    vec![
        choice(1, "Current account", "asset"),
        choice(2, "Savings", "asset"),
        choice(3, "Card", "liability"),
        choice(4, "Rent", "expense"),
        choice(5, "Rentals in", "income"),
    ]
}

/// Tab from the window's box, which has the keys after a click away, to
/// the picker, which comes next.
fn tab_in(w: &mut Window, input: NodeRef) {
    w.click_away();
    w.key(NamedKey::Tab);
    assert!(has_the_keys(input), "Tab lands on the picker");
}

#[test]
fn tab_into_a_picker_that_holds_card_then_enter_keeps_card() {
    // Her pick (7/12/2026): the list opens on what is chosen, lit, so
    // Enter keeps it. The QML's opened only on a click, and on its first
    // row (AccountPicker.qml:140-149, :210-215).
    let (mut w, chosen, input) = account_page(with_card());
    chosen.set(Some(3));
    w.sync();
    assert_eq!(typed_in(input), "Card");
    tab_in(&mut w, input);
    assert_eq!(typed_in(input), "", "emptied to search in");
    let list = w.settle().expect("the list opens with the focus");
    let found = rows(&list, 280);
    assert_eq!(found.len(), 5);
    assert_eq!(found[2].1, color(RED).snapped(), "Card is the one chosen");
    assert_eq!(lit_row(&list, 280), Some(2), "and the one lit");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
    assert!(!w.open());
    assert_eq!(typed_in(input), "Card");
    // Down goes on from it, to the account after Card.
    tab_in(&mut w, input);
    w.key(NamedKey::ArrowDown);
    assert_eq!(lit_row(&w.settle().expect("the list"), 280), Some(3));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(4), "Rent");
    // Up, to the one before.
    chosen.set(Some(3));
    tab_in(&mut w, input);
    w.key(NamedKey::ArrowUp);
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(2), "Savings");
    // Typing searches as before, and lights the best match: "rent" and
    // Enter take Rent, not Card.
    chosen.set(Some(3));
    tab_in(&mut w, input);
    w.type_in("rent");
    assert_eq!(lit_row(&w.settle().expect("the list"), 280), Some(0));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(4));
    assert_eq!(typed_in(input), "Rent");
    // Closed by Escape, Down opens it on Card again.
    chosen.set(Some(3));
    tab_in(&mut w, input);
    w.key(NamedKey::Escape);
    assert!(!w.open());
    w.key(NamedKey::ArrowDown);
    assert_eq!(lit_row(&w.settle().expect("the list"), 280), Some(2));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
}

#[test]
fn with_nothing_chosen_tab_then_enter_takes_the_first_as_before() {
    let (mut w, chosen, input) = account_page(with_card());
    tab_in(&mut w, input);
    let list = w.settle().expect("the list opens with the focus");
    assert!(
        rows(&list, 280)
            .iter()
            .all(|(_, c)| *c == color(SURFACE).snapped()),
        "none is chosen"
    );
    assert_eq!(lit_row(&list, 280), Some(0));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(1));
    assert_eq!(typed_in(input), "Current account");
}

#[test]
fn after_a_take_the_list_opens_on_the_account_taken() {
    // Kept by Tab and Enter, Card is in the field, and Down opens the list
    // on it again: Enter keeps it.
    let (mut w, chosen, input) = account_page(with_card());
    chosen.set(Some(3));
    tab_in(&mut w, input);
    w.key(NamedKey::Enter);
    assert_eq!(typed_in(input), "Card");
    assert!(!w.open());
    w.key(NamedKey::ArrowDown);
    let list = w.settle().expect("Down opens the list");
    assert_eq!(rows(&list, 280).len(), 5, "on every account");
    assert_eq!(lit_row(&list, 280), Some(2), "Card lit");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
    assert_eq!(typed_in(input), "Card");
    // A press on the field opens it on Card too.
    w.click_on(input);
    let list = w.settle().expect("the press opens the list");
    assert_eq!(lit_row(&list, 280), Some(2), "Card lit after a press");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
    // Rent taken by a click, Down opens the list on Rent.
    w.click_on(input);
    w.settle();
    let (x, y) = w.row(3);
    w.click(x, y);
    assert_eq!(chosen.get_untracked(), Some(4), "Rent");
    w.key(NamedKey::ArrowDown);
    let list = w.settle().expect("Down opens the list");
    assert_eq!(lit_row(&list, 280), Some(3), "Rent lit");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(4));
    // A space typed over the name searches for nothing: every account,
    // Rent still lit, and Enter keeps it.
    w.type_in(" ");
    assert_eq!(typed_in(input), " ");
    let list = w.settle().expect("typing opens the list");
    assert_eq!(rows(&list, 280).len(), 5, "a space searches for nothing");
    assert_eq!(lit_row(&list, 280), Some(3), "Rent lit with a space");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(4));
    assert_eq!(typed_in(input), "Rent");
    // What is typed then searches as before; and once a row is taken, Down
    // opens the list on it.
    w.type_in("sav");
    assert_eq!(lit_row(&w.settle().expect("the list"), 280), Some(0));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(2), "Savings");
    w.key(NamedKey::ArrowDown);
    let list = w.settle().expect("Down opens the list");
    assert_eq!(lit_row(&list, 280), Some(1), "Savings lit after a search");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(2));
}

#[test]
fn a_list_closed_without_a_pick_puts_card_back() {
    // Her pick (7/12/2026), "Put Card back": a list that closes with no row
    // taken leaves the account chosen in the field, chosen whole as after a
    // take, and the field keeps the keys. The QML's button showed it
    // whenever its list was closed (AccountPicker.qml:124).
    let (mut w, chosen, input) = account_page(with_card());
    chosen.set(Some(3));
    w.sync();
    let card_back = |w: &mut Window, how: &str| {
        assert!(!w.open(), "{how}: closed");
        assert_eq!(typed_in(input), "Card", "{how}");
        assert_eq!(selected_in(input), (0, 4), "{how}: chosen whole");
        assert!(has_the_keys(input), "{how}: the keys stay");
        assert_eq!(chosen.get_untracked(), Some(3), "{how}: still Card");
    };
    // A click into it empties it and opens the list. A click inside the
    // field again only moves the caret: the list stays open, and the field
    // empty. A press outside closes the list and puts Card back.
    w.click_on(input);
    assert_eq!(typed_in(input), "");
    assert!(w.open());
    w.click_on(input);
    assert!(w.open(), "a click in the field keeps the list");
    assert_eq!(typed_in(input), "");
    w.click_away();
    card_back(&mut w, "a press outside");
    // Typing over the name starts a new search; a press outside drops it.
    w.type_in("sa");
    assert_eq!(typed_in(input), "sa");
    let list = w.settle().expect("typing opens the list");
    assert_eq!(rows(&list, 280).len(), 1, "Savings alone");
    w.click_away();
    card_back(&mut w, "sa, then a press outside");
    // Escape drops it too.
    w.type_in("sa");
    assert!(w.open());
    w.key(NamedKey::Escape);
    card_back(&mut w, "sa, then Escape");
    // Down then opens the list on every account with Card lit, as nothing
    // is typed, and Enter keeps Card.
    w.key(NamedKey::ArrowDown);
    let list = w.settle().expect("Down opens the list");
    assert_eq!(rows(&list, 280).len(), 5, "every account");
    assert_eq!(lit_row(&list, 280), Some(2), "Card lit after Escape");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
    assert_eq!(typed_in(input), "Card");
    // A click on the field after a press outside: the same.
    w.type_in("re");
    w.click_away();
    card_back(&mut w, "re, then a press outside");
    w.click_on(input);
    let list = w.settle().expect("a click opens the list");
    assert_eq!(
        lit_row(&list, 280),
        Some(2),
        "Card lit after a press outside"
    );
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(3));
    assert_eq!(typed_in(input), "Card");

    // With nothing chosen the field stays empty, and a search is dropped
    // all the same.
    let (mut w, chosen, input) = account_page(with_card());
    w.click_on(input);
    assert!(w.open());
    w.click_away();
    assert!(!w.open());
    assert_eq!(typed_in(input), "");
    assert!(has_the_keys(input));
    w.type_in("sa");
    w.key(NamedKey::Escape);
    assert!(!w.open());
    assert_eq!(typed_in(input), "");
    assert!(has_the_keys(input));
    assert_eq!(chosen.get_untracked(), None);
    // Then Down opens the list on the first, which Enter takes, as before.
    w.key(NamedKey::ArrowDown);
    assert_eq!(lit_row(&w.settle().expect("the list"), 280), Some(0));
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(1));
}

/// Questions held until a test answers them, each with the text asked.
type Held = Rc<RefCell<Vec<(String, Option<Box<dyn FnOnce(Option<Vec<Used>>)>>)>>>;

fn holding() -> (Ask, Held) {
    let held = Held::default();
    let kept = held.clone();
    let ask: Ask = Rc::new(move |prefix: &str, heard| {
        kept.borrow_mut().push((prefix.to_owned(), Some(heard)));
    });
    (ask, held)
}

/// What a book with these descriptions answers, at once: those with the
/// text in them, without the case of its letters, as the core's `LIKE`
/// finds them (src/entry.rs:985-999).
fn answering(book: &'static [(&'static str, i64)]) -> (Ask, Rc<RefCell<Vec<String>>>) {
    let asked: Rc<RefCell<Vec<String>>> = Rc::default();
    let kept = asked.clone();
    let ask: Ask = Rc::new(
        move |prefix: &str, heard: Box<dyn FnOnce(Option<Vec<Used>>)>| {
            kept.borrow_mut().push(prefix.to_owned());
            let text = prefix.to_ascii_lowercase();
            heard(Some(
                book.iter()
                    .filter(|(description, _)| description.to_ascii_lowercase().contains(&text))
                    .map(|&(description, count)| Used {
                        description: description.into(),
                        count,
                    })
                    .collect(),
            ));
        },
    );
    (ask, asked)
}

const SHOPS: &[(&str, i64)] = &[("Weekly shop", 12), ("Wine", 3), ("Window cleaner", 1)];

/// A description picker over `ask`, with its text, what Enter gave its
/// field, and its input.
struct Describing {
    w: Window,
    text: Signal<String>,
    submitted: Signal<Vec<String>>,
    input: NodeRef,
}

fn describing(ask: Ask) -> Describing {
    let made: Made<(Signal<String>, Signal<Vec<String>>, NodeRef)> = Rc::default();
    let out = made.clone();
    let w = Window::new(move || {
        let (text, submitted, input) = (signal(String::new()), signal(Vec::new()), node_ref());
        out.set(Some((text, submitted, input)));
        description_picker(
            text,
            Suggesting::new(ask),
            TextFieldStyle::new()
                .label("description")
                .input_ref(input)
                .on_submit(move |said| submitted.update(|all| all.push(said.to_owned()))),
        )
    });
    let (text, submitted, input) = made.get().expect("built");
    Describing {
        w,
        text,
        submitted,
        input,
    }
}

#[test]
fn enter_keeps_the_typed_description_until_the_arrows_reach_a_row() {
    let (ask, asked) = answering(SHOPS);
    let mut d = describing(ask);
    d.w.click_on(d.input);
    d.w.type_in("W");
    assert!(!d.w.open(), "nothing asked before the pause");
    d.w.wait(200);
    assert_eq!(*asked.borrow(), ["W"]);
    let list = d.w.settle().expect("the answer shows");
    assert_eq!(rows(&list, 280).len(), 3);
    assert!(!ring(&list), "no row is reached");
    assert!(d.w.says("×12"), "how often each was used");
    d.w.key(NamedKey::Enter);
    assert_eq!(d.text.get_untracked(), "W");
    assert_eq!(d.submitted.get_untracked(), ["W"]);
    assert!(!d.w.open(), "Enter closes the list");
    // Down opens it again on its first row, and Up goes back to what is
    // typed.
    d.w.key(NamedKey::ArrowDown);
    assert!(ring(&d.w.settle().expect("the list")));
    d.w.key(NamedKey::ArrowUp);
    assert!(!ring(&d.w.settle().expect("the list")));
    d.w.key(NamedKey::Enter);
    assert_eq!(d.text.get_untracked(), "W");
    assert_eq!(d.submitted.get_untracked(), ["W", "W"]);
    // Reached with the arrows, the row is taken, and Enter is not the
    // field's.
    d.w.key(NamedKey::ArrowDown);
    d.w.key(NamedKey::ArrowDown);
    d.w.key(NamedKey::Enter);
    assert_eq!(d.text.get_untracked(), "Wine");
    assert_eq!(d.submitted.get_untracked(), ["W", "W"]);
    assert!(!d.w.open());
    // What was shown is gone with it, and nothing more was asked.
    d.w.key(NamedKey::ArrowDown);
    assert!(!d.w.open());
    assert_eq!(*asked.borrow(), ["W"]);
}

#[test]
fn hovering_a_suggestion_lights_it_and_leaves_enter_to_the_typed_text() {
    let (ask, _) = answering(SHOPS);
    let mut d = describing(ask);
    d.w.click_on(d.input);
    d.w.type_in("Wi");
    d.w.wait(200);
    let layers = state_layers(&d.w.settle().expect("the list"));
    let (x, y) = d.w.row(1);
    d.w.pointer_at(x, y);
    let list = d.w.settle().expect("the list");
    assert_eq!(state_layers(&list), layers + 1);
    assert!(!ring(&list), "a hover is no highlight");
    d.w.key(NamedKey::Enter);
    assert_eq!(d.text.get_untracked(), "Wi");
    // Escape closes the list and keeps the text; a click takes a row.
    d.w.key(NamedKey::ArrowDown);
    d.w.key(NamedKey::Escape);
    assert!(!d.w.open());
    assert_eq!(d.text.get_untracked(), "Wi");
    d.w.key(NamedKey::ArrowDown);
    let (x, y) = d.w.row(1);
    d.w.click(x, y);
    assert_eq!(d.text.get_untracked(), "Window cleaner");
}

#[test]
fn the_book_is_asked_once_typing_pauses_for_180_ms() {
    assert_eq!(PAUSE, Duration::from_millis(180));
    let (ask, asked) = answering(SHOPS);
    let mut d = describing(ask);
    d.w.click_on(d.input);
    d.w.type_in("Wee");
    d.w.wait(100);
    assert!(asked.borrow().is_empty(), "not before the pause");
    d.w.wait(200);
    assert_eq!(*asked.borrow(), ["Wee"], "once, for all three keys");
    d.w.type_in("k");
    d.w.wait(100);
    assert_eq!(asked.borrow().len(), 1);
    d.w.wait(200);
    assert_eq!(*asked.borrow(), ["Wee", "Week"]);
    // Typed away and back: the text answered last is not asked again.
    d.w.key(NamedKey::Backspace);
    d.w.type_in("k");
    d.w.wait(200);
    assert_eq!(asked.borrow().len(), 2);
    // Nothing but spaces is no question, and what was shown goes.
    for _ in 0..4 {
        d.w.key(NamedKey::Backspace);
    }
    d.w.type_in("  ");
    d.w.wait(200);
    assert_eq!(asked.borrow().len(), 2);
    assert!(!d.w.open());
}

#[test]
fn a_key_typed_before_the_pause_is_over_puts_the_question_off() {
    let (ask, asked) = answering(SHOPS);
    let mut d = describing(ask);
    d.w.click_on(d.input);
    d.w.type_in("W");
    // Most of a pause, in the clock's own time, which the timers keep.
    std::thread::sleep(Duration::from_millis(150));
    d.w.type_in("e");
    // Past the pause after the first key, within the one after the second:
    // nothing is asked until the second's is over.
    d.w.wait(60);
    assert!(asked.borrow().is_empty(), "{:?}", asked.borrow());
    d.w.wait(200);
    assert_eq!(*asked.borrow(), ["We"]);
}

#[test]
fn only_the_answer_to_the_newest_question_shows() {
    let (ask, held) = holding();
    let s = Suggesting::new(ask);
    let answer = |at: usize, list: Option<&[(&str, i64)]>| {
        let heard = held.borrow_mut()[at].1.take().expect("not answered yet");
        heard(list.map(|list| {
            list.iter()
                .map(|&(description, count)| Used {
                    description: description.into(),
                    count,
                })
                .collect()
        }));
    };
    let shown = || -> Vec<String> {
        s.shown
            .get_untracked()
            .into_iter()
            .map(|used| used.description)
            .collect()
    };
    s.ask_now("W");
    s.ask_now("We");
    // The answer for "We" comes first, then the one for "W", which is
    // dropped: it is for a text that has changed since.
    answer(1, Some(&[("Weekly shop", 12)]));
    assert_eq!(shown(), ["Weekly shop"]);
    answer(0, Some(&[("Weekly shop", 12), ("Wine", 3)]));
    assert_eq!(shown(), ["Weekly shop"]);
    // The text answered last is answered from what is shown.
    s.ask_now(" We ");
    assert_eq!(held.borrow().len(), 2);
    // A suggestion taken overtakes the question on its way.
    s.ask_now("Wi");
    s.taken();
    assert!(shown().is_empty());
    answer(2, Some(&[("Wine", 3)]));
    assert!(shown().is_empty());
    // So does a text cleared to nothing, and the form's clearing.
    s.ask_now("Wo");
    s.ask_now("   ");
    answer(3, Some(&[("Wool", 1)]));
    assert!(shown().is_empty());
    s.ask_now("Wa");
    s.clear();
    answer(4, Some(&[("Water", 1)]));
    assert!(shown().is_empty());
    // A refusal shows nothing, and is asked again next time.
    s.ask_now("X");
    answer(5, None);
    assert!(shown().is_empty());
    s.ask_now("X");
    assert_eq!(held.borrow().len(), 7);
    let asked: Vec<String> = held.borrow().iter().map(|(text, _)| text.clone()).collect();
    assert_eq!(asked, ["W", "We", "Wi", "Wo", "Wa", "X", "X"]);
}

#[test]
fn an_enter_the_account_picker_takes_no_row_with_reaches_nothing_else() {
    type Made4 = (
        Signal<Option<i64>>,
        NodeRef,
        Signal<Vec<String>>,
        Signal<u32>,
    );
    let made: Made<Made4> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (chosen, input) = (signal(Some(2)), node_ref());
        let (submitted, heard) = (signal(Vec::new()), signal(0));
        out.set(Some((chosen, input, submitted, heard)));
        div()
            .on_key_down(move |key| {
                if matches!(key.key, Key::Named(NamedKey::Enter)) {
                    heard.update(|n| *n += 1);
                }
            })
            .child(account_picker(
                || {
                    vec![
                        choice(1, "Current account", "asset"),
                        choice(2, "Rent", "expense"),
                    ]
                },
                chosen,
                input,
                TextFieldStyle::new()
                    .label("from")
                    .on_submit(move |said| submitted.update(|all| all.push(said.to_owned()))),
            ))
    });
    let (chosen, input, submitted, heard) = made.get().expect("built");
    w.click_on(input);
    // Nothing that matches: Enter takes nothing, and neither the field nor
    // what is around it hears it.
    w.type_in("zz");
    assert!(!w.open());
    w.key(NamedKey::Enter);
    // The list closed by Escape, which puts Rent back: the same.
    w.key(NamedKey::Backspace);
    w.key(NamedKey::Backspace);
    w.type_in("cur");
    w.key(NamedKey::Escape);
    assert!(!w.open());
    assert_eq!(typed_in(input), "Rent");
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(2));
    assert_eq!(submitted.get_untracked(), Vec::<String>::new());
    assert_eq!(heard.get_untracked(), 0);
    // An Enter that takes a row is the picker's too: Down opens the list
    // on Rent, and Up goes to Current account.
    w.key(NamedKey::ArrowDown);
    w.key(NamedKey::ArrowUp);
    w.key(NamedKey::Enter);
    assert_eq!(chosen.get_untracked(), Some(1));
    assert_eq!(submitted.get_untracked(), Vec::<String>::new());
    assert_eq!(heard.get_untracked(), 0);
}

/// Descriptions with a "w" in them, more than a list shows at once.
const MANY: &[(&str, i64)] = &[
    ("Wages", 10),
    ("Water", 9),
    ("Wine", 8),
    ("Window cleaner", 7),
    ("Weekly shop", 6),
    ("Wool", 5),
    ("Wifi", 4),
    ("Walnuts", 3),
    ("Wax", 2),
    ("Bowls", 1),
];

/// The box of the list a popup shows: md3e's menu's, `surface` in
/// Proustite (`surface_container_low`), as wide as the field.
fn list_box(scene: &Scene) -> RectI {
    quads(scene)
        .into_iter()
        .find(|q| q.rect.width == 280 && q.background == color(SURFACE).snapped())
        .expect("the list")
        .rect
}

#[test]
fn both_lists_show_seven_rows_before_they_scroll() {
    // Seven of md3e's compact rows, 32 high, with 2 between them and around
    // them, as the QML's lists showed seven of 24.
    let seven = 7 * 32 + 8 * 2;
    let (ask, _) = answering(MANY);
    let mut d = describing(ask);
    d.w.click_on(d.input);
    d.w.type_in("w");
    d.w.wait(200);
    let list = d.w.settle().expect("the list");
    assert_eq!(list_box(&list).height, seven);
    let accounts = (1..=10)
        .map(|id| choice(id, &format!("Account {id}"), "asset"))
        .collect();
    let (mut w, _, input) = account_page(accounts);
    w.click_on(input);
    let list = w.settle().expect("the list");
    assert_eq!(list_box(&list).height, seven);
}

#[test]
fn one_picker_at_most_is_open_in_the_window() {
    // `Window::sync` fails a test at any moment two popups are open.
    let (ask, _) = answering(SHOPS);
    let made: Rc<Cell<Option<(NodeRef, NodeRef, NodeRef)>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (account, description, dated) = (node_ref(), node_ref(), node_ref());
        out.set(Some((account, description, dated)));
        let accounts = || vec![choice(1, "Current", "asset"), choice(2, "Rent", "expense")];
        div()
            .flex()
            .flex_row()
            .gap(20.0_f32)
            .child(account_picker(
                accounts,
                signal(None),
                account,
                TextFieldStyle::new().label("from"),
            ))
            .child(description_picker(
                signal(String::new()),
                Suggesting::new(ask),
                TextFieldStyle::new()
                    .label("description")
                    .input_ref(description),
            ))
            .child(div().node_ref(dated).child(date_field(
                signal("24/12/2026".into()),
                signal(day(2026, 12, 5)),
                || TextFieldStyle::new().label("date"),
            )))
    });
    let (account, description, dated) = made.get().expect("built");
    let popup = |w: &Window| w.popups.first().map(|p| p.id);
    w.click_on(account);
    let accounts = popup(&w).expect("the accounts' list");
    // Into the description, two presses: the first only closes the
    // accounts' list, the second gives the description the keys, and its
    // list comes once something is typed and answered.
    w.click_on(description);
    assert!(!w.open());
    assert!(has_the_keys(account));
    w.click_on(description);
    assert!(has_the_keys(description));
    assert!(!w.open());
    w.type_in("W");
    w.wait(200);
    let descriptions = popup(&w).expect("the descriptions' list");
    assert_ne!(descriptions, accounts);
    // The calendar's button, two presses as well: the description's list
    // goes, then the calendar opens.
    let r = dated.rect().expect("laid out");
    let (x, y) = ((r.x + r.width - 18) as f32, (r.y + 18) as f32);
    w.click(x, y);
    assert!(!w.open());
    w.click(x, y);
    let calendar = popup(&w).expect("the calendar");
    assert_ne!(calendar, descriptions);
    assert!(w.says("December 2026"));
    // A press outside the calendar only closes it; the next opens the
    // accounts' list again.
    w.click_on(account);
    assert!(!w.open());
    w.click_on(account);
    assert!(w.open());
    assert!(!w.says("December 2026"));
}

#[test]
fn a_press_outside_the_descriptions_list_only_closes_it() {
    // Her pick (7/12/2026), as the QML's dismiss layer swallowed it: "the
    // click that closes a dropdown should not also actuate whatever was
    // underneath it" (DescriptionPicker.qml:319-330).
    let (ask, _) = answering(SHOPS);
    let made: Made<(NodeRef, NodeRef, Signal<String>)> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (account, description, text) = (node_ref(), node_ref(), signal(String::new()));
        out.set(Some((account, description, text)));
        let accounts = || vec![choice(1, "Current", "asset"), choice(2, "Rent", "expense")];
        div()
            .flex()
            .flex_row()
            .gap(20.0_f32)
            .child(account_picker(
                accounts,
                signal(None),
                account,
                TextFieldStyle::new().label("from"),
            ))
            .child(description_picker(
                text,
                Suggesting::new(ask),
                TextFieldStyle::new()
                    .label("description")
                    .input_ref(description),
            ))
    });
    let (account, description, text) = made.get().expect("built");
    w.click_on(description);
    w.type_in("W");
    w.wait(200);
    assert!(w.open(), "the descriptions' list");
    // A press on the account picker: the descriptions' list goes, the
    // accounts' does not come, and the description keeps the keys.
    w.click_on(account);
    assert!(!w.open());
    assert!(!has_the_keys(account));
    assert!(has_the_keys(description));
    assert_eq!(text.get_untracked(), "W");
    // The next press is the account picker's: its list opens.
    w.click_on(account);
    assert!(has_the_keys(account));
    assert!(w.open(), "the accounts' list");
    assert_eq!(text.get_untracked(), "W");
}

#[test]
fn a_date_field_shows_dates_as_the_window_does_and_takes_iso_too() {
    let fields: Made<[(Signal<String>, NodeRef); 3]> = Rc::default();
    let out = fields.clone();
    let turning: Made<Signal<NaiveDate>> = Rc::default();
    let told = turning.clone();
    // A today far from the clock's: the calendar is the window's.
    let mut w = Window::new(move || {
        let made = [(); 3].map(|_| (signal(String::new()), node_ref()));
        out.set(Some(made));
        let today = signal(day(2031, 3, 15));
        told.set(Some(today));
        div()
            .flex()
            .flex_row()
            .gap(20.0_f32)
            .children(made.map(|(text, input)| {
                date_field(text, today, move || {
                    TextFieldStyle::new().label("date").input_ref(input)
                })
            }))
    });
    let [
        (iso_typed, iso_input),
        (wrong, wrong_input),
        (empty, empty_input),
    ] = fields.get().expect("built");
    // Typed as the core writes a date: written as the window shows one
    // once entered, and handed to the core as it was typed.
    w.click_on(iso_input);
    w.type_in("2026-12-24");
    assert_eq!(iso_typed.get_untracked(), "2026-12-24");
    w.key(NamedKey::Enter);
    assert_eq!(iso_typed.get_untracked(), "24/12/2026");
    assert_eq!(typed_in(iso_input), "24/12/2026");
    assert_eq!(
        for_core(&iso_typed.get_untracked()).as_deref(),
        Some("2026-12-24")
    );
    // No such day: said under the field once it is left, not before.
    w.click_on(wrong_input);
    w.type_in("31/2/2026");
    assert!(!w.says(NOT_A_DATE));
    w.click_away();
    assert!(w.says(NOT_A_DATE));
    assert_eq!(wrong.get_untracked(), "31/2/2026", "left as typed");
    assert_eq!(for_core(&wrong.get_untracked()), None);
    // Empty is no error, and its calendar opens on the window's today,
    // its weeks from Monday.
    assert_eq!(empty.get_untracked(), "");
    w.click_on(empty_input);
    let r = empty_input.rect().expect("laid out");
    let field_right = r.x + r.width + 34;
    w.click((field_right - 18) as f32, (r.y + r.height / 2) as f32);
    assert!(w.open(), "the calendar");
    assert!(w.says("March 2031"), "{:?}", w.texts());
    let letters: Vec<String> = w
        .texts()
        .into_iter()
        .filter(|text| text.len() == 1 && text.chars().all(|c| c.is_ascii_uppercase()))
        .take(7)
        .collect();
    assert_eq!(letters, ["M", "T", "W", "T", "F", "S", "S"]);
    // The window's date turns: the calendar follows it, and what was typed
    // stays.
    w.key(NamedKey::Escape);
    assert!(!w.open());
    turning.get().expect("built").set(day(2031, 4, 1));
    w.sync();
    assert_eq!(typed_in(iso_input), "24/12/2026");
    assert!(w.says(NOT_A_DATE));
    let r = empty_input.rect().expect("laid out");
    w.click(
        (r.x + r.width + 34 - 18) as f32,
        (r.y + r.height / 2) as f32,
    );
    assert!(w.says("April 2031"), "{:?}", w.texts());
}

/// A money field under the payment's rule, what it reads, at a scale a
/// test may change, and a button a form would bind to it, which is on only
/// while the amount is ready and counts its clicks.
struct Paying {
    w: Window,
    read: Memo<Amount>,
    digits: Signal<u32>,
    input: NodeRef,
    record: NodeRef,
    recorded: Rc<Cell<u32>>,
}

fn paying() -> Paying {
    let made: Made<(Memo<Amount>, Signal<u32>, NodeRef, NodeRef)> = Rc::default();
    let out = made.clone();
    let recorded = Rc::new(Cell::new(0));
    let counting = recorded.clone();
    let w = Window::new(move || {
        let (text, digits) = (signal(String::new()), signal(2));
        let (input, record) = (node_ref(), node_ref());
        let read = reading(text, move || digits.get(), PAYMENT);
        out.set(Some((read, digits, input, record)));
        let ready = move || matches!(read.get(), Amount::Ready(_));
        div()
            .flex()
            .flex_col()
            .gap(20.0_f32)
            .child(money_field(
                text,
                read,
                TextFieldStyle::new().label("amount").input_ref(input),
            ))
            .child(
                div().flex().flex_row().child(
                    div().flex_none().node_ref(record).child(
                        styled_button(
                            "Record",
                            ButtonStyle::filled().disabled_when(move || !ready()),
                        )
                        .on_click(move |_| counting.set(counting.get() + 1)),
                    ),
                ),
            )
    });
    let (read, digits, input, record) = made.get().expect("built");
    Paying {
        w,
        read,
        digits,
        input,
        record,
        recorded,
    }
}

/// Whether the window at rest draws anything in md3e's error colour, a
/// word or the field's outline.
fn in_error_colours(w: &mut Window) -> bool {
    let error = anti_webui_md3e::color_scheme().error.snapped();
    let scene = w.scene();
    glyph_runs(&scene).iter().any(|run| run.color == error)
        || quads(&scene)
            .iter()
            .any(|q| q.border_color == error && q.border_widths[0] > 0)
}

#[test]
fn the_money_fields_words_wait_until_what_is_typed_is_entered() {
    // Her pick (7/12/2026): as md3e's date field waits to say "not a date".
    let mut p = paying();
    p.w.click_on(p.input);
    // 1,234.50 a key at a time: "1,", "1,2" and "1,23" are refused on the
    // way, and nothing is said, in no error colour.
    let mut refused = Vec::new();
    for c in "1,234.50".chars() {
        p.w.type_in(&c.to_string());
        let typed = typed_in(p.input);
        if untrack(|| p.read.get()).refusal().is_some() {
            refused.push(typed.clone());
        }
        assert!(!p.w.says(COMMA), "{typed}");
        assert!(!in_error_colours(&mut p.w), "{typed}");
    }
    assert_eq!(refused, ["1,", "1,2", "1,23"]);
    assert_eq!(untrack(|| p.read.get()), Amount::Ready(123_450));
    // "1,5" and Enter: the comma's words, in the error colours.
    for _ in 0..8 {
        p.w.key(NamedKey::Backspace);
    }
    p.w.type_in("1,5");
    assert!(!p.w.says(COMMA));
    p.w.key(NamedKey::Enter);
    assert!(p.w.says(COMMA));
    assert!(in_error_colours(&mut p.w));
    // Typing again puts them away until the next Enter or leave, and the
    // amount is refused all the while.
    p.w.type_in("0");
    assert_eq!(untrack(|| p.read.get()), Amount::Refused(COMMA.into()));
    assert!(!p.w.says(COMMA));
    assert!(!in_error_colours(&mut p.w));
    // Left for the button, which is off: they show, and the button does
    // nothing.
    p.w.click_on(p.record);
    assert!(!has_the_keys(p.input));
    assert!(p.w.says(COMMA));
    assert!(in_error_colours(&mut p.w));
    assert_eq!(p.recorded.get(), 0);
    // Back in the field, they stay until something is typed; "1,500" is
    // a thousand and a half, ready, and the button is on.
    p.w.click_on(p.input);
    assert!(p.w.says(COMMA));
    p.w.key(NamedKey::End);
    p.w.type_in("0");
    assert_eq!(untrack(|| p.read.get()), Amount::Ready(150_000));
    assert!(!p.w.says(COMMA));
    p.w.click_on(p.record);
    assert_eq!(p.recorded.get(), 1);
    // Every refusal of the field waits so: a payment below zero, and the
    // core's own.
    for (typed, words) in [
        ("-5", SWAP),
        ("1.005", "3 decimal places but the currency allows 2"),
        ("lots", "not a number: \"lots\""),
    ] {
        p.w.click_on(p.input);
        p.w.key(NamedKey::End);
        for _ in 0..typed_in(p.input).len() {
            p.w.key(NamedKey::Backspace);
        }
        p.w.type_in(typed);
        assert_eq!(untrack(|| p.read.get()), Amount::Refused(words.into()));
        assert!(!p.w.says(words), "{typed}");
        assert!(!in_error_colours(&mut p.w), "{typed}");
        p.w.key(NamedKey::Enter);
        assert!(p.w.says(words), "{typed}");
        p.w.click_on(p.record);
        assert_eq!(p.recorded.get(), 1, "{typed}");
    }
}

#[test]
fn an_amount_is_read_again_when_its_scale_changes() {
    let mut p = paying();
    p.w.click_on(p.input);
    p.w.type_in("12.5");
    p.w.key(NamedKey::Enter);
    assert_eq!(untrack(|| p.read.get()), Amount::Ready(1250));
    // Pounds to yen, as a from account in yen is chosen: refused, and said
    // under the field at once, as what is typed was entered; to a dinar's
    // three places, read again.
    p.digits.set(0);
    let refusal = "1 decimal places but the currency allows 0";
    assert_eq!(untrack(|| p.read.get()), Amount::Refused(refusal.into()));
    assert!(p.w.says(refusal));
    p.digits.set(3);
    assert_eq!(untrack(|| p.read.get()), Amount::Ready(12_500));
    assert!(!p.w.says(refusal));
    // The words are md3e's error colour, Proustite's amber, as the field's
    // outline is.
    p.digits.set(0);
    let scene = p.w.scene();
    let amber = color(WARN_AMBER).snapped();
    assert_eq!(anti_webui_md3e::color_scheme().error.snapped(), amber);
    assert!(glyph_runs(&scene).iter().any(|run| run.color == amber));
    // Something typed since, read at a new scale, says nothing until it
    // is entered.
    p.digits.set(2);
    p.w.type_in("5");
    assert_eq!(untrack(|| p.read.get()), Amount::Ready(1255));
    p.digits.set(0);
    let refusal = "2 decimal places but the currency allows 0";
    assert_eq!(untrack(|| p.read.get()), Amount::Refused(refusal.into()));
    assert!(!p.w.says(refusal));
    p.w.key(NamedKey::Enter);
    assert!(p.w.says(refusal));
    p.digits.set(2);
    assert!(!p.w.says(refusal));
    assert!(!in_error_colours(&mut p.w));
}

#[test]
fn the_arming_button_arms_acts_on_the_second_click_and_disarms_after_its_time() {
    type Made = (Signal<bool>, Signal<bool>, Rc<Cell<u32>>, Rc<Cell<u32>>);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (armed, timed) = (signal(false), signal(false));
        let (acted, acted_timed) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        *out.borrow_mut() = Some((armed, timed, acted.clone(), acted_timed.clone()));
        div()
            .flex()
            .flex_row()
            .gap(40.0_f32)
            .child(arming_button(
                Arming::new("×", "sure?"),
                armed,
                move || acted.set(acted.get() + 1),
            ))
            .child(arming_button(
                Arming::new("delete", "delete?").disarm_after(Duration::from_secs(5)),
                timed,
                move || acted_timed.set(acted_timed.get() + 1),
            ))
    });
    let (armed, timed, acted, acted_timed) = made.borrow_mut().take().expect("built");
    let at = text_middle;
    // At rest: its words, on `line`, nothing red.
    assert!(w.says("×"));
    assert_eq!(filled_with(&mut w, RED), 0);
    assert_eq!(filled_with(&mut w, LINE), 2, "md3e's tonal button, at rest");
    let (x, y) = at(&mut w, "×");
    w.click(x, y);
    assert!(armed.get_untracked());
    assert!(w.says("sure?"));
    assert_eq!(acted.get(), 0, "armed, not done");
    assert_eq!(filled_with(&mut w, RED), 1, "armed is red");
    let (x, y) = at(&mut w, "sure?");
    w.click(x, y);
    assert_eq!(acted.get(), 1);
    assert!(!armed.get_untracked());
    assert!(w.says("×"));
    // Its panel disarms it.
    let (x, y) = at(&mut w, "×");
    w.click(x, y);
    armed.set(false);
    assert!(w.says("×"));
    assert_eq!(acted.get(), 1);
    // Without a time it stays armed; with one, it disarms by itself.
    let (x, y) = at(&mut w, "×");
    w.click(x, y);
    let (x, y) = at(&mut w, "delete");
    w.click(x, y);
    assert!(timed.get_untracked());
    w.wait(4_000);
    assert!(timed.get_untracked(), "not yet");
    w.wait(6_000);
    assert!(!timed.get_untracked(), "disarmed");
    assert!(w.says("delete"));
    assert_eq!(acted_timed.get(), 0, "disarming is not acting");
    assert!(armed.get_untracked(), "the other has no time");
}

#[test]
fn a_double_click_only_arms_an_arming_button_and_a_click_after_it_acts() {
    // Sophie's pick, 11/12/2026: one double click from habit used to
    // arm and act at once, deleting an account or reverting an import.
    type Made = (Signal<bool>, Signal<bool>, Signal<bool>, Rc<Cell<u32>>);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (tonal, filled, amber) = (signal(false), signal(false), signal(false));
        let acted = Rc::new(Cell::new(0));
        *out.borrow_mut() = Some((tonal, filled, amber, acted.clone()));
        let (a, b, c) = (acted.clone(), acted.clone(), acted);
        div()
            .flex()
            .flex_row()
            .gap(40.0_f32)
            .child(arming_button(
                Arming::new("×", "sure?"),
                tonal,
                move || a.set(a.get() + 1),
            ))
            .child(arming_button(
                Arming::new("Save", "Confirm").filled(node_ref()),
                filled,
                move || b.set(b.get() + 1),
            ))
            .child(arming_button(
                Arming::new("Delete", "Delete permanently").warning(node_ref()),
                amber,
                move || c.set(c.get() + 1),
            ))
    });
    let (tonal, filled, amber, acted) = made.borrow_mut().take().expect("built");
    let kinds = [
        ("×", "sure?", tonal),
        ("Save", "Confirm", filled),
        ("Delete", "Delete permanently", amber),
    ];
    for (idle, armed_words, armed) in kinds {
        let before = acted.get();
        let (x, y) = text_middle(&mut w, idle);
        w.double_click(x, y);
        assert!(armed.get_untracked(), "{idle:?}: a double click arms it");
        assert!(w.says(armed_words), "{idle:?}");
        assert_eq!(acted.get(), before, "{idle:?}: and does not act");
        let (x, y) = text_middle(&mut w, armed_words);
        w.click(x, y);
        assert_eq!(acted.get(), before + 1, "{idle:?}: a click after it acts");
        assert!(!armed.get_untracked(), "{idle:?}");
    }
}

#[test]
fn the_arming_button_a_form_is_for_is_filled_armed_or_not() {
    // The rules' editor's Save (Sophie's pick, 9/12/2026).
    type Made = (Signal<bool>, Signal<bool>, Rc<Cell<u32>>);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let (armed, off) = (signal(false), signal(false));
        let acted = Rc::new(Cell::new(0));
        *out.borrow_mut() = Some((armed, off, acted.clone()));
        div().flex().flex_row().child(arming_button(
            Arming::new("Save", "Confirm")
                .filled(node_ref())
                .disabled_when(move || off.get()),
            armed,
            move || acted.set(acted.get() + 1),
        ))
    });
    let (armed, off, acted) = made.borrow_mut().take().expect("built");
    let at = text_middle;
    // At rest and armed: md3e's filled button, `red`, where the tonal
    // one is `line`; its words say which.
    assert!(w.says("Save"));
    assert_eq!((filled_with(&mut w, RED), filled_with(&mut w, LINE)), (1, 0));
    let (x, y) = at(&mut w, "Save");
    w.click(x, y);
    assert!(armed.get_untracked() && w.says("Confirm"));
    assert_eq!(acted.get(), 0, "armed, not done");
    assert_eq!((filled_with(&mut w, RED), filled_with(&mut w, LINE)), (1, 0));
    let (x, y) = at(&mut w, "Confirm");
    w.click(x, y);
    assert_eq!(acted.get(), 1);
    assert!(!armed.get_untracked() && w.says("Save"));
    // Its panel disarms it.
    let (x, y) = at(&mut w, "Save");
    w.click(x, y);
    armed.set(false);
    assert!(w.says("Save"));
    // Off, a press neither arms it nor acts.
    off.set(true);
    let (x, y) = at(&mut w, "Save");
    w.click(x, y);
    assert!(!armed.get_untracked());
    assert_eq!(acted.get(), 1);
}

#[test]
fn the_arming_button_in_the_error_colours_is_outlined_then_filled_amber_and_the_keys_follow_it() {
    // The payments' editor's Delete (PaymentsPanel.qml:912-924).
    type Made = (Signal<bool>, Rc<Cell<u32>>);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let armed = signal(false);
        let acted = Rc::new(Cell::new(0));
        *out.borrow_mut() = Some((armed, acted.clone()));
        div().flex().flex_row().child(arming_button(
            Arming::new("Delete", "Delete permanently").warning(node_ref()),
            armed,
            move || acted.set(acted.get() + 1),
        ))
    });
    let (armed, acted) = made.borrow_mut().take().expect("built");
    let at = text_middle;
    // At rest md3e's outlined button, filled with nothing; armed its filled
    // one, `warnAmber`, its words saying which.
    assert!(w.says("Delete") && !w.says("Delete permanently"));
    assert_eq!(filled_with(&mut w, WARN_AMBER), 0);
    let (x, y) = at(&mut w, "Delete");
    w.click(x, y);
    assert!(armed.get_untracked());
    assert!(w.says("Delete permanently") && !w.says("Delete"));
    assert_eq!(acted.get(), 0, "armed, not done");
    assert_eq!(filled_with(&mut w, WARN_AMBER), 1);
    let (x, y) = at(&mut w, "Delete permanently");
    w.click(x, y);
    assert_eq!(acted.get(), 1);
    assert!(!armed.get_untracked() && w.says("Delete"));
    // Its panel disarms it.
    let (x, y) = at(&mut w, "Delete");
    w.click(x, y);
    armed.set(false);
    assert!(w.says("Delete"));
    assert_eq!(filled_with(&mut w, WARN_AMBER), 0);
    // By the keys: the first Space arms it and gives the keys to the armed
    // button, so the second acts.
    w.click_away();
    w.key(NamedKey::Tab);
    w.key(NamedKey::Space);
    assert!(armed.get_untracked() && w.says("Delete permanently"));
    assert_eq!(acted.get(), 1);
    w.key(NamedKey::Space);
    assert_eq!(acted.get(), 2);
    assert!(!armed.get_untracked());
}

#[test]
fn the_button_a_panel_is_for_is_filled_while_it_is_and_outlined_otherwise() {
    // The payments' "Link N" (PaymentsPanel.qml:551-557) and the rules'
    // "+ new" (RulesPanel.qml:407-413).
    type Made = (Signal<bool>, Rc<Cell<u32>>);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let primary = signal(false);
        let acted = Rc::new(Cell::new(0));
        *out.borrow_mut() = Some((primary, acted.clone()));
        div().flex().flex_row().child(filled_while(
            node_ref(),
            move || primary.get(),
            "Link 2",
            || false,
            move || acted.set(acted.get() + 1),
        ))
    });
    let (primary, acted) = made.borrow_mut().take().expect("built");
    assert_eq!(filled_with(&mut w, RED), 0, "outlined");
    let (x, y) = text_middle(&mut w, "Link 2");
    w.click(x, y);
    assert_eq!(acted.get(), 1);
    primary.set(true);
    assert_eq!(filled_with(&mut w, RED), 1, "filled");
    let (x, y) = text_middle(&mut w, "Link 2");
    w.click(x, y);
    assert_eq!(acted.get(), 2);
    primary.set(false);
    assert_eq!(filled_with(&mut w, RED), 0, "outlined again");
}

/// How many boxes of the window at rest are filled with `hex`.
fn filled_with(w: &mut Window, hex: u32) -> usize {
    let scene = w.scene();
    quads(&scene)
        .iter()
        .filter(|q| q.background == color(hex).snapped() && !q.rect.is_empty())
        .count()
}

/// Where the middle of the text that says `said` is.
fn text_middle(w: &mut Window, said: &str) -> (f32, f32) {
    w.sync();
    with_doc(|d| {
        d.nodes
            .iter()
            .filter(|(_, node)| node.visible)
            .find_map(|(id, node)| match &node.kind {
                NodeKind::Text(text) if text.text == said => d.window_rect(id),
                _ => None,
            })
            .map(|r| {
                (
                    r.x as f32 + r.width as f32 / 2.0,
                    r.y as f32 + r.height as f32 / 2.0,
                )
            })
            .unwrap_or_else(|| panic!("no {said:?}"))
    })
}

#[test]
fn a_status_line_says_its_words_in_its_tone_and_takes_no_room_with_none() {
    let made: Rc<Cell<Option<Signal<Option<Said>>>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let said = signal(None);
        out.set(Some(said));
        status_line(move || said.get())
    });
    let said = made.get().expect("built");
    assert!(w.texts().is_empty());
    let words = Write::Change.stopped();
    // An error is amber, as a hint is (her pick, 7/12/2026).
    for (line, hex) in [
        (Said::error(words), WARN_AMBER),
        (Said::done("saved"), OK_GREEN),
        (Said::hint("from and to must differ"), WARN_AMBER),
    ] {
        let text = line.text.clone();
        said.set(Some(line));
        assert!(w.says(&text));
        let scene = w.scene();
        let runs = glyph_runs(&scene);
        assert!(!runs.is_empty());
        assert!(
            runs.iter().all(|run| run.color == color(hex).snapped()),
            "{text}"
        );
        assert!(runs.iter().all(|run| run.size == FONT_SIZE - 2.0), "{text}");
    }
    said.set(None);
    assert!(w.texts().is_empty());
}

#[test]
fn a_confirmation_shows_at_the_foot_of_the_window_and_goes_after_its_time() {
    let mut o = Open::over_a_stand_in(1.0);
    o.state.confirm("saved");
    assert!(o.says("saved"));
    o.ui.tick(Instant::now() + Duration::from_secs(3));
    o.settled();
    assert!(o.says("saved"), "md3e's short snackbar stays 4 seconds");
    o.ui.tick(Instant::now() + Duration::from_secs(5));
    o.settled();
    assert!(!o.says("saved"));
    // The rules panel's note stays 12.
    assert_eq!(RULES_NOTE, Duration::from_secs(12));
    o.state.confirm_for("Rent: corrected (amount)", RULES_NOTE);
    assert!(o.says("Rent: corrected (amount)"));
    let at = o.text("Rent: corrected (amount)");
    assert!(at.y > HEIGHT / 2, "at the foot: {at:?}");
    o.ui.tick(Instant::now() + Duration::from_secs(10));
    o.settled();
    assert!(o.says("Rent: corrected (amount)"));
    o.ui.tick(Instant::now() + Duration::from_secs(13));
    o.settled();
    assert!(!o.says("Rent: corrected (amount)"));
}

#[test]
fn the_kits_page_shows_each_input_in_its_states() {
    let scratch = Scratch::new("kit-gallery");
    let mut book = Book::open(scratch.0.join("book.db").to_str().unwrap()).unwrap();
    seed(&mut book).unwrap();
    let book = Rc::new(RefCell::new(Some(book)));
    let answering = book.clone();
    let refs: Rc<Cell<Option<Refs>>> = Rc::default();
    let out = refs.clone();
    let mut o = Open::built(1.0, WIDTH, HEIGHT, move || {
        install();
        let state = AppState::new(Some(named_book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| {
            let mut book = answering.borrow_mut();
            crate::core::answered_by(book.as_mut().expect("the book"), method, params)
        }));
        state.follow_book();
        let made = Refs::new();
        out.set(Some(made));
        (state, gallery(state, made, true))
    });
    for said in [
        "INPUTS",
        "PICKERS",
        "DATES",
        "MONEY",
        "BUTTONS",
        "MESSAGES",
        NOT_A_DATE,
        COMMA,
        SWAP,
        Write::Change.stopped(),
        "from and to must differ",
        "×",
        "sure?",
        "Delete",
        "Delete permanently",
        "Rent: corrected (amount)",
    ] {
        assert!(o.says(said), "{said:?}: {:?}", o.texts());
    }
    assert!(!o.says("could not read"));
    // The account chosen shows by its name, the book's own.
    let refs = refs.get().expect("built");
    // A list that opens from the page has the window's thumb, Proustite's,
    // as a popup takes its style from where it opens.
    let thumb = with_doc(|d| {
        refs.description
            .get()
            .and_then(|id| d.get(id))
            .map(|node| node.computed.scrollbar_color)
    });
    assert_eq!(thumb, Some(scrollbar_fg()));
    assert_eq!(typed_in(refs.to), "");
    let names: Vec<String> = with_doc(|d| {
        d.nodes
            .iter()
            .filter_map(|(_, node)| node.edit().map(|edit| edit.text.clone()))
            .collect()
    });
    for typed in [
        "Card",
        "",
        "24/12/2026",
        "31/2/2026",
        "1,234.50",
        "1,50",
        "-5",
    ] {
        assert!(
            names.iter().any(|name| name == typed),
            "{typed:?}: {names:?}"
        );
    }
    assert_eq!(typed_in(refs.from), "Card");
    // The empty amount typed in, as `--shot kit` does: "1,2" on its way to
    // 1,234.50 is refused and says nothing yet, so the comma's words show
    // once, under "1,50", and its caption says it is being typed.
    assert_eq!(typed_in(refs.typed), "");
    o.click(refs.typed.rect().expect("laid out"));
    for c in "1,2".chars() {
        for pressed in [true, false] {
            o.ui.handle_event(WindowEvent::Key(KeyEvent {
                key: Key::Character(c.to_string()),
                text: pressed.then(|| c.to_string()),
                modifiers: Modifiers::default(),
                pressed,
                repeat: false,
            }));
        }
        o.ui.update();
    }
    assert_eq!(typed_in(refs.typed), "1,2");
    assert!(o.says("typing, not entered"));
    let commas = o
        .texts()
        .into_iter()
        .filter(|(text, _)| text == COMMA)
        .count();
    assert_eq!(commas, 1);
    book.borrow_mut().take();
}

/// Three rows of a dense list, 34 high as the payments register's are,
/// each flipped by a click on it and ticked by the kit's tick: md3e's
/// compact checkbox, a 28 square in the middle of its row, so no part of
/// it is over the rows above and under it, its focus ring included. Space
/// on a tick, which Tab reaches, flips its row once, and so does a click
/// anywhere on a row, its tick included.
#[test]
fn a_rows_tick_is_a_28_square_inside_its_row_and_flips_it_once() {
    type Made = ([Signal<bool>; 3], [NodeRef; 3], [NodeRef; 3]);
    let made: Rc<RefCell<Option<Made>>> = Rc::default();
    let out = made.clone();
    let mut w = Window::new(move || {
        let ticked = [signal(false), signal(false), signal(false)];
        let rows = [node_ref(), node_ref(), node_ref()];
        let ticks = [node_ref(), node_ref(), node_ref()];
        *out.borrow_mut() = Some((ticked, rows, ticks));
        let keys = node_ref();
        div()
            .w(300.0_f32)
            .flex()
            .flex_col()
            .node_ref(keys)
            .children((0..3).map(move |i| {
                let flip = move || ticked[i].update(|on| *on = !*on);
                div()
                    .h(34.0_f32)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(8.0_f32)
                    .px(6.0_f32)
                    .node_ref(rows[i])
                    .on_click(move |_| flip())
                    .child(
                        row_tick(keys, move || ticked[i].get(), flip, || false).node_ref(ticks[i]),
                    )
                    .child(ui_text(format!("Row {i}"), FONT_SIZE, TEXT))
            }))
    });
    let (ticked, rows, ticks) = made.borrow_mut().take().expect("built");
    let flipped = || ticked.map(|on| on.get_untracked());
    let rect = |node: NodeRef| node.rect().expect("laid out");
    // By the keys.
    w.click_away();
    for _ in 0..3 {
        if !has_the_keys(ticks[0]) {
            w.key(NamedKey::Tab);
        }
    }
    assert!(has_the_keys(ticks[0]));
    w.key(NamedKey::Space);
    assert_eq!(flipped(), [true, false, false]);
    let ring = quads(&w.scene())
        .into_iter()
        .find(|q| q.border_color == color(TEXT).snapped() && q.border_widths[0] > 0)
        .expect("the focus ring")
        .rect;
    assert_eq!(ring, rect(ticks[0]), "the ring is the square's edge");
    w.key(NamedKey::Space);
    assert_eq!(flipped(), [false, false, false]);
    // By the pointer: on a row's words, in the middle of a tick, and at the
    // foot of a row by its tick.
    let (x, y) = text_middle(&mut w, "Row 0");
    w.click(x, y);
    assert_eq!(flipped(), [true, false, false]);
    let tick = rect(ticks[1]);
    w.click(tick.x as f32 + 14.0, tick.y as f32 + 14.0);
    assert_eq!(flipped(), [true, true, false]);
    w.click(tick.x as f32 + 14.0, rect(rows[1]).bottom() as f32 - 1.0);
    assert_eq!(flipped(), [true, false, false]);
    // The row is the one target: the pointer on a tick lights no state
    // layer of the tick's own.
    w.pointer_at(5.0, 600.0);
    let away = state_layers(&w.scene());
    let tick = rect(ticks[2]);
    w.pointer_at(tick.x as f32 + 14.0, tick.y as f32 + 14.0);
    assert_eq!(state_layers(&w.scene()), away);
    // Where they are: each square where its row's padding ends, 6 in, and
    // 3 in from its top and foot, its mark, md3e's 20 box, 4 in from the
    // square's edges.
    let marks: Vec<RectI> = quads(&w.scene())
        .into_iter()
        .filter(|q| q.rect.width == 20 && q.rect.height == 20 && q.border_widths[0] > 0)
        .map(|q| q.rect)
        .collect();
    assert_eq!(marks.len(), 3, "{marks:?}");
    for i in 0..3 {
        let (row, tick) = (rect(rows[i]), rect(ticks[i]));
        assert_eq!((tick.width, tick.height), (28, 28));
        assert_eq!(
            (tick.x - row.x, tick.y - row.y, row.bottom() - tick.bottom()),
            (6, 3, 3)
        );
        assert_eq!((marks[i].x - tick.x, marks[i].y - tick.y), (4, 4));
    }
}

/// The window's today on md3e's calendar, for the date field.
#[test]
fn the_window_and_md3e_count_the_same_days() {
    let today: NaiveDate = day(2026, 12, 7);
    let date = crate::model::dates::date_of(today);
    assert_eq!((date.year, date.month, date.day), (2026, 12, 7));
    // Monday, as both count: md3e from Sunday as 0.
    assert_eq!(date.weekday(), 1);
}
