//! ACCOUNTS (shell.qml:537-570, :722-763): every open account, with its
//! balance as of today in its own currency, in the core's order.
//!
//! A click on an account chooses it alone, and a shift-click adds it to
//! what is chosen or takes it out (`accountRowClicked`, shell.qml:54-69;
//! `pickAccount`, :297-306): the chart draws a line to each account chosen,
//! and the totals while none is. A chosen row is filled `surfaceRaised`, as
//! in the QML (shell.qml:733-734), and not `red`: a balance below zero is
//! written in `red` on it. Its edge is `red`, as a chosen row's is in
//! MinkaSyu, for `surfaceRaised` on the box's `surface` is 1.06:1 and
//! showed barely at all; `red` on `surface` is 4.70:1 (Sophie's call,
//! 6/12/2026: "fix the contrast for that").
//!
//! "+ account", at the right of ACCOUNTS' name, shows the new account form
//! under it, or hides it (`new_account`, shell.qml:558-563, :572-705): the
//! list of accounts is shorter while it shows. "edit", beside it, opens the
//! account manager across the window and hides the form, keeping what is
//! typed in it (`manager`, shell.qml:564-569). It is md3e's outlined
//! button, as "+ account" is: the QML's was its primary button only while
//! the accounts were edited (:566), and the manager has its own Done.
//!
//! A right-click on an account opens a menu at the pointer with its
//! balance three ways, each the text it copies (`copyMenuForms`,
//! shell.qml:45-53, the menu :1124-1206); choosing one puts it on the
//! clipboard. It is md3e's menu, hung from the point that was clicked. As
//! md3e's menus do, it goes with Escape and with a press anywhere outside
//! it, and that press does nothing else: a right-click on another account
//! closes it and opens no other, where the QML's let that right-click
//! through to the account under it (shell.qml:1133-1142).

use super::{ACCOUNTS_W, Read, Shown, boxed, fault, faults, list, listed, new_account};
use crate::kit::buttons;
use crate::manager;
use crate::model::lines::copy_forms;
use crate::model::reply::Balance;
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;
use anti_webui_md3e::components as md3e;
use anti_webui_md3e::icons;

/// Between ACCOUNTS' parts (shell.qml:547).
const SPACING: f32 = 6.0;
/// The row ACCOUNTS is named in is as high as the QML's "+ account" and
/// "edit" in it (modules/PushButton.qml:15). md3e's "+ account" is 28.
pub const HEAD_H: f32 = 30.0;
/// An account's row (shell.qml:732), what is in it 6 in from either side
/// (shell.qml:737-738), and between its name and its balance
/// (shell.qml:735, a `RowLayout` told no spacing).
pub const ROW_H: f32 = 26.0;
const ROW_SIDE: f32 = 6.0;
const ROW_SPACING: f32 = super::ROW_SPACING;
/// A chosen row's `red` edge, all round, taken from its padding so that
/// what is in it stays where it was.
const EDGE: f32 = CHOSEN_EDGE;

/// ACCOUNTS' box.
pub(super) fn accounts(state: AppState, read: Read, shown: Shown) -> Div {
    // The account whose menu is open, and where it was asked for.
    let copying = signal(None::<Balance>);
    let at = signal(None::<RectI>);
    boxed(SPACING)
        .w(ACCOUNTS_W)
        .flex_none()
        .child(
            div()
                .h(HEAD_H)
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .child(section_label("ACCOUNTS"))
                .child(copy_menu(state, shown, copying, at))
                // What takes the room between (shell.qml:557).
                .child(div().flex_1())
                .child(new_account::add_button(state))
                .child(
                    div().flex_none().ml(ROW_SPACING).child(
                        buttons::outlined(state.keys, "edit", || false)
                            .on_click(move |_| manager::edit(state)),
                    ),
                ),
        )
        .child(new_account::form(state, read, shown))
        .child(faults(move || {
            vec![
                read.balances.with(fault),
                read.currencies.with(fault),
            ]
        }))
        .child(list(
            move || shown.sidebar.with(Vec::len),
            ROW_H,
            move |i| row(state, read, shown, i, copying, at),
        ))
}

/// The `i`th account's row: its name, cut with "…" when it is longer than
/// the row has room for, and its balance in monospace, `red` below zero
/// (shell.qml:739-752), both 12 px (`fontSize - 1`).
fn row(
    state: AppState,
    read: Read,
    shown: Shown,
    i: usize,
    copying: Signal<Option<Balance>>,
    at: Signal<Option<RectI>>,
) -> Div {
    let id = move || shown.sidebar.with(|rows| rows.get(i).map(|row| row.account_id));
    let chosen = move || id().is_some_and(|id| state.selected.with(|chosen| chosen.contains(&id)));
    div()
        .w_full()
        .h(ROW_H)
        .flex()
        .flex_row()
        .items_center()
        .gap(ROW_SPACING)
        .px(ROW_SIDE)
        .whitespace_nowrap()
        .dyn_style(move |s| {
            if chosen() {
                chosen_row(s).px(ROW_SIDE - EDGE)
            } else {
                s
            }
        })
        .on_click(move |e| {
            if let Some(id) = untrack(id) {
                state.pick(id, e.modifiers.shift);
            }
        })
        .on_aux_click(move |e| {
            if e.button != Some(PointerButton::Secondary) {
                return;
            }
            let account = untrack(|| read.balances.with(|answer| listed(answer).get(i).cloned()));
            if let Some(account) = account {
                let (x, y) = (e.position.x.round() as i32, e.position.y.round() as i32);
                at.set(Some(RectI::new(x, y, 1, 1)));
                copying.set(Some(account));
            }
        })
        .child(
            ui_text(
                move || shown.sidebar.with(|rows| rows.get(i).map(|row| row.name.clone())).unwrap_or_default(),
                FONT_SIZE - 1.0,
                TEXT,
            )
            .flex_1()
            .min_w(0.0_f32)
            .text_ellipsis(),
        )
        .child(
            mono_text(
                move || shown.sidebar.with(|rows| rows.get(i).map(|row| row.figure.clone())).unwrap_or_default(),
                FONT_SIZE - 1.0,
                TEXT,
            )
            .flex_none()
            .dyn_style(move |s| {
                let hex = shown
                    .sidebar
                    .with(|rows| rows.get(i).map_or(TEXT, |row| row.figure_colour));
                s.text_color(color(hex))
            }),
        )
}

/// The copy menu of the account in `copying`, hung from the point in `at`:
/// its three forms, in monospace as the QML's are (shell.qml:1189),
/// each with md3e's copy icon for the QML's "COPY" over them
/// (shell.qml:1163-1168). It is built again only for another account, or
/// for the same one with another balance, so it fades out as it closes.
///
/// It has the focus while it is open, and gives it to the window as it
/// closes, however it closes, so that Escape goes back to the totals again
/// (shell.qml:791). Left with nothing, the keys would reach no handler of
/// the window's.
fn copy_menu(
    state: AppState,
    shown: Shown,
    copying: Signal<Option<Balance>>,
    at: Signal<Option<RectI>>,
) -> View {
    let last = signal(None::<Balance>);
    effect(move || {
        if let Some(account) = copying.get() {
            last.set_if_changed(Some(account));
        }
    });
    dyn_view(move || {
        let Some(account) = last.get() else {
            return fragment(Vec::<View>::new());
        };
        untrack(|| {
            let id = account.account_id;
            let items = copy_forms(&account, &shown.scales.get())
                .map(|form| {
                    md3e::menu_item(form.clone())
                        .icon(icons::CONTENT_COPY)
                        .on_click(move || set_clipboard(ClipboardKind::Clipboard, form.clone()))
                })
                .to_vec();
            md3e::styled_menu(
                move || copying.with(|open| open.as_ref().map(|a| a.account_id) == Some(id)),
                move || {
                    copying.set(None);
                    state.keys.focus();
                },
                vec![items],
                md3e::MenuStyle::new().at(at).font_family(MONO_FAMILY),
            )
            .into_view()
        })
    })
}
