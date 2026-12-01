import { describe, expect, it } from "vitest";
import { grid, isLight, parseMove, parseSquare, promotionOptions, squareName, targetsFrom } from "./board";

describe("squares", () => {
  it("names and parses squares up to 16x16", () => {
    expect(squareName(0, 0)).toBe("a1");
    expect(squareName(15, 15)).toBe("p16");
    expect(parseSquare("j10")).toEqual({ file: 9, rank: 9 });
  });

  it("colours a1 dark like a real board", () => {
    expect(isLight(0, 0)).toBe(false);
    expect(isLight(1, 0)).toBe(true);
  });

  it("lays out rows from the top, flipped for Black", () => {
    expect(grid(3, 2, false)).toEqual([
      ["a2", "b2", "c2"],
      ["a1", "b1", "c1"],
    ]);
    expect(grid(3, 2, true)).toEqual([
      ["c1", "b1", "a1"],
      ["c2", "b2", "a2"],
    ]);
  });
});

describe("moves", () => {
  const legal = ["e2e4", "e2e3", "a10a11", "a7a8q", "a7a8n", "b7a8q", "b7a8n"];

  it("splits move strings with two-digit ranks", () => {
    expect(parseMove("a10a11")).toEqual({ from: "a10", to: "a11", promotion: "" });
    expect(parseMove("a7a8q")).toEqual({ from: "a7", to: "a8", promotion: "q" });
  });

  it("lists unique destinations from a square", () => {
    expect(targetsFrom(legal, "e2").sort()).toEqual(["e3", "e4"]);
    expect(targetsFrom(legal, "a7")).toEqual(["a8"]);
    expect(targetsFrom(legal, "a1")).toEqual([]);
  });

  it("lists promotion choices for a move", () => {
    expect(promotionOptions(legal, "a7", "a8")).toEqual(["q", "n"]);
    expect(promotionOptions(legal, "e2", "e4")).toEqual([]);
  });
});
