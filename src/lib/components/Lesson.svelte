<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { LessonView } from "$lib/canvas/lessonView";
  import { nextStep, prevStep, restartLesson } from "$lib/lessons";
  import { app } from "$lib/state.svelte";
  import { palettes } from "$lib/palettes.svelte";

  const view = new LessonView();
  let host = $state<HTMLDivElement>();

  onMount(() => {
    if (host) view.mount(host);
    return () => view.destroy();
  });

  // Cores novas (ESPEC-v5): a etapa à vista redesenha.
  $effect(() => {
    void palettes.version;
    view.repaint();
  });

  const lesson = $derived(app.lesson);
  const step = $derived(lesson?.steps[app.lessonStep] ?? null);
  const total = $derived(lesson?.steps.length ?? 0);

  // Anima ao avançar uma etapa e ao começar (desde o vazio); Voltar mostra pronto.
  let seen = { run: -1, step: -1 };
  $effect(() => {
    const run = app.lessonRun;
    const at = app.lessonStep;
    const picture = app.lesson?.steps[at]?.picture ?? null;
    untrack(() => {
      if (run !== seen.run) {
        view.show(null, false);
        view.show(picture, true);
      } else {
        view.show(picture, at === seen.step + 1);
      }
      seen = { run, step: at };
    });
  });
</script>

<section class="lesson">
  {#if lesson && step}
    <header>
      <span class="title">{lesson.title}</span>
      {#key `${app.lessonRun}:${app.lessonStep}`}
        <p class="caption" in:fade={{ duration: 300 }}>{step.caption}</p>
      {/key}
    </header>
  {:else}
    <header>
      <p class="caption muted">Escolha um tema à esquerda, ajuste os números e clique em Começar.</p>
    </header>
  {/if}
  <!-- Clique no desenho avança. -->
  <div class="stage" bind:this={host} onclick={nextStep} role="presentation"></div>
  {#if lesson}
    <footer>
      <button onclick={prevStep} disabled={app.lessonStep === 0} title="Etapa anterior (←)">◀ Voltar</button>
      <span class="count">etapa {app.lessonStep + 1} de {total}</span>
      <button class="next" onclick={nextStep} disabled={app.lessonStep === total - 1} title="Próxima etapa (Espaço ou →)"
        >Avançar ▶</button
      >
      <button onclick={restartLesson} title="Voltar à primeira etapa">Recomeçar</button>
    </footer>
  {/if}
</section>

<style>
  .lesson {
    display: grid;
    grid-template-rows: auto 1fr auto;
    min-width: 0;
    min-height: 0;
    background: var(--bg);
  }
  header {
    display: grid;
    gap: 6px;
    padding: 18px 28px 6px;
    text-align: center;
  }
  .title {
    color: var(--muted);
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0.04em;
  }
  .caption {
    margin: 0;
    min-height: 2.7em;
    font-size: 21px;
    line-height: 1.35;
    text-wrap: balance;
  }
  .muted {
    color: var(--muted);
  }
  .stage {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    cursor: pointer;
  }
  .stage :global(canvas) {
    display: block;
  }
  footer {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 12px;
    padding: 10px 0 16px;
  }
  button {
    height: 38px;
    padding: 0 16px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 15px;
    font-weight: 600;
    cursor: pointer;
  }
  button:not(:disabled):hover {
    background: var(--control-hover);
  }
  button:disabled {
    color: var(--muted);
    cursor: default;
  }
  .next {
    border-color: var(--accent);
    color: var(--accent);
  }
  .next:disabled {
    border-color: var(--line);
  }
  .count {
    min-width: 110px;
    color: var(--muted);
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
</style>
