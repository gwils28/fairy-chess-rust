<script lang="ts">
  import { grid, isLight, parseMove, parseSquare, promotionOptions, targetsFrom } from "./board";
  import PieceIcon from "./PieceIcon.svelte";
  import { t, pn } from "./ui.svelte";
  import type { BoardView, PieceDef } from "./types";

  let {
    view,
    legal,
    pieces,
    flipped = false,
    disabled = false,
    onmove,
  }: {
    view: BoardView;
    legal: string[];
    pieces: PieceDef[];
    flipped?: boolean;
    disabled?: boolean;
    onmove: (move: string) => void;
  } = $props();

  let selected = $state<string | null>(null);
  let pending = $state<{ from: string; to: string; options: string[] } | null>(null);

  const cells = $derived(new Map(view.cells.map((c) => [c.square, c])));
  const defs = $derived(new Map(pieces.map((p) => [p.symbol.toLowerCase(), p])));
  const targets = $derived(selected ? targetsFrom(legal, selected) : []);
  const rows = $derived(grid(view.width, view.height, flipped));
  const last = $derived(view.last_move ? parseMove(view.last_move) : null);

  $effect(() => {
    // A new position (move played, undo, new game) clears the selection.
    void view;
    selected = null;
    pending = null;
  });

  function click(square: string) {
    if (disabled || view.status.kind !== "ongoing") return;
    if (selected && targets.includes(square)) {
      const options = promotionOptions(legal, selected, square);
      if (options.length > 0) {
        pending = { from: selected, to: square, options };
        return;
      }
      onmove(selected + square);
      return;
    }
    const piece = cells.get(square);
    selected = piece && piece.color === view.side && targetsFrom(legal, square).length > 0 ? square : null;
  }

  function promote(option: string) {
    if (pending) onmove(pending.from + pending.to + option);
  }
</script>

<div class="board-wrap" style="--w: {view.width}; --h: {view.height}">
  <div class="board" style="--w: {view.width}; --h: {view.height}">
    {#each rows as row, r (r)}
      {#each row as square (square)}
        {@const { file, rank } = parseSquare(square)}
        {@const piece = cells.get(square)}
        <button
          class="square"
          class:light={isLight(file, rank)}
          class:selected={selected === square}
          class:last={last && (last.from === square || last.to === square)}
          class:check={view.check && piece?.royal && piece.color === view.side}
          onclick={() => click(square)}
          aria-label={square}
        >
          {#if piece}
            <PieceIcon
              symbol={piece.symbol}
              color={piece.color}
              name={piece.name}
              effects={defs.get(piece.symbol.toLowerCase())?.effects}
            />
          {/if}
          {#if targets.includes(square)}
            <span class="dot" class:capture={!!piece}></span>
          {/if}
          {#if r === rows.length - 1}<span class="coord file">{square[0]}</span>{/if}
          {#if square === row[0]}<span class="coord rank">{square.slice(1)}</span>{/if}
        </button>
      {/each}
    {/each}
  </div>

  {#if pending}
    <div class="promotion" role="dialog">
      <span>{t("play.promoteTo")}</span>
      {#each pending.options as option (option)}
        {@const def = defs.get(option)}
        <button class="promo" onclick={() => promote(option)} title={def ? pn(def.name) : option}>
          <PieceIcon symbol={option} color={view.side} name={def?.name ?? option} />
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .board-wrap {
    position: relative;
    width: min(92vw, 640px, calc(78vh * var(--w) / var(--h)));
  }
  .board {
    display: grid;
    grid-template-columns: repeat(var(--w), minmax(0, 1fr));
    grid-template-rows: repeat(var(--h), minmax(0, 1fr));
    aspect-ratio: var(--w) / var(--h);
    width: 100%;
    box-sizing: border-box;
    border: 3px solid #3b2f2a;
    border-radius: 4px;
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.25);
    container-type: inline-size;
  }
  .square {
    position: relative;
    border: 0;
    padding: 0;
    background: #b58863;
    font-size: calc(100cqw / var(--w));
    cursor: pointer;
    min-width: 0;
    overflow: hidden;
  }
  .square.light {
    background: #f0d9b5;
  }
  .square.last {
    background: #cdd26a;
  }
  .square.light.last {
    background: #e8ec9a;
  }
  .square.selected {
    background: #7fb069;
  }
  .square.check {
    background: radial-gradient(circle, #ff4d4d 0%, #d93b3b 40%, transparent 75%), #b58863;
  }
  .dot {
    position: absolute;
    inset: 37%;
    border-radius: 50%;
    background: rgb(20 60 20 / 0.35);
    pointer-events: none;
  }
  .dot.capture {
    inset: 4%;
    background: transparent;
    border: 0.08em solid rgb(20 60 20 / 0.45);
  }
  .coord {
    position: absolute;
    font-size: 0.18em;
    font-family: system-ui, sans-serif;
    color: #3b2f2a;
    opacity: 0.75;
    pointer-events: none;
  }
  .coord.file {
    right: 4%;
    bottom: 1%;
  }
  .coord.rank {
    left: 4%;
    top: 2%;
  }
  .promotion {
    position: absolute;
    inset: auto 0 40% 0;
    margin: auto;
    width: fit-content;
    display: flex;
    gap: 0.4rem;
    align-items: center;
    padding: 0.6rem 0.9rem;
    background: #fffaf0;
    border-radius: 8px;
    box-shadow: 0 6px 24px rgb(0 0 0 / 0.35);
  }
  .promo {
    width: 3rem;
    height: 3rem;
    font-size: 3rem;
    border: 1px solid #ccc;
    border-radius: 6px;
    background: #f0d9b5;
    cursor: pointer;
  }
</style>
