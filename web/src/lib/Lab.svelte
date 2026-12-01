<script lang="ts">
  import Diagram from "./Diagram.svelte";
  import Legend from "./Legend.svelte";
  import { diagram } from "./engine";
  import { t } from "./ui.svelte";
  import { EFFECTS, type Effect, type PieceDef } from "./types";

  let { onsave }: { onsave: (piece: PieceDef) => void } = $props();

  let name = $state("Hydra");
  let symbol = $state("");
  let betza = $state("WnN");
  let value = $state(400);
  let effects = $state<Effect[]>(["freezer"]);
  let saved = $state(false);

  const piece = $derived<PieceDef>({
    symbol: (symbol || name.charAt(0) || "X").toUpperCase(),
    name: name.trim(),
    betza: betza.trim(),
    value,
    royal: false,
    castling: "none",
    promotes: false,
    effects,
    description: "",
  });

  const preview = $derived.by(() => {
    try {
      return { cells: diagram(piece, 4), error: "" };
    } catch (e) {
      return { cells: [], error: String(e instanceof Error ? e.message : e) };
    }
  });

  const valid = $derived(!preview.error && piece.name !== "" && /^[A-Z]$/.test(piece.symbol));

  function toggle(effect: Effect) {
    effects = effects.includes(effect) ? effects.filter((e) => e !== effect) : [...effects, effect];
  }

  function save() {
    onsave($state.snapshot(piece));
    saved = true;
    setTimeout(() => (saved = false), 2000);
  }
</script>

<p class="intro">{t("lab.intro")}</p>

<div class="lab">
  <form onsubmit={(e) => (e.preventDefault(), valid && save())}>
    <label>{t("lab.name")} <input bind:value={name} maxlength="30" /></label>
    <label>{t("lab.symbol")} <input bind:value={symbol} maxlength="1" placeholder={piece.symbol} class="short" /></label>
    <label>
      {t("lab.betza")}
      <input bind:value={betza} class:invalid={!!preview.error} spellcheck="false" />
    </label>
    <small>{t("lab.betzaHelp")}</small>
    {#if preview.error}<small class="error">{t("lab.invalid")} : {preview.error}</small>{/if}
    <label>{t("lab.value")} <input type="number" bind:value step="50" min="0" class="short" /></label>
    <fieldset>
      <legend>{t("lab.effects")}</legend>
      {#each EFFECTS as effect (effect)}
        <label class="check" title={t(`effect.${effect}.desc`)}>
          <input type="checkbox" checked={effects.includes(effect)} onchange={() => toggle(effect)} />
          {t(`effect.${effect}`)} <small>{t(`effect.${effect}.desc`)}</small>
        </label>
      {/each}
    </fieldset>
    <button type="submit" disabled={!valid}>{t("lab.save")}</button>
    {#if saved}<span class="ok">{t("lab.saved")}</span>{/if}
  </form>

  <section class="preview">
    <h3>{t("lab.preview")}</h3>
    <Diagram cells={preview.cells} radius={4} {piece} />
    <Legend />
  </section>
</div>

<style>
  .intro {
    max-width: 60ch;
  }
  .lab {
    display: grid;
    grid-template-columns: minmax(260px, 1fr) minmax(260px, 380px);
    gap: 2rem;
    align-items: start;
  }
  @media (max-width: 720px) {
    .lab {
      grid-template-columns: 1fr;
    }
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-weight: 600;
  }
  label.check {
    flex-direction: row;
    align-items: baseline;
    font-weight: 500;
  }
  input {
    font: inherit;
    padding: 0.4rem 0.5rem;
    border: 1px solid #cbbfa9;
    border-radius: 6px;
  }
  input.short {
    width: 7rem;
  }
  input.invalid {
    border-color: #c0392b;
    background: #fff1ef;
  }
  small {
    color: #6b5d4f;
    font-weight: 400;
  }
  .error {
    color: #c0392b;
  }
  fieldset {
    border: 1px solid #e4d9c6;
    border-radius: 8px;
  }
  .ok {
    color: #2f7d4f;
  }
  h3 {
    margin-top: 0;
  }
</style>
