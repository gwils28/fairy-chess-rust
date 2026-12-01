# Fairy Chess

Web app for chess and fairy chess. Rules engine in Rust (`crates/engine`),
exposed to the browser through WebAssembly (`crates/engine-wasm`), UI in
Svelte + TypeScript (`web/`). The spec and the decisions are in `docs/SPEC.md`.

## Commands

- Engine tests: `cargo test --workspace` (perft depth 4 is `#[ignore]`: `cargo test --release -- --ignored`)
- Lint: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings`
- WASM build: `cd web && npm run wasm` (needs `wasm-pack` and the `wasm32-unknown-unknown` target)
- Front: `cd web && npm test` (Vitest), `npm run dev`, `npm run build`
- Everything: `make check`

## How we work

- TDD: write the failing test, run it and see it fail, then the minimum code.
  For rules, a perft count or a concrete position is the best spec.
- The engine stays pure: no I/O, no randomness without a seed, no `wasm-bindgen`
  outside `engine-wasm`.
- Code, comments, commits and tests in English; the UI goes through the label
  dictionary in `web/src/lib/i18n.ts` (French and English), never hard-coded text.
- Conventional Commits, one topic per commit, no co-author line.
- Never use the em dash character anywhere.

## Pitfalls

- Ranks go up to 16: a square is 2 or 3 characters (`a10`), never parse by fixed width.
- Black moves are the mirrored Betza vectors (`dy` flipped), left/right included.
- `freezer` changes attack detection too: a frozen piece does not give check.

## Compaction

On compaction, keep: the files changed, the test commands, the open TODOs and
the rules decisions taken in conversation.

End every final summary of a work session with the line "Tests: <command run> -> <result>".
