# Fairy Chess

[Version française](README.fr.md)

A web app to play chess and fairy chess: the classic game, exotic pieces from
the fairy chess literature, chimeric pieces of your own design with new moves
and effects, and boards from 5x5 to 16x16.

- **Rules engine** in Rust (`crates/engine`): Betza notation, legal move
  generation, castling, en passant and promotion generalised to any board,
  piece effects, alpha-beta computer opponent. Validated by perft counts.
- **WebAssembly** bindings (`crates/engine-wasm`): the engine runs in the browser.
- **Front-end** in Svelte 5 + TypeScript (`web/`), in French and English.

## Features

| Tab | What it does |
|---|---|
| Play | Classic, Capablanca (10x8) or a custom game: board size, extra pieces; two players or against the computer |
| Inventory | 23 pieces (Amazon, Nightrider, Grasshopper, Cannon, Xiangqi Horse...) with their movement diagram |
| Laboratory | Design a chimera: Betza move + effects (`explosive`, `freezer`), live preview, saved in the browser |

## Getting started

Requirements: Rust (stable) with the `wasm32-unknown-unknown` target,
[`wasm-pack`](https://rustwasm.github.io/wasm-pack/), Node 24.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd web && npm install && cd ..
make dev        # builds the engine to WebAssembly and starts Vite
make check      # lint, Rust tests, wasm build, Vitest, production build
make perft      # deep perft counts (release mode)
```

## Defining a piece

Moves use [Betza notation](https://www.gnu.org/software/xboard/Betza.html):
`N` knight, `NN` nightrider, `QN` amazon, `fmWfceFifmnD` pawn, `mRcpR` cannon,
`gQ` grasshopper. Effects are rule changes written in Rust and selected by name.
See [docs/SPEC.md](docs/SPEC.md) for the exact semantics and the roadmap.

## How it is built

Test-driven: each rule starts as a failing test (perft counts, positions,
Vitest specs), then the minimum code to make it pass. The repository includes
the Claude Code setup used during development (`CLAUDE.md`, `.claude/`).

## License

MIT
