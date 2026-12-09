<script lang="ts">
  import { app } from "$lib/state.svelte";

  const status = $derived(app.status);
</script>

<footer class="status {status.level}">
  <span class="dot"></span>
  <span>{status.message || "Pronto"}</span>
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
