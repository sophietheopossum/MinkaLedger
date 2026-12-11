//! What the window holds while it is open: which panel shows, the date it
//! is as of, what it shows of the core, what the core answered to the
//! requests it makes as it opens, which accounts are chosen and which
//! scenarios are on, what is typed in the payment form, in the new account
//! form and in the form for a new recurring payment, what the scenarios
//! panel, the account manager, the panel that empties the book, the
//! currencies panel, the brief, the rules panel, the payments register,
//! the backups and the import tab hold, the occurrence open in its editor,
//! the rule that editor asked the rules panel to open, and the file
//! chooser while it shows.
//!
//! The QML keeps which panel shows in eleven booleans (shell.qml:34-38,
//! :98-108), switched on and off by hand in each button's handler
//! (shell.qml:439-517). Here it is one value, [`Panel`], so one panel shows
//! at a time, and the rule for what a panel goes back to when it closes is
//! written once ([`Panel::closes_to`]).

use crate::backup::Backup;
use crate::brief::Briefing;
use crate::core::{Core, Reply, Status};
use crate::currencies::Currencies;
use crate::emptying::Emptying;
use crate::entry::Payment;
use crate::import::Import;
use crate::kit::choose::{Chooser, Places};
use crate::manager::Manager;
use crate::model::Scales;
use crate::model::lines::{kept, picked, still_on, toggled};
use crate::model::reply::{
    Balance, balances as read_balances, currencies as read_currencies,
    scenarios as read_scenarios,
};
use crate::overview::new_account::NewAccount;
use crate::overview::occurrence::Editing;
use crate::payments::Payments;
use crate::rail::BookPath;
use crate::rules::Rules;
use crate::scenarios::WhatIf;
use crate::series::Series;
use crate::today::{AsOf, iso};
use anti_webui::core::reactive::effect_with;
use anti_webui::prelude::*;
use anti_webui_md3e::components::{Snackbar, Snackbars, snackbars};
use chrono::NaiveDate;
use serde_json::{Value, json};
use std::rc::Rc;
use std::time::Duration;

/// Where the form for a new recurring payment was opened from, which is
/// where it goes back to (`seriesFromRules`, shell.qml:102).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesFrom {
    /// The rules panel's "+ new" (shell.qml:968-973).
    Rules,
    /// A scenario's "Add a payment": the form then builds a hypothetical
    /// payment in that scenario (shell.qml:948-955), the one
    /// [`AppState::new_hypothetical`] names.
    Scenario,
}

/// The scenario a new recurring payment is made in when a scenario's "Add
/// a payment" opens the form: a hypothetical payment, which the projection
/// counts only while that scenario is on (`seriesScenario`,
/// `seriesScenarioName`, shell.qml:107-108). One value, so that the id and
/// the name the form is headed with never part (Sophie's pick, 7/12/2026).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypothetical {
    pub scenario_id: i64,
    pub name: String,
}

/// What shows under the header. One at a time: the QML's panels were made
/// to step aside for one another, each a full screen of its own
/// (shell.qml:71-78, :526-529).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panel {
    /// No panel is open (`!panelOpen`, shell.qml:74-78): the accounts, the
    /// balance chart and what is coming.
    #[default]
    Overview,
    /// Recording a payment (`showEntry`, shell.qml:99).
    Entry,
    /// Every recurring payment's rule, and its editor (`showRules`,
    /// shell.qml:101).
    Rules,
    /// The form for a new recurring payment (`showSeries`, shell.qml:100).
    Series(SeriesFrom),
    /// Importing a statement (`showImport`, shell.qml:103).
    Import,
    /// Backing the book up, and the two readable exports (`showExport`,
    /// shell.qml:104).
    Export,
    /// The payments, to search and edit (`showPayments`, shell.qml:37).
    Payments,
    /// The payments as a graph of visits to accounts (`showGraph`,
    /// shell.qml:38).
    Graph,
    /// The what-if scenarios (`showScenarios`, shell.qml:106).
    Scenarios,
    /// The computed brief (`showBrief`, shell.qml:105).
    Brief,
    /// The account manager: every account, the hidden ones too, to rename,
    /// to give an opening balance, to hide or show again and to delete
    /// (`editAccounts`, shell.qml:34, :707-720), opened by "edit" in
    /// ACCOUNTS (shell.qml:564-569). The QML put it in ACCOUNTS' 260 wide
    /// box in place of the list; here it is a panel of its own, across the
    /// window (Sophie's pick, 8/12/2026).
    Accounts,
    /// The book's currencies (`showCurrencies`, shell.qml:36), opened by
    /// the new account form's "+ currency…" (shell.qml:634-643).
    Currencies,
    /// Emptying the book (`showDanger`, shell.qml:35), opened by "empty
    /// this book…" in the account manager (shell.qml:714-719).
    Danger,
}

impl Panel {
    /// Every panel, the overview first.
    pub const ALL: [Panel; 14] = [
        Panel::Overview,
        Panel::Entry,
        Panel::Rules,
        Panel::Series(SeriesFrom::Rules),
        Panel::Series(SeriesFrom::Scenario),
        Panel::Import,
        Panel::Export,
        Panel::Payments,
        Panel::Graph,
        Panel::Scenarios,
        Panel::Brief,
        Panel::Accounts,
        Panel::Currencies,
        Panel::Danger,
    ];

    /// The name `--panel` takes for it.
    pub fn id(self) -> &'static str {
        match self {
            Panel::Overview => "overview",
            Panel::Entry => "payment",
            Panel::Rules => "recurring",
            Panel::Series(SeriesFrom::Rules) => "new-recurring",
            Panel::Series(SeriesFrom::Scenario) => "hypothetical",
            Panel::Import => "import",
            Panel::Export => "back-up",
            Panel::Payments => "payments",
            Panel::Graph => "graph",
            Panel::Scenarios => "what-if",
            Panel::Brief => "brief",
            Panel::Accounts => "accounts",
            Panel::Currencies => "currencies",
            Panel::Danger => "empty-book",
        }
    }

    pub fn named(name: &str) -> Option<Panel> {
        Panel::ALL.into_iter().find(|panel| panel.id() == name)
    }

    /// The names `--panel` takes, for a usage error.
    pub fn names() -> String {
        Panel::ALL.map(Panel::id).join(", ")
    }

    /// What the panel is headed with: the QML panel's own first line. The
    /// overview has none in the QML, whose three parts are headed
    /// ACCOUNTS, BALANCE and UPCOMING (shell.qml:552, :783, :1046).
    pub fn title(self) -> &'static str {
        match self {
            Panel::Overview => "OVERVIEW",
            // modules/EntryForm.qml:335
            Panel::Entry => "RECORD A PAYMENT",
            // modules/RulesPanel.qml:379
            Panel::Rules => "RECURRING PAYMENTS",
            // modules/SeriesForm.qml:318-321. A hypothetical one goes on to
            // name its scenario.
            Panel::Series(SeriesFrom::Rules) => "NEW RECURRING PAYMENT",
            Panel::Series(SeriesFrom::Scenario) => "HYPOTHETICAL PAYMENT",
            // modules/ImportPanel.qml:172
            Panel::Import => "IMPORT A STATEMENT",
            // modules/ExportPanel.qml:388
            Panel::Export => "BACK UP THIS BOOK",
            // modules/PaymentsPanel.qml:533
            Panel::Payments => "PAYMENTS",
            // modules/GraphPanel.qml:707
            Panel::Graph => "GRAPH",
            // modules/ScenarioPanel.qml:146
            Panel::Scenarios => "SCENARIOS",
            // modules/AnalysisPanel.qml:112
            Panel::Brief => "BRIEF",
            // The QML's had none: it was ACCOUNTS while the accounts were
            // edited (`editAccounts`, shell.qml:34), and ACCOUNTS is the
            // overview's.
            Panel::Accounts => "EDIT ACCOUNTS",
            // modules/CurrencyPanel.qml:131
            Panel::Currencies => "CURRENCIES",
            // modules/DangerZone.qml:112
            Panel::Danger => "EMPTY THIS BOOK",
        }
    }

    /// What shows once the panel is done with, by saving, by its own Done
    /// or by a cancel. The form for a new recurring payment goes back to
    /// where it was opened from: the rules (`backFromSeries`,
    /// shell.qml:167-173), or the scenarios, where the QML's went back to
    /// the overview (Sophie's pick, 7/12/2026). Emptying the book goes back
    /// to the account manager it was opened from (Sophie's pick, 8/12/2026),
    /// as the QML's did, whose accounts were still being edited under it
    /// (shell.qml:935). Every other panel only hides itself, which leaves
    /// the overview (shell.qml:899, :908, :920, :927, :974, :1011).
    pub fn closes_to(self) -> Panel {
        match self {
            Panel::Series(SeriesFrom::Rules) => Panel::Rules,
            Panel::Series(SeriesFrom::Scenario) => Panel::Scenarios,
            Panel::Danger => Panel::Accounts,
            _ => Panel::Overview,
        }
    }

    /// Which destination's tab is chosen while the panel shows. The form
    /// for a new recurring payment lights the tab it was opened from:
    /// "recurring" from the rules (shell.qml:448), "what if" from a
    /// scenario, where the QML lit "recurring" (Sophie's pick, 7/12/2026).
    /// The account manager, the currencies and emptying the book have no
    /// button in the QML, and are reached from the overview, so they light
    /// the overview (Sophie's pick for the manager, 8/12/2026).
    pub fn destination(self) -> Destination {
        match self {
            Panel::Overview | Panel::Accounts | Panel::Currencies | Panel::Danger => {
                Destination::Overview
            }
            Panel::Entry => Destination::Entry,
            Panel::Rules | Panel::Series(SeriesFrom::Rules) => Destination::Rules,
            Panel::Import => Destination::Import,
            Panel::Export => Destination::Export,
            Panel::Payments => Destination::Payments,
            Panel::Graph => Destination::Graph,
            Panel::Scenarios | Panel::Series(SeriesFrom::Scenario) => Destination::Scenarios,
            Panel::Brief => Destination::Brief,
        }
    }
}

/// Where the navigation goes: the QML's eight header buttons, and the
/// overview, which in the QML is what shows while none of them is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Overview,
    Entry,
    Rules,
    Import,
    Export,
    Payments,
    Graph,
    Scenarios,
    Brief,
}

impl Destination {
    /// Every destination, in the order of the tabs: the overview, then the
    /// QML's eight in its order (shell.qml:439-517).
    pub const ALL: [Destination; 9] = [
        Destination::Overview,
        Destination::Entry,
        Destination::Rules,
        Destination::Import,
        Destination::Export,
        Destination::Payments,
        Destination::Graph,
        Destination::Scenarios,
        Destination::Brief,
    ];

    /// The tab's label: the QML button's while its panel is closed
    /// (shell.qml:440, :448, :467, :476, :485, :496, :505, :512). The
    /// overview has no button there, so its label is this window's.
    pub fn label(self) -> &'static str {
        match self {
            Destination::Overview => "overview",
            Destination::Entry => "+ payment",
            Destination::Rules => "recurring",
            Destination::Import => "import",
            Destination::Export => "back up",
            Destination::Payments => "payments",
            Destination::Graph => "graph",
            Destination::Scenarios => "what if",
            Destination::Brief => "brief",
        }
    }

    /// The panel the destination opens.
    pub fn panel(self) -> Panel {
        match self {
            Destination::Overview => Panel::Overview,
            Destination::Entry => Panel::Entry,
            Destination::Rules => Panel::Rules,
            Destination::Import => Panel::Import,
            Destination::Export => Panel::Export,
            Destination::Payments => Panel::Payments,
            Destination::Graph => Panel::Graph,
            Destination::Scenarios => Panel::Scenarios,
            Destination::Brief => Panel::Brief,
        }
    }
}

/// What the core answered to the requests the window makes as it opens
/// ([`AppState::refresh`]), each as the JSON it came as, and `None` until
/// its first answer. A request that fails keeps what was there, and shows
/// only in the header's error line, as in the QML (shell.qml:137-153).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loaded {
    /// `account.balances`: the open accounts with their balances as of
    /// today (`accounts`, shell.qml:32).
    pub balances: Option<Value>,
    /// `account.history`: each open account's balance over the year before
    /// today (`history`, shell.qml:87).
    pub history: Option<Value>,
    /// `scenario.list` (`scenarios`, shell.qml:96).
    pub scenarios: Option<Value>,
    /// `account.list`: every account, the closed ones too (`allAccounts`,
    /// shell.qml:33).
    pub accounts: Option<Value>,
    /// `currency.list` (`currencies`, shell.qml:70).
    pub currencies: Option<Value>,
    /// `forecast.project`: what is coming in the year after today
    /// (`projection`, shell.qml:79).
    pub projection: Option<Value>,
    /// The core's revision when the projection kept was asked for: what
    /// UPCOMING shows from it is of the book as it was then
    /// (`overview::occurrence::rows_are_current`).
    pub projection_at: u64,
}

impl Loaded {
    /// The open accounts, as `account.balances` answered (`accounts`,
    /// shell.qml:32): none while it has not, or does not read.
    pub fn open_accounts(&self) -> Vec<Balance> {
        self.balances
            .as_ref()
            .and_then(|answer| read_balances(answer).ok())
            .unwrap_or_default()
    }

    /// Each currency's scale, as `currency.list` answered, or 2 for all
    /// while it has not, or does not read (services/Money.qml:42-47).
    pub fn scales(&self) -> Scales {
        self.currencies
            .as_ref()
            .and_then(|answer| read_currencies(answer).ok())
            .map(|currencies| Scales::of(&currencies))
            .unwrap_or_default()
    }
}

/// What "Edit rule…" in the occurrence editor asks the rules panel to open:
/// the rule the occurrence comes from, as a change from that occurrence's
/// slot (`openRule`, shell.qml:158-166, and `rulesPanel.openRule`). Ids are
/// reused once they are free (no table has AUTOINCREMENT), so it stands
/// only while the book has not been written to since it was asked:
/// [`AppState::take_rule_to_open`] gives it while the core's revision is
/// still `revision`, and none once it has moved. It is given once, so a
/// later visit to the rules opens no rule asked for before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleAsked {
    /// The recurring payment, by its id: for a chain's occurrence, the hop
    /// that was clicked.
    pub series_id: i64,
    /// The slot the change is to start from.
    pub occurrence_on: NaiveDate,
    /// The core's revision when it was asked.
    pub revision: u64,
}

/// The window's state: signals, so it is `Copy` and every view reads the
/// same ones.
#[derive(Clone, Copy)]
pub struct AppState {
    /// The panel that shows.
    pub panel: Signal<Panel>,
    /// The local date, which everything shown is as of (`asOf`,
    /// shell.qml:80). The window keeps it the clock's (`today::follow`); a
    /// picture and a test set it.
    pub today: Signal<NaiveDate>,
    /// What the header shows of the core, and the revision that every
    /// write bumps.
    pub core: Status,
    /// What the core answered as the window opened, and after every write
    /// and every turn of the date since.
    pub loaded: Signal<Loaded>,
    /// The accounts chosen in ACCOUNTS, in the order they were chosen, which
    /// the chart draws a line to each of; with none it draws the totals
    /// (`selectedAccounts`, shell.qml:88-91).
    pub selected: Signal<Vec<i64>>,
    /// The scenarios that are on, which the projection counts, in the order
    /// they were switched on (`activeScenarios`, shell.qml:97). One the
    /// book's `scenario.list` no longer has is let go as the list is
    /// answered ([`AppState::refresh`]).
    pub scenarios_on: Signal<Vec<i64>>,
    /// The window's box, which has the keys while nothing in it does
    /// (`frame::root`). What took the focus for a while, as a menu does,
    /// gives it back here when it goes, or the keys would go to nothing and
    /// Escape would not reach the window.
    pub keys: NodeRef,
    /// Where short confirmations show, one at a time: md3e's snackbars, at
    /// the foot of the window, whose place `frame::root` holds
    /// ([`AppState::confirm`]).
    pub snackbars: Snackbars,
    /// What the payment form holds (`entry`), which lasts while another
    /// panel shows, as the QML's form did while it was hidden.
    pub payment: Payment,
    /// What the new account form in ACCOUNTS holds, and whether it shows
    /// (`overview::new_account`), which lasts while another panel shows,
    /// as the QML's did.
    pub account: NewAccount,
    /// What the form for a new recurring payment holds (`series`), which
    /// lasts while another panel shows, as the QML's form did while it was
    /// hidden, and the scenario it was opened for.
    pub series: Series,
    /// What the scenarios panel holds (`scenarios`): the scenario chosen,
    /// what it is asked and what it answered, which lasts while another
    /// panel shows, as the QML's panel's did while it was hidden.
    pub what_if: WhatIf,
    /// What the account manager holds (`manager`): the row whose editor is
    /// open and what is typed in it, the delete armed and what its status
    /// line says, until the panel is left.
    pub manager: Manager,
    /// What the panel that empties the book holds (`emptying`): what the
    /// book has, what is typed and what the emptying came to.
    pub emptying: Emptying,
    /// What the currencies panel holds (`currencies`): what is typed in
    /// it and what its line says.
    pub currencies: Currencies,
    /// What the brief holds (`brief`): the core's answer and whether it is
    /// being asked for, which lasts while another panel shows until the
    /// book is written to.
    pub brief: Briefing,
    /// What the rules panel holds (`rules`): the core's answer, the
    /// filter, the search, the end chooser and the editor open, which
    /// lasts while another panel shows, but for the chooser and the editor.
    pub rules: Rules,
    /// What the payments register holds (`payments`): what is listed,
    /// searched for and ticked, the payment kept and the pane open, which
    /// last while another panel shows.
    pub payments: Payments,
    /// The occurrence open in the overview's editor, if one is, and what
    /// is typed in it (`overview::occurrence`).
    pub editing: Editing,
    /// The rule "Edit rule…" asked the rules panel to open, which that
    /// panel takes while it stands ([`AppState::take_rule_to_open`]).
    pub asked_rule: Signal<Option<RuleAsked>>,
    /// What the backups panel holds (`backup`): where each file goes, what
    /// is in flight and what the last of each came to, which last while
    /// another panel shows.
    pub backup: Backup,
    /// The desktop's file chooser, one at a time, and which button's
    /// shows (`kit::choose`): none is attached until the window gives the
    /// portal's, or a test its stand-in.
    pub chooser: Chooser,
    /// Her home, from which a path is shown, and the folder for documents,
    /// where the backups go first (`kit::choose::Places`): none until the
    /// window gives the session's, or a test or a picture its own.
    pub places: Signal<Places>,
    /// What the import tab holds (`import`): the file chosen, what the
    /// core read of it, the mapping, the batch under review and its ticks
    /// on their way, which last while another panel shows.
    pub import: Import,
    /// What the graph tab holds (`graph`): the core's answer drawn, the
    /// visits split, where each is, the pan and zoom, what is chosen and
    /// what its line says, which last while another panel shows.
    pub graph: crate::graph::Tab,
    /// The book that is open, or none: the header shows it, and with none
    /// the window is the page that says no book was named.
    book: Signal<Option<BookPath>>,
    /// Where a call goes ([`AppState::request`]).
    calls: Signal<Rc<Core>>,
}

impl AppState {
    /// Makes the state for a window over `book`, as of `today`, showing the
    /// overview, with no core yet: until one is attached every call fails
    /// at once. Call it in the window's root: the signals then belong to
    /// the window and not to a panel.
    pub fn new(book: Option<BookPath>, today: NaiveDate) -> AppState {
        let core = Status::new();
        AppState {
            panel: signal(Panel::default()),
            today: signal(today),
            core,
            loaded: signal(Loaded::default()),
            selected: signal(Vec::new()),
            scenarios_on: signal(Vec::new()),
            keys: node_ref(),
            snackbars: snackbars(),
            payment: Payment::new(today),
            account: NewAccount::new(),
            series: Series::new(today),
            what_if: WhatIf::new(),
            manager: Manager::new(),
            emptying: Emptying::new(),
            currencies: Currencies::new(),
            brief: Briefing::new(),
            rules: Rules::new(),
            payments: Payments::new(core),
            editing: Editing::new(),
            asked_rule: signal(None),
            backup: Backup::new(),
            chooser: Chooser::new(),
            places: signal(Places::default()),
            import: Import::new(),
            graph: crate::graph::Tab::new(core),
            book: signal(book),
            calls: signal(Core::none(core)),
        }
    }

    /// The book that is open. It is the same for as long as the window is.
    pub fn book(self) -> Option<BookPath> {
        self.book.get_untracked()
    }

    /// Sets where the calls go: the window gives its core, a picture the
    /// book it draws, and a test its stand-in. The core is made with this
    /// state's [`Status`] (`self.core`).
    pub fn attach(self, core: Rc<Core>) {
        self.calls.update_untracked(|calls| *calls = core);
    }

    fn calls(self) -> Rc<Core> {
        self.calls.with_untracked(Rc::clone)
    }

    /// A load (`Core::request`): the core's refusal shows in the header.
    pub fn request(self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.calls().request(method, params, on_reply);
    }

    /// A call whose refusal is expected (`Core::quiet`): the header is not
    /// touched. The form for a new recurring payment asks a rule's dates so,
    /// and says what is refused itself (`series`); a picture writes to its
    /// book so, unseen by the window (`shot`).
    pub fn quiet(self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.calls().quiet(method, params, on_reply);
    }

    /// A write (`Core::write`): when the core answers it the revision is
    /// bumped, and what shows the book asks again.
    pub fn write(self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.calls().write(method, params, on_reply);
    }

    /// A write whose refusal coded `own`, when one is given, the panel that
    /// sent it says in words of its own (`Core::write_owning`): the header
    /// leaves that refusal to it, and shows any other as a write's.
    pub fn write_owning(
        self,
        own: Option<&'static str>,
        method: &str,
        params: Value,
        on_reply: impl FnOnce(Reply) + 'static,
    ) {
        self.calls().write_owning(own, method, params, on_reply);
    }

    /// The open accounts, as the forms offer them
    /// (`Loaded::open_accounts`), for a form to read.
    pub fn open_accounts(self) -> Memo<Vec<Balance>> {
        memo(move || self.loaded.with(Loaded::open_accounts))
    }

    /// Each currency's scale (`Loaded::scales`), for a form or a panel to
    /// read.
    pub fn scales(self) -> Memo<Scales> {
        memo(move || self.loaded.with(Loaded::scales))
    }

    /// Says that something was done, in a few words, at the foot of the
    /// window for md3e's short time, 4 seconds: "saved", say. Sophie's pick
    /// for short confirmations (7/12/2026); an error or a long note stays
    /// in its panel (`kit::messages`).
    pub fn confirm(self, text: impl Into<String>) {
        self.snackbars.show(Snackbar::new(text));
    }

    /// The same, for `lasts`: the rules panel's note stays 12 seconds
    /// (`kit::messages::RULES_NOTE`).
    pub fn confirm_for(self, text: impl Into<String>, lasts: Duration) {
        self.snackbars.show(Snackbar::new(text).lasting(lasts));
    }

    /// The destination whose tab is chosen. Tracked.
    pub fn lit(self) -> Destination {
        self.panel.get().destination()
    }

    /// Shows a panel.
    pub fn open(self, panel: Panel) {
        self.panel.set_if_changed(panel);
    }

    /// What a click on a destination's tab does: its own panel shows. A
    /// panel of another destination gives way to it, and so does a panel
    /// that lights this tab without being its own: EDIT ACCOUNTS,
    /// CURRENCIES and EMPTY THIS BOOK lead back to the overview, and the
    /// form for a new recurring payment to the rules or to the scenarios,
    /// whichever it was opened from. On the tab's own panel nothing
    /// changes.
    ///
    /// The QML's "recurring" button closed that form to the overview, as it
    /// closed the rules, and dropped the scenario the form was for
    /// (shell.qml:448-455). Here a click on the lit tab opens that tab's own
    /// panel, as tabs do, which is also where the form goes back to when it
    /// is done with ([`Panel::closes_to`]).
    pub fn show(self, to: Destination) {
        self.open(to.panel());
    }

    /// The panel that shows is done with: what it goes back to shows
    /// ([`Panel::closes_to`]). The form for a hypothetical payment goes
    /// back to the scenarios with its scenario chosen, so that what was
    /// made shows under it (Sophie's pick, 7/12/2026).
    pub fn close(self) {
        let from = self.panel.get_untracked();
        batch(|| {
            if from == Panel::Series(SeriesFrom::Scenario)
                && let Some(scenario) = self.series.scenario.get_untracked()
            {
                self.what_if.chosen.set(Some(scenario.scenario_id));
            }
            self.open(from.closes_to());
        });
    }

    /// "+ new" on the recurring tab: the form for a new recurring payment
    /// of the book's own (`newRequested`, shell.qml:968-973). The scenario
    /// a scenario's "Add a payment" named is dropped, as the QML's
    /// "recurring" button dropped it, so that a real commitment is never
    /// made hypothetical by what a what-if left behind (shell.qml:451-453).
    pub fn new_recurring(self) {
        batch(|| {
            self.series.scenario.set(None);
            self.open(Panel::Series(SeriesFrom::Rules));
        });
    }

    /// A scenario's "Add a payment": the same form, for a payment that
    /// counts only while `scenario` is on (`addPaymentRequested`,
    /// shell.qml:948-955), with "what if" lit. What is typed in the form
    /// stays, as in the QML.
    pub fn new_hypothetical(self, scenario: Hypothetical) {
        batch(|| {
            self.series.scenario.set(Some(scenario));
            self.open(Panel::Series(SeriesFrom::Scenario));
        });
    }

    /// The rule the occurrence editor asked the rules panel to open, while
    /// the book has not been written to since: after a write its id may be
    /// another rule's ([`RuleAsked`]). Taken: what was asked is gone after,
    /// whether it was given or had gone stale. The rules panel takes it as
    /// it shows (`rules`).
    pub fn take_rule_to_open(self) -> Option<RuleAsked> {
        let revision = self.core.revision.get_untracked();
        let asked = self.asked_rule.get_untracked();
        if asked.is_some() {
            self.asked_rule.set(None);
        }
        asked.filter(|asked| asked.revision == revision)
    }

    /// What a click on an account does: it alone is chosen, or with
    /// `extend`, a shift-click, it is added to what is chosen or taken out
    /// of it (`pickAccount`, shell.qml:297-306).
    pub fn pick(self, account_id: i64, extend: bool) {
        let next = self
            .selected
            .with_untracked(|chosen| picked(chosen, account_id, extend));
        self.selected.set_if_changed(next);
    }

    /// What Escape does on the overview: nothing is chosen, and the chart
    /// draws the totals (shell.qml:393-415).
    pub fn clear_selection(self) {
        self.selected.set_if_changed(Vec::new());
    }

    /// Switches a scenario on or off, and asks the book again: the
    /// projection is asked for with the scenarios that are on. Nothing is
    /// written (`toggleScenario`, shell.qml:111-121).
    pub fn toggle_scenario(self, scenario_id: i64) {
        let next = self
            .scenarios_on
            .with_untracked(|on| toggled(on, scenario_id));
        self.scenarios_on.set(next);
        self.refresh();
    }

    /// Asks the book for what the window shows, as the QML's `refresh`
    /// does (shell.qml:133-154): the same six requests with the same
    /// parameters, in its order. The balances are as of today and not the
    /// sum of everything ever dated, and the projection starts from the
    /// same day, so the two agree; it counts the scenarios that are on.
    /// An account the balances no longer have leaves the selection
    /// (shell.qml:140-143); an answer that does not read leaves it as it is.
    /// A scenario the list no longer has is switched off the same way, which
    /// the QML did not do: the book gives a deleted scenario's id to the
    /// next one made (`scenario.id`, migrations/0001_init.sql:60-61), and
    /// after "Empty the book" that one would be on without being switched
    /// on. Its projection, asked with the ids that went, counts none of
    /// them: the core leaves an id it does not have out.
    pub fn refresh(self) {
        let as_of = AsOf::of(self.today.get_untracked());
        let (today, horizon, from) = (iso(as_of.today), iso(as_of.horizon), iso(as_of.history_from));
        let (loaded, selected, on) = (self.loaded, self.selected, self.scenarios_on);
        let keep = move |slot: fn(&mut Loaded) -> &mut Option<Value>| {
            move |reply: Reply| {
                if let Ok(answer) = reply {
                    loaded.update(|loaded| *slot(loaded) = Some(answer));
                }
            }
        };
        self.request(
            "account.balances",
            json!({ "as_of": today }),
            move |reply: Reply| {
                if let Ok(answer) = reply {
                    batch(|| {
                        if let Ok(balances) = read_balances(&answer) {
                            let next = selected.with_untracked(|chosen| kept(chosen, &balances));
                            selected.set_if_changed(next);
                        }
                        loaded.update(|loaded| loaded.balances = Some(answer));
                    });
                }
            },
        );
        self.request(
            "account.history",
            json!({ "from": from, "to": today }),
            keep(|loaded| &mut loaded.history),
        );
        self.request("scenario.list", json!({}), move |reply: Reply| {
            if let Ok(answer) = reply {
                batch(|| {
                    if let Ok(scenarios) = read_scenarios(&answer) {
                        let next = on.with_untracked(|on| still_on(on, &scenarios));
                        on.set_if_changed(next);
                    }
                    loaded.update(|loaded| loaded.scenarios = Some(answer));
                });
            }
        });
        self.request("account.list", json!({}), keep(|loaded| &mut loaded.accounts));
        self.request("currency.list", json!({}), keep(|loaded| &mut loaded.currencies));
        let scenarios = self.scenarios_on.get_untracked();
        let asked_at = self.core.revision.get_untracked();
        self.request(
            "forecast.project",
            json!({ "as_of": today, "horizon": horizon, "scenarios": scenarios }),
            move |reply: Reply| {
                if let Ok(answer) = reply {
                    loaded.update(|loaded| {
                        loaded.projection = Some(answer);
                        loaded.projection_at = asked_at;
                    });
                }
            },
        );
    }

    /// While `panel` shows, `ask` asks the book for what it shows there: as
    /// it shows, and again whenever the book is written to while it does.
    /// Each time it shows from another panel, `opened` is done first. Call
    /// it once, as the panel is built.
    pub fn ask_while_shown(
        self,
        panel: Panel,
        opened: impl Fn() + 'static,
        ask: impl Fn() + 'static,
    ) {
        effect_with(move |before: Option<(bool, u64)>| {
            let now = (self.panel.get() == panel, self.core.revision.get());
            if now.0 && before.is_none_or(|(shown, _)| !shown) {
                untrack(&opened);
            }
            if now.0 && before != Some(now) {
                untrack(&ask);
            }
            now
        });
    }

    /// Asks the book now, and again whenever it was written to or the date
    /// has turned: when the QML asks (shell.qml:175-178, :197-202). Call
    /// it in the window's root, once the core is attached.
    pub fn follow_book(self) {
        let (today, revision) = (self.today, self.core.revision);
        effect(move || {
            // Read so that this runs again when either moves.
            today.get();
            revision.get();
            untrack(|| self.refresh());
        });
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::{Failed, State};
    use crate::today::tests::day;
    use std::cell::RefCell;

    /// Every call a stand-in core was asked, with its parameters.
    pub(crate) type Asked = Rc<RefCell<Vec<(String, Value)>>>;

    /// What a stand-in was asked `method` with, each time, in order.
    pub(crate) fn asked_for(asked: &Asked, method: &str) -> Vec<Value> {
        asked
            .borrow()
            .iter()
            .filter(|(asked, _)| asked == method)
            .map(|(_, params)| params.clone())
            .collect()
    }

    /// What the core answers to `forecast.project` for a book with nothing
    /// coming, asked with `params`.
    pub(crate) fn nothing_coming(params: &Value) -> Value {
        json!({ "occurrences": [], "balances": [], "as_of": params["as_of"],
                "horizon": params["horizon"] })
    }

    /// A state over a stand-in core that keeps what it is asked and answers
    /// every method with an empty list, but `forecast.project`, which it
    /// answers as the core does for a book with nothing coming, and
    /// `account.create`, which it refuses for the name "Opening balances".
    pub(crate) fn over_a_stand_in() -> (AppState, Asked) {
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        let asked = Asked::default();
        let kept = asked.clone();
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "forecast.project" => Ok(nothing_coming(&params)),
                "account.create" if params["name"] == "Opening balances" => Err(json!({
                    "code": "reserved_name",
                    "message": "Opening balances is the book's own name",
                })),
                "account.create" => Ok(json!({ "id": 9 })),
                _ => Ok(json!([])),
            }
        }));
        (state, asked)
    }

    fn methods(asked: &Asked) -> Vec<String> {
        asked.borrow().iter().map(|(method, _)| method.clone()).collect()
    }

    /// The six requests of a refresh, in the QML's order.
    pub(crate) const FIRST: [&str; 6] = [
        "account.balances",
        "account.history",
        "scenario.list",
        "account.list",
        "currency.list",
        "forecast.project",
    ];

    #[test]
    fn every_destination_opens_its_panel_and_is_lit_by_it() {
        for to in Destination::ALL {
            assert_eq!(to.panel().destination(), to, "{to:?}");
        }
        // The overview, then the QML's eight in its order, with its labels.
        assert_eq!(
            Destination::ALL.map(Destination::label),
            [
                "overview",
                "+ payment",
                "recurring",
                "import",
                "back up",
                "payments",
                "graph",
                "what if",
                "brief",
            ]
        );
    }

    #[test]
    fn every_panel_has_a_name_of_its_own_and_a_title() {
        for (i, panel) in Panel::ALL.into_iter().enumerate() {
            assert_eq!(Panel::named(panel.id()), Some(panel));
            assert!(!Panel::ALL[..i].iter().any(|other| other.id() == panel.id()));
            assert!(!panel.title().is_empty());
        }
        assert_eq!(Panel::named("nowhere"), None);
        assert_eq!(Panel::default(), Panel::Overview);
    }

    #[test]
    fn every_panel_is_in_the_list_once() {
        // The panels, named here once more, each in brackets: as the arms
        // of a match with no arm for the rest, and as a list. A panel
        // added to `Panel` does not compile here until it is named, and
        // once it is named it has to be in `Panel::ALL`. A panel left out
        // of that list would never be built (`frame::panels`), and
        // `--panel` could not name it.
        macro_rules! every {
            ($(($($panel:tt)+)),+ $(,)?) => {{
                let _: fn(Panel) = |panel| match panel {
                    $($($panel)+ => {})+
                };
                [$($($panel)+),+]
            }};
        }
        let every = every![
            (Panel::Overview),
            (Panel::Entry),
            (Panel::Rules),
            (Panel::Series(SeriesFrom::Rules)),
            (Panel::Series(SeriesFrom::Scenario)),
            (Panel::Import),
            (Panel::Export),
            (Panel::Payments),
            (Panel::Graph),
            (Panel::Scenarios),
            (Panel::Brief),
            (Panel::Accounts),
            (Panel::Currencies),
            (Panel::Danger),
        ];
        for panel in every {
            let listed = Panel::ALL.iter().filter(|other| **other == panel).count();
            assert_eq!(listed, 1, "{panel:?} is in Panel::ALL {listed} times");
        }
        assert_eq!(Panel::ALL.len(), every.len());
    }

    #[test]
    fn a_panel_closes_to_the_overview_but_the_new_rule_form_to_where_it_was_opened_from() {
        for panel in Panel::ALL {
            let back = match panel {
                Panel::Series(SeriesFrom::Rules) => Panel::Rules,
                Panel::Series(SeriesFrom::Scenario) => Panel::Scenarios,
                Panel::Danger => Panel::Accounts,
                _ => Panel::Overview,
            };
            assert_eq!(panel.closes_to(), back, "{panel:?}");
        }
        let (state, _) = over_a_stand_in();
        // The manager, "empty this book…", Cancel: back at the manager,
        // then Done, at the overview.
        state.open(Panel::Accounts);
        state.open(Panel::Danger);
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Accounts);
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Overview);
        // Rules, "+ new", cancel: back at the rules, then at the overview.
        state.open(Panel::Rules);
        state.open(Panel::Series(SeriesFrom::Rules));
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Rules);
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Overview);
        // What if, "Add a payment" for the second scenario, saved: back at
        // the scenarios, the second chosen, whatever was chosen meanwhile.
        state.open(Panel::Scenarios);
        state.what_if.chosen.set(Some(2));
        state.new_hypothetical(Hypothetical {
            scenario_id: 2,
            name: "A cheaper flat".into(),
        });
        state.what_if.chosen.set(None);
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
        assert_eq!(state.what_if.chosen.get_untracked(), Some(2));
        // Opened with no scenario named, it chooses none.
        state.what_if.chosen.set(Some(5));
        state.new_recurring();
        state.open(Panel::Series(SeriesFrom::Scenario));
        state.close();
        assert_eq!(state.panel.get_untracked(), Panel::Scenarios);
        assert_eq!(state.what_if.chosen.get_untracked(), Some(5));
        // From the rules' form, the scenario is not touched.
        state.new_recurring();
        state.close();
        assert_eq!(state.what_if.chosen.get_untracked(), Some(5));
    }

    #[test]
    fn the_form_for_a_new_rule_lights_the_tab_it_was_opened_from() {
        assert_eq!(
            Panel::Series(SeriesFrom::Rules).destination(),
            Destination::Rules
        );
        assert_eq!(
            Panel::Series(SeriesFrom::Scenario).destination(),
            Destination::Scenarios
        );
        assert_eq!(Panel::Accounts.destination(), Destination::Overview);
        assert_eq!(Panel::Currencies.destination(), Destination::Overview);
        assert_eq!(Panel::Danger.destination(), Destination::Overview);
    }

    #[test]
    fn a_tab_shows_its_destinations_own_panel_from_any_panel() {
        let (state, _) = over_a_stand_in();
        // From every panel: the overview, a destination's own, and those
        // that are reached from one.
        for from in Panel::ALL {
            for to in Destination::ALL {
                state.open(from);
                state.show(to);
                assert_eq!(
                    state.panel.get_untracked(),
                    to.panel(),
                    "{to:?} from {from:?}"
                );
            }
        }
    }

    #[test]
    fn the_lit_tab_leads_back_from_the_panels_that_light_it_and_on_its_own_does_nothing() {
        // The panels that light a tab whose own panel they are not: these
        // five, and no other.
        let lighting: Vec<Panel> = Panel::ALL
            .into_iter()
            .filter(|panel| panel.destination().panel() != *panel)
            .collect();
        assert_eq!(
            lighting,
            [
                Panel::Series(SeriesFrom::Rules),
                Panel::Series(SeriesFrom::Scenario),
                Panel::Accounts,
                Panel::Currencies,
                Panel::Danger,
            ]
        );
        let (state, _) = over_a_stand_in();
        // How many times the panel that shows has been set.
        let changes = Rc::new(std::cell::Cell::new(0));
        let counted = changes.clone();
        let panel = state.panel;
        effect(move || {
            panel.get();
            counted.set(counted.get() + 1);
        });
        for (from, lit, back) in [
            // Reached from the overview, and back to it (shell.qml:927, :935).
            (Panel::Accounts, Destination::Overview, Panel::Overview),
            (Panel::Currencies, Destination::Overview, Panel::Overview),
            (Panel::Danger, Destination::Overview, Panel::Overview),
            // The form for a new recurring payment lights the tab it was
            // opened from, which leads to the rules or to the scenarios.
            (
                Panel::Series(SeriesFrom::Rules),
                Destination::Rules,
                Panel::Rules,
            ),
            (
                Panel::Series(SeriesFrom::Scenario),
                Destination::Scenarios,
                Panel::Scenarios,
            ),
        ] {
            state.open(from);
            assert_eq!(state.lit(), lit, "{from:?}");
            state.show(lit);
            assert_eq!(state.panel.get_untracked(), back, "{from:?}");
            assert_eq!(state.lit(), lit, "{from:?}: the same tab is chosen");
        }
        // That is where each goes back to when it is done with, but
        // emptying the book, which goes back to the manager it is reached
        // from.
        for panel in lighting {
            let back = match panel {
                Panel::Danger => Panel::Accounts,
                _ => panel.destination().panel(),
            };
            assert_eq!(panel.closes_to(), back, "{panel:?}");
        }
        // On a destination's own panel its tab changes nothing: the panel
        // is not set again.
        for to in Destination::ALL {
            state.open(to.panel());
            let before = changes.get();
            state.show(to);
            assert_eq!(state.panel.get_untracked(), to.panel(), "{to:?}");
            assert_eq!(changes.get(), before, "{to:?}");
        }
    }

    #[test]
    fn a_refresh_is_the_qmls_six_requests_as_of_today() {
        let (state, asked) = over_a_stand_in();
        state.refresh();
        assert_eq!(methods(&asked), FIRST);
        let asked = asked.borrow();
        assert_eq!(asked[0].1, json!({ "as_of": "2026-12-05" }));
        assert_eq!(asked[1].1, json!({ "from": "2025-12-05", "to": "2026-12-05" }));
        assert_eq!(asked[2].1, json!({}));
        assert_eq!(asked[3].1, json!({}));
        assert_eq!(asked[4].1, json!({}));
        assert_eq!(
            asked[5].1,
            json!({ "as_of": "2026-12-05", "horizon": "2027-12-05", "scenarios": [] })
        );
        // Each answer is kept.
        let loaded = state.loaded.get_untracked();
        assert_eq!(loaded.balances, Some(json!([])));
        assert_eq!(
            loaded.projection,
            Some(json!({ "occurrences": [], "balances": [], "as_of": "2026-12-05",
                         "horizon": "2027-12-05" }))
        );
    }

    #[test]
    fn the_book_is_asked_as_the_window_opens_after_a_write_and_when_the_date_turns() {
        let (state, asked) = over_a_stand_in();
        state.follow_book();
        assert_eq!(methods(&asked), FIRST, "as it opens");

        // A write that is answered: asked again, after the write.
        state.write("account.create", json!({ "name": "Savings" }), |reply| {
            assert!(reply.is_ok());
        });
        assert_eq!(asked.borrow().len(), 13);
        assert_eq!(asked.borrow()[6].0, "account.create");
        assert_eq!(methods(&asked)[7..], FIRST);

        // One that is refused changes nothing, so nothing is asked.
        state.write("account.create", json!({ "name": "Opening balances" }), |reply| {
            assert!(matches!(reply, Err(Failed::Refused { .. })));
        });
        assert_eq!(asked.borrow().len(), 14);
        assert_eq!(
            state.core.error.get_untracked(),
            "Opening balances is the book's own name"
        );
        // Nor does a load or a quiet call ask again.
        state.request("account.list", json!({}), |_| {});
        state.quiet("account.list", json!({}), |_| {});
        assert_eq!(asked.borrow().len(), 16);

        // The date turns: asked again, as of the new day.
        state.today.set(day(2026, 12, 6));
        assert_eq!(asked.borrow().len(), 22);
        assert_eq!(
            asked.borrow()[16],
            ("account.balances".to_owned(), json!({ "as_of": "2026-12-06" }))
        );
        assert_eq!(
            asked.borrow()[21].1,
            json!({ "as_of": "2026-12-06", "horizon": "2027-12-06", "scenarios": [] })
        );
    }

    #[test]
    fn a_request_that_fails_keeps_what_was_there() {
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        let fails = Rc::new(std::cell::Cell::new(false));
        let failing = fails.clone();
        state.attach(Core::local(state.core, move |method, _| {
            if failing.get() && method == "account.balances" {
                Err(json!({ "code": "sql", "message": "disk I/O error" }))
            } else if method == "account.balances" {
                Ok(json!([{ "account_id": 1 }]))
            } else {
                Ok(json!([]))
            }
        }));
        state.refresh();
        assert_eq!(state.loaded.get_untracked().balances, Some(json!([{ "account_id": 1 }])));
        fails.set(true);
        state.refresh();
        assert_eq!(
            state.loaded.get_untracked().balances,
            Some(json!([{ "account_id": 1 }])),
            "the balances that were read are still shown"
        );
        // The later requests of the same refresh were answered, so the
        // header's line is clear again: the QML's rule (Ledger.qml:44).
        assert_eq!(state.core.error.get_untracked(), "");
    }

    #[test]
    fn with_no_core_attached_every_call_fails_at_once() {
        let state = AppState::new(None, day(2026, 12, 5));
        assert_eq!(state.book(), None);
        let heard = Rc::new(RefCell::new(Vec::new()));
        let kept = heard.clone();
        state.request("account.list", json!({}), move |reply| kept.borrow_mut().push(reply));
        assert_eq!(*heard.borrow(), [Err(Failed::NotRunning)]);
        assert_eq!(state.core.state.get_untracked(), State::None);
        assert_eq!(state.loaded.get_untracked(), Loaded::default());
    }

    /// Waits until the core has read every call sent before: it reads in
    /// order, so once it has answered a question asked now, it has.
    pub(crate) fn heard_all(state: AppState) {
        let last = Rc::new(std::cell::Cell::new(false));
        let told = last.clone();
        state.request("account.list", json!({}), move |_| told.set(true));
        minka_ipc::fake::until("the core has read every call", || {
            anti_webui::core::channel::pump();
            last.get()
        });
    }

    /// Whether each of the six requests has been answered.
    pub(crate) fn answered(loaded: &Loaded) -> bool {
        [
            &loaded.balances,
            &loaded.history,
            &loaded.scenarios,
            &loaded.accounts,
            &loaded.currencies,
            &loaded.projection,
        ]
        .iter()
        .all(|answer| answer.is_some())
    }

    /// A state over a stand-in core whose open accounts are those `open`
    /// holds when it is asked, each a pound account named by its id.
    fn over_accounts(open: Rc<RefCell<Vec<i64>>>) -> (AppState, Asked) {
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        let asked = Asked::default();
        let kept = asked.clone();
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "account.balances" => Ok(Value::Array(
                    open.borrow()
                        .iter()
                        .map(|id| {
                            json!({ "account_id": id, "name": format!("account {id}"),
                                    "kind": "asset", "currency": "GBP", "balance_minor": 0 })
                        })
                        .collect(),
                )),
                "forecast.project" => Ok(nothing_coming(&params)),
                _ => Ok(json!([])),
            }
        }));
        (state, asked)
    }

    #[test]
    fn a_click_chooses_one_account_a_shift_click_more_and_escape_none() {
        // shell.qml:297-306, :413.
        let (state, asked) = over_a_stand_in();
        state.pick(4, false);
        assert_eq!(state.selected.get_untracked(), [4]);
        state.pick(1, true);
        state.pick(9, true);
        assert_eq!(state.selected.get_untracked(), [4, 1, 9]);
        state.pick(1, true);
        assert_eq!(state.selected.get_untracked(), [4, 9]);
        state.pick(7, false);
        assert_eq!(state.selected.get_untracked(), [7]);
        state.clear_selection();
        assert_eq!(state.selected.get_untracked(), [0_i64; 0]);
        // Choosing asks the book nothing: what the chart draws is worked
        // out from what was answered.
        assert!(asked.borrow().is_empty());
    }

    #[test]
    fn an_account_that_went_away_takes_its_selection_with_it_when_the_book_is_asked_again() {
        // shell.qml:140-143.
        let open = Rc::new(RefCell::new(vec![1, 2, 3]));
        let (state, _) = over_accounts(open.clone());
        state.refresh();
        state.pick(3, false);
        state.pick(1, true);
        state.pick(2, true);
        open.borrow_mut().retain(|id| *id != 1);
        state.refresh();
        assert_eq!(state.selected.get_untracked(), [3, 2]);
        // An answer that does not read leaves it as it is.
        let unreadable = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        unreadable.attach(Core::local(unreadable.core, |method, _| match method {
            "account.balances" => Ok(json!([{ "account_id": 1 }])),
            _ => Ok(json!([])),
        }));
        unreadable.pick(5, false);
        unreadable.refresh();
        assert_eq!(unreadable.selected.get_untracked(), [5]);
    }

    #[test]
    fn a_scenario_switched_on_is_counted_in_the_projection_and_nothing_is_written() {
        // shell.qml:111-121, :151-153. The stand-in's book has scenarios 5
        // and 2.
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        let asked = Asked::default();
        let kept = asked.clone();
        state.attach(Core::local(state.core, move |method, params| {
            kept.borrow_mut().push((method.to_owned(), params.clone()));
            match method {
                "forecast.project" => Ok(nothing_coming(&params)),
                "scenario.list" => Ok(json!([5, 2].map(|id| json!({
                    "id": id, "name": format!("What if {id}"), "note": null,
                    "series_count": 0, "supersedes_count": 0,
                })))),
                _ => Ok(json!([])),
            }
        }));
        let revision = state.core.revision.get_untracked();
        state.toggle_scenario(5);
        state.toggle_scenario(2);
        assert_eq!(state.scenarios_on.get_untracked(), [5, 2]);
        // Each switch asks the book again, as the QML's refresh does.
        assert_eq!(methods(&asked)[..6], FIRST);
        assert_eq!(methods(&asked)[6..], FIRST);
        assert_eq!(
            asked.borrow()[11].1,
            json!({ "as_of": "2026-12-05", "horizon": "2027-12-05", "scenarios": [5, 2] })
        );
        state.toggle_scenario(5);
        assert_eq!(
            asked.borrow()[17].1,
            json!({ "as_of": "2026-12-05", "horizon": "2027-12-05", "scenarios": [2] })
        );
        assert_eq!(state.core.revision.get_untracked(), revision, "nothing written");
        // And the date turning keeps them on.
        state.follow_book();
        state.today.set(day(2026, 12, 6));
        let last = asked.borrow().last().unwrap().1.clone();
        assert_eq!(last["scenarios"], json!([2]));
    }

    #[test]
    fn a_scenario_the_book_no_longer_lists_is_switched_off_and_an_unreadable_list_changes_nothing() {
        let lists = Rc::new(RefCell::new(json!([{
            "id": 2, "name": "What if", "note": null, "series_count": 0, "supersedes_count": 0,
        }])));
        let listed = lists.clone();
        let state = AppState::new(Some(crate::core::tests::book()), day(2026, 12, 5));
        state.attach(Core::local(state.core, move |method, params| match method {
            "forecast.project" => Ok(nothing_coming(&params)),
            "scenario.list" => Ok(listed.borrow().clone()),
            _ => Ok(json!([])),
        }));
        state.toggle_scenario(5);
        assert_eq!(state.scenarios_on.get_untracked(), [0_i64; 0], "5 is not the book's");
        state.toggle_scenario(2);
        assert_eq!(state.scenarios_on.get_untracked(), [2]);
        *lists.borrow_mut() = json!([{ "id": 2 }]);
        state.refresh();
        assert_eq!(state.scenarios_on.get_untracked(), [2], "a list that does not read");
        *lists.borrow_mut() = json!([]);
        state.refresh();
        assert_eq!(state.scenarios_on.get_untracked(), [0_i64; 0]);
    }
}
