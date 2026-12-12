import * as api from "./api";
import type { SheetDto, SolutionStep } from "./types";

const KEY = "visiomat.oficina";

type Saved = { on: boolean; sheet: string; level: number; index: number };

function saved(): Saved {
  const fallback = { on: false, sheet: "01", level: 0, index: 0 };
  try {
    return { ...fallback, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
  } catch {
    return fallback;
  }
}

/** Oficina (ESPEC-v7): a lista à vista, o item escolhido e os passos já abertos da solução. */
class Oficina {
  #on = $state(false);
  sheets = $state.raw<SheetDto[]>([]);
  sheet = $state("01");
  level = $state(0);
  index = $state(0);
  /** A solução do item, quando pedida; `shown` passos à vista. */
  steps = $state.raw<SolutionStep[] | null>(null);
  shown = $state(0);
  error = $state<string | null>(null);

  current = $derived(this.sheets.find((s) => s.id === this.sheet) ?? this.sheets[0] ?? null);
  items = $derived(this.current?.levels[this.level]?.items ?? []);
  item = $derived(this.items[this.index] ?? null);
  letter = $derived(String.fromCharCode(97 + this.index));

  constructor() {
    const s = saved();
    this.sheet = s.sheet;
    this.level = s.level;
    this.index = s.index;
    this.on = s.on;
  }

  get on() {
    return this.#on;
  }

  /** Oficina à vista ou não; vale também para as próximas sessões. */
  set on(on: boolean) {
    this.#on = on;
    this.#save();
    if (on && this.sheets.length === 0) void this.#load();
  }

  async #load() {
    try {
      this.sheets = await api.oficinaSheets();
    } catch (e) {
      this.error = String(e);
    }
  }

  #save() {
    const s: Saved = { on: this.#on, sheet: this.sheet, level: this.level, index: this.index };
    localStorage.setItem(KEY, JSON.stringify(s));
  }

  /** Trocar de item fecha a solução (ESPEC-v7 §4). */
  go(sheet: string, level: number, index: number) {
    this.sheet = sheet;
    this.level = level;
    this.index = index;
    this.steps = null;
    this.shown = 0;
    this.error = null;
    this.#save();
  }

  move(delta: number) {
    const i = this.index + delta;
    if (i >= 0 && i < this.items.length) this.go(this.sheet, this.level, i);
  }

  async #fetch(): Promise<SolutionStep[] | null> {
    if (this.steps) return this.steps;
    const at = { sheet: this.sheet, level: this.level, index: this.index };
    const r = await api.oficinaSolution(at.sheet, at.level, at.index);
    // Trocou de item enquanto esperava: a resposta é de outro.
    if (at.sheet !== this.sheet || at.level !== this.level || at.index !== this.index) return null;
    this.error = r.error;
    this.steps = r.steps;
    return r.steps;
  }

  /** Abre o próximo passo (o primeiro, se a solução estava fechada). */
  async next() {
    const steps = await this.#fetch();
    if (steps) this.shown = Math.min(steps.length, this.shown + 1);
  }

  async all() {
    const steps = await this.#fetch();
    if (steps) this.shown = steps.length;
  }

  hide() {
    this.steps = null;
    this.shown = 0;
  }
}

export const oficina = new Oficina();
