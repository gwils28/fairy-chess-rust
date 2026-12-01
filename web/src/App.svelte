<script lang="ts">
  import { onMount } from "svelte";
  import Inventory from "./lib/Inventory.svelte";
  import Lab from "./lib/Lab.svelte";
  import Play from "./lib/Play.svelte";
  import { loadChimeras, removeChimera, upsertChimera } from "./lib/chimeras";
  import { builtinVariants, catalogue, loadEngine } from "./lib/engine";
  import { t, ui } from "./lib/ui.svelte";
  import type { PieceDef, Variant } from "./lib/types";

  type Tab = "play" | "inventory" | "lab";
  let tab = $state<Tab>("play");
  let ready = $state(false);
  let pieces = $state<PieceDef[]>([]);
  let builtins = $state<Variant[]>([]);
  let chimeras = $state<PieceDef[]>(loadChimeras(localStorage));

  onMount(async () => {
    await loadEngine();
    pieces = catalogue();
    builtins = builtinVariants();
    ready = true;
  });

  $effect(() => {
    document.documentElement.lang = ui.lang;
    document.title = t("app.title");
  });
</script>

<header>
  <div>
    <h1>{t("app.title")}</h1>
    <p>{t("app.subtitle")}</p>
  </div>
  <button class="lang" onclick={() => (ui.lang = ui.lang === "fr" ? "en" : "fr")}>{t("lang.switch")}</button>
</header>

<nav>
  {#each ["play", "inventory", "lab"] as const as key (key)}
    <button class:active={tab === key} onclick={() => (tab = key)}>{t(`tab.${key}`)}</button>
  {/each}
</nav>

<main>
  {#if !ready}
    <p>{t("loading")}</p>
  {:else if tab === "play"}
    <Play catalogue={pieces} {chimeras} {builtins} />
  {:else if tab === "inventory"}
    <Inventory {pieces} {chimeras} onremove={(name) => (chimeras = removeChimera(localStorage, name))} />
  {:else}
    <Lab onsave={(piece) => (chimeras = upsertChimera(localStorage, piece))} />
  {/if}
</main>

<style>
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    padding: 1.2rem 2rem 0.6rem;
  }
  h1 {
    margin: 0;
    font-family: Georgia, "Times New Roman", serif;
    font-size: 2rem;
    color: #3b2f2a;
  }
  header p {
    margin: 0.2rem 0 0;
    color: #6b5d4f;
  }
  nav {
    display: flex;
    gap: 0.3rem;
    padding: 0 2rem;
    border-bottom: 1px solid #e4d9c6;
  }
  nav button {
    border: 0;
    background: none;
    padding: 0.7rem 1rem;
    font: inherit;
    font-weight: 600;
    color: #6b5d4f;
    cursor: pointer;
    border-bottom: 3px solid transparent;
  }
  nav button.active {
    color: #3b2f2a;
    border-bottom-color: #6d3fa0;
  }
  main {
    padding: 1.5rem 2rem 3rem;
  }
  .lang {
    font: inherit;
  }
</style>
