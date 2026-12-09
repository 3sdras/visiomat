<script lang="ts">
  import { onMount } from "svelte";
  import { app } from "$lib/state.svelte";
  import type { SceneView } from "$lib/canvas/view";
  import type { Isolation } from "$lib/isolation";
  import Trail from "./Trail.svelte";

  let { view, isolation }: { view: SceneView; isolation: Isolation } = $props();
  let host = $state<HTMLDivElement>();

  onMount(() => {
    if (host) view.mount(host);
    return () => view.destroy();
  });

  $effect(() => {
    const k = app.mode.kind;
    view.render(app.scene.cells, app.picked, k === "awaitingB" || k === "awaitingNeg");
  });
  $effect(() => view.setTool(app.tool));
  $effect(() => view.setSpeed(app.speed));
</script>

<div class="canvas" bind:this={host}>
  <Trail {isolation} />
</div>

<style>
  .canvas {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .canvas :global(canvas) {
    display: block;
  }
</style>
