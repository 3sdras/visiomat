<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import { app } from "$lib/state.svelte";
  import type { SceneView } from "$lib/canvas/view";

  let { view, assembly }: { view: SceneView; assembly: Assembly } = $props();

  const game = $derived(app.scene.game);
  /** Campo numérico: o Svelte entrega número, ou null quando vazio. */
  let guess = $state<number | null>(null);

  function submit(e: SubmitEvent) {
    e.preventDefault();
    if (guess === null || !Number.isInteger(guess)) return;
    assembly.guess(guess);
    guess = null;
  }
</script>

<aside class="panel" class:closed={!app.panelOpen}>
  <button
    class="toggle"
    title={app.panelOpen ? "Recolher o painel" : "Abrir o painel"}
    aria-expanded={app.panelOpen}
    onclick={() => (app.panelOpen = !app.panelOpen)}>{app.panelOpen ? "›" : "‹"}</button
  >
  <!-- Recolhido: só a faixa com o botão de abrir. -->
  {#if app.panelOpen && game}
    <section class="game">
      <h2>Caixa-mistério</h2>
      <div class="levels" role="group" aria-label="Nível">
        {#each [1, 2, 3, 4] as n (n)}
          <button
            class:selected={game.level === n}
            title="Novo desafio do nível {n}"
            disabled={app.locked}
            onclick={() => assembly.newChallenge(n)}>{n}</button
          >
        {/each}
      </div>
      <p class="score"><span>Pontos <b>{game.score}</b></span><span>Sequência <b>{game.streak}</b></span></p>
      <form onsubmit={submit}>
        <input
          type="number"
          placeholder="Quanto vale ?"
          aria-label="Palpite"
          bind:value={guess}
          disabled={app.locked || !game.active || game.solved}
        />
        <button disabled={app.locked || !game.active || game.solved}>Chutar</button>
      </form>
      <button class="new" disabled={app.locked} onclick={() => assembly.newChallenge(game.level)}
        >Novo desafio</button
      >
    </section>
  {/if}
  {#if app.panelOpen}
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
  {/if}
</aside>

<style>
  .panel {
    position: relative;
    width: 260px;
    box-sizing: border-box;
    overflow-y: auto;
    padding: 12px;
    background: var(--panel);
    border-left: 1px solid var(--line);
  }
  /* Recolhido: uma faixa estreita, o canvas fica com a largura. */
  .panel.closed {
    width: 32px;
    padding: 0;
    overflow: hidden;
  }
  .toggle {
    position: absolute;
    top: 6px;
    right: 4px;
    width: 24px;
    height: 24px;
    padding: 0;
    align-items: center;
    justify-content: center;
    border-color: transparent;
    background: transparent;
    color: var(--muted);
    font-size: 18px;
    line-height: 1;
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
  .game {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 16px;
    padding-bottom: 14px;
    border-bottom: 1px solid var(--line);
  }
  .levels {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }
  .levels button {
    align-items: center;
    padding: 6px 0;
    font-weight: 600;
  }
  .score {
    display: flex;
    justify-content: space-between;
    margin: 0;
    font-size: 14px;
    color: var(--muted);
  }
  .score b {
    color: var(--text);
  }
  form {
    display: flex;
    gap: 6px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    font: inherit;
    font-size: 16px;
  }
  form button {
    width: auto;
    align-items: center;
    font-weight: 600;
  }
  .new {
    align-items: center;
    font-weight: 600;
  }
  button:disabled {
    color: var(--muted);
    cursor: default;
  }
  .label {
    font-size: 16px;
  }
  .identity {
    font-size: 13px;
    color: var(--muted);
  }
</style>
