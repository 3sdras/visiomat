<script lang="ts">
  import { mathml } from "$lib/math";
  import { oficina } from "$lib/oficina.svelte";
  import type { Part, Show } from "$lib/types";

  const sheet = $derived(oficina.current);
  const item = $derived(oficina.item);
  const steps = $derived(oficina.steps);
  const total = $derived(steps?.length ?? 0);
  const done = $derived(steps !== null && oficina.shown === total);
  /** Passos com o "Por quê?" aberto. */
  let whys = $state<Set<number>>(new Set());
  let list = $state<HTMLOListElement>();

  // Item novo: os porquês fecham.
  $effect(() => {
    void oficina.index;
    void oficina.level;
    whys = new Set();
  });

  // Passo novo à vista: rola até ele.
  $effect(() => {
    if (oficina.shown > 0) list?.lastElementChild?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  });

  function toggle(i: number) {
    const s = new Set(whys);
    if (s.has(i)) s.delete(i);
    else s.add(i);
    whys = s;
  }
</script>

{#snippet show(s: Show)}
  {#if s.k === "math"}
    <div class="math">{@html mathml(s.node)}</div>
  {:else if s.k === "chips"}
    <div class="chips">
      {#each s.chips as c, i (i)}
        <span class="chip" class:mark={c.mark}>
          {@html mathml(c.node)}
          <span class="sign" class:neg={c.sign === "−"} class:mixed={c.sign === "±"} class:empty={c.sign === null}>{c.sign ?? "?"}</span>
        </span>
      {/each}
    </div>
  {:else if s.k === "lines"}
    <div class="lines">
      {#each s.nodes as n, i (i)}<div class="math">{@html mathml(n)}</div>{/each}
    </div>
  {:else if s.node}
    <div class="answer">{@html mathml(s.node)}</div>
  {:else}
    <div class="answer">{s.text}</div>
  {/if}
{/snippet}

{#snippet text(ps: Part[])}
  {#each ps as p, i (i)}{#if p.k === "text"}{p.t}{:else}{@html mathml(p.node)}{/if}{/each}
{/snippet}

<section class="oficina">
  {#if sheet && item}
    <header>
      <span class="where">{sheet.title} · {sheet.levels[oficina.level].name}</span>
      <p class="intro">{@render text(sheet.intro)}</p>
    </header>
    <div class="top">
      <div class="item">
        <span class="letter">{oficina.letter})</span>
        {#if item.parts}
          <p class="statement">{@render text(item.parts)}</p>
        {:else}
          <div class="expr">{@html mathml(item.node, true)}</div>
          {#if item.cond}<span class="cond">{item.cond}</span>{/if}
        {/if}
      </div>
      {#if sheet.table}
        <table class="table" title="Tabela de consulta">
          <thead>
            <tr>{#each sheet.table[0] as cell, c (c)}<th>{@html mathml(cell)}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each sheet.table.slice(1) as row, r (r)}
              <tr>{#each row as cell, c (c)}<td>{@html mathml(cell)}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
    <nav class="controls">
      <button onclick={() => oficina.move(-1)} disabled={oficina.index === 0} title="Item anterior (←)">◀</button>
      {#if steps === null}
        <button class="main" onclick={() => oficina.next()} title="Mostrar o primeiro passo (Enter)">Ver solução</button>
      {:else}
        <button class="main" onclick={() => oficina.next()} disabled={done} title="Mostrar o próximo passo (Enter)"
          >Próximo passo</button
        >
        <button onclick={() => oficina.all()} disabled={done} title="Mostrar todos os passos">Tudo</button>
        <button onclick={() => oficina.hide()} title="Esconder a solução (Esc)">Esconder</button>
      {/if}
      <button
        onclick={() => oficina.move(1)}
        disabled={oficina.index === oficina.items.length - 1}
        title="Próximo item (→)">▶</button
      >
    </nav>
    {#if steps}
      <span class="count">passo {oficina.shown} de {total}</span>
      <ol class="steps" bind:this={list}>
        {#each steps.slice(0, oficina.shown) as step, i (i)}
          <li class:last={i === oficina.shown - 1}>
            <p class="say">{step.say}</p>
            {#if step.show}{@render show(step.show)}{/if}
            {#if step.why}
              <button class="whyButton" class:active={whys.has(i)} onclick={() => toggle(i)}>Por quê?</button>
              {#if whys.has(i)}<p class="why">{step.why}</p>{/if}
            {/if}
          </li>
        {/each}
      </ol>
    {:else}
      <p class="hint">Resolva no papel. Quando quiser conferir, abra a solução, um passo por vez.</p>
    {/if}
  {:else}
    <p class="hint">Carregando as listas…</p>
  {/if}
</section>

<style>
  .oficina {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
    min-width: 0;
    min-height: 0;
    padding: 22px 28px;
    overflow-y: auto;
    background: var(--bg);
    user-select: text;
  }
  header {
    display: grid;
    gap: 4px;
    text-align: center;
  }
  .where {
    color: var(--muted);
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0.04em;
  }
  .intro {
    margin: 0;
    color: var(--muted);
    font-size: 14px;
    white-space: pre-line;
  }
  :global(.oficina math) {
    font-family: "STIX Two Math", math;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 18px 30px;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--panel);
  }
  .letter {
    color: var(--muted);
    font-size: 22px;
    font-weight: 600;
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 18px;
  }
  .expr {
    font-size: 40px;
  }
  .statement {
    max-width: 640px;
    margin: 0;
    font-size: 24px;
    line-height: 1.5;
  }
  .table {
    border-collapse: collapse;
    font-size: 15px;
    color: var(--muted);
  }
  .table th,
  .table td {
    padding: 2px 10px;
    border: 1px solid var(--line);
    text-align: center;
  }
  .table th {
    color: var(--text);
  }
  .expr :global(math) {
    margin: 0;
  }
  .cond {
    color: var(--muted);
    font-size: 18px;
  }
  .controls {
    display: flex;
    gap: 10px;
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
  .main {
    border-color: var(--accent);
    color: var(--accent);
  }
  .main:disabled {
    border-color: var(--line);
  }
  .count {
    color: var(--muted);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
  .hint {
    margin: 0;
    color: var(--muted);
    font-size: 15px;
  }
  .steps {
    display: grid;
    gap: 12px;
    width: min(760px, 100%);
    margin: 0;
    padding: 0 0 0 26px;
  }
  .steps li {
    padding: 12px 16px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--panel);
  }
  .steps li::marker {
    color: var(--muted);
    font-weight: 600;
  }
  .steps li.last {
    border-color: var(--accent);
  }
  .say {
    margin: 0;
    font-size: 17px;
    line-height: 1.45;
  }
  .math {
    margin-top: 10px;
    font-size: 26px;
  }
  .lines {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 10px;
  }
  .lines .math {
    margin-top: 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 10px;
  }
  .chip {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 8px 14px 6px;
    border: 1.5px solid var(--line);
    border-radius: 10px;
    background: var(--bg);
    font-size: 24px;
  }
  .chip.mark {
    border-color: var(--accent);
  }
  .sign {
    min-width: 26px;
    border-radius: 7px;
    background: var(--pos);
    color: #fff;
    font-size: 16px;
    font-weight: 700;
    text-align: center;
  }
  .sign.neg {
    background: var(--neg);
  }
  .sign.mixed {
    background: var(--accent);
  }
  .sign.empty {
    background: none;
    color: var(--muted);
  }
  .answer {
    display: inline-block;
    margin-top: 10px;
    min-width: 52px;
    padding: 4px 16px;
    border: 2px solid var(--accent);
    border-radius: 12px;
    color: var(--accent);
    font-size: 30px;
    font-weight: 700;
    text-align: center;
  }
  .whyButton {
    height: 28px;
    margin-top: 10px;
    padding: 0 10px;
    font-size: 13px;
  }
  .whyButton.active {
    border-color: var(--accent);
    color: var(--accent);
  }
  .why {
    margin: 8px 0 0;
    color: var(--muted);
    font-size: 15px;
    line-height: 1.45;
  }
</style>
