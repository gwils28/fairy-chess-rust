import { describe, expect, it } from "vitest";
import { labels, pieceName, translate } from "./i18n";

describe("i18n", () => {
  it("has the same keys in French and English", () => {
    expect(Object.keys(labels.fr).sort()).toEqual(Object.keys(labels.en).sort());
  });

  it("translates and interpolates", () => {
    expect(translate("fr", "status.checkmate", { winner: "Blancs" })).toContain("Blancs");
    expect(translate("en", "tab.play")).toBe("Play");
  });

  it("returns the key when a label is missing", () => {
    expect(translate("en", "no.such.key")).toBe("no.such.key");
  });

  it("translates piece names and falls back to the engine name", () => {
    expect(pieceName("fr", "Knight")).toBe("Cavalier");
    expect(pieceName("en", "Knight")).toBe("Knight");
    expect(pieceName("fr", "My chimera")).toBe("My chimera");
  });
});
