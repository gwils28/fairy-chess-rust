# Fairy Chess: specification

Status: v0.1, written after the scoping interview of 2026-12-01.

## Goal

A web app to play chess and fairy chess: the classic game, variants with
exotic pieces (existing ones from the fairy chess literature), chimeric pieces
designed by the player (new moves and new effects), and boards of any size.

## Decisions

| Topic | Decision | Why |
|---|---|---|
| Rules engine | Pure Rust crate `fairy-engine`, no I/O | One source of truth, testable, reusable by a future server |
| Runtime | Compiled to WebAssembly, runs in the browser | Playable offline, no infra for v1 |
| Online play | Later: an Axum server reusing the same crate | Not needed to validate the game design |
| Piece moves | Betza notation | Standard of the fairy chess community, covers most known pieces |
| Piece effects | Rust behaviours selected by name (`effects: ["explosive"]`) | Effects change the rules, a notation is not enough |
| Front-end | Svelte 5 + Vite + TypeScript | Light, reactive, little UI code for an interactive board |
| Method | TDD: a failing test first, then the minimum code | Rules engines are full of edge cases; perft counts are the reference |

## Scope of v1

1. **Classic chess**, complete: castling, en passant, promotion, check,
   checkmate, stalemate. Validated by perft counts on reference positions.
2. **Variable board**: width and height from 5 to 16.
3. **Betza engine**: atoms `W F D N A H C Z G`, shortcuts `K R B Q`, riders
   (`WW`, `NN`, `W3`), modifiers `m c f b l r v s i e n p g`.
4. **Piece inventory**: a catalogue of known fairy pieces (Amazon, Archbishop,
   Chancellor, Camel, Zebra, Nightrider, Grasshopper, Cannon, Wildebeest...)
   with name, Betza, value and a movement diagram computed by the engine.
5. **Effects**: an effect framework with first effects:
   - `explosive`: when this piece captures, it explodes: the capturer and every
     non-royal piece on the 8 adjacent squares are removed.
   - `freezer`: enemy pieces adjacent to it cannot move (and do not give check).
6. **Chimera editor**: compose a piece from a Betza string and effects,
   preview its diagram, put it in a custom setup.
7. **Built-in variants**: Classic, Capablanca (10x8), and a custom game
   (size + pieces + setup).
8. **Opponent**: local two-player (hot seat) and a simple computer opponent
   (alpha-beta on material).

## Out of scope for v1

Online multiplayer, accounts, time controls, 50-move rule and threefold
repetition (planned for v2), a full XBetza implementation.

## Rules conventions for generalised boards

- Files are `a..p`, ranks `1..16`. A square is written `a1`, `p16`.
- A move is written `from` + `to` (+ promotion symbol): `e2e4`, `a10a11`, `e7e8q`.
- Castling: the royal piece moves to file `c` (queen side) or to the
  second-to-last file (king side, `g` on 8 files, `i` on 10), the partner
  lands on the adjacent inner square. Neither piece may have moved, the squares
  between them must be empty and the royal piece may not be in check, pass
  through or land on an attacked square.
- Pawn-like pieces (`promotes: true`) promote on the last rank to one of the
  variant's promotion choices.
- En passant: a move from an `i` (initial) move-only atom covering more than
  one step leaves the squares it passed over as en passant targets for one
  turn; an `e` capture can land there and removes the piece that moved.

## Betza direction semantics (as implemented)

For a move vector `(dx, dy)` seen from White (`dy > 0` is forward):

- `f`, `b`, `l`, `r`: forward, backward, left, right component.
- `v`: vertical (`|dy| > |dx|`, or `dx == 0`), `s`: sideways (`|dx| > |dy|`, or `dy == 0`).
- A pair of letters is an intersection: `fl` = forward and left, `ff` = forward
  and vertical (narrow), `fs` = forward and sideways (wide).
- Several letters or pairs are a union: `fbW` = `vW`.
- Black pieces use the mirrored vectors.

## Roadmap

- v0.2: 50-move rule, threefold repetition, computer search in a Web Worker,
  a positional evaluation, end-to-end tests with Playwright.
- v0.3: more effects (teleport, shield, contagion), editable setups (drag pieces
  onto the board), import/export of variants as JSON.
- v1.0: Axum server reusing `fairy-engine` for online games.
