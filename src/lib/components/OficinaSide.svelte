<script lang="ts">
  import { oficina } from "$lib/oficina.svelte";

  const levels = $derived(oficina.current?.levels ?? []);
</script>

<!-- Oficina (ESPEC-v7 §4): tópico, nível e a grade de a) a z). -->
<h2>Tópico</h2>
<div class="list">
  {#each oficina.sheets as s (s.id)}
    <button
      class:active={oficina.current?.id === s.id}
      aria-pressed={oficina.current?.id === s.id}
      onclick={() => oficina.go(s.id, 0, 0)}>{s.title}</button
    >
  {/each}
</div>
<hr />
<h2>Nível</h2>
<div class="list">
  {#each levels as l, i (l.name)}
    <button
      class:active={oficina.level === i}
      aria-pressed={oficina.level === i}
      onclick={() => oficina.go(oficina.sheet, i, 0)}>{l.name}</button
    >
  {/each}
</div>
<hr />
<h2>Item</h2>
<div class="grid">
  {#each oficina.items as _, i (i)}
    <button
      class:active={oficina.index === i}
      aria-pressed={oficina.index === i}
      title="Item {String.fromCharCode(97 + i)})"
      onclick={() => oficina.go(oficina.sheet, oficina.level, i)}>{String.fromCharCode(97 + i)}</button
    >
  {/each}
</div>

<style>
  /* Como na barra (Toolbar.svelte): o estilo dela não chega aqui. */
  button {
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
  button:hover {
    background: var(--control-hover);
  }
  h2 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  hr {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--line);
    margin: 2px 0;
  }
  .list {
    display: grid;
    gap: 5px;
  }
  .list button {
    min-height: 32px;
    padding: 6px 8px;
    font-size: 14px;
    text-align: left;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 4px;
  }
  .grid button {
    height: 24px;
    padding: 0;
    border-radius: 7px;
    font-size: 13px;
  }
</style>
