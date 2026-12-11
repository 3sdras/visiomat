import { applyColors } from "./canvas/theme";
import { styles } from "./styles.svelte";
import {
  BUILT_IN,
  STYLE_PALETTES,
  colorsOf,
  luminance,
  parsePalette,
  type Colors,
  type ExtraRole,
  type MainRole,
  type Palette,
} from "./palette";

const ACTIVE_KEY = "visiomat.palette";
const CUSTOM_KEY = "visiomat.palettes";

/** Variáveis CSS da interface, por papel (ESPEC-v5 §3). */
const CSS_VARS: [string, keyof Colors][] = [
  ["--bg", "background"],
  ["--panel", "panel"],
  ["--control", "control"],
  ["--control-hover", "controlHover"],
  ["--line", "line"],
  ["--text", "text"],
  ["--muted", "muted"],
  ["--accent", "accent"],
  ["--pos", "pos"],
  ["--neg", "neg"],
  ["--ok", "ok"],
  ["--warning", "warning"],
  ["--error", "error"],
];

function loadCustom(): Palette[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(CUSTOM_KEY) ?? "[]");
    if (!Array.isArray(list)) return [];
    return list.map(parsePalette).filter((p): p is Palette => p !== null);
  } catch {
    return [];
  }
}

/** Paletas de cores (ESPEC-v5): as prontas, as do usuário (salvas entre sessões) e a em edição. */
class Palettes {
  custom = $state<Palette[]>(loadCustom());
  #activeId = $state(localStorage.getItem(ACTIVE_KEY) ?? BUILT_IN[0].id);
  /** Paleta em edição, com prévia ao vivo; null fora do editor. */
  draft = $state<Palette | null>(null);
  /** Muda a cada troca de cores: os canvas redesenham. */
  version = $state(0);

  constructor() {
    this.apply();
  }

  get all(): Palette[] {
    return [...BUILT_IN, ...this.custom];
  }

  get active(): Palette {
    return this.all.find((p) => p.id === this.#activeId) ?? BUILT_IN[0];
  }

  /** Paleta à vista: a do estilo (Microscópio e Caixas têm cores fixas) ou, no Clássico, a em edição ou a escolhida. */
  get shown(): Palette {
    if (styles.id !== "classic") return STYLE_PALETTES[styles.id];
    return this.draft ?? this.active;
  }

  /** O estilo mudou: as cores à vista também. */
  restyle() {
    this.draft = null;
    this.apply();
  }

  use(id: string) {
    this.#activeId = id;
    localStorage.setItem(ACTIVE_KEY, id);
    this.apply();
  }

  /** Abre o editor: numa cópia nova da paleta (`copy`) ou na própria (só as do usuário). */
  edit(p: Palette, copy: boolean) {
    const draft = $state.snapshot(p) as Palette;
    if (copy) {
      draft.id = `custom-${Date.now()}`;
      draft.name = `${p.name} (cópia)`;
      delete draft.builtIn;
    }
    this.draft = draft;
    this.apply();
  }

  setMain(role: MainRole, hex: string) {
    if (!this.draft) return;
    this.draft.base[role] = hex;
    this.apply();
  }

  /** `hex` null: a cor volta a ser automática. */
  setExtra(role: ExtraRole, hex: string | null) {
    if (!this.draft) return;
    if (hex === null) delete this.draft.extra[role];
    else this.draft.extra[role] = hex;
    this.apply();
  }

  save() {
    const draft = this.draft;
    if (!draft) return;
    const p = $state.snapshot(draft) as Palette;
    p.name = p.name.trim() || "Sem nome";
    const i = this.custom.findIndex((c) => c.id === p.id);
    this.custom = i < 0 ? [...this.custom, p] : this.custom.map((c) => (c.id === p.id ? p : c));
    this.persist();
    this.draft = null;
    this.use(p.id);
  }

  cancel() {
    this.draft = null;
    this.apply();
  }

  remove(id: string) {
    this.custom = this.custom.filter((p) => p.id !== id);
    this.persist();
    if (this.#activeId === id) this.use(BUILT_IN[0].id);
  }

  private persist() {
    localStorage.setItem(CUSTOM_KEY, JSON.stringify($state.snapshot(this.custom)));
  }

  /** Leva as cores à vista ao canvas e à interface. */
  private apply() {
    const c = colorsOf(this.shown);
    applyColors(c);
    const root = document.documentElement.style;
    for (const [v, role] of CSS_VARS) root.setProperty(v, c[role]);
    // Controles nativos (seletor de cor, barras de rolagem) claros ou escuros conforme o fundo.
    root.colorScheme = luminance(c.background) > 0.4 ? "light" : "dark";
    this.version++;
  }
}

export const palettes = new Palettes();
