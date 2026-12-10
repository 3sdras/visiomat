import * as api from "./api";
import type { SceneView } from "./canvas/view";
import { app, type IsolationLevel } from "./state.svelte";

/** Modo isolamento (ESPEC §5): abre células compactas, reexecuta o roteiro e navega pela trilha. */
export class Isolation {
  constructor(private view: SceneView) {}

  /** Duplo clique numa célula compacta da cena. */
  open(id: number) {
    const cell = app.cell(id);
    const k = app.mode.kind;
    if (app.isolation || app.animating || (k !== "idle" && k !== "picked")) return;
    // Um lado de balança também abre (ESPEC-v2 §8).
    const side = app.scene.equations.some((e) => e.left === id || e.right === id);
    if (!cell || (!cell.topLevel && !side) || cell.kind === "assembled") return;
    app.mode = { kind: "idle" };
    // Célula solta: o Rust responde que não há história; a célula treme.
    void this.enter([], { id, value: cell.value, label: cell.label }).then((opened) => {
      if (!opened) this.view.shake([id]);
    });
  }

  /** Duplo clique num filho da célula aberta. */
  openChild(id: number) {
    const levels = app.isolation;
    const child = levels?.at(-1)?.opened.children.find((c) => c.id === id);
    if (!levels || app.animating || !child) return;
    void this.enter(levels, { id, value: child.value, label: child.label });
  }

  async replay() {
    if (!app.isolation || app.animating) return;
    app.animating = true;
    try {
      await this.view.replay();
    } finally {
      app.animating = false;
    }
  }

  /** Esc: interrompe a reexecução e sobe um nível; no topo, sai do isolamento. */
  up() {
    if (app.isolation) this.goTo(app.isolation.length - 2);
  }

  /** Vai para o nível `depth` da trilha (−1 = cena). */
  goTo(depth: number) {
    const levels = app.isolation;
    if (!levels) return;
    this.view.stopReplay();
    app.error = null;
    if (depth < 0) {
      app.isolation = null;
      this.view.exitIsolation();
      return;
    }
    app.isolation = levels.slice(0, depth + 1);
    this.view.showLevel(levels[0].id, levels[depth].opened);
  }

  /** Abre um nível novo; false se o Rust recusou. */
  private async enter(levels: IsolationLevel[], next: Omit<IsolationLevel, "opened">) {
    app.animating = true;
    app.error = null;
    try {
      const path = [...levels.map((l) => l.id), next.id];
      const r = await api.openCell(path);
      if (!r.opened) {
        app.error = r.status;
        return false;
      }
      app.isolation = [...levels, { ...next, opened: r.opened }];
      this.view.showLevel(path[0], r.opened);
      await this.view.replay();
      return true;
    } catch (e) {
      app.error = { level: "error", message: `falha ao falar com o motor: ${e}` };
      return false;
    } finally {
      app.animating = false;
    }
  }
}
