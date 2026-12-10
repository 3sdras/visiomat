<script lang="ts">
  import type { Assembly } from "$lib/assembly";
  import { app } from "$lib/state.svelte";

  let { assembly }: { assembly: Assembly } = $props();

  const status = $derived(app.status);
</script>

<footer class="status {status.level}">
  <span class="dot"></span>
  <span>{status.message || "Pronto"}</span>
  {#if app.checkTarget && !app.error}
    <button title="Substituir x nos lados originais da balança" onclick={() => assembly.check()}>Conferir</button>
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
