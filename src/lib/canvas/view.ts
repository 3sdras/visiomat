import { gsap } from "gsap";
import { Application, Container, type FederatedPointerEvent } from "pixi.js";
import type { Tool } from "../state.svelte";
import type { CellDto, EquationDto, Module, OpenedDto, Script, Step } from "../types";
import { Camera, MIN_SCALE, type View } from "./camera";
import { GlobArt, detailAt } from "./art";
import { CellView, type Highlight } from "./cellView";
import { EquationView } from "./equationView";
import { Backdrop, calm, microscope } from "./style";
import { BOX, LABEL_SPACE, cellLayout, dots, kindOf, setBigDots } from "./layout";
import { Reaction, type RestTarget } from "./reaction";
import { theme } from "./theme";

const DRAG_THRESHOLD = 4;
const ZOOM_CLICK = 1.5;
const SPAWN_STEP = 110;
const SPAWN_MARGIN = 50;
const DOUBLE_CLICK_MS = 350;
/** Passo da busca por lugar livre e folga lateral entre células. */
const NUDGE_STEP = 40;
const NUDGE_GAP = 24;
/** Opacidade da cena atrás do modo isolamento. */
const DIMMED = 0.15;
/** Pausa no resultado antes de voltar à vista aberta. */
const REPLAY_HOLD = 0.6;
/** Frações (ESPEC-v3 §6): escala de início e o máximo do enquadramento automático. */
const FRACTIONS_SCALE = 2;
const FIT_MAX_SCALE = 3;

export interface ViewHandlers {
  click(id: number): void;
  background(): void;
  move(id: number, x: number, y: number): void;
  /** Duplo clique numa célula da cena. */
  open(id: number): void;
  /** Passo a passo: reação parada depois da fase `n` de `total`; null quando segue. */
  step(at: { n: number; total: number } | null): void;
  /** Duplo clique num filho da célula aberta. */
  openChild(id: number): void;
}

/** Nível aberto: a mãe montada desenhada no lugar da célula `anchor`. */
interface Isolated {
  anchor: number;
  opened: OpenedDto;
  view: CellView;
}

const find = <T extends Step["type"]>(script: Script, type: T) =>
  script.flat().find((s): s is Extract<Step, { type: T }> => s.type === type);

type Gesture =
  /** `side`: lado da balança sob o ponteiro (o duplo clique abre a história dele). */
  | { kind: "drag"; id: number; side: number | null; sx: number; sy: number; ox: number; oy: number; moved: boolean }
  | { kind: "pan"; sx: number; sy: number; lx: number; ly: number; moved: boolean };

const isTyping = (t: EventTarget | null) =>
  t instanceof HTMLInputElement || t instanceof HTMLSelectElement || t instanceof HTMLTextAreaElement;

/** Cena PixiJS: desenha as células que o Rust mandou e traduz gestos em pedidos. */
export class SceneView {
  private app: Application | null = null;
  private world = new Container();
  private camera: Camera | null = null;
  private art: GlobArt | null = null;
  /** Lado da caixa na tela, em px: acompanha a câmera quadro a quadro (zoom semântico). */
  private boxPx = BOX;
  /** Itens de nível superior: células e balanças. */
  private views = new Map<number, CellView | EquationView>();
  /** Fundo do estilo, fixo na tela, atrás da cena (ESPEC-v5 §5). */
  private backdrop = new Backdrop();
  private cells: CellDto[] = [];
  private equations: EquationDto[] = [];
  /** Módulo da cena: decide a letra das caixas e o tamanho dos pontos. */
  private module: Module = "integers";
  private picked: number | null = null;
  private candidates = false;
  private hovered: number | null = null;
  private tool: Tool = "select";
  private gesture: Gesture | null = null;
  private space = false;
  private alt = false;
  private destroyed = false;
  /** Cores trocadas durante a reação: redesenha quando ela acabar. */
  private repaintPending = false;
  /** O `resizeTo` do Pixi só ouve a janela; o painel recolhível muda a largura do canvas sozinho. */
  private resizer: ResizeObserver | null = null;
  /** Durante a reação a vista não segue a cena e não aceita gestos em células. */
  private frozen = false;
  private isoLayer = new Container();
  private iso: Isolated | null = null;
  /** Câmera antes de entrar no isolamento. */
  private saved: View | null = null;
  private replaying: { reaction: Reaction; done: () => void } | null = null;
  /** Reações do `=` em curso, uma por lado numa balança (Esc pula para o fim). */
  private current: Reaction[] = [];
  /** Esc numa conta com grupos: os níveis que faltam também vão direto ao resultado. */
  skipping = false;
  private speed = 1;
  private stepping = false;
  /** Filho da célula aberta sob o último pointerdown. */
  private isoHit: number | null = null;
  private lastTap = { id: -1, t: 0 };

  constructor(private handlers: ViewHandlers) {}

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
    this.resizer = new ResizeObserver(() => {
      app.resize();
      this.backdrop.resize(app.screen.width, app.screen.height);
    });
    this.resizer.observe(host);
    this.art = new GlobArt(app.renderer);
    this.art.letter = this.module === "mystery" ? "?" : "x";
    app.stage.addChild(this.backdrop.container, this.world);
    this.backdrop.draw(app.screen.width, app.screen.height);
    app.stage.eventMode = "static";
    app.stage.hitArea = app.screen;
    app.stage.on("pointerdown", (e) => this.onBackgroundDown(e));
    this.camera = new Camera(this.world, () => app.screen, () => this.onScale());
    this.camera.reset(false, this.baseScale());
    app.ticker.add(this.onTick);

    app.canvas.addEventListener("wheel", this.onWheel, { passive: false });
    window.addEventListener("pointermove", this.onPointerMove);
    window.addEventListener("pointerup", this.onPointerUp);
    window.addEventListener("keydown", this.onKey);
    window.addEventListener("keyup", this.onKey);
    window.addEventListener("blur", this.onBlur);
    this.sync();
    this.updateCursor();
  }

  destroy() {
    this.destroyed = true;
    this.resizer?.disconnect();
    window.removeEventListener("pointermove", this.onPointerMove);
    window.removeEventListener("pointerup", this.onPointerUp);
    window.removeEventListener("keydown", this.onKey);
    window.removeEventListener("keyup", this.onKey);
    window.removeEventListener("blur", this.onBlur);
    this.camera?.stop();
    if (this.app) {
      this.app.canvas.removeEventListener("wheel", this.onWheel);
      this.app.destroy(true, { children: true });
      this.art?.destroy();
    }
    this.app = null;
    this.views.clear();
    this.iso = null;
    this.replaying = null;
  }

  /** `candidates`: o estado pede um operando; a célula sob o cursor ganha destaque. */
  render(cells: CellDto[], equations: EquationDto[], picked: number | null, candidates: boolean) {
    this.cells = cells;
    this.equations = equations;
    this.picked = picked;
    this.candidates = candidates;
    this.sync();
  }

  /**
   * Módulo da cena: caixa `?` na Caixa-mistério (ESPEC-v2 §9) e pontos do tamanho da pizza nas
   * Frações (§10.1). As vistas são refeitas com o desenho novo.
   */
  setModule(module: Module) {
    if (module === this.module) return;
    const fractions = (this.module === "fractions") !== (module === "fractions");
    this.module = module;
    // Frações começam de perto (ESPEC-v3 §6).
    if (fractions) this.camera?.reset(false, this.baseScale());
    setBigDots(module === "fractions");
    if (!this.art) return;
    this.art.letter = module === "mystery" ? "?" : "x";
    for (const v of this.views.values()) {
      gsap.killTweensOf(v.container);
      v.destroy();
    }
    this.views.clear();
    this.sync();
  }

  /** Centro da vista, em coordenadas da cena. */
  center() {
    return this.camera?.center() ?? { x: 0, y: 0 };
  }

  freeze() {
    this.frozen = true;
  }

  unfreeze() {
    this.frozen = false;
    if (this.repaintPending) this.repaint();
    else this.sync();
  }

  /**
   * Anima os roteiros sobre as mães montadas, juntos (os dois lados de uma balança); `before` =
   * cena antes do `=`, `after` = cena final. Ao terminar, libera a vista para mostrar a cena final.
   */
  async playReactions(list: { mother: number; script: Script }[], before: CellDto[], after: CellDto[]) {
    const started: { reaction: Reaction; view: CellView }[] = [];
    for (const { mother: motherId, script } of list) {
      const view = this.motherView(motherId);
      const mother = before.find((c) => c.id === motherId);
      if (!this.art || !view || !mother) continue;
      // Lupa e Juntar: a reação é da própria célula (ESPEC-v2 §10.1).
      const solo = mother.kind !== "assembled";
      const children = solo ? [mother] : before.filter((c) => mother.children.includes(c.id));
      // Um deslize em curso (balança recém-empurrada pelo Conferir) termina antes de medir a origem.
      const item = view.container.parent === this.world ? view.container : view.container.parent;
      if (item) for (const t of gsap.getTweensOf(item)) t.progress(1);
      const origin = this.world.toLocal(view.container.getGlobalPosition());
      const restDto = after.find((c) => c.tag !== null && !before.some((b) => b.id === c.id));
      const rest = restDto && list.length === 1 ? { x: restDto.x - origin.x, y: restDto.y - origin.y } : null;
      const reaction = new Reaction(
        this.art,
        solo ? view.soloSnapshot(mother.id) : view.snapshot(),
        children,
        script,
        rest,
        this.textResolution(),
        detailAt(this.boxPx),
        null,
        this.module === "fractions",
      );
      reaction.container.position.copyFrom(origin);
      // Frações: a câmera acompanha a reação, que cresce e encolhe (ESPEC-v3 §6).
      if (this.module === "fractions" && list.length === 1)
        reaction.onSize = (w, h) => this.frame(origin.x, origin.y, w, h + 2 * LABEL_SPACE);
      view.container.visible = false;
      this.world.addChild(reaction.container);
      started.push({ reaction, view });
    }
    this.current = started.map((s) => s.reaction);
    // Passo a passo: a reação mais longa conta os passos; as outras avançam junto.
    const lead = this.current.reduce<Reaction | null>((a, r) => (a && a.total >= r.total ? a : r), null);
    for (const r of this.current) {
      r.setSpeed(this.speed);
      r.setStepping(this.stepping);
      if (r === lead) r.onWait = (at) => this.handlers.step(at);
    }
    try {
      const done = Promise.all(this.current.map((r) => r.play()));
      if (this.skipping) this.skipReaction();
      await done;
    } finally {
      this.current = [];
      for (const { reaction, view } of started) {
        reaction.destroy();
        view.container.visible = true;
      }
      this.unfreeze();
    }
  }

  /** Vista da célula `id`: de nível superior ou lado de uma balança. */
  private motherView(id: number) {
    const v = this.views.get(id);
    if (v instanceof CellView) return v;
    for (const e of this.views.values()) {
      // Lado de balança, ou grupo dentro de outra conta (ESPEC-v3 §2).
      const inner = e instanceof EquationView ? e.side(id) : e.find(id);
      if (inner) return inner;
    }
    return undefined;
  }

  /** Mostra a célula aberta no lugar de `anchorId`, com a cena esmaecida. */
  showLevel(anchorId: number, opened: OpenedDto) {
    const anchor = this.motherView(anchorId);
    if (!this.art || !this.camera || !anchor) return;
    const at = this.world.toLocal(anchor.container.getGlobalPosition());
    this.saved ??= this.camera.save();
    this.buildLevel(anchorId, opened, at);
    this.camera.centerOn(at.x, at.y);
  }

  /** Desenha a célula aberta em `at` (no lugar da anterior, se houver). */
  private buildLevel(anchorId: number, opened: OpenedDto, at: { x: number; y: number }) {
    if (!this.art) return;
    this.clearLevel();
    const byId = new Map(opened.children.map((c) => [c.id, c]));
    const view = new CellView(this.art);
    view.setResolution(this.textResolution());
    view.setBoxSize(this.boxPx);
    view.setKnown(opened.known);
    view.update(opened.mother, true, (id) => byId.get(id));
    view.container.position.set(at.x, at.y);
    view.container.on("pointerdown", (e) => this.onIsoDown(e));
    this.isoLayer.addChild(view.container);
    this.world.addChild(this.isoLayer);
    this.iso = { anchor: anchorId, opened, view };
    this.applyIsolation();
  }

  /**
   * Cores novas (ESPEC-v5): texturas e vistas refeitas com elas; câmera e cena ficam. Durante a
   * reação do `=` espera ela acabar; a reexecução da célula aberta para.
   */
  repaint() {
    if (!this.app || !this.art) return;
    this.app.renderer.background.color = theme.background;
    this.backdrop.draw(this.app.screen.width, this.app.screen.height);
    if (this.frozen) {
      this.repaintPending = true;
      return;
    }
    this.repaintPending = false;
    const old = this.art;
    this.art = new GlobArt(this.app.renderer);
    this.art.letter = old.letter;
    for (const v of this.views.values()) {
      gsap.killTweensOf(v.container);
      v.destroy();
    }
    this.views.clear();
    const iso = this.iso;
    if (iso) this.buildLevel(iso.anchor, iso.opened, { x: iso.view.container.x, y: iso.view.container.y });
    this.sync();
    old.destroy();
  }

  exitIsolation() {
    this.clearLevel();
    this.applyIsolation();
    if (this.saved) this.camera?.goTo(this.saved);
    this.saved = null;
  }

  /** Reexecuta o roteiro da célula aberta; termina de volta na vista aberta. */
  replay(): Promise<void> {
    const iso = this.iso;
    if (!iso || !this.art) return Promise.resolve();
    this.stopReplay();
    const reaction = new Reaction(
      this.art,
      iso.view.snapshot(),
      iso.opened.children,
      iso.opened.script,
      restTarget(iso.opened.script),
      this.textResolution(),
      detailAt(this.boxPx),
      iso.opened.known,
      this.module === "fractions",
    );
    reaction.container.position.copyFrom(iso.view.container.position);
    this.prepare(reaction);
    iso.view.container.visible = false;
    this.isoLayer.addChild(reaction.container);
    return new Promise((resolve) => {
      const done = () => {
        if (this.replaying?.reaction !== reaction) return;
        this.replaying = null;
        this.handlers.step(null);
        reaction.destroy();
        iso.view.container.visible = true;
        resolve();
      };
      this.replaying = { reaction, done };
      void reaction.play().then(() =>
        gsap.delayedCall(REPLAY_HOLD / this.speed, () => {
          if (this.replaying?.reaction !== reaction) return;
          done();
          gsap.fromTo(iso.view.container, { alpha: 0 }, { alpha: 1, duration: 0.3 });
        }),
      );
    });
  }

  /** Interrompe a reexecução, voltando à vista aberta. */
  stopReplay() {
    this.replaying?.done();
  }

  private clearLevel() {
    this.stopReplay();
    this.iso?.view.destroy();
    this.iso = null;
    this.isoLayer.removeChildren();
  }

  private applyIsolation() {
    const anchor = this.iso?.anchor;
    for (const [id, v] of this.views) {
      v.container.visible = id !== anchor;
      v.container.alpha = this.iso ? DIMMED : 1;
      if (v instanceof EquationView) {
        v.left.container.visible = v.side(anchor ?? -1) !== v.left;
        v.right.container.visible = v.side(anchor ?? -1) !== v.right;
      }
    }
  }

  private onIsoDown(e: FederatedPointerEvent) {
    const iso = this.iso;
    if (!iso) return;
    const p = e.getLocalPosition(iso.view.container);
    const hit = iso.view
      .snapshot()
      .children.find((c) => Math.abs(p.x - c.x) <= c.width / 2 && Math.abs(p.y - c.y) <= c.height / 2);
    this.isoHit = hit?.id ?? null;
  }

  /** Segundo clique na mesma célula dentro do intervalo de duplo clique. */
  private isDouble(id: number) {
    const now = performance.now();
    const double = id === this.lastTap.id && now - this.lastTap.t < DOUBLE_CLICK_MS;
    this.lastTap = double ? { id: -1, t: 0 } : { id, t: now };
    return double;
  }

  /** Velocidade das reações; muda também a que estiver tocando. */
  setSpeed(speed: number) {
    this.speed = speed;
    for (const r of this.current) r.setSpeed(speed);
    this.replaying?.reaction.setSpeed(speed);
  }

  /** Passo a passo: pausa entre as fases; muda também a reação que estiver tocando. */
  setStepping(on: boolean) {
    this.stepping = on;
    for (const r of this.current) r.setStepping(on);
    this.replaying?.reaction.setStepping(on);
  }

  /** Passo a passo: toca a próxima fase da reação parada. */
  nextStep() {
    for (const r of this.current) r.next();
    this.replaying?.reaction.next();
  }

  private prepare(reaction: Reaction) {
    reaction.setSpeed(this.speed);
    reaction.setStepping(this.stepping);
    reaction.onWait = (at) => this.handlers.step(at);
  }

  /** Esc durante a reação do `=`: vai direto ao resultado (e pula os níveis seguintes). */
  skipReaction() {
    this.skipping = true;
    for (const r of this.current) r.skip();
  }

  /** Tremida curta de erro nas células envolvidas. */
  shake(ids: number[]) {
    for (const id of ids) {
      const c = this.views.get(id)?.container;
      if (!c) continue;
      const x = c.x;
      gsap.to(c, { keyframes: { x: [x + 8, x - 8, x + 5, x - 3, x] }, duration: 0.35, ease: "none" });
    }
  }

  setTool(tool: Tool) {
    this.tool = tool;
    this.updateCursor();
  }

  centerOn(x: number, y: number) {
    this.camera?.centerOn(x, y);
  }

  resetCamera() {
    this.camera?.reset(true, this.baseScale());
  }

  /** Escala de início: Frações de perto, para as fatias se lerem (ESPEC-v3 §6). */
  private baseScale() {
    return this.module === "fractions" ? FRACTIONS_SCALE : 1;
  }

  /**
   * Frações (ESPEC-v3 §6): a conta de centro (x, y) e tamanho w×h ocupa ~75% da vista. A câmera
   * só se mexe se ela ficar pequena (< 55%), grande demais (> 92%) ou fora da vista.
   */
  private frame(x: number, y: number, w: number, h: number) {
    if (!this.camera || !this.app) return;
    const { width, height } = this.app.screen;
    const s = this.camera.scale;
    const fill = Math.max((w * s) / width, (h * s) / height);
    const sx = this.world.x + x * s;
    const sy = this.world.y + y * s;
    const inside =
      sx - (w * s) / 2 >= 0 && sx + (w * s) / 2 <= width && sy - (h * s) / 2 >= 0 && sy + (h * s) / 2 <= height;
    const off = fill < 0.55 || fill > 0.92;
    if (inside && !off) return;
    const fit = Math.min(FIT_MAX_SCALE, (width * 0.75) / w, (height * 0.75) / h);
    const scale = off ? Math.max(fit, MIN_SCALE) : s;
    this.camera.centerOn(x, y, scale, true, 0.9);
  }

  /** Lugar livre perto do centro da vista para uma célula nova. */
  spawnPoint() {
    const c = this.camera?.center() ?? { x: 0, y: 0 };
    for (let r = 0; r < 20; r++) {
      for (let i = -r; i <= r; i++) {
        for (let j = -r; j <= r; j++) {
          if (Math.max(Math.abs(i), Math.abs(j)) !== r) continue;
          const p = { x: c.x + i * SPAWN_STEP, y: c.y + j * SPAWN_STEP };
          if (this.isFree(p.x, p.y)) return p;
        }
      }
    }
    return c;
  }

  /** Lugar livre à direita de `anchor` para `cell` (ex.: célula resto ao lado do quociente). */
  besidePoint(anchor: CellDto, cell: CellDto) {
    const aw = cellLayout(anchor.globs.map(kindOf)).width;
    const cw = cellLayout(cell.globs.map(kindOf)).width;
    const x0 = anchor.x + aw / 2 + SPAWN_MARGIN + cw / 2;
    for (let k = 0; k < 20; k++) {
      const p = { x: x0 + k * SPAWN_STEP, y: anchor.y };
      if (this.isFree(p.x, p.y, cell.id)) return p;
    }
    return { x: x0, y: anchor.y };
  }

  /**
   * Item que não cabe inteiro na vista (uma conta com grupos cresce): a câmera o centraliza e
   * afasta o quanto precisar para caber (ESPEC-v3 §2).
   */
  reveal(id: number) {
    const view = this.views.get(id);
    const item = this.cells.find((c) => c.id === id) ?? this.equations.find((e) => e.id === id);
    if (!view || !item || !this.camera || !this.app) return;
    const { width, height } = this.app.screen;
    const s = this.camera.scale;
    const w = view.footprint;
    const h = view.height + 2 * LABEL_SPACE;
    if (this.module === "fractions") return this.frame(item.x, item.y, w, h);
    const sx = this.world.x + item.x * s;
    const sy = this.world.y + item.y * s;
    const inside =
      sx - (w * s) / 2 >= 0 && sx + (w * s) / 2 <= width && sy - (h * s) / 2 >= 0 && sy + (h * s) / 2 <= height;
    if (inside) return;
    const fit = Math.min(s, (width * 0.9) / w, (height * 0.9) / h);
    this.camera.centerOn(item.x, item.y, Math.max(fit, MIN_SCALE));
  }

  /** Lugar livre mais próximo para a célula `id`; null se onde está não cobre nenhuma outra. */
  freeSpot(id: number) {
    const view = this.views.get(id);
    if (!view) return null;
    const fits = (x: number, y: number) =>
      [...this.views].every(([oid, o]) => {
        if (oid === id) return true;
        const dx = Math.abs(o.container.x - x);
        const dy = Math.abs(o.container.y - y);
        return dx >= (o.footprint + view.footprint) / 2 + NUDGE_GAP || dy >= (o.height + view.height) / 2 + LABEL_SPACE;
      });
    const { x, y } = view.container.position;
    if (fits(x, y)) return null;
    for (let r = 1; r <= 50; r++) {
      let best: { x: number; y: number } | null = null;
      for (let i = -r; i <= r; i++) {
        for (let j = -r; j <= r; j++) {
          if (Math.max(Math.abs(i), Math.abs(j)) !== r) continue;
          const p = { x: x + i * NUDGE_STEP, y: y + j * NUDGE_STEP };
          if (!fits(p.x, p.y)) continue;
          if (!best || Math.hypot(p.x - x, p.y - y) < Math.hypot(best.x - x, best.y - y)) best = p;
        }
      }
      if (best) return best;
    }
    return null;
  }

  private isFree(x: number, y: number, ignore?: number) {
    return [...this.views].every(([id, v]) => {
      if (id === ignore) return true;
      const p = v.container.position;
      return (
        Math.abs(p.x - x) > v.width / 2 + SPAWN_MARGIN ||
        Math.abs(p.y - y) > v.height / 2 + SPAWN_MARGIN
      );
    });
  }

  private sync() {
    if (!this.app || !this.art || this.frozen) return;
    const seen = new Set<number>();
    const dragging = this.gesture?.kind === "drag" ? this.gesture.id : null;
    const byId = new Map(this.cells.map((c) => [c.id, c]));
    const lookup = (id: number) => byId.get(id);
    for (const cell of this.cells) {
      if (!cell.topLevel) continue;
      seen.add(cell.id);
      let view = this.views.get(cell.id);
      const fresh = !view;
      if (!(view instanceof CellView)) {
        view?.destroy();
        view = new CellView(this.art);
        view.setResolution(this.textResolution());
        view.setBoxSize(this.boxPx);
        const id = cell.id;
        view.container.on("pointerdown", (e) => this.onCellDown(id, e));
        view.container.on("pointerover", () => this.setHovered(id));
        view.container.on("pointerout", () => this.setHovered(null));
        this.views.set(id, view);
        this.world.addChild(view.container);
      }
      // Mudança de lugar vinda do Rust (empurrão, erro ao mover): desliza até lá.
      const glide =
        !fresh && cell.id !== dragging && (view.container.x !== cell.x || view.container.y !== cell.y);
      view.update(cell, cell.id === dragging || glide, lookup);
      if (glide) gsap.to(view.container, { x: cell.x, y: cell.y, duration: 0.35, ease: "power2.out" });
      view.setHighlight(this.highlightOf(cell.id));
    }
    for (const eq of this.equations) {
      seen.add(eq.id);
      let view = this.views.get(eq.id);
      const fresh = !view;
      if (!(view instanceof EquationView)) {
        view?.destroy();
        view = new EquationView(this.art);
        view.setResolution(this.textResolution());
        view.setBoxSize(this.boxPx);
        const id = eq.id;
        view.container.on("pointerdown", (e) => this.onCellDown(id, e));
        view.container.on("pointerover", () => this.setHovered(id));
        view.container.on("pointerout", () => this.setHovered(null));
        this.views.set(id, view);
        this.world.addChild(view.container);
      }
      const glide =
        !fresh && eq.id !== dragging && (view.container.x !== eq.x || view.container.y !== eq.y);
      view.update(eq, eq.id === dragging || glide, lookup);
      if (glide) gsap.to(view.container, { x: eq.x, y: eq.y, duration: 0.35, ease: "power2.out" });
      view.setHighlight(this.highlightOf(eq.id));
    }
    for (const [id, view] of this.views) {
      if (!seen.has(id)) {
        // Um deslize em curso (empurrão) não pode sobreviver à vista: o gsap travaria a cada quadro.
        gsap.killTweensOf(view.container);
        view.destroy();
        this.views.delete(id);
      }
    }
    this.applyIsolation();
  }

  private highlightOf(id: number): Highlight {
    if (id === this.picked) return "picked";
    if (this.candidates && id === this.hovered) return "candidate";
    return "none";
  }

  private setHovered(id: number | null) {
    this.hovered = id;
    for (const [vid, v] of this.views) v.setHighlight(this.highlightOf(vid));
  }

  private textResolution() {
    const s = this.camera?.scale ?? 1;
    return Math.min(8, Math.max(1, window.devicePixelRatio * s));
  }

  private onTick = () => {
    this.breathe();
    const px = BOX * (this.camera?.scale ?? 1);
    if (px === this.boxPx) return;
    this.boxPx = px;
    for (const v of this.views.values()) v.setBoxSize(px);
    this.iso?.view.setBoxSize(px);
  };

  /** Microscópio: as células paradas respiram (nunca durante a reação nem com movimento reduzido). */
  private breathe() {
    if (!microscope() || this.frozen || calm()) return;
    const t = performance.now() / 1000;
    for (const [id, v] of this.views) v.breathe(t, id * 1.7);
    this.iso?.view.breathe(t, this.iso.anchor * 1.7);
  }

  private onScale() {
    const r = this.textResolution();
    for (const v of this.views.values()) v.setResolution(r);
    this.iso?.view.setResolution(r);
  }

  private onCellDown(id: number, e: FederatedPointerEvent) {
    if (this.frozen || this.iso || this.space || this.tool !== "select" || e.button !== 0) return;
    const view = this.views.get(id);
    if (!view) return;
    e.stopPropagation();
    this.world.addChild(view.container);
    const { x: ox, y: oy } = view.container.position;
    const side = view instanceof EquationView ? view.sideAt(e.global) : null;
    this.gesture = { kind: "drag", id, side, sx: e.clientX, sy: e.clientY, ox, oy, moved: false };
    this.updateCursor();
  }

  private onBackgroundDown(e: FederatedPointerEvent) {
    if (!this.camera) return;
    if (this.tool === "zoom" && !this.space && e.button === 0) {
      this.camera.zoomAt(e.global.x, e.global.y, e.altKey ? 1 / ZOOM_CLICK : ZOOM_CLICK);
      return;
    }
    const { clientX: x, clientY: y } = e;
    this.gesture = { kind: "pan", sx: x, sy: y, lx: x, ly: y, moved: false };
    this.camera.stop();
    this.updateCursor();
  }

  private onPointerMove = (e: PointerEvent) => {
    const g = this.gesture;
    if (!g || !this.camera) return;
    const dx = e.clientX - g.sx;
    const dy = e.clientY - g.sy;
    if (!g.moved && Math.hypot(dx, dy) > DRAG_THRESHOLD) {
      g.moved = true;
      this.updateCursor();
    }
    if (g.kind === "drag") {
      if (!g.moved) return;
      const s = this.camera.scale;
      this.views.get(g.id)?.container.position.set(g.ox + dx / s, g.oy + dy / s);
    } else {
      this.camera.panBy(e.clientX - g.lx, e.clientY - g.ly);
      g.lx = e.clientX;
      g.ly = e.clientY;
    }
  };

  private onPointerUp = () => {
    const g = this.gesture;
    if (!g) return;
    this.gesture = null;
    this.updateCursor();
    if (g.kind === "pan") {
      const hit = this.isoHit;
      this.isoHit = null;
      if (g.moved) return;
      if (!this.iso) this.handlers.background();
      else if (hit !== null && this.isDouble(hit)) this.handlers.openChild(hit);
      return;
    }
    if (!g.moved) {
      if (this.isDouble(g.id)) this.handlers.open(g.side ?? g.id);
      else this.handlers.click(g.id);
      return;
    }
    const p = this.views.get(g.id)?.container.position;
    if (p) this.handlers.move(g.id, p.x, p.y);
  };

  private onWheel = (e: WheelEvent) => {
    if (!this.camera || !this.app) return;
    e.preventDefault();
    const rect = this.app.canvas.getBoundingClientRect();
    const delta = e.deltaMode === 1 ? e.deltaY * 16 : e.deltaY;
    this.camera.zoomAt(e.clientX - rect.left, e.clientY - rect.top, Math.exp(-delta * 0.002));
  };

  private onKey = (e: KeyboardEvent) => {
    this.alt = e.altKey;
    if (e.code === "Space" && !isTyping(e.target)) {
      e.preventDefault();
      this.space = e.type === "keydown";
    }
    this.updateCursor();
  };

  private onBlur = () => {
    this.space = false;
    this.alt = false;
    this.updateCursor();
  };

  private updateCursor() {
    if (!this.app) return;
    let cursor = "default";
    if (this.gesture?.moved || this.gesture?.kind === "pan") cursor = "grabbing";
    else if (this.space) cursor = "grab";
    else if (this.tool === "zoom") cursor = this.alt ? "zoom-out" : "zoom-in";
    this.app.stage.cursor = cursor;
    for (const v of this.views.values()) v.container.cursor = cursor === "default" ? "pointer" : cursor;
  }
}

/** Onde a célula resto surge na reexecução: à direita do resultado compacto. */
function restTarget(script: Script): RestTarget | null {
  if (!find(script, "spawn")) return null;
  const count = find(script, "setAside")?.globs.length ?? 0;
  const result = find(script, "collapse")?.result.length ?? 0;
  // Divisão com resto: só pontos.
  const x = cellLayout(dots(result)).width / 2 + SPAWN_MARGIN + cellLayout(dots(count)).width / 2;
  return { x, y: 0 };
}
