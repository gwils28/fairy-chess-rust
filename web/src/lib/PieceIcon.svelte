<script lang="ts">
  import type { Color } from "./types";

  let { symbol, color, name, effects = [] }: { symbol: string; color: Color; name: string; effects?: string[] } =
    $props();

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
    <span class="token">{symbol.toUpperCase()}</span>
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
  .token {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 72%;
    height: 72%;
    border-radius: 50%;
    font-size: 0.42em;
    font-weight: 700;
    font-family: system-ui, sans-serif;
    border: 2px solid #2b2b2b;
  }
  .white .token {
    background: radial-gradient(circle at 35% 30%, #fff, #e4dccb);
    color: #2b2b2b;
  }
  .black .token {
    background: radial-gradient(circle at 35% 30%, #5b4a6e, #231a2e);
    color: #f4eefc;
    border-color: #111;
  }
  .badge {
    position: absolute;
    top: 2%;
    right: 4%;
    font-size: 0.28em;
    color: #b8401f;
  }
</style>
