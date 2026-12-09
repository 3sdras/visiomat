// Texturas dos itens (ESPEC §7, ESPEC-v2 §7): ponto (grau 0) e caixa x^grau, por sinal.

import { Container, Graphics, Text, type Renderer, type Texture } from "pixi.js";
import type { Sign } from "../types";
import { BOX, GLOB_R } from "./layout";
import { theme } from "./theme";

/** Gera sob demanda e guarda uma textura por (sinal, grau). */
export class GlobArt {
  private cache = new Map<string, Texture>();

  constructor(private renderer: Renderer) {}

  get(sign: Sign, degree: number): Texture {
    const key = `${sign}${degree}`;
    let t = this.cache.get(key);
    if (!t) {
      const target = degree === 0 ? dot(sign) : box(sign, degree);
      t = this.renderer.generateTexture({ target, resolution: 6, antialias: true });
      target.destroy({ children: true });
      this.cache.set(key, t);
    }
    return t;
  }

  destroy() {
    for (const t of this.cache.values()) t.destroy(true);
    this.cache.clear();
  }
}

const color = (sign: Sign) => (sign === "pos" ? theme.pos : theme.neg);

function dot(sign: Sign) {
  return new Graphics()
    .circle(0, 0, GLOB_R)
    .fill(color(sign))
    .circle(-GLOB_R * 0.3, -GLOB_R * 0.3, GLOB_R * 0.35)
    .fill({ color: 0xffffff, alpha: 0.3 });
}

/**
 * Caixa: corpo com tampa, laço e a letra `x`. A partir do grau 2, faixas na lateral esquerda
 * (uma por grau acima de 1, até 3) e o expoente no canto superior direito.
 * Tudo cabe no quadrado BOX × BOX, para a textura ficar centrada.
 */
function box(sign: Sign, degree: number) {
  const h = BOX / 2;
  const lid = 11;
  const c = new Container();
  const g = new Graphics()
    // corpo
    .roundRect(-h + 1, -h + 3, BOX - 2, BOX - 4, 6)
    .fill(color(sign))
    .stroke({ width: 1.5, color: 0x000000, alpha: 0.35 })
    // tampa, um pouco mais larga que o corpo
    .roundRect(-h, -h + 2, BOX, lid, 4)
    .fill(color(sign))
    .roundRect(-h, -h + 2, BOX, lid, 4)
    .fill({ color: 0x000000, alpha: 0.22 })
    .stroke({ width: 1.5, color: 0x000000, alpha: 0.35 })
    // laço: duas alças sobre a tampa
    .ellipse(-4.5, -h + 3.5, 4.5, 3)
    .fill({ color: 0xffffff, alpha: 0.85 })
    .ellipse(4.5, -h + 3.5, 4.5, 3)
    .fill({ color: 0xffffff, alpha: 0.85 })
    .circle(0, -h + 4, 2)
    .fill(0xffffff);
  for (let k = 0; k < Math.min(degree - 1, 3); k++) {
    g.rect(-h + 4 + k * 5, -h + 2 + lid + 2, 3, BOX - lid - 7).fill({ color: 0xffffff, alpha: 0.55 });
  }
  c.addChild(g);

  const x = new Text({
    text: "x",
    style: { fontFamily: theme.font, fontSize: 21, fontStyle: "italic", fontWeight: "bold", fill: 0xffffff },
  });
  x.anchor.set(0.5);
  x.position.set(degree >= 2 ? 3 : 0, lid / 2 + 1);
  c.addChild(x);

  if (degree >= 2) {
    const e = new Text({
      text: String(degree),
      style: { fontFamily: theme.font, fontSize: 12, fontWeight: "bold", fill: 0xffffff },
    });
    e.anchor.set(1, 0);
    e.position.set(h - 3, -h + 2 + lid);
    c.addChild(e);
  }
  return c;
}
