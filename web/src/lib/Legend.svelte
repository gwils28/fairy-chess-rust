<script lang="ts">
  import { t } from "./ui.svelte";

  const KINDS = ["both", "move", "capture", "initial", "hop"];
</script>

<ul class="legend">
  {#each KINDS as kind (kind)}
    <li><span class="mark {kind}"></span>{t(`legend.${kind}`)}</li>
  {/each}
</ul>

<style>
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 1.2rem;
    list-style: none;
    padding: 0;
    margin: 0.5rem 0 1.2rem;
    font-size: 0.9rem;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }
  .mark {
    width: 0.9rem;
    height: 0.9rem;
    border-radius: 50%;
    display: inline-block;
  }
  .both {
    background: #2f7d4f;
  }
  .move {
    border: 2px solid #2f7d4f;
  }
  .capture {
    background: #c0392b;
    border-radius: 2px;
    transform: rotate(45deg) scale(0.8);
  }
  .initial {
    border: 2px dashed #2f7d4f;
  }
  .hop {
    background: #7b4fa3;
  }
</style>
