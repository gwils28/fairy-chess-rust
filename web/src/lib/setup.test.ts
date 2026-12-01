import { describe, expect, it } from "vitest";
import { assignSymbols, backRank, buildCustomVariant, buildSetup } from "./setup";
import type { PieceDef } from "./types";

const def = (symbol: string, name: string, extra: Partial<PieceDef> = {}): PieceDef => ({
  symbol,
  name,
  betza: "W",
  value: 100,
  royal: false,
  castling: "none",
  promotes: false,
  effects: [],
  description: "",
  ...extra,
});

describe("backRank", () => {
  it("reproduces the classic back rank on 8 files", () => {
    expect(backRank(8, [])).toEqual(["R", "N", "B", "Q", "K", "B", "N", "R"]);
  });

  it("places extra pieces next to the queen and king", () => {
    expect(backRank(10, ["A", "C"])).toEqual(["R", "N", "B", "A", "Q", "K", "C", "B", "N", "R"]);
  });

  it("drops extras then minor pieces on narrow boards, keeping rooks", () => {
    const rank = backRank(5, ["A"]);
    expect(rank).toHaveLength(5);
    expect(rank[0]).toBe("R");
    expect(rank[4]).toBe("R");
    expect(rank).toContain("K");
  });

  it("pads wide boards with empty squares", () => {
    const rank = backRank(12, []);
    expect(rank).toHaveLength(12);
    expect(rank.filter((s) => s === null)).toHaveLength(4);
  });
});

describe("buildSetup", () => {
  it("builds the classic FEN", () => {
    expect(buildSetup(8, 8, backRank(8, []))).toBe(
      "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    );
  });

  it("encodes empty runs and two-digit widths", () => {
    expect(buildSetup(10, 6, ["R", null, null, null, "K", null, null, null, null, "R"])).toBe(
      "r3k4r/pppppppppp/10/10/PPPPPPPPPP/R3K4R w KQkq - 0 1",
    );
  });
});

describe("assignSymbols", () => {
  it("keeps the first symbol and renames later duplicates", () => {
    const out = assignSymbols([def("K", "King"), def("A", "Amazon"), def("A", "Archer")]);
    expect(out.map((d) => d.symbol)).toEqual(["K", "A", "B"]);
    const symbols = new Set(out.map((d) => d.symbol));
    expect(symbols.size).toBe(3);
  });

  it("prefers the first letter of the name when it is free", () => {
    const out = assignSymbols([def("A", "Amazon"), def("A", "Zealot")]);
    expect(out[1].symbol).toBe("Z");
  });
});

describe("buildCustomVariant", () => {
  const classic = [
    def("K", "King", { royal: true, castling: "king" }),
    def("Q", "Queen"),
    def("R", "Rook", { castling: "partner" }),
    def("B", "Bishop"),
    def("N", "Knight"),
    def("P", "Pawn", { promotes: true }),
  ];

  it("puts extras on the back rank and offers them as promotions", () => {
    const v = buildCustomVariant("Test", 10, 10, classic, [def("Q", "Wizard")]);
    expect(v.pieces).toHaveLength(7);
    const wizard = v.pieces[6];
    expect(wizard.symbol).not.toBe("Q");
    expect(v.setup.split("/")[9]).toContain(wizard.symbol);
    expect(v.promotion).toContain(wizard.symbol);
    expect(v.promotion).not.toContain("K");
    expect(v.promotion).not.toContain("P");
  });
});
