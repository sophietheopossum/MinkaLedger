//! The account manager, EDIT ACCOUNTS (`Panel::Accounts`): the port of
//! modules/AccountAdmin.qml. Every account but the book's own, the hidden
//! ones too, each with what uses it, to rename, to give an opening balance,
//! to hide or show again, and to delete while nothing refers to it
//! (AccountAdmin.qml:5-26). "edit" in ACCOUNTS opens it, Done goes back to
//! the overview, and "empty this book…" at its foot opens the panel that
//! empties the book (`emptying`).
//!
//! A row is an account's name, struck through and faint while it is
//! hidden (:211, :249), its kind and currency, what uses it, "unused" in
//! `okGreen` or "12 txn, 1 recurring" faint (:251-259), and four buttons:
//! "rename" and "opening" open an editor under the row, one at a time in
//! one row at a time (:41-44, :102-116), "opening" for an asset or a
//! liability only (:280-285); "hide" or "show" acts at once (:296-302); and
//! "delete" is the kit's button pressed twice, "sure?" once armed, in the
//! error colours, on only while nothing refers to the account, which the
//! row's uses then say (:303-317). The accounts are the window's
//! `account.list`, which is asked again after every write
//! (`AppState::refresh`, shell.qml:149).
//!
//! What differs from the QML, each Sophie's pick or a default told to her
//! (8/12/2026):
//! - it is a panel of its own across the window, which lights "overview",
//!   where the QML's took the place of the list in ACCOUNTS' 260 wide box
//!   (shell.qml:707-720); a row shows the account's kind and currency too,
//!   and what uses it in a column of its own beside them, at their size,
//!   where the QML's was a line under the name at `fontSize - 5` (:256);
//! - Done is md3e's outlined button, where the QML's "done" was its
//!   primary one (shell.qml:564-569): the filled one is the one a form is
//!   for, an editor's Save;
//! - the buttons say "rename", "opening" and "delete" where the QML's said
//!   "name", "£" and "×"; "rename" and "opening" are md3e's tonal toggles,
//!   `red` with `ground` on them while their editor is open, where the
//!   QML's was its primary button then (:271, :287); the row's buttons sit
//!   in columns of one width, so that they line up from row to row;
//! - "delete" is in the error colours, `warnAmber`, as the payments'
//!   editor's Delete and "Empty the book" are: md3e's outlined button with
//!   its words in `warnAmber`, and its filled button, `warnAmber` with
//!   `ground` on it, once armed (`Arming::warning`; Sophie's pick,
//!   10/12/2026), where the QML's "sure?" was its primary button (:309-310);
//! - Enter saves the name, and the opening balance from either of its
//!   fields (the QML's opening had no Enter); Escape drops the editor;
//!   "rename" gives the name the keys, all of it chosen, and "opening" its
//!   amount;
//! - a name that is not saved is said under the name, in `warnAmber`: no
//!   more than spaces in the window's words (:125-129), a name another
//!   account has in the new account form's, "there is already an account
//!   named Current", and the core's other refusals of a name in its own,
//!   where the QML said them on its `red` footer line (:133-140); the same
//!   name closes the editor and writes nothing, where the QML wrote it and
//!   the core answered that it was done (:137-139);
//! - the opening balance is read as it is typed at its currency's scale
//!   (`kit::money`), an asset's shown with its sign, so that saving it
//!   unchanged keeps it, where the QML showed the size of both and so
//!   turned an overdrawn asset's about (:369-373, `model::opening_fields`);
//!   its day is the kit's date field, d/M/yyyy, checked before it is saved,
//!   where the QML sent what was typed (:375-385); a day the core refuses
//!   because it would turn one of the opening payment's links round is
//!   said in the window's words, naming the link and both days d/M/yyyy,
//!   and not in the header as well (`kit::redate`; Sophie's answer,
//!   11/12/2026), where the QML's footer shows the core's own (:82);
//! - an opening balance the core could not be asked for is said on the
//!   status line, where the QML's editor stayed shut and said nothing
//!   (:64-66), and so is one that came before currency.list said its
//!   currency's scale, which the editor is not opened at;
//! - a delete the core refuses asks the book again, so that a row that said
//!   "unused" of an account used since, behind the window's back, says
//!   what uses it, with its delete off, where the QML asked again only
//!   after a write it had made (:162);
//! - what was done is said in a snackbar, and what went wrong on the status
//!   line in `warnAmber`, where the QML's footer was `red` (:425-434); the
//!   help stays at the foot under it;
//! - "empty this book…" is md3e's text button in `warnAmber`, where the
//!   QML's was faint and `red` under the pointer (:409-423);
//! - what is open, armed or said is let go once the panel is left, where
//!   the QML's stayed while it was hidden.
//!
//! One write is in flight at a time (`saving`, :45): while it is, every
//! button of the rows and Save are off, and a second save sends nothing.
//! When the core stops before it answered, the status line says the QML's
//! words (`kit::messages::Write::Change`, :167-175).
//!
//! Sizes are logical pixels, and one that is the QML's has its line in
//! AccountAdmin.qml.

pub mod model;
#[cfg(test)]
pub(crate) mod tests;

use crate::core::Failed;
use crate::frame::{panel_box_headed, panel_head};
use crate::kit::arm::{Arming, arming_button};
use crate::kit::buttons;
use crate::kit::date::{DATE_W, date_field, for_core};
use crate::kit::focus::{done_with, give_the_keys, within};
use crate::kit::messages::{
    Said, Write, fault, faults, status_line, write_once, write_once_or, write_once_owning,
};
use crate::kit::money::{money_field, reading};
use crate::kit::redate;
use crate::kit::rows::{FIELD_GAP, beside};
use crate::model::Scales;
use crate::model::reply;
use crate::overview::SCROLLBAR_ZONE;
use crate::state::{AppState, Panel};
use crate::theme::*;
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};
use model::*;
// Named, as the prelude's `Row` is there too.
use model::Row;
use serde_json::{Value, json};

/// Between the rows (:192), between the parts of a row and between its
/// buttons (:232, :265), and a row's corners (:209).
const ROWS_GAP: f32 = 3.0;
const COLUMN_GAP: f32 = 8.0;
const BUTTON_GAP: f32 = 4.0;
const ROW_RADIUS: f32 = 3.0;
/// A row's line: as high as md3e's smallest button and a pixel above and
/// below it, where the QML's was 26 for its 22 high buttons (:231, :269),
/// and what is in it 4 in from either side (:229-230).
const ROW_H: f32 = 30.0;
const ROW_SIDE: f32 = 4.0;
/// How faint a hidden account's row is (:211).
const HIDDEN_OPACITY: f32 = 0.55;
/// The columns of a row: its kind, its currency, and what uses it.
const KIND_W: f32 = 64.0;
const CURRENCY_W: f32 = 36.0;
const USES_W: f32 = 200.0;
/// An editor under its row: 6 in from the row's left (:329), and 3 under
/// it (:332), 2 over it.
const EDITOR_SIDE: f32 = 6.0;
const EDITOR_TOP: f32 = 2.0;
const EDITOR_BOTTOM: f32 = 3.0;
/// The opening balance's amount: wider than the QML's 82 (:365) for
/// md3e's field. Its day, 104 there (:377), is the kit's date width.
const AMOUNT_W: f32 = 160.0;
/// Between "empty this book…" and the help (:404).
const FOOT_GAP: f32 = 3.0;

/// The panel's inputs, to give the keys to.
#[derive(Clone, Copy)]
pub struct Inputs {
    /// The panel's box.
    pub panel: NodeRef,
    /// The editor open under a row: there is one at most.
    pub editor: NodeRef,
    pub name: NodeRef,
    pub amount: NodeRef,
    pub date: NodeRef,
}

/// What the account manager holds while it shows (`AppState::manager`).
/// Signals, so it is `Copy`.
#[derive(Clone, Copy)]
pub struct Manager {
    /// The editor open, and under which row (`editingName`,
    /// `editingOpening`, :43-44).
    pub open: Signal<Option<Editing>>,
    /// The name typed in the rename editor.
    pub name: Signal<String>,
    /// What is said under the name: why it was not saved.
    pub refused: Signal<Option<String>>,
    /// The opening balance typed, and its day, as typed.
    pub amount: Signal<String>,
    pub date: Signal<String>,
    /// The payment of the opening balance open in the editor, if the
    /// account has one: a new day the core refuses for turning one of its
    /// links round is said of it (`kit::redate`).
    pub opening: Signal<Option<i64>>,
    /// The account whose delete is armed (`armed`, :37).
    pub armed: Signal<Option<i64>>,
    /// A write is in flight (`saving`, :45).
    pub saving: Signal<bool>,
    /// What the status line says (`note`, :165).
    pub said: Signal<Option<Said>>,
    /// Bumped whenever an editor opens or closes: an opening balance that
    /// was asked for before then opens nothing when it comes.
    asked: Signal<u64>,
    pub inputs: Inputs,
}

impl Manager {
    /// The manager as it first is: nothing open. Make it in the window's
    /// root.
    pub fn new() -> Manager {
        Manager {
            open: signal(None),
            name: signal(String::new()),
            refused: signal(None),
            amount: signal(String::new()),
            date: signal(String::new()),
            opening: signal(None),
            armed: signal(None),
            saving: signal(false),
            said: signal(None),
            asked: signal(0),
            inputs: Inputs {
                panel: node_ref(),
                editor: node_ref(),
                name: node_ref(),
                amount: node_ref(),
                date: node_ref(),
            },
        }
    }
}

/// "edit" in ACCOUNTS: the manager, across the window, with the new
/// account form under ACCOUNTS hidden, what is typed in it kept
/// (shell.qml:564-569).
pub fn edit(state: AppState) {
    crate::overview::new_account::hide(state);
    state.open(Panel::Accounts);
}

/// The panel, for the window's state: built once, as the window opens.
pub fn panel(state: AppState) -> Div {
    let m = state.manager;
    let accounts = memo(move || {
        state
            .loaded
            .with(|loaded| loaded.accounts.as_ref().map(reply::accounts))
    });
    let listed = memo(move || {
        accounts.with(|answer| match answer {
            Some(Ok(accounts)) => rows(accounts),
            _ => Vec::new(),
        })
    });
    let scales = state.scales();
    let slots = Slots::measured();
    let_go_when_left(state);
    refusal_goes_when_typed(state);
    panel_box_headed(head(state))
        .node_ref(m.inputs.panel)
        .flex_1()
        .min_h(0.0_f32)
        .child(faults(move || vec![accounts.with(fault)]))
        .child(list(state, listed, slots, scales))
        .child(status_line(move || m.said.get()))
        .child(foot(state))
}

/// The head: EDIT ACCOUNTS, and Done, which goes back to the overview: the
/// QML's "done", its primary button while the accounts were edited
/// (shell.qml:564-569), here md3e's outlined one, as CURRENCIES' Close is,
/// for the filled one is the one a form is for, an editor's Save.
fn head(state: AppState) -> Div {
    panel_head(
        Panel::Accounts.title(),
        buttons::outlined(state.keys, "Done", || false).on_click(move |_| {
            done_with(state, state.manager.inputs.panel, |panel| {
                panel == Panel::Accounts
            })
        }),
    )
}

/// Once the panel is left, nothing is open, armed or said in it.
fn let_go_when_left(state: AppState) {
    let m = state.manager;
    effect_with(move |shown: Option<bool>| {
        let now = state.panel.get() == Panel::Accounts;
        if shown == Some(true) && !now {
            untrack(|| {
                batch(|| {
                    m.open.set(None);
                    m.refused.set(None);
                    m.armed.set(None);
                    m.said.set(None);
                    m.asked.update(|asked| *asked += 1);
                })
            });
        }
        now
    });
}

/// What is said under the name goes once the name is changed: it was of
/// the name that was sent.
fn refusal_goes_when_typed(state: AppState) {
    let m = state.manager;
    effect_with(move |before: Option<String>| {
        let now = m.name.get();
        if before.is_some_and(|before| before != now) {
            untrack(|| m.refused.set(None));
        }
        now
    });
}

/// The widths of a row's buttons' columns: each as wide as md3e draws the
/// button with the longer of its words, "delete" with its outline, so that
/// the buttons line up from row to row whatever they say, one armed
/// included, and a row with no "opening" keeps its place.
#[derive(Clone, Copy)]
struct Slots {
    rename: f32,
    opening: f32,
    hide: f32,
    delete: f32,
}

impl Slots {
    fn measured() -> Slots {
        let width = buttons::wide_enough;
        Slots {
            rename: width(&[RENAME]),
            opening: width(&[OPENING]),
            hide: width(&[HIDE, SHOW]),
            // Outlined before it is armed.
            delete: width(&[DELETE, SURE]) + 2.0 * buttons::OUTLINE,
        }
    }
}

/// A button's column, at least `width` wide.
fn slot(width: f32, button: Option<Div>) -> Div {
    let column = div()
        .flex_none()
        .min_w(width)
        .flex()
        .flex_row()
        .items_center();
    match button {
        Some(button) => column.child(button),
        None => column,
    }
}

/// The rows, in the core's order, each kept while its account is: a row's
/// button keeps the keys when what it did changes the row
/// (AccountAdmin.qml:184-397). They scroll when they are taller than the
/// room, and keep clear of the scrollbar.
fn list(state: AppState, listed: Memo<Vec<Row>>, slots: Slots, scales: Memo<Scales>) -> Div {
    let ids = memo(move || listed.with(|rows| rows.iter().map(|row| row.id).collect::<Vec<i64>>()));
    div()
        .flex_1()
        .min_h(0.0_f32)
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(ROWS_GAP)
        .pr(SCROLLBAR_ZONE)
        .child(for_each(
            move || ids.get(),
            |id| *id,
            move |id| row(state, listed, id, slots, scales),
        ))
}

/// The row of the account `id`, as the book has it now.
fn row(
    state: AppState,
    listed: Memo<Vec<Row>>,
    id: i64,
    slots: Slots,
    scales: Memo<Scales>,
) -> Div {
    let this = memo(move || listed.with(|rows| rows.iter().find(|row| row.id == id).cloned()));
    let text = move |of: fn(&Row) -> String| {
        move || this.with(|row| row.as_ref().map(of).unwrap_or_default())
    };
    let closed = move || this.with(|row| row.as_ref().is_some_and(|row| row.closed));
    let removable = move || this.with(|row| row.as_ref().is_some_and(Row::removable));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .dyn_style(move |s| if closed() { s.opacity(HIDDEN_OPACITY) } else { s })
        .child(
            div()
                .h(ROW_H)
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .gap(COLUMN_GAP)
                .px(ROW_SIDE)
                .rounded(ROW_RADIUS)
                .whitespace_nowrap()
                .hover(|s| s.bg(color(SURFACE_RAISED)))
                .child(
                    ui_text(text(|row| row.name.clone()), FONT_SIZE - 1.0, TEXT)
                        .flex_1()
                        .min_w(0.0_f32)
                        .text_ellipsis()
                        .dyn_style(move |s| if closed() { s.strikethrough() } else { s }),
                )
                .child(
                    ui_text(text(|row| row.kind.clone()), FONT_SIZE - 2.0, TEXT_MUTED)
                        .flex_none()
                        .w(KIND_W),
                )
                .child(
                    mono_text(text(|row| row.currency.clone()), FONT_SIZE - 2.0, TEXT_MUTED)
                        .flex_none()
                        .w(CURRENCY_W),
                )
                .child(
                    ui_text(
                        text(|row| row.uses.clone().unwrap_or_else(|| UNUSED.to_owned())),
                        FONT_SIZE - 2.0,
                        TEXT_FAINT,
                    )
                    .flex_none()
                    .w(USES_W)
                    .min_w(0.0_f32)
                    .text_ellipsis()
                    .dyn_style(move |s| {
                        s.text_color(color(if removable() { OK_GREEN } else { TEXT_FAINT }))
                    }),
                )
                .child(row_buttons(state, this, id, slots)),
        )
        .child(editor(state, this, id, scales))
}

/// A row's four buttons, each in its column.
fn row_buttons(
    state: AppState,
    this: Memo<Option<Row>>,
    id: i64,
    slots: Slots,
) -> Div {
    let m = state.manager;
    let busy = move || m.saving.get();
    let is_open = move |editor: Editor| m.open.get() == Some(Editing { id, editor });
    let holds = untrack(|| this.with(|row| row.as_ref().is_some_and(Row::holds)));
    let removable = move || this.with(|row| row.as_ref().is_some_and(Row::removable));
    let closed = move || this.with(|row| row.as_ref().is_some_and(|row| row.closed));
    let rename = buttons::toggle(
        state.keys,
        RENAME,
        Binding::new(
            move || is_open(Editor::Name),
            move |on: bool| {
                if let (true, Some(row)) = (on, untrack(|| this.get())) {
                    start_rename(state, row);
                } else if !on {
                    close(state);
                }
            },
        ),
        busy,
    );
    let opening = holds.then(|| {
        buttons::toggle(
            state.keys,
            OPENING,
            Binding::new(
                move || is_open(Editor::Opening),
                move |on: bool| {
                    if let (true, Some(row)) = (on, untrack(|| this.get())) {
                        start_opening(state, row);
                    } else if !on {
                        close(state);
                    }
                },
            ),
            busy,
        )
    });
    let hide = buttons::tonal(
        state.keys,
        move || if closed() { SHOW } else { HIDE },
        busy,
    )
    .on_click(move |_| hide_or_show(state, this));
    let delete = arming_button(
        Arming::new(DELETE, SURE)
            .warning(state.keys)
            .disabled_when(move || busy() || !removable()),
        Binding::new(
            move || m.armed.get() == Some(id),
            move |arm: bool| m.armed.set(arm.then_some(id)),
        ),
        move || delete(state, this),
    );
    div()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .gap(BUTTON_GAP)
        .child(slot(slots.rename, Some(rename)))
        .child(slot(slots.opening, opening))
        .child(slot(slots.hide, Some(hide)))
        // Armed, the filled "sure?" has no outline: centred, it stands in
        // from the outlined one's edges by as much on either side.
        .child(slot(slots.delete, Some(delete)).justify_center())
}

/// Under the row of `id`, the editor open there, if one is. As it is
/// built, which is as it opens, its first field has the keys, all of what
/// it holds chosen, and it is scrolled into view: the name for a rename
/// (`startRename`, :115), the amount for an opening balance.
fn editor(state: AppState, this: Memo<Option<Row>>, id: i64, scales: Memo<Scales>) -> Div {
    let m = state.manager;
    let open = memo(move || {
        m.open
            .get()
            .filter(|editing| editing.id == id)
            .map(|editing| editing.editor)
    });
    div().flex_none().child(dyn_view(move || {
        let open = open.get();
        untrack(|| {
            let (built, first, text) = match open {
                Some(Editor::Name) => (name_editor(state, this), m.inputs.name, m.name),
                Some(Editor::Opening) => (
                    opening_editor(state, this, scales),
                    m.inputs.amount,
                    m.amount,
                ),
                None => return fragment(Vec::<View>::new()),
            };
            // Built into nodes first: the field's input is then the one
            // its reference names.
            let built = built.into_view();
            give_the_keys(first, text);
            m.inputs.editor.scroll_into_view();
            built
        })
    }))
}

/// An editor's box, under its row, which Escape drops.
fn editor_box(state: AppState) -> Div {
    div()
        .node_ref(state.manager.inputs.editor)
        .flex_none()
        .flex()
        .flex_row()
        .items_start()
        .gap(FIELD_GAP)
        .pl(EDITOR_SIDE)
        .pt(EDITOR_TOP)
        .pb(EDITOR_BOTTOM)
        .on_key_down(move |key| {
            if key.key == Key::Named(NamedKey::Escape) && !key.is_default_prevented() {
                key.prevent_default();
                key.stop_propagation();
                close(state);
            }
        })
}

/// The rename editor (:321-350): the name, which says under it why it was
/// not saved, and Save, which Enter is too.
fn name_editor(state: AppState, this: Memo<Option<Row>>) -> Div {
    let m = state.manager;
    editor_box(state)
        .child(
            div().flex_none().w(FIELD_W).child(
                outlined_text_field(
                    m.name,
                    TextFieldStyle::new()
                        .label("name")
                        .placeholder(NAME_HINT)
                        .input_ref(m.inputs.name)
                        .on_submit(move |_| save_name(state, this))
                        .complaint(move || m.refused.get()),
                )
                .w_full(),
            ),
        )
        .child(beside(buttons::submit(
            state.keys,
            move || buttons::save_label(m.saving.get()),
            move || m.saving.get(),
            move || save_name(state, this),
        )))
}

/// The opening balance's editor (:352-395): what it is, in the money field
/// at its currency's scale, blank for none, its day, and Save, which Enter
/// in either field is too, on while what is typed may be saved.
fn opening_editor(state: AppState, this: Memo<Option<Row>>, scales: Memo<Scales>) -> Div {
    let m = state.manager;
    let Some(row) = untrack(|| this.get()) else {
        return div();
    };
    let (id, code, known_code) = (row.id, row.currency.clone(), row.currency.clone());
    let read = reading(
        m.amount,
        move || scales.with(|scales| scales.digits(&code)),
        row.opening_rule(),
    );
    let params = memo(move || {
        let known = scales.with(|scales| scales.known(&known_code).is_some());
        let day = m.date.with(|day| for_core(day));
        read.with(|amount| opening_params(id, amount, known, day))
    });
    let save = move || save_opening(state, this, params);
    editor_box(state)
        .child(
            money_field(
                m.amount,
                read,
                TextFieldStyle::new()
                    .label(row.opening_label())
                    .placeholder(NO_OPENING)
                    .input_ref(m.inputs.amount)
                    .on_submit(move |_| save()),
            )
            .w(AMOUNT_W),
        )
        .child(
            date_field(m.date, state.today, move || {
                TextFieldStyle::new()
                    .label(AS_AT)
                    .input_ref(m.inputs.date)
                    .on_submit(move |_| save())
            })
            .w(DATE_W),
        )
        .child(beside(buttons::submit(
            state.keys,
            move || buttons::save_label(m.saving.get()),
            move || params.with(Option::is_none) || m.saving.get(),
            save,
        )))
}

/// "rename": the name editor opens under the row, with the name in it, and
/// any other editor closes (`startRename`, :109-116). The delete armed is
/// disarmed, as everything else done in the panel disarms it.
fn start_rename(state: AppState, row: Row) {
    let m = state.manager;
    batch(|| {
        m.armed.set(None);
        m.said.set(None);
        m.asked.update(|asked| *asked += 1);
        m.name.set(row.name.clone());
        m.refused.set(None);
        m.open.set(Some(Editing {
            id: row.id,
            editor: Editor::Name,
        }));
    });
}

/// "opening": the account's opening balance is asked for, and the editor
/// opens with it once it comes; any other editor closes at once
/// (`loadOpening`, :62-72). One asked for before another editor opened or
/// closed opens nothing. Nor does one that comes before currency.list has
/// said its currency's scale, which the status line says: written at a
/// scale guessed, it would be read again at the real one once that came,
/// and saved unchanged at ten or a hundred times what it was.
fn start_opening(state: AppState, row: Row) {
    let m = state.manager;
    close(state);
    batch(|| {
        m.armed.set(None);
        m.said.set(None);
    });
    let ticket = m.asked.get_untracked();
    let today = state.today.get_untracked();
    state.request(reply::OPENING, json!({ "id": row.id }), move |answer| {
        if m.asked.get_untracked() != ticket {
            return;
        }
        let read = answer
            .map_err(|failed| failed.to_string())
            .and_then(|answer| {
                reply::opening(&answer).map_err(|why| format!("could not read {why}"))
            });
        match read {
            Ok(_) if !scale_known(state, &row.currency) => {
                m.said.set(Some(Said::error(scale_not_known(&row.currency))));
            }
            Ok(opening) => {
                let scales = state.loaded.with_untracked(|loaded| loaded.scales());
                let txn = opening.as_ref().map(|opening| opening.txn_id);
                let (amount, day) = opening_fields(&row, opening, &scales, today);
                batch(|| {
                    m.amount.set(amount);
                    m.date.set(day);
                    m.opening.set(txn);
                    m.open.set(Some(Editing {
                        id: row.id,
                        editor: Editor::Opening,
                    }));
                });
            }
            Err(words) => m.said.set(Some(Said::error(words))),
        }
    });
}

/// Whether currency.list has said how many decimal places `code` has.
fn scale_known(state: AppState, code: &str) -> bool {
    state
        .loaded
        .with_untracked(|loaded| loaded.scales().known(code).is_some())
}

/// Opens `editor` under the row of the account `id`, as a click on its
/// button does: for a picture, which shows an editor open.
pub fn open_editor(state: AppState, id: i64, editor: Editor) {
    let row = state.loaded.with_untracked(|loaded| {
        let accounts = loaded.accounts.as_ref().map(reply::accounts);
        match accounts {
            Some(Ok(accounts)) => rows(&accounts).into_iter().find(|row| row.id == id),
            _ => None,
        }
    });
    match (row, editor) {
        (Some(row), Editor::Name) => start_rename(state, row),
        (Some(row), Editor::Opening) => start_opening(state, row),
        (None, _) => {}
    }
}

/// The editor open closes, and the keys go back to the window if they were
/// in it.
fn close(state: AppState) {
    let m = state.manager;
    if within(m.inputs.editor) {
        state.keys.focus();
    }
    batch(|| {
        m.open.set(None);
        m.refused.set(None);
        m.asked.update(|asked| *asked += 1);
    });
}

/// Save in the name editor, or Enter there (`saveName`, :120-141): a name of
/// no more than spaces is refused under it and nothing is sent; the name it
/// has closes the editor; another is sent, its spaces at its ends dropped.
/// Once the core has renamed it the editor closes and a snackbar says so;
/// a name it refuses is said under the name, which keeps what is typed, and
/// anything else on the status line.
fn save_name(state: AppState, this: Memo<Option<Row>>) {
    let m = state.manager;
    let Some(row) = untrack(|| this.get()) else {
        return;
    };
    let typed = m.name.get_untracked();
    match named(&typed, &row.name) {
        Named::Blank => m.refused.set(Some(NEEDS_A_NAME.to_owned())),
        Named::Same => close(state),
        Named::New(name) => {
            m.refused.set(None);
            let sent = name.clone();
            write_once_or(
                state,
                m.saving,
                m.said,
                "account.rename",
                rename_params(row.id, &name),
                move |_| {
                    close(state);
                    state.confirm(renamed(&name));
                },
                move |failed| match name_refusal(&failed, &sent) {
                    Some(words) => m.refused.set(Some(words)),
                    None => m.said.set(Some(Said::error(Write::Change.failed(&failed)))),
                },
            );
        }
    }
}

/// Save in the opening balance's editor, or Enter there, while it may be
/// saved (`saveOpening`, :74-100): once the core has set or removed it, the
/// editor closes and a snackbar says which. A new day refused for turning
/// one of the opening payment's links round is said in the window's
/// words, naming the link, and not in the header as well, while the
/// account's opening is still open (`kit::redate`); any other refusal as
/// the core words it, as the QML did (:82).
fn save_opening(state: AppState, this: Memo<Option<Row>>, params: Memo<Option<Value>>) {
    let m = state.manager;
    let (Some(row), Some(params)) = (untrack(|| this.get()), untrack(|| params.get())) else {
        return;
    };
    let minor = params["amount_minor"].as_i64().unwrap_or_default();
    let (sent, txn) = (params.clone(), m.opening.get_untracked());
    let editing = Editing {
        id: row.id,
        editor: Editor::Opening,
    };
    let still = move || m.open.get_untracked() == Some(editing);
    let own = txn.map(|_| redate::BACKWARDS_LINK);
    write_once_owning(state, m.saving, m.said, own, "account.set_opening", params, move |reply| {
        match (reply, txn) {
            (Ok(_), _) => {
                close(state);
                state.confirm(opening_saved(&row.name, minor));
            }
            (Err(failed), Some(txn)) => {
                redate::said_of(state, m.saving, m.said, still, txn, &sent, failed);
            }
            (Err(failed), None) => m.said.set(Some(Said::error(Write::Change.failed(&failed)))),
        }
    });
}

/// "hide" or "show": the account is hidden, or shown again, at once
/// (`setClosed`, :143-153), and a snackbar says so.
fn hide_or_show(state: AppState, this: Memo<Option<Row>>) {
    let m = state.manager;
    let Some(row) = untrack(|| this.get()) else {
        return;
    };
    if m.saving.get_untracked() {
        return;
    }
    m.armed.set(None);
    let closed = !row.closed;
    write_once(
        state,
        m.saving,
        m.said,
        Write::Change,
        "account.close",
        close_params(row.id, closed),
        move |_| state.confirm(hidden_or_shown(&row.name, closed)),
    );
}

/// "delete" pressed twice: the account goes (`remove`, :154-164), and a
/// snackbar says so. The keys go to the window's box as it acts, for its
/// row goes. What the core refuses is said on the status line, and the
/// book is asked again: the core counts what uses the account as it
/// refuses, so a row that said "unused" was of a book that has moved since,
/// behind the window's back, and is shown as it is now.
fn delete(state: AppState, this: Memo<Option<Row>>) {
    let m = state.manager;
    let Some(row) = untrack(|| this.get()) else {
        return;
    };
    state.keys.focus();
    write_once_or(
        state,
        m.saving,
        m.said,
        "account.delete",
        delete_params(row.id),
        move |_| {
            if m.open.get_untracked().is_some_and(|open| open.id == row.id) {
                m.open.set(None);
            }
            state.confirm(deleted(&row.name));
        },
        move |failed| {
            m.said.set(Some(Said::error(Write::Change.failed(&failed))));
            if matches!(failed, Failed::Refused { .. }) {
                state.refresh();
            }
        },
    );
}

/// The foot (:399-435): "empty this book…", which opens the panel that
/// empties the book and destroys nothing itself (:406-408), and the help.
fn foot(state: AppState) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(FOOT_GAP)
        .child(
            div().flex_none().flex().flex_row().justify_end().child(
                buttons::warning_link(state.keys, EMPTY_THIS_BOOK)
                    .on_click(move |_| empty_the_book(state)),
            ),
        )
        .child(ui_text(HELP, FONT_SIZE - 4.0, TEXT_FAINT).flex_none())
}

/// "empty this book…": the panel that empties the book (`emptyBookRequested`,
/// shell.qml:714-719).
fn empty_the_book(state: AppState) {
    if within(state.manager.inputs.panel) {
        state.keys.focus();
    }
    state.open(Panel::Danger);
}
