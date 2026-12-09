<script lang="ts">
  import type { Isolation } from "$lib/isolation";
  import { app } from "$lib/state.svelte";

  let { isolation }: { isolation: Isolation } = $props();
</script>

{#if app.isolation}
  <div class="trail">
    <button onclick={() => isolation.goTo(-1)} title="Voltar à cena (Esc no topo)">cena</button>
    {#each app.isolation as level, i (level.id)}
      <span class="sep">›</span>
      {#if i < app.isolation.length - 1}
        <button onclick={() => isolation.goTo(i)} title={level.label}>{level.value}</button>
      {:else}
        <span class="current" title={level.label}>{level.value}</span>
      {/if}
    {/each}
    <button class="replay" disabled={app.animating} onclick={() => isolation.replay()}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 12a8 8 0 1 0 2.5-5.8M4 4v5h5" />
      </svg>
      Reexecutar
    </button>
  </div>
{/if}

<style>
  .trail {
    position: absolute;
    top: 12px;
    left: 12px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
    font-size: 15px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--control-hover);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .sep {
    color: var(--muted);
  }
  .current {
    padding: 4px 6px;
    font-weight: 600;
    color: var(--accent);
  }
  .replay {
    margin-left: 8px;
  }
  svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
