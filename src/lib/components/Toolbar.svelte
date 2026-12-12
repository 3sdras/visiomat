<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import type { SceneView } from "$lib/canvas/view";
  import { OP_SYMBOL, app } from "$lib/state.svelte";
  import { startLesson } from "$lib/lessons";
  import { oficina } from "$lib/oficina.svelte";
  import OficinaSide from "./OficinaSide.svelte";
  import type { Module, OpName, Topic } from "$lib/types";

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
  // Tamanho da peça (ESPEC-v2 §10.1): inteiro, ½ … 1/12, em fração empilhada (os glifos ½ ⅓ … são miúdos demais).
  const PIECE_NAME = ["", "inteiro", "meio", "terço", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono", "décimo", "onze avos", "doze avos"];
  const pieces = Array.from({ length: 12 }, (_, i) => i + 1);

  // Modo Por quê? (ESPEC-v4 §2).
  const topics: { topic: Topic; label: string; op: string }[] = [
    { topic: "fractionOfFraction", label: "Fração de fração", op: "×" },
    { topic: "divideByWhole", label: "Dividir por um inteiro", op: "÷" },
    { topic: "divideByFraction", label: "Dividir por uma fração", op: "÷" },
    { topic: "minusTimesMinus", label: "Menos com menos dá mais", op: "×" },
    { topic: "decimalSquare", label: "0,7² fica menor", op: "²" },
  ];
  /** Faixa das setas por tema (ESPEC-v4 §7); quem decide se vale é o Rust. */
  const MAX: Partial<Record<Topic, number>> = { minusTimesMinus: 5, decimalSquare: 15 };
  const params = $derived(app.params[app.topic]);
  const topicOp = $derived(topics.find((t) => t.topic === app.topic)?.op ?? "");

  function chooseModule(module: Module) {
    app.why = false;
    oficina.on = false;
    app.error = null;
    assembly.setModule(module);
  }

  function chooseWhy() {
    app.why = true;
    oficina.on = false;
    app.error = null;
  }

  function chooseOficina() {
    oficina.on = true;
    app.why = false;
    app.error = null;
  }

  function chooseTopic(topic: Topic) {
    app.topic = topic;
    app.error = null;
  }

  /** As setas só limitam a faixa; quem decide se vale é o Rust. */
  function bump(side: "a" | "b", i: 0 | 1, delta: number) {
    const v = app.params[app.topic][side];
    const max = MAX[app.topic] ?? (i === 0 ? 30 : 10);
    v[i] = Math.min(max, Math.max(1, v[i] + delta));
    app.error = null;
  }

  const kind = $derived(app.mode.kind);
  /** Uma célula (não uma balança) escolhida: pode virar o lado esquerdo de uma balança. */
  const pickedCell = $derived(app.mode.kind === "picked" && !app.equation(app.mode.a));
  const groups = $derived(app.frames.length > 0);
  /** `=` também fecha grupos abertos e avalia um grupo escolhido sozinho (ESPEC-v3 §2). */
  const canEqual = $derived(
    kind === "assembled" ||
      groups ||
      (app.mode.kind === "picked" && app.cell(app.mode.a)?.kind === "assembled"),
  );
</script>

<nav class="toolbar">
  <div class="modules" role="group" aria-label="Módulo">
    {#each modules as { module, label } (module)}
      <button
        title="Módulo {label}"
        class:active={!app.why && !oficina.on && app.scene.module === module}
        aria-pressed={!app.why && !oficina.on && app.scene.module === module}
        disabled={app.locked}
        onclick={() => chooseModule(module)}>{label}</button
      >
    {/each}
    <button
      class="why"
      title="Por quê? Aulas sobre dúvidas que sempre aparecem"
      class:active={app.why && !oficina.on}
      aria-pressed={app.why && !oficina.on}
      disabled={app.locked}
      onclick={chooseWhy}>Por quê?</button
    >
    <button
      title="Oficina: listas de exercícios por tópico, com a solução passo a passo"
      class:active={oficina.on}
      aria-pressed={oficina.on}
      disabled={app.locked}
      onclick={chooseOficina}>Oficina</button
    >
  </div>

  {#snippet number(side: "a" | "b", i: 0 | 1, title: string, shown?: string)}
    <div class="stepper">
      <button title="Diminuir o {title}" aria-label="Diminuir o {title}" onclick={() => bump(side, i, -1)}>−</button>
      <span>{shown ?? params[side][i]}</span>
      <button title="Aumentar o {title}" aria-label="Aumentar o {title}" onclick={() => bump(side, i, 1)}>+</button>
    </div>
  {/snippet}
  {#snippet fraction(side: "a" | "b")}
    <div class="fracEdit">
      {@render number(side, 0, "numerador")}
      <hr class="bar" />
      {@render number(side, 1, "denominador")}
    </div>
  {/snippet}

  {#if oficina.on}
    <hr />
    <OficinaSide />
  {:else if app.why}
    <hr />
    <h2>Tema</h2>
    <div class="topics">
      {#each topics as { topic, label } (topic)}
        <button class:active={app.topic === topic} aria-pressed={app.topic === topic} onclick={() => chooseTopic(topic)}
          >{label}</button
        >
      {/each}
    </div>
    <hr />
    <h2>Números</h2>
    {#if app.topic === "minusTimesMinus"}
      {@render number("a", 0, "primeiro número", `−${params.a[0]}`)}
      <div class="opSign">{topicOp}</div>
      {@render number("b", 0, "segundo número", `−${params.b[0]}`)}
    {:else if app.topic === "decimalSquare"}
      <!-- Décimos mostrados com vírgula: só a escrita, o valor quem trata é o Rust. -->
      {@render number("a", 0, "decimal", `${Math.floor(params.a[0] / 10)},${params.a[0] % 10}`.replace(/,0$/, ""))}
      <div class="opSign">{topicOp}</div>
    {:else}
    {@render fraction("a")}
    <div class="opSign">{topicOp}</div>
    {/if}
    {#if app.topic === "minusTimesMinus" || app.topic === "decimalSquare"}
      <!-- Os números acima bastam. -->
    {:else if app.topic === "divideByWhole"}
      {@render number("b", 0, "divisor")}
    {:else}
      {@render fraction("b")}
    {/if}
    <button class="start" onclick={startLesson}>Começar</button>
  {:else}

  <div class="icons">
    <button
      class:active={app.tool === "select"}
      title="Selecionar e arrastar (V)"
      aria-label="Selecionar"
      onclick={() => (app.tool = "select")}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M5 3l14 8-6 1.5L10 19z" />
      </svg>
    </button>
    <button
      class:active={app.tool === "zoom"}
      title="Zoom: clique aproxima, Alt+clique afasta (Z)"
      aria-label="Zoom"
      onclick={() => (app.tool = "zoom")}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="10" cy="10" r="6" />
        <path d="M14.5 14.5L20 20" />
      </svg>
    </button>
    <button title="Centralizar: voltar a câmera ao início" aria-label="Centralizar" onclick={() => view.resetCamera()}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="7" />
        <circle cx="12" cy="12" r="1.5" />
        <path d="M12 2v4M12 18v4M2 12h4M18 12h4" />
      </svg>
    </button>
  </div>
  <!-- Histórico de 10 passos por módulo (ESPEC-v3 §4). -->
  <div class="icons">
    <button
      title="Apagar tudo (Desfazer traz de volta)"
      aria-label="Apagar tudo"
      disabled={app.locked}
      onclick={() => assembly.clearAll()}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5" />
      </svg>
    </button>
    <button
      title="Desfazer (⌘Z)"
      aria-label="Desfazer"
      disabled={app.locked || !app.scene.canUndo}
      onclick={() => assembly.undo()}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M9 14L4 9l5-5M4 9h11a5 5 0 0 1 0 10h-4" />
      </svg>
    </button>
    <button
      title="Refazer (⇧⌘Z)"
      aria-label="Refazer"
      disabled={app.locked || !app.scene.canRedo}
      onclick={() => assembly.redo()}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M15 14l5-5-5-5M20 9H9a5 5 0 0 0 0 10h4" />
      </svg>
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
          aria-label="Peça: {PIECE_NAME[p]}"
          class:active={app.piece === p}
          aria-pressed={app.piece === p}
          onclick={() => (app.piece = p)}
          >{#if p === 1}1{:else}<span class="frac"><span>1</span><span>{p}</span></span>{/if}</button
        >
      {/each}
    </div>
  {/if}

  <hr />

  <div class="ops">
    {#each algebra ? [...ops, ...algebraOps] : ops as { op, title, label } (op)}
      <button
        {title}
        class:active={app.chosenOp === op}
        class:word={label !== undefined}
        disabled={app.locked || (kind !== "picked" && kind !== "awaitingB")}
        onclick={() => assembly.op(op)}>{label ?? OP_SYMBOL[op]}</button
      >
    {/each}
    <button
      title="Oposto"
      class:active={kind === "awaitingNeg"}
      disabled={app.locked || (kind !== "idle" && kind !== "awaitingNeg" && kind !== "awaitingB")}
      onclick={() => assembly.neg()}>±</button
    >
    <button title="Igual" disabled={app.locked || !canEqual} onclick={() => assembly.equals()}>=</button>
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
  {#if !fractions}
    <!-- Grupos e potências (ESPEC-v3 §2 e §3): colchetes e chaves vêm sozinhos, pela profundidade. -->
    <div class="extra">
      <button
        title="Abre um grupo ( — por fora dele, [ ] e depois {'{ }'}"
        class:active={groups}
        disabled={app.locked || (kind !== "idle" && kind !== "awaitingB" && kind !== "awaitingNeg")}
        onclick={() => assembly.open()}>(</button
      >
      <button
        title="Fecha o grupo )"
        disabled={app.locked || !groups || (kind !== "picked" && kind !== "assembled")}
        onclick={() => assembly.close()}>)</button
      >
      <button
        class="word"
        title="Ao quadrado"
        disabled={app.locked || kind !== "picked"}
        onclick={() => assembly.power(2)}>x²</button
      >
      <button
        class="word"
        title="Ao cubo"
        disabled={app.locked || kind !== "picked"}
        onclick={() => assembly.power(3)}>x³</button
      >
    </div>
  {/if}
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
  {/if}
</nav>

<style>
  .toolbar {
    display: flex;
    flex-direction: column;
    gap: 6px;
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
  /* Ferramentas e histórico: três ícones por linha. */
  .icons {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
  }
  .icons button {
    display: grid;
    place-items: center;
    height: 30px;
    padding: 0;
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
    height: 36px;
    font-size: 20px;
  }
  .key.zero {
    grid-column: 2;
  }
  .key.var {
    font-style: italic;
  }
  /* Quatro por linha: no Frações a barra precisa caber em 1280×800 sem rolar. */
  .pieces {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }
  .pieces button {
    display: grid;
    place-items: center;
    height: 44px;
    padding: 0;
    font-size: 19px;
  }
  .frac {
    display: grid;
    justify-items: center;
    font-size: 15px;
  }
  .frac span:last-child {
    min-width: 1.3em;
    margin-top: 2px;
    padding-top: 2px;
    border-top: 1.5px solid currentColor;
    text-align: center;
  }
  .pieceOps {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .pieceOps button {
    height: 34px;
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
  /* Sem padding: numa janela baixa a barra de rolagem estreita a barra e não pode cortar o nome. */
  /* Seis módulos em três linhas: mais baixos, para a barra do Frações caber em 1280×800. */
  .modules button {
    height: 28px;
    padding: 0;
    font-size: 13px;
  }
  .topics {
    display: grid;
    gap: 6px;
  }
  .topics button {
    min-height: 40px;
    padding: 6px 8px;
    font-size: 14px;
    line-height: 1.2;
  }
  .fracEdit {
    display: grid;
    gap: 4px;
  }
  .fracEdit .bar {
    margin: 0 18px;
    border-top: 2px solid var(--text);
  }
  .stepper {
    display: grid;
    grid-template-columns: 34px 1fr 34px;
    align-items: center;
    gap: 4px;
  }
  .stepper button {
    height: 32px;
    padding: 0;
    font-size: 18px;
  }
  .stepper span {
    text-align: center;
    font-size: 22px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .opSign {
    text-align: center;
    font-size: 24px;
    font-weight: 700;
    color: var(--muted);
  }
  .start {
    height: 40px;
    margin-top: 6px;
    border-color: var(--accent);
    color: var(--accent);
    font-size: 16px;
  }
  /* Três por linha em todos os módulos, para a barra caber em 1280×800 sem rolar. */
  .ops {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
  }
  .ops button {
    height: 38px;
    padding: 0;
    font-size: 22px;
  }
  .ops button.word {
    font-size: 15px;
  }
  .extra {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
  }
  .extra button {
    height: 38px;
    padding: 0;
    font-size: 22px;
  }
  .extra button.word {
    font-size: 16px;
  }
  hr {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--line);
    margin: 2px 0;
  }
</style>
