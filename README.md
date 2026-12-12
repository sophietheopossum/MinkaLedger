# minka-ledger

A forecast-first personal ledger. Double-entry core, RFC 5545 recurrence, and a projection that is a
pure function over rules rather than a table of persisted guesses.

## Why it is shaped like this

- **Double-entry from day one.** Every transaction is a set of postings summing to zero, per
  currency. Retrofitting this is a rewrite, and it is what makes tracing money across accounts fall
  out for free instead of being a feature.
- **Integer minor units.** Amounts are signed `i64` pence/cents/satoshi. Never floats. `money.rs` is
  the only place rounding is implemented.
- **The forecast is derived, never stored.** Generated occurrences are computed and thrown away.
  That is what makes a what-if scenario an argument to a function rather than a second database.
- **SQLite, one file.** Backup is `cp`. Export for analysis is `SELECT`.

## Layout

    migrations/0001_init.sql   23 tables, 6 views. STRICT throughout.
    src/money.rs               integer money + the single rounding rule
    src/main.rs                NDJSON stdio server

## Protocol

One JSON object to a line, in the shape the compositor's socket speaks, so the window reuses
MinkaIPC's client (`minka_ipc::child`):

    in   { "id": n, "method": "...", "params": {...} }   expects a response
         { "method": "...", "params": {...} }            fire-and-forget
    out  { "id": n, "result": ... } | { "id": n, "error": { "code", "message" } }
         { "event": "...", "payload": ... }              broadcast

Malformed lines are ignored rather than fatal, and a panicking handler returns an error instead of
ending the session.

## Try it

    cargo build    # into the MinkaDE Cargo workspace's target/
    mkdir -p ~/.cache/minka-ledger    # the core makes a book, never its directory
    printf '%s\n' '{"id":1,"method":"health.ping"}' | ../target/debug/minka-ledger --db ~/.cache/minka-ledger/try.db

The core opens only a book that is named: `--db FILE`, else `$MINKA_LEDGER_DB`. With neither it
says so and exits with status 2, as it does for any argument it does not know. `--default-book`
opens the default book on purpose (`minka-ledger/book.db` under `$XDG_DATA_HOME`, the real one),
which is what the start menu's entry passes to the window.

## Status

All nine build steps are done: schema, accounts and manual entry, recurrence and forecast,
journeys, multi-currency, interest, CSV import, export, and the frontend.

Deferred deliberately, unblocked by the schema: crypto Section 104 pooling, and income
categorisation for self-assessment. Both are pure functions over history the ledger already
stores, so neither needs a schema change.

## The window

`gui/` (`minkaledger`, one of the apps in the `minka` binary), written on AntiWebUI. It starts the
core as a child and talks to it over its stdio. Like the core, it opens only a book that is named:

    MINKA_LEDGER_DB=~/.cache/minka-ledger/try.db ../target/release-fast/minka minkaledger

Themed through the `proustite` crate. The charts and the graph are its own drawing.

The Quickshell app in `ui/` was the window until 12/12/2026. It is no longer installed, and is
kept in the checkout only until the Rust window has replaced it on the desktop:

    MINKA_LEDGER_BIN=../target/debug/minka-ledger \
    MINKA_LEDGER_DB=~/.cache/minka-ledger/try.db \
    qs -p /absolute/path/to/MinkaLedger/ui

It passes `--db` only when `$MINKA_LEDGER_DB` is set, so without the variable the core it starts
now refuses.
