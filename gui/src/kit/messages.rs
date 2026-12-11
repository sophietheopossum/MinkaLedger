//! What the window says of what was done, or of what went wrong, as Sophie
//! chose on 7/12/2026: a short confirmation, such as "saved" or the rules
//! panel's note, is an md3e snackbar at the foot of the window, which goes
//! by itself (`AppState::confirm`); an error and a long note, a refusal, a
//! backup's result, the steps of a restore, stay in their panel, on a
//! status line ([`status_line`]).
//!
//! The QML had no snackbar, no toast and no dialog. Each panel had its own
//! line of notes, in `red`, `okGreen` or `warnAmber`, and the rules panel's
//! "saved" note was the one that went by itself, after 12 seconds
//! (modules/RulesPanel.qml:117-127). The header's error line, the core's
//! last refusal, stays the header's (`frame.rs`).
//!
//! An error is `warnAmber` here, where the QML's was `red`: errors are
//! amber in every app, so that red marks only what is chosen (her pick,
//! 7/12/2026). A hint was `warnAmber` already, so the two share it, and
//! their words tell them apart.
//!
//! When the core stops with a write in flight, whether the write was done
//! is not known, and each QML panel said so in its own words ([`Write`]).
//! A form sends its writes through [`write_once`], one at a time.
//!
//! A reply a panel needs that does not read is said in the panel, in
//! `warnAmber` monospace ([`faults`]).

use crate::core::{Failed, Reply};
use crate::model::reply::Unreadable;
use crate::state::AppState;
use crate::theme::*;
use anti_webui::prelude::*;
use serde_json::Value;
use std::time::Duration;

/// How long the rules panel's note stays (RulesPanel.qml:123-127). Other
/// confirmations stay as long as md3e's short snackbar, 4 seconds.
pub const RULES_NOTE: Duration = Duration::from_secs(12);

/// What a status line says it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// What went wrong: `warnAmber`, where the QML's was `red`
    /// (modules/EntryForm.qml:534-540).
    Error,
    /// What was done: `okGreen` (modules/ExportPanel.qml:474-481).
    Done,
    /// What is missing before a form can go ahead: `warnAmber`
    /// (EntryForm.qml:556-589).
    Hint,
    /// What is under way, such as [`READING`]: `text`
    /// (modules/AnalysisPanel.qml:345-351).
    Plain,
    /// What is under way and asks nothing of her, in a panel's faint
    /// words: `textFaint`. The payments register says so while it checks
    /// what another tab changed (`payments::look`), and it and the rules
    /// list while a write another panel sent holds them ([`WAITING`]).
    Faint,
}

impl Tone {
    pub fn colour(self) -> u32 {
        match self {
            Tone::Error => WARN_AMBER,
            Tone::Done => OK_GREEN,
            Tone::Hint => WARN_AMBER,
            Tone::Plain => TEXT,
            Tone::Faint => TEXT_FAINT,
        }
    }
}

/// What a status line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub tone: Tone,
}

impl Said {
    pub fn error(text: impl Into<String>) -> Said {
        Said {
            text: text.into(),
            tone: Tone::Error,
        }
    }

    pub fn done(text: impl Into<String>) -> Said {
        Said {
            text: text.into(),
            tone: Tone::Done,
        }
    }

    pub fn hint(text: impl Into<String>) -> Said {
        Said {
            text: text.into(),
            tone: Tone::Hint,
        }
    }

    pub fn plain(text: impl Into<String>) -> Said {
        Said {
            text: text.into(),
            tone: Tone::Plain,
        }
    }

    pub fn faint(text: impl Into<String>) -> Said {
        Said {
            text: text.into(),
            tone: Tone::Faint,
        }
    }
}

/// What a panel says while the book is asked what it shows
/// (modules/AnalysisPanel.qml:51, modules/DangerZone.qml:122).
pub const READING: &str = "reading the book…";

/// What the payments register and the rules list say, in faint words,
/// while a write another panel sent is in flight, which the core does
/// before one sent now, and so holds their writes and their rows
/// (`payments::Payments::elsewhere`, `rules::elsewhere`): their buttons are
/// off meanwhile, and this says why.
pub const WAITING: &str = "waiting for the book…";

/// `count` of a thing, in its one form or its many: "1 transactions" on a
/// screen whose only job is to be read carefully is the kind of sloppiness
/// that makes a reader stop trusting the rest of it
/// (modules/DangerZone.qml:62-66).
pub fn n(count: i64, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Why a reply did not read, if it did not: not come yet, or read, is
/// none.
pub fn fault<T>(answer: &Option<Result<T, Unreadable>>) -> Option<Unreadable> {
    match answer {
        Some(Err(why)) => Some(why.clone()),
        _ => None,
    }
}

/// What a box says of the replies it needs that did not read: a line each,
/// in `warnAmber` monospace as the header's error line is, and nothing,
/// taking no room, while every one reads.
pub fn faults(of: impl Fn() -> Vec<Option<Unreadable>> + 'static) -> Div {
    let said = memo(move || {
        of().into_iter()
            .flatten()
            .map(|why| format!("could not read {why}"))
            .collect::<Vec<String>>()
    });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .dyn_style(move |s| {
            if said.with(Vec::is_empty) {
                s.hidden()
            } else {
                s
            }
        })
        .child(dyn_view(move || {
            let lines = said.get();
            untrack(|| fragment(lines.into_iter().map(|line| small_mono(line, WARN_AMBER))))
        }))
}

/// A panel's status line: what `said` says, in Roboto Flex, `fontSize - 2`
/// (11 px), in its tone's colour, wrapping as the QML's did
/// (EntryForm.qml:533-540); nothing, taking no room, while it says nothing
/// (`visible: text.length > 0`, modules/RuleEditor.qml:864).
pub fn status_line(said: impl Fn() -> Option<Said> + 'static) -> Div {
    let said = memo(said);
    div()
        .flex_none()
        .dyn_style(move |s| {
            if said.with(Option::is_none) {
                s.hidden()
            } else {
                s
            }
        })
        .child(
            ui_text(
                move || {
                    said.with(|said| {
                        said.as_ref()
                            .map(|said| said.text.clone())
                            .unwrap_or_default()
                    })
                },
                FONT_SIZE - 2.0,
                TEXT,
            )
            .dyn_style(move |s| {
                let hex = said.with(|said| said.as_ref().map_or(TEXT, |said| said.tone.colour()));
                s.text_color(color(hex))
            }),
        )
}

/// A write a panel makes, for what it says when the core cannot answer it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write {
    /// Most of them: a change to the book.
    Change,
    /// A payment recorded (modules/EntryForm.qml).
    Payment,
    /// A recurring payment made (modules/SeriesForm.qml).
    Series,
    /// The book emptied (modules/DangerZone.qml).
    Emptying,
    /// The brief saved to a file (modules/AnalysisPanel.qml).
    Brief,
    /// The book backed up (modules/ExportPanel.qml).
    Backup,
    /// An export written (modules/ExportPanel.qml).
    Export,
}

impl Write {
    /// What the panel says when the core stopped before it answered: it
    /// may or may not have done it.
    pub fn stopped(self) -> &'static str {
        match self {
            // modules/AccountAdmin.qml:172, CurrencyPanel.qml:116,
            // GraphPanel.qml:127, ImportPanel.qml:150,
            // OccurrenceEditor.qml:262, PaymentsPanel.qml:108,
            // RuleEditor.qml:387, RulesPanel.qml:89, ScenarioPanel.qml:56
            Write::Change => {
                "the ledger core stopped before confirming — check whether the change was made \
                 before trying again"
            }
            // EntryForm.qml:601
            Write::Payment => {
                "the ledger core stopped before confirming — check whether the payment was \
                 recorded before recording it again"
            }
            // SeriesForm.qml:693
            Write::Series => {
                "the ledger core stopped before confirming — check whether the series was created \
                 before creating it again"
            }
            // DangerZone.qml:101
            Write::Emptying => {
                "the ledger core stopped before confirming — check whether the book was emptied \
                 before trying again"
            }
            // AnalysisPanel.qml:45
            Write::Brief => {
                "the ledger core stopped before confirming the save — treat any file of that name \
                 as unfinished"
            }
            // ExportPanel.qml:335-336
            Write::Backup => {
                "The ledger core stopped before it confirmed the backup — treat any file of that \
                 name as unfinished."
            }
            // ExportPanel.qml:339-340
            Write::Export => {
                "The ledger core stopped before it confirmed the export — treat any file of that \
                 name as unfinished."
            }
        }
    }

    /// What the panel says when no core was running to take it. The QML
    /// kept such a call for a core that never came, and its panels said
    /// nothing (`core.rs`), but for the backups' (ExportPanel.qml:209,
    /// :283); the rest say the window's words (`Failed::NotRunning`).
    pub fn not_running(self) -> String {
        match self {
            Write::Backup => "The ledger core is not running — no backup can be taken.".into(),
            Write::Export => "The ledger core is not running — nothing can be written.".into(),
            _ => Failed::NotRunning.to_string(),
        }
    }

    /// What the panel says of the write, which failed: the core's refusal,
    /// in its words with its days as the window writes a day (`Failed`'s
    /// `Display`, `core.rs`), or the panel's own when the core stopped or was
    /// not running.
    pub fn failed(self, failed: &Failed) -> String {
        match failed {
            Failed::Refused { .. } => failed.to_string(),
            Failed::Stopped => self.stopped().to_owned(),
            Failed::NotRunning => self.not_running(),
        }
    }
}

/// A form's write, one at a time (`saving`, modules/EntryForm.qml:60-64,
/// and the same in every QML form that writes): none is sent while `busy`
/// says one is in flight, for the core would do it twice. Otherwise `busy`
/// is set and `said` emptied as it goes, and once the core has answered,
/// in one batch, `busy` is cleared and `done` hears the core's result, or
/// `said` says what went wrong, in `what`'s words ([`Write::failed`]).
pub fn write_once(
    state: AppState,
    busy: Signal<bool>,
    said: Signal<Option<Said>>,
    what: Write,
    method: &str,
    params: Value,
    done: impl FnOnce(Value) + 'static,
) {
    write_once_or(state, busy, said, method, params, done, move |failed| {
        said.set(Some(Said::error(what.failed(&failed))))
    });
}

/// [`write_once`], with what went wrong handed to `failed`, in the same
/// batch, for a form that says some of it in words or in a place of its
/// own: the new account form says a name that is taken in plain words, and
/// under the name (`overview::new_account`).
pub fn write_once_or(
    state: AppState,
    busy: Signal<bool>,
    said: Signal<Option<Said>>,
    method: &str,
    params: Value,
    done: impl FnOnce(Value) + 'static,
    failed: impl FnOnce(Failed) + 'static,
) {
    write_once_owning(state, busy, said, None, method, params, move |reply| match reply {
        Ok(result) => done(result),
        Err(why) => failed(why),
    });
}

/// [`write_once_or`], with the core's answer handed whole to `answered`,
/// for a write whose refusal coded `own`, when one is given, the panel says
/// in words of its own: the header then leaves that refusal to it and
/// shows any other, as it shows any write's (`AppState::write_owning`). The
/// payments' editor and the account manager send a new day so
/// (`kit::redate`).
pub fn write_once_owning(
    state: AppState,
    busy: Signal<bool>,
    said: Signal<Option<Said>>,
    own: Option<&'static str>,
    method: &str,
    params: Value,
    answered: impl FnOnce(Reply) + 'static,
) {
    if busy.get_untracked() {
        return;
    }
    batch(|| {
        busy.set(true);
        said.set(None);
    });
    state.write_owning(own, method, params, move |reply| {
        batch(|| {
            busy.set(false);
            answered(reply);
        });
    });
}

/// What the backups' panel says while the core is not running, above its
/// buttons (ExportPanel.qml:407).
pub const NO_CORE_TO_BACK_UP: &str =
    "The ledger core is not running — nothing here can be written until it is back.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_panel_says_the_qmls_words_when_the_core_stopped_mid_write() {
        let change = Write::Change.stopped();
        assert_eq!(
            change,
            "the ledger core stopped before confirming — check whether the change was made before \
             trying again"
        );
        // Each starts as the core's own words for it do, but the backups',
        // which the QML wrote as sentences of their own.
        for write in [
            Write::Change,
            Write::Payment,
            Write::Series,
            Write::Emptying,
            Write::Brief,
        ] {
            assert!(
                write.stopped().starts_with(&Failed::Stopped.to_string()),
                "{write:?}"
            );
        }
        for write in [Write::Backup, Write::Export] {
            assert!(
                write
                    .stopped()
                    .starts_with("The ledger core stopped before it confirmed")
            );
            assert!(
                write
                    .stopped()
                    .ends_with("treat any file of that name as unfinished.")
            );
        }
        assert!(
            Write::Payment
                .stopped()
                .ends_with("recorded before recording it again")
        );
        assert!(
            Write::Series
                .stopped()
                .ends_with("created before creating it again")
        );
        assert!(
            Write::Emptying
                .stopped()
                .contains("whether the book was emptied")
        );
        // A refusal is the core's words, whatever the write.
        let refused = Failed::Refused {
            code: "bad".into(),
            message: "Rent is in use".into(),
        };
        assert_eq!(Write::Change.failed(&refused), "Rent is in use");
        assert_eq!(Write::Backup.failed(&refused), "Rent is in use");
        // With each of its days as the window writes a day (`core.rs`).
        let dated = Failed::Refused {
            code: "chain".into(),
            message: "hop 2 is dated 2026-12-01 … 2026-12-05".into(),
        };
        assert_eq!(
            Write::Payment.failed(&dated),
            "hop 2 is dated 1/12/2026 … 5/12/2026"
        );
        assert_eq!(
            Write::Payment.failed(&Failed::Stopped),
            Write::Payment.stopped()
        );
        assert_eq!(
            Write::Backup.failed(&Failed::NotRunning),
            "The ledger core is not running — no backup can be taken."
        );
        assert_eq!(
            Write::Change.failed(&Failed::NotRunning),
            "the ledger core is not running"
        );
    }
}
