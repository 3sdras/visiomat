import { oficina } from "./oficina.svelte";
import type { CellDto, EquationDto, Lesson, Level, Module, OpenedDto, OpName, SceneDto, StatusDto, Topic } from "./types";

export type Tool = "select" | "zoom";

/** Velocidades da animação (multiplicam o tempo das reações). */
export const SPEEDS = [1, 0.5, 0.2] as const;
export type Speed = (typeof SPEEDS)[number];
const SPEED_KEY = "visiomat.speed";
const STEPPING_KEY = "visiomat.stepping";
const MODULE_KEY = "visiomat.module";
const PANEL_KEY = "visiomat.panel";
const WHY_KEY = "visiomat.why";

/** Números de um tema do modo Por quê?: `[numerador, denominador]` (ESPEC-v4 §4). */
export type LessonParams = { a: [number, number]; b: [number, number] };

/** Módulo da última sessão (ESPEC-v2 §2); Inteiros na primeira vez. */
export function savedModule(): Module {
  const m = localStorage.getItem(MODULE_KEY);
  return m === "algebra" || m === "mystery" || m === "fractions" ? m : "integers";
}

export function saveModule(m: Module) {
  localStorage.setItem(MODULE_KEY, m);
}

/** Painel direito aberto ou recolhido, por módulo; por padrão aberto só no Mistério (os controles do jogo). */
function savedPanel(): Record<Module, boolean> {
  const defaults = { integers: false, algebra: false, mystery: true, fractions: false };
  try {
    return { ...defaults, ...JSON.parse(localStorage.getItem(PANEL_KEY) ?? "{}") };
  } catch {
    return defaults;
  }
}

function savedSpeed(): Speed {
  const v = Number(localStorage.getItem(SPEED_KEY));
  return SPEEDS.find((s) => s === v) ?? 1;
}

/** Estados da montagem (ESPEC §5). */
export type Mode =
  | { kind: "idle" }
  | { kind: "picked"; a: number }
  | { kind: "awaitingB"; a: number; op: OpName }
  /** `then`: o ± veio no meio da conta (`2 × ± 3`); o oposto montado vira o B dela. */
  | { kind: "awaitingNeg"; then?: { a: number; op: OpName } }
  /** A escolhida, botão `⚖ =`: falta o lado direito da balança. */
  | { kind: "awaitingEq"; a: number }
  /** `mother` pode ser uma balança com os dois lados montados. */
  | { kind: "assembled"; mother: number };

/** Grupo aberto com `(` (ESPEC-v3 §2): o estado de fora, retomado com o grupo no `)`. */
export type Frame = Extract<Mode, { kind: "idle" | "awaitingB" | "awaitingNeg" }>;

/** A célula A e a operação que esperam um grupo, se houver. */
function waiting(f: Mode): { a: number; op: OpName } | null {
  if (f.kind === "awaitingB") return f;
  if (f.kind === "awaitingNeg") return f.then ?? null;
  return null;
}

export const OP_SYMBOL: Record<OpName, string> = {
  add: "+",
  sub: "−",
  mul: "×",
  div: "÷",
  pow: "^",
  subst: "x =",
};

/** Um nível do modo isolamento (ESPEC §5): a célula aberta e o que o Rust mandou dela. */
export interface IsolationLevel {
  id: number;
  value: string;
  label: string;
  opened: OpenedDto;
}

/** `info` só existe na UI: prompts neutros da montagem. */
export interface UiStatus {
  level: Level | "info";
  message: string;
}

/** Espelho do estado do Rust mais o estado puramente visual da UI. */
class AppState {
  scene = $state.raw<SceneDto>({
    module: savedModule(),
    cells: [],
    equations: [],
    game: null,
    status: { level: "ok", message: "" },
    canUndo: false,
    canRedo: false,
  });
  mode = $state.raw<Mode>({ kind: "idle" });
  /** Grupos abertos, de fora para dentro. */
  frames = $state.raw<Frame[]>([]);
  /** Último erro de regra; vale até a próxima ação do usuário. */
  error = $state.raw<StatusDto | null>(null);
  tool = $state<Tool>("select");
  /** Módulo Frações: tamanho da peça das células novas e da lupa (1 = inteiro). */
  piece = $state(1);
  #speed = $state<Speed>(savedSpeed());
  #stepping = $state(localStorage.getItem(STEPPING_KEY) === "1");
  #panel = $state(savedPanel());
  /** Passo a passo: reação parada depois da fase `n` de `total`. */
  step = $state.raw<{ n: number; total: number } | null>(null);
  /** Reação em curso: a entrada do usuário fica bloqueada. */
  animating = $state(false);
  /** Trilha do modo isolamento (`cena › 16 › 8`); null fora dele. */
  isolation = $state.raw<IsolationLevel[] | null>(null);
  #why = $state(localStorage.getItem(WHY_KEY) === "1");
  topic = $state<Topic>("fractionOfFraction");
  /** Exemplos iniciais de cada tema. */
  params = $state<Record<Topic, LessonParams>>({
    fractionOfFraction: { a: [3, 4], b: [5, 3] },
    divideByWhole: { a: [3, 4], b: [2, 1] },
    divideByFraction: { a: [3, 4], b: [1, 2] },
    minusTimesMinus: { a: [3, 1], b: [2, 1] },
    decimalSquare: { a: [7, 10], b: [1, 1] },
  });
  lesson = $state.raw<Lesson | null>(null);
  /** Etapa à vista da aula. */
  lessonStep = $state(0);
  /** Muda a cada Começar e Recomeçar: a primeira etapa anima desde o vazio. */
  lessonRun = $state(0);
  /** Montar, criar e apagar ficam bloqueados durante a reação e no isolamento. */
  locked = $derived(this.animating || this.isolation !== null);
  topLevel = $derived(this.scene.cells.filter((c) => c.topLevel));
  /** Célula (ou balança) escolhida como A, se houver. */
  picked = $derived.by(() => {
    const m = this.mode;
    if (m.kind === "picked" || m.kind === "awaitingEq") return m.a;
    return this.#waiting?.a ?? null;
  });
  /** Operação que espera o B. */
  chosenOp = $derived(this.#waiting?.op ?? null);
  /** A e operação à espera: as do estado atual, ou as de fora de um grupo recém-aberto. */
  get #waiting() {
    const m = this.mode;
    const outer = this.frames.at(-1);
    return waiting(m) ?? (m.kind === "idle" && outer ? waiting(outer) : null);
  }
  /** Balança cujo Conferir está à mão: a escolhida, ou a única coisa na cena (ESPEC-v2 §8). */
  checkTarget = $derived.by((): EquationDto | null => {
    if (this.locked) return null;
    const m = this.mode;
    const only = this.topLevel.length === 0 && this.scene.equations.length === 1;
    const eq =
      m.kind === "picked"
        ? this.equation(m.a)
        : m.kind === "idle" && only
          ? this.scene.equations[0]
          : undefined;
    return eq?.checkable ? eq : null;
  });
  status = $derived.by((): UiStatus => {
    if (this.error) return this.error;
    if (oficina.on) {
      if (oficina.error) return { level: "error", message: oficina.error };
      const where = oficina.current ? `${oficina.current.title}, ${oficina.letter})` : "Oficina";
      return { level: "info", message: `${where} — ← → troca de item; Enter abre o próximo passo; Esc esconde` };
    }
    if (this.why) {
      if (!this.lesson) return { level: "info", message: "Escolha um tema e os números, depois clique em Começar" };
      const last = this.lessonStep === this.lesson.steps.length - 1;
      const hint = last ? "fim — Recomeçar ou outro exemplo" : "clique, Espaço ou → avança; ← volta";
      return { level: "info", message: `${this.lesson.title} — ${hint}` };
    }
    const iso = this.isolation?.at(-1);
    if (iso) {
      const hint = this.step
        ? `— passo ${this.step.n} de ${this.step.total}: Espaço avança, Esc volta`
        : this.animating
          ? "…"
          : "— duplo clique abre um filho, Esc volta";
      return { level: "info", message: `${iso.label} ${hint}` };
    }
    const m = this.mode;
    const value = (id: number) => this.cell(id)?.value ?? "?";
    if (this.frames.length > 0) return { level: "info", message: this.framed(m, value) };
    switch (m.kind) {
      case "picked": {
        const eq = this.equation(m.a);
        if (eq) return eq.verdict ?? { level: "info", message: `${eq.label} — escolha + − × ÷` };
        return { level: "info", message: `${value(m.a)} _` };
      }
      case "awaitingB": {
        const eq = this.equation(m.a);
        if (eq) return { level: "info", message: `${eq.label} — ${OP_SYMBOL[m.op]} _ dos dois lados` };
        if (m.op === "subst") return { level: "info", message: `${value(m.a)} [x = _]` };
        return { level: "info", message: `${value(m.a)} ${OP_SYMBOL[m.op]} _` };
      }
      case "awaitingNeg": {
        if (!m.then) return { level: "info", message: "−_" };
        const { a, op } = m.then;
        const eq = this.equation(a);
        if (eq) return { level: "info", message: `${eq.label} — ${OP_SYMBOL[op]} (−_) dos dois lados` };
        if (op === "subst") return { level: "info", message: `${value(a)} [x = −_]` };
        return { level: "info", message: `${value(a)} ${OP_SYMBOL[op]} (−_)` };
      }
      case "awaitingEq":
        return { level: "info", message: `${value(m.a)} = _` };
      case "assembled": {
        const label = this.cell(m.mother)?.label ?? this.equation(m.mother)?.label ?? "";
        if (this.step) {
          const { n, total } = this.step;
          return { level: "info", message: `${label} — passo ${n} de ${total}: Espaço avança, Esc pula` };
        }
        return this.animating
          ? { level: "info", message: `${label} … (Esc pula)` }
          : { level: "ok", message: `${label} — clique em =` };
      }
      case "idle": {
        const g = this.scene.game;
        if (g?.active && !g.solved && !this.scene.status.message) {
          return { level: "info", message: "Quanto vale a caixa? Chute no painel ou opere dos dois lados" };
        }
        return this.scene.status;
      }
    }
  });

  /** Status com grupo aberto: `2 × (3 + 4 — ) fecha o grupo`. */
  private framed(m: Mode, value: (id: number) => string) {
    const outer = this.frames
      .map((f) => {
        const w = waiting(f);
        const neg = f.kind === "awaitingNeg" ? "−(" : "";
        return w ? `${value(w.a)} ${OP_SYMBOL[w.op]} ${neg}(` : `${neg}(`;
      })
      .join("");
    const inner =
      m.kind === "assembled"
        ? `${this.cell(m.mother)?.label ?? ""} — ) fecha o grupo`
        : m.kind === "picked"
          ? `${value(m.a)} — escolha a operação ou )`
          : m.kind === "awaitingB"
            ? `${value(m.a)} ${OP_SYMBOL[m.op]} _`
            : m.kind === "awaitingNeg"
              ? m.then
                ? `${value(m.then.a)} ${OP_SYMBOL[m.then.op]} (−_)`
                : "−_"
              : "_";
    return outer + inner;
  }

  get speed() {
    return this.#speed;
  }

  /** Escolha do usuário; vale também para as próximas sessões. */
  set speed(s: Speed) {
    this.#speed = s;
    localStorage.setItem(SPEED_KEY, String(s));
  }

  get stepping() {
    return this.#stepping;
  }

  /** Passo a passo ligado ou não; vale também para as próximas sessões. */
  set stepping(on: boolean) {
    this.#stepping = on;
    localStorage.setItem(STEPPING_KEY, on ? "1" : "0");
  }

  /** Modo Por quê? (ESPEC-v4 §2); vale também para as próximas sessões. */
  get why() {
    return this.#why;
  }

  set why(on: boolean) {
    this.#why = on;
    localStorage.setItem(WHY_KEY, on ? "1" : "0");
  }

  get panelOpen() {
    return this.#panel[this.scene.module];
  }

  /** Abre ou recolhe o painel do módulo atual; vale também para as próximas sessões. */
  set panelOpen(open: boolean) {
    this.#panel = { ...this.#panel, [this.scene.module]: open };
    localStorage.setItem(PANEL_KEY, JSON.stringify(this.#panel));
  }

  cell(id: number): CellDto | undefined {
    return this.scene.cells.find((c) => c.id === id);
  }

  equation(id: number): EquationDto | undefined {
    return this.scene.equations.find((e) => e.id === id);
  }

  /** Aplica a resposta de um comando: a cena do Rust substitui a atual. */
  async run(request: Promise<SceneDto>): Promise<SceneDto | null> {
    try {
      const scene = await request;
      if (scene.status.level === "error") {
        // Erro de regra: a cena não mudou, então o status anterior continua valendo.
        this.error = scene.status;
        this.scene = { ...scene, status: this.scene.status };
      } else {
        this.scene = scene;
      }
      return scene;
    } catch (e) {
      this.error = { level: "error", message: `falha ao falar com o motor: ${e}` };
      return null;
    }
  }
}

export const app = new AppState();
