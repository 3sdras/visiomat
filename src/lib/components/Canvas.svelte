<script lang="ts">
  import { onMount } from "svelte";
  import { app } from "$lib/state.svelte";
  import { palettes } from "$lib/palettes.svelte";
  import { styles } from "$lib/styles.svelte";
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
    const candidates = k === "awaitingB" || k === "awaitingNeg" || k === "awaitingEq";
    view.setModule(app.scene.module);
    view.render(app.scene.cells, app.scene.equations, app.picked, candidates);
  });
  $effect(() => view.setTool(app.tool));
  $effect(() => view.setSpeed(app.speed));
  $effect(() => view.setStepping(app.stepping));
  // Cores ou estilo novos (ESPEC-v5): a cena redesenha sem mudar nada.
  $effect(() => {
    void palettes.version;
    void styles.id;
    void styles.ready;
    view.repaint();
  });
</script>

<div class="canvas" bind:this={host}>
  <Trail {isolation} />
  {#if app.step}
    <button class="next" onclick={() => view.nextStep()} title="Próximo passo (Espaço ou →)">
      Próximo passo
      <span class="count">{app.step.n}/{app.step.total}</span>
    </button>
  {/if}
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
  .next {
    position: absolute;
    bottom: 20px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 18px;
    border: 1px solid var(--accent);
    border-radius: 10px;
    background: var(--panel);
    color: var(--accent);
    font: inherit;
    font-size: 16px;
    font-weight: 600;
    cursor: pointer;
  }
  .next:hover {
    background: var(--control-hover);
  }
  .count {
    color: var(--muted);
    font-weight: 500;
  }
</style>
