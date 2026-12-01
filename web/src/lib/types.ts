// Mirrors of the Rust types serialised by `fairy-engine-wasm`.

export type Color = "white" | "black";
export type Effect = "explosive" | "freezer";
export type CastlingRole = "none" | "king" | "partner";
export type CellKind = "both" | "move" | "capture" | "initial" | "hop";

export const EFFECTS: Effect[] = ["explosive", "freezer"];

export interface PieceDef {
  symbol: string;
  name: string;
  betza: string;
  value: number;
  royal: boolean;
  castling: CastlingRole;
  promotes: boolean;
  effects: Effect[];
  description: string;
}

export interface Variant {
  name: string;
  width: number;
  height: number;
  pieces: PieceDef[];
  setup: string;
  promotion: string[];
}

export interface CellView {
  square: string;
  symbol: string;
  color: Color;
  name: string;
  royal: boolean;
}

export type Status = { kind: "ongoing" } | { kind: "checkmate"; winner: Color } | { kind: "stalemate" };

export interface BoardView {
  width: number;
  height: number;
  side: Color;
  check: boolean;
  status: Status;
  fen: string;
  last_move: string | null;
  cells: CellView[];
}

export interface DiagramCell {
  dx: number;
  dy: number;
  kind: CellKind;
}
