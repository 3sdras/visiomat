<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import { app, type Speed } from "$lib/state.svelte";
  import Colors from "./Colors.svelte";
  import Style from "./Style.svelte";
  import { styles } from "$lib/styles.svelte";
  import { oficina } from "$lib/oficina.svelte";

  let { assembly }: { assembly: Assembly } = $props();

  const status = $derived(app.status);
  /** Painel de cores aberto (ESPEC-v5 §4). */
  let colorsOpen = $state(false);
  /** Painel de estilo aberto (ESPEC-v5 §5); um painel por vez. */
  let styleOpen = $state(false);

  const speeds: { speed: Speed; label: string; title: string }[] = [
    { speed: 1, label: "1×", title: "Normal" },
    { speed: 0.5, label: "0,5×", title: "Devagar" },
    { speed: 0.2, label: "0,2×", title: "Bem devagar" },
  ];
</script>

<footer class="status {status.level}">
  <span class="dot"></span>
  <span class="message">{status.message || "Pronto"}</span>
  {#if app.checkTarget && !app.error}
    <button title="Substituir x nos lados originais da balança" onclick={() => assembly.check()}>Conferir</button>
  {/if}
  {#if !app.why && !oficina.on}
  <div class="speed" role="group" aria-label="Velocidade">
    <span class="label">Velocidade</span>
    {#each speeds as { speed, label, title } (speed)}
      <button
        title="{title} ({label})"
        class:active={app.speed === speed}
        aria-pressed={app.speed === speed}
        onclick={() => (app.speed = speed)}>{label}</button
      >
    {/each}
    <button
      class:active={app.stepping}
      aria-pressed={app.stepping}
      title="Parar entre as fases da animação (Espaço avança)"
      onclick={() => (app.stepping = !app.stepping)}>Passo a passo</button
    >
  </div>
  {/if}
  <button
    class="colorsButton"
    class:active={styleOpen}
    aria-pressed={styleOpen}
    title="Estilo dos objetos: Clássico, Microscópio ou Caixas"
    onclick={() => {
      styleOpen = !styleOpen;
      colorsOpen = false;
    }}>Estilo</button
  >
  <button
    class="colorsButton next"
    class:active={colorsOpen}
    aria-pressed={colorsOpen}
    disabled={styles.id !== "classic"}
    title={styles.id === "classic"
      ? "Cores da tela: paletas prontas e as suas"
      : "As cores só mudam no estilo Clássico; os outros têm cores próprias"}
    onclick={() => {
      colorsOpen = !colorsOpen;
      styleOpen = false;
    }}>Cores</button
  >
  {#if colorsOpen && styles.id === "classic"}
    <Colors onclose={() => (colorsOpen = false)} />
  {/if}
  {#if styleOpen}
    <Style onclose={() => (styleOpen = false)} />
  {/if}
</footer>

<style>
  .status {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    font-size: 14px;
    background: var(--panel);
    border-top: 1px solid var(--line);
  }
  button {
    height: 24px;
    padding: 0 12px;
    border: 1px solid var(--ok);
    border-radius: 6px;
    background: var(--control);
    color: var(--ok);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  button:hover {
    background: var(--control-hover);
  }
  .message {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Velocidade e Passo a passo moram aqui, à direita, para a barra lateral caber em 1280×800. */
  .speed {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-left: auto;
    flex: none;
  }
  .speed .label {
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .speed button {
    border-color: var(--line);
    color: var(--text);
  }
  .speed button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .colorsButton {
    flex: none;
    margin-left: auto;
    border-color: var(--line);
    color: var(--text);
  }
  .speed ~ .colorsButton,
  .colorsButton.next {
    margin-left: 6px;
  }
  .colorsButton.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .colorsButton:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--ok);
  }
  .ok {
    color: var(--ok);
  }
  .info .dot {
    background: var(--muted);
  }
  .warning {
    color: var(--warning);
  }
  .warning .dot {
    background: var(--warning);
  }
  .error {
    color: var(--error);
  }
  .error .dot {
    background: var(--error);
  }
</style>
