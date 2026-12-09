<script lang="ts">
  import * as api from "$lib/api";
  import { app } from "$lib/state.svelte";
  import type { SceneView } from "$lib/canvas/view";

  let { view }: { view: SceneView } = $props();

  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  // Habilitados pela máquina de estados no M3.
  const ops = [
    { symbol: "+", title: "Somar" },
    { symbol: "−", title: "Subtrair" },
    { symbol: "×", title: "Multiplicar" },
    { symbol: "÷", title: "Dividir" },
    { symbol: "±", title: "Oposto" },
    { symbol: "=", title: "Igual" },
  ];

  function newCell() {
    const p = view.spawnPoint();
    app.run(api.createCell(app.newValue, p.x, p.y));
  }
</script>

<nav class="toolbar">
  <button
    class:active={app.tool === "select"}
    title="Selecionar e arrastar"
    onclick={() => (app.tool = "select")}>V</button
  >
  <button
    class:active={app.tool === "zoom"}
    title="Zoom (Alt = afastar)"
    onclick={() => (app.tool = "zoom")}>Z</button
  >
  <button title="Resetar câmera" onclick={() => view.resetCamera()}>↺</button>

  <hr />

  <button class="new" title="Nova célula" onclick={newCell}>
    <span class="dot"></span>
  </button>
  <select title="Valor da nova célula" bind:value={app.newValue}>
    {#each digits as d (d)}
      <option value={d}>{d}</option>
    {/each}
  </select>

  <hr />

  {#each ops as op (op.symbol)}
    <button title={op.title} disabled>{op.symbol}</button>
  {/each}
</nav>

<style>
  .toolbar {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 12px 0;
    overflow-y: auto;
    background: var(--panel);
    border-right: 1px solid var(--line);
  }
  button,
  select {
    flex: none;
    width: 60px;
    height: 48px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 26px;
    font-weight: 600;
    line-height: 1;
    cursor: pointer;
  }
  select {
    height: 40px;
    font-size: 20px;
    text-align: center;
  }
  button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  button:disabled {
    color: var(--muted);
    opacity: 0.85;
    cursor: default;
  }
  button:not(:disabled):hover {
    background: var(--control-hover);
  }
  hr {
    width: 44px;
    border: 0;
    border-top: 1px solid var(--line);
    margin: 4px 0;
  }
  .dot {
    display: inline-block;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--pos);
    box-shadow: 0 0 0 3px var(--control), 0 0 0 4px var(--text);
  }
</style>
