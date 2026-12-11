// Estilo dos objetos (ESPEC-v5 §5–7): Clássico, Microscópio ou Caixas. Só muda o desenho de cada coisa;
// tamanhos, posições, áreas de clique, rótulos e animações são os mesmos nos três.

import { Container, FillGradient, FillPattern, Sprite, type Graphics, type StrokeInput, type Texture } from "pixi.js";
import { dashedLine, dashedRoundRect } from "./dash";
import { backdropTexture, contour, curve, rng, skinReady, skinTexture, stretch, type Pt, type SkinId } from "./skin";
import { theme } from "./theme";

export type StyleId = "classic" | SkinId;

/** Quem desenha lê daqui na hora de desenhar, como `theme`. */
export const style = { id: "classic" as StyleId };

export const microscope = () => style.id === "microscope";

/** O estilo de arte sob medida em uso, se as peças dele já estão prontas. */
export function skin(): SkinId | null {
  return style.id !== "classic" && skinReady(style.id) ? style.id : null;
}

/**
 * Corpo de uma célula com centro em (x, y). `stroke`: o contorno (o de sempre, ou o destaque de
 * escolhida ou candidata). `seed`: o formato da membrana (Microscópio), o mesmo enquanto a célula existir.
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
  seed = 1,
) {
  const s = skin();
  if (s === "microscope") return microCell(g, x - w / 2, y - h / 2, w, h, stroke, dashed, seed);
  if (s === "boxes") return crateCell(g, x - w / 2, y - h / 2, w, h, stroke, dashed);
  const [l, t] = [x - w / 2, y - h / 2];
  g.roundRect(l, t, w, h, radius).fill(theme.cellFill);
  g.beginPath();
  if (dashed) dashedRoundRect(g, l, t, w, h, radius);
  else g.roundRect(l, t, w, h, radius);
  g.stroke(stroke);
}

function trace(g: Graphics, P: Pt[], closed = true) {
  g.beginPath().moveTo(P[0][0], P[0][1]);
  for (const c of curve(P, closed)) g.bezierCurveTo(...c);
  if (closed) g.closePath();
  return g;
}

function inside(P: Pt[], x: number, y: number) {
  let hit = false;
  for (let i = 0, j = P.length - 1; i < P.length; j = i++) {
    const [[xi, yi], [xj, yj]] = [P[i], P[j]];
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
  }
  return hit;
}

let filled: { texture: Texture; pattern: FillPattern } | null = null;

/** Textura de preenchimento do estilo, repetida sem emenda. */
function pattern(id: SkinId) {
  const texture = skinTexture(id, "fill");
  if (!texture) return null;
  if (filled?.texture !== texture) filled = { texture, pattern: new FillPattern(texture, "repeat") };
  return filled.pattern;
}

/**
 * Microscópio (ESPEC-v5 §5): membrana dupla de contorno irregular, halo claro da luz, citoplasma manchado,
 * retículo apagado e grânulos bem menores que uma organela. A onda não passa do espaço livre da célula.
 */
function microCell(
  g: Graphics,
  l: number,
  t: number,
  w: number,
  h: number,
  stroke: StrokeInput,
  dashed: boolean,
  seed: number,
) {
  const r = Math.min(26, w / 2, h / 2);
  const o = { amp: Math.min(4.6, 2.4 + (w + h) / 140), seed, live: true };
  const ring = (inset: number) => contour(l, t, w, h, r, { ...o, inset });
  const P = ring(0);
  trace(g, ring(-1.8)).stroke({ width: 2.2, color: 0xffffff, alpha: 0.75 });
  trace(g, P).fill({ color: theme.cellFill, alpha: dashed ? 0.5 : 0.9 });
  const fill = pattern("microscope");
  if (fill) trace(g, P).fill({ fill, alpha: dashed ? 0.3 : 0.55 });
  const rnd = rng(seed);
  for (let i = 0; i < 3; i++) {
    const a = rnd();
    trace(g, stretch(ring(7 + i * 2.6), a, a + 0.12 + rnd() * 0.1), false).stroke({
      width: 0.8,
      color: 0xa8608f,
      alpha: 0.22,
    });
  }
  const room = ring(5);
  g.beginPath();
  for (let i = 0; i < (w * h) / 240; i++) {
    const [gx, gy, gr] = [l + 6 + rnd() * (w - 12), t + 6 + rnd() * (h - 12), 0.45 + rnd() * 0.5];
    if (inside(room, gx, gy)) g.circle(gx, gy, gr);
  }
  g.fill({ color: 0x8d4d7c, alpha: 0.28 });
  trace(g, ring(1.8)).stroke({ width: 3.2, color: 0xc58fb2, alpha: 0.35 });
  const line = (pts: Pt[], s: StrokeInput) => {
    if (dashed) dashedLine(g.beginPath(), [...pts, pts[0]], 6, 4.5);
    else trace(g, pts);
    g.stroke(s);
  };
  line(ring(3.6), { width: 0.9, color: 0x8e4d7e, alpha: 0.5 });
  line(P, stroke);
}

let shade: FillGradient | null = null;

/**
 * Caixas (ESPEC-v5 §6): caixa de papelão aberta vista de cima, com sombra na mesa, abas de cima abertas,
 * quatro paredes e o fundo. A montagem é uma bandeja (paredes baixas) com o tracejado a lápis no fundo.
 */
function crateCell(g: Graphics, L: number, T: number, w: number, h: number, stroke: StrokeInput, dashed: boolean) {
  const [R, B, t] = [L + w, T + h, dashed ? 5 : 9];
  // Sombra suave: retângulos fracos, do mais largo ao mais justo.
  for (let i = 3; i >= 0; i--) {
    g.beginPath()
      .roundRect(L + 3 - i * 1.5, T + 5 - i * 1.5, w + i * 3, h + i * 3, 2 + i * 1.5)
      .fill({ color: 0x1c0f04, alpha: 0.1 });
  }
  if (!dashed) {
    const fl = Math.min(30, w * 0.32);
    const flaps: Pt[][] = [
      [[L, T], [L + fl, T], [L + fl - 6, T - 9], [L - 5, T - 8]],
      [[R, T], [R - fl, T], [R - fl + 6, T - 9], [R + 5, T - 8]],
    ];
    for (const [a, b, c, e] of flaps) {
      g.beginPath()
        .poly([...a, ...b, ...c, ...e])
        .fill(0xd8ae78)
        .stroke({ width: 0.8, color: 0x6e4b28, join: "round" });
      dashedLine(g.beginPath(), [[e[0], e[1] + 0.6], [c[0], c[1] + 0.6]], 1, 1.2);
      g.stroke({ width: 1.4, color: 0x7a5530, alpha: 0.6 });
    }
  }
  g.beginPath().roundRect(L, T, w, h, 1.5).fill(0xc99a62);
  const [l1, t1, r1, b1] = [L + 1, T + 1, R - 1, B - 1];
  g.beginPath().poly([l1, t1, r1, t1, r1 - t, t1 + t, l1 + t, t1 + t]).fill(0x9a6f41);
  g.beginPath().poly([l1, t1, l1 + t, t1 + t, l1 + t, b1 - t, l1, b1]).fill(0xa9794a);
  g.beginPath().poly([r1, t1, r1, b1, r1 - t, b1 - t, r1 - t, t1 + t]).fill(0xb68756);
  g.beginPath().poly([l1, b1, r1, b1, r1 - t, b1 - t, l1 + t, b1 - t]).fill(0xc6965f);
  g.beginPath()
    .moveTo(l1, t1)
    .lineTo(l1 + t, t1 + t)
    .moveTo(r1, t1)
    .lineTo(r1 - t, t1 + t)
    .moveTo(l1, b1)
    .lineTo(l1 + t, b1 - t)
    .moveTo(r1, b1)
    .lineTo(r1 - t, b1 - t)
    .stroke({ width: 0.6, color: 0x6a4624, alpha: 0.35 });
  const [fx, fy, fw, fh] = [l1 + t, t1 + t, w - 2 - 2 * t, h - 2 - 2 * t];
  g.beginPath().rect(fx, fy, fw, fh).fill(0xc6965e);
  const fill = pattern("boxes");
  if (fill) g.beginPath().rect(fx, fy, fw, fh).fill({ fill, alpha: 0.5 });
  shade ??= new FillGradient({
    type: "linear",
    start: { x: 0, y: 0 },
    end: { x: 0, y: 1 },
    colorStops: [
      { offset: 0, color: "rgba(42,22,6,0.32)" },
      { offset: 1, color: "rgba(42,22,6,0)" },
    ],
    textureSpace: "local",
  });
  g.beginPath().rect(fx, fy, fw, Math.min(8, fh)).fill(shade);
  g.beginPath()
    .roundRect(L + 0.6, T + 0.6, w - 1.2, h - 1.2, 1.2)
    .stroke({ width: 1, color: 0xecc893, alpha: 0.75 });
  if (dashed) {
    dashedRoundRect(g.beginPath(), fx + 4, fy + 4, fw - 8, fh - 8, 2, 5, 4);
    g.stroke({ width: 1.1, color: 0x4a2f16, alpha: 0.55 });
  }
  g.beginPath().roundRect(L, T, w, h, 1.5).stroke(stroke);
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
 * Fundo do estilo, fixo na tela: a lâmina do Microscópio ou a mesa de madeira das Caixas. Gerado do
 * tamanho da tela, fora do quadro; ao redimensionar, estica e se refaz quando a janela para.
 * Vazio no Clássico.
 */
export class Backdrop {
  readonly container = new Container();
  private sprite: Sprite | null = null;
  private key = "";
  private token = 0;
  private timer = 0;

  constructor() {
    this.container.eventMode = "none";
  }

  draw(width: number, height: number) {
    const id = style.id;
    if (id === "classic") {
      this.token++;
      this.key = "";
      this.clear();
      return;
    }
    const key = `${id}:${width}x${height}`;
    if (key === this.key) return;
    this.key = key;
    void this.render(id, width, height);
  }

  resize(width: number, height: number) {
    if (this.sprite) {
      this.sprite.width = width;
      this.sprite.height = height;
    }
    clearTimeout(this.timer);
    this.timer = window.setTimeout(() => this.draw(width, height), 300);
  }

  private async render(id: SkinId, width: number, height: number) {
    const token = ++this.token;
    const texture = await backdropTexture(id, width, height, Math.min(2, window.devicePixelRatio));
    if (token !== this.token) {
      texture.destroy(true);
      return;
    }
    this.clear();
    this.sprite = new Sprite(texture);
    this.container.addChild(this.sprite);
  }

  private clear() {
    for (const c of this.container.removeChildren()) c.destroy({ texture: true, textureSource: true });
    this.sprite = null;
  }
}
