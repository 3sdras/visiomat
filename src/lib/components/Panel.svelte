<script lang="ts">
  import { app } from "$lib/state.svelte";
  import type { SceneView } from "$lib/canvas/view";

  let { view }: { view: SceneView } = $props();
</script>

<aside class="panel">
  <h2>Na cena</h2>
  {#if app.topLevel.length === 0 && app.scene.equations.length === 0}
    <p class="empty">Nenhuma célula. Use o teclado numérico à esquerda.</p>
  {/if}
  <ul>
    {#each app.topLevel as cell (cell.id)}
      <li>
        <button
          class:selected={cell.id === app.picked}
          title="Centralizar"
          onclick={() => view.centerOn(cell.x, cell.y)}
        >
          <span class="label">{cell.label}</span>
          {#if cell.identity}
            <span class="identity">{cell.identity}</span>
          {/if}
        </button>
      </li>
    {/each}
    {#each app.scene.equations as eq (eq.id)}
      <li>
        <button
          class:selected={eq.id === app.picked}
          title="Centralizar"
          onclick={() => view.centerOn(eq.x, eq.y)}
        >
          <span class="label">⚖ {eq.label}</span>
          {#if eq.verdict}
            <span class="identity">{eq.verdict.message}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
</aside>

<style>
  .panel {
    overflow-y: auto;
    padding: 12px;
    background: var(--panel);
    border-left: 1px solid var(--line);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .empty {
    color: var(--muted);
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  button {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--control-hover);
  }
  button.selected {
    border-color: var(--accent);
  }
  .label {
    font-size: 16px;
  }
  .identity {
    font-size: 13px;
    color: var(--muted);
  }
</style>
