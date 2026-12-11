<script lang="ts">
  import { STYLES, styles } from "$lib/styles.svelte";
  import type { StyleId } from "$lib/canvas/style";

  let { onclose }: { onclose: () => void } = $props();

  function choose(id: StyleId) {
    styles.id = id;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="style" role="dialog" aria-label="Estilo">
  <header>
    <h2>Estilo</h2>
    <button class="close" title="Fechar" aria-label="Fechar" onclick={onclose}>✕</button>
  </header>
  <div class="cards">
    {#each STYLES as s (s.id)}
      <button
        class="card"
        class:active={styles.id === s.id}
        aria-pressed={styles.id === s.id}
        title={s.hint}
        onclick={() => choose(s.id)}
      >
        <!-- Miniatura: só um desenho do jeito de cada estilo. -->
        <svg viewBox="0 0 120 72" aria-hidden="true">
          {#if s.id === "classic"}
            <rect x="10" y="8" width="100" height="56" rx="10" class="cell" />
            <circle cx="34" cy="36" r="8" class="pos" />
            <circle cx="56" cy="36" r="8" class="pos" />
            <circle cx="78" cy="36" r="8" class="neg" />
            <rect x="88" y="24" width="18" height="22" rx="3" class="box" />
          {:else}
            <rect x="10" y="8" width="100" height="56" rx="24" class="cell" />
            <rect x="15" y="13" width="90" height="46" rx="19" class="membrane" />
            <circle cx="34" cy="36" r="8" class="pos" />
            <circle cx="35.5" cy="37.5" r="3.2" class="core" />
            <circle cx="56" cy="36" r="8" class="pos" />
            <circle cx="57.5" cy="37.5" r="3.2" class="core" />
            <circle cx="78" cy="36" r="8" class="neg" />
            <circle cx="79.5" cy="37.5" r="3.2" class="core" />
            <rect x="88" y="24" width="18" height="22" rx="8" class="box" />
          {/if}
        </svg>
        <span class="name">{s.name}</span>
        <span class="hint">{s.hint}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .style {
    position: fixed;
    right: 12px;
    bottom: 40px;
    z-index: 10;
    display: grid;
    gap: 10px;
    width: 360px;
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 8px 30px rgb(0 0 0 / 0.35);
    font-size: 14px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  button {
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  button:hover {
    background: var(--control-hover);
  }
  .close {
    height: 26px;
    padding: 0 10px;
    font-size: 13px;
  }
  .cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .card {
    display: grid;
    gap: 4px;
    padding: 8px;
    text-align: left;
    border-radius: 10px;
  }
  .card.active {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  svg {
    width: 100%;
    border-radius: 6px;
    background: var(--bg);
  }
  .cell {
    fill: var(--panel);
    stroke: var(--line);
    stroke-width: 2;
  }
  .membrane {
    fill: none;
    stroke: var(--line);
    stroke-width: 4;
    opacity: 0.4;
  }
  .pos,
  .box {
    fill: var(--pos);
  }
  .neg {
    fill: var(--neg);
  }
  .core {
    fill: rgb(0 0 0 / 0.35);
  }
  .name {
    font-weight: 700;
  }
  .hint {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.3;
  }
</style>
