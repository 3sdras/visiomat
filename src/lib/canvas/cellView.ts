import { Container, Graphics, Text } from "pixi.js";
import type { CellDto, Known } from "../types";
import { Item, type GlobArt } from "./art";
import { BOX, cellLayout, kindOf, motherLayout, type Slot } from "./layout";
import { breath, cellBody } from "./style";
import { theme } from "./theme";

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
  /** Lupa ou Juntar (ESPEC-v2 §10.1): a reação é da própria célula, sem filhos emoldurados. */
  solo?: boolean;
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
  private sprites = new Map<number, Item>();
  /** Lado da caixa na tela, em px (zoom semântico). */
  private boxPx = BOX;
  /** x conhecido (célula reaberta de uma substituição). */
  private known: Known | null = null;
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
  /** Formato da membrana (Microscópio): o id da célula. */
  private seed = 1;

  constructor(
    private art: GlobArt,
    interactive = true,
    /** Lado de balança: sem pílula própria (a balança tem a sua). */
    private labeled = true,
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
    return this.labeled ? Math.max(this.width, this.label.width + 20) : this.width;
  }

  update(cell: CellDto, keepPosition: boolean, lookup: Lookup) {
    this.seed = cell.id;
    if (!keepPosition) this.container.position.set(cell.x, cell.y);
    this.label.text = this.labeled ? cell.label : "";
    this.label.visible = this.pill.visible = this.labeled;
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
      for (const [gid, sprite] of v.sprites) globs.set(gid, { x: x + sprite.x, y: y + sprite.y, r: sprite.rotation });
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

  /** Vista de `id` dentro desta mãe, em qualquer nível (grupos aninhados). */
  find(id: number): CellView | undefined {
    for (const [cid, v] of this.childViews) {
      const hit = cid === id ? v : v.find(id);
      if (hit) return hit;
    }
    return undefined;
  }

  /** Retrato de uma célula solta ou compacta como "mãe" de si mesma (lupa, Juntar). */
  soloSnapshot(id: number): MotherSnapshot {
    const globs = new Map<number, Slot>();
    for (const [gid, s] of this.sprites) globs.set(gid, { x: s.x, y: s.y, r: s.rotation });
    const { width, height } = this;
    return {
      width,
      height,
      label: this.label.text,
      opSymbol: "",
      op: { x: 0, y: 0 },
      children: [{ id, x: 0, y: 0, width, height, label: "" }],
      globs,
      solo: true,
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

  /** x conhecido: a caixa aberta (zoom) mostra o conteúdo. Vale para os filhos; chame antes de `update`. */
  setKnown(known: Known | null) {
    this.known = known;
    for (const v of this.childViews.values()) v.setKnown(known);
  }

  /** Zoom semântico: cada caixa escolhe o nível de detalhe pelo seu tamanho na tela. */
  setBoxSize(px: number) {
    this.boxPx = px;
    for (const s of this.sprites.values()) s.setSize(px);
    for (const v of this.childViews.values()) v.setBoxSize(px);
  }

  destroy() {
    this.container.destroy({ children: true });
  }

  private updateGlobs(cell: CellDto) {
    this.clearChildren();
    this.dashed = false;
    this.opText.visible = false;
    const layout = cellLayout(cell.globs.map(kindOf));
    this.width = layout.width;
    this.height = layout.height;

    const shown = cell.globs.filter((_, i) => layout.shown[i]);
    const keep = new Set(shown.map((g) => g.id));
    for (const [id, sprite] of this.sprites) {
      if (!keep.has(id)) {
        sprite.destroy();
        this.sprites.delete(id);
      }
    }
    cell.globs.forEach((g, i) => {
      if (!layout.shown[i]) return;
      let sprite = this.sprites.get(g.id);
      if (!sprite) {
        sprite = new Item(this.art);
        sprite.setSize(this.boxPx);
        this.sprites.set(g.id, sprite);
        this.globLayer.addChild(sprite);
      }
      sprite.set(g.sign, g.degree, this.known, g.parts, g.id);
      sprite.position.set(layout.slots[i].x, layout.slots[i].y);
      sprite.rotation = layout.slots[i].r ?? 0;
      // Esmaecida: só a faixa de pontos.
      sprite.alpha = layout.faded && kindOf(g) === 0 ? 0.3 : 1;
    });
    this.badge.visible = layout.faded;
    this.badge.text = cell.value;
    this.badge.position.set(layout.badge.x, layout.badge.y);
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
        v = new CellView(this.art, false);
        v.setResolution(this.resolution);
        v.setBoxSize(this.boxPx);
        v.setKnown(this.known);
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

  /** Membrana viva (Microscópio): só o corpo pulsa, os glóbulos ficam; filhos com fase própria. */
  breathe(t: number, phase: number) {
    this.body.scale.set(breath(t, phase));
    for (const [id, v] of this.childViews) v.breathe(t, phase + id * 1.7);
  }

  private draw() {
    const { width: w, height: h } = this;
    const stroke = {
      none: { width: 2, color: theme.cellStroke },
      picked: { width: 3, color: theme.selected },
      candidate: { width: 3, color: theme.candidate },
    }[this.highlight];
    cellBody(this.body.clear(), 0, 0, w, h, 16, stroke, this.dashed, this.seed);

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
