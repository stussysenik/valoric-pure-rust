# Valoric — the durable kernel

**point · describe · rewind**

A typed document IR, a pure evaluator, byte-stable canonical serialization, an
append-only ledger, and a target-agnostic emit pipeline — in pure Rust.

The same kernel drives the Leptos web GUI, the interactive TUI, the headless
CLI, and the MCP server. They render byte-identically because all four are
projections of one artifact.

---

## What it is

Everything is built around one IR (`ir::App`). The only way to *render* that IR
is through the `emit::Target` trait — one method per `NodeKind` /
`ActionData` constructor. Adding a `NodeKind` variant breaks every `Target`
impl at compile time; that property is the difference between a compiler and a
generator. Every output format (HTML, React, Svelte, WGSL, ...) is just a
`Target` impl.

## Architecture

```
prompt → IR (typed tree) → emit::Target → HTML / React / Svelte / WGSL / ...
                         ↘ canonical → append-only ledger → deterministic diff
```

- **`ir`** — the typed Intermediate Representation. Nodes, cells, values, expressions, actions.
- **`canonical`** — byte-stable, integer-only JSON. Deterministic: equal values serialize to equal bytes.
- **`emit`** — the emission seam. `Target` trait + exhaustive walk + registry.
- **`scale`** — the closed design-token algebra. No inline pixels; every value is a `var()` reference.
- **`gen`** — generation pipeline: greenfield, brownfield, diffing.
- **`state`** — TEA (The Elm Architecture) for the Leptos GUI.

## Surfaces

Four surfaces, one kernel:

| Surface | Binary | When |
|---------|--------|------|
| Web GUI | `valoric-gui` | browser, Leptos CSR |
| TUI | `valoric-tui` | terminal, ratatui |
| CLI | `valoric-shell` | scripts, CI, batch |
| MCP | `valoric-mcp` | AI agents (Claude, Cursor, VS Code) |

## Quick start

### Web GUI

```bash
# Development (hot reload)
env -u NO_COLOR trunk serve --port 8080

# Production build → dist/
env -u NO_COLOR trunk build --release
```

Open http://127.0.0.1:8080 — sidebar, chat panel, document viewer, inspector,
history with structural diffing.

### Headless shell

```bash
cargo build --release --bin valoric-shell

# Generate HTML from a prompt
./target/release/valoric-shell generate "a todo app" -o out.html

# Generate IR as JSON
./target/release/valoric-shell generate "a shop" -o ir.json

# Emit an existing IR file
./target/release/valoric-shell emit ir.json -o rendered.html

# Inspect IR without rendering
./target/release/valoric-shell inspect "a dashboard"

# Diff two IR documents
./target/release/valoric-shell diff a.json b.json

# List registered emit targets
./target/release/valoric-shell registry
```

### Interactive TUI

```bash
cargo build --release --bin valoric-tui

# Interactive mode — prompt → IR → emit → preview, all in the terminal.
./target/release/valoric-tui

# One-shot mode — generate and print to stdout.
./target/release/valoric-tui --generate "a dashboard"
```

Keys: `Enter` generate · `Tab` cycle target · `Esc` navigate · `j/k` history ·
`i` insert · `s` save · `q` quit.

### MCP server

```bash
cargo build --release --bin valoric-mcp

# Run the server (speaks JSON-RPC 2.0 over stdio).
./target/release/valoric-mcp
```

Tools: `valoric_generate`, `valoric_emit`, `valoric_inspect`, `valoric_diff`,
`valoric_blank`, `valoric_registry`.

Wire it into any MCP client (Claude Desktop, Cursor, VS Code) with:

```json
{
  "mcpServers": {
    "valoric": {
      "command": "valoric-mcp",
      "args": []
    }
  }
}
```

## Distribution

### Web deployment

The `dist/` folder is a static site — deploy it anywhere:

```bash
# Build
env -u NO_COLOR trunk build --release

# dist/ now contains:
#   index.html
#   style-*.css
#   valoric-gui-*.js
#   valoric-gui-*_bg.wasm
```

Deploy `dist/` to Vercel, Netlify, Cloudflare Pages, S3+CloudFront, or any
static host. The WASM is ~357KB gzipped.

### Binary distribution

```bash
cargo build --release --bin valoric-shell
# → target/release/valoric-shell (648K standalone binary)
```

Copy the binary to a USB flash drive, `scp` it to a server, or `cargo install`
it. No runtime dependencies.

### Install via cargo

```bash
cargo install --path .
```

## Design system

Emitted HTML references only design tokens — no inline pixels:

```css
color: var(--semantic-text-primary);
font: var(--type-4);
padding: var(--space-between-groups);
border-radius: var(--radius-m);
```

A skin swap is a data change (different `var()` definitions), not a
find-and-replace across templates. The kernel ships four skins: clean,
professional, playful, editorial.

## Testing

```bash
cargo test --lib
```

24 tests cover: byte-parity invariants (integer saturation, canonical
determinism), arithmetic, λ application, sort stability, structural equality,
patching, fractional positions, style algebra, CSS var-only contract, and the
emit walk's exhaustiveness over every `NodeKind`.

## Performance

| Target | Size |
|--------|------|
| Release WASM (trunk) | ~335KB |
| Shell binary | ~744KB |
| TUI binary | ~755KB |
| MCP binary | ~739KB |
| Release profile | `opt-level = 'z'`, LTO, `panic = "abort"` |

## Roadmap

- [x] WebGPU / WGSL emit target
- [x] Blender geometry node export
- [x] three.js scene export
- [x] Unreal Engine blueprint bridge
- [x] React / Svelte / Vue targets
- [x] Interactive TUI (ratatui)
- [x] MCP server (JSON-RPC 2.0)
- [ ] Metal shader target
- [ ] Natural-language → IR via LLM
- [ ] Multi-document workspaces
- [ ] Real-time collaboration
- [ ] Plugin system for custom targets

## License

MIT
