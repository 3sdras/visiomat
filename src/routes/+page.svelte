<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { app } from "$lib/state.svelte";
  import { SceneView } from "$lib/canvas/view";
  import Canvas from "$lib/components/Canvas.svelte";
  import Panel from "$lib/components/Panel.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import Toolbar from "$lib/components/Toolbar.svelte";

  const view = new SceneView({
    select: (id) => (app.selected = id),
    move: (id, x, y) => app.run(api.moveCell(id, x, y)),
  });

  onMount(() => {
    app.run(api.getScene());
  });

  function onKeydown(e: KeyboardEvent) {
    const t = e.target;
    if (t instanceof HTMLInputElement || t instanceof HTMLSelectElement) return;
    if ((e.key === "Delete" || e.key === "Backspace") && app.selected !== null) {
      e.preventDefault();
      app.run(api.deleteCells([app.selected]));
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  <Toolbar {view} />
  <Canvas {view} />
  <Panel {view} />
  <StatusBar />
</div>

<style>
  :global(html, body) {
    margin: 0;
    height: 100%;
    overflow: hidden;
    background: #0e1117;
    color: #e8ecf4;
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
    user-select: none;
  }
  .app {
    --panel: #151a24;
    --control: #1f2635;
    --control-hover: #2a3346;
    --line: #2e3749;
    --text: #e8ecf4;
    --muted: #8d97ab;
    --accent: #ffd54a;
    --pos: #3d8bff;
    --ok: #4cd07d;
    --warning: #ffcc33;
    --error: #ff5a66;
    display: grid;
    grid-template-columns: 80px 1fr 260px;
    grid-template-rows: 1fr 32px;
    height: 100vh;
    color: var(--text);
  }
</style>
