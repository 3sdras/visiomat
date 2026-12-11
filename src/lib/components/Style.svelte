<script lang="ts">
  import { STYLES, styles } from "$lib/styles.svelte";
  import { palettes } from "$lib/palettes.svelte";
  import type { StyleId } from "$lib/canvas/style";

  let { onclose }: { onclose: () => void } = $props();

  function choose(id: StyleId) {
    styles.id = id;
    palettes.restyle();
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
          {:else if s.id === "boxes"}
            <!-- Cores fixas (ESPEC-v5 §7): mesa, papelão, bolinhas de gude, caixa pintada com fita. -->
            <rect width="120" height="72" fill="#a57a4f" />
            <path d="M0 50H120" stroke="#5a3a1e" stroke-opacity=".4" />
            <rect x="13" y="17" width="94" height="48" rx="2" fill="#1c0f04" opacity=".3" />
            <polygon points="10,14 36,14 30,6 5,7" fill="#d8ae78" stroke="#6e4b28" stroke-width=".8" />
            <polygon points="110,14 84,14 90,6 115,7" fill="#d8ae78" stroke="#6e4b28" stroke-width=".8" />
            <rect x="10" y="14" width="100" height="48" rx="1.5" fill="#c99a62" stroke="#6a4624" />
            <rect x="17" y="21" width="86" height="34" fill="#c6965e" />
            <polygon points="11,15 109,15 102,21 18,21" fill="#9a6f41" />
            <circle cx="30" cy="40" r="7" fill="#2f68e2" />
            <circle cx="47" cy="40" r="7" fill="#2f68e2" />
            <circle cx="64" cy="40" r="7" fill="#dc3a2c" />
            <circle cx="27.6" cy="37.4" r="2" fill="#fff" opacity=".8" />
            <circle cx="44.6" cy="37.4" r="2" fill="#fff" opacity=".8" />
            <circle cx="61.6" cy="37.4" r="2" fill="#fff" opacity=".8" />
            <rect x="77" y="33" width="20" height="17" rx="1" fill="#3d74e8" stroke="#1b3a8f" />
            <rect x="76.5" y="27" width="21" height="7" rx="1" fill="#7aa6ff" stroke="#1b3a8f" />
            <rect x="85" y="27" width="4" height="9" fill="#ecdcae" />
            <rect x="81" y="38" width="12" height="9" rx="1" fill="#fbf6ea" />
          {:else}
            <!-- Cores fixas (ESPEC-v5 §7): lâmina clara, célula corada, organelas, vesícula. -->
            <rect width="120" height="72" fill="#e6e2c4" />
            <circle cx="104" cy="12" r="7" fill="none" stroke="#6f6c4c" stroke-opacity=".35" stroke-width="2" />
            <path d="M4 60c14-6 22 4 36-2" fill="none" stroke="#7d7a58" stroke-opacity=".35" />
            <path
              d="M14 14C34 4 70 8 98 10c12 2 12 18 11 30s2 20-14 22c-24 3-50 2-74-1C9 62 10 50 11 38s-6-18 3-24Z"
              fill="#f1d6e3"
              stroke="#fff"
              stroke-opacity=".8"
              stroke-width="4"
            />
            <path
              d="M14 14C34 4 70 8 98 10c12 2 12 18 11 30s2 20-14 22c-24 3-50 2-74-1C9 62 10 50 11 38s-6-18 3-24Z"
              fill="none"
              stroke="#6e2f61"
              stroke-width="1.6"
            />
            <ellipse cx="32" cy="37" rx="7.5" ry="6.8" fill="#3a4cb4" stroke="#1f2a6e" />
            <ellipse cx="50" cy="36" rx="6.8" ry="7.4" fill="#3a4cb4" stroke="#1f2a6e" />
            <ellipse cx="68" cy="38" rx="7.4" ry="6.6" fill="#bd3550" stroke="#661328" />
            <path d="M80 30c3-6 18-6 20 1 2 8 0 17-9 17s-14-8-11-18Z" fill="#6779d3" stroke="#1f2a6e" stroke-width="1.2" />
            <path d="M80.5 30c3-6 18-6 19.5 1-6-2-13-2-19.5-1Z" fill="#233079" />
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
    width: 480px;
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
    grid-template-columns: 1fr 1fr 1fr;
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
  .pos,
  .box {
    fill: var(--pos);
  }
  .neg {
    fill: var(--neg);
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
