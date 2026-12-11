//! The button that is pressed twice: the first click arms it and changes
//! its words, the second acts. The QML's confirmations were this and a
//! typed DELETE, never a dialog: "×" that becomes "sure?" before an account
//! is deleted (modules/AccountAdmin.qml:303-317), "×" that becomes
//! "delete?" before a scenario is (modules/ScenarioPanel.qml:290-301),
//! "Save" that becomes "Confirm" before a change to a rule that needs it,
//! and "undo change from 1/3/2026" that becomes "sure? undo"
//! (modules/RuleEditor.qml:433-482, :890-913).
//!
//! An armed button was the QML's primary one, filled `purpleDim` with a
//! line of `purple` (`primary`, modules/PushButton.qml:19-23), and the rest
//! plain. Here it is md3e's tonal toggle button, which md3e draws checked
//! while armed: filled `red` with `ground` on it, where it is `line` with
//! `text` on it at rest, as every Minka app marks what is chosen. It is the
//! compact size's smallest, 28 high, where the QML's were 30, and 22 in
//! the accounts' rows. The button a form is for, when it asks twice, is
//! md3e's filled button at all times instead, `red` with `ground` on it
//! armed or not, its words saying which ([`Arming::filled`]): the rules'
//! editor's Save, which the QML kept its primary one while it asked
//! (modules/RuleEditor.qml:891-898; Sophie's pick, 9/12/2026). A button
//! that takes away what cannot be put back is in the scheme's error
//! colours, `warnAmber`, instead ([`Arming::warning`]): md3e's outlined
//! button with its words in `warnAmber` at rest, and its filled button,
//! `warnAmber` with `ground` on it, while armed. The payments' editor's
//! Delete is, whose QML was a plain button that only its words changed
//! (modules/PaymentsPanel.qml:912-924), and the account manager's "delete"
//! (Sophie's pick, 10/12/2026), whose QML's "sure?" was its primary button
//! (modules/AccountAdmin.qml:303-317).
//!
//! What disarms it, besides acting: its panel, which in the QML disarmed
//! every armed button when anything else in it was done (AccountAdmin.qml:147,
//! :158; ScenarioPanel.qml:105, :205, :287; RuleEditor.qml:151, :342), and
//! which holds whether it is armed. The QML's stayed armed until then, with
//! no time limit; [`Arming::disarm_after`] gives one, and none is given
//! unless a panel asks.

use super::buttons::{outlined_warning, submit, warning};
use super::focus::within;
use super::rows::shown_while;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{ButtonSize, ButtonStyle, styled_toggle_button};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// What an arming button says, and how it behaves.
#[derive(Clone)]
pub struct Arming {
    idle: String,
    armed: String,
    lasts: Option<Duration>,
    disabled: Option<Rc<dyn Fn() -> bool>>,
    /// The window's box, for the button a form is for ([`Arming::filled`]).
    main: Option<NodeRef>,
    /// The window's box, for a button in the error colours
    /// ([`Arming::warning`]).
    warning: Option<NodeRef>,
}

impl Arming {
    /// A button that says `idle` until it is armed, and `armed` once it is.
    pub fn new(idle: impl Into<String>, armed: impl Into<String>) -> Arming {
        Arming {
            idle: idle.into(),
            armed: armed.into(),
            lasts: None,
            disabled: None,
            main: None,
            warning: None,
        }
    }

    /// For what cannot be taken back: md3e's outlined button with its
    /// words in the scheme's error colour, `warnAmber`, at rest, and its
    /// filled button in the error colours, `warnAmber` with `ground` on it,
    /// while armed (the fork's `ButtonStyle::error`), where another arming
    /// button is tonal and `red` while armed. They are two buttons, one
    /// shown at a time: the keys go from the one at rest to the armed one
    /// when they arm it, so a second Space acts. `keys` is the window's box
    /// (`AppState::keys`).
    pub fn warning(mut self, keys: NodeRef) -> Arming {
        self.warning = Some(keys);
        self
    }

    /// The button a form is for: filled at all times, armed or not, where
    /// another arming button is tonal and `red` while armed. It is the
    /// kit's [`submit`], so a press that found it off does nothing, and it
    /// gives the keys back to the window's box, `keys` (`AppState::keys`),
    /// when it is turned off while it has them.
    pub fn filled(mut self, keys: NodeRef) -> Arming {
        self.main = Some(keys);
        self
    }

    /// Disarms by itself this long after it was armed, if it has not acted.
    pub fn disarm_after(mut self, lasts: Duration) -> Arming {
        self.lasts = Some(lasts);
        self
    }

    /// Doesn't react, and looks that way, while `f` says so: while a write
    /// is in flight, say (`enabled: !root.saving`, AccountAdmin.qml:308).
    pub fn disabled_when(mut self, f: impl Fn() -> bool + 'static) -> Arming {
        self.disabled = Some(Rc::new(f));
        self
    }
}

/// An arming button: `armed` says whether it is armed, and is what its
/// panel disarms it by. A click arms it; a click while it is armed disarms
/// it and calls `act`. The second press of a double click is not that
/// click: a double click only arms it (Sophie's pick, 11/12/2026), so that
/// one from habit takes nothing away. A click after it acts, as do the
/// keys.
pub fn arming_button(
    style: Arming,
    armed: impl Into<Binding<bool>>,
    act: impl Fn() + 'static,
) -> Div {
    let Arming {
        idle,
        armed: armed_words,
        lasts,
        disabled,
        main,
        warning,
    } = style;
    let armed: Binding<bool> = armed.into();
    // The disarming that waits, if there is one: a click that acts or arms
    // again starts over.
    let waiting: Rc<Cell<Option<Timeout>>> = Rc::default();
    // What the toolkit counted the last press on the button as: 2 for the
    // second of a double click. Taken by the click it ends in, so a press
    // from the keys finds 0.
    let presses: Rc<Cell<u32>> = Rc::default();
    let counted = presses.clone();
    let both = (idle.clone(), armed_words.clone());
    let words = move || {
        if armed.get() {
            armed_words.clone()
        } else {
            idle.clone()
        }
    };
    let flip = Binding::new(
        move || armed.get(),
        move |arm: bool| {
            if counted.replace(0) >= 2 && !arm {
                return;
            }
            if let Some(running) = waiting.take() {
                running.cancel();
            }
            if arm {
                armed.set(true);
                if let Some(lasts) = lasts {
                    waiting.set(Some(set_timeout(lasts, move || armed.set(false))));
                }
            } else {
                armed.set(false);
                act();
            }
        },
    );
    let button = if let Some(keys) = main {
        let off = move || disabled.as_ref().is_some_and(|off| off());
        submit(keys, words, off, move || flip.set(!flip.get_untracked()))
    } else if let Some(keys) = warning {
        in_error_colours(keys, both, armed, disabled, flip)
    } else {
        let mut look = ButtonStyle::tonal().size(ButtonSize::ExtraSmall);
        if let Some(off) = disabled {
            look = look.disabled_when(move || off());
        }
        styled_toggle_button(words, flip, look)
    };
    button.on_pointer_down(move |press| presses.set(press.click_count))
}

/// The arming button in the error colours ([`Arming::warning`]): the
/// outlined one says `idle` and arms, the filled one says `armed_words`
/// and acts, and `armed` says which shows. `flip` arms or acts, as the
/// toggle's binding does.
fn in_error_colours(
    keys: NodeRef,
    (idle, armed_words): (String, String),
    armed: Binding<bool>,
    disabled: Option<Rc<dyn Fn() -> bool>>,
    flip: Binding<bool>,
) -> Div {
    let off: Rc<dyn Fn() -> bool> = disabled.unwrap_or_else(|| Rc::new(|| false));
    let (off_at_rest, off_ready) = (off.clone(), off);
    let (at_rest, ready) = (node_ref(), node_ref());
    div()
        .flex_none()
        .flex()
        .flex_row()
        .child(
            outlined_warning(keys, idle, move || off_at_rest())
                .node_ref(at_rest)
                .dyn_style(shown_while(move || !armed.get()))
                .on_click(move |_| {
                    let keyed = within(at_rest);
                    flip.set(true);
                    if keyed {
                        ready.focus();
                    }
                }),
        )
        .child(
            warning(keys, armed_words, move || off_ready())
                .node_ref(ready)
                .dyn_style(shown_while(move || armed.get()))
                .on_click(move |_| flip.set(false)),
        )
}
