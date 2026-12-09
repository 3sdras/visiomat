// Máquina de estados de montagem (ESPEC §5). Decide a próxima chamada ao Rust; nunca faz conta.

import * as api from "./api";
import type { SceneView } from "./canvas/view";
import { app } from "./state.svelte";
import type { OpName, SceneDto } from "./types";

const ok = (scene: SceneDto | null): scene is SceneDto =>
  scene !== null && scene.status.level !== "error";

export class Assembly {
  private queue: Promise<void> = Promise.resolve();

  constructor(private view: SceneView) {}

  /** Carrega a cena; uma mãe montada que já exista (recarga do front) retoma o estado. */
  load() {
    this.enqueue(async () => {
      const scene = await app.run(api.getScene());
      const mother = scene?.cells.find((c) => c.topLevel && c.kind === "assembled");
      app.mode = mother ? { kind: "assembled", mother: mother.id } : { kind: "idle" };
    });
  }

  clickCell(id: number) {
    this.act(async () => {
      const m = app.mode;
      switch (m.kind) {
        case "idle":
          app.mode = { kind: "picked", a: id };
          break;
        case "picked":
          app.mode = id === m.a ? { kind: "idle" } : { kind: "picked", a: id };
          break;
        case "awaitingB":
          await this.assemble(m.a, m.op, id);
          break;
        case "awaitingNeg":
          await this.assembleNeg(id);
          break;
        case "assembled":
          break;
      }
    });
  }

  op(op: OpName) {
    this.act(async () => {
      const m = app.mode;
      if (m.kind === "picked" || m.kind === "awaitingB") {
        app.mode = { kind: "awaitingB", a: m.a, op };
      }
    });
  }

  neg() {
    this.act(async () => {
      const k = app.mode.kind;
      if (k === "idle") app.mode = { kind: "awaitingNeg" };
      else if (k === "awaitingNeg") app.mode = { kind: "idle" };
    });
  }

  equals() {
    this.act(async () => {
      const m = app.mode;
      if (m.kind !== "assembled") return;
      const before = new Set(app.scene.cells.map((c) => c.id));
      const scene = await app.run(api.evaluate(m.mother));
      if (!ok(scene)) return;
      app.mode = { kind: "idle" };
      // Divisão com resto: a célula resto nasce sobre o quociente; o front a põe ao lado.
      const rest = scene.cells.find((c) => c.topLevel && !before.has(c.id));
      const quotient = scene.cells.find((c) => c.id === m.mother);
      if (rest && quotient) {
        const p = this.view.besidePoint(quotient, rest);
        await app.run(api.moveCell(rest.id, p.x, p.y));
      }
    });
  }

  /** Esc ou clique no fundo: desfaz o que houver antes do `=`. */
  cancel() {
    this.act(async () => {
      const m = app.mode;
      app.mode = { kind: "idle" };
      if (m.kind === "assembled") await app.run(api.cancelAssembly(m.mother));
    });
  }

  /** Cria uma célula e a usa como o operando que o estado pedir. */
  newCell(value: number) {
    this.act(async () => {
      const before = new Set(app.scene.cells.map((c) => c.id));
      const p = this.view.spawnPoint();
      const scene = await app.run(api.createCell(value, p.x, p.y));
      if (!ok(scene)) return;
      const id = scene.cells.find((c) => !before.has(c.id))?.id;
      if (id === undefined) return;
      const m = app.mode;
      if (m.kind === "idle" || m.kind === "picked") app.mode = { kind: "picked", a: id };
      else if (m.kind === "awaitingB") await this.assemble(m.a, m.op, id);
      else if (m.kind === "awaitingNeg") await this.assembleNeg(id);
    });
  }

  /** Delete: apaga A, ou a mãe montada com os filhos. */
  remove() {
    this.act(async () => {
      const m = app.mode;
      const id = m.kind === "picked" ? m.a : m.kind === "assembled" ? m.mother : null;
      if (id === null) return;
      app.mode = { kind: "idle" };
      await app.run(api.deleteCells([id]));
    });
  }

  move(id: number, x: number, y: number) {
    this.enqueue(async () => {
      await app.run(api.moveCell(id, x, y));
    });
  }

  private async assemble(a: number, op: OpName, b: number) {
    this.settle(await app.run(api.assemble(a, op, b)), a);
  }

  private async assembleNeg(a: number) {
    this.settle(await app.run(api.assembleNeg(a)), a);
  }

  /** Depois de montar: acha a mãe recém-nascida que contém `a`; em erro, volta a Ocioso. */
  private settle(scene: SceneDto | null, a: number) {
    const mother = ok(scene)
      ? scene.cells.find((c) => c.kind === "assembled" && c.children.includes(a))
      : undefined;
    app.mode = mother ? { kind: "assembled", mother: mother.id } : { kind: "idle" };
  }

  /** Ação do usuário: limpa o erro anterior e roda em fila. */
  private act(task: () => Promise<void>) {
    this.enqueue(async () => {
      app.error = null;
      await task();
    });
  }

  private enqueue(task: () => Promise<void>) {
    this.queue = this.queue.then(task).catch((e) => console.error(e));
  }
}
