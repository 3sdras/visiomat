// Máquina de estados de montagem (ESPEC §5). Decide a próxima chamada ao Rust; nunca faz conta.

import { tick } from "svelte";
import * as api from "./api";
import type { SceneView } from "./canvas/view";
import { app, saveModule, savedModule } from "./state.svelte";
import type { Module, OpName, SceneDto } from "./types";

const ok = (scene: SceneDto | null): scene is SceneDto =>
  scene !== null && scene.status.level !== "error";

export class Assembly {
  private queue: Promise<void> = Promise.resolve();

  constructor(private view: SceneView) {}

  /** Carrega a cena do módulo salvo; uma mãe montada que já exista (recarga do front) retoma o estado. */
  load() {
    this.enqueue(() => this.enter(savedModule()));
  }

  /** Troca de módulo: cada módulo guarda a sua cena no Rust. */
  setModule(module: Module) {
    this.act(async () => {
      if (module === app.scene.module) return;
      saveModule(module);
      await this.enter(module);
    });
  }

  private async enter(module: Module) {
    app.mode = { kind: "idle" };
    const scene = await app.run(api.setModule(module));
    const mother = scene?.cells.find((c) => c.topLevel && c.kind === "assembled");
    app.mode = mother ? { kind: "assembled", mother: mother.id } : { kind: "idle" };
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
      const before = app.scene.cells;
      this.view.freeze();
      app.animating = true;
      try {
        // A cena final só é publicada depois da reação, para o painel não adiantar o resultado.
        const r = await api.evaluate(m.mother);
        let final = r.scene;
        if (!ok(final) || !r.script) {
          await app.run(Promise.resolve(final));
          return;
        }
        // Divisão com resto: a célula resto nasce sobre o quociente; o front a põe ao lado.
        const rest = final.cells.find((c) => c.topLevel && !before.some((b) => b.id === c.id));
        const quotient = final.cells.find((c) => c.id === m.mother);
        if (rest && quotient) {
          const p = this.view.besidePoint(quotient, rest);
          final = await api.moveCell(rest.id, p.x, p.y);
        }
        await this.view.playReaction(m.mother, before, r.script, final.cells);
        app.mode = { kind: "idle" };
        await app.run(Promise.resolve(final));
      } catch (e) {
        app.mode = { kind: "idle" };
        await app.run(Promise.reject(e));
      } finally {
        this.view.unfreeze();
        app.animating = false;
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
    this.create((p) => api.createCell(value, p.x, p.y));
  }

  /** Cria uma caixa `x` (módulo Álgebra), usada como os dígitos. */
  newVar() {
    this.create((p) => api.createVar(p.x, p.y));
  }

  private create(request: (p: { x: number; y: number }) => Promise<SceneDto>) {
    this.act(async () => {
      const before = new Set(app.scene.cells.map((c) => c.id));
      const scene = await app.run(request(this.view.spawnPoint()));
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
    if (app.animating) return;
    this.enqueue(async () => {
      await app.run(api.moveCell(id, x, y));
    });
  }

  private async assemble(a: number, op: OpName, b: number) {
    await this.settle(await app.run(api.assemble(a, op, b)), [a, b]);
  }

  private async assembleNeg(a: number) {
    await this.settle(await app.run(api.assembleNeg(a)), [a]);
  }

  /**
   * Depois de montar: acha a mãe recém-nascida e, se ela cobrir outra célula, empurra-a para
   * o lugar livre mais próximo; em erro, treme os operandos e volta a Ocioso.
   */
  private async settle(scene: SceneDto | null, operands: number[]) {
    const mother = ok(scene)
      ? scene.cells.find((c) => c.kind === "assembled" && c.children.includes(operands[0]))
      : undefined;
    if (!mother) this.view.shake(operands);
    app.mode = mother ? { kind: "assembled", mother: mother.id } : { kind: "idle" };
    if (!mother) return;
    await tick();
    const p = this.view.freeSpot(mother.id);
    if (p) await app.run(api.moveCell(mother.id, p.x, p.y));
  }

  /** Ação do usuário: ignorada durante a reação; senão limpa o erro anterior e roda em fila. */
  private act(task: () => Promise<void>) {
    if (app.animating) return;
    this.enqueue(async () => {
      app.error = null;
      await task();
    });
  }

  private enqueue(task: () => Promise<void>) {
    this.queue = this.queue.then(task).catch((e) => console.error(e));
  }
}
