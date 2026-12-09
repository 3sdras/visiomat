import { Application, Container, type FederatedPointerEvent } from "pixi.js";
import type { Tool } from "../state.svelte";
import type { CellDto } from "../types";
import { Camera } from "./camera";
import { CellView, makeGlobTextures, type GlobTextures } from "./cellView";
import { theme } from "./theme";

const DRAG_THRESHOLD = 4;
const ZOOM_CLICK = 1.5;
const SPAWN_STEP = 110;
const SPAWN_MARGIN = 50;

export interface ViewHandlers {
  select(id: number | null): void;
  move(id: number, x: number, y: number): void;
}

type Gesture =
  | { kind: "drag"; id: number; sx: number; sy: number; ox: number; oy: number; moved: boolean }
  | { kind: "pan"; sx: number; sy: number; lx: number; ly: number; moved: boolean };

const isTyping = (t: EventTarget | null) =>
  t instanceof HTMLInputElement || t instanceof HTMLSelectElement || t instanceof HTMLTextAreaElement;

/** Cena PixiJS: desenha as células que o Rust mandou e traduz gestos em pedidos. */
export class SceneView {
  private app: Application | null = null;
  private world = new Container();
  private camera: Camera | null = null;
  private textures: GlobTextures | null = null;
  private views = new Map<number, CellView>();
  private cells: CellDto[] = [];
  private selected: number | null = null;
  private tool: Tool = "select";
  private gesture: Gesture | null = null;
  private space = false;
  private alt = false;
  private destroyed = false;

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
    this.textures = makeGlobTextures(app.renderer);
    app.stage.addChild(this.world);
    app.stage.eventMode = "static";
    app.stage.hitArea = app.screen;
    app.stage.on("pointerdown", (e) => this.onBackgroundDown(e));
    this.camera = new Camera(this.world, () => app.screen, () => this.onScale());
    this.camera.reset(false);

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
    window.removeEventListener("pointermove", this.onPointerMove);
    window.removeEventListener("pointerup", this.onPointerUp);
    window.removeEventListener("keydown", this.onKey);
    window.removeEventListener("keyup", this.onKey);
    window.removeEventListener("blur", this.onBlur);
    this.camera?.stop();
    if (this.app) {
      this.app.canvas.removeEventListener("wheel", this.onWheel);
      this.app.destroy(true, { children: true });
      this.textures?.pos.destroy(true);
      this.textures?.neg.destroy(true);
    }
    this.app = null;
    this.views.clear();
  }

  render(cells: CellDto[], selected: number | null) {
    this.cells = cells;
    this.selected = selected;
    this.sync();
  }

  setTool(tool: Tool) {
    this.tool = tool;
    this.updateCursor();
  }

  centerOn(x: number, y: number) {
    this.camera?.centerOn(x, y);
  }

  resetCamera() {
    this.camera?.reset();
  }

  /** Lugar livre perto do centro da vista para uma célula nova. */
  spawnPoint() {
    const c = this.camera?.center() ?? { x: 0, y: 0 };
    const free = (x: number, y: number) =>
      [...this.views.values()].every((v) => {
        const p = v.container.position;
        return (
          Math.abs(p.x - x) > v.width / 2 + SPAWN_MARGIN ||
          Math.abs(p.y - y) > v.height / 2 + SPAWN_MARGIN
        );
      });
    for (let r = 0; r < 20; r++) {
      for (let i = -r; i <= r; i++) {
        for (let j = -r; j <= r; j++) {
          if (Math.max(Math.abs(i), Math.abs(j)) !== r) continue;
          const p = { x: c.x + i * SPAWN_STEP, y: c.y + j * SPAWN_STEP };
          if (free(p.x, p.y)) return p;
        }
      }
    }
    return c;
  }

  private sync() {
    if (!this.app || !this.textures) return;
    const seen = new Set<number>();
    const dragging = this.gesture?.kind === "drag" ? this.gesture.id : null;
    for (const cell of this.cells) {
      if (!cell.topLevel) continue;
      seen.add(cell.id);
      let view = this.views.get(cell.id);
      if (!view) {
        view = new CellView(this.textures);
        view.setResolution(this.textResolution());
        const id = cell.id;
        view.container.on("pointerdown", (e) => this.onCellDown(id, e));
        this.views.set(id, view);
        this.world.addChild(view.container);
      }
      view.update(cell, cell.id === dragging);
      view.setSelected(cell.id === this.selected);
    }
    for (const [id, view] of this.views) {
      if (!seen.has(id)) {
        view.destroy();
        this.views.delete(id);
      }
    }
  }

  private textResolution() {
    const s = this.camera?.scale ?? 1;
    return Math.min(8, Math.max(1, window.devicePixelRatio * s));
  }

  private onScale() {
    const r = this.textResolution();
    for (const v of this.views.values()) v.setResolution(r);
  }

  private onCellDown(id: number, e: FederatedPointerEvent) {
    if (this.space || this.tool !== "select" || e.button !== 0) return;
    const view = this.views.get(id);
    if (!view) return;
    e.stopPropagation();
    this.world.addChild(view.container);
    const { x: ox, y: oy } = view.container.position;
    this.gesture = { kind: "drag", id, sx: e.clientX, sy: e.clientY, ox, oy, moved: false };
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
      if (!g.moved) this.handlers.select(null);
      return;
    }
    if (!g.moved) {
      this.handlers.select(g.id);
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
