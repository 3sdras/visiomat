import { Container, Graphics, Sprite, Text, type Renderer, type Texture } from "pixi.js";
import type { CellDto, Sign } from "../types";
import { dashedRoundRect } from "./dash";
import { GLOB_R, cellLayout, motherLayout, type Slot } from "./layout";
import { theme } from "./theme";

export type GlobTextures = Record<Sign, Texture>;
export type Highlight = "none" | "picked" | "candidate";
export type Lookup = (id: number) => CellDto | undefined;

export interface ChildSnapshot {
  id: number;
  x: number;
  y: number;
  width: number;
  height: number;
  label: string;
}

/** Geometria atual de uma mãe montada, para a reação começar exatamente onde a cena está. */
export interface MotherSnapshot {
  width: number;
  height: number;
  label: string;
  opSymbol: string;
  op: Slot;
  children: ChildSnapshot[];
  /** Posição de cada glóbulo visível, relativa ao centro da mãe. */
  globs: Map<number, Slot>;
}

export function makeGlobTextures(renderer: Renderer): GlobTextures {
  const make = (color: number) => {
    const g = new Graphics()
      .circle(0, 0, GLOB_R)
      .fill(color)
      .circle(-GLOB_R * 0.3, -GLOB_R * 0.3, GLOB_R * 0.35)
      .fill({ color: 0xffffff, alpha: 0.3 });
    const texture = renderer.generateTexture({ target: g, resolution: 8, antialias: true });
    g.destroy();
    return texture;
  };
  return { pos: make(theme.pos), neg: make(theme.neg) };
}

const textStyle = (size: number) => ({ fontFamily: theme.font, fontSize: size, fill: theme.text });

/**
 * Uma célula: corpo, glóbulos, rótulo em pílula, badge e pílula "resto".
 * Mãe montada: borda tracejada com os filhos dentro (vistas não interativas) e o símbolo da operação.
 */
export class CellView {
  readonly container = new Container();
  width = 0;
  height = 0;
  private body = new Graphics();
  private globLayer = new Container();
  private sprites = new Map<number, Sprite>();
  private childLayer = new Container();
  private childViews = new Map<number, CellView>();
  private opText = new Text({ text: "", style: { ...textStyle(30), fontWeight: "bold" } });
  private pill = new Graphics();
  private label = new Text({ text: "", style: textStyle(16) });
  private badge = new Text({ text: "", style: { ...textStyle(30), fontWeight: "bold" } });
  private tagPill = new Graphics();
  private tagText = new Text({ text: "", style: textStyle(12) });
  private highlight: Highlight = "none";
  private dashed = false;
  private resolution = 1;

  constructor(
    private textures: GlobTextures,
    interactive = true,
  ) {
    this.container.eventMode = interactive ? "static" : "none";
    this.container.cursor = "pointer";
    for (const t of [this.globLayer, this.childLayer, this.opText, this.label, this.badge, this.tagText]) {
      t.eventMode = "none";
    }
    for (const t of [this.opText, this.label, this.badge, this.tagText]) t.anchor.set(0.5, 0.5);
    this.container.addChild(
      this.body,
      this.globLayer,
      this.childLayer,
      this.opText,
      this.badge,
      this.pill,
      this.label,
      this.tagPill,
      this.tagText,
    );
  }

  /** Largura ocupada, incluindo a pílula do rótulo. */
  get footprint() {
    return Math.max(this.width, this.label.width + 20);
  }

  update(cell: CellDto, keepPosition: boolean, lookup: Lookup) {
    if (!keepPosition) this.container.position.set(cell.x, cell.y);
    this.label.text = cell.label;
    this.tagText.text = cell.tag ?? "";
    this.tagText.visible = this.tagPill.visible = cell.tag !== null;
    if (cell.kind === "assembled") this.updateMother(cell, lookup);
    else this.updateGlobs(cell);
    this.draw();
  }

  snapshot(): MotherSnapshot {
    const globs = new Map<number, Slot>();
    const children: ChildSnapshot[] = [];
    for (const [id, v] of this.childViews) {
      const { x, y } = v.container.position;
      children.push({ id, x, y, width: v.width, height: v.height, label: v.label.text });
      for (const [gid, sprite] of v.sprites) globs.set(gid, { x: x + sprite.x, y: y + sprite.y });
    }
    return {
      width: this.width,
      height: this.height,
      label: this.label.text,
      opSymbol: this.opText.text,
      op: { x: this.opText.x, y: this.opText.y },
      children,
      globs,
    };
  }

  setHighlight(highlight: Highlight) {
    if (highlight === this.highlight) return;
    this.highlight = highlight;
    this.draw();
  }

  setResolution(resolution: number) {
    this.resolution = resolution;
    for (const t of [this.label, this.badge, this.tagText, this.opText]) t.resolution = resolution;
    for (const v of this.childViews.values()) v.setResolution(resolution);
  }

  destroy() {
    this.container.destroy({ children: true });
  }

  private updateGlobs(cell: CellDto) {
    this.clearChildren();
    this.dashed = false;
    this.opText.visible = false;
    const layout = cellLayout(cell.globs.length);
    this.width = layout.width;
    this.height = layout.height;

    const shown = cell.globs.slice(0, layout.slots.length);
    const keep = new Set(shown.map((g) => g.id));
    for (const [id, sprite] of this.sprites) {
      if (!keep.has(id)) {
        sprite.destroy();
        this.sprites.delete(id);
      }
    }
    shown.forEach((g, i) => {
      let sprite = this.sprites.get(g.id);
      if (!sprite) {
        sprite = new Sprite();
        sprite.anchor.set(0.5);
        this.sprites.set(g.id, sprite);
        this.globLayer.addChild(sprite);
      }
      sprite.texture = this.textures[g.sign];
      sprite.position.set(layout.slots[i].x, layout.slots[i].y);
    });
    this.globLayer.alpha = layout.faded ? 0.3 : 1;
    this.badge.visible = layout.faded;
    this.badge.text = cell.value;
  }

  private updateMother(cell: CellDto, lookup: Lookup) {
    for (const sprite of this.sprites.values()) sprite.destroy();
    this.sprites.clear();
    this.badge.visible = false;
    this.dashed = true;

    const kids = cell.children.map(lookup).filter((c): c is CellDto => c !== undefined);
    const ids = new Set(kids.map((k) => k.id));
    for (const [id, v] of this.childViews) {
      if (!ids.has(id)) {
        v.destroy();
        this.childViews.delete(id);
      }
    }
    const views = kids.map((kid) => {
      let v = this.childViews.get(kid.id);
      if (!v) {
        v = new CellView(this.textures, false);
        v.setResolution(this.resolution);
        this.childViews.set(kid.id, v);
        this.childLayer.addChild(v.container);
      }
      v.update(kid, true, lookup);
      return v;
    });
    const layout = motherLayout(
      views.map((v) => ({ width: v.footprint, height: v.height })),
      views.length === 1,
    );
    views.forEach((v, i) => v.container.position.set(layout.children[i].x, layout.children[i].y));
    this.opText.text = cell.opSymbol ?? "";
    this.opText.visible = true;
    this.opText.position.set(layout.op.x, layout.op.y);
    this.width = layout.width;
    this.height = layout.height;
  }

  private clearChildren() {
    for (const v of this.childViews.values()) v.destroy();
    this.childViews.clear();
  }

  private draw() {
    const { width: w, height: h } = this;
    const stroke = {
      none: { width: 2, color: theme.cellStroke },
      picked: { width: 3, color: theme.selected },
      candidate: { width: 3, color: theme.candidate },
    }[this.highlight];
    this.body.clear().roundRect(-w / 2, -h / 2, w, h, 16).fill(theme.cellFill);
    if (this.dashed) {
      this.body.beginPath();
      dashedRoundRect(this.body, -w / 2, -h / 2, w, h, 16);
    }
    this.body.stroke(stroke);

    const lw = this.label.width + 20;
    const lh = this.label.height + 8;
    const ly = h / 2 + 8 + lh / 2;
    this.label.position.set(0, ly);
    this.pill
      .clear()
      .roundRect(-lw / 2, ly - lh / 2, lw, lh, lh / 2)
      .fill(theme.pill);

    const tw = this.tagText.width + 14;
    const th = this.tagText.height + 4;
    const tx = -w / 2 + tw / 2 + 6;
    const ty = -h / 2;
    this.tagText.position.set(tx, ty);
    this.tagPill
      .clear()
      .roundRect(tx - tw / 2, ty - th / 2, tw, th, th / 2)
      .fill(theme.tag);
  }
}
