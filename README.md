# Chess Thing

A local chess analysis and teaching tool: engine-backed move explanations, not raw evaluation lines.
Built in Rust with GPUI, Stockfish and shakmaty.

## Status

**Part 1 — the UI-agnostic core.**

Implemented:

- PGN import into a variation-preserving game tree.
- Legal move validation, SAN, FEN and full move history for every node.
- Branch creation for exploring alternative moves, with node reuse for identical moves.
- FEN starting positions and PGN headers.

**Part 2 — GPUI shell.**

Implemented:

- Native board with click-to-move, legal-target markers and selection.
- Keyboard navigation (`Left`, `Right`, `Home`), board flip (`F`).
- PGN loading from a file argument or the clipboard, with error reporting.
- Mainline move list, child-continuation buttons and position status.

**Part 3 — live engine analysis.**

Implemented:

- Native Stockfish process managed through a UCI actor.
- Streaming MultiPV analysis, latest-request-wins cancellation and stale-result filtering.
- Evaluation bar, depth display and engine-line panel.
- Engine detection via `CHESS_ENGINE`, `engines/stockfish`, or `stockfish` on `PATH`.

Not built yet: game review, the explanation layer, visual analysis, and knowledge features. Library management and player statistics are deferred for the teaching-first scope.

Promotion currently defaults to a queen; a promotion picker is planned.

## Run

```sh
source "$HOME/.cargo/env"
cargo run -p chess-app -- assets/sample.pgn
```

Omit the path to start from the initial position. Copy a PGN and use **Paste PGN** to load it.

## Engine

Stockfish is required for live analysis. Install a Linux x86-64 build with:

```sh
./scripts/fetch-stockfish.sh
```

The app checks `CHESS_ENGINE`, then `engines/stockfish`, then `stockfish` on `PATH`. The Stockfish integration test is opt-in:

```sh
cargo test -p chess-engine -- --ignored
```

## Build and test

```sh
cargo test --workspace
```

## No window?

GPUI starts headless when neither `DISPLAY` nor `WAYLAND_DISPLAY` is set, so the process can run without showing anything. Check the shell that launches the app:

```sh
echo "DISPLAY=$DISPLAY WAYLAND_DISPLAY=$WAYLAND_DISPLAY GPUI_HEADLESS=$GPUI_HEADLESS"
```

Run it from a terminal inside the desktop session, or set the display variables there. The app now exits with an explanatory message when it would otherwise start headless.

## Layout

- `crates/chess-core` — pure chess domain logic. No GPUI dependency.
- `crates/chess-engine` — UCI process actor and analysis-line parsing.
- `crates/chess-app` — GPUI board, navigation, PGN loading and analysis display.
- `assets/sample.pgn` — short game for trying the shell.
- `docs/roadmap.md` — planned parts and review boundaries.

## Principles

- Chess reasoning stays outside the UI.
- Every explanation will be a verifiable claim with evidence, or an explicit refusal.
