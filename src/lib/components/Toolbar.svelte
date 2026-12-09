<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import type { SceneView } from "$lib/canvas/view";
  import { OP_SYMBOL, app } from "$lib/state.svelte";
  import type { OpName } from "$lib/types";

  let { view, assembly }: { view: SceneView; assembly: Assembly } = $props();

  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  const ops: { op: OpName; title: string }[] = [
    { op: "add", title: "Somar" },
    { op: "sub", title: "Subtrair" },
    { op: "mul", title: "Multiplicar" },
    { op: "div", title: "Dividir" },
  ];

  const kind = $derived(app.mode.kind);
  const chosenOp = $derived(app.mode.kind === "awaitingB" ? app.mode.op : null);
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

  <button class="new" title="Nova célula" onclick={() => assembly.newCell(app.newValue)}>
    <span class="dot"></span>
  </button>
  <select title="Valor da nova célula" bind:value={app.newValue}>
    {#each digits as d (d)}
      <option value={d}>{d}</option>
    {/each}
  </select>

  <hr />

  {#each ops as { op, title } (op)}
    <button
      {title}
      class:active={chosenOp === op}
      disabled={kind !== "picked" && kind !== "awaitingB"}
      onclick={() => assembly.op(op)}>{OP_SYMBOL[op]}</button
    >
  {/each}
  <button
    title="Oposto"
    class:active={kind === "awaitingNeg"}
    disabled={kind !== "idle" && kind !== "awaitingNeg"}
    onclick={() => assembly.neg()}>±</button
  >
  <button title="Igual" disabled={kind !== "assembled"} onclick={() => assembly.equals()}
    >=</button
  >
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
