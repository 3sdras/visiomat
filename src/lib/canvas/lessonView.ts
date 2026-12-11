import { Application, Container, Graphics, Text } from "pixi.js";
import gsap from "gsap";
import { theme } from "./theme";
import { contrast } from "../palette";
import type { BraceDto, PictureDto, Tone, UnitDto } from "../types";

/** Desenho do modo Por quê? (ESPEC-v4 §3): o Rust manda cada etapa inteira; aqui só se anima a diferença. */
const SIDE = 240;
const STRIP_H = 64;
const GAP = 12;
/** Entre as duas faixas: as chaves de cima e de baixo moram aí. */
const STRIP_ROW_GAP = 76;
/** Margem para as chaves em volta do desenho. */
const PAD = 80;
const MAX_SCALE = 1.6;
/** Cor de cada tom na paleta à vista (ESPEC-v5). */
function tone(t: Tone): number {
  const map: Record<Tone, number> = {
    empty: theme.cellFill,
    a: theme.lessonA,
    b: theme.lessonB,
    b2: theme.lessonB2,
    both: theme.lessonBoth,
    part: theme.lessonPart,
    pos: theme.pos,
    neg: theme.neg,
  };
  return map[t];
}
/** Tons claros pedem número escuro. */
const DARK = new Set<Tone>(["b", "b2", "both"]);
const hex = (n: number) => `#${n.toString(16).padStart(6, "0")}`;

/** Número sobre o tom: texto, ou o mais escuro entre texto e fundo nos tons claros; o outro se faltar contraste. */
function numberFill(t: Tone): number {
  const [text, back] = [theme.text, theme.background];
  const darker = contrast(hex(text), "#000000") < contrast(hex(back), "#000000") ? text : back;
  const want = DARK.has(t) ? darker : text;
  const other = want === text ? back : text;
  return contrast(hex(want), hex(tone(t))) < 2 ? other : want;
}

interface UnitView {
  dto: UnitDto;
  c: Container;
  cells: Graphics[];
  cuts: Graphics;
  numbers: (Text | null)[];
}

interface BraceView {
  key: string;
  c: Container;
}

const unitKey = (u: UnitDto) => `${u.x},${u.y}`;
const braceKey = (b: BraceDto) => `${b.axis}${b.line}:${b.from}-${b.to}:${b.after}:${b.text}`;

function mix(from: number, to: number, k: number) {
  const ch = (c: number, s: number) => (c >> s) & 0xff;
  const lerp = (s: number) => Math.round(ch(from, s) + (ch(to, s) - ch(from, s)) * k) << s;
  return lerp(16) | lerp(8) | lerp(0);
}

export class LessonView {
  private app: Application | null = null;
  private destroyed = false;
  private resizer: ResizeObserver | null = null;
  private world = new Container();
  private unitLayer = new Container();
  private braceLayer = new Container();
  private units = new Map<string, UnitView>();
  private braces: BraceView[] = [];
  private picture: PictureDto | null = null;
  private tl: gsap.core.Timeline | null = null;

  async mount(host: HTMLElement) {
    const app = new Application();
    await app.init({
      resizeTo: host,
      background: theme.background,
      antialias: true,
      autoDensity: true,
      resolution: window.devicePixelRatio,
    });
    if (this.destroyed) {
      app.destroy(true);
      return;
    }
    this.app = app;
    host.appendChild(app.canvas);
    this.world.addChild(this.unitLayer, this.braceLayer);
    app.stage.addChild(this.world);
    this.resizer = new ResizeObserver(() => {
      app.resize();
      this.fit(null, 0);
    });
    this.resizer.observe(host);
    if (this.picture) this.show(this.picture, false);
  }

  destroy() {
    this.destroyed = true;
    this.tl?.kill();
    this.resizer?.disconnect();
    this.app?.destroy(true, { children: true });
  }

  /** Cores novas (ESPEC-v5): a etapa à vista aparece pronta, já com elas. */
  repaint() {
    if (!this.app) return;
    this.app.renderer.background.color = theme.background;
    this.show(this.picture, false);
  }

  /**
   * Mostra uma etapa. `animate`: a diferença para a etapa à vista anima (inteiros novos, cortes,
   * tons célula a célula, números um a um, chaves); senão o desenho aparece pronto.
   */
  show(picture: PictureDto | null, animate: boolean) {
    this.tl?.progress(1).kill();
    this.tl = null;
    this.picture = picture;
    if (!this.app) return;
    if (!picture) {
      this.clear();
      return;
    }
    if (!animate) {
      this.clear();
      for (const u of picture.units) this.addUnit(u, u.cells, true);
      for (const b of picture.braces) this.addBrace(b, 1);
      this.fit(null, 0);
      return;
    }
    const tl = gsap.timeline();
    this.tl = tl;
    this.fit(tl, 0.6);

    // O que sai.
    const keep = new Set(picture.units.map(unitKey));
    for (const [key, v] of this.units) {
      if (keep.has(key)) continue;
      tl.to(v.c, { alpha: 0, duration: 0.3, onComplete: () => v.c.destroy({ children: true }) }, 0);
      this.units.delete(key);
    }
    const braceKeys = new Set(picture.braces.map(braceKey));
    const old = new Set<string>();
    this.braces = this.braces.filter((b) => {
      if (braceKeys.has(b.key)) {
        old.add(b.key);
        return true;
      }
      tl.to(b.c, { alpha: 0, duration: 0.3, onComplete: () => b.c.destroy({ children: true }) }, 0);
      return false;
    });

    // Inteiros novos aparecem vazios; cortes novos crescem do centro.
    let toneAt = 0;
    for (const u of picture.units) {
      const v = this.units.get(unitKey(u));
      if (!v) {
        const nv = this.addUnit(u, u.cells.map(() => "empty"), false);
        nv.c.alpha = 0;
        tl.to(nv.c, { alpha: 1, duration: 0.5 }, 0);
        toneAt = Math.max(toneAt, 0.6);
      } else if (v.dto.cols !== u.cols || v.dto.rows !== u.rows) {
        this.recut(tl, v, u);
        toneAt = Math.max(toneAt, 1.2);
      }
    }

    // Tons célula a célula, na ordem de leitura; as chaves novas chegam junto.
    for (const b of picture.braces) {
      if (old.has(braceKey(b))) continue;
      const bv = this.addBrace(b, 0);
      tl.to(bv.c, { alpha: 1, duration: 0.4 }, toneAt);
    }
    const changes: { g: Graphics; from: Tone; to: Tone }[] = [];
    for (const u of picture.units) {
      const v = this.units.get(unitKey(u))!;
      u.cells.forEach((to, i) => {
        const from = v.dto.cells[i];
        if (from !== to) changes.push({ g: v.cells[i], from, to });
      });
    }
    const gap = changes.length > 1 ? Math.min(0.15, 2 / changes.length) : 0;
    changes.forEach(({ g, from, to }, i) => {
      const o = { k: 0 };
      const update = () => (g.tint = mix(tone(from), tone(to), o.k));
      tl.to(o, { k: 1, duration: 0.35, onUpdate: update }, toneAt + i * gap);
    });
    const numberAt = toneAt + (changes.length ? (changes.length - 1) * gap + 0.4 : 0);

    // Números um a um, em ordem.
    const born: { t: Text; n: number }[] = [];
    for (const u of picture.units) {
      const v = this.units.get(unitKey(u))!;
      u.numbers.forEach((n, i) => {
        const t = v.numbers[i];
        if (t && Number(t.text) !== n) {
          tl.to(t, { alpha: 0, duration: 0.25, onComplete: () => t.destroy() }, 0);
          v.numbers[i] = null;
        }
        if (n > 0 && !v.numbers[i]) {
          const nt = this.number(v, u, i, n);
          nt.alpha = 0;
          born.push({ t: nt, n });
        }
      });
      v.dto = u;
    }
    born.sort((a, b) => a.n - b.n);
    const step = born.length > 1 ? Math.min(0.12, 2.5 / born.length) : 0;
    born.forEach(({ t }, i) => {
      tl.to(t, { alpha: 1, duration: 0.25 }, numberAt + i * step);
      tl.fromTo(t.scale, { x: 0.4, y: 0.4 }, { x: 1, y: 1, duration: 0.25, ease: "back.out(2)" }, numberAt + i * step);
    });
  }

  private clear() {
    for (const v of this.units.values()) v.c.destroy({ children: true });
    for (const b of this.braces) b.c.destroy({ children: true });
    this.units.clear();
    this.braces = [];
  }

  private rect(u: UnitDto) {
    const h = u.strip ? STRIP_H : SIDE;
    const y = u.strip ? u.y * (STRIP_H + STRIP_ROW_GAP) : u.y * (SIDE + GAP);
    return { x: u.x * (SIDE + GAP), y, w: SIDE, h };
  }

  /** `tones`: o tom com que as células nascem. `numbers`: já com os números do Rust. */
  private addUnit(u: UnitDto, tones: Tone[], numbers: boolean): UnitView {
    const r = this.rect(u);
    const c = new Container();
    c.position.set(r.x, r.y);
    this.unitLayer.addChild(c);
    const v: UnitView = { dto: { ...u, cells: tones }, c, cells: [], cuts: new Graphics(), numbers: [] };
    this.fill(v, u, tones);
    c.addChild(v.cuts);
    this.drawCuts(v.cuts, u, 1);
    const border = new Graphics().rect(0, 0, r.w, r.h).stroke({ width: 2, color: theme.cellStroke });
    c.addChild(border);
    v.numbers = u.cells.map(() => null);
    if (numbers) u.numbers.forEach((n, i) => n > 0 && this.number(v, u, i, n));
    this.units.set(unitKey(u), v);
    return v;
  }

  /** Células de `u` com os tons dados, atrás dos cortes. */
  private fill(v: UnitView, u: UnitDto, tones: Tone[]) {
    const { w, h } = this.rect(u);
    const [cw, ch] = [w / u.cols, h / u.rows];
    for (const g of v.cells) g.destroy();
    v.cells = tones.map((t, i) => {
      const g = new Graphics().rect((i % u.cols) * cw, Math.floor(i / u.cols) * ch, cw, ch).fill(0xffffff);
      g.tint = tone(t);
      v.c.addChildAt(g, 0);
      return g;
    });
  }

  /** Linhas de corte, crescendo do centro de cada uma (`k` de 0 a 1). */
  private drawCuts(g: Graphics, u: UnitDto, k: number) {
    const { w, h } = this.rect(u);
    g.clear();
    for (let i = 1; i < u.cols; i++) {
      const x = (i * w) / u.cols;
      g.moveTo(x, h / 2 - (h / 2) * k).lineTo(x, h / 2 + (h / 2) * k);
    }
    for (let i = 1; i < u.rows; i++) {
      const y = (i * h) / u.rows;
      g.moveTo(w / 2 - (w / 2) * k, y).lineTo(w / 2 + (w / 2) * k, y);
    }
    g.stroke({ width: 3, color: theme.background });
  }

  /** Novos cortes: as células já se repartem com o tom de antes; as linhas novas crescem. */
  private recut(tl: gsap.core.Timeline, v: UnitView, u: UnitDto) {
    const was = v.dto;
    const tones = u.cells.map((_, i) => {
      const [cc, rr] = [i % u.cols, Math.floor(i / u.cols)];
      const oc = Math.floor((cc * was.cols) / u.cols);
      const or = Math.floor((rr * was.rows) / u.rows);
      return was.cells[or * was.cols + oc];
    });
    for (const t of v.numbers) t?.destroy();
    v.numbers = u.cells.map(() => null);
    const cuts = v.cuts;
    // Mesmos tons, células menores: nada muda à vista até as linhas novas crescerem por cima.
    this.fill(v, u, tones);
    const extra = new Graphics();
    v.c.addChild(extra);
    const o = { k: 0 };
    tl.to(o, { k: 1, duration: 0.9, ease: "power2.inOut", onUpdate: () => this.drawCuts(extra, u, o.k) }, 0.1);
    tl.call(() => {
      extra.destroy();
      this.drawCuts(cuts, u, 1);
    }, [], 1.05);
    v.dto = { ...u, cells: tones };
  }

  private number(v: UnitView, u: UnitDto, i: number, n: number): Text {
    const { w, h } = this.rect(u);
    const [cw, ch] = [w / u.cols, h / u.rows];
    const size = Math.max(9, Math.min(28, Math.min(cw, ch) * 0.5));
    const t = new Text({
      text: String(n),
      style: {
        fontFamily: theme.font,
        fontSize: size,
        fontWeight: "700",
        fill: numberFill(u.cells[i]),
      },
      resolution: window.devicePixelRatio * 2,
    });
    t.anchor.set(0.5);
    t.position.set((i % u.cols) * cw + cw / 2, Math.floor(i / u.cols) * ch + ch / 2);
    v.c.addChild(t);
    v.numbers[i] = t;
    return t;
  }

  /** Colunas (ou linhas) `c` da linha (ou coluna) de inteiros `line`: posição na tela. */
  private span(b: BraceDto) {
    const units = this.picture!.units.filter((u) => (b.axis === "x" ? u.y : u.x) === b.line);
    const u = units[0];
    const r = this.rect(u);
    const parts = b.axis === "x" ? u.cols : u.rows;
    const size = b.axis === "x" ? r.w : r.h;
    const stride = b.axis === "x" ? SIDE + GAP : u.strip ? STRIP_H + STRIP_ROW_GAP : SIDE + GAP;
    const at = (c: number) => Math.floor(c / parts) * stride + ((c % parts) * size) / parts;
    const from = at(b.from);
    const to = at(b.to - 1) + size / parts;
    const edge =
      b.axis === "x"
        ? b.after
          ? Math.max(...units.map((x) => this.rect(x).y + this.rect(x).h))
          : r.y
        : b.after
          ? Math.max(...units.map((x) => this.rect(x).x + this.rect(x).w))
          : r.x;
    return { from, to, edge };
  }

  private addBrace(b: BraceDto, alpha: number): BraceView {
    const c = new Container();
    c.alpha = alpha;
    const { from, to, edge } = this.span(b);
    const dir = b.after ? 1 : -1;
    const off = edge + dir * 14;
    const g = new Graphics();
    const text = new Text({
      text: b.text,
      style: { fontFamily: theme.font, fontSize: 26, fontWeight: "600", fill: theme.text },
      resolution: window.devicePixelRatio * 2,
    });
    if (b.axis === "x") {
      g.moveTo(from + 2, off - dir * 8).lineTo(from + 2, off).lineTo(to - 2, off).lineTo(to - 2, off - dir * 8);
      text.anchor.set(0.5, b.after ? 0 : 1);
      text.position.set((from + to) / 2, off + dir * 6);
    } else {
      g.moveTo(off - dir * 8, from + 2).lineTo(off, from + 2).lineTo(off, to - 2).lineTo(off - dir * 8, to - 2);
      text.anchor.set(b.after ? 0 : 1, 0.5);
      text.position.set(off + dir * 8, (from + to) / 2);
    }
    g.stroke({ width: 2, color: theme.text });
    c.addChild(g, text);
    this.braceLayer.addChild(c);
    const view = { key: braceKey(b), c };
    this.braces.push(view);
    return view;
  }

  /** O desenho inteiro cabe na tela, centrado. */
  private fit(tl: gsap.core.Timeline | null, dur: number) {
    if (!this.app || !this.picture || this.picture.units.length === 0) return;
    const rects = this.picture.units.map((u) => this.rect(u));
    const x0 = Math.min(...rects.map((r) => r.x)) - PAD;
    const y0 = Math.min(...rects.map((r) => r.y)) - PAD;
    const x1 = Math.max(...rects.map((r) => r.x + r.w)) + PAD;
    const y1 = Math.max(...rects.map((r) => r.y + r.h)) + PAD;
    const { width, height } = this.app.screen;
    const s = Math.min(width / (x1 - x0), height / (y1 - y0), MAX_SCALE);
    const target = { x: width / 2 - ((x0 + x1) / 2) * s, y: height / 2 - ((y0 + y1) / 2) * s };
    if (!tl || dur === 0) {
      this.world.scale.set(s);
      this.world.position.set(target.x, target.y);
      return;
    }
    tl.to(this.world.scale, { x: s, y: s, duration: dur, ease: "power2.inOut" }, 0);
    tl.to(this.world.position, { ...target, duration: dur, ease: "power2.inOut" }, 0);
  }
}
