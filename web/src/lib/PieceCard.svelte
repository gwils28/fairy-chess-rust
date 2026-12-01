<script lang="ts">
  import Diagram from "./Diagram.svelte";
  import { diagram } from "./engine";
  import { t, pn, pd } from "./ui.svelte";
  import type { PieceDef } from "./types";

  let { piece, children }: { piece: PieceDef; children?: import("svelte").Snippet } = $props();

  const cells = $derived.by(() => {
    try {
      return diagram(piece, 4);
    } catch {
      return [];
    }
  });
</script>

<article class="card">
  <Diagram {cells} radius={4} {piece} />
  <h3>{pn(piece.name)}</h3>
  <p class="meta">
    <code title={t("inventory.betza")}>{piece.betza}</code>
    {#if piece.value}<span>{t("inventory.value")} {piece.value}</span>{/if}
    {#if piece.royal}<span class="tag">{t("inventory.royal")}</span>{/if}
  </p>
  {#each piece.effects as effect (effect)}
    <p class="effect" title={t(`effect.${effect}.desc`)}>{t(`effect.${effect}`)}</p>
  {/each}
  <p class="desc">{pd(piece.name, piece.description)}</p>
  {@render children?.()}
</article>

<style>
  .card {
    background: #fffdf8;
    border: 1px solid #e4d9c6;
    border-radius: 10px;
    padding: 0.8rem;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  h3 {
    margin: 0.4rem 0 0;
    font-size: 1.05rem;
  }
  .meta {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    margin: 0;
    font-size: 0.85rem;
    color: #6b5d4f;
  }
  code {
    background: #f1e8d8;
    padding: 0.05rem 0.35rem;
    border-radius: 4px;
  }
  .tag,
  .effect {
    font-size: 0.8rem;
    background: #6d3fa0;
    color: #fff;
    border-radius: 999px;
    padding: 0.05rem 0.5rem;
    width: fit-content;
    margin: 0;
  }
  .effect {
    background: #b8401f;
  }
  .desc {
    margin: 0;
    font-size: 0.88rem;
    line-height: 1.4;
  }
</style>
