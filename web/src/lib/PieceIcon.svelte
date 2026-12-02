<script lang="ts">
  import { pieceSvg } from "./pieceArt";
  import type { Color } from "./types";

  let { color, name, effects = [] }: { color: Color; name: string; effects?: string[] } = $props();

  const GLYPHS: Record<string, string> = {
    King: "♚",
    Queen: "♛",
    Rook: "♜",
    Bishop: "♝",
    Knight: "♞",
    Pawn: "♟",
  };
  const glyph = $derived(GLYPHS[name]);
</script>

<span class="piece {color}" title={name}>
  {#if glyph}
    <span class="glyph">{glyph}</span>
  {:else}
    <!-- Static markup from pieceArt.ts: the name only selects or seeds a drawing. -->
    <svg class="art" viewBox="0 0 45 45" aria-hidden="true">{@html pieceSvg(name)}</svg>
  {/if}
  {#if effects.includes("explosive")}<span class="badge">✸</span>{/if}
  {#if effects.includes("freezer")}<span class="badge">❄</span>{/if}
</span>

<style>
  .piece {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    user-select: none;
  }
  .glyph {
    font-size: 0.82em;
    line-height: 1;
  }
  .white .glyph {
    color: #fdfbf5;
    -webkit-text-stroke: 1.2px #2b2b2b;
  }
  .black .glyph {
    color: #1d1d1d;
  }
  .art {
    width: 84%;
    height: 84%;
    overflow: visible;
  }
  .white .art {
    --fill: #fdfbf5;
    --line: #2b2b2b;
    --detail: #2b2b2b;
  }
  .black .art {
    --fill: #1d1d1d;
    --line: #111;
    --detail: #ece5d6;
  }
  .art :global(.b) {
    fill: var(--fill);
    stroke: var(--line);
    stroke-width: 1.5;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .art :global(.d) {
    fill: none;
    stroke: var(--detail);
    stroke-width: 1.4;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .art :global(.f) {
    fill: var(--detail);
  }
  .art :global(.n) {
    fill: var(--fill);
  }
  .badge {
    position: absolute;
    top: 2%;
    right: 4%;
    font-size: 0.28em;
    color: #b8401f;
  }
</style>
