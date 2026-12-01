import { describe, expect, it } from "vitest";
import { loadChimeras, removeChimera, upsertChimera } from "./chimeras";
import type { PieceDef } from "./types";

class MemoryStorage {
  data = new Map<string, string>();
  getItem(k: string) {
    return this.data.get(k) ?? null;
  }
  setItem(k: string, v: string) {
    this.data.set(k, v);
  }
}

const chimera = (name: string, betza = "WN"): PieceDef => ({
  symbol: name[0],
  name,
  betza,
  value: 400,
  royal: false,
  castling: "none",
  promotes: false,
  effects: ["freezer"],
  description: "",
});

describe("chimeras storage", () => {
  it("starts empty and survives corrupted data", () => {
    const s = new MemoryStorage();
    expect(loadChimeras(s)).toEqual([]);
    s.setItem("fairy-chess.chimeras", "{not json");
    expect(loadChimeras(s)).toEqual([]);
  });

  it("adds, replaces by name and removes", () => {
    const s = new MemoryStorage();
    upsertChimera(s, chimera("Hydra"));
    upsertChimera(s, chimera("Golem"));
    upsertChimera(s, chimera("Hydra", "QN"));
    const all = loadChimeras(s);
    expect(all.map((c) => c.name)).toEqual(["Hydra", "Golem"]);
    expect(all[0].betza).toBe("QN");
    removeChimera(s, "Hydra");
    expect(loadChimeras(s).map((c) => c.name)).toEqual(["Golem"]);
  });
});
