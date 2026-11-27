# Valoric Pure Rust

One Rust IR drives a Leptos GUI, a terminal UI, a shell binary, and an MCP server.

**Reviewed 2026-11-27** · 2026-08-13 → 2026-08-20 · 9 commits

- **What it is** — Rust kernel with a typed IR, byte-stable canonical JSON, append-only ledger, and emitter pipeline.
- **Focus** — Keeps HTML, React, Svelte, and shader outputs as projections of one artifact so surfaces cannot drift.
- **Learning outcome** — Emit a new target without touching the model, or generate a new node kind and let the compiler find every unfinished emitter.
- **Innovation** — `emit::Target` has one method per node constructor, so a new `NodeKind` breaks every target at compile time instead of silently mis-emitting.
- **Build** — 7 days, 9 commits

## Screenshots / evidence

```text
valoric-shell — the headless compiler

USAGE:
    valoric-shell generate <prompt...> [-o FILE]
    valoric-shell emit     <doc.json>   [-o FILE]
    valoric-shell inspect  <prompt...>
    valoric-shell diff     <a.json> <b.json>
```

## Run

```bash
env -u NO_COLOR trunk serve --port 8080
cargo build --release --bin valoric-shell
./target/release/valoric-shell generate "a todo app" -o out.html
./target/release/valoric-shell diff a.json b.json
cargo build --release --bin valoric-tui
./target/release/valoric-tui
cargo test --lib
```
