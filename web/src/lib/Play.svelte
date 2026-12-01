<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Board from "./Board.svelte";
  import { Game } from "./engine";
  import { buildCustomVariant } from "./setup";
  import { t, pn } from "./ui.svelte";
  import type { BoardView, PieceDef, Variant } from "./types";

  let { catalogue, chimeras, builtins }: { catalogue: PieceDef[]; chimeras: PieceDef[]; builtins: Variant[] } =
    $props();

  const CLASSIC = ["King", "Queen", "Rook", "Bishop", "Knight", "Pawn"];
  const classicDefs = $derived(CLASSIC.map((n) => catalogue.find((p) => p.name === n)!));
  const extraChoices = $derived([...chimeras, ...catalogue.filter((p) => !CLASSIC.includes(p.name))]);

  let variantKey = $state("Classic");
  let width = $state(10);
  let height = $state(10);
  let extras = $state<string[]>(["Amazon", "Medusa"]);
  let mode = $state<"local" | "computer">("computer");
  let depth = $state(2);
  let flipped = $state(false);

  let game: Game | null = null;
  let variant = $state<Variant | null>(null);
  let view = $state<BoardView | null>(null);
  let legal = $state<string[]>([]);
  let history = $state<string[]>([]);
  let thinking = $state(false);
  let error = $state("");

  function currentVariant(): Variant {
    const builtin = builtins.find((v) => v.name === variantKey);
    if (builtin) return builtin;
    const chosen = extras.map((n) => extraChoices.find((p) => p.name === n)).filter((p) => p !== undefined);
    return buildCustomVariant("Custom", width, height, classicDefs, chosen);
  }

  function refresh() {
    if (!game) return;
    view = game.view();
    legal = game.legalMoves();
  }

  function newGame() {
    error = "";
    try {
      const v = currentVariant();
      const next = new Game(v);
      game?.free();
      game = next;
      variant = v;
      history = [];
      refresh();
    } catch (e) {
      error = String(e instanceof Error ? e.message : e);
    }
  }

  function computerTurn() {
    if (!game || mode !== "computer" || view?.status.kind !== "ongoing" || view.side !== "black") return;
    thinking = true;
    // Let the browser paint "thinking" before the synchronous search.
    setTimeout(() => {
      const mv = game?.computerMove(depth);
      if (mv) history = [...history, mv];
      thinking = false;
      refresh();
    }, 30);
  }

  function onmove(move: string) {
    if (!game) return;
    try {
      game.play(move);
      history = [...history, move];
      refresh();
      computerTurn();
    } catch (e) {
      error = String(e instanceof Error ? e.message : e);
    }
  }

  function undo() {
    if (!game || thinking) return;
    const plies = mode === "computer" && view?.side === "white" && history.length >= 2 ? 2 : 1;
    for (let i = 0; i < plies; i++) if (game.undo()) history = history.slice(0, -1);
    refresh();
  }

  function toggleExtra(name: string) {
    extras = extras.includes(name) ? extras.filter((n) => n !== name) : [...extras, name];
  }

  const statusText = $derived.by(() => {
    if (!view) return "";
    const s = view.status;
    if (s.kind === "checkmate") return t("status.checkmate", { winner: t(`color.${s.winner}`) });
    if (s.kind === "stalemate") return t("status.stalemate");
    const turn = t("play.toMove", { side: t(`color.${view.side}`) });
    return view.check ? `${t("status.check")} ${turn}` : turn;
  });

  onMount(newGame);
  onDestroy(() => game?.free());
</script>

<div class="play">
  <aside class="controls">
    <label>
      {t("variant.label")}
      <select bind:value={variantKey}>
        {#each builtins as v (v.name)}
          <option value={v.name}>{t(`variant.${v.name}`)}</option>
        {/each}
        <option value="custom">{t("variant.custom")}</option>
      </select>
    </label>

    {#if variantKey === "custom"}
      <div class="size">
        <label>{t("play.width")} <input type="number" min="5" max="16" bind:value={width} /></label>
        <label>{t("play.height")} <input type="number" min="5" max="16" bind:value={height} /></label>
      </div>
      <fieldset>
        <legend>{t("play.extras")}</legend>
        <div class="extras">
          {#each extraChoices as p (p.name)}
            <label class="check">
              <input type="checkbox" checked={extras.includes(p.name)} onchange={() => toggleExtra(p.name)} />
              {pn(p.name)}
            </label>
          {/each}
        </div>
      </fieldset>
    {/if}

    <label>
      {t("play.mode")}
      <select bind:value={mode}>
        <option value="computer">{t("mode.computer")}</option>
        <option value="local">{t("mode.local")}</option>
      </select>
    </label>
    {#if mode === "computer"}
      <label>{t("play.depth")} <input type="range" min="1" max="3" bind:value={depth} /> {depth}</label>
    {/if}

    <div class="buttons">
      <button class="primary" onclick={newGame}>{t("play.newGame")}</button>
      <button onclick={undo} disabled={history.length === 0 || thinking}>{t("play.undo")}</button>
      <button onclick={() => (flipped = !flipped)}>{t("play.flip")}</button>
    </div>
    {#if error}<p class="error">{error}</p>{/if}
  </aside>

  <section class="table">
    {#if view && variant}
      <p class="status" class:alert={view.check || view.status.kind !== "ongoing"}>
        {thinking ? t("play.thinking") : statusText}
      </p>
      <Board {view} {legal} pieces={variant.pieces} {flipped} disabled={thinking} {onmove} />
    {/if}
  </section>

  <aside class="moves">
    <h3>{t("play.moves")}</h3>
    <ol>
      {#each history as _, i (i)}
        {#if i % 2 === 0}
          <li>{history[i]} {history[i + 1] ?? ""}</li>
        {/if}
      {/each}
    </ol>
  </aside>
</div>

<style>
  .play {
    display: grid;
    grid-template-columns: 240px auto 160px;
    gap: 1.5rem;
    align-items: start;
  }
  @media (max-width: 1000px) {
    .play {
      grid-template-columns: 1fr;
    }
  }
  .controls {
    display: flex;
    flex-direction: column;
    gap: 0.8rem;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-weight: 600;
  }
  label.check {
    flex-direction: row;
    font-weight: 400;
    font-size: 0.9rem;
  }
  .size {
    display: flex;
    gap: 0.6rem;
  }
  .size input {
    width: 5rem;
  }
  .extras {
    max-height: 220px;
    overflow-y: auto;
  }
  fieldset {
    border: 1px solid #e4d9c6;
    border-radius: 8px;
  }
  select,
  input[type="number"] {
    font: inherit;
    padding: 0.3rem;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .status {
    margin: 0 0 0.6rem;
    font-weight: 600;
  }
  .status.alert {
    color: #b8401f;
  }
  .error {
    color: #c0392b;
  }
  .moves ol {
    padding-left: 1.6rem;
    font-family: ui-monospace, monospace;
    font-size: 0.9rem;
    max-height: 70vh;
    overflow-y: auto;
  }
</style>
