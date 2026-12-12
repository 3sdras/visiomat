<script lang="ts">
  import { onMount } from "svelte";
  import { Assembly } from "$lib/assembly";
  import { Isolation } from "$lib/isolation";
  import { app } from "$lib/state.svelte";
  import { SceneView } from "$lib/canvas/view";
  import type { OpName } from "$lib/types";
  import { nextStep, prevStep } from "$lib/lessons";
  import Canvas from "$lib/components/Canvas.svelte";
  import Lesson from "$lib/components/Lesson.svelte";
  import Oficina from "$lib/components/Oficina.svelte";
  import { oficina } from "$lib/oficina.svelte";
  import Panel from "$lib/components/Panel.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import Toolbar from "$lib/components/Toolbar.svelte";

  const view = new SceneView({
    click: (id) => assembly.clickCell(id),
    background: () => assembly.cancel(),
    move: (id, x, y) => assembly.move(id, x, y),
    open: (id) => isolation.open(id),
    openChild: (id) => isolation.openChild(id),
    step: (at) => (app.step = at),
  });
  const assembly: Assembly = new Assembly(view);
  const isolation: Isolation = new Isolation(view);

  onMount(() => assembly.load());

  const OP_KEYS: Record<string, OpName> = { "+": "add", "-": "sub", "*": "mul", "/": "div" };
  /** Só no módulo Álgebra (ESPEC-v2 §6). */
  const ALGEBRA_OPS: Record<string, OpName> = { "^": "pow", s: "subst", S: "subst" };

  /** Teclado (ESPEC §5). */
  function onKeydown(e: KeyboardEvent) {
    const t = e.target;
    if (t instanceof HTMLInputElement || t instanceof HTMLSelectElement) return;
    const k = e.key;
    // Oficina (ESPEC-v7): ← → trocam de item; Enter abre o próximo passo; Esc esconde a solução.
    if (oficina.on) {
      if (e.metaKey || e.ctrlKey) return;
      if (k === "ArrowLeft") oficina.move(-1);
      else if (k === "ArrowRight") oficina.move(1);
      else if (k === "Enter" || k === " ") void oficina.next();
      else if (k === "Escape") oficina.hide();
      else return;
      e.preventDefault();
      return;
    }
    // Modo Por quê? (ESPEC-v4 §2): só avançar e voltar.
    if (app.why) {
      if (e.metaKey || e.ctrlKey) return;
      if (k === " " || k === "ArrowRight" || k === "Enter") nextStep();
      else if (k === "ArrowLeft") prevStep();
      else return;
      e.preventDefault();
      return;
    }
    // Desfazer e refazer (ESPEC-v3 §4).
    if ((e.metaKey || e.ctrlKey) && (k === "z" || k === "Z") && !app.isolation) {
      if (e.shiftKey) assembly.redo();
      else assembly.undo();
      e.preventDefault();
      return;
    }
    if (e.metaKey || e.ctrlKey) return;
    if (k === "v" || k === "V") app.tool = "select";
    else if (k === "z" || k === "Z") app.tool = "zoom";
    else if ((k === " " || k === "ArrowRight") && app.step) view.nextStep();
    else if (app.isolation) {
      // No isolamento só Esc (sobe um nível) faz algo além das ferramentas.
      if (k !== "Escape") return;
      isolation.up();
    } else if (/^[0-9]$/.test(k)) assembly.newCell(Number(k));
    else if (k in OP_KEYS) assembly.op(OP_KEYS[k]);
    else if (k === "(") assembly.open();
    else if (k === ")") assembly.close();
    else if (app.scene.module === "algebra" && (k === "x" || k === "X")) assembly.newVar();
    else if (app.scene.module === "algebra" && k in ALGEBRA_OPS) assembly.op(ALGEBRA_OPS[k]);
    else if (app.scene.module === "algebra" && (k === "b" || k === "B")) assembly.balance();
    else if (k === "Enter" || k === "=") assembly.equals();
    else if (k === "Escape") {
      if (app.animating) view.skipReaction();
      else assembly.cancel();
    }
    else if (k === "Delete" || k === "Backspace") assembly.remove();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  <Toolbar {view} {assembly} />
  <!-- A cena fica montada por baixo da aula: voltar a ela não recria nada. -->
  <div class="main">
    <Canvas {view} {isolation} />
    {#if oficina.on}
      <div class="over"><Oficina /></div>
    {:else if app.why}
      <div class="over"><Lesson /></div>
    {/if}
  </div>
  {#if !app.why && !oficina.on}
    <Panel {view} {assembly} />
  {/if}
  <StatusBar {assembly} />
</div>

<style>
  :global(html, body) {
    margin: 0;
    height: 100%;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
    user-select: none;
  }
  .main {
    position: relative;
    display: grid;
    min-width: 0;
    min-height: 0;
  }
  .over {
    position: absolute;
    inset: 0;
    display: grid;
  }
  /* As cores (--bg, --panel, --text…) vêm da paleta à vista (ESPEC-v5): palettes.svelte.ts. */
  .app {
    display: grid;
    grid-template-columns: 150px 1fr auto;
    grid-template-rows: 1fr 32px;
    height: 100vh;
    color: var(--text);
  }
</style>
