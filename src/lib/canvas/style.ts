// Estilo dos objetos (ESPEC-v5 §5–6): Clássico, Microscópio ou Caixas. Só muda o desenho de cada coisa;
// tamanhos, posições, áreas de clique, rótulos e animações são os mesmos nos dois.

import { Container, Sprite, Texture, TilingSprite, type Graphics, type StrokeInput } from "pixi.js";
import { dashedRoundRect } from "./dash";
import { theme } from "./theme";

export type StyleId = "classic" | "microscope" | "boxes";

/** Quem desenha lê daqui na hora de desenhar, como `theme`. */
export const style = { id: "classic" as StyleId };

export const microscope = () => style.id === "microscope";
export const boxes = () => style.id === "boxes";

/** `a` misturada com `b` na proporção `k` (0 = a, 1 = b). */
export function mix(a: number, b: number, k: number) {
  const ch = (c: number, s: number) => (c >> s) & 0xff;
  const lerp = (s: number) => Math.round(ch(a, s) + (ch(b, s) - ch(a, s)) * k) << s;
  return lerp(16) | lerp(8) | lerp(0);
}

/**
 * Corpo de uma célula com centro em (x, y). No Microscópio: cantos mais redondos e uma faixa
 * translúcida por dentro do contorno (a membrana dupla); o contorno é o de sempre (destaque incluso).
 */
export function cellBody(
  g: Graphics,
  x: number,
  y: number,
  w: number,
  h: number,
  radius: number,
  stroke: StrokeInput,
  dashed: boolean,
) {
  const m = microscope();
  const r = m ? Math.min(26, w / 2, h / 2) : boxes() ? 4 : radius;
  const [l, t] = [x - w / 2, y - h / 2];
  g.roundRect(l, t, w, h, r).fill(theme.cellFill);
  if (boxes()) openBox(g, l, t, w);
  if (m) {
    const i = 5;
    g.beginPath()
      .roundRect(l + i, t + i, w - 2 * i, h - 2 * i, Math.max(4, r - i))
      .stroke({ width: 4, color: theme.cellStroke, alpha: 0.22 });
  }
  g.beginPath();
  if (dashed) dashedRoundRect(g, l, t, w, h, r);
  else g.roundRect(l, t, w, h, r);
  g.stroke(stroke);
}

/**
 * Caixas (ESPEC-v5 §6): a célula é uma caixa aberta. Por dentro, a parede do fundo (faixa no alto);
 * por fora, as duas abas de cima abertas para os lados, baixas para não chegar nas legendas.
 */
function openBox(g: Graphics, l: number, t: number, w: number) {
  const wall = mix(theme.cellFill, theme.cellStroke, 0.3);
  const band = Math.min(10, w * 0.12);
  g.beginPath()
    .rect(l + 3, t + 3, w - 6, band)
    .fill(wall)
    .moveTo(l + 3, t + 3 + band)
    .lineTo(l + 9, t + 3)
    .moveTo(w + l - 3, t + 3 + band)
    .lineTo(w + l - 9, t + 3)
    .stroke({ width: 1, color: theme.cellStroke, alpha: 0.5 });
  const flap = Math.min(28, w * 0.3);
  g.beginPath()
    .poly([l, t, l + flap, t, l + flap - 8, t - 7, l - 6, t - 7])
    .poly([l + w, t, l + w - flap, t, l + w - flap + 8, t - 7, l + w + 6, t - 7])
    .fill(mix(theme.cellFill, theme.cellStroke, 0.18))
    .stroke({ width: 1.5, color: theme.cellStroke });
}

/** Respiração da membrana parada: escala do corpo no instante `t` (s), com a fase da célula. */
export function breath(t: number, phase: number) {
  return 1 + 0.012 * Math.sin((t / 4) * 2 * Math.PI + phase);
}

let reduce: MediaQueryList | null = null;

/** Movimento reduzido pedido no sistema: sem respiração. */
export function calm() {
  reduce ??= window.matchMedia("(prefers-reduced-motion: reduce)");
  return reduce.matches;
}

/**
 * Fundo do Microscópio, fixo na tela: textura fina parada e vinheta suave (no máximo ~25 % mais
 * escuro nos cantos). Vazio no Clássico.
 */
export class Backdrop {
  readonly container = new Container();
  private grain: TilingSprite | null = null;
  private vignette: Sprite | null = null;

  constructor() {
    this.container.eventMode = "none";
  }

  draw(width: number, height: number) {
    this.clear();
    if (!microscope()) return;
    this.grain = new TilingSprite({ texture: grainTexture(), width, height });
    this.grain.alpha = 0.5;
    this.vignette = new Sprite(vignetteTexture());
    this.vignette.width = width;
    this.vignette.height = height;
    this.container.addChild(this.grain, this.vignette);
  }

  resize(width: number, height: number) {
    if (this.grain) {
      this.grain.width = width;
      this.grain.height = height;
    }
    if (this.vignette) {
      this.vignette.width = width;
      this.vignette.height = height;
    }
  }

  private clear() {
    for (const c of this.container.removeChildren()) c.destroy({ texture: true, textureSource: true });
    this.grain = null;
    this.vignette = null;
  }
}

const hex = (c: number) => `#${c.toString(16).padStart(6, "0")}`;

/** Pontinhos de 1 px na cor do contorno, bem fracos: nada que se pareça com um glóbulo. */
function grainTexture() {
  const size = 160;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d")!;
  ctx.fillStyle = hex(theme.cellStroke);
  // Pseudoaleatório fixo: o fundo é o mesmo a cada desenho.
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
  for (let i = 0; i < 260; i++) {
    ctx.globalAlpha = 0.04 + rand() * 0.06;
    ctx.fillRect(Math.floor(rand() * size), Math.floor(rand() * size), 1, 1);
  }
  return Texture.from(canvas);
}

function vignetteTexture() {
  const size = 512;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d")!;
  const c = size / 2;
  const g = ctx.createRadialGradient(c, c, size * 0.3, c, c, size * 0.72);
  g.addColorStop(0, "rgba(0,0,0,0)");
  g.addColorStop(1, "rgba(0,0,0,0.25)");
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, size, size);
  return Texture.from(canvas);
}
