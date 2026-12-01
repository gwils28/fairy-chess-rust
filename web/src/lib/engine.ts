// Loads the WebAssembly engine once and re-exports its API with TS types.

import init, * as wasm from "../wasm/fairy_engine_wasm.js";
import type { BoardView, DiagramCell, PieceDef, Variant } from "./types";

let ready: Promise<unknown> | null = null;

export function loadEngine(): Promise<unknown> {
  ready ??= init();
  return ready;
}

export const catalogue = (): PieceDef[] => wasm.catalogue();
export const builtinVariants = (): Variant[] => wasm.builtinVariants();
export const diagram = (piece: PieceDef, radius: number): DiagramCell[] => wasm.diagram(piece, radius);

export class Game {
  private inner: wasm.Game;
  constructor(variant: Variant) {
    this.inner = new wasm.Game(variant);
  }
  view = (): BoardView => this.inner.view();
  legalMoves = (): string[] => this.inner.legalMoves();
  play = (move: string): void => this.inner.play(move);
  undo = (): boolean => this.inner.undo();
  computerMove = (depth: number): string | undefined => this.inner.computerMove(depth);
  free = (): void => this.inner.free();
}
