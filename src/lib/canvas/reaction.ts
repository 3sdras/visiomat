// Intérprete de roteiro (ESPEC §4.1, §7): Script → timeline GSAP. Só decide COMO aparece;
// O QUE acontece (quais glóbulos, em que ordem) vem pronto do Rust.

import { gsap } from "gsap";
import { Container, Graphics, Sprite, Text } from "pixi.js";
import type { CellDto, Known, Script, Sign, Step } from "../types";
import type { Detail, GlobArt } from "./art";
import type { MotherSnapshot } from "./cellView";
import { dashedRoundRect } from "./dash";
import { BOX, PIE_R, cellLayout, dots, kindOf, type Slot } from "./layout";
import { cellBody, skin } from "./style";
import { theme } from "./theme";

const GAP = 16;
const PAD = 18;
const MAX_ROW = 560;
const MIN_SIDE = 56;
/** Acima disso a reação anda em lotes: sem tremor nem atraso aleatório por glóbulo. */
const MANY = 100;
/** Sequências longas de cópias ou rodadas viram no máximo tantas fases tocadas. */
const MAX_CHUNKS = 6;

/**
 * Fase tocada: uma ou mais fases do roteiro em cascata. Sequências longas de `clone` ou de
 * `deal` (uma fase por glóbulo do multiplicador ou por rodada) são agrupadas para que a
 * animação caiba em poucos segundos; a ordem e o conteúdo do roteiro não mudam.
 */
function chunk(script: Script): Step[][][] {
  const kindOf = (phase: Step[]) => {
    const k = phase[0]?.type;
    return (k === "clone" || k === "deal") && phase.every((s) => s.type === k) ? k : null;
  };
  const out: Step[][][] = [];
  let i = 0;
  while (i < script.length) {
    const k = kindOf(script[i]);
    let j = i + 1;
    if (k) while (j < script.length && kindOf(script[j]) === k) j++;
    const run = script.slice(i, j);
    const size = Math.ceil(run.length / MAX_CHUNKS);
    for (let a = 0; a < run.length; a += size) out.push(run.slice(a, a + size));
    i = j;
  }
  return out;
}

type FrameKind = "cell" | "group" | "none";

/** Agrupamento visível de glóbulos durante a reação (célula filha, grupo, cópias, resto…). */
interface Bin {
  key: string;
  frame: FrameKind;
  globs: number[];
}

interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

interface Layout {
  width: number;
  height: number;
  rects: Map<string, Rect>;
  slots: Map<number, Slot>;
}

/** Célula resto: centro relativo à mãe. */
export interface RestTarget {
  x: number;
  y: number;
}

/** Semente estável de um agrupamento da reação, pelo nome dele. */
const seedOf = (key: string) => [...key].reduce((h, c) => (Math.imul(h, 31) + c.charCodeAt(0)) | 0, 7);

class Frame {
  readonly g = new Graphics();
  readonly r: Rect & { a: number };

  constructor(
    private kind: "cell" | "group",
    rect: Rect,
    alpha: number,
    /** Formato da membrana (Microscópio): o id da célula, quando há. */
    private seed = 1,
  ) {
    this.r = { ...rect, a: alpha };
    this.draw();
  }

  draw = () => {
    const { x, y, w, h, a } = this.r;
    this.g.clear();
    if (this.kind === "cell") {
      cellBody(this.g, x, y, w, h, 14, { width: 2, color: theme.cellStroke }, false, this.seed);
    } else if (skin()) {
      cellBody(this.g, x, y, w, h, 14, { width: 1.5, color: theme.groupStroke }, true, this.seed);
    } else {
      this.g.roundRect(x - w / 2, y - h / 2, w, h, 14);
      this.g.fill({ color: theme.cellFill, alpha: 0.5 }).beginPath();
      dashedRoundRect(this.g, x - w / 2, y - h / 2, w, h, 14, 6, 5);
      this.g.stroke({ width: 1.5, color: theme.groupStroke });
    }
    this.g.alpha = a;
  };
}

function pill(text: string, resolution: number, fontSize = 16) {
  const c = new Container();
  const t = new Text({
    text,
    style: { fontFamily: theme.font, fontSize, fill: theme.text },
    resolution,
  });
  t.anchor.set(0.5);
  const bg = new Graphics();
  c.addChild(bg, t);
  const p = {
    c,
    h: 0,
    /** Troca o texto; o fundo acompanha a largura nova. */
    set(text: string) {
      t.text = text;
      const w = t.width + 20;
      p.h = t.height + 8;
      bg.clear().roundRect(-w / 2, -p.h / 2, w, p.h, p.h / 2).fill(theme.pill);
    },
  };
  p.set(text);
  return p;
}

type Pill = ReturnType<typeof pill>;
type RefineStep = Extract<Step, { type: "refine" }>;

/** Frações em ritmo de aula (ESPEC-v3 §6): tempos fixos, em segundos (a velocidade multiplica). */
const SLOW = {
  /** Legenda do denominador comum: aparece e fica um tempo antes do primeiro corte. */
  caption: 1.6,
  /** Cada linha de corte cresce do centro da pizza para a borda. */
  cut: 0.35,
  /** Pausa com os cortes desenhados, antes de as fatias se separarem. */
  hold: 0.8,
  /** Rearrumação (pizzas, junção, resultado). */
  layout: 1.2,
  /** Espaço entre as células filhas, para o sinal da operação ficar à vista. */
  gap: 44,
  /** Espaço embaixo de cada filha para o rótulo dela. */
  pill: 36,
};

const jitter = () => (Math.random() - 0.5) * 2.4;

export class Reaction {
  readonly container = new Container();
  private body = new Graphics();
  private frameLayer = new Container();
  private globLayer = new Container();
  private box = { w: 0, h: 0, dashed: true };
  /** Formato da membrana da mãe (Microscópio). */
  private seed = 1;
  /** Tamanho que a caixa terá ao fim do que já está na linha do tempo. */
  private size = { w: 0, h: 0 };
  private label: Pill;
  private fading: Container[] = [];
  /** Frações: devagar, com legenda, cortes e rótulos das filhas até a junção (ESPEC-v3 §6). */
  private slow: boolean;
  private pills = new Map<string, { pill: Pill; text: string }>();
  private op: Text;
  private caption: Pill | null = null;
  private faded = false;
  private resolution: number;
  /** Tamanho da reação a cada rearrumação (a vista ajusta a câmera nas Frações). */
  onSize: ((width: number, height: number) => void) | null = null;
  private frames = new Map<string, Frame>();
  private sprites = new Map<number, Sprite>();
  private sign = new Map<number, Sign>();
  private degree = new Map<number, number>();
  /** Tamanho da peça de cada glóbulo (ESPEC-v2 §10.1); ausente = inteiro. */
  private parts = new Map<number, number>();
  private pos = new Map<number, Slot>();
  private bins: Bin[] = [];
  private tl = gsap.timeline({ paused: true });
  private t = 0;
  private d: number;
  private phases: Step[][][];
  /** Atraso de cada glóbulo na fase tocada atual (cascata dentro de um lote). */
  private delay = new Map<number, number>();
  private finish: (() => void) | null = null;
  private stepping = false;
  /**
   * Potência: as cópias vindas do expoente e o produto acumulado são fatores emoldurados; durante
   * cada multiplicação, os fatores que ainda esperam a vez ficam esmaecidos.
   */
  private power: boolean;
  private exponentBin: string | null;
  private factors = new Set<string>();
  private dimmed = new Set<string>();
  /** Passo a passo: avisa a pausa depois da fase `n` de `total` (null ao seguir). */
  onWait: ((step: { n: number; total: number } | null) => void) | null = null;

  constructor(
    private art: GlobArt,
    snap: MotherSnapshot,
    children: CellDto[],
    script: Script,
    private rest: RestTarget | null,
    resolution: number,
    /** Nível de detalhe das caixas, fixo durante a reação (o do momento do `=`). */
    private detail: Detail,
    /** x conhecido (reexecução de uma substituição): a caixa aberta mostra o conteúdo. */
    private known: Known | null = null,
    slow = false,
  ) {
    this.slow = slow;
    this.resolution = resolution;
    this.phases = chunk(script);
    this.power = snap.opSymbol === "^";
    this.exponentBin = this.power && snap.children[1] ? `c${snap.children[1].id}` : null;
    if (this.power && snap.children[0]) this.factors.add(`c${snap.children[0].id}`);
    this.d = slow ? (this.phases.length > 12 ? 0.7 : 1) : this.phases.length > 12 ? 0.35 : 0.5;
    this.box.w = snap.width;
    this.box.h = snap.height;
    this.size = { w: snap.width, h: snap.height };
    // Lupa e Juntar: a própria célula, de borda cheia e sem filho emoldurado.
    const solo = snap.solo === true;
    if (solo) this.box.dashed = false;
    if (solo && snap.children[0]) this.seed = snap.children[0].id;
    this.label = pill(snap.label, resolution);
    // Lado de balança: a pílula é a da balança.
    this.label.c.visible = snap.label !== "";
    for (const l of [this.globLayer, this.frameLayer]) l.eventMode = "none";
    this.container.eventMode = "none";
    this.container.addChild(this.body, this.frameLayer, this.label.c);

    for (const child of snap.children) {
      const dto = children.find((c) => c.id === child.id);
      if (!dto) continue;
      if (!solo) {
        const rect = { x: child.x, y: child.y, w: child.width, h: child.height };
        const frame = new Frame("cell", rect, 1, child.id);
        this.frames.set(`c${child.id}`, frame);
        this.frameLayer.addChild(frame.g);
        const p = pill(child.label, resolution);
        p.c.position.set(child.x, child.y + child.height / 2 + 8 + p.h / 2);
        this.container.addChild(p.c);
        this.fading.push(p.c);
        this.pills.set(`c${child.id}`, { pill: p, text: child.label });
      }
      this.bins.push({ key: `c${child.id}`, frame: solo ? "none" : "cell", globs: dto.globs.map((g) => g.id) });
      dto.globs.forEach((g, i) => {
        this.sign.set(g.id, g.sign);
        this.degree.set(g.id, g.degree);
        this.parts.set(g.id, g.parts);
        // Acima de 100 só os primeiros estão desenhados; os demais saem de baixo deles.
        const shown = snap.globs.get(dto.globs[i % MANY].id);
        this.addSprite(g.id, snap.globs.get(g.id) ?? shown ?? { x: child.x, y: child.y }, 1);
      });
    }
    const op = (this.op = new Text({
      text: snap.opSymbol,
      style: { fontFamily: theme.font, fontSize: 30, fontWeight: "bold", fill: theme.text },
      resolution,
    }));
    op.anchor.set(0.5);
    op.position.set(snap.op.x, snap.op.y);
    this.fading.push(op);
    this.container.addChild(op, this.globLayer);
    this.drawBody();
  }

  /** `speed` multiplica o andamento (0,5 = metade da velocidade); pode mudar no meio. */
  setSpeed(speed: number) {
    this.tl.timeScale(speed);
  }

  /** Liga ou desliga a pausa entre fases; desligar no meio segue a reação. */
  setStepping(on: boolean) {
    this.stepping = on;
    if (!on) this.next();
  }

  /** Passo a passo: toca a próxima fase. */
  next() {
    if (!this.tl.paused() || !this.finish) return;
    this.onWait?.(null);
    this.tl.play();
  }

  /** Quantas fases a reação tem (passo a passo). */
  get total() {
    return this.phases.length;
  }

  play(): Promise<void> {
    const total = this.phases.length;
    this.phases.forEach((group, i) => {
      this.phase(group);
      if (i < total - 1) this.tl.call(() => this.wait(i + 1, total), [], this.t);
    });
    return new Promise((resolve) => {
      this.finish = resolve;
      this.tl.call(() => this.skip(), [], this.t + 0.05);
      this.tl.play();
    });
  }

  private wait(n: number, total: number) {
    if (!this.stepping) return;
    this.tl.pause();
    this.onWait?.({ n, total });
  }

  /** Pula para o fim: quem chamou `play` segue direto para o estado final. */
  skip() {
    this.onWait?.(null);
    this.tl.kill();
    this.finish?.();
    this.finish = null;
  }

  destroy() {
    this.tl.kill();
    this.container.destroy({ children: true });
  }

  private phase(group: Step[][]) {
    const d = this.d;
    let layoutAt = 0;
    let effectEnd = 0;
    let collapse = false;
    let spawned = false;
    // Cascata: cada fase do lote começa um pouco depois da anterior.
    const gap = group.length > 1 ? Math.min(d * 0.5, (d * 1.2) / group.length) : 0;
    this.delay.clear();
    group.forEach((steps, i) => {
      const off = i * gap;
      const t = this.t + off;
      for (const step of steps) {
        switch (step.type) {
          case "wrap":
            this.tl.to(this.container.scale, { x: 1.03, y: 1.03, duration: d * 0.25, yoyo: true, repeat: 1 }, t);
            // Frações: os rótulos das filhas e o sinal ficam até a junção.
            if (!this.slow) this.fadeLabels(t);
            effectEnd = Math.max(effectEnd, d * 0.5);
            break;
          case "flip": {
            // Frações: o sinal pulsa e as peças viram uma a uma.
            const n = step.globs.length;
            const lead = this.slow ? 0.5 : 0;
            const gap = this.slow && n > 1 ? Math.min(0.4, 2.4 / n) : 0;
            if (this.slow) this.tl.to(this.op.scale, { x: 1.5, y: 1.5, duration: 0.3, yoyo: true, repeat: 1 }, t);
            step.globs.forEach((id, i) => this.flip(id, t + lead + i * gap));
            effectEnd = Math.max(effectEnd, lead + (n - 1) * gap + d * 0.5);
            break;
          }
          case "merge": {
            // Para dentro de um filho (soma) ou da própria mãe (produto).
            const child = this.bins.some((b) => b.key === `c${step.into}`);
            if (child) this.move(step.globs, `c${step.into}`, "cell");
            else if (this.power) {
              // O produto acumulado vira o primeiro fator da próxima multiplicação.
              this.move(step.globs, `m${step.into}`, "cell", true);
              this.factors.add(`m${step.into}`);
            } else this.move(step.globs, `m${step.into}`, "none");
            if (this.slow) {
              // Uma peça de cada vez para o seu lugar.
              const gap = Math.min(0.35, 3 / step.globs.length);
              step.globs.forEach((g, i) => this.delay.set(g, i * gap));
              this.fadeLabels(t);
            }
            break;
          }
          case "annihilate": {
            // Frações: um par de cada vez.
            const gap = this.slow ? Math.min(1, 5 / step.pairs.length) : 0;
            step.pairs.forEach(([a, b], i) => this.annihilate(a, b, t + i * gap));
            layoutAt = Math.max(layoutAt, (step.pairs.length - 1) * gap + d * 0.7);
            break;
          }
          case "clone":
            this.clone(step.trigger, step.source, step.created, t);
            layoutAt = Math.max(layoutAt, off + d * 0.25);
            break;
          case "consume":
            this.vanish(step.globs, t);
            // Frações: os fatores foram usados; seus rótulos e o sinal não apontam mais nada.
            if (this.slow) this.fadeLabels(t);
            layoutAt = Math.max(layoutAt, d * 0.35);
            break;
          case "makeGroups":
            step.markers.forEach((m, i) => this.move([m], `g${i}`, "group"));
            this.tl.to(this.spritesOf(step.markers), { alpha: 0.45, duration: d * 0.4 }, t);
            break;
          case "deal":
            for (const [g, i] of step.moves) {
              this.move([g], `g${i}`, "group");
              this.delay.set(g, off);
            }
            break;
          case "pack":
            this.pack(step.globs, step.by, t);
            effectEnd = Math.max(effectEnd, d * 0.6);
            layoutAt = Math.max(layoutAt, d * 0.6);
            break;
          case "unpack": {
            // Cascata: as caixas do mesmo grau abrem uma logo após a outra.
            const n = step.boxes.length;
            const cascade = n > 1 ? Math.min(d * 0.25, (d * 1.2) / n) : 0;
            step.boxes.forEach(([box, created], k) => this.unpack(box, created, step.flip, t, k * cascade));
            layoutAt = Math.max(layoutAt, d * 0.55);
            break;
          }
          case "setAside":
            this.move(step.globs, "aside", "none");
            break;
          case "refine": {
            const end = this.slow ? this.slowRefine(step, t) : d * 0.6;
            if (!this.slow) step.globs.forEach((g, k) => this.refine(g, step.created[k], step.parts, t));
            effectEnd = Math.max(effectEnd, end);
            layoutAt = Math.max(layoutAt, end);
            break;
          }
          case "measure": {
            // A régua (o divisor) esmaece; cada pedaço do dividendo a cobre e vira o que cabe.
            const n = step.groups.length;
            const gap = n > 1 ? Math.min(d * 1.5, (d * 9) / n) : 0;
            const ruler = this.spritesOf(step.ruler);
            this.tl.to(ruler, { alpha: 0.35, duration: d * 0.3 }, t);
            step.groups.forEach(([pieces, created, parts], i) =>
              this.measure(step.ruler, pieces, created, parts, t + d * 0.3 + i * gap),
            );
            const end = d * 0.3 + (n - 1) * gap + d * 1.6;
            this.tl.to(ruler, { alpha: 1, duration: d * 0.3 }, t + end);
            effectEnd = Math.max(effectEnd, end + d * 0.3);
            layoutAt = Math.max(layoutAt, end);
            break;
          }
          case "coarsen":
            for (const [pieces, whole] of step.groups) this.coarsen(pieces, whole, t);
            effectEnd = Math.max(effectEnd, d * 0.8);
            layoutAt = Math.max(layoutAt, d * 0.8);
            break;
          case "collapse": {
            const result = new Set(step.result);
            const aside = this.bins.find((b) => b.key === "aside");
            this.bins = [{ key: "result", frame: "none", globs: step.result }];
            if (aside) this.bins.push(aside);
            collapse = true;
            this.fadeLabels(t);
            // Rede de segurança: nada além do resultado e do resto sobrevive ao colapso.
            const keep = new Set([...result, ...(aside?.globs ?? [])]);
            const extra = [...this.sprites.keys()].filter((g) => !keep.has(g) && this.pos.has(g));
            this.vanish(extra, t, false);
            break;
          }
          case "spawn":
            spawned = true;
            break;
        }
      }
    });
    const t = this.t;
    const dur = this.slow ? SLOW.layout : d * 0.6;
    const spread = Math.max(0, ...this.delay.values());
    if (spawned) this.spawn(t, dur);
    else this.relayout(t + layoutAt, dur, collapse, spread);
    this.t += Math.max(d, effectEnd, layoutAt + dur + spread);
  }

  private addSprite(id: number, at: Slot, alpha: number) {
    const s = new Sprite(this.texture(id));
    s.anchor.set(0.5);
    s.position.set(at.x, at.y);
    s.rotation = at.r ?? 0;
    s.alpha = alpha;
    this.sprites.set(id, s);
    this.globLayer.addChild(s);
    this.pos.set(id, at);
    return s;
  }

  private spritesOf(ids: number[]) {
    return ids.map((id) => this.sprites.get(id)).filter((s): s is Sprite => s !== undefined);
  }

  /** Tira glóbulos dos agrupamentos; um agrupamento que esvazia some. */
  private detach(ids: number[]) {
    const set = new Set(ids);
    this.bins = this.bins.filter((bin) => {
      const before = bin.globs.length;
      bin.globs = bin.globs.filter((g) => !set.has(g));
      return bin.globs.length > 0 || before === 0;
    });
  }

  /** `first`: um agrupamento novo entra no começo da fila, não no fim. */
  private move(ids: number[], key: string, frame: FrameKind, first = false) {
    this.detach(ids);
    const target = this.bins.find((b) => b.key === key);
    if (target) target.globs.push(...ids);
    else if (first) this.bins.unshift({ key, frame, globs: [...ids] });
    else this.bins.push({ key, frame, globs: [...ids] });
  }

  private binOf(glob: number) {
    return this.bins.find((b) => b.globs.includes(glob))?.key;
  }

  /** Esmaece os fatores fora de `active` e reacende os que entraram em ação. */
  private dimWaiting(active: Set<string | undefined>, t: number) {
    const present = new Set(this.bins.map((b) => b.key));
    const waiting = new Set([...this.factors].filter((k) => present.has(k) && !active.has(k)));
    const globsOf = (k: string) => this.bins.find((b) => b.key === k)?.globs ?? [];
    for (const k of [...this.dimmed]) {
      if (waiting.has(k)) continue;
      this.dimmed.delete(k);
      this.tl.to(this.spritesOf(globsOf(k)), { alpha: 1, duration: this.d * 0.3 }, t);
    }
    for (const k of waiting) {
      if (this.dimmed.has(k)) continue;
      this.dimmed.add(k);
      this.tl.to(this.spritesOf(globsOf(k)), { alpha: 0.35, duration: this.d * 0.3 }, t);
    }
  }

  private flip(id: number, t: number) {
    const s = this.sprites.get(id);
    if (!s) return;
    const next: Sign = this.sign.get(id) === "pos" ? "neg" : "pos";
    this.sign.set(id, next);
    const half = this.d * 0.25;
    this.tl.to(s.scale, { x: 0, duration: half, ease: "power1.in" }, t);
    const texture = this.texture(id);
    this.tl.call(() => void (s.texture = texture), [], t + half);
    this.tl.to(s.scale, { x: 1, duration: half, ease: "back.out(2)" }, t + half);
  }

  private annihilate(a: number, b: number, t: number) {
    const [sa, sb] = [this.sprites.get(a), this.sprites.get(b)];
    const [pa, pb] = [this.pos.get(a), this.pos.get(b)];
    if (!sa || !sb || !pa || !pb) return;
    const mid = { x: (pa.x + pb.x) / 2, y: (pa.y + pb.y) / 2 };
    const d = this.d;
    this.tl.to([sa, sb], { x: mid.x, y: mid.y, duration: d * 0.45, ease: "power2.in" }, t);
    this.tl.to([sa.scale, sb.scale], { x: 1.6, y: 1.6, duration: d * 0.1 }, t + d * 0.45);
    this.tl.to([sa.scale, sb.scale], { x: 0, y: 0, duration: d * 0.15 }, t + d * 0.55);
    this.tl.to([sa, sb], { alpha: 0, duration: d * 0.15 }, t + d * 0.55);
    this.forget([a, b]);
  }

  private clone(trigger: number, source: number[], created: number[], t: number) {
    const ts = this.sprites.get(trigger);
    if (ts) this.tl.to(ts.scale, { x: 1.5, y: 1.5, duration: this.d * 0.2, yoyo: true, repeat: 1 }, t);
    created.forEach((id, i) => {
      const from = this.pos.get(source[i]) ?? { x: 0, y: 0 };
      this.sign.set(id, this.sign.get(source[i]) ?? "pos");
      this.degree.set(id, this.degree.get(source[i]) ?? 0);
      // Gatilho de 1/p: cópias p vezes menores (ESPEC-v2 §10.2).
      this.parts.set(id, (this.parts.get(source[i]) ?? 1) * (this.parts.get(trigger) ?? 1));
      const s = this.addSprite(id, from, 0);
      this.tl.set(s, { x: from.x, y: from.y }, t);
      this.tl.to(s, { alpha: 1, duration: this.d * 0.3 }, t);
      this.tl.fromTo(s.scale, { x: 0.4, y: 0.4 }, { x: 1, y: 1, duration: this.d * 0.3 }, t);
    });
    if (!this.power) {
      this.bins.push({ key: `k${trigger}`, frame: "group", globs: [...created] });
      return;
    }
    const at = this.binOf(trigger);
    if (at === this.exponentBin) {
      // Cópia de A nascida de um ponto do expoente: mais um fator.
      this.bins.push({ key: `f${trigger}`, frame: "cell", globs: [...created] });
      this.factors.add(`f${trigger}`);
      return;
    }
    // Multiplicação encadeada: acesos só o acumulado e o fator em ação; as cópias nascem logo
    // depois do fator, antes dos que esperam.
    this.dimWaiting(new Set([at, this.binOf(source[0])]), t);
    let i = this.bins.findIndex((b) => b.key === at) + 1;
    while (i > 0 && i < this.bins.length && this.bins[i].key.startsWith("k")) i++;
    this.bins.splice(i > 0 ? i : this.bins.length, 0, { key: `k${trigger}`, frame: "group", globs: [...created] });
  }

  private texture(id: number) {
    const [sign, degree] = [this.sign.get(id) ?? "pos", this.degree.get(id) ?? 0];
    return this.art.get(sign, degree, this.detail, this.known, "whole", this.parts.get(id) ?? 1, id);
  }

  /** Tipo de cada item para o layout (`kindOf`): grau, ou −d para a peça de 1/d. */
  private degrees(ids: number[]) {
    return ids.map((id) => kindOf({ degree: this.degree.get(id) ?? 0, parts: this.parts.get(id) ?? 1 }));
  }

  /** Troca `old` por `created` no agrupamento dele. */
  private replace(old: number[], created: number[]) {
    const gone = new Set(old);
    for (const bin of this.bins) {
      const i = bin.globs.findIndex((g) => gone.has(g));
      if (i < 0) continue;
      bin.globs = [...bin.globs.slice(0, i), ...created, ...bin.globs.slice(i).filter((g) => !gone.has(g))];
      break;
    }
    for (const id of old) this.pos.delete(id);
  }

  /**
   * Lupa: o item se corta em fatias de 1/parts no mesmo lugar (a peça de 1/p vira as fatias que a
   * cobrem); elas se afastam um pouco, mostrando os cortes, e depois se encaixam nas pizzas.
   */
  private refine(id: number, created: number[], parts: number, t: number) {
    const d = this.d;
    const from = this.pos.get(id) ?? { x: 0, y: 0 };
    const base = from.r ?? 0;
    const s = this.sprites.get(id);
    if (s) this.tl.to(s, { alpha: 0, duration: d * 0.15 }, t + d * 0.1);
    created.forEach((c, k) => {
      this.sign.set(c, this.sign.get(id) ?? "pos");
      this.degree.set(c, this.degree.get(id) ?? 0);
      this.parts.set(c, parts);
      const r = base + (k * 2 * Math.PI) / parts;
      const piece = this.addSprite(c, { x: from.x, y: from.y, r }, 0);
      this.tl.to(piece, { alpha: 1, duration: d * 0.15 }, t + d * 0.1);
      // Para fora, pelo meio da fatia.
      const mid = r - Math.PI / 2 + Math.PI / parts;
      const out = PIE_R * 0.25;
      const at = { x: from.x + Math.cos(mid) * out, y: from.y + Math.sin(mid) * out, r };
      this.tl.to(piece, { x: at.x, y: at.y, duration: d * 0.3, ease: "power2.out" }, t + d * 0.25);
      this.pos.set(c, at);
    });
    this.replace([id], created);
  }

  /**
   * Juntar e Simplificar: k fatias de 1/p se encaixam na forma da fatia de 1/(p/k) (k = p: a pizza
   * cheia), que aparece no lugar delas.
   */
  /**
   * Um pedaço do dividendo vai cobrir a régua, peça sobre peça; coberta, vira um inteiro (cabe uma
   * vez) ou peças de 1/`parts` (a sobra), que voltam para onde o pedaço estava.
   */
  private measure(ruler: number[], pieces: number[], created: number[], parts: number, t: number) {
    const d = this.d;
    const center = (ps: (Slot | undefined)[]) => {
      const ok = ps.filter((p): p is Slot => p !== undefined);
      const n = Math.max(1, ok.length);
      return { x: ok.reduce((s, p) => s + p.x, 0) / n, y: ok.reduce((s, p) => s + p.y, 0) / n };
    };
    const slots = ruler.map((g) => this.pos.get(g));
    const home = center(pieces.map((g) => this.pos.get(g)));
    const over = center(slots);
    const sprites = this.spritesOf(pieces);
    sprites.forEach((s, k) => {
      const at: Slot = slots[k] ?? over;
      this.tl.to(s, { x: at.x, y: at.y, rotation: at.r ?? 0, duration: d * 0.45, ease: "power2.inOut" }, t);
    });
    this.tl.to(sprites.map((s) => s.scale), { x: 1.15, y: 1.15, duration: d * 0.12, yoyo: true, repeat: 1 }, t + d * 0.5);
    this.tl.to(sprites, { alpha: 0, duration: d * 0.2 }, t + d * 0.8);
    const sign = this.sign.get(pieces[0]) ?? "pos";
    this.replace(pieces, created);
    created.forEach((c, k) => {
      this.sign.set(c, sign);
      this.degree.set(c, 0);
      this.parts.set(c, parts);
      const r = parts > 1 ? (k * 2 * Math.PI) / parts : undefined;
      const s = this.addSprite(c, { x: over.x, y: over.y, r }, 0);
      this.tl.to(s, { alpha: 1, duration: d * 0.2 }, t + d * 0.8);
      this.tl.fromTo(s.scale, { x: 1.3, y: 1.3 }, { x: 1, y: 1, duration: d * 0.3, ease: "back.out(2)" }, t + d * 0.8);
      this.tl.to(s, { x: home.x, y: home.y, duration: d * 0.5, ease: "power2.inOut" }, t + d * 1.1);
      this.pos.set(c, { x: home.x, y: home.y, r });
    });
  }

  private coarsen(pieces: number[], whole: number, t: number) {
    const d = this.d;
    const center = this.pos.get(pieces[0]) ?? { x: 0, y: 0 };
    const base = center.r ?? 0;
    const p = this.parts.get(pieces[0]) ?? 1;
    const sprites = this.spritesOf(pieces);
    sprites.forEach((s, k) => {
      const r = base + (k * 2 * Math.PI) / p;
      this.tl.to(s, { x: center.x, y: center.y, rotation: r, duration: d * 0.4, ease: "power2.inOut" }, t);
    });
    this.tl.to(sprites, { alpha: 0, duration: d * 0.2 }, t + d * 0.5);
    this.sign.set(whole, this.sign.get(pieces[0]) ?? "pos");
    this.degree.set(whole, this.degree.get(pieces[0]) ?? 0);
    const bigger = p / pieces.length;
    this.parts.set(whole, bigger);
    const w = this.addSprite(whole, { x: center.x, y: center.y, r: bigger > 1 ? base : 0 }, 0);
    this.tl.to(w, { alpha: 1, duration: d * 0.2 }, t + d * 0.45);
    this.tl.fromTo(w.scale, { x: 1.25, y: 1.25 }, { x: 1, y: 1, duration: d * 0.3, ease: "back.out(2)" }, t + d * 0.45);
    this.replace(pieces, [whole]);
    this.pos.set(whole, { x: center.x, y: center.y, r: bigger > 1 ? base : undefined });
  }

  /** Uma segunda embalagem envolve cada item: ele cresce, ganha faixa e expoente e assenta. */
  private pack(ids: number[], by: number, t: number) {
    const d = this.d;
    const rings = ids.length <= MANY;
    for (const id of ids) {
      this.degree.set(id, (this.degree.get(id) ?? 0) + by);
      const s = this.sprites.get(id);
      if (!s) continue;
      const texture = this.texture(id);
      if (rings) {
        const at = this.pos.get(id) ?? { x: s.x, y: s.y };
        const side = BOX + 10;
        const ring = new Graphics()
          .roundRect(-side / 2, -side / 2, side, side, 9)
          .stroke({ width: 2.5, color: theme.text });
        ring.position.set(at.x, at.y);
        ring.alpha = 0;
        this.globLayer.addChild(ring);
        this.tl.fromTo(ring.scale, { x: 1.9, y: 1.9 }, { x: 1, y: 1, duration: d * 0.3, ease: "power2.in" }, t);
        this.tl.to(ring, { alpha: 0.9, duration: d * 0.15 }, t);
        this.tl.to(ring, { alpha: 0, duration: d * 0.2 }, t + d * 0.3);
      }
      this.tl.to(s.scale, { x: 1.25, y: 1.25, duration: d * 0.3, ease: "power1.out" }, t);
      this.tl.call(() => void (s.texture = texture), [], t + d * 0.3);
      this.tl.to(s.scale, { x: 1, y: 1, duration: d * 0.3, ease: "back.out(2)" }, t + d * 0.3);
    }
  }

  /**
   * A tampa sobe e esmaece, os itens de um grau abaixo pulam de dentro da caixa e o corpo some.
   * `off`: atraso desta caixa na cascata da fase. Bem afastado (bloco), a caixa só some.
   */
  private unpack(box: number, created: number[], flip: boolean, t: number, off: number) {
    const d = this.d;
    const from = this.pos.get(box) ?? { x: 0, y: 0 };
    const sign = this.sign.get(box) ?? "pos";
    const degree = this.degree.get(box) ?? 1;
    const t0 = t + off;
    const bs = this.sprites.get(box);
    let lid: Sprite | null = null;
    if (this.detail === "block") {
      if (bs) {
        this.tl.to(bs.scale, { x: 1.3, y: 1.3, duration: d * 0.35 }, t0);
        this.tl.to(bs, { alpha: 0, duration: d * 0.35 }, t0);
      }
    } else {
      const piece = (part: "body" | "lid") => {
        const p = new Sprite(this.art.get(sign, degree, this.detail, this.known, part));
        p.anchor.set(0.5);
        p.position.set(from.x, from.y);
        p.alpha = 0;
        this.globLayer.addChild(p);
        this.tl.set(p, { alpha: 1 }, t0);
        return p;
      };
      const body = piece("body");
      if (bs) this.tl.set(bs, { alpha: 0 }, t0);
      this.tl.to(body, { alpha: 0, duration: d * 0.25 }, t0 + d * 0.35);
      lid = piece("lid");
      this.tl.to(lid, { y: from.y - 16, rotation: -0.5, duration: d * 0.3, ease: "power2.out" }, t0);
      this.tl.to(lid, { alpha: 0, duration: d * 0.2 }, t0 + d * 0.3);
    }
    const inner: Sign = flip ? (sign === "pos" ? "neg" : "pos") : sign;
    const stagger = created.length > 1 ? Math.min(d * 0.06, (d * 0.15) / created.length) : 0;
    created.forEach((id, i) => {
      this.sign.set(id, inner);
      this.degree.set(id, degree - 1);
      const s = this.addSprite(id, from, 0);
      const at = t0 + d * 0.15 + i * stagger;
      // Saem em leque, para não ficarem um sobre o outro.
      const fan = created.length > 1 ? (i / (created.length - 1) - 0.5) * Math.min(BOX, created.length * 7) : 0;
      const up = { x: from.x + fan, y: from.y - 14 };
      this.tl.set(s, { x: from.x, y: from.y + 4 }, t0);
      this.tl.to(s, { alpha: 1, x: up.x, y: up.y, duration: d * 0.25, ease: "power2.out" }, at);
      this.tl.fromTo(s.scale, { x: 0.4, y: 0.4 }, { x: 1, y: 1, duration: d * 0.25 }, at);
      this.pos.set(id, up);
      // Cada caixa leva os seus itens para a grade depois de abrir.
      this.delay.set(id, off);
    });
    // A tampa fica por cima dos itens que saem.
    if (lid) this.globLayer.addChild(lid);
    // Os itens tomam o lugar da caixa no agrupamento dela.
    this.bins = this.bins.filter((bin) => {
      const i = bin.globs.indexOf(box);
      if (i < 0) return true;
      bin.globs.splice(i, 1, ...created);
      return bin.globs.length > 0;
    });
    this.pos.delete(box);
  }

  private vanish(ids: number[], t: number, detach = true) {
    const sprites = this.spritesOf(ids);
    if (sprites.length === 0) return;
    this.tl.to(sprites, { alpha: 0, duration: this.d * 0.45 }, t);
    this.tl.to(
      sprites.map((s) => s.scale),
      { x: 0.3, y: 0.3, duration: this.d * 0.45 },
      t,
    );
    if (detach) this.forget(ids);
    else for (const id of ids) this.pos.delete(id);
  }

  /** O glóbulo deixou de existir: sai dos agrupamentos e do layout. */
  private forget(ids: number[]) {
    this.detach(ids);
    for (const id of ids) this.pos.delete(id);
  }

  private arrange(): Layout {
    // Frações: espaço para o sinal entre as filhas enquanto ele está à vista.
    const gap = this.slow && !this.faded ? SLOW.gap : GAP;
    // …e lugar para o rótulo de cada filha embaixo dela.
    const items = this.bins.map((b) => ({
      b,
      // Frações: azuis e vermelhos em faixas separadas, para ver quem anula quem.
      l: cellLayout(
        this.degrees(b.globs),
        false,
        this.slow ? b.globs.map((g) => this.sign.get(g) === "neg") : undefined,
      ),
      below: this.slow && !this.faded && this.pills.has(b.key) ? SLOW.pill : 0,
    }));
    const rows: { items: typeof items; w: number; h: number }[] = [];
    for (const it of items) {
      const row = rows[rows.length - 1];
      if (row && row.w + gap + it.l.width <= MAX_ROW) {
        row.items.push(it);
        row.w += gap + it.l.width;
        row.h = Math.max(row.h, it.l.height + it.below);
      } else {
        rows.push({ items: [it], w: it.l.width, h: it.l.height + it.below });
      }
    }
    const totalW = Math.max(0, ...rows.map((r) => r.w));
    const totalH = rows.reduce((s, r) => s + r.h, 0) + gap * Math.max(0, rows.length - 1);
    const rects = new Map<string, Rect>();
    const slots = new Map<number, Slot>();
    let y = -totalH / 2;
    for (const row of rows) {
      let x = -row.w / 2;
      for (const { b, l, below } of row.items) {
        const cx = x + l.width / 2;
        const cy = y + (row.h - below) / 2;
        rects.set(b.key, { x: cx, y: cy, w: l.width, h: l.height });
        // O giro da fatia vai junto: sem ele as fatias de uma pizza se empilham.
        b.globs.forEach((g, i) => slots.set(g, { x: cx + l.slots[i].x, y: cy + l.slots[i].y, r: l.slots[i].r }));
        x += l.width + gap;
      }
      y += row.h + gap;
    }
    return {
      width: Math.max(MIN_SIDE, totalW + 2 * PAD),
      height: Math.max(MIN_SIDE, totalH + 2 * PAD),
      rects,
      slots,
    };
  }

  /**
   * Compacta: o resultado vira a grade final da célula avaliada (acima de 100, a grade 10×10
   * esmaecida, com os demais glóbulos empilhados sob ela); o resto espera ao lado.
   */
  private collapsed(): Layout {
    const result = this.bins.find((b) => b.key === "result")?.globs ?? [];
    const c = cellLayout(this.degrees(result));
    const slots = new Map<number, Slot>();
    result.forEach((g, i) => slots.set(g, c.slots[i]));
    const aside = this.bins.find((b) => b.key === "aside");
    if (aside) {
      const a = cellLayout(dots(aside.globs.length), false);
      const ax = c.width / 2 + GAP + a.width / 2;
      aside.globs.forEach((g, i) => slots.set(g, { x: ax + a.slots[i].x, y: a.slots[i].y }));
    }
    return { width: c.width, height: c.height, rects: new Map(), slots };
  }

  /** `spread`: a maior espera de um glóbulo; nas Frações a caixa só assenta depois do último. */
  private relayout(at: number, dur: number, collapse: boolean, spread = 0) {
    const boxDur = this.slow ? dur + spread : dur;
    const lay = collapse ? this.collapsed() : this.arrange();
    const ease = collapse ? (this.slow ? "power2.inOut" : "elastic.out(1, 0.75)") : this.slow ? "power2.inOut" : "back.out(1.4)";
    const { width, height } = lay;
    // Frações: a caixa que encolhe espera a última peça sair do lugar antigo.
    const shrink = this.slow && spread > 0 && width <= this.size.w && height <= this.size.h;
    const boxAt = shrink ? at + spread : at;
    this.size = { w: width, h: height };
    // A legenda, enquanto à vista, também precisa caber.
    this.tl.call(() => this.onSize?.(Math.max(width, this.faded ? 0 : (this.caption?.c.width ?? 0)), height), [], boxAt);
    this.tl.to(this.box, { w: width, h: height, duration: shrink ? dur : boxDur, ease: this.slow ? ease : "back.out(1.2)", onUpdate: this.drawBody }, boxAt);
    if (collapse) {
      this.tl.call(() => {
        this.box.dashed = false;
        this.drawBody();
      }, [], at + dur);
      const result = this.bins.find((b) => b.key === "result")?.globs ?? [];
      if (cellLayout(this.degrees(result)).faded) {
        const resultDots = result.filter((g) => this.degrees([g])[0] === 0);
        this.tl.to(this.spritesOf(resultDots), { alpha: 0.3, duration: dur }, at);
      }
    }

    const framed = this.bins.filter((b) => b.frame !== "none" && lay.rects.has(b.key));
    const keys = new Set(framed.map((b) => b.key));
    for (const [key, f] of this.frames) {
      if (keys.has(key)) continue;
      // Frações: a moldura que esvaziou some logo, sem cruzar com a que fica.
      this.tl.to(f.r, { a: 0, duration: this.slow ? 0.35 : dur * 0.6, onUpdate: f.draw }, at);
      this.frames.delete(key);
    }
    for (const b of framed) {
      const rect = lay.rects.get(b.key)!;
      let f = this.frames.get(b.key);
      if (!f) {
        f = new Frame(b.frame === "cell" ? "cell" : "group", rect, 0, seedOf(b.key));
        this.frames.set(b.key, f);
        this.frameLayer.addChild(f.g);
      }
      const a = this.dimmed.has(b.key) ? 0.35 : 1;
      // Frações: a moldura anda no mesmo passo das peças, sem se descolar delas.
      this.tl.to(f.r, { ...rect, a, duration: boxDur, ease: this.slow ? ease : "back.out(1.2)", onUpdate: f.draw }, at);
      // O rótulo da filha acompanha a moldura.
      const p = this.pills.get(b.key)?.pill;
      if (p) this.tl.to(p.c, { x: rect.x, y: rect.y + rect.h / 2 + 8 + p.h / 2, duration: dur, ease: "power2.inOut" }, at);
    }
    // O sinal fica entre as duas primeiras filhas.
    const pair = framed.filter((b) => this.pills.has(b.key)).map((b) => lay.rects.get(b.key)!);
    if (this.slow && !this.faded && pair.length >= 2) {
      const [l, r] = pair;
      const x = (l.x + l.w / 2 + r.x - r.w / 2) / 2;
      this.tl.to(this.op, { x, y: (l.y + r.y) / 2, duration: dur, ease: "power2.inOut" }, at);
    }

    // Muitos glóbulos: cada agrupamento anda junto, como um bloco.
    const many = lay.slots.size > MANY;
    for (const [g, slot] of lay.slots) {
      const s = this.sprites.get(g);
      const old = this.pos.get(g);
      if (!s || (old && old.x === slot.x && old.y === slot.y && old.r === slot.r)) continue;
      // Fatias não tremem: a pizza precisa fechar.
      const still = collapse || many || slot.r !== undefined;
      const target = still ? slot : { x: slot.x + jitter(), y: slot.y + jitter() };
      const delay = this.delay.get(g) ?? (many ? 0 : Math.random() * this.d * 0.12);
      this.tl.to(s, { x: target.x, y: target.y, rotation: target.r ?? 0, duration: dur, ease }, at + delay);
      this.pos.set(g, target);
    }
  }

  /** O resto deixa a mãe e forma a célula resto no lugar dela. */
  private spawn(t: number, dur: number) {
    const aside = this.bins.find((b) => b.key === "aside");
    if (!aside || !this.rest) return;
    const r = this.rest;
    const l = cellLayout(dots(aside.globs.length));
    const frame = new Frame("cell", { x: r.x, y: r.y, w: l.width, h: l.height }, 0, seedOf("rest"));
    this.frameLayer.addChild(frame.g);
    this.tl.to(frame.r, { a: 1, duration: dur, onUpdate: frame.draw }, t);
    aside.globs.forEach((g, i) => {
      const s = this.sprites.get(g);
      const slot = l.slots[i] ?? { x: 0, y: 0 };
      if (s) this.tl.to(s, { x: r.x + slot.x, y: r.y + slot.y, duration: dur, ease: "back.out(1.4)" }, t);
    });
  }

  private drawBody = () => {
    const { w, h, dashed } = this.box;
    cellBody(this.body.clear(), 0, 0, w, h, 16, { width: 2, color: theme.cellStroke }, dashed, this.seed);
    this.label.c.position.set(0, h / 2 + 8 + this.label.h / 2);
    this.caption?.c.position.set(0, -h / 2 - 12 - this.caption.h / 2);
  };

  /** Os rótulos das filhas, o sinal e a legenda somem (uma vez só). */
  private fadeLabels(t: number) {
    if (this.faded) return;
    this.faded = true;
    const all = this.caption ? [...this.fading, this.caption.c] : this.fading;
    this.tl.to(all, { alpha: 0, duration: this.d * 0.5 }, t);
  }

  /**
   * Lupa em ritmo de aula (ESPEC-v3 §6): a legenda explica o denominador comum; linhas de corte
   * crescem sobre cada item; pausa; as fatias se separam e o rótulo da filha mostra o mesmo valor
   * em peças novas (`4/3 = 8/6`). Devolve quando a rearrumação pode começar, relativo a `t`.
   */
  private slowRefine(step: RefineStep, t: number): number {
    let at = t;
    if (step.caption) {
      this.caption ??= pill(step.caption, this.resolution, 18);
      this.caption.set(step.caption);
      this.caption.c.alpha = 0;
      this.container.addChild(this.caption.c);
      this.drawBody();
      this.tl.to(this.caption.c, { alpha: 1, duration: 0.6 }, at);
      const { w, h } = this.size;
      const width = this.caption.c.width;
      this.tl.call(() => this.onSize?.(Math.max(w, width), h), [], at);
      at += SLOW.caption;
    }
    const lines: Graphics[] = [];
    let cutEnd = 0;
    const slice = (2 * Math.PI) / step.parts;
    step.globs.forEach((id) => {
      const from = this.pos.get(id) ?? { x: 0, y: 0 };
      const p = this.parts.get(id) ?? 1;
      const k = step.parts / p;
      const start = (from.r ?? 0) - Math.PI / 2;
      // O ponto inteiro ganha todos os cortes; a fatia, só os de dentro (as bordas já existem).
      const cuts = Array.from({ length: p === 1 ? k : k - 1 }, (_, i) => (p === 1 ? i : i + 1));
      const gap = Math.min(0.2, 1.4 / cuts.length);
      cuts.forEach((j, n) => {
        const a = start + j * slice;
        const g = new Graphics()
          .moveTo(0, 0)
          .lineTo(Math.cos(a) * (PIE_R + 3), Math.sin(a) * (PIE_R + 3))
          .stroke({ width: 2, color: theme.text, cap: "round" });
        g.position.set(from.x, from.y);
        g.scale.set(0);
        this.globLayer.addChild(g);
        this.tl.to(g.scale, { x: 1, y: 1, duration: SLOW.cut, ease: "power1.out" }, at + n * gap);
        lines.push(g);
        cutEnd = Math.max(cutEnd, n * gap + SLOW.cut);
      });
    });
    const swap = at + cutEnd + SLOW.hold;
    step.globs.forEach((g, k) => this.refine(g, step.created[k], step.parts, swap));
    this.tl.to(lines, { alpha: 0, duration: 0.4 }, swap + 0.1);
    const key = step.created[0]?.[0] !== undefined ? this.binOf(step.created[0][0]) : undefined;
    const child = key ? this.pills.get(key) : undefined;
    if (child && step.label) {
      const { pill: p, text } = child;
      const label = step.label;
      this.tl.call(() => p.set(`${text} = ${label}`), [], swap);
      this.tl.to(p.c.scale, { x: 1.2, y: 1.2, duration: 0.3, yoyo: true, repeat: 1 }, swap);
    }
    return swap - t + this.d * 0.6 + 0.4;
  }
}
