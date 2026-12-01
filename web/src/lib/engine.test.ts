// Integration tests: the real engine compiled to WebAssembly, loaded in Node.
// Needs `npm run wasm` first.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { Game, builtinVariants, catalogue, diagram, initSync } from "../wasm/fairy_engine_wasm.js";
import { pieceDescriptions, pieceLabels } from "./i18n";
import { buildCustomVariant } from "./setup";
import type { BoardView, PieceDef, Variant } from "./types";

beforeAll(() => {
  const bytes = readFileSync(new URL("../wasm/fairy_engine_wasm_bg.wasm", import.meta.url));
  initSync({ module: bytes });
});

describe("engine via wasm", () => {
  it("plays a classic game", () => {
    const classic = (builtinVariants() as Variant[])[0];
    const game = new Game(classic);
    expect(game.legalMoves()).toHaveLength(20);
    game.play("e2e4");
    const view = game.view() as BoardView;
    expect(view.side).toBe("black");
    expect(view.last_move).toBe("e2e4");
    expect(() => game.play("e2e4")).toThrow();
  });

  it("every catalogue piece has a French name and a diagram", () => {
    for (const p of catalogue() as PieceDef[]) {
      expect(Object.keys(pieceLabels.fr), p.name).toContain(p.name);
      expect(Object.keys(pieceDescriptions.fr), p.name).toContain(p.name);
      expect((diagram(p, 3) as unknown[]).length, p.name).toBeGreaterThan(0);
    }
  });

  it("accepts the custom variants built by the UI", () => {
    const all = catalogue() as PieceDef[];
    const classic = all.slice(0, 6);
    const extras = all.filter((p) => ["Amazon", "Bomber", "Medusa", "Grasshopper"].includes(p.name));
    for (const [w, h] of [[5, 5], [8, 8], [12, 10], [16, 16]]) {
      const v = buildCustomVariant("Custom", w, h, classic, extras);
      const game = new Game(v);
      expect(game.legalMoves().length, `${w}x${h}`).toBeGreaterThan(0);
      expect(game.computerMove(1)).toBeTruthy();
    }
  });
});
