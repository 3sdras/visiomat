<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import type { SceneView } from "$lib/canvas/view";
  import { OP_SYMBOL, app, type Speed } from "$lib/state.svelte";
  import type { Module, OpName } from "$lib/types";

  let { view, assembly }: { view: SceneView; assembly: Assembly } = $props();

  // Teclado de celular: 1–9 em grade, 0 embaixo.
  const digits = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];
  const ops: { op: OpName; title: string; label?: string }[] = [
    { op: "add", title: "Somar" },
    { op: "sub", title: "Subtrair" },
    { op: "mul", title: "Multiplicar" },
    { op: "div", title: "Dividir" },
  ];
  const algebraOps: { op: OpName; title: string; label: string }[] = [
    { op: "pow", title: "Potência (^)", label: "xⁿ" },
    { op: "subst", title: "Substituir x por um número (S)", label: "x =" },
  ];
  const algebra = $derived(app.scene.module === "algebra");
  const fractions = $derived(app.scene.module === "fractions");
  const modules: { module: Module; label: string }[] = [
    { module: "integers", label: "Inteiros" },
    { module: "algebra", label: "Álgebra" },
    { module: "mystery", label: "Mistério" },
    { module: "fractions", label: "Frações" },
  ];
  // Tamanho da peça (ESPEC-v2 §10.1): inteiro, ½ … 1/12.
  const PIECE_LABEL = ["", "1", "½", "⅓", "¼", "⅕", "⅙", "⅐", "⅛", "⅑", "⅒", "1/11", "1/12"];
  const PIECE_NAME = ["", "inteiro", "meio", "terço", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono", "décimo", "onze avos", "doze avos"];
  const pieces = Array.from({ length: 12 }, (_, i) => i + 1);

  const speeds: { speed: Speed; label: string; title: string }[] = [
    { speed: 1, label: "1×", title: "Normal" },
    { speed: 0.5, label: "0,5×", title: "Devagar" },
    { speed: 0.2, label: "0,2×", title: "Bem devagar" },
  ];

  const kind = $derived(app.mode.kind);
  const chosenOp = $derived(app.mode.kind === "awaitingB" ? app.mode.op : null);
  /** Uma célula (não uma balança) escolhida: pode virar o lado esquerdo de uma balança. */
  const pickedCell = $derived(app.mode.kind === "picked" && !app.equation(app.mode.a));
</script>

<nav class="toolbar">
  <div class="modules" role="group" aria-label="Módulo">
    {#each modules as { module, label } (module)}
      <button
        title="Módulo {label}"
        class:active={app.scene.module === module}
        aria-pressed={app.scene.module === module}
        disabled={app.locked}
        onclick={() => assembly.setModule(module)}>{label}</button
      >
    {/each}
  </div>

  <div class="tools">
    <button
      class="tool"
      class:active={app.tool === "select"}
      title="Selecionar e arrastar (V)"
      onclick={() => (app.tool = "select")}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M5 3l14 8-6 1.5L10 19z" />
      </svg>
      Selecionar
    </button>
    <button
      class="tool"
      class:active={app.tool === "zoom"}
      title="Zoom: clique aproxima, Alt+clique afasta (Z)"
      onclick={() => (app.tool = "zoom")}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="10" cy="10" r="6" />
        <path d="M14.5 14.5L20 20" />
      </svg>
      Zoom
    </button>
    <button class="tool" title="Voltar a câmera ao início" onclick={() => view.resetCamera()}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="7" />
        <circle cx="12" cy="12" r="1.5" />
        <path d="M12 2v4M12 18v4M2 12h4M18 12h4" />
      </svg>
      Centralizar
    </button>
  </div>

  <hr />

  <h2>Nova célula</h2>
  <div class="keypad">
    {#each digits as d (d)}
      <button
        class="key"
        class:zero={d === 0}
        title="Criar célula {d}"
        disabled={app.locked}
        onclick={() => assembly.newCell(d)}
        >{d}</button
      >
    {/each}
    {#if algebra}
      <button class="key var" title="Criar caixa x (X)" disabled={app.locked} onclick={() => assembly.newVar()}
        >x</button
      >
    {/if}
  </div>
  {#if fractions}
    <h2>Peça</h2>
    <div class="pieces" role="group" aria-label="Tamanho da peça">
      {#each pieces as p (p)}
        <button
          title="Peça: {PIECE_NAME[p]}"
          class:active={app.piece === p}
          aria-pressed={app.piece === p}
          onclick={() => (app.piece = p)}>{PIECE_LABEL[p]}</button
        >
      {/each}
    </div>
  {/if}

  <hr />

  <div class="ops" class:compact={algebra}>
    {#each algebra ? [...ops, ...algebraOps] : ops as { op, title, label } (op)}
      <button
        {title}
        class:active={chosenOp === op}
        class:word={label !== undefined}
        disabled={app.locked || (kind !== "picked" && kind !== "awaitingB")}
        onclick={() => assembly.op(op)}>{label ?? OP_SYMBOL[op]}</button
      >
    {/each}
    <button
      title="Oposto"
      class:active={kind === "awaitingNeg"}
      disabled={app.locked || (kind !== "idle" && kind !== "awaitingNeg")}
      onclick={() => assembly.neg()}>±</button
    >
    <button title="Igual" disabled={app.locked || kind !== "assembled"} onclick={() => assembly.equals()}
      >=</button
    >
    {#if algebra}
      <button
        class="word"
        title="Balança: a escolhida = outra célula (B)"
        class:active={kind === "awaitingEq"}
        disabled={app.locked || (!pickedCell && kind !== "awaitingEq")}
        onclick={() => assembly.balance()}>⚖ =</button
      >
    {/if}
  </div>
  {#if fractions}
    <div class="pieceOps">
      <button
        title="Lupa: reparte a célula escolhida em peças do tamanho escolhido"
        disabled={app.locked || !pickedCell || app.piece === 1}
        onclick={() => assembly.refine()}>Lupa</button
      >
      <button
        title="Juntar: peças que completam um inteiro viram um ponto"
        disabled={app.locked || !pickedCell}
        onclick={() => assembly.coarsen()}>Juntar</button
      >
      <button
        class="wide"
        title="Simplificar: peças iguais se agrupam em peças maiores (pelo MDC)"
        disabled={app.locked || !pickedCell}
        onclick={() => assembly.simplify()}>Simplificar</button
      >
    </div>
  {/if}

  <hr />

  <h2>Velocidade</h2>
  <div class="speeds">
    {#each speeds as { speed, label, title } (speed)}
      <button
        title="{title} ({label})"
        class:active={app.speed === speed}
        aria-pressed={app.speed === speed}
        onclick={() => (app.speed = speed)}>{label}</button
      >
    {/each}
  </div>
  <button
    class="stepping"
    class:active={app.stepping}
    aria-pressed={app.stepping}
    title="Parar entre as fases da animação (Espaço avança)"
    onclick={() => (app.stepping = !app.stepping)}>Passo a passo</button
  >
</nav>

<style>
  .toolbar {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 10px;
    overflow-y: auto;
    /* A barra tem 150px: a rolagem não pode comer a largura dos botões. */
    scrollbar-width: thin;
    background: var(--panel);
    border-right: 1px solid var(--line);
  }
  button {
    flex: none;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    line-height: 1;
    cursor: pointer;
  }
  button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  button:disabled {
    color: var(--muted);
    opacity: 0.85;
    cursor: default;
  }
  button:not(:disabled):hover {
    background: var(--control-hover);
  }
  .tools {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .tool {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 10px;
    font-size: 14px;
  }
  svg {
    width: 20px;
    height: 20px;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  h2 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .keypad {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .key {
    height: 40px;
    font-size: 20px;
  }
  .key.zero {
    grid-column: 2;
  }
  .key.var {
    font-style: italic;
  }
  .pieces {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
  }
  .pieces button {
    height: 28px;
    padding: 0;
    font-size: 14px;
  }
  .pieceOps {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .pieceOps button {
    height: 36px;
    font-size: 14px;
  }
  .pieceOps .wide {
    grid-column: span 2;
  }
  .modules {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .modules button {
    height: 32px;
    font-size: 13px;
  }
  .ops {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .ops button {
    height: 48px;
    font-size: 26px;
  }
  .ops button.word {
    font-size: 20px;
  }
  /* Álgebra: três operações a mais (xⁿ, x =, ⚖ =); três por linha, mais baixas, para caber sem rolar. */
  .ops.compact {
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
  }
  .ops.compact button {
    height: 38px;
    padding: 0;
    font-size: 22px;
  }
  .ops.compact button.word {
    font-size: 15px;
  }
  .speeds {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .speeds button,
  .stepping {
    height: 36px;
    font-size: 14px;
  }
  hr {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--line);
    margin: 2px 0;
  }
</style>
