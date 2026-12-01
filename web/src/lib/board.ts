// Board geometry and move-string helpers. Squares are `a1`..`p16`.

export interface Coords {
  file: number;
  rank: number;
}

export function squareName(file: number, rank: number): string {
  return String.fromCharCode(97 + file) + (rank + 1);
}

export function parseSquare(square: string): Coords {
  return { file: square.charCodeAt(0) - 97, rank: Number(square.slice(1)) - 1 };
}

/** a1 is dark, as on a real board. */
export function isLight(file: number, rank: number): boolean {
  return (file + rank) % 2 === 1;
}

/** Square names row by row, top row first, as seen by White (or Black if flipped). */
export function grid(width: number, height: number, flipped: boolean): string[][] {
  const rows: string[][] = [];
  for (let r = 0; r < height; r++) {
    const rank = flipped ? r : height - 1 - r;
    const row: string[] = [];
    for (let f = 0; f < width; f++) {
      row.push(squareName(flipped ? width - 1 - f : f, rank));
    }
    rows.push(row);
  }
  return rows;
}

const MOVE = /^([a-p]\d{1,2})([a-p]\d{1,2})([a-z]?)$/;

export function parseMove(move: string): { from: string; to: string; promotion: string } {
  const m = MOVE.exec(move);
  if (!m) throw new Error(`invalid move string: ${move}`);
  return { from: m[1], to: m[2], promotion: m[3] };
}

export function targetsFrom(legal: string[], from: string): string[] {
  const out = new Set<string>();
  for (const mv of legal) {
    const m = parseMove(mv);
    if (m.from === from) out.add(m.to);
  }
  return [...out];
}

export function promotionOptions(legal: string[], from: string, to: string): string[] {
  return legal
    .map(parseMove)
    .filter((m) => m.from === from && m.to === to && m.promotion !== "")
    .map((m) => m.promotion);
}
