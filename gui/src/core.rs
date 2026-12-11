//! The ledger core, spoken to over its stdio: NDJSON in both directions
//! (MinkaLink's protocol). The QML window's `services/Ledger.qml` did the
//! same through MinkaLink's CoreProcess and NdjsonRpc.
//!
//! The core is a process of its own, so a window that dies cannot cut a
//! write in half and the window never waits on SQLite. The child and the
//! requests it has yet to answer are MinkaIPC's `child::Client`, which
//! MinkaSyu's window uses too: a plain `std::process::Child` that is never
//! signalled. Its thread hands each reply, each line of the core's stderr
//! and its exit to the UI thread through the toolkit's channel as it reads
//! them, so nothing here polls. When the window closes, the core reads the
//! end of its stdin, finishes the request in hand and exits by itself.
//!
//! What is MinkaLedger's own is here: which command the core is, the three
//! kinds of call, the words its user reads when it cannot answer, and what
//! the header shows of it ([`Status`]).
//!
//! The command is `$MINKA_LEDGER_BIN` when that is set and not empty
//! (Ledger.qml:21), else this binary run as `minka-ledger`: MinkaDE's one
//! binary holds both, and /proc/self/exe is the build this window runs even
//! after an upgrade replaced the file. It is always given `--db` and the
//! book's absolute path, whatever the environment holds, and
//! `$MINKA_LEDGER_DB` set to the same path: the core is never left to pick
//! a book. The QML left the flag out when the variable was unset
//! (Ledger.qml:75), and the core then opened the default book.
//!
//! The three kinds of call, as Ledger.qml has two of them:
//! - [`Core::request`] is a load. The core's refusal goes to the header's
//!   error line, and an answer clears that line: "a good response means
//!   whatever went wrong is over" (Ledger.qml:40-47).
//! - [`Core::quiet`] is for a refusal that is expected, such as a name that
//!   is taken. The header is not touched, by the refusal or by an answer.
//!   The QML had no such call, so an expected refusal showed in its header.
//! - [`Core::write`] is a request that bumps [`Status::revision`] when it is
//!   answered, before its caller hears, so what shows the book asks again
//!   (Ledger.qml:57-65). From when it is sent until it is settled, whatever
//!   it comes to, it is counted in [`Status::writing`]: the core answers in
//!   the order it was asked, so a write sent meanwhile is done after it.
//!   [`Core::write_owning`] sends one whose refusal of one code its caller
//!   says in words of its own: that refusal leaves the header as it was,
//!   and any other is the header's as a write's is. The payments' editor
//!   and the account manager send a new day so, which the core refuses
//!   when it would turn a link round (`kit::redate`).
//!
//! When the core exits, nothing starts it again: for a core like this one
//! an exit is an error to surface (CoreProcess.qml:29-31). Every call that
//! waits is answered with [`Failed::Stopped`], where the QML dropped its
//! callbacks uncalled (NdjsonRpc.qml:84-87) and each panel watched
//! `Ledger.running` to say so. The header then says the core has exited, in
//! the QML's words, and after them shows the last line it wrote to its
//! stderr as its last note, so `cannot open <path>: ...` is seen. That line
//! is not called the reason: a core that was killed leaves whatever it
//! noted last. The QML showed a `cannot open` line (Ledger.qml:80-83) until
//! the exit wrote "ledger core exited" over it (Ledger.qml:94). A call made
//! after the exit is answered at once with [`Failed::NotRunning`]. The QML
//! kept such a call for a start that never came (Ledger.qml:36-39), which
//! left its panels on "Reading…".
//!
//! Nothing is sent twice. A request is written once, to the core that runs,
//! and is never kept to be sent later: one sent again could be one the core
//! had already acted on (CoreProcess.qml:14-17).
//!
//! What the QML did at start is done here as far as it applies. It cleared
//! the error line when the core had started (Ledger.qml:84-87), which
//! [`Status::started`] does. It kept the requests made before its Process
//! was running and sent them then (Ledger.qml:30-33, :50-55): here the core
//! is started before [`Core::start`] returns, so the first request is
//! written to its pipe and there is nothing to keep. It asked the core
//! nothing by itself, and had no health check: `health.ping` is never sent.
//! The window's first requests are the window's (`state.rs`, `refresh`).
//!
//! The core's stderr is piped, to show its last line. Every line of it is
//! written on to this window's own stderr as it comes, so the core's notes
//! land in the window's log as they did when the stderr was shared.

use crate::model::dates::shown_in;
use crate::rail::{BookPath, LEDGER_DB};
use anti_webui::prelude::*;
use minka_ipc::child::{self, Answer, News};
use serde_json::Value;
use std::cell::{OnceCell, RefCell};
use std::ffi::OsString;
use std::fmt;
use std::process::Command;
use std::rc::Rc;

/// The variable that names another core to run (Ledger.qml:21).
pub const LEDGER_BIN: &str = "MINKA_LEDGER_BIN";

/// Why a call got no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// The core refused it: the `code` and `message` of its error.
    Refused { code: String, message: String },
    /// Nothing was sent: no core is running.
    NotRunning,
    /// It was sent, and the core exited before it answered. Whether the
    /// core acted on it is not known.
    Stopped,
}

impl Failed {
    /// The core's error as the QML read it: its message, or its code when
    /// it has no message (Ledger.qml:42). An error that has neither is
    /// shown as the JSON it is.
    fn refused(error: &Value) -> Failed {
        let text = |key: &str| match error.get(key) {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(number)) => number.to_string(),
            _ => String::new(),
        };
        let (code, message) = (text("code"), text("message"));
        let message = match (message.is_empty(), code.is_empty()) {
            (false, _) => message,
            (true, false) => code.clone(),
            (true, true) => error.to_string(),
        };
        Failed::Refused { code, message }
    }
}

/// The words a user reads. A panel that has its own for a write the core
/// did not confirm adds them after these, as the QML's panels did. A
/// refusal is the core's words with each date in them that the core wrote
/// as 2026-12-01 written as the window shows a date, 1/12/2026
/// (`model::dates::shown_in`): in the header's error line and on a panel's
/// status line, which both say it from here.
impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failed::Refused { message, .. } => f.write_str(&shown_in(message)),
            // The first words of modules/ExportPanel.qml:209, :283 and
            // :407, which start a sentence there.
            Failed::NotRunning => f.write_str("the ledger core is not running"),
            // The first words of the note every QML panel writes
            // (modules/RulesPanel.qml:89, GraphPanel.qml:127 and others).
            Failed::Stopped => f.write_str("the ledger core stopped before confirming"),
        }
    }
}

/// What a call comes to.
pub type Reply = Result<Value, Failed>;

/// Whether a core runs, for the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// There is none and none is started: no book was named.
    None,
    /// It runs (`Ledger.running`, Ledger.qml:24).
    Up,
    /// It has exited, or could not be started. Nothing starts it again.
    Down,
}

/// What the header says once the core has exited (Ledger.qml:94).
pub const EXITED: &str = "ledger core exited";

/// The header's line once the core has exited: [`EXITED`], and after it
/// the last line the core wrote to its stderr, if it wrote one, as what it
/// is. It is the core's last note, which may say why it ended (`cannot
/// open ...`) and may as well be the line it started with.
fn exited(last: Option<&str>) -> String {
    match last {
        Some(last) => format!("{EXITED}; its last note: {last}"),
        None => EXITED.to_owned(),
    }
}

/// What the window shows of the core: signals, so it is `Copy` and every
/// view reads the same ones.
#[derive(Clone, Copy)]
pub struct Status {
    /// Whether the core runs: the header's "core up" or "core down".
    pub state: Signal<State>,
    /// The header's error line (`Ledger.lastError`, Ledger.qml:25): empty
    /// while nothing is wrong.
    pub error: Signal<String>,
    /// Bumped by every write the core answered, so what shows the book asks
    /// again without polling (`Ledger.revision`, Ledger.qml:27-28).
    pub revision: Signal<u64>,
    /// How many writes are in flight: counted as each is sent, and no
    /// longer once it is settled, before its caller hears, whether it was
    /// done, refused, answered by the core's exit or not sent at all.
    pub writing: Signal<u64>,
    /// The last line the core wrote to its stderr.
    said: Signal<Option<String>>,
}

impl Status {
    /// With no core. Call it in the window's root: the signals then belong
    /// to the window.
    pub fn new() -> Status {
        Status {
            state: signal(State::None),
            error: signal(String::new()),
            revision: signal(0),
            writing: signal(0),
            said: signal(None),
        }
    }

    /// Whether a write is in flight besides the caller's own, `own` being
    /// whether one of the caller's is: a panel that sends one write at a
    /// time. One sent now would be done after it, on a book the panel's
    /// rows may no longer show (Sophie's answer, 10/12/2026). Tracked.
    pub fn writing_besides(self, own: bool) -> bool {
        self.writing.get() > u64::from(own)
    }

    /// The core has started: it runs, and whatever the header said is over
    /// (Ledger.qml:84-87).
    pub fn started(self) {
        self.state.set_if_changed(State::Up);
        self.error.set_if_changed(String::new());
    }

    /// The core could not be started. The QML showed "core down" and no
    /// reason, for Quickshell gave it none.
    fn not_started(self, why: &std::io::Error) {
        self.state.set_if_changed(State::Down);
        self.error
            .set(format!("the ledger core could not be started: {why}"));
    }

    /// What the core's news does to what the window shows of it.
    ///
    /// A line of its stderr is kept as the last it wrote, and one that says
    /// `cannot open` goes to the header at once (Ledger.qml:80-83). Its
    /// exit turns the state to down and the header to [`EXITED`], with the
    /// last line of its stderr after it, as its last note, if there was
    /// one ([`exited`]). The core sends no broadcast, and the QML listened
    /// for none.
    pub fn told(self, news: News) {
        match news {
            News::Stderr(line) => {
                if line.contains("cannot open") {
                    self.error.set(line.clone());
                }
                self.said.update_untracked(|said| *said = Some(line));
            }
            News::Exited => {
                self.state.set_if_changed(State::Down);
                self.error
                    .set(self.said.with_untracked(|last| exited(last.as_deref())));
            }
            News::Broadcast { .. } => {}
        }
    }
}

/// Which kind of call an answer is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Request,
    Quiet,
    Write,
}

/// What an answer is to its caller, and what it does to the header, the
/// revision and the writes in flight before the caller hears, in the QML's
/// order (Ledger.qml:40-47, :59-64).
///
/// Only the core's own word reaches the header: its refusal sets the error
/// line and its result clears it. A refusal coded `own`, which the caller
/// says itself, leaves it as it was. A call that was not sent, or that the
/// core's exit answered, leaves the header as the exit left it, which says
/// why the core is gone.
fn settled(status: Status, kind: Kind, own: Option<&str>, answer: Answer) -> Reply {
    let reply = match answer {
        Answer::Reply(Ok(result)) => Ok(result),
        Answer::Reply(Err(error)) => Err(Failed::refused(&error)),
        Answer::NotSent => Err(Failed::NotRunning),
        Answer::Exited => Err(Failed::Stopped),
    };
    if kind == Kind::Quiet {
        return reply;
    }
    batch(|| {
        if kind == Kind::Write {
            status
                .writing
                .update(|writing| *writing = writing.saturating_sub(1));
        }
        match &reply {
            Ok(_) => {
                status.error.set_if_changed(String::new());
                if kind == Kind::Write {
                    status.revision.update(|revision| *revision += 1);
                }
            }
            Err(Failed::Refused { code, .. }) if own == Some(code.as_str()) => {}
            Err(refused @ Failed::Refused { .. }) => status.error.set(refused.to_string()),
            Err(Failed::NotRunning | Failed::Stopped) => {}
        }
    });
    reply
}

/// What answers a method in this process ([`Core::local`]): the result, or
/// the value of the error.
type Answers = Box<dyn FnMut(&str, Value) -> Result<Value, Value>>;

/// Where a call goes.
enum Backend {
    /// To the core, a child process: the window's.
    Child(child::Client),
    /// To something in this process that answers at once: a picture's book,
    /// or a test's stand-in.
    Local(RefCell<Answers>),
    /// Nowhere: there is no core.
    Nothing,
}

/// The core as the window talks to it. It is made in the window's root and
/// lasts as long as the window.
pub struct Core {
    status: Status,
    backend: Backend,
}

/// The program the core is, before its arguments: `bin`, which is
/// `$MINKA_LEDGER_BIN`, when it is set and not empty, else this binary
/// under the name `minka-ledger`.
pub fn program(bin: Option<OsString>) -> Command {
    child::program(bin, "minka-ledger")
}

/// `program` told which book to open, both ways the core can be told:
/// `--db` and the absolute path, and `$MINKA_LEDGER_DB` set to it. The core
/// reads the flag first, so the variable only matters to a core that would
/// not know the flag, which then opens this book too and not the default.
fn for_book(mut program: Command, book: &BookPath) -> Command {
    program
        .arg("--db")
        .arg(book.as_str())
        .env(LEDGER_DB, book.as_str());
    program
}

impl Core {
    /// Starts the core on `book` and tells `status` how that went. `bin` is
    /// `$MINKA_LEDGER_BIN`. Call it in the window's root, once: the way to
    /// the UI thread then lasts as long as the window.
    pub fn start(status: Status, book: &BookPath, bin: Option<OsString>) -> Rc<Core> {
        Core::start_from(status, book, program(bin))
    }

    /// [`Core::start`] with the program handed in, which a test hands a
    /// stand-in for. The book is added here, so a stand-in is started with
    /// what the core is started with.
    pub(crate) fn start_from(status: Status, book: &BookPath, program: Command) -> Rc<Core> {
        #[cfg(test)]
        tests::STARTED.with(|started| started.set(started.get() + 1));
        // The client is made with the way to the UI thread, and the core
        // with the client. So the way is made first and given the core
        // last: nothing comes down it in between, since what was sent is
        // only handled once this thread is back in its loop.
        let handler: Rc<OnceCell<Rc<Core>>> = Rc::default();
        let core = handler.clone();
        let inbox = ui_channel(move |event: child::Event| {
            if let Some(core) = core.get() {
                core.handle(event);
            }
        });
        let client = child::Client::new("minka-ledger-core", child::Stderr::Lines, move |event| {
            inbox.send(event)
        });
        match client.start(for_book(program, book)) {
            Ok(()) => status.started(),
            Err(why) => {
                minka_note::note!("minkaledger: the ledger core could not be started: {why}");
                status.not_started(&why);
            }
        }
        let core = Rc::new(Core {
            status,
            backend: Backend::Child(client),
        });
        // Set once, here: the cell was made empty above.
        let _ = handler.set(core.clone());
        core
    }

    /// A core that is `answers`, in this process: each call is answered
    /// before it returns. For a picture, which draws once and so fetches
    /// what it shows first, and for a test. A book read here answers
    /// through [`answered_by`].
    pub fn local(
        status: Status,
        answers: impl FnMut(&str, Value) -> Result<Value, Value> + 'static,
    ) -> Rc<Core> {
        status.started();
        Rc::new(Core {
            status,
            backend: Backend::Local(RefCell::new(Box::new(answers))),
        })
    }

    /// No core: every call is answered at once with [`Failed::NotRunning`].
    /// `status` is left as it is.
    pub fn none(status: Status) -> Rc<Core> {
        Rc::new(Core {
            status,
            backend: Backend::Nothing,
        })
    }

    /// Takes what the core's thread sent, on the UI thread.
    fn handle(&self, event: child::Event) {
        let Backend::Child(client) = &self.backend else {
            return;
        };
        // An exit answers every call that waits before it is news.
        let Some(news) = client.handle(event) else {
            return;
        };
        match &news {
            // On to this window's own stderr, where it went before.
            News::Stderr(line) => minka_note::note!("{line}"),
            News::Exited => {
                minka_note::note!("minkaledger: the ledger core has exited; it is not started again")
            }
            News::Broadcast { .. } => {}
        }
        self.status.told(news);
    }

    /// A load: see the top of this file. `on_reply` is called once, on the
    /// UI thread: with the core's answer when it comes, with
    /// [`Failed::Stopped`] if the core exits first, or here and now with
    /// [`Failed::NotRunning`] when no core runs.
    pub fn request(&self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.call(Kind::Request, None, method, params, on_reply);
    }

    /// A call whose refusal is expected: the header is not touched.
    pub fn quiet(&self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.call(Kind::Quiet, None, method, params, on_reply);
    }

    /// A write: a request that bumps the revision when the core answers it.
    pub fn write(&self, method: &str, params: Value, on_reply: impl FnOnce(Reply) + 'static) {
        self.call(Kind::Write, None, method, params, on_reply);
    }

    /// A write whose refusal coded `own`, when one is given, its caller
    /// says in words of its own: that refusal leaves the header as it was.
    /// Anything else is as [`Core::write`]'s.
    pub fn write_owning(
        &self,
        own: Option<&'static str>,
        method: &str,
        params: Value,
        on_reply: impl FnOnce(Reply) + 'static,
    ) {
        self.call(Kind::Write, own, method, params, on_reply);
    }

    fn call(
        &self,
        kind: Kind,
        own: Option<&'static str>,
        method: &str,
        params: Value,
        on_reply: impl FnOnce(Reply) + 'static,
    ) {
        let status = self.status;
        if kind == Kind::Write {
            status.writing.update(|writing| *writing += 1);
        }
        let settle = move |answer| on_reply(settled(status, kind, own, answer));
        match &self.backend {
            Backend::Child(client) => client.request(method, params, settle),
            Backend::Local(answers) => {
                // Answered, and let go of, before the caller hears: it
                // may call again.
                let answer = {
                    let mut answers = answers.borrow_mut();
                    (*answers)(method, params)
                };
                settle(Answer::Reply(answer));
            }
            Backend::Nothing => settle(Answer::NotSent),
        }
    }
}

/// What `book` answers to `method`, read in this process, as a core that is
/// local hands it on ([`Core::local`]): its result, or its refusal as the
/// core's stdio writes one, its code and its message. A picture's book is
/// its core so (`shot`), and a test's throwaway book.
pub fn answered_by(
    book: &mut minka_ledger::Book,
    method: &str,
    params: Value,
) -> Result<Value, Value> {
    book.call(method, params)
        .map_err(|e| serde_json::json!({ "code": e.code, "message": e.message }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use anti_webui::core::channel::pump;
    use minka_ipc::fake::{self, until};
    use serde_json::json;
    use std::cell::Cell;
    use std::path::Path;

    thread_local! {
        /// How many cores this thread has started as a process, or tried
        /// to: a window with a book starts one, and a window with none, a
        /// picture and a local core none.
        pub(crate) static STARTED: Cell<usize> = const { Cell::new(0) };
    }

    /// What the real core says when it cannot open its book, before it
    /// ends with status 1 (`minka_ledger::main`): the line a picture of a
    /// core that has stopped shows too.
    pub(crate) use crate::shot::CANNOT_OPEN;

    /// A core for the tests, a /bin/sh script after MinkaIPC's helpers
    /// (`fake::SCRIPT_HELPERS`), with which it reads a request's id and
    /// method. It writes down what it was started with, in the directory it
    /// is in, one argument to a line, and adds a line to `starts` each time
    /// it is started and one to `methods` for each request it reads. It
    /// answers `account.list` and `account.create` with a result,
    /// `forecast.project` with a projection of nothing, any other method
    /// with an empty list, `account.rename` and `link.create` with a
    /// refusal, `odd` with a refusal that has no message. It says nothing to
    /// `wait`, and at `die` it ends as the real core does when it cannot
    /// open its book, with [`CANNOT_OPEN`] for its last line.
    const FAKE_CORE: &str = r#"
here=${0%/*}
printf '%s\n' "$@" > "$here/args"
printf '%s\n' "$MINKA_LEDGER_DB" > "$here/env"
echo started >> "$here/starts"
echo 'minka-ledger: book at a stand-in (schema v0)' >&2
while IFS= read -r line; do
    id=$(id_of "$line")
    method=$(method_of "$line")
    printf '%s\n' "$method" >> "$here/methods"
    case $method in
        account.list) printf '{"id":%s,"result":[{"id":1,"name":"Current"}]}\n' "$id" ;;
        forecast.project) printf '{"id":%s,"result":{"occurrences":[],"balances":[],"as_of":"2026-12-05","horizon":"2027-12-05"}}\n' "$id" ;;
        account.create) printf '{"id":%s,"result":{"id":2,"opening_minor":null}}\n' "$id" ;;
        account.rename) printf '{"id":%s,"error":{"code":"reserved_name","message":"Opening balances is the book'"'"'s own name"}}\n' "$id" ;;
        link.create) printf '{"id":%s,"error":{"code":"already_linked","message":"those two payments are linked already"}}\n' "$id" ;;
        odd) printf '{"id":%s,"error":{"code":"sql"}}\n' "$id" ;;
        wait) ;;
        die) echo '@CANNOT_OPEN@' >&2
             exit 1 ;;
        *) printf '{"id":%s,"result":[]}\n' "$id" ;;
    esac
done
"#;

    /// The fake core's directory, under the temporary directory, with every
    /// link in its path followed, as a process started there is told it is,
    /// and removed when the test is over: MinkaIPC's, named after
    /// MinkaLedger. Its path is `.0`, through MinkaIPC's.
    pub(crate) struct Scratch {
        dir: fake::Scratch,
    }

    impl Scratch {
        pub(crate) fn new(name: &str) -> Scratch {
            Scratch {
                dir: fake::Scratch::canonical("minkaledger-test", name),
            }
        }

        /// The lines of a file the fake core wrote here.
        fn lines(&self, file: &str) -> Vec<String> {
            std::fs::read_to_string(self.0.join(file))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect()
        }

        /// What a [`scripted`] core was asked of `method`, in its order.
        pub(crate) fn asked(&self, method: &str) -> Vec<Value> {
            self.lines("lines")
                .iter()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter(|asked| asked["method"] == method)
                .map(|asked| asked["params"].clone())
                .collect()
        }

        /// The methods the fake core has read, in its order, of those
        /// `which` keeps.
        pub(crate) fn methods(&self, which: impl Fn(&str) -> bool) -> Vec<String> {
            self.lines("methods")
                .into_iter()
                .filter(|method| which(method))
                .collect()
        }
    }

    /// A scratch directory of its own, named `what` and a number no other
    /// has had in this process: the tests run side by side, and a directory
    /// of the same name would be emptied under another's book.
    pub(crate) fn scratch(what: &str) -> Scratch {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Scratch::new(&format!("{what}-{n}"))
    }

    impl std::ops::Deref for Scratch {
        type Target = fake::Scratch;

        fn deref(&self) -> &fake::Scratch {
            &self.dir
        }
    }

    /// The program a fake core is: /bin/sh running [`FAKE_CORE`] from
    /// `scratch`.
    pub(crate) fn fake_program(scratch: &Scratch) -> Command {
        let core = FAKE_CORE.replace("@CANNOT_OPEN@", CANNOT_OPEN);
        fake::sh(&fake::script(&scratch.0, "core.sh", &core))
    }

    /// A core for a write that is never answered: a /bin/sh script, from
    /// `scratch`, that holds every call to a method `held` matches (a
    /// pattern of the shell's `case`, `txn.*` say), answers any other with
    /// an empty list, and at `die` ends.
    pub(crate) fn holding(scratch: &Scratch, held: &str) -> Command {
        let script = format!(
            r#"
while IFS= read -r line; do
    case $(method_of "$line") in
        {held}) ;;
        die) exit 1 ;;
        *) answer "$line" '[]' ;;
    esac
done
"#
        );
        fake::sh(&fake::script(&scratch.0, "holding.sh", &script))
    }

    /// A core whose answers a test writes, a /bin/sh script from `scratch`
    /// after MinkaIPC's helpers: it writes each line it reads to `lines`
    /// ([`Scratch::asked`]) and answers it by the first of `arms`, the arms
    /// of a shell `case` over its method, that matches; any other method
    /// with an empty list, and at `die` it ends. An arm may keep a line to
    /// answer it later, `held=$line`, as a `release` arm then does with
    /// `answer "$held" ...`. Write an answer with [`quoted`].
    pub(crate) fn scripted(scratch: &Scratch, arms: &str) -> Command {
        let script = format!(
            r#"
here=${{0%/*}}
held=
while IFS= read -r line; do
    printf '%s\n' "$line" >> "$here/lines"
    case $(method_of "$line") in
{arms}
        die) exit 1 ;;
        *) answer "$line" '[]' ;;
    esac
done
"#
        );
        fake::sh(&fake::script(&scratch.0, "scripted.sh", &script))
    }

    /// `answer` as a word of the shell, for an arm of [`scripted`]: in
    /// single quotes, with any in its strings written as JSON's '.
    pub(crate) fn quoted(answer: &Value) -> String {
        format!("'{}'", answer.to_string().replace('\'', "\\u0027"))
    }

    /// The book the tests name. Nothing opens it: the fake core only writes
    /// down that it was told to.
    pub(crate) fn book() -> BookPath {
        BookPath::of(Path::new("/try/minka-ledger/book.db"), || unreachable!()).unwrap()
    }

    /// A fake core, started as the window starts the real one.
    fn started(name: &str) -> (Scratch, Status, Rc<Core>) {
        let scratch = Scratch::new(name);
        let status = Status::new();
        let core = Core::start_from(status, &book(), fake_program(&scratch));
        (scratch, status, core)
    }

    /// What the callbacks of a test heard, in the order they ran, each
    /// with the name the test gave its call.
    type Heard = Rc<RefCell<Vec<(&'static str, Reply)>>>;

    fn hear(heard: &Heard, who: &'static str) -> impl FnOnce(Reply) + 'static {
        let heard = heard.clone();
        move |reply| heard.borrow_mut().push((who, reply))
    }

    /// Lets what the core's thread sent reach this one until `count`
    /// callbacks have run.
    fn until_heard(heard: &Heard, count: usize) {
        until("the core's answers", || {
            pump();
            heard.borrow().len() >= count
        });
    }

    fn refused(code: &str, message: &str) -> Reply {
        Err(Failed::Refused {
            code: code.into(),
            message: message.into(),
        })
    }

    #[test]
    fn a_reply_reaches_its_caller_and_the_core_was_started_with_db_and_the_books_path() {
        let (scratch, status, core) = started("reply");
        // Told before `start_from` returns.
        assert_eq!(status.state.get_untracked(), State::Up);
        assert_eq!(status.error.get_untracked(), "");
        let heard = Heard::default();
        core.request("account.list", json!({}), hear(&heard, "list"));
        assert!(heard.borrow().is_empty(), "the answer comes from the core");
        until_heard(&heard, 1);
        assert_eq!(
            *heard.borrow(),
            [("list", Ok(json!([{ "id": 1, "name": "Current" }])))]
        );
        // It has answered, so it has written what it was started with.
        assert_eq!(scratch.lines("args"), ["--db", "/try/minka-ledger/book.db"]);
        assert_eq!(scratch.lines("env"), ["/try/minka-ledger/book.db"]);
        assert_eq!(STARTED.with(Cell::get), 1);
    }

    #[test]
    fn the_core_is_always_given_db_and_the_path_whatever_program_it_is() {
        let book = book();
        for bin in [None, Some(OsString::new()), Some("/opt/try/minka-ledger".into())] {
            let command = for_book(program(bin.clone()), &book);
            let args: Vec<_> = command.get_args().collect();
            assert_eq!(args, ["--db", "/try/minka-ledger/book.db"], "{bin:?}");
            let envs: Vec<_> = command.get_envs().collect();
            assert_eq!(
                envs,
                [(
                    std::ffi::OsStr::new(LEDGER_DB),
                    Some(std::ffi::OsStr::new("/try/minka-ledger/book.db"))
                )],
                "{bin:?}"
            );
        }
        // Without the variable it is this binary under the core's name
        // (MinkaIPC's `child::program` has the rule and its tests): under the
        // window's own it would be a second window.
        assert_eq!(
            format!("{:?}", program(None)),
            r#"["/proc/self/exe"] "minka-ledger""#
        );
    }

    #[test]
    fn a_refusal_goes_to_the_header_for_a_request_and_not_for_a_quiet_call() {
        let (_scratch, status, core) = started("refusal");
        let heard = Heard::default();
        let said = "Opening balances is the book's own name";

        // Quiet: the caller hears the refusal, the header does not.
        core.quiet("account.rename", json!({}), hear(&heard, "quiet"));
        until_heard(&heard, 1);
        assert_eq!(heard.borrow()[0], ("quiet", refused("reserved_name", said)));
        assert_eq!(status.error.get_untracked(), "");

        // A request: the same refusal is the header's error line.
        core.request("account.rename", json!({}), hear(&heard, "request"));
        until_heard(&heard, 2);
        assert_eq!(heard.borrow()[1], ("request", refused("reserved_name", said)));
        assert_eq!(status.error.get_untracked(), said);

        // A quiet call that is answered does not clear it either.
        core.quiet("account.list", json!({}), hear(&heard, "quiet list"));
        until_heard(&heard, 3);
        assert!(heard.borrow()[2].1.is_ok());
        assert_eq!(status.error.get_untracked(), said);

        // A refusal with no message is shown by its code (Ledger.qml:42).
        core.request("odd", json!({}), hear(&heard, "odd"));
        until_heard(&heard, 4);
        assert_eq!(heard.borrow()[3], ("odd", refused("sql", "sql")));
        assert_eq!(status.error.get_untracked(), "sql");

        // A request that is answered means whatever went wrong is over.
        core.request("account.list", json!({}), hear(&heard, "list"));
        until_heard(&heard, 5);
        assert_eq!(status.error.get_untracked(), "");
        assert_eq!(status.revision.get_untracked(), 0, "nothing was written");
    }

    #[test]
    fn a_write_bumps_the_revision_when_it_is_answered_and_only_then() {
        let (_scratch, status, core) = started("write");
        let heard = Heard::default();
        // The revision has moved by the time the caller hears.
        let seen = Rc::new(Cell::new(None));
        let (at_reply, revision) = (seen.clone(), status.revision);
        core.write("account.create", json!({ "name": "Savings" }), move |reply| {
            assert!(reply.is_ok(), "{reply:?}");
            at_reply.set(Some(revision.get_untracked()));
        });
        until("the write's answer", || {
            pump();
            seen.get().is_some()
        });
        assert_eq!(seen.get(), Some(1));
        assert_eq!(status.revision.get_untracked(), 1);

        // A write the core refuses bumps nothing, and says why in the
        // header.
        core.write("link.create", json!({}), hear(&heard, "refused"));
        until_heard(&heard, 1);
        assert_eq!(
            heard.borrow()[0].1,
            refused("already_linked", "those two payments are linked already")
        );
        assert_eq!(status.revision.get_untracked(), 1);
        assert_eq!(
            status.error.get_untracked(),
            "those two payments are linked already"
        );

        // Neither a load nor a quiet call is a write.
        core.request("account.list", json!({}), hear(&heard, "load"));
        core.quiet("account.create", json!({}), hear(&heard, "quiet"));
        until_heard(&heard, 3);
        assert_eq!(status.revision.get_untracked(), 1);

        core.write("account.create", json!({ "name": "Rent" }), hear(&heard, "again"));
        until_heard(&heard, 4);
        assert_eq!(status.revision.get_untracked(), 2);
    }

    #[test]
    fn a_write_that_owns_a_refusal_leaves_the_header_to_its_caller_for_that_refusal_alone() {
        let (_scratch, status, core) = started("owning");
        let heard = Heard::default();
        let said = "those two payments are linked already";
        let owned = Some("already_linked");
        // The refusal it owns: its caller hears it, the header does not, and
        // it is no longer in flight.
        core.write_owning(owned, "link.create", json!({}), hear(&heard, "owned"));
        until_heard(&heard, 1);
        assert_eq!(heard.borrow()[0], ("owned", refused("already_linked", said)));
        assert_eq!(status.error.get_untracked(), "");
        assert_eq!(status.writing.get_untracked(), 0);
        // One that owns another code: the refusal is the header's, as any
        // write's is.
        core.write_owning(Some("backwards_link"), "link.create", json!({}), hear(&heard, "other"));
        until_heard(&heard, 2);
        assert_eq!(status.error.get_untracked(), said);
        // The one it owns leaves what the header says as it was.
        core.write_owning(owned, "link.create", json!({}), hear(&heard, "again"));
        until_heard(&heard, 3);
        assert_eq!(status.error.get_untracked(), said);
        // Done, it is a write: the header is cleared and the revision bumped.
        core.write_owning(owned, "account.create", json!({ "name": "Savings" }), hear(&heard, "made"));
        until_heard(&heard, 4);
        assert!(heard.borrow()[3].1.is_ok());
        assert_eq!(status.error.get_untracked(), "");
        assert_eq!(status.revision.get_untracked(), 1);
    }

    #[test]
    fn a_write_is_counted_in_flight_from_when_it_is_sent_until_it_is_settled_whatever_it_comes_to() {
        let (_scratch, status, core) = started("writing");
        let heard = Heard::default();
        // Counted as it is sent; a load and a quiet call are not writes.
        core.write("wait", json!({}), hear(&heard, "held"));
        assert_eq!(status.writing.get_untracked(), 1);
        core.request("wait", json!({}), hear(&heard, "load"));
        core.quiet("wait", json!({}), hear(&heard, "quiet"));
        assert_eq!(status.writing.get_untracked(), 1);
        // Done, or refused: no longer counted, by the time its caller hears.
        let seen = Rc::new(Cell::new(None));
        let (at_reply, writing) = (seen.clone(), status.writing);
        core.write("account.create", json!({ "name": "Savings" }), move |reply| {
            assert!(reply.is_ok(), "{reply:?}");
            at_reply.set(Some(writing.get_untracked()));
        });
        core.write("link.create", json!({}), hear(&heard, "refused"));
        assert_eq!(status.writing.get_untracked(), 3);
        until_heard(&heard, 1);
        assert_eq!(seen.get(), Some(2), "the held one and the refused one, not its own");
        assert!(heard.borrow()[0].1.is_err());
        assert_eq!(status.writing.get_untracked(), 1);
        // Besides a caller's own write, the held one is another; besides
        // none, it is one.
        assert!(status.writing_besides(false));
        assert!(!status.writing_besides(true));
        // The core exits before answering it: no longer counted.
        core.request("die", json!({}), hear(&heard, "last"));
        until_heard(&heard, 5);
        assert_eq!(heard.borrow()[1], ("held", Err(Failed::Stopped)));
        assert_eq!(status.writing.get_untracked(), 0);
        assert!(!status.writing_besides(false));
        // Not sent, after the exit: counted and settled before it returns.
        core.write("account.create", json!({}), hear(&heard, "not sent"));
        assert_eq!(heard.borrow()[5], ("not sent", Err(Failed::NotRunning)));
        assert_eq!(status.writing.get_untracked(), 0);
    }

    #[test]
    fn an_exit_answers_what_waits_and_the_header_says_so_and_nothing_starts_a_core_again() {
        let (scratch, status, core) = started("exit");
        let heard = Heard::default();
        core.request("wait", json!({}), hear(&heard, "load"));
        core.write("wait", json!({}), hear(&heard, "write"));
        core.quiet("wait", json!({}), hear(&heard, "quiet"));
        core.request("die", json!({}), hear(&heard, "last"));
        until_heard(&heard, 4);
        assert_eq!(
            *heard.borrow(),
            [
                ("load", Err(Failed::Stopped)),
                ("write", Err(Failed::Stopped)),
                ("quiet", Err(Failed::Stopped)),
                ("last", Err(Failed::Stopped)),
            ],
            "each once, in the order they were made"
        );
        assert_eq!(
            Failed::Stopped.to_string(),
            "the ledger core stopped before confirming"
        );
        // The exit is news once those are answered.
        until("the exit", || {
            pump();
            status.state.get_untracked() == State::Down
        });
        assert_eq!(
            status.error.get_untracked(),
            format!("ledger core exited; its last note: {CANNOT_OPEN}")
        );
        assert_eq!(status.revision.get_untracked(), 0, "the write was not confirmed");

        // A call made now fails before it returns, whatever its kind, and
        // the header keeps saying why the core is gone.
        for (who, call) in [("load", Kind::Request), ("write", Kind::Write), ("quiet", Kind::Quiet)] {
            core.call(call, None, "account.list", json!({}), hear(&heard, who));
        }
        assert_eq!(
            heard.borrow()[4..],
            [
                ("load", Err(Failed::NotRunning)),
                ("write", Err(Failed::NotRunning)),
                ("quiet", Err(Failed::NotRunning)),
            ]
        );
        assert_eq!(
            Failed::NotRunning.to_string(),
            "the ledger core is not running"
        );
        assert_eq!(
            status.error.get_untracked(),
            format!("ledger core exited; its last note: {CANNOT_OPEN}")
        );
        assert_eq!(status.revision.get_untracked(), 0);

        // No second core: one start was made, the fake was started once,
        // and it read each request once.
        let Backend::Child(client) = &core.backend else {
            panic!("a child");
        };
        assert_eq!(client.generation(), 1);
        pump();
        assert_eq!(scratch.lines("starts"), ["started"]);
        assert_eq!(STARTED.with(Cell::get), 1);
        assert_eq!(heard.borrow().len(), 7, "nobody was answered twice");
    }

    #[test]
    fn the_line_the_tests_core_dies_with_is_the_real_cores() {
        // The real core prints `cannot open <path>: ` and then this error
        // (`minka_ledger::main`). The directory is not there, so nothing is
        // made.
        let Err(why) = minka_ledger::Book::open("/nowhere/book.db") else {
            panic!("a book was opened in a directory that is not there");
        };
        assert_eq!(
            format!("minka-ledger: cannot open /nowhere/book.db: {why}"),
            CANNOT_OPEN
        );
        assert!(!Path::new("/nowhere").exists());
    }

    #[test]
    fn a_core_that_cannot_be_started_is_down_and_says_why() {
        let status = Status::new();
        let core = Core::start_from(status, &book(), Command::new("/no/such/minka-ledger"));
        assert_eq!(status.state.get_untracked(), State::Down);
        let said = status.error.get_untracked();
        assert!(
            said.starts_with("the ledger core could not be started: "),
            "{said}"
        );
        let heard = Heard::default();
        core.request("account.list", json!({}), hear(&heard, "load"));
        assert_eq!(*heard.borrow(), [("load", Err(Failed::NotRunning))]);
        assert_eq!(status.error.get_untracked(), said, "the reason stays");
    }

    #[test]
    fn the_cores_news_is_what_the_header_shows() {
        let status = Status::new();
        assert_eq!(status.state.get_untracked(), State::None);
        status.started();
        assert_eq!(status.state.get_untracked(), State::Up);

        // A line that is no `cannot open` is kept and not shown.
        status.told(News::Stderr("minka-ledger: book at /x (schema v5)".into()));
        assert_eq!(status.error.get_untracked(), "");
        // What nobody asked for changes nothing.
        status.told(News::Broadcast {
            event: "tick".into(),
            payload: Value::Null,
        });
        assert_eq!(status.state.get_untracked(), State::Up);
        // The exit is said in the QML's words, and the last line is shown
        // after them as the core's last note, which is all it is here: the
        // line the core started with, not why it ended.
        status.told(News::Exited);
        assert_eq!(status.state.get_untracked(), State::Down);
        assert_eq!(
            status.error.get_untracked(),
            "ledger core exited; its last note: minka-ledger: book at /x (schema v5)"
        );

        // `cannot open` is shown as it comes, and after the exit.
        let status = Status::new();
        status.started();
        status.told(News::Stderr(CANNOT_OPEN.into()));
        assert_eq!(status.error.get_untracked(), CANNOT_OPEN);
        status.told(News::Exited);
        assert_eq!(
            status.error.get_untracked(),
            format!("ledger core exited; its last note: {CANNOT_OPEN}")
        );

        // A core that wrote nothing just exited: the QML's words alone
        // (Ledger.qml:94).
        let status = Status::new();
        status.started();
        status.told(News::Exited);
        assert_eq!(status.error.get_untracked(), "ledger core exited");
        assert_eq!(exited(None), EXITED);
        assert_eq!(exited(Some("a note")), "ledger core exited; its last note: a note");
    }

    #[test]
    fn a_local_core_answers_at_once_by_the_same_rules() {
        let status = Status::new();
        let asked: Rc<RefCell<Vec<String>>> = Rc::default();
        let kept = asked.clone();
        let core = Core::local(status, move |method, _| {
            kept.borrow_mut().push(method.to_owned());
            match method {
                "fine" => Ok(json!(1)),
                _ => Err(json!({ "code": "unknown_method", "message": "no such method" })),
            }
        });
        assert_eq!(status.state.get_untracked(), State::Up);
        let heard = Heard::default();
        core.request("nope", Value::Null, hear(&heard, "load"));
        assert_eq!(heard.borrow()[0].1, refused("unknown_method", "no such method"));
        assert_eq!(status.error.get_untracked(), "no such method");
        core.write("fine", Value::Null, hear(&heard, "write"));
        assert_eq!(heard.borrow()[1], ("write", Ok(json!(1))));
        assert_eq!(status.error.get_untracked(), "");
        assert_eq!(status.revision.get_untracked(), 1);
        assert_eq!(status.writing.get_untracked(), 0, "answered before it returned");
        // A caller may call again from its callback.
        let (again, inner) = (core.clone(), heard.clone());
        core.request("fine", Value::Null, move |_| {
            again.quiet("fine", Value::Null, hear(&inner, "nested"));
        });
        assert_eq!(heard.borrow()[2], ("nested", Ok(json!(1))));
        assert_eq!(*asked.borrow(), ["nope", "fine", "fine", "fine"]);
        assert_eq!(STARTED.with(Cell::get), 0, "no process");
    }

    #[test]
    fn with_no_core_every_call_fails_at_once_and_the_status_is_left() {
        let status = Status::new();
        let core = Core::none(status);
        let heard = Heard::default();
        core.request("account.list", Value::Null, hear(&heard, "load"));
        core.write("account.create", Value::Null, hear(&heard, "write"));
        assert_eq!(
            *heard.borrow(),
            [
                ("load", Err(Failed::NotRunning)),
                ("write", Err(Failed::NotRunning)),
            ]
        );
        assert_eq!(status.state.get_untracked(), State::None);
        assert_eq!(status.error.get_untracked(), "");
        assert_eq!(status.revision.get_untracked(), 0);
        assert_eq!(status.writing.get_untracked(), 0, "the write was settled");
        assert_eq!(STARTED.with(Cell::get), 0);
    }

    #[test]
    fn an_error_that_is_not_the_cores_shape_is_still_shown() {
        assert_eq!(
            Failed::refused(&json!({ "code": "bad_params", "message": "name" })),
            Failed::Refused {
                code: "bad_params".into(),
                message: "name".into()
            }
        );
        assert_eq!(
            Failed::refused(&json!(["no", "words"])).to_string(),
            r#"["no","words"]"#
        );
        assert_eq!(Failed::refused(&json!({ "code": 7 })).to_string(), "7");
        assert_eq!(Failed::refused(&json!({ "message": "" })).to_string(), r#"{"message":""}"#);
    }

    #[test]
    fn a_refusal_names_its_days_as_the_window_shows_a_date_in_the_header_and_to_its_caller() {
        let said = "hop 2 is dated 2026-12-01 but the hop before it is dated 2026-12-05: a chain \
                    runs forward in time";
        let shown = "hop 2 is dated 1/12/2026 but the hop before it is dated 5/12/2026: a chain \
                     runs forward in time";
        let status = Status::new();
        let core = Core::local(status, move |_, _| {
            Err(json!({ "code": "chain", "message": said }))
        });
        let heard = Heard::default();
        core.write("txn.create_chain", json!({}), hear(&heard, "write"));
        // The caller is given the core's words as they are, and says them
        // with its days as the window writes a day; the header the same.
        let reply = heard.borrow()[0].1.clone();
        assert_eq!(reply, refused("chain", said));
        assert_eq!(reply.unwrap_err().to_string(), shown);
        assert_eq!(status.error.get_untracked(), shown);
    }
}
