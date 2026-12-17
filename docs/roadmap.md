# Roadmap

Each part ends at a reviewable commit.

## Part 1 — core (done)

- Cargo workspace and Rust toolchain pin.
- `chess-core` PGN parser and variation-preserving move tree.
- Legal moves, SAN, FEN and position history per node.
- Branching API for user-explored moves.
- Unit tests for parsing, variations, FEN starts, errors and branching.

## Part 2 — GPUI shell (done)

- Native GPUI window with an embedded piece set.
- Click-to-move board with legal-target markers and selection.
- Keyboard navigation, board flip and PGN loading from file or clipboard.
- Mainline move list, child-continuation buttons, status and FEN.
- Variation-aware navigation and branch creation through the core tree.

## Part 3 — engine actor (done)

- Stockfish child process over UCI.
- Streaming eval/PV, MultiPV, cancellation and latest-request-wins scheduling.
- Eval bar and engine-line panel.

## Part 4 — game review (next)

- Per-move CPL/accuracy and move classifications.
- Best alternatives, evaluation graph and game summary.
- Analysis columns in the move list.

## Part 5 — explanation layer

- Board facts, attacks, motifs, weak squares and pawn structure.
- Threat/parry probes and alternative comparison.
- Claim objects with confidence, verification and refusal.

## Part 6 — visual analysis and knowledge

- Move/PV arrows, positional heatmap and hover preview boards.
- Opening explorer, highlight rules and annotations.
- Notes and PV plan visualization.

## Part 7 — plans and teaching

- Deep top-k PV analysis and short-plan extraction.
- Curated concept/plan knowledge base.
- Tablebases and adaptive explanations.

Library management and player statistics are deferred for the teaching-first scope.
Browser/WASM is deferred. The core remains UI-agnostic so it can be targeted later.
