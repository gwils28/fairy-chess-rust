// Reactive UI language. Components call `t()` and `pn()`, which re-render on change.

import { translate, pieceDescription, pieceName, type Lang } from "./i18n";

export const ui = $state({ lang: "fr" as Lang });

export function t(key: string, params: Record<string, string> = {}): string {
  return translate(ui.lang, key, params);
}

export function pn(name: string): string {
  return pieceName(ui.lang, name);
}

export function pd(name: string, fallback: string): string {
  return pieceDescription(ui.lang, name, fallback);
}
