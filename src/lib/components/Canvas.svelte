<script lang="ts">
  import { onMount } from "svelte";
  import { app } from "$lib/state.svelte";
  import type { SceneView } from "$lib/canvas/view";

  let { view }: { view: SceneView } = $props();
  let host = $state<HTMLDivElement>();

  onMount(() => {
    if (host) view.mount(host);
    return () => view.destroy();
  });

  $effect(() => view.render(app.scene.cells, app.selected));
  $effect(() => view.setTool(app.tool));
</script>

<div class="canvas" bind:this={host}></div>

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
