import { Container, Graphics, Sprite, Text, type Renderer, type Texture } from "pixi.js";
import type { CellDto, Sign } from "../types";
import { GLOB_R, cellLayout } from "./layout";
import { theme } from "./theme";

export type GlobTextures = Record<Sign, Texture>;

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

/** Uma célula de nível superior: corpo, glóbulos, rótulo em pílula, badge e pílula "resto". */
export class CellView {
  readonly container = new Container();
  width = 0;
  height = 0;
  private body = new Graphics();
  private globLayer = new Container();
  private sprites = new Map<number, Sprite>();
  private pill = new Graphics();
  private label = new Text({ text: "", style: textStyle(16) });
  private badge = new Text({ text: "", style: { ...textStyle(30), fontWeight: "bold" } });
  private tagPill = new Graphics();
  private tagText = new Text({ text: "", style: textStyle(12) });
  private selected = false;

  constructor(private textures: GlobTextures) {
    this.container.eventMode = "static";
    this.container.cursor = "pointer";
    for (const t of [this.globLayer, this.label, this.badge, this.tagText]) t.eventMode = "none";
    this.label.anchor.set(0.5, 0.5);
    this.badge.anchor.set(0.5, 0.5);
    this.tagText.anchor.set(0.5, 0.5);
    this.container.addChild(
      this.body,
      this.globLayer,
      this.badge,
      this.pill,
      this.label,
      this.tagPill,
      this.tagText,
    );
  }

  update(cell: CellDto, keepPosition: boolean) {
    if (!keepPosition) this.container.position.set(cell.x, cell.y);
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

    this.label.text = cell.label;
    this.tagText.text = cell.tag ?? "";
    this.tagText.visible = this.tagPill.visible = cell.tag !== null;
    this.draw();
  }

  setSelected(selected: boolean) {
    if (selected === this.selected) return;
    this.selected = selected;
    this.draw();
  }

  setResolution(resolution: number) {
    for (const t of [this.label, this.badge, this.tagText]) t.resolution = resolution;
  }

  destroy() {
    this.container.destroy({ children: true });
  }

  private draw() {
    const { width: w, height: h } = this;
    this.body
      .clear()
      .roundRect(-w / 2, -h / 2, w, h, 16)
      .fill(theme.cellFill)
      .stroke({
        width: this.selected ? 3 : 2,
        color: this.selected ? theme.selected : theme.cellStroke,
      });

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
