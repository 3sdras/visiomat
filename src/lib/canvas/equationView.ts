import { Container, Graphics, Text, type Point } from "pixi.js";
import type { EquationDto, Known } from "../types";
import type { GlobArt } from "./art";
import { CellView, type Highlight, type Lookup } from "./cellView";
import { theme } from "./theme";

/** Espaço entre os lados, onde fica o `=`. */
const GAP = 64;
const PAD = 16;
/** Triângulo de apoio embaixo do `=`. */
const FULCRUM_W = 18;
const FULCRUM_H = 20;

/**
 * Balança (ESPEC-v2 §8): os dois lados como células sem pílula própria, `=` no meio, moldura em
 * volta, triângulo de apoio embaixo e a pílula da balança.
 */
export class EquationView {
  readonly container = new Container();
  width = 0;
  height = 0;
  readonly left: CellView;
  readonly right: CellView;
  private ids: [number, number] = [-1, -1];
  private frame = new Graphics();
  private fulcrum = new Graphics();
  private equals = new Text({
    text: "=",
    style: { fontFamily: theme.font, fontSize: 40, fontWeight: "bold", fill: theme.text },
  });
  private pill = new Graphics();
  private label = new Text({ text: "", style: { fontFamily: theme.font, fontSize: 16, fill: theme.text } });
  private highlight: Highlight = "none";

  constructor(art: GlobArt) {
    this.left = new CellView(art, false, false);
    this.right = new CellView(art, false, false);
    this.container.eventMode = "static";
    this.container.cursor = "pointer";
    for (const t of [this.equals, this.label]) {
      t.eventMode = "none";
      t.anchor.set(0.5);
    }
    this.container.addChild(
      this.frame,
      this.fulcrum,
      this.left.container,
      this.right.container,
      this.equals,
      this.pill,
      this.label,
    );
  }

  /** Largura ocupada, incluindo a pílula. */
  get footprint() {
    return Math.max(this.width, this.label.width + 20);
  }

  update(eq: EquationDto, keepPosition: boolean, lookup: Lookup) {
    if (!keepPosition) this.container.position.set(eq.x, eq.y);
    this.ids = [eq.left, eq.right];
    this.label.text = eq.label;
    const l = lookup(eq.left);
    const r = lookup(eq.right);
    if (l) this.left.update(l, true, lookup);
    if (r) this.right.update(r, true, lookup);
    const lw = this.left.width;
    const rw = this.right.width;
    this.left.container.position.set(-(GAP / 2 + lw / 2), 0);
    this.right.container.position.set(GAP / 2 + rw / 2, 0);
    this.width = lw + rw + GAP + 2 * PAD;
    this.height = Math.max(this.left.height, this.right.height) + 2 * PAD;
    this.draw();
  }

  /** O lado sob o ponto (coordenadas globais): para abrir a história daquele lado. */
  sideAt(global: Point) {
    const p = this.container.toLocal(global);
    return p.x < 0 ? this.ids[0] : this.ids[1];
  }

  /** Vista do lado `id`, se for um dos dois. */
  /** Membrana viva (Microscópio): os dois lados respiram com fases próprias. */
  breathe(t: number, phase: number) {
    this.left.breathe(t, phase);
    this.right.breathe(t, phase + 2.3);
  }

  side(id: number) {
    if (id === this.ids[0]) return this.left;
    if (id === this.ids[1]) return this.right;
    return undefined;
  }

  setHighlight(highlight: Highlight) {
    if (highlight === this.highlight) return;
    this.highlight = highlight;
    this.draw();
  }

  setResolution(resolution: number) {
    this.equals.resolution = this.label.resolution = resolution;
    this.left.setResolution(resolution);
    this.right.setResolution(resolution);
  }

  setKnown(known: Known | null) {
    this.left.setKnown(known);
    this.right.setKnown(known);
  }

  setBoxSize(px: number) {
    this.left.setBoxSize(px);
    this.right.setBoxSize(px);
  }

  destroy() {
    this.container.destroy({ children: true });
  }

  private draw() {
    const { width: w, height: h } = this;
    const stroke = {
      none: { width: 2, color: theme.cellStroke },
      picked: { width: 3, color: theme.selected },
      candidate: { width: 3, color: theme.candidate },
    }[this.highlight];
    this.frame.clear().roundRect(-w / 2, -h / 2, w, h, 20).fill(theme.balanceFill).stroke(stroke);
    this.fulcrum
      .clear()
      .poly([0, h / 2, -FULCRUM_W, h / 2 + FULCRUM_H, FULCRUM_W, h / 2 + FULCRUM_H])
      .fill(theme.cellStroke);

    const lw = this.label.width + 20;
    const lh = this.label.height + 8;
    const ly = h / 2 + FULCRUM_H + 8 + lh / 2;
    this.label.position.set(0, ly);
    this.pill
      .clear()
      .roundRect(-lw / 2, ly - lh / 2, lw, lh, lh / 2)
      .fill(theme.pill);
  }
}
