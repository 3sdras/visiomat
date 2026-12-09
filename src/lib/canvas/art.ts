// Texturas dos itens (ESPEC §7, ESPEC-v2 §7): ponto (grau 0) e caixa x^grau, por sinal, em três
// níveis de detalhe (zoom semântico): bloco, caixa fechada e caixa aberta.

import { Container, Graphics, Rectangle, Sprite, Text, type Renderer, type Texture } from "pixi.js";
import type { Sign } from "../types";
import { BOX, GLOB_R } from "./layout";
import { theme } from "./theme";

export type Detail = "block" | "closed" | "open";

const SUPERSCRIPT = "⁰¹²³⁴⁵⁶⁷⁸⁹";
/** Faixas de esmaecimento, em px na tela do lado da caixa (ESPEC-v2 §7: ~24 e ~96). */
const BLOCK_TO_CLOSED = [20, 28] as const;
const CLOSED_TO_OPEN = [88, 104] as const;

/** Nível de detalhe de uma caixa com `px` de lado na tela (sem esmaecimento). */
export function detailAt(px: number): Detail {
  return px < 24 ? "block" : px > 96 ? "open" : "closed";
}

const ramp = ([a, b]: readonly [number, number], px: number) => Math.min(1, Math.max(0, (px - a) / (b - a)));

/** Gera sob demanda e guarda uma textura por (sinal, grau, nível). */
export class GlobArt {
  private cache = new Map<string, Texture>();

  constructor(private renderer: Renderer) {}

  get(sign: Sign, degree: number, detail: Detail = "closed"): Texture {
    const key = degree === 0 ? `${sign}0` : `${sign}${degree}${detail}`;
    let t = this.cache.get(key);
    if (t) return t;
    if (degree === 0) {
      const target = dot(sign);
      t = this.renderer.generateTexture({ target, resolution: 6, antialias: true });
      target.destroy();
    } else {
      const target =
        detail === "block" ? block(sign, degree) : detail === "open" ? this.open(sign, degree) : closed(sign, degree);
      // Mesmo quadro nos três níveis: as camadas de um item ficam alinhadas.
      const h = BOX / 2 + 1;
      t = this.renderer.generateTexture({
        target,
        frame: new Rectangle(-h, -h, 2 * h, 2 * h),
        // A aberta só aparece de perto (até 4×): precisa de mais pixels.
        resolution: detail === "open" ? 10 : 6,
        antialias: true,
      });
      target.destroy({ children: true });
    }
    this.cache.set(key, t);
    return t;
  }

  destroy() {
    for (const t of this.cache.values()) t.destroy(true);
    this.cache.clear();
  }

  /**
   * Caixa aberta: translúcida, com a estrutura de dentro. Como a quantidade é desconhecida, mostra
   * dois itens de um grau abaixo seguidos de reticências.
   */
  private open(sign: Sign, degree: number) {
    const c = new Container();
    c.addChild(wrapping(sign, degree, true));
    const y = LID / 2 + 4;
    for (const x of [-7, 6]) {
      if (degree === 1) {
        c.addChild(new Graphics().circle(x, y, 3.6).fill(color(sign)));
      } else {
        const s = new Sprite(this.get(sign, degree - 1, "closed"));
        s.anchor.set(0.5);
        s.scale.set(0.3);
        s.position.set(x, y);
        c.addChild(s);
      }
    }
    const dots = label("…", 16, color(sign));
    dots.position.set(15, y + 2);
    c.addChild(dots);
    return c;
  }
}

/** Um item na cena: ponto, ou caixa com os três níveis empilhados e esmaecidos conforme o zoom. */
export class Item extends Container {
  private sign: Sign | null = null;
  private degree = -1;
  private px = BOX;
  private layers = new Map<Detail, Sprite>();

  constructor(private art: GlobArt) {
    super();
  }

  set(sign: Sign, degree: number) {
    if (sign === this.sign && degree === this.degree) return;
    this.sign = sign;
    this.degree = degree;
    for (const s of this.layers.values()) s.destroy();
    this.layers.clear();
    this.refresh();
  }

  /** Lado da caixa na tela, em px. */
  setSize(px: number) {
    this.px = px;
    this.refresh();
  }

  private refresh() {
    if (!this.sign) return;
    if (this.degree === 0) {
      this.layer("closed").alpha = 1;
      return;
    }
    const toClosed = ramp(BLOCK_TO_CLOSED, this.px);
    const toOpen = ramp(CLOSED_TO_OPEN, this.px);
    // Empilhadas de baixo para cima: aberta, fechada, bloco. A de cima esmaece sobre a de baixo.
    this.show("open", toOpen > 0 ? 1 : 0);
    this.show("closed", toClosed > 0 ? 1 - toOpen : 0);
    this.show("block", 1 - toClosed);
  }

  private show(detail: Detail, alpha: number) {
    const existing = this.layers.get(detail);
    if (alpha === 0 && !existing) return;
    const s = existing ?? this.layer(detail);
    s.alpha = alpha;
    s.visible = alpha > 0;
  }

  private layer(detail: Detail) {
    let s = this.layers.get(detail);
    if (s) return s;
    s = new Sprite(this.art.get(this.sign!, this.degree, detail));
    s.anchor.set(0.5);
    this.layers.set(detail, s);
    const order: Detail[] = ["open", "closed", "block"];
    const above = order.slice(order.indexOf(detail) + 1).map((d) => this.layers.get(d)).find((l) => l);
    if (above) this.addChildAt(s, this.getChildIndex(above));
    else this.addChild(s);
    return s;
  }
}

const LID = 11;

const color = (sign: Sign) => (sign === "pos" ? theme.pos : theme.neg);

function label(text: string, size: number, fill: number, italic = false) {
  const t = new Text({
    text,
    style: { fontFamily: theme.font, fontSize: size, fontWeight: "bold", fontStyle: italic ? "italic" : "normal", fill },
  });
  t.anchor.set(0.5);
  return t;
}

function dot(sign: Sign) {
  return new Graphics()
    .circle(0, 0, GLOB_R)
    .fill(color(sign))
    .circle(-GLOB_R * 0.3, -GLOB_R * 0.3, GLOB_R * 0.35)
    .fill({ color: 0xffffff, alpha: 0.3 });
}

/**
 * Embalagem: corpo, tampa, laço e faixas na lateral (uma por grau acima de 1, até 3). Tudo cabe
 * no quadrado BOX × BOX. `ghost`: translúcida, para mostrar o que tem dentro.
 */
function wrapping(sign: Sign, degree: number, ghost: boolean) {
  const h = BOX / 2;
  const k = color(sign);
  const fill = ghost ? { color: k, alpha: 0.16 } : { color: k };
  const line = ghost ? { width: 1.5, color: k, alpha: 0.95 } : { width: 1.5, color: 0x000000, alpha: 0.35 };
  const white = (a: number) => ({ color: 0xffffff, alpha: ghost ? a * 0.55 : a });
  const g = new Graphics()
    .roundRect(-h + 1, -h + 3, BOX - 2, BOX - 4, 6)
    .fill(fill)
    .stroke(line)
    // tampa, um pouco mais larga que o corpo
    .roundRect(-h, -h + 2, BOX, LID, 4)
    .fill(ghost ? { color: k, alpha: 0.3 } : { color: k })
    .roundRect(-h, -h + 2, BOX, LID, 4)
    .fill({ color: 0x000000, alpha: ghost ? 0 : 0.22 })
    .stroke(line)
    // laço: duas alças sobre a tampa
    .ellipse(-4.5, -h + 3.5, 4.5, 3)
    .fill(white(0.85))
    .ellipse(4.5, -h + 3.5, 4.5, 3)
    .fill(white(0.85))
    .circle(0, -h + 4, 2)
    .fill(white(1));
  for (let i = 0; i < Math.min(degree - 1, 3); i++) {
    g.rect(-h + 4 + i * 5, -h + 2 + LID + 2, 3, BOX - LID - 7).fill(white(0.55));
  }
  const c = new Container();
  c.addChild(g);
  if (degree >= 2) {
    const e = new Text({
      text: String(degree),
      style: { fontFamily: theme.font, fontSize: 12, fontWeight: "bold", fill: ghost ? k : 0xffffff },
    });
    e.anchor.set(1, 0);
    e.position.set(h - 3, -h + 2 + LID);
    c.addChild(e);
  }
  return c;
}

/** Caixa fechada: a embalagem com a letra `x`. */
function closed(sign: Sign, degree: number) {
  const c = wrapping(sign, degree, false);
  const x = label("x", 21, 0xffffff, true);
  x.position.set(degree >= 2 ? 3 : 0, LID / 2 + 1);
  c.addChild(x);
  return c;
}

/** Bloco (caixa pequena na tela): quadrado liso com `x`, `x²`… grande. */
function block(sign: Sign, degree: number) {
  const h = BOX / 2;
  const c = new Container();
  c.addChild(new Graphics().roundRect(-h + 1, -h + 1, BOX - 2, BOX - 2, 7).fill(color(sign)));
  const text = degree >= 2 ? `x${SUPERSCRIPT[degree]}` : "x";
  c.addChild(label(text, degree >= 2 ? 24 : 28, 0xffffff, true));
  return c;
}
