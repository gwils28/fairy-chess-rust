// Chimeras designed in the laboratory, kept in the browser's localStorage.

import type { PieceDef } from "./types";

const KEY = "fairy-chess.chimeras";

export type KeyValueStorage = Pick<Storage, "getItem" | "setItem">;

export function loadChimeras(storage: KeyValueStorage): PieceDef[] {
  try {
    const parsed: unknown = JSON.parse(storage.getItem(KEY) ?? "[]");
    return Array.isArray(parsed) ? (parsed as PieceDef[]) : [];
  } catch {
    return [];
  }
}

function save(storage: KeyValueStorage, list: PieceDef[]): PieceDef[] {
  storage.setItem(KEY, JSON.stringify(list));
  return list;
}

/** Adds a chimera, or replaces the one with the same name. */
export function upsertChimera(storage: KeyValueStorage, def: PieceDef): PieceDef[] {
  const list = loadChimeras(storage);
  const i = list.findIndex((c) => c.name === def.name);
  if (i >= 0) list[i] = def;
  else list.push(def);
  return save(storage, list);
}

export function removeChimera(storage: KeyValueStorage, name: string): PieceDef[] {
  return save(
    storage,
    loadChimeras(storage).filter((c) => c.name !== name),
  );
}
