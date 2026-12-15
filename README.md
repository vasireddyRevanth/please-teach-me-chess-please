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

Not built yet: the GPUI shell, Stockfish actor, evaluation, and the explanation layer.

## Build and test

```sh
source "$HOME/.cargo/env"
cargo test -p chess-core
```

## Layout

- `crates/chess-core` — pure chess domain logic. No GPUI dependency.
- `docs/roadmap.md` — planned parts and review boundaries.

## Principles

- Chess reasoning stays outside the UI.
- No LLM is used as the source of chess truth.
- Every explanation will be a verifiable claim with evidence, or an explicit refusal.
