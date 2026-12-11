<script lang="ts">
  import { palettes } from "$lib/palettes.svelte";
  import { EXTRA, MAIN, ROLE_LABEL, automatic, colorsOf, tooSimilar, type Palette } from "$lib/palette";

  let { onclose }: { onclose: () => void } = $props();

  /** Paleta com o Apagar pedindo confirmação (segundo clique apaga). */
  let confirming = $state<string | null>(null);

  const draft = $derived(palettes.draft);
  const active = $derived(palettes.active);
  const similar = $derived(draft ? tooSimilar(draft.base.pos, draft.base.neg) : false);
  const SWATCHES = ["background", "cell", "pos", "neg", "accent"] as const;

  function close() {
    palettes.cancel();
    onclose();
  }

  function remove(p: Palette) {
    if (confirming !== p.id) {
      confirming = p.id;
      return;
    }
    confirming = null;
    palettes.remove(p.id);
  }
</script>

<div class="colors" role="dialog" aria-label="Cores">
  <header>
    <h2>{draft ? "Editar cores" : "Cores"}</h2>
    <button class="close" title="Fechar" aria-label="Fechar" onclick={close}>✕</button>
  </header>

  {#if draft}
    <label class="name">
      <span>Nome</span>
      <input type="text" bind:value={draft.name} maxlength="40" />
    </label>
    <div class="roles">
      {#each MAIN as role (role)}
        <label>
          <input type="color" value={draft.base[role]} oninput={(e) => palettes.setMain(role, e.currentTarget.value)} />
          <span>{ROLE_LABEL[role]}</span>
        </label>
      {/each}
    </div>
    {#if similar}
      <p class="warn">Positivo e negativo estão parecidos demais: fica difícil distinguir os glóbulos.</p>
    {/if}
    <details>
      <summary>Mais cores</summary>
      <p class="hint">Sem ajuste, cada uma sai das cores principais.</p>
      <div class="roles">
        {#each EXTRA as role (role)}
          {@const fixed = draft.extra[role] !== undefined}
          <label class:auto={!fixed}>
            <input
              type="color"
              value={draft.extra[role] ?? automatic(draft, role)}
              oninput={(e) => palettes.setExtra(role, e.currentTarget.value)}
            />
            <span>{ROLE_LABEL[role]}</span>
            {#if fixed}
              <button
                class="reset"
                title="Voltar à cor automática"
                aria-label="Voltar à cor automática: {ROLE_LABEL[role]}"
                onclick={(e) => {
                  e.preventDefault();
                  palettes.setExtra(role, null);
                }}>↺</button
              >
            {/if}
          </label>
        {/each}
      </div>
    </details>
    <footer>
      <button onclick={() => palettes.cancel()}>Cancelar</button>
      <button class="primary" onclick={() => palettes.save()}>Salvar</button>
    </footer>
  {:else}
    <ul>
      {#each palettes.all as p (p.id)}
        {@const c = colorsOf(p)}
        <li class:active={p.id === active.id}>
          <button class="pick" aria-pressed={p.id === active.id} onclick={() => palettes.use(p.id)}>
            <span class="swatches">
              {#each SWATCHES as role (role)}
                <span style:background={c[role]}></span>
              {/each}
            </span>
            <span class="label">{p.name}</span>
          </button>
          <span class="actions">
            <button title="Nova paleta a partir de {p.name}" onclick={() => palettes.edit(p, true)}>Duplicar</button>
            {#if !p.builtIn}
              <button title="Mudar o nome e as cores" onclick={() => palettes.edit(p, false)}>Editar</button>
              <button class="danger" title="Apagar {p.name}" onclick={() => remove(p)}
                >{confirming === p.id ? "Apagar mesmo?" : "Apagar"}</button
              >
            {/if}
          </span>
        </li>
      {/each}
    </ul>
    <p class="hint">As prontas não mudam: duplique uma para criar a sua.</p>
  {/if}
</div>

<style>
  .colors {
    position: fixed;
    right: 12px;
    bottom: 40px;
    z-index: 10;
    display: grid;
    gap: 10px;
    width: 420px;
    max-height: calc(100vh - 60px);
    overflow-y: auto;
    padding: 14px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 8px 30px rgb(0 0 0 / 0.35);
    font-size: 14px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  button {
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  button:hover {
    background: var(--control-hover);
  }
  .close {
    border: none;
    background: none;
    color: var(--muted);
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: 6px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 8px;
  }
  li.active {
    border-color: var(--accent);
  }
  .pick {
    display: flex;
    align-items: center;
    gap: 10px;
    height: auto;
    padding: 0;
    border: none;
    background: none;
    text-align: left;
  }
  .pick:hover {
    background: none;
  }
  li.active .label {
    color: var(--accent);
    font-weight: 600;
  }
  .swatches {
    display: flex;
    border: 1px solid var(--line);
    border-radius: 5px;
    overflow: hidden;
  }
  .swatches span {
    width: 16px;
    height: 20px;
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  .danger {
    color: var(--error);
  }
  .name {
    display: grid;
    gap: 4px;
    color: var(--muted);
    font-size: 12px;
  }
  .name input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: 14px;
  }
  .roles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px 10px;
  }
  .roles label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .roles label span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .roles label.auto span {
    color: var(--muted);
  }
  input[type="color"] {
    flex: none;
    width: 30px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: none;
    cursor: pointer;
  }
  .reset {
    flex: none;
    height: 20px;
    padding: 0 6px;
  }
  details summary {
    cursor: pointer;
    color: var(--muted);
  }
  details[open] summary {
    margin-bottom: 6px;
  }
  .hint {
    margin: 0 0 6px;
    color: var(--muted);
    font-size: 12px;
  }
  .warn {
    margin: 0;
    color: var(--warning);
    font-size: 13px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .primary {
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }
</style>
