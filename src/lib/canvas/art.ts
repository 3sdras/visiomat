// Texturas dos itens (ESPEC §7, ESPEC-v2 §7): ponto (grau 0) e caixa x^grau, por sinal, em três
// níveis de detalhe (zoom semântico): bloco, caixa fechada e caixa aberta. A caixa também se
// desenha em duas peças (corpo e tampa) para a animação de abrir.

import { Container, Graphics, Rectangle, Sprite, Text, type Renderer, type Texture } from "pixi.js";
import type { Known, Sign } from "../types";
import { BOX, PIE_R, dotRadius } from "./layout";
import { BOX_HALF, SLICE_HALF, UNIT_HALF, UNIT_VARIANTS, skinTexture, type BoxPart, type SkinId } from "./skin";
import { skin } from "./style";
import { theme } from "./theme";

export type Detail = "block" | "closed" | "open";
/** Caixa inteira, ou só uma das peças (fechada e aberta). */
export type Part = "whole" | "body" | "lid";
/** Acima disso, o conteúdo conhecido vira uma grade 3×3 esmaecida com o número por cima. */
const MAX_INSIDE = 9;

const SUPERSCRIPT = "⁰¹²³⁴⁵⁶⁷⁸⁹";
/** Faixas de esmaecimento, em px na tela do lado da caixa (ESPEC-v2 §7: ~24 e ~96). */
const BLOCK_TO_CLOSED = [20, 28] as const;
const CLOSED_TO_OPEN = [88, 104] as const;

/** Nível de detalhe de uma caixa com `px` de lado na tela (sem esmaecimento). */
export function detailAt(px: number): Detail {
  return px < 24 ? "block" : px > 96 ? "open" : "closed";
}

const ramp = ([a, b]: readonly [number, number], px: number) => Math.min(1, Math.max(0, (px - a) / (b - a)));

/** Gera sob demanda e guarda uma textura por (sinal, grau, nível, peça, conteúdo conhecido). */
export class GlobArt {
  private cache = new Map<string, Texture>();
  /** Letra da caixa: `x`, ou `?` na Caixa-mistério (ESPEC-v2 §9). */
  letter = "x";

  constructor(private renderer: Renderer) {}

  /**
   * `parts`: ponto inteiro (1) ou fatia de 1/parts (ESPEC-v2 §10.1). `variant`: qual molde de organela
   * (Microscópio, ESPEC-v5 §5); quem chama passa o id do glóbulo.
   */
  get(
    sign: Sign,
    degree: number,
    detail: Detail = "closed",
    known: Known | null = null,
    part: Part = "whole",
    parts = 1,
    variant = 0,
  ): Texture {
    if (detail === "block") part = "whole";
    const sk = skin();
    // O conteúdo só aparece no corpo da caixa aberta.
    const inside = detail === "open" && part !== "lid" && known ? `k${known.count}${known.flip}` : "";
    const r = dotRadius();
    const v = sk === "microscope" && degree === 0 && parts === 1 ? variant % UNIT_VARIANTS : 0;
    const key =
      (sk ?? "") +
      (degree === 0 ? `${sign}0p${parts}r${r}v${v}` : `${sign}${degree}${detail}${part}${inside}${this.letter}`);
    let t = this.cache.get(key);
    if (t) return t;
    if (degree === 0) {
      // Fatia e ponto no mesmo quadro: o centro da textura é o centro da pizza.
      const art = sk ? skinDot(sk, sign, r, parts, v) : null;
      const R = art ? (parts > 1 ? SLICE_HALF : (UNIT_HALF * r) / 9) : (parts > 1 ? PIE_R : r) + 1;
      const target = art ?? (parts > 1 ? slice(sign, parts) : dot(sign, r));
      t = this.renderer.generateTexture({
        target,
        frame: new Rectangle(-R, -R, 2 * R, 2 * R),
        resolution: 6,
        antialias: true,
      });
      target.destroy();
    } else {
      const target =
        detail === "block"
          ? sk
            ? skinBox(sk, sign, degree, "whole", this.letter, true)
            : block(sign, degree, this.letter)
          : detail === "open"
            ? this.open(sign, degree, known, part, sk)
            : sk
              ? skinBox(sk, sign, degree, part, this.letter, false)
              : closed(sign, degree, part, this.letter);
      // Mesmo quadro nos três níveis: as camadas de um item ficam alinhadas.
      const h = sk ? BOX_HALF : BOX / 2 + 1;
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
   * Caixa aberta: translúcida, com o que tem dentro. Sem x conhecido, dois itens de um grau abaixo
   * e reticências; com x conhecido, os `count` itens (até 9; acima, grade 3×3 esmaecida e o número).
   */
  private open(sign: Sign, degree: number, known: Known | null, part: Part, sk: SkinId | null) {
    const c = sk ? skinBox(sk, sign, degree, part === "lid" ? "lid" : "open", this.letter, false) : wrapping(sign, degree, true, part);
    if (part === "lid") return c;
    if (!known) {
      // Na arte dos estilos a boca é redonda ou funda: o par sobe e as reticências vão embaixo.
      const y = sk ? 1 : LID / 2 + 4;
      for (const x of sk ? [-6.5, 6.5] : [-7, 6]) c.addChild(this.mini(sign, degree - 1, x, y, sk ? 12 : 13));
      const dots = label("…", 16, color(sign));
      dots.position.set(sk ? 0 : 15, sk ? y + 9 : y + 2);
      c.addChild(dots);
      return c;
    }
    const inner: Sign = known.flip ? (sign === "pos" ? "neg" : "pos") : sign;
    const many = known.count > MAX_INSIDE;
    const n = many ? MAX_INSIDE : known.count;
    if (n === 0) return c;
    const cols = Math.ceil(Math.sqrt(n));
    const rows = Math.ceil(n / cols);
    // Área livre abaixo da tampa, à direita das faixas: 32 × 22 (28 × 22 com faixas); 26 × 20 na arte dos estilos.
    const width = sk ? 26 : degree >= 2 ? 28 : 32;
    const cx = !sk && degree >= 2 ? 3 : 0;
    const step = Math.min(width / cols, (sk ? 20 : 22) / rows);
    const top = sk ? -9 : -BOX / 2 + LID + 5;
    const grid = new Container();
    for (let i = 0; i < n; i++) {
      const x = cx + ((i % cols) - (cols - 1) / 2) * step;
      const y = top + 11 + (Math.floor(i / cols) - (rows - 1) / 2) * step;
      grid.addChild(this.mini(inner, degree - 1, x, y, step * 0.85));
    }
    c.addChild(grid);
    if (many) {
      grid.alpha = 0.35;
      const t = label(String(known.count), 13, theme.text);
      // Contorno escuro: o número fica legível sobre a grade.
      t.style.stroke = { color: theme.cellFill, width: 3 };
      t.position.set(cx, top + 11);
      c.addChild(t);
    }
    return c;
  }

  /** Item pequeno de grau `degree` (ponto ou caixa fechada), com `size` px de lado, em (x, y). */
  private mini(sign: Sign, degree: number, x: number, y: number, size: number) {
    if (degree === 0) return new Graphics().circle(x, y, Math.min(3.6, size / 2)).fill(color(sign));
    const s = new Sprite(this.get(sign, degree, "closed"));
    s.anchor.set(0.5);
    s.scale.set(size / BOX);
    s.position.set(x, y);
    return s;
  }
}

/** Um item na cena: ponto, ou caixa com os três níveis empilhados e esmaecidos conforme o zoom. */
export class Item extends Container {
  private sign: Sign | null = null;
  private degree = -1;
  private parts = 1;
  private variant = 0;
  private known: Known | null = null;
  private px = BOX;
  private layers = new Map<Detail, Sprite>();

  constructor(private art: GlobArt) {
    super();
  }

  /**
   * `known`: x conhecido, para a caixa aberta mostrar o conteúdo. `parts`: tamanho da peça.
   * `variant`: molde de organela (o id do glóbulo).
   */
  set(sign: Sign, degree: number, known: Known | null = null, parts = 1, variant = 0) {
    if (
      sign === this.sign &&
      degree === this.degree &&
      known === this.known &&
      parts === this.parts &&
      variant === this.variant
    ) {
      return;
    }
    this.sign = sign;
    this.degree = degree;
    this.known = known;
    this.parts = parts;
    this.variant = variant;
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
    s = new Sprite(this.art.get(this.sign!, this.degree, detail, this.known, "whole", this.parts, this.variant));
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

function dot(sign: Sign, r: number) {
  return new Graphics()
    .circle(0, 0, r)
    .fill(color(sign))
    .circle(-r * 0.3, -r * 0.3, r * 0.35)
    .fill({ color: 0xffffff, alpha: 0.3 });
}

/** Fatia de 1/parts da pizza: começa no alto e gira no sentido horário; o giro vem do layout. */
function slice(sign: Sign, parts: number) {
  const a0 = -Math.PI / 2;
  const a1 = a0 + (2 * Math.PI) / parts;
  const g = new Graphics().moveTo(0, 0).arc(0, 0, PIE_R, a0, a1).closePath().fill(color(sign));
  return g
    // Fatias finas (até 1/24, ESPEC-v3 §6): contorno fino, senão ele come a fatia.
    .stroke({ width: parts > 12 ? 0.6 : 1.5, color: theme.cellFill, alignment: 1 });
}

/**
 * Embalagem: corpo, tampa, laço e faixas na lateral (uma por grau acima de 1, até 3). Tudo cabe
 * no quadrado BOX × BOX. `ghost`: translúcida, para mostrar o que tem dentro. `part`: só o corpo
 * (com faixas e expoente) ou só a tampa (com o laço).
 */
function wrapping(sign: Sign, degree: number, ghost: boolean, part: Part = "whole") {
  const h = BOX / 2;
  const k = color(sign);
  const fill = ghost ? { color: k, alpha: 0.16 } : { color: k };
  const line = ghost ? { width: 1.5, color: k, alpha: 0.95 } : { width: 1.5, color: 0x000000, alpha: 0.35 };
  const white = (a: number) => ({ color: 0xffffff, alpha: ghost ? a * 0.55 : a });
  const g = new Graphics();
  const body = part !== "lid";
  if (body) {
    g.roundRect(-h + 1, -h + 3, BOX - 2, BOX - 4, 6)
      .fill(fill)
      .stroke(line);
    for (let i = 0; i < Math.min(degree - 1, 3); i++) {
      g.rect(-h + 4 + i * 5, -h + 2 + LID + 2, 3, BOX - LID - 7).fill(white(0.55));
    }
  }
  if (part !== "body") {
    // tampa, um pouco mais larga que o corpo, e o laço sobre ela
    g.roundRect(-h, -h + 2, BOX, LID, 4)
      .fill(ghost ? { color: k, alpha: 0.3 } : { color: k })
      .roundRect(-h, -h + 2, BOX, LID, 4)
      .fill({ color: 0x000000, alpha: ghost ? 0 : 0.22 })
      .stroke(line)
      .ellipse(-4.5, -h + 3.5, 4.5, 3)
      .fill(white(0.85))
      .ellipse(4.5, -h + 3.5, 4.5, 3)
      .fill(white(0.85))
      .circle(0, -h + 4, 2)
      .fill(white(1));
  }
  const c = new Container();
  c.addChild(g);
  // Expoente: no canto do corpo; na aberta, na tampa, para não cobrir o que tem dentro.
  if (degree >= 2 && (ghost ? part !== "body" : body)) {
    const e = new Text({
      text: String(degree),
      style: { fontFamily: theme.font, fontSize: ghost ? 10 : 12, fontWeight: "bold", fill: ghost ? k : 0xffffff },
    });
    e.anchor.set(1, 0);
    e.position.set(h - 3, ghost ? -h + 2 : -h + 2 + LID);
    c.addChild(e);
  }
  return c;
}

/** Caixa fechada: a embalagem com a letra (`x` ou `?`). */
function closed(sign: Sign, degree: number, part: Part, letter: string) {
  const c = wrapping(sign, degree, false, part);
  if (part === "lid") return c;
  const x = label(letter, 21, 0xffffff, true);
  x.position.set(degree >= 2 ? 3 : 0, LID / 2 + 1);
  c.addChild(x);
  return c;
}

/** Bloco (caixa pequena na tela): quadrado liso com `x`, `x²`… grande. */
function block(sign: Sign, degree: number, letter: string) {
  const h = BOX / 2;
  const c = new Container();
  c.addChild(new Graphics().roundRect(-h + 1, -h + 1, BOX - 2, BOX - 2, 7).fill(color(sign)));
  const text = degree >= 2 ? `${letter}${SUPERSCRIPT[degree]}` : letter;
  c.addChild(label(text, degree >= 2 ? 24 : 28, 0xffffff, true));
  return c;
}

/** Peça pronta do estilo (organela, bolinha, gomo, peça de fração), ou null se não houver (fatia > 1/24). */
function skinDot(sk: SkinId, sign: Sign, r: number, parts: number, variant: number) {
  const t = skinTexture(sk, parts > 1 ? `slice-${sign}-${parts}` : `unit-${sign}-${variant}`);
  if (!t) return null;
  const half = parts > 1 ? SLICE_HALF : (UNIT_HALF * r) / 9;
  const s = new Sprite(t);
  s.anchor.set(0.5);
  s.width = s.height = 2 * half;
  const c = new Container();
  c.addChild(s);
  return c;
}

const INK: Record<SkinId, Record<Sign, number>> = {
  microscope: { pos: 0x1f2a6e, neg: 0x5e1426 },
  boxes: { pos: 0x1d356f, neg: 0x7a1f16 },
};

function serif(text: string, size: number, fill: number, stroke = 0, bold = true) {
  const t = new Text({
    text,
    style: {
      fontFamily: "Georgia, 'Times New Roman', serif",
      fontSize: size,
      fontStyle: "italic",
      fontWeight: bold ? "bold" : "normal",
      fill,
      ...(stroke ? { stroke: { color: stroke, width: size / 7 } } : {}),
    },
    resolution: 8,
  });
  t.anchor.set(0.5);
  return t;
}

function number(text: string, size: number, fill: number, stroke = 0) {
  const t = new Text({
    text,
    style: {
      fontFamily: theme.font,
      fontSize: size,
      fontWeight: "bold",
      fill,
      ...(stroke ? { stroke: { color: stroke, width: 2 } } : {}),
    },
    resolution: 8,
  });
  t.anchor.set(0.5);
  return t;
}

/**
 * Caixa do estilo (ESPEC-v5 §5–6): vesícula ou caixa pintada, inteira, só o corpo, só a tampa ou aberta.
 * A letra e o expoente vêm por cima: no Microscópio, brancos com contorno; nas Caixas, a tinta da etiqueta.
 * `big`: bloco de longe, só a letra grande.
 */
function skinBox(sk: SkinId, sign: Sign, degree: number, part: BoxPart, letter: string, big: boolean) {
  const c = new Container();
  const s = new Sprite(skinTexture(sk, `box-${sign}-${Math.min(degree, 3)}-${part}`) ?? undefined);
  s.anchor.set(0.5);
  s.width = s.height = 2 * BOX_HALF;
  c.addChild(s);
  const m = sk === "microscope";
  const ink = INK[sk][sign];
  if (big) {
    const text = degree >= 2 ? `${letter}${SUPERSCRIPT[degree] ?? ""}` : letter;
    c.addChild(serif(text, degree >= 2 ? 24 : 28, 0xffffff, ink));
    return c;
  }
  if (part === "lid") return c;
  if (part === "open") {
    if (degree >= 2) {
      // Nas Caixas, sobre a faixa escura do fundo da caixa; no Microscópio, ao lado da boca rasgada.
      const e = number(String(degree), 9, 0xffffff, ink);
      e.position.set(m ? 21 : 13, m ? -13 : -12);
      c.addChild(e);
    }
    return c;
  }
  const x = m ? serif(letter, 17, 0xffffff, ink) : serif(letter, 14, ink);
  x.position.set(degree >= 2 ? -2 : 0, m ? 7.5 : 4.6);
  c.addChild(x);
  if (degree >= 2) {
    const e = m ? number(String(degree), 9, 0xffffff, ink) : number(String(degree), 7.5, ink);
    e.position.set(m ? 10 : 6, 0.4);
    c.addChild(e);
  }
  return c;
}
