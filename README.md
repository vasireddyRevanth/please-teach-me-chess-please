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

Not built yet: Stockfish analysis, evaluation display, and the explanation layer.

Promotion currently defaults to a queen; a promotion picker is planned.

## Run

```sh
source "$HOME/.cargo/env"
cargo run -p chess-app -- assets/sample.pgn
```

Omit the path to start from the initial position. Copy a PGN and use **Paste PGN** to load it.

## Build and test

```sh
cargo test --workspace
```

## Layout

- `crates/chess-core` — pure chess domain logic. No GPUI dependency.
- `crates/chess-app` — GPUI board, navigation and PGN loading.
- `assets/sample.pgn` — short game for trying the shell.
- `docs/roadmap.md` — planned parts and review boundaries.

## Principles

- Chess reasoning stays outside the UI.
- Every explanation will be a verifiable claim with evidence, or an explicit refusal.
