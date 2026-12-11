import type { Graphics } from "pixi.js";

/** Contorno de um retângulo arredondado como polilinha fechada (sentido horário). */
function roundRectPoints(x: number, y: number, w: number, h: number, r: number) {
  const pts: [number, number][] = [];
  const corners: [number, number, number][] = [
    [x + w - r, y + r, -Math.PI / 2],
    [x + w - r, y + h - r, 0],
    [x + r, y + h - r, Math.PI / 2],
    [x + r, y + r, Math.PI],
  ];
  const steps = 8;
  for (const [cx, cy, start] of corners) {
    for (let i = 0; i <= steps; i++) {
      const a = start + (i / steps) * (Math.PI / 2);
      pts.push([cx + r * Math.cos(a), cy + r * Math.sin(a)]);
    }
  }
  pts.push(pts[0]);
  return pts;
}

/** Acrescenta ao caminho de `g` os traços de um retângulo arredondado tracejado; chame `stroke` depois. */
export function dashedRoundRect(
  g: Graphics,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
  dash = 10,
  gap = 7,
) {
  dashedLine(g, roundRectPoints(x, y, w, h, r), dash, gap);
}

/** Acrescenta ao caminho de `g` os traços ao longo da polilinha `pts`; chame `stroke` depois. */
export function dashedLine(g: Graphics, pts: [number, number][], dash = 10, gap = 7) {
  let drawing = true;
  let left = dash;
  g.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) {
    let [px, py] = pts[i - 1];
    const [qx, qy] = pts[i];
    let len = Math.hypot(qx - px, qy - py);
    while (len > 0) {
      const step = Math.min(left, len);
      const t = step / len;
      px += (qx - px) * t;
      py += (qy - py) * t;
      if (drawing) g.lineTo(px, py);
      else g.moveTo(px, py);
      len -= step;
      left -= step;
      if (left <= 0) {
        drawing = !drawing;
        left = drawing ? dash : gap;
      }
    }
  }
}
