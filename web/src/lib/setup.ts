// Builds custom variants: board size, extra pieces, generated setup.

import type { PieceDef, Variant } from "./types";

/**
 * A back rank for `width` files: rooks, knights and bishops from the edges,
 * then the extra pieces, then queen and king in the middle. On narrow boards
 * extras are dropped first, then bishops and knights; rooks always stay.
 * Wide boards are padded with empty squares (`null`) next to the royals.
 */
export function backRank(width: number, extras: string[]): (string | null)[] {
  const pairs = ["R", "N", "B"];
  const middle = [...extras];
  const need = () => 2 + 2 * pairs.length + middle.length;
  while (need() > width && middle.length > 0) middle.pop();
  while (need() > width && pairs.length > 1) pairs.pop();
  const half = Math.ceil(middle.length / 2);
  const padding = width - need();
  const padLeft = Math.floor(padding / 2);
  return [
    ...pairs,
    ...middle.slice(0, half),
    ...Array<null>(padLeft).fill(null),
    "Q",
    "K",
    ...Array<null>(padding - padLeft).fill(null),
    ...middle.slice(half),
    ...[...pairs].reverse(),
  ];
}

function encodeRow(row: (string | null)[]): string {
  let out = "";
  let empty = 0;
  for (const cell of row) {
    if (cell === null) {
      empty++;
      continue;
    }
    if (empty > 0) out += empty;
    empty = 0;
    out += cell;
  }
  return empty > 0 ? out + empty : out;
}

/** Generalised FEN: mirrored back ranks, a pawn rank each, empty middle. */
export function buildSetup(width: number, height: number, rank: (string | null)[]): string {
  const white = encodeRow(rank);
  const black = encodeRow(rank.map((c) => (c === null ? null : c.toLowerCase())));
  const rows = [black, "p".repeat(width)];
  for (let i = 0; i < height - 4; i++) rows.push(String(width));
  rows.push("P".repeat(width), white);
  let rights = "";
  if (rank.includes("K")) {
    if (rank[width - 1] === "R") rights += "K";
    if (rank[0] === "R") rights += "Q";
  }
  const castling = rights === "" ? "-" : rights + rights.toLowerCase();
  return `${rows.join("/")} w ${castling} - 0 1`;
}

const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/** Symbols must be unique within a variant: later duplicates get a free letter. */
export function assignSymbols(defs: PieceDef[]): PieceDef[] {
  const used = new Set<string>();
  return defs.map((d) => {
    let symbol = d.symbol.toUpperCase();
    if (used.has(symbol)) {
      const initial = d.name.charAt(0).toUpperCase();
      const free = [initial, ...LETTERS].find((c) => LETTERS.includes(c) && !used.has(c));
      if (!free) throw new Error("a variant supports at most 26 piece types");
      symbol = free;
    }
    used.add(symbol);
    return { ...d, symbol };
  });
}

/** A variant from the classic pieces plus extras, with a generated setup. */
export function buildCustomVariant(
  name: string,
  width: number,
  height: number,
  base: PieceDef[],
  extras: PieceDef[],
): Variant {
  const pieces = assignSymbols([...base, ...extras]);
  const extraSymbols = pieces.slice(base.length).map((p) => p.symbol);
  const setup = buildSetup(width, height, backRank(width, extraSymbols));
  const promotion = pieces.filter((p) => !p.royal && !p.promotes).map((p) => p.symbol);
  return { name, width, height, pieces, setup, promotion };
}
