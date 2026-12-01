<script lang="ts">
  import PieceIcon from "./PieceIcon.svelte";
  import type { DiagramCell, PieceDef } from "./types";

  let { cells, radius, piece }: { cells: DiagramCell[]; radius: number; piece: PieceDef } = $props();

  const size = $derived(2 * radius + 1);
  const kinds = $derived(new Map(cells.map((c) => [`${c.dx},${c.dy}`, c.kind])));
  const coords = $derived(
    Array.from({ length: size * size }, (_, i) => ({ dx: (i % size) - radius, dy: radius - Math.floor(i / size) })),
  );
</script>

<div class="diagram" style="--n: {size}">
  {#each coords as { dx, dy } (`${dx},${dy}`)}
    <div class="cell {kinds.get(`${dx},${dy}`) ?? ''}" class:light={(dx + dy) % 2 === 0}>
      {#if dx === 0 && dy === 0}
        <PieceIcon symbol={piece.symbol} color="white" name={piece.name} effects={piece.effects} />
      {/if}
    </div>
  {/each}
</div>

<style>
  .diagram {
    display: grid;
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
    grid-template-rows: repeat(var(--n), minmax(0, 1fr));
    width: 100%;
    aspect-ratio: 1;
    border: 1px solid #8a7a6a;
    container-type: inline-size;
  }
  .cell {
    position: relative;
    background: #d9c7ad;
    font-size: calc(100cqw / var(--n));
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .cell.light {
    background: #efe3cf;
  }
  .cell::after {
    content: "";
    position: absolute;
    inset: 22%;
    border-radius: 50%;
  }
  .both::after {
    background: #2f7d4f;
  }
  .move::after {
    border: 0.08em solid #2f7d4f;
  }
  .capture::after {
    background: #c0392b;
    border-radius: 2px;
    transform: rotate(45deg);
    inset: 28%;
  }
  .initial::after {
    border: 0.08em dashed #2f7d4f;
  }
  .hop::after {
    background: #7b4fa3;
  }
</style>
