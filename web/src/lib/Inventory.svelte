<script lang="ts">
  import Legend from "./Legend.svelte";
  import PieceCard from "./PieceCard.svelte";
  import { t } from "./ui.svelte";
  import type { PieceDef } from "./types";

  let { pieces, chimeras, onremove }: { pieces: PieceDef[]; chimeras: PieceDef[]; onremove: (name: string) => void } =
    $props();
</script>

<p class="intro">{t("inventory.intro")}</p>
<Legend />

{#if chimeras.length > 0}
  <h2>{t("inventory.mine")}</h2>
  <div class="grid">
    {#each chimeras as piece (piece.name)}
      <PieceCard {piece}>
        <button class="link" onclick={() => onremove(piece.name)}>{t("inventory.delete")}</button>
      </PieceCard>
    {/each}
  </div>
  <h2>{t("tab.inventory")}</h2>
{/if}

<div class="grid">
  {#each pieces as piece (piece.name)}
    <PieceCard {piece} />
  {/each}
</div>

<style>
  .intro {
    max-width: 60ch;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 1rem;
  }
  .link {
    align-self: flex-start;
    background: none;
    border: 0;
    color: #b8401f;
    cursor: pointer;
    padding: 0;
  }
</style>
