import type { CellDto, Level, OpName, SceneDto, StatusDto } from "./types";

export type Tool = "select" | "zoom";

/** Estados da montagem (ESPEC §5). */
export type Mode =
  | { kind: "idle" }
  | { kind: "picked"; a: number }
  | { kind: "awaitingB"; a: number; op: OpName }
  | { kind: "awaitingNeg" }
  | { kind: "assembled"; mother: number };

export const OP_SYMBOL: Record<OpName, string> = { add: "+", sub: "−", mul: "×", div: "÷" };

/** `info` só existe na UI: prompts neutros da montagem. */
export interface UiStatus {
  level: Level | "info";
  message: string;
}

/** Espelho do estado do Rust mais o estado puramente visual da UI. */
class AppState {
  scene = $state.raw<SceneDto>({ cells: [], status: { level: "ok", message: "" } });
  mode = $state.raw<Mode>({ kind: "idle" });
  /** Último erro de regra; vale até a próxima ação do usuário. */
  error = $state.raw<StatusDto | null>(null);
  tool = $state<Tool>("select");
  /** Reação em curso: a entrada do usuário fica bloqueada. */
  animating = $state(false);
  topLevel = $derived(this.scene.cells.filter((c) => c.topLevel));
  /** Célula escolhida como A, se houver. */
  picked = $derived(
    this.mode.kind === "picked" || this.mode.kind === "awaitingB" ? this.mode.a : null,
  );
  status = $derived.by((): UiStatus => {
    if (this.error) return this.error;
    const m = this.mode;
    const value = (id: number) => this.cell(id)?.value ?? "?";
    switch (m.kind) {
      case "picked":
        return { level: "info", message: `${value(m.a)} _` };
      case "awaitingB":
        return { level: "info", message: `${value(m.a)} ${OP_SYMBOL[m.op]} _` };
      case "awaitingNeg":
        return { level: "info", message: "−_" };
      case "assembled": {
        const label = this.cell(m.mother)?.label ?? "";
        return this.animating
          ? { level: "info", message: `${label} …` }
          : { level: "ok", message: `${label} — clique em =` };
      }
      case "idle":
        return this.scene.status;
    }
  });

  cell(id: number): CellDto | undefined {
    return this.scene.cells.find((c) => c.id === id);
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
