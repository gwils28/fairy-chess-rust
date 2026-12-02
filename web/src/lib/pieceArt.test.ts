import { describe, expect, it } from "vitest";
import { FAIRY_ART, hasDedicatedArt, pieceSvg, sigil } from "./pieceArt";

const FAIRY = [
  "Archbishop",
  "Chancellor",
  "Amazon",
  "Camel",
  "Zebra",
  "Dabbaba",
  "Elephant",
  "Nightrider",
  "Grasshopper",
  "Cannon",
  "Wildebeest",
  "Ferz",
  "Wazir",
  "Mann",
  "Xiangqi Horse",
  "Bomber",
  "Medusa",
];

describe("fairy piece art", () => {
  it("draws every catalogue fairy piece with its own emblem", () => {
    for (const name of FAIRY) expect(hasDedicatedArt(name), name).toBe(true);
  });

  it("gives each fairy piece a different drawing", () => {
    const drawings = new Set(FAIRY.map((name) => FAIRY_ART[name]));
    expect(drawings.size).toBe(FAIRY.length);
  });

  it("never falls back to a letter", () => {
    for (const name of [...FAIRY, "My Chimera"]) expect(pieceSvg(name)).not.toContain("<text");
  });

  it("uses the dedicated art when there is one", () => {
    expect(pieceSvg("Camel")).toBe(FAIRY_ART.Camel);
  });
});

describe("chimera sigils", () => {
  it("are deterministic", () => {
    expect(sigil("Dragon")).toBe(sigil("Dragon"));
    expect(pieceSvg("Dragon")).toBe(sigil("Dragon"));
  });

  it("differ from one name to another", () => {
    const names = ["Dragon", "Unicorn", "Phoenix", "Griffin", "Wyvern", "Basilisk"];
    expect(new Set(names.map(sigil)).size).toBe(names.length);
  });
});
