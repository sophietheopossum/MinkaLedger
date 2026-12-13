# MinkaLedger

Scoped notes for `MinkaLedger/`. The root `AGENTS.md` applies here as well, and says how these files
are organised.

Personal ledger. The core (`minka-ledger`, `MinkaLedger/src`) holds the book (SQLite) and answers
NDJSON on its stdio. The window is `MinkaLedger/gui` (`minkaledger`, `minka minkaledger`), written
on AntiWebUI from 5/12/2026, and what the desktop entry starts since 12/12/2026
(`minka-keep --once minkaledger --default-book`). Both open a book only when one is named
(`--db FILE`, `$MINKA_LEDGER_DB` or `--default-book`). The window starts the core as a child with
that `--db`; with none it shows a page that says so and starts no core. The core with none says
so and exits with status 2 (`book_named` in `src/lib.rs`; her pick, 12/12/2026), as it does for
an argument it does not know: it reads `--db FILE` and `--default-book` as the window reads its
own, so a misspelt `--db=FILE` opens nothing. The Quickshell
window the Rust one replaced (`ui/`) is still in the tree and installed no more: see the end of
this file.

## Her real book

- **NEVER start the core or the window with `--default-book`, or without a throwaway book
  named** (`minka-ledger`, `minkaledger`, `minka <either>`). `--default-book` opens Sophie's real
  book: it is for the start menu's entry and for her. Started bare, both refuse, but the core
  only if it was built since 12/12/2026: before that it opened the real book, and
  `/usr/bin/minka-ledger` (the installed package's) and an old `target/debug/minka-ledger` may
  still be such a build. A test that starts the core bare gives it a scratch `$XDG_DATA_HOME`
  and `$HOME` (`core_at_home` in `tests/rpc.rs`). To look at the window, draw
  it: `minkaledger --shot VIEW FILE.png` takes its data from a `Book` under
  `$XDG_CACHE_HOME/minka-ledger/`, starts no core and claims no lock. Point `XDG_CACHE_HOME`,
  `XDG_DATA_HOME` and `XDG_RUNTIME_DIR` at scratch directories for it.
- The default book (`~/.local/share/minka-ledger/book.db`) is Sophie's real finances; a probe that
  writes there leaves accounts and imported statements mixed into her data. Every run below names
  a throwaway book.
- Where the default book is, is worked out in one place: `default_book_in` (`src/lib.rs`), over
  `minka-dirs` (13/12/2026). It is in `$XDG_DATA_HOME` when that holds an absolute path, else in
  `~/.local/share`. A test beside it holds the path still: a change there moves her real book.

## Run

```sh
# The core alone (target/debug/minka-ledger is the crate's own small binary,
# which exists for its tests and for this; `cargo build -p minka-ledger` makes it):
./target/debug/minka-ledger --db ~/.cache/minka-ledger/test.db    # from MinkaDE/
# The Rust window (MinkaLedger/gui) opens a book only when one is named. A throwaway
# book for it as well:
MINKA_LEDGER_DB=$HOME/.cache/minka-ledger/try.db target/release-fast/minka minkaledger

# MinkaLedger ships a NEW CORE METHOD? Her window runs the package's /usr/bin/minka-ledger,
# so a method added and tested against a checkout build answers "no such method: <name>"
# there until the minkade package is published and installed. She must then RESTART
# MinkaLedger: the running core holds the old inode (readlink /proc/<pid>/exe shows
# /usr/bin/minka with a trailing "(deleted)").
minkarepo publish minkade
```

## The core

- It is a child process of the window, spoken to with `minka_ipc::child::Client`
  (`MinkaIPC/AGENTS.md`; the window's side is `gui/src/core.rs`).
- **MinkaLedger's core answers in the same process through `minka_ledger::Book`**
  (`Book::open(path)`, `Book::call(method, params)`, 5/12/2026): the pipe's methods, through the
  pipe's own function. It is for the window's tests and its headless pictures, which have no
  event loop to wait on a pipe with. Opening a book brings it up to that build's format, so it is
  for throwaway books; a running window talks to the core over its stdio.
- **The ledger's core refuses to write over the book it has open** (11/12/2026): `export.*`,
  `analysis.brief` given a path and `book.reset`'s backup answer `refused` for the book or its
  `-wal`, `-shm` or `-journal` file (`minka_ledger::books_own_file`, which the window asks too).
- **Links run forward in time** (her pick, 11/12/2026): the ledger's core answers `backwards_link`
  to a `link.create` from a payment dated after the one it leads to, and to a new date in
  `txn.update` or `account.set_opening` that would turn one of the payment's links round. The
  same day is forward, and links already backwards in a book are left alone. The window's graph
  links only forward pairs, and the payments editor and the account manager say a refused date
  in their own words (`gui/src/kit/redate.rs`).

## The window (`gui/`)

Anything drawn follows `docs/agents/ui.md`, and the toolkit's own notes are in
`docs/agents/antiwebui.md`: read both before changing what the window shows. What it has so far:

- the header, and the tabs (her pick, 6/12/2026);
- the overview (ACCOUNTS with selection and the right-click copy menu, BALANCE with legend, hover
  readout and scenario chips, UPCOMING; 6/12/2026);
- every date shown as d/M/yyyy;
- the inputs kit the forms are made of (`gui/src/kit/`: the money and date fields, the account and
  description pickers, the button pressed twice, which a double click only arms (her pick,
  11/12/2026), status lines and snackbars; 7/12/2026);
- its first three forms (7/12/2026): the payment form on "+ payment", `gui/src/entry/`, for a
  payment, a chain or a conversion, which Ctrl+Enter records; the new account form under ACCOUNTS'
  "+ account", `overview/new_account/`; and the occurrence editor, a card between the chart and
  UPCOMING that a row of UPCOMING opens, `overview/occurrence/`;
- the form for a new recurring payment ("+ new" on the recurring tab, `gui/src/series/`; presets, a
  typed rule, stops, an end, the weekend rule and a preview of the dates; 8/12/2026);
- the scenarios panel on "what if" (`gui/src/scenarios/`: switches shared with the chips, a
  hypothetical payment added or a payment cancelled, one change taken back out with the core's
  `scenario.remove_change`; 8/12/2026);
- the account manager that "edit" in ACCOUNTS opens (`gui/src/manager/`: rename, opening balance,
  hide or show, and delete pressed twice; 8/12/2026) with emptying the book at its foot
  (`gui/src/emptying/`: an amber box whose "Empty the book" is off until DELETE is typed exactly);
- the currencies panel on the new account form's "+ currency…" (`gui/src/currencies/`) and the
  brief on "brief" (`gui/src/brief/`, with its Save…);
- the rules list that is the recurring tab (`gui/src/rules/`: groups, filter chips, a search that
  puts the best match first, an end chooser in place and a card by the pointer; 9/12/2026) with the
  rule editor in its place (`gui/src/rules/editor/`: a change for good or from a date, checked by a
  dry run 350 ms after the last change with what saving would do, Save pressed twice where payments
  are dropped or moved, and undo of the latest change);
- the payments register that is the payments tab (`gui/src/payments/`: newest first a page at a
  time, a search, an account filter, ticks and "Link N", a card by the pointer, the editor and the
  thread beside the list; 10/12/2026), where a payment open or ticked is checked with `txn.get`
  when the tab shows after another tab wrote, and no row or write acts while its list is stale or
  another panel's write is unanswered;
- the back up tab (`gui/src/backup/`: a backup that can be restored, dated and counted so it never
  replaces a file, and the JSON and CSV copies; 11/12/2026);
- the import tab (`gui/src/import/`: a bank's CSV chosen or dropped, read by the profile that fits
  it or the one picked when two or more do, reviewed row by row, committed and reverted;
  11/12/2026);
- every file chosen in the desktop's chooser (`gui/src/kit/choose.rs`, attached only in a real
  window; a test has a stand-in and a picture none);
- the graph tab (`gui/src/graph/`: the payments of the last year as visits to accounts pulled into
  shape by springs, on a GPU canvas; a visit dropped on another links the two payments, forward in
  time only; a right-click on an arrow splits or rejoins its start or end; the links through a
  visit, each unlinked by a second press; 11/12/2026);
- and the model the overview draws from (`gui/src/model/`: the core's replies read in minor units,
  and UPCOMING's rows, the balance chart's lines and scaling, and the sidebar's figures as the QML
  worked them out).

## The old QML window (`ui/`)

The last QML in the tree. It reaches the shared palette (`Proustite/`) and the QML IPC client
(`MinkaLink/`: `ShojiClient`, the QML sibling of MinkaIPC) through links in its own tree.

- **It is retired and not yet deleted** (12/12/2026). The package no longer installs it and the
  desktop entry starts the Rust window. This tree, `Proustite/Proustite.qml`, `Proustite/qmldir`,
  Proustite's `build.rs` (the palette becomes Rust constants in `Proustite/src/tokens.rs`) and
  the `MinkaLink` submodule are deleted once Sophie has installed that package and restarted her
  session. Until then her open finance window is this tree, run from the checkout: change
  nothing in it, and fix nothing in it.
- It passes `--db` only when `$MINKA_LEDGER_DB` is set (`services/Ledger.qml`), so a core built
  since 12/12/2026 refuses it unless the variable names the book. It shows a line of the core's
  stderr only if the line holds "cannot open", which is why every refusal of the core's begins
  `minka-ledger: cannot open a book:`.
- **Never edit a file under `ui/`, `Proustite.qml` or `MinkaLink/` while a `qs` runs this tree**
  (`pgrep -a -x qs`): it is Sophie's open finance window.
- Quickshell **live-reloads on every file save.** A broken intermediate QML save wedges
  the running instance (dead clicks) until restart — keep every save-point valid.
- Component-*file* edits (new/renamed QML components) may need a full restart, not just
  a live-reload. Don't promise live-reload immediacy.
- **Shared submodules are consumed via symlink into a QML app's config root**
  (`MinkaLedger/ui/Proustite -> ../../Proustite`, and `MinkaLink` the same way). Quickshell
  only honours qmldir singleton registration for paths *inside* the shell root, so
  `import "../Proustite"` (the link, from `ui/services/`) works but an import that leaves the
  root (`../../../Proustite` from there) loads files as plain components (undefined tokens).
- **Never name shared singleton after a Qt type** — QtQuick's built-in `Palette`
  silently shadowed our singleton; that's why it's `Proustite`, not `Palette`.

```sh
# Lint QML (MinkaLedger's ui/, the one QML app left, until its port lands; from
# that dir). ABSOLUTE path: qt5-declarative owned /usr/bin/qmllint and was removed
# 29/8/2026, so there is no qmllint on PATH at all now. Never pipe this: like cargo below, `| head` makes $? report head, and the
# Qt5 binary that used to be first on PATH failed with a BARE 255 and no message.
# `find`, not globs: an app that keeps its modules in modules/<sub>/ has no `modules/*.qml`
# (fish refuses to run the glob; bash lints a fraction of the files and exits 255).
# `--absolute-path` is hidden from --help but real: without it Qt 6.12 prints a FALSE
# "not declared as singleton in qmldir" for most `pragma Singleton` files (10/10/2026).
# Qt 6.12's TEXT output also drops every warning a file logged before a function or
# binding with a loop in it (the old QML shell printed 17 of its 28): add `--json -` after
# `-I .` for the complete list. Warnings alone exit 0; a syntax error exits 1.
find shell.qml services modules -name '*.qml' \
    -exec /usr/lib/qt6/bin/qmllint --absolute-path -I . {} +

# Run the one Quickshell app still to be ported, MinkaLedger's window — ALWAYS with an
# ABSOLUTE path (relative `.` breaks from other cwds), and against a THROWAWAY book,
# never the default one. The default (~/.local/share/minka-ledger/book.db) is Sophie's
# real finances; a probe that writes there leaves accounts and imported statements mixed
# into her data.
env MINKA_LEDGER_BIN=$PWD/target/debug/minka-ledger \
    MINKA_LEDGER_DB=$HOME/.cache/minka-ledger/test.db \
    qs -p /home/seirra/Documents/src/MinkaDE/MinkaLedger/ui
```
