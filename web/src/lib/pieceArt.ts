// SVG emblems for the fairy pieces, drawn on a 45x45 grid like the classic set.
//
// Every piece shares the same pedestal (plinth, stem, collar) and differs by
// its head, which evokes its name or its move. The markup uses three classes
// styled by `PieceIcon`: `b` (body: filled, outlined), `d` (detail stroke),
// `f` (detail fill) and `n` (body fill, no outline), so one drawing serves both
// colours.

const PEDESTAL =
  '<path class="b" d="M9 39.5h27v-1.6a2.4 2.4 0 0 0-2.4-2.4H11.4A2.4 2.4 0 0 0 9 37.9z"/>' +
  '<path class="b" d="M13.5 35.5c.9-3.4 2.3-6 4-8h10c1.7 2 3.1 4.6 4 8z"/>' +
  '<rect class="b" x="15" y="24.8" width="15" height="3.2" rx="1.6"/>';

const r = (n: number): number => Math.round(n * 100) / 100;

/** A closed star polygon with `points` tips, as a path `d` string. */
function starPath(cx: number, cy: number, outer: number, inner: number, points: number, turn = 0): string {
  const coords: string[] = [];
  for (let i = 0; i < points * 2; i++) {
    const radius = i % 2 === 0 ? outer : inner;
    const angle = turn + (Math.PI * i) / points - Math.PI / 2;
    coords.push(`${r(cx + radius * Math.cos(angle))} ${r(cy + radius * Math.sin(angle))}`);
  }
  return `M${coords.join("L")}z`;
}

/** The knight's horseshoe, worn by the pieces that include the knight's leap. */
const horseshoe = (cx: number, bottom: number, size = 3): string => {
  const inner = size * 0.5;
  const leg = size * 0.8;
  return (
    `<path class="f" d="M${r(cx - size)} ${bottom}v-${r(leg)}a${size} ${size} 0 0 1 ${2 * size} 0v${r(leg)}` +
    `h-${r(size - inner)}v-${r(leg)}a${inner} ${inner} 0 0 0-${2 * inner} 0v${r(leg)}z"/>` +
    `<circle class="n" cx="${r(cx - size * 0.75)}" cy="${r(bottom - leg)}" r=".42"/>` +
    `<circle class="n" cx="${r(cx + size * 0.75)}" cy="${r(bottom - leg)}" r=".42"/>`
  );
};

const piece = (head: string): string => PEDESTAL + head;

export const FAIRY_ART: Record<string, string> = {
  // Bishop's mitre + knight's horseshoe.
  Archbishop: piece(
    '<path class="b" d="M22.5 6.5c-4 3.5-7 8-7 12.5 0 3.3 1.7 5 2.6 5.8h8.8c.9-.8 2.6-2.5 2.6-5.8 0-4.5-3-9-7-12.5z"/>' +
      '<circle class="b" cx="22.5" cy="5.2" r="1.7"/>' +
      horseshoe(22.5, 21.2, 2.8),
  ),
  // Rook's battlements + knight's horseshoe.
  Chancellor: piece(
    '<path class="b" d="M15.5 24.8V12.5h3.2v3h2.2v-3h3.2v3h2.2v-3h3.2v12.3z"/>' +
      '<path class="d" d="M15.5 17.5h14"/>' +
      horseshoe(22.5, 23.4, 2.8),
  ),
  // Queen's coronet + knight's horseshoe.
  Amazon: piece(
    '<path class="b" d="M15 24.8 13 12.5l5 6.3 4.5-9 4.5 9 5-6.3-2 12.3z"/>' +
      '<circle class="b" cx="13" cy="11.5" r="1.7"/><circle class="b" cx="22.5" cy="8.6" r="1.7"/>' +
      '<circle class="b" cx="32" cy="11.5" r="1.7"/>' +
      horseshoe(22.5, 23.6, 2.5),
  ),
  // A dromedary: one hump, long neck.
  Camel: piece(
    '<path class="b" d="M15.5 24.8c-.3-5.6 1.4-10.6 5-10.8 3-.2 3.6 3.8 5.2 3.8 1.2 0 1.2-6.2 2.7-8.6.9-1.4 2.6-1.7 4-1l2.1 1.2c.9.5.6 1.8-.4 1.8l-2.5-.1c-1 2-1.6 8-1.6 13.7z"/>' +
      '<circle class="f" cx="31.2" cy="9.4" r=".8"/>',
  ),
  // A striped head with ears.
  Zebra: piece(
    '<path class="b" d="M17.5 11.5 16.6 7l3.8 2.6zM27.5 11.5l.9-4.5-3.8 2.6z"/>' +
      '<circle class="b" cx="22.5" cy="16.5" r="8.3"/>' +
      '<path class="d" stroke-width="1.7" d="M15.6 13.8c2.6 1 4.8.3 6.8-2.4M14.6 18.2c3.8 1.2 7.6-.6 10.4-5.4M16.4 22.4c3.8.4 7.8-2 10.8-7M21.6 24.6c2.8-.4 5.4-2.4 7-5.2"/>',
  ),
  // The dabbaba is a siege engine: a tower on wheels.
  Dabbaba: piece(
    '<path class="b" d="M17 22.5V11.2l5.5-4.4 5.5 4.4v11.3z"/>' +
      '<path class="d" d="M20.6 22.5v-4a1.9 1.9 0 0 1 3.8 0v4M22.5 11v3"/>' +
      '<circle class="b" cx="18.2" cy="23.2" r="2.4"/><circle class="b" cx="26.8" cy="23.2" r="2.4"/>' +
      '<circle class="f" cx="18.2" cy="23.2" r=".7"/><circle class="f" cx="26.8" cy="23.2" r=".7"/>',
  ),
  // Front view: big ears, tusks, trunk down to the collar.
  Elephant: piece(
    '<path class="b" d="M22.5 8.5c-3.2 0-5.4 2-6 4.4-1.6-1.6-4.6-1.4-4.6 1.8 0 3.4 2.4 5.6 5.4 5.8.6 1.2 1.6 2 2.7 2.6v1.7h5v-1.7c1.1-.6 2.1-1.4 2.7-2.6 3-.2 5.4-2.4 5.4-5.8 0-3.2-3-3.4-4.6-1.8-.6-2.4-2.8-4.4-6-4.4z"/>' +
      '<path class="d" d="M19.6 21.3c-.9 1-2.2 1.3-3.4.9M25.4 21.3c.9 1 2.2 1.3 3.4.9M16.5 13.2c.4 2 .4 4.2-.2 6.2M28.5 13.2c-.4 2-.4 4.2.2 6.2"/>' +
      '<circle class="f" cx="20.3" cy="15.4" r=".8"/><circle class="f" cx="24.7" cy="15.4" r=".8"/>',
  ),
  // A rider of the night: crescent moon and star.
  Nightrider: piece(
    '<path class="b" d="M24.5 7.4A8.8 8.8 0 1 0 24.5 24.6 10.6 10.6 0 0 1 24.5 7.4z"/>' +
      `<path class="b" d="${starPath(28.6, 14.8, 3.6, 1.5, 5)}"/>`,
  ),
  // A hopper in profile: long body, folded jumping leg, antenna.
  Grasshopper: piece(
    '<path class="b" d="M12.5 17.6c0-2.6 2.2-4.2 5-4.2h9.5c3.5 0 6.5 1.8 6.5 4.2s-3 4.2-6.5 4.2h-9.5c-2.8 0-5-1.6-5-4.2z"/>' +
      '<path class="d" d="M18.6 14v7.2"/>' +
      '<path class="b" d="m21 16.6 6.4-9.4c.5-.7 1.6-.5 1.8.3l4 16.3-1.7.4-3.6-13.7-5.4 7.3z"/>' +
      '<path class="b" fill="none" d="M14 14.4c-1.7-3-1.2-6.4 1.6-8.8M17.2 21.6l-1.4 3.2M21 21.8l.5 3"/>' +
      '<circle class="f" cx="15.3" cy="16.6" r=".9"/>',
  ),
  // A barrel aimed upwards on its wheel.
  Cannon: piece(
    '<g transform="rotate(-40 22.5 17)"><rect class="b" x="12.5" y="13.6" width="18" height="6.8" rx="2.2"/>' +
      '<rect class="b" x="29.5" y="12.4" width="3" height="9.2" rx="1"/><path class="d" d="M17 13.8v6.4"/></g>' +
      '<circle class="b" cx="19.5" cy="21" r="4.2"/>' +
      '<path class="d" d="M19.5 17.6v6.8M16.1 21h6.8"/>',
  ),
  // A gnu's head with its hooked horns.
  Wildebeest: piece(
    '<path class="b" d="M18.6 13.2c-3.6.4-6.2-1.4-7.2-5 1.8 1.8 4 2.4 6.6 2zM26.4 13.2c3.6.4 6.2-1.4 7.2-5-1.8 1.8-4 2.4-6.6 2z"/>' +
      '<path class="b" d="M18.2 11.4h8.6l.9 6.8-2.2 6.6h-6l-2.2-6.6z"/>' +
      '<path class="d" d="M20.6 22.8h.1M24.3 22.8h.1M22.5 14v5"/>' +
      '<circle class="f" cx="20.2" cy="15.2" r=".8"/><circle class="f" cx="24.8" cy="15.2" r=".8"/>',
  ),
  // One diagonal step: a diamond.
  Ferz: piece(
    '<path class="b" d="m22.5 7.5 8 8.6-8 8.7-8-8.7z"/>' +
      '<path class="d" stroke-width="1" d="M14.5 16.1h16M22.5 7.5l-3.2 8.6 3.2 8.7M22.5 7.5l3.2 8.6-3.2 8.7"/>',
  ),
  // One orthogonal step: a square-cut gem.
  Wazir: piece(
    '<rect class="b" x="15.5" y="10.6" width="14" height="14" rx="1.4"/>' +
      '<rect class="d" stroke-width="1" x="18.8" y="13.9" width="7.4" height="7.4"/>' +
      '<path class="d" stroke-width="1" d="m15.5 10.6 3.3 3.3m10.7-3.3-3.3 3.3m-10.7 10.7 3.3-3.3m10.7 3.3-3.3-3.3"/>' +
      '<circle class="b" cx="22.5" cy="8.6" r="1.7"/>',
  ),
  // A non-royal king: a soldier's helmet.
  Mann: piece(
    '<path class="b" d="M14.5 22.5c0-7 3.6-11 8-11s8 4 8 11z"/>' +
      '<rect class="b" x="12.2" y="21.6" width="20.6" height="3.4" rx="1.7"/>' +
      '<path class="d" d="M22.5 11.8v9.6"/><circle class="b" cx="22.5" cy="9.8" r="1.8"/>',
  ),
  // A horse head on the round token of xiangqi.
  "Xiangqi Horse": piece(
    '<path class="b" fill-rule="evenodd" d="M12.5 16a10 10 0 1 0 20 0 10 10 0 1 0-20 0zm1.8 0a8.2 8.2 0 1 0 16.4 0 8.2 8.2 0 1 0-16.4 0z"/>' +
      '<circle class="d" stroke-width=".6" cx="22.5" cy="16" r="9.1"/>' +
      '<path class="b" d="M18 24.8c.2-2.8 2-4.6 3.2-6.4-1.4.8-3 1.2-4.4 2-1.2.6-2.4-.2-2.6-1.2-.2-1.2.6-2 1.6-3 2.2-2.2 3.8-4.6 5.8-6.8l-.4-2.2 2 1.4c4.6.4 8 4.2 8 9.6v6.6z"/>' +
      '<circle class="f" cx="20.8" cy="12.6" r=".8"/>',
  ),
  // An explosive rook: a bomb with a lit fuse.
  Bomber: piece(
    '<circle class="b" cx="21.5" cy="17.6" r="7.2"/>' +
      '<rect class="b" x="24.2" y="8.6" width="4.4" height="3.6" rx=".8" transform="rotate(35 26.4 10.4)"/>' +
      '<path class="b" fill="none" d="M27.6 8.4c.6-1.8 2.2-2.6 3.8-2"/>' +
      `<path class="b" d="${starPath(32.4, 5.6, 2.6, 1, 6)}"/>` +
      '<path class="d" d="M17.4 14.6a5 5 0 0 1 3-2.4"/>',
  ),
  // A gorgon's head: a face crowned with snakes.
  Medusa: piece(
    '<path class="b" fill="none" stroke-width="1.8" stroke-linecap="round" d="M18.4 13.6c-2-1-1-3.2-3.2-4.4M20.6 12.2c-.4-2.2 1.4-3.2.4-5.6M24.4 12.2c.4-2.2-1.4-3.2-.4-5.6M26.6 13.6c2-1 1-3.2 3.2-4.4M17.4 16.6c-2.2.2-2.6-2-5-1.8M27.6 16.6c2.2.2 2.6-2 5-1.8"/>' +
      '<circle class="b" cx="22.5" cy="18.2" r="5.8"/>' +
      '<circle class="f" cx="20.4" cy="17.6" r=".85"/><circle class="f" cx="24.6" cy="17.6" r=".85"/>' +
      '<path class="d" d="M21 21.4h3"/>',
  ),
};

export function hasDedicatedArt(name: string): boolean {
  return Object.hasOwn(FAIRY_ART, name);
}

/** 32-bit FNV-1a, so that a chimera keeps the same sigil from one visit to the next. */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h;
}

/**
 * The emblem of a chimera without dedicated art: a star on the shared pedestal,
 * whose number of tips, depth, tilt and heart are drawn from its name.
 */
export function sigil(name: string): string {
  const h = hash(name);
  const points = 4 + (h % 5);
  const depth = [0.38, 0.5, 0.62][(h >>> 3) % 3];
  const tilt = (((h >>> 5) % 4) * Math.PI) / (4 * points);
  const heart = (h >>> 7) % 3;
  const cx = 22.5;
  const cy = 15.6;
  const outer = 9;
  const core = [
    `<circle class="d" stroke-width="1.2" cx="${cx}" cy="${cy}" r="2.4"/>`,
    `<circle class="f" cx="${cx}" cy="${cy}" r="1.6"/>`,
    `<path class="d" stroke-width="1.2" d="${starPath(cx, cy, 3.2, 1.4, points, tilt + Math.PI / points)}"/>`,
  ][heart];
  return piece(`<path class="b" stroke-linejoin="round" d="${starPath(cx, cy, outer, outer * depth, points, tilt)}"/>` + core);
}

/** Inner SVG markup (viewBox 0 0 45 45) for a fairy piece or a chimera. */
export function pieceSvg(name: string): string {
  return hasDedicatedArt(name) ? FAIRY_ART[name] : sigil(name);
}
