//! The two pickers, both md3e's autocomplete field (the fork's
//! `autocomplete_field`): a text field whose suggestions open in a list
//! under it, which scrolls.
//!
//! The account picker (modules/AccountPicker.qml) chooses one account from
//! those it is given, with its kind beside its name, because two accounts
//! can share a name (AccountPicker.qml:6-14). What is typed is searched
//! for in the names and the kinds, best first ([`ranked`]), and Enter takes
//! the row the arrows are on. Until they move, that is the account chosen
//! already while nothing is typed, so that Tab into the picker and Enter
//! keeps it (her pick, 7/12/2026), and the first once something is: typing
//! an account's whole name and Enter lands on that account
//! (AccountPicker.qml:183-208, :288-298). The QML lit the first row
//! whenever its list opened (:210-215), which only a click did (:140-149).
//! An Enter that takes no row, with nothing that matches or with the list
//! closed, does nothing: Enter is the picker's alone and never reaches the
//! form, as the QML's search box took every Enter (:291-298). Only an
//! Enter held with Ctrl, Alt or the logo key does, taking nothing: the
//! payment form's Ctrl+Enter (Sophie's pick, 7/12/2026), which records
//! nothing while what is typed in a picker is not its account's name, a
//! search no row was taken for ([`account_picker_telling`]). The QML's
//! picker was a button that opened a list with a search box of its own, by
//! the mouse only (:140-149); here the field is the search box, and the
//! list opens when it gets the focus, by a click or by Tab. The field is
//! emptied then, as the QML's search box opened empty (:210-215), and shows
//! the chosen account's name again when it is left, and when the list
//! closes with no row taken, by a press outside it, by Escape or otherwise
//! (her pick, 7/12/2026): chosen whole then, as after a take, so that what
//! is typed next searches afresh, with what was typed before dropped, and
//! the field empty with no account chosen. The QML's button showed the
//! account chosen whenever its list was closed (:124), and its search was
//! dropped however the list closed (:210-215).
//!
//! The description picker (modules/DescriptionPicker.qml) suggests and
//! does not restrict: what is typed is the description, and the list,
//! the descriptions the book has with it in them, most used first, with
//! how often, is a shortcut (:6-30). The book is asked 180 ms after the
//! last keystroke, not at each one, nothing is asked for a blank text or
//! for the text answered last, and only the answer to the newest question
//! is shown: one for a text that has changed since is dropped (:56-64,
//! :129-172, [`Suggesting`]). Enter keeps what is typed unless the arrows
//! have reached a row (:23-27, :268-277).
//!
//! What both do as md3e's field does it, as the QML's did: Down opens the
//! list on its first row, or the account picker's on the account chosen
//! while nothing is typed (nothing since the field got the focus, a row was
//! taken or the list closed with none taken, or no more than spaces), or
//! moves down; Up moves back, and from the first row goes back to what is
//! typed, but in the account picker, whose first row Enter takes anyway;
//! Escape closes the list, and reaches the window only while the list is
//! closed; a click takes a row; the list closes when the field loses the
//! focus, so one picker's list at most is open in the window
//! (AccountPicker.qml:312-316). A press outside the list and its field
//! closes the list and does nothing else in the window, and the field keeps
//! the keys, as the QML's description picker swallowed that press
//! (DescriptionPicker.qml:319-330), so from a picker whose list is open to
//! another field is two presses (her pick, 7/12/2026); the QML's account
//! picker let it through (AccountPicker.qml:312-316). A list closed with
//! no row taken puts the account picker's account back, as above, and
//! leaves the description picker's text as it is: that is the description
//! typed, not a search over a choice. The pointer over a row lights it and
//! never moves the keyboard's row, in both: the QML's account picker let a
//! pointer that moved take it (:402-408), which md3e's field does not.
//!
//! What differs in the look: the rows are md3e's compact menu's, 32 high
//! where the QML's were 24, so the seven rows each list shows before it
//! scrolls are 240 high where they were 168 (AccountPicker.qml:170-171)
//! and 176 (DescriptionPicker.qml:337, :344); the account picker
//! marks the account chosen already in md3e's chosen colours, `red` with
//! `ground` on it, where the QML wrote its name in `purple` (:369, :383);
//! the account picker says nothing when nothing matches, where the QML
//! said "no match" (:336-349); and the description picker has no count in
//! its corner while its list is closed (the "×3 ▾" badge, :280-317).

use crate::model::Kind;
use crate::model::rank::{self, Found, Query};
use crate::model::reply::Balance;
use crate::state::AppState;
use crate::theme::MONO_FAMILY;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{
    AutocompleteStyle, EnterTakes, TextFieldStyle, autocomplete_field, suggestion,
};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// An account a picker offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub account_id: i64,
    pub name: String,
    pub kind: String,
}

impl Choice {
    /// The open accounts, as the window's forms offer them
    /// (`account.balances`, modules/EntryForm.qml:363-392), in the core's
    /// order.
    pub fn of(balances: &[Balance]) -> Vec<Choice> {
        balances
            .iter()
            .map(|account| Choice {
                account_id: account.account_id,
                name: account.name.clone(),
                kind: account.kind.clone(),
            })
            .collect()
    }

    /// Whether money can sit in it on its way, as at a chain's stop: an
    /// asset or a liability (`passThroughAccounts`,
    /// modules/EntryForm.qml:91-93).
    pub fn holds(&self) -> bool {
        Kind::of(&self.kind).is_some_and(Kind::holds)
    }
}

/// What a form's account picker offers of the open accounts `accounts`:
/// every one, or for a chain's stop only those money can sit in, assets
/// and liabilities (`passThroughAccounts`, modules/EntryForm.qml:91-93,
/// modules/SeriesForm.qml:78).
pub fn offered(accounts: Memo<Vec<Balance>>, passing: bool) -> impl Fn() -> Vec<Choice> + 'static {
    move || {
        accounts.with(|all| {
            Choice::of(all)
                .into_iter()
                .filter(|account| !passing || account.holds())
                .collect()
        })
    }
}

/// The accounts that match `query`, best first (`matches`,
/// AccountPicker.qml:183-208), by the window's one ranking
/// (`model::rank`): those whose name is the query, then those whose name
/// starts with it, then those with a later word of their name that starts
/// with it, then those whose name has it inside a word, then those whose
/// kind has it in it; within each, in the order they were given, so
/// nothing moves between keystrokes but what changes tier. The QML had no
/// tier for a later word: "card" found "Discard" and "Credit card" in
/// their order, and here "Credit card" first (Sophie's pick, 9/12/2026).
/// Without case, and with the spaces around the query left out. Every
/// account, in its order, for a query of nothing.
pub fn ranked<'a>(accounts: &'a [Choice], query: &str) -> Vec<&'a Choice> {
    let query = Query::new(query);
    if query.is_empty() {
        return accounts.iter().collect();
    }
    rank::ranked(accounts, |account| match query.found_in(&account.name) {
        Some(Found::Whole) => Some(0),
        Some(Found::Start) => Some(1),
        Some(Found::Word) => Some(2),
        Some(Found::Inside) => Some(3),
        None => query.found_in(&account.kind).map(|_| 4),
    })
}

/// What a field to search in says while it is empty
/// (AccountPicker.qml:322).
pub const SEARCH_HINT: &str = "search name or kind…";

/// What a recurring payment's description hints at while it is empty, in
/// the form for a new one and in the rules' editor
/// (modules/SeriesForm.qml:339, modules/RuleEditor.qml:594).
pub const DESCRIPTION_HINT: &str = "Rent, Salary, Netflix…";

/// How many accounts the account picker's list shows before it scrolls
/// (AccountPicker.qml:170-171).
const ACCOUNT_ROWS: usize = 7;

/// The account picker: `accounts` are offered, and `chosen` is the one
/// chosen, which a row taken sets. `input` is given the field's input, to
/// focus it by. `style` says the rest of the field: its label, "from", say;
/// it hints at [`SEARCH_HINT`] while it is empty, and its `input_ref` is
/// `input`. Enter is the picker's alone: an `on_submit` in `style` is never
/// called. The list opens on the account chosen, lit, while nothing is
/// typed since the field got the focus, a row was taken or the list closed
/// with none taken, so Enter keeps it; and while no more than spaces are,
/// which search for nothing. A list closed with no row taken puts the
/// account chosen back in the field, chosen whole, or leaves the field
/// empty with none chosen. An Enter held with Ctrl, Alt or the logo key
/// takes nothing and goes on to what is around the picker, a form's
/// shortcut.
pub fn account_picker(
    accounts: impl Fn() -> Vec<Choice> + 'static,
    chosen: Signal<Option<i64>>,
    input: NodeRef,
    style: TextFieldStyle,
) -> Div {
    account_picker_telling(accounts, chosen, signal(false), input, style)
}

/// [`account_picker`], which keeps `untaken` set while its field holds
/// what was typed in it and is not the chosen account's name as the picker
/// writes it: a search that no row was taken for, so that a form that
/// writes what its fields show counts that account as not chosen (the
/// payment form's, Sophie's pick, 7/12/2026). It is clear while nothing is
/// typed since the field got the keys, once a row is taken, once the list
/// closes with none taken and the name is put back, and once the field is
/// left; and while what is typed is that name, letter for letter.
pub fn account_picker_telling(
    accounts: impl Fn() -> Vec<Choice> + 'static,
    chosen: Signal<Option<i64>>,
    untaken: Signal<bool>,
    input: NodeRef,
    style: TextFieldStyle,
) -> Div {
    let accounts = memo(accounts);
    let text = signal(String::new());
    // Whether the field has the focus, and whether something was typed in
    // it since it got it or since a row was taken.
    let (focused, typed) = (signal(false), signal(false));
    let name = move || {
        let id = chosen.get();
        accounts.with(|all| {
            all.iter()
                .find(|account| Some(account.account_id) == id)
                .map(|account| account.name.clone())
                .unwrap_or_default()
        })
    };
    // Away from the field, it shows the account chosen, or nothing.
    effect(move || {
        let name = name();
        if !untrack(|| focused.get()) {
            text.set_if_changed(name);
        }
    });
    effect(move || {
        let searching = typed.get() && text.with(|text| *text != name());
        untaken.set_if_changed(searching);
    });
    let field = style
        .placeholder(SEARCH_HINT)
        .input_ref(input)
        .on_input(move |_| typed.set(true))
        .on_focus_change(move |on| {
            focused.set(on);
            typed.set(false);
            text.set(if on { String::new() } else { untrack(name) });
        });
    autocomplete_field(
        text,
        move || {
            let query = if typed.get() {
                text.get()
            } else {
                String::new()
            };
            let chosen = chosen.get();
            accounts.with(|all| {
                ranked(all, &query)
                    .into_iter()
                    .map(|account| {
                        suggestion(account.account_id, account.name.clone())
                            .trailing(account.kind.clone())
                            .selected(Some(account.account_id) == chosen)
                    })
                    .collect()
            })
        },
        AutocompleteStyle::new()
            .field(field)
            .enter_takes(EnterTakes::First)
            .open_on_focus()
            .open_on_selected()
            .trailing_font_family(MONO_FAMILY)
            .max_rows(ACCOUNT_ROWS)
            .on_take(move |id: &i64| {
                typed.set(false);
                chosen.set(Some(*id));
                // The name is in the field: chosen whole, so that what is
                // typed next searches afresh.
                let name = untrack(name);
                input.set_text(&name, (0, name.len()));
            })
            // Closed with no row taken, the list leaves the account
            // chosen in the field, chosen whole as after a take, and what
            // was typed is dropped. The field keeps the keys.
            .on_close(move || {
                typed.set(false);
                let name = untrack(name);
                input.set_text(&name, (0, name.len()));
                text.set(name);
            }),
    )
    // After md3e's field has taken a row with it, if it did: an Enter that
    // took none is not the field's `on_submit`, nor the form's. One held
    // with Ctrl, Alt or the logo key, which md3e's field leaves alone, is
    // not the field's either, and goes on to the form, whose shortcut it
    // is: Ctrl+Enter records a payment (`entry`).
    .on_key_down(|key| {
        if matches!(key.key, Key::Named(NamedKey::Enter)) {
            key.prevent_default();
            let m = key.modifiers;
            if !(m.ctrl || m.alt || m.logo) {
                key.stop_propagation();
            }
        }
    })
}

/// A description the book has, and how often it was used
/// (`txn.descriptions`, DescriptionPicker.qml:45-49). The answer's
/// `last_on` breaks the core's ties and is not shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    pub description: String,
    pub count: i64,
}

/// What `txn.descriptions` answered, if it reads: `[{ description, count,
/// last_on }]`, most used first.
pub fn used(answer: &Value) -> Option<Vec<Used>> {
    answer
        .as_array()?
        .iter()
        .map(|row| {
            Some(Used {
                description: row.get("description")?.as_str()?.to_owned(),
                count: row.get("count")?.as_i64()?,
            })
        })
        .collect()
}

/// How long a pause in typing is before the book is asked
/// (DescriptionPicker.qml:132-136).
pub const PAUSE: Duration = Duration::from_millis(180);
/// How many descriptions are asked for (DescriptionPicker.qml:151).
pub const ASKED: i64 = 50;
/// How many descriptions the description picker's list shows before it
/// scrolls: 176 high for rows of 24 (DescriptionPicker.qml:337, :344).
const DESCRIPTION_ROWS: usize = 7;

/// How the descriptions that have a text in them are asked for, and the
/// answer heard: none for a refusal, or for an answer that does not read.
pub type Ask = Rc<dyn Fn(&str, Box<dyn FnOnce(Option<Vec<Used>>)>)>;

/// Asking the window's book: `txn.descriptions`, which only reads. A
/// refusal shows in the header, as the QML's `Ledger.request` showed it.
pub fn asking(state: AppState) -> Ask {
    Rc::new(
        move |prefix: &str, heard: Box<dyn FnOnce(Option<Vec<Used>>)>| {
            state.request(
                "txn.descriptions",
                json!({ "prefix": prefix, "limit": ASKED }),
                move |reply| heard(reply.ok().as_ref().and_then(used)),
            );
        },
    )
}

/// What the description picker suggests, and the asking that fills it
/// (DescriptionPicker.qml:45-64, :97-104, :129-184). Made in the form that
/// holds the picker, which clears it when it clears the field.
#[derive(Clone)]
pub struct Suggesting {
    ask: Ask,
    /// The newest answer shown (`suggestions`).
    pub shown: Signal<Vec<Used>>,
    /// The text that answer is for (`lastQuery`): asked again, it is
    /// answered from what is shown.
    last: Rc<RefCell<String>>,
    /// Counts the questions and what overtakes them (`seq`): an answer is
    /// shown only if nothing has since.
    seq: Rc<Cell<u64>>,
    /// The question that waits for a pause in typing (`debounce`).
    waiting: Rc<Cell<Option<Timeout>>>,
}

impl Suggesting {
    /// Nothing suggested yet. Make it in the form, which owns what it
    /// shows.
    pub fn new(ask: Ask) -> Suggesting {
        Suggesting {
            ask,
            shown: signal(Vec::new()),
            last: Rc::default(),
            seq: Rc::default(),
            waiting: Rc::default(),
        }
    }

    /// Something was typed: the book is asked once typing has paused for
    /// [`PAUSE`], about what `text` holds then (`debounce.restart()`,
    /// DescriptionPicker.qml:261-267).
    pub fn typed(&self, text: Signal<String>) {
        self.stop_waiting();
        let this = self.clone();
        let timer = set_timeout(PAUSE, move || {
            if text.is_alive() {
                this.ask_now(&text.get_untracked());
            }
        });
        self.waiting.set(Some(timer));
    }

    /// Asks the book about `text` now (`ask`, DescriptionPicker.qml:138-172).
    /// A blank text is no question: what is shown goes, and an answer on
    /// its way is overtaken. The text answered last is not asked again. An
    /// answer is shown only if no question and no clearing came after its
    /// own, and a refusal shows nothing and is asked again next time.
    pub fn ask_now(&self, text: &str) {
        let query = text.trim().to_owned();
        if query.is_empty() {
            self.overtake();
            *self.last.borrow_mut() = String::new();
            self.show(Vec::new());
            return;
        }
        if *self.last.borrow() == query {
            return;
        }
        let mine = self.overtake();
        let (seq, last, shown) = (self.seq.clone(), self.last.clone(), self.shown);
        (self.ask)(
            &query.clone(),
            Box::new(move |answer| {
                if seq.get() != mine || !shown.is_alive() {
                    return;
                }
                match answer {
                    Some(answer) => {
                        *last.borrow_mut() = query;
                        shown.set(answer);
                    }
                    None => shown.set(Vec::new()),
                }
            }),
        );
    }

    /// A suggestion was taken: what was shown answered what was typed
    /// before it, so it goes, and an answer on its way is overtaken (`choose`,
    /// DescriptionPicker.qml:174-184).
    pub fn taken(&self) {
        self.overtake();
        *self.last.borrow_mut() = String::new();
        self.show(Vec::new());
    }

    /// The form is cleared: the same, and the question that waits goes too
    /// (`clear`, DescriptionPicker.qml:97-104).
    pub fn clear(&self) {
        self.stop_waiting();
        self.taken();
    }

    /// A question more, or an abandoning, which overtakes every question
    /// before it. Gives its number.
    fn overtake(&self) -> u64 {
        let next = self.seq.get() + 1;
        self.seq.set(next);
        next
    }

    fn stop_waiting(&self) {
        if let Some(waiting) = self.waiting.take() {
            waiting.cancel();
        }
    }

    fn show(&self, list: Vec<Used>) {
        if self.shown.is_alive() {
            self.shown.set(list);
        }
    }
}

/// The description picker: a field bound to `text`, suggesting what
/// `suggesting` has heard, each with how often it was used, in monospace
/// ("×3", DescriptionPicker.qml:386-399). `style` says the rest of the
/// field: its label, and what Enter does with the text (`on_submit`).
pub fn description_picker(
    text: Signal<String>,
    suggesting: Suggesting,
    style: TextFieldStyle,
) -> Div {
    let shown = suggesting.shown;
    let typing = suggesting.clone();
    autocomplete_field(
        text,
        move || {
            shown.with(|list| {
                list.iter()
                    .map(|used| {
                        suggestion(used.description.clone(), used.description.clone())
                            .trailing(format!("×{}", used.count))
                    })
                    .collect()
            })
        },
        AutocompleteStyle::new()
            .field(style.on_input(move |_| typing.typed(text)))
            .trailing_font_family(MONO_FAMILY)
            .max_rows(DESCRIPTION_ROWS)
            .on_take(move |_: &String| suggesting.taken()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(id: i64, name: &str, kind: &str) -> Choice {
        Choice {
            account_id: id,
            name: name.into(),
            kind: kind.into(),
        }
    }

    fn names(found: Vec<&Choice>) -> Vec<&str> {
        found
            .into_iter()
            .map(|account| account.name.as_str())
            .collect()
    }

    /// Her kind of book: the current account first, as account 1.
    fn book() -> Vec<Choice> {
        vec![
            account(1, "Current account", "asset"),
            account(2, "Savings", "asset"),
            account(3, "Rent", "expense"),
            account(4, "Rent", "liability"),
            account(5, "Parent loan", "liability"),
            account(6, "Card", "liability"),
            account(7, "Groceries", "expense"),
            account(8, "Rentals in", "income"),
        ]
    }

    #[test]
    fn the_name_typed_whole_comes_first_then_names_that_start_with_it_then_the_rest() {
        let book = book();
        // AccountPicker.qml:183-188: "rent" put "Current account" first
        // when the list was in the accounts' order.
        assert_eq!(
            names(ranked(&book, "rent")),
            [
                "Rent",
                "Rent",
                "Rentals in",
                "Current account",
                "Parent loan"
            ]
        );
        // The two of one name stay in their order, told apart by kind.
        let rents = ranked(&book, "rent");
        assert_eq!((rents[0].account_id, rents[1].account_id), (3, 4));
        // Without case, and with spaces around it left out.
        assert_eq!(
            names(ranked(&book, "  RENT ")),
            names(ranked(&book, "rent"))
        );
        // A kind narrows to its accounts, after any name that has it.
        assert_eq!(
            names(ranked(&book, "liab")),
            ["Rent", "Parent loan", "Card"]
        );
        assert_eq!(
            names(ranked(&book, "asset")),
            ["Current account", "Savings"]
        );
        // A name that has it beats a kind that has it.
        let mixed = vec![
            account(1, "Expenses claimed", "asset"),
            account(2, "Food", "expense"),
        ];
        assert_eq!(
            names(ranked(&mixed, "expense")),
            ["Expenses claimed", "Food"]
        );
        // Each tier in the order given: the names with an "a" in them, then
        // the one Rent whose kind has one; the expenses have none.
        let a = ranked(&book, "a");
        assert_eq!(
            names(a.clone()),
            [
                "Current account",
                "Savings",
                "Parent loan",
                "Card",
                "Rentals in",
                "Rent"
            ]
        );
        assert_eq!(a[5].account_id, 4);
        // A later word of a name that starts with it comes before a name
        // that has it inside a word, whatever their order (Sophie's pick,
        // 9/12/2026): where the QML listed "Savings" first.
        assert_eq!(names(ranked(&book, "in")), ["Rentals in", "Savings"]);
        let cards = vec![
            account(1, "Discard", "expense"),
            account(2, "Credit card", "liability"),
            account(3, "Cards", "liability"),
            account(4, "Card", "liability"),
        ];
        assert_eq!(
            names(ranked(&cards, "card")),
            ["Card", "Cards", "Credit card", "Discard"]
        );
        // Nothing typed: every account, in its order. Nothing that matches:
        // none.
        assert_eq!(ranked(&book, "").len(), book.len());
        assert_eq!(names(ranked(&book, "   ")), names(book.iter().collect()));
        assert!(ranked(&book, "zz").is_empty());
    }

    #[test]
    fn what_txn_descriptions_answers_is_read_most_used_first() {
        let answer = json!([
            { "description": "Weekly shop", "count": 12, "last_on": "2026-12-01" },
            { "description": "Wine", "count": 1, "last_on": "2026-11-02" },
        ]);
        assert_eq!(
            used(&answer),
            Some(vec![
                Used {
                    description: "Weekly shop".into(),
                    count: 12
                },
                Used {
                    description: "Wine".into(),
                    count: 1
                },
            ])
        );
        assert_eq!(used(&json!([])), Some(vec![]));
        for odd in [
            json!({}),
            json!([{ "description": "x" }]),
            json!([{ "count": 1 }]),
        ] {
            assert_eq!(used(&odd), None, "{odd}");
        }
    }
}
