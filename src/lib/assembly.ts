// Máquina de estados de montagem (ESPEC §5). Decide a próxima chamada ao Rust; nunca faz conta.

import { tick } from "svelte";
import * as api from "./api";
import type { SceneView } from "./canvas/view";
import { app, saveModule, savedModule } from "./state.svelte";
import type { EvalDto, Module, OpName, SceneDto } from "./types";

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
    // Caixa-mistério com a cena vazia: já começa uma rodada (ESPEC-v2 §9).
    if (scene?.game && !scene.game.active) await this.challenge(1);
  }

  /** Caixa-mistério: rodada nova do nível dado (limpa a cena). */
  newChallenge(level: number) {
    this.act(() => this.challenge(level));
  }

  private async challenge(level: number) {
    app.mode = { kind: "idle" };
    const c = this.view.center();
    await app.run(api.newChallenge(level, c.x, c.y));
  }

  /** Palpite: errou → a balança treme; acertou → as caixas abrem (ESPEC-v2 §9). */
  guess(value: number) {
    this.act(async () => {
      const eq = app.scene.game?.active ? app.scene.equations[0]?.id : undefined;
      if (eq === undefined) return;
      app.mode = { kind: "idle" };
      let r;
      try {
        r = await api.guess(value);
      } catch (e) {
        app.error = { level: "error", message: `falha ao falar com o motor: ${e}` };
        return;
      }
      if (!r.correct) {
        await app.run(Promise.resolve(r.scene));
        if (r.scene.status.level === "warning") this.view.shake([eq]);
        return;
      }
      // Mostra os lados montados em [? = s] por um instante; a abertura parte deles.
      if (r.assembled) {
        await app.run(Promise.resolve(r.assembled));
        await tick();
        await new Promise((done) => setTimeout(done, 700));
      }
      await this.play(eq, Promise.resolve(r), false);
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
          // `2 × ± 2`: o próprio A não pode virar o seu B.
          if (m.then?.a !== id) await this.assembleNeg(id);
          break;
        case "awaitingEq":
          await this.assembleEquation(m.a, id);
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

  /** Botão `⚖ =`: a escolhida vira o lado esquerdo da balança; de novo, desiste. */
  balance() {
    this.act(async () => {
      const m = app.mode;
      if (m.kind === "picked" && !app.equation(m.a)) app.mode = { kind: "awaitingEq", a: m.a };
      else if (m.kind === "awaitingEq") app.mode = { kind: "picked", a: m.a };
    });
  }

  /** Conferir (ESPEC-v2 §8): balança nova com x substituído nos lados originais, avaliada na hora. */
  check() {
    this.act(async () => {
      const eq = app.checkTarget;
      if (!eq) return;
      const before = new Set(app.scene.equations.map((e) => e.id));
      const scene = await app.run(api.checkEquation(eq.id));
      const fresh = ok(scene) ? scene.equations.find((e) => !before.has(e.id)) : undefined;
      if (!fresh) return;
      app.mode = { kind: "assembled", mother: fresh.id };
      await this.place(fresh.id);
      await this.evaluate(fresh.id);
    });
  }

  neg() {
    this.act(async () => {
      const m = app.mode;
      if (m.kind === "idle") app.mode = { kind: "awaitingNeg" };
      // No meio da conta (`2 × ± 3`): o oposto que vier entra como B.
      else if (m.kind === "awaitingB") app.mode = { kind: "awaitingNeg", then: { a: m.a, op: m.op } };
      // De novo: desiste do ±, volta ao que era.
      else if (m.kind === "awaitingNeg")
        app.mode = m.then ? { kind: "awaitingB", ...m.then } : { kind: "idle" };
    });
  }

  equals() {
    this.act(async () => {
      const m = app.mode;
      if (m.kind === "assembled") await this.evaluate(m.mother);
    });
  }

  /** `=`: avalia a mãe (ou os dois lados da balança) e anima as reações juntas. */
  private async evaluate(mother: number) {
    await this.play(mother, api.evaluate(mother), true);
  }

  /**
   * Anima as reações da resposta e publica a cena final. `keepPicked`: uma balança continua
   * escolhida para a próxima operação.
   */
  private async play(mother: number, request: Promise<Pick<EvalDto, "scene" | "reactions">>, keepPicked: boolean) {
    const before = app.scene.cells;
    this.view.freeze();
    app.animating = true;
    try {
      // A cena final só é publicada depois da reação, para o painel não adiantar o resultado.
      const r = await request;
      let final = r.scene;
      if (!ok(final) || r.reactions.length === 0) {
        await app.run(Promise.resolve(final));
        return;
      }
      // Divisão com resto: a célula resto nasce sobre o quociente; o front a põe ao lado.
      const rest = final.cells.find((c) => c.topLevel && !before.some((b) => b.id === c.id));
      const quotient = final.cells.find((c) => c.id === mother);
      if (rest && quotient) {
        const p = this.view.besidePoint(quotient, rest);
        final = await api.moveCell(rest.id, p.x, p.y);
      }
      await this.view.playReactions(r.reactions, before, final.cells);
      // A balança continua escolhida: dá para seguir com a próxima operação.
      app.mode = keepPicked && app.equation(mother) ? { kind: "picked", a: mother } : { kind: "idle" };
      await app.run(Promise.resolve(final));
    } catch (e) {
      app.mode = { kind: "idle" };
      await app.run(Promise.reject(e));
    } finally {
      this.view.unfreeze();
      app.animating = false;
    }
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
    const parts = app.scene.module === "fractions" ? app.piece : 1;
    this.create((p) => api.createCell(value, p.x, p.y, parts));
  }

  /** Lupa (ESPEC-v2 §10.1): reparte a célula escolhida em peças do tamanho do seletor. */
  refine() {
    this.transform((a) => api.refine(a, app.piece));
  }

  /** Juntar: grupos completos de peças da célula escolhida viram pontos inteiros. */
  coarsen() {
    this.transform((a) => api.coarsen(a));
  }

  /** Simplificar: peças iguais se agrupam pelo MDC em peças maiores. */
  simplify() {
    this.transform((a) => api.simplify(a));
  }

  /** Lupa e Juntar: reação da própria célula, que continua escolhida. */
  private transform(request: (a: number) => Promise<EvalDto>) {
    this.act(async () => {
      const m = app.mode;
      if (m.kind !== "picked" || app.equation(m.a)) return;
      await this.play(m.a, request(m.a), false);
      if (app.scene.cells.some((c) => c.id === m.a && c.topLevel)) app.mode = { kind: "picked", a: m.a };
    });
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
      else if (m.kind === "awaitingEq") await this.assembleEquation(m.a, id);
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
    const m = app.mode;
    const then = m.kind === "awaitingNeg" ? m.then : undefined;
    await this.settle(await app.run(api.assembleNeg(a)), [a]);
    // ± no meio da conta (`2 × ± 3`): o oposto se resolve na hora e entra como B da conta.
    const neg = app.mode;
    if (!then || neg.kind !== "assembled") return;
    await this.evaluate(neg.mother);
    if (app.cell(neg.mother)?.topLevel) await this.assemble(then.a, then.op, neg.mother);
  }

  /** A e B viram uma balança, que já fica escolhida para a próxima operação. */
  private async assembleEquation(a: number, b: number) {
    const scene = await app.run(api.assembleEquation(a, b));
    const eq = ok(scene) ? scene.equations.find((e) => e.left === a) : undefined;
    if (!eq) {
      this.view.shake([a, b]);
      app.mode = { kind: "idle" };
      return;
    }
    app.mode = { kind: "picked", a: eq.id };
    await this.place(eq.id);
  }

  /**
   * Depois de montar: acha a mãe recém-nascida (numa balança, a própria balança) e, se ela
   * cobrir outra célula, empurra-a para o lugar livre mais próximo; em erro, treme os operandos
   * e volta a Ocioso.
   */
  private async settle(scene: SceneDto | null, operands: number[]) {
    const [a] = operands;
    const mother = !ok(scene)
      ? undefined
      : scene.equations.some((e) => e.id === a)
        ? a
        : scene.cells.find((c) => c.kind === "assembled" && c.children.includes(a))?.id;
    if (mother === undefined) this.view.shake(operands);
    app.mode = mother !== undefined ? { kind: "assembled", mother } : { kind: "idle" };
    if (mother !== undefined) await this.place(mother);
  }

  /** Empurra o item para o lugar livre mais próximo, se ele cobrir outro. */
  private async place(id: number) {
    await tick();
    const p = this.view.freeSpot(id);
    if (p) await app.run(api.moveCell(id, p.x, p.y));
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
