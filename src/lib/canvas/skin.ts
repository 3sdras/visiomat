// Artes sob medida dos estilos Microscópio e Caixas (ESPEC-v5 §7). As peças de tamanho fixo (organela,
// gomo, vesícula; bolinha, peça de fração, caixa fechada) e o fundo saem de SVG gerado aqui e viram
// textura uma vez por estilo; as células, de tamanho livre, se desenham em vetor (style.ts) com os
// contornos e as texturas de preenchimento daqui. Mesmo gerador da prévia aprovada (docs/previa-estilos.html).

import { CanvasSource, Texture } from "pixi.js";
import type { Sign } from "../types";
import { PIE_R as PIE } from "./layout";

export type SkinId = "microscope" | "boxes";
export type BoxPart = "whole" | "body" | "lid" | "open";
export type Pt = [number, number];

export const TAU = Math.PI * 2;
const f = (n: number) => +n.toFixed(2);

export function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// ───────────────────────── Contornos orgânicos ─────────────────────────

/** Ruído periódico ao longo de um contorno de comprimento L (t em [0, 1)), em −1..1. */
function periodic(seed: number, L: number) {
  const r = rng(seed);
  const parts = [
    [L / 90, 1],
    [L / 40, 0.7],
    [L / 17, 0.35],
    [L / 8, 0.12],
  ].map(([q, a]) => [Math.max(2, Math.round(q)), a, r() * TAU]);
  const sum = parts.reduce((s, p) => s + p[1], 0);
  return (t: number) => parts.reduce((s, [q, a, ph]) => s + a * Math.sin(TAU * q * t + ph), 0) / sum;
}

/**
 * Ruído por comprimento de arco, com os mesmos comprimentos de onda, sem saltos quando o tamanho
 * muda (a célula cresce durante a reação): perto do fim do contorno ele se funde com o começo.
 */
function stretchy(seed: number, L: number) {
  const r = rng(seed);
  const parts = [
    [90, 1],
    [40, 0.7],
    [17, 0.35],
    [8, 0.12],
  ].map(([lam, a]) => [lam * (0.85 + r() * 0.3), a, r() * TAU]);
  const sum = parts.reduce((s, p) => s + p[1], 0);
  const raw = (s: number) => parts.reduce((v, [lam, a, ph]) => v + a * Math.sin((TAU * s) / lam + ph), 0) / sum;
  return (t: number) => {
    const s = t * L;
    if (t < 0.8) return raw(s);
    const u = (t - 0.8) / 0.2, k = u * u * (3 - 2 * u);
    return raw(s) * (1 - k) + raw(s - L) * k;
  };
}

/** Ponto e normal para fora a uma distância s do retângulo arredondado, em sentido horário. */
function rrPoint(X: number, Y: number, W: number, H: number, R: number, s: number): [number, number, number, number] {
  const a = W - 2 * R, b = H - 2 * R, q = (Math.PI * R) / 2;
  const segs: [string, number, number, number, number, number][] = [
    ["l", a, X + R, Y, 1, 0],
    ["c", q, X + W - R, Y + R, -Math.PI / 2, 0],
    ["l", b, X + W, Y + R, 0, 1],
    ["c", q, X + W - R, Y + H - R, 0, 0],
    ["l", a, X + W - R, Y + H, -1, 0],
    ["c", q, X + R, Y + H - R, Math.PI / 2, 0],
    ["l", b, X, Y + H - R, 0, -1],
    ["c", q, X + R, Y + R, Math.PI, 0],
  ];
  for (const sg of segs) {
    if (s <= sg[1] || sg === segs[7]) {
      if (sg[0] === "l") return [sg[2] + sg[4] * s, sg[3] + sg[5] * s, sg[5], -sg[4]];
      const th = sg[4] + (R > 0 ? s / R : 0);
      return [sg[2] + R * Math.cos(th), sg[3] + R * Math.sin(th), Math.cos(th), Math.sin(th)];
    }
    s -= sg[1];
  }
  return [X, Y, 0, -1];
}

const perim = (W: number, H: number, R: number) => 2 * (W - 2 * R) + 2 * (H - 2 * R) + TAU * R;

export interface ContourOptions {
  inset?: number;
  amp?: number;
  seed?: number;
  /** Ruído sem saltos quando o tamanho muda (células). */
  live?: boolean;
  /** Pontos a cada `step` px. */
  step?: number;
}

/** Contorno irregular de um retângulo arredondado (canto em x, y). */
export function contour(x: number, y: number, w: number, h: number, r: number, o: ContourOptions = {}): Pt[] {
  const { inset = 0, amp = 2, seed = 1, live = false, step = 5 } = o;
  const [X, Y, W, H] = [x + inset, y + inset, w - 2 * inset, h - 2 * inset];
  const R = Math.max(0, Math.min(r - inset, W / 2, H / 2));
  const L = perim(W, H, R);
  const L0 = perim(w, h, Math.min(r, w / 2, h / 2));
  const nz = live ? stretchy(seed, L0) : periodic(seed, L0);
  const N = Math.max(18, Math.round(L / step));
  const pts: Pt[] = [];
  for (let i = 0; i < N; i++) {
    const [px, py, nx, ny] = rrPoint(X, Y, W, H, R, (i / N) * L);
    const k = amp * nz(i / N);
    pts.push([px + nx * k, py + ny * k]);
  }
  return pts;
}

/** Segmentos de curva suave (Catmull-Rom → Bézier) pelos pontos. */
export function curve(P: Pt[], closed = true) {
  const n = P.length;
  const at = (i: number) => P[closed ? (i + n) % n : Math.max(0, Math.min(n - 1, i))];
  const segs: [number, number, number, number, number, number][] = [];
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const [p0, p1, p2, p3] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    segs.push([
      p1[0] + (p2[0] - p0[0]) / 6,
      p1[1] + (p2[1] - p0[1]) / 6,
      p2[0] - (p3[0] - p1[0]) / 6,
      p2[1] - (p3[1] - p1[1]) / 6,
      p2[0],
      p2[1],
    ]);
  }
  return segs;
}

function smooth(P: Pt[], closed = true) {
  let d = `M${f(P[0][0])} ${f(P[0][1])}`;
  for (const s of curve(P, closed)) d += `C${s.map(f).join(" ")}`;
  return closed ? d + "Z" : d;
}

/** Trecho de um contorno fechado, de t = a até t = b (pode dar a volta). */
export function stretch(P: Pt[], a: number, b: number): Pt[] {
  const n = P.length, out: Pt[] = [];
  for (let i = Math.round(a * n); i <= Math.round(b * n); i++) out.push(P[((i % n) + n) % n]);
  return out;
}

const blob = (x: number, y: number, w: number, h: number, r: number, o: ContourOptions) =>
  smooth(contour(x, y, w, h, r, o));
const roundBlob = (rad: number, amp: number, seed: number) => blob(-rad, -rad, 2 * rad, 2 * rad, rad, { amp, seed });

/** Molde do gomo de 1/n, de −90° no sentido horário, com fresta e bordas onduladas. */
function organicWedge(n: number) {
  const r = rng(500 + n), ph = [r() * TAU, r() * TAU, r() * TAU];
  const a0 = -Math.PI / 2, a1 = a0 + TAU / n, mid = (a0 + a1) / 2;
  const gap = Math.min(1.4, 0.4 + n * 0.08);
  const tip: Pt = [gap * 1.6 * Math.cos(mid), gap * 1.6 * Math.sin(mid)];
  const R0 = PIE - 0.6, amp = Math.min(1.1, 5 / n + 0.3);
  const steps = Math.max(4, Math.round(((a1 - a0) * R0) / 3.2)), d = (gap * 0.6) / R0;
  const arcPts: Pt[] = [];
  for (let i = 0; i <= steps; i++) {
    const u = i / steps, aa = a0 + d + (a1 - a0 - 2 * d) * u;
    const rr = R0 + amp * Math.sin(u * 9 + ph[1]) * Math.sin(Math.PI * u) - (1 - Math.sin(Math.PI * u)) ** 2 * 2.2;
    arcPts.push([rr * Math.cos(aa), rr * Math.sin(aa)]);
  }
  // Borda da ponta até a ponta do arco, ondulada só no meio.
  const edge = (e: Pt, p: number) => {
    const [dx, dy] = [e[0] - tip[0], e[1] - tip[1]], len = Math.hypot(dx, dy), out: Pt[] = [];
    for (let u = 0.15; u < 0.9; u += 0.15) {
      const o = amp * 0.45 * Math.sin(Math.PI * u) * Math.sin(u * 4 + p);
      out.push([tip[0] + dx * u - (dy / len) * o, tip[1] + dy * u + (dx / len) * o]);
    }
    return out;
  };
  return smooth([tip, ...edge(arcPts[0], ph[0]), ...arcPts, ...edge(arcPts[arcPts.length - 1], ph[2]).reverse()]);
}

function wedge(r: number, a0: number, a1: number, ox = 0, oy = 0) {
  const [x0, y0, x1, y1] = [ox + r * Math.cos(a0), oy + r * Math.sin(a0), ox + r * Math.cos(a1), oy + r * Math.sin(a1)];
  return `M${f(ox)} ${f(oy)}L${f(x0)} ${f(y0)}A${r} ${r} 0 ${a1 - a0 > Math.PI ? 1 : 0} 1 ${f(x1)} ${f(y1)}Z`;
}
function arc(r: number, a0: number, a1: number, ox = 0, oy = 0) {
  const [x0, y0, x1, y1] = [ox + r * Math.cos(a0), oy + r * Math.sin(a0), ox + r * Math.cos(a1), oy + r * Math.sin(a1)];
  return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${a1 - a0 > Math.PI ? 1 : 0} 1 ${f(x1)} ${f(y1)}`;
}
const rect = (x: number, y: number, w: number, h: number, r: number, extra: string) =>
  `<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" rx="${f(Math.max(0, r))}" ${extra}/>`;
const at = (x: number, y: number, inner: string) => `<g transform="translate(${f(x)} ${f(y)})">${inner}</g>`;

// ───────────────────────── Microscópio ─────────────────────────

const M_DEFS = `
<radialGradient id="m-field" cx=".47" cy=".44" r=".75"><stop offset="0" stop-color="#f6f4e4"/><stop offset=".55" stop-color="#ece9d0"/><stop offset=".85" stop-color="#d8d4ae"/><stop offset="1" stop-color="#aba67c"/></radialGradient>
<radialGradient id="m-vig" cx=".5" cy=".5" r=".72"><stop offset=".62" stop-color="#2f2d1c" stop-opacity="0"/><stop offset="1" stop-color="#2f2d1c" stop-opacity=".55"/></radialGradient>
<radialGradient id="m-opos" cx=".36" cy=".32" r=".75"><stop offset="0" stop-color="#cdd5fa"/><stop offset=".35" stop-color="#7688de"/><stop offset=".8" stop-color="#3a4cb4"/><stop offset="1" stop-color="#26337f"/></radialGradient>
<radialGradient id="m-oneg" cx=".36" cy=".32" r=".75"><stop offset="0" stop-color="#fbd5db"/><stop offset=".35" stop-color="#e47b8d"/><stop offset=".8" stop-color="#bd3550"/><stop offset="1" stop-color="#7f1a30"/></radialGradient>
<radialGradient id="m-vpos" cx=".45" cy=".42" r=".8"><stop offset="0" stop-color="#a3b0f0" stop-opacity=".8"/><stop offset="1" stop-color="#4255b8" stop-opacity=".9"/></radialGradient>
<radialGradient id="m-vneg" cx=".45" cy=".42" r=".8"><stop offset="0" stop-color="#f3a9b4" stop-opacity=".8"/><stop offset="1" stop-color="#b6324b" stop-opacity=".9"/></radialGradient>
<linearGradient id="m-cpos" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a4ba8"/><stop offset="1" stop-color="#233079"/></linearGradient>
<linearGradient id="m-cneg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ad2d48"/><stop offset="1" stop-color="#6e1529"/></linearGradient>
<radialGradient id="m-wpos" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="17"><stop offset="0" stop-color="#ccd4fa"/><stop offset=".6" stop-color="#6779d3"/><stop offset="1" stop-color="#34469f"/></radialGradient>
<radialGradient id="m-wneg" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="17"><stop offset="0" stop-color="#f9ced5"/><stop offset=".6" stop-color="#d6677a"/><stop offset="1" stop-color="#982740"/></radialGradient>
<filter id="m-b6" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="m-b3" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="2.5"/></filter>
<filter id="m-b1" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="1"/></filter>
<filter id="m-b05" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation=".5"/></filter>
<filter id="m-grain" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".55" numOctaves="2" seed="2"/><feColorMatrix values="0 0 0 0 .1  0 0 0 0 .08  0 0 0 0 .2  0 0 0 -2 1.15"/><feComposite in2="SourceGraphic" operator="in"/></filter>
<filter id="m-stain" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".007" numOctaves="4" seed="31"/><feColorMatrix values="0 0 0 0 .42  0 0 0 0 .4  0 0 0 0 .26  0 0 0 1 -.48"/></filter>
<filter id="m-stain2" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".035" numOctaves="3" seed="17"/><feColorMatrix values="0 0 0 0 .38  0 0 0 0 .36  0 0 0 0 .22  0 0 0 .7 -.4"/></filter>
<filter id="m-paper" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".7" numOctaves="2" seed="5"/><feColorMatrix values="0 0 0 0 .3  0 0 0 0 .29  0 0 0 0 .18  0 0 0 0 .07"/></filter>
<filter id="m-mottle" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".0625" numOctaves="3" seed="9" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .45  0 0 0 0 .2  0 0 0 0 .4  0 0 0 -1.2 .75"/></filter>`;

const M_DARK: Record<Sign, string> = { pos: "#1f2a6e", neg: "#5e1426" };

function microUnit(sg: Sign, v: number) {
  const seed = (sg === "pos" ? 101 : 202) + (v % 4) * 13, d = roundBlob(8.8, 1.5, seed);
  const dark = sg === "pos" ? "#1f2a6e" : "#661328";
  return `<path d="${roundBlob(10.2, 1.5, seed)}" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="1.3"/>
    <path d="${d}" fill="url(#m-o${sg})"/><path d="${d}" fill="#000" filter="url(#m-grain)" opacity=".55"/>
    <path d="${roundBlob(6, 1.1, seed + 1)}" fill="none" stroke="#fff" stroke-opacity=".2" stroke-width=".7"/>
    <path d="${d}" fill="none" stroke="${dark}" stroke-opacity=".85" stroke-width="1"/>
    <ellipse cx="-3" cy="-3.4" rx="2.4" ry="1.5" fill="#fff" fill-opacity=".65" transform="rotate(-30 -3 -3.4)"/>`;
}

/** Gomo: todos os gomos de 1/n saem do mesmo molde (o giro vem do layout): valem o mesmo. */
function microSlice(sg: Sign, n: number) {
  const p = organicWedge(n);
  return `<path d="${p}" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="2.4" stroke-linejoin="round"/>
    <path d="${p}" fill="url(#m-w${sg})" stroke="${M_DARK[sg]}" stroke-width=".9" stroke-linejoin="round"/>
    <path d="${p}" fill="#000" filter="url(#m-grain)" opacity=".5"/>`;
}

/** Vesícula: saco de membrana dupla; x² tem outra dentro. A calota de cima é a tampa; aberta, rasga no alto. */
function microBox(sg: Sign, d: number, part: BoxPart) {
  const seed = 300 + d * 7 + (sg === "pos" ? 0 : 50);
  const [x, y, w, h, rr] = [-19, -17.5, 38, 37.5, 17];
  const dark = M_DARK[sg];
  const P = contour(x, y, w, h, rr, { amp: 1.5, seed }), outer = smooth(P);
  const open = part === "open";
  let s = "";
  if (part !== "lid") {
    s += `<path d="${blob(x, y, w, h, rr, { amp: 1.5, seed, inset: -1.6 })}" fill="none" stroke="#fff" stroke-opacity="${open ? 0.35 : 0.65}" stroke-width="1.5"/>`;
    s += open
      ? `<path d="${outer}" fill="${sg === "pos" ? "#8d9be6" : "#ea93a1"}" fill-opacity=".45"/>`
      : `<path d="${outer}" fill="url(#m-v${sg})"/><path d="${outer}" fill="#000" filter="url(#m-grain)" opacity=".5"/>`;
    for (let i = 1; i < Math.min(d, 4); i++) {
      const o = { amp: 1.1, seed: seed + i * 11, inset: 4.4 * i };
      s += `<path d="${blob(x, y, w, h, rr, o)}" fill="#fff" fill-opacity=".06" stroke="#eef0ff" stroke-opacity="${open ? 0.2 : 0.5}" stroke-width=".9"/>`;
      s += `<path d="${blob(x, y, w, h, rr, { ...o, inset: o.inset + 1.5 })}" fill="none" stroke="#eef0ff" stroke-opacity="${open ? 0.1 : 0.22}" stroke-width=".6"/>`;
    }
    if (open) {
      let top = 0;
      const score = (p: Pt) => Math.abs(p[0]) + (p[1] > 0 ? 99 : 0);
      P.forEach((p, i) => void (score(p) < score(P[top]) && (top = i)));
      const n = P.length, gap = 0.13, tc = top / n;
      const [a, b] = [P[Math.round((tc + gap) * n) % n], P[Math.round((tc + 1 - gap) * n) % n]];
      s += `<path d="${smooth(stretch(P, tc + gap, tc + 1 - gap), false)}" fill="none" stroke="${dark}" stroke-width="1.5" stroke-linecap="round"/>`;
      s += `<path d="M${f(a[0])} ${f(a[1])}q2 -4 6 -5M${f(b[0])} ${f(b[1])}q-2 -4 -6 -5" fill="none" stroke="${dark}" stroke-width="1.3" stroke-linecap="round"/>`;
    } else {
      s += `<path d="${blob(x, y, w, h, rr, { amp: 1.5, seed, inset: 2.4 })}" fill="none" stroke="${dark}" stroke-opacity=".35" stroke-width=".8"/>`;
      s += `<path d="${outer}" fill="none" stroke="${dark}" stroke-width="1.5"/>`;
    }
  }
  if (part === "whole" || part === "lid") {
    const id = `cap${sg}${d}`, cut = -6.5;
    const r = rng(seed + 5), seam: Pt[] = [];
    for (let u = -19; u <= 19; u += 3) seam.push([u, cut + Math.sin(u * 0.45 + r() * 2) * 0.7]);
    s += `<clipPath id="${id}"><path d="M-30 -30H30V${cut}${seam
      .slice()
      .reverse()
      .map((p) => `L${f(p[0])} ${f(p[1])}`)
      .join("")}L-30 ${cut}Z"/></clipPath>`;
    s += `<g clip-path="url(#${id})"><path d="${outer}" fill="url(#m-c${sg})"/><path d="${outer}" fill="#000" filter="url(#m-grain)" opacity=".45"/><path d="${outer}" fill="none" stroke="${dark}" stroke-width="1.8"/></g>`;
    s += `<path d="${smooth(seam, false)}" fill="none" stroke="${dark}" stroke-width="1.1"/><path d="${smooth(
      seam.map(([a, b]) => [a, b + 1.2] as Pt),
      false,
    )}" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width=".8"/>`;
  }
  return s;
}

/** Lâmina: campo claro manchado, com bolhas, fibras, bactérias, diatomáceas, grumos e poeira. */
function microBackdrop(W: number, H: number) {
  const r = rng(21), R = (a: number, b: number) => a + r() * (b - a);
  const k = (W * H) / (1240 * 1100);
  let s = `<rect width="${W}" height="${H}" fill="url(#m-field)"/><rect width="${W}" height="${H}" filter="url(#m-paper)"/>`;
  s += `<rect width="${W}" height="${H}" filter="url(#m-stain)"/><rect width="${W}" height="${H}" filter="url(#m-stain2)"/>`;
  for (let i = 0; i < 18 * k + 2; i++) {
    const [x, y, rad] = [R(0, W), R(0, H), R(12, 50)];
    s += at(x, y, `<path d="${roundBlob(rad, rad * 0.3, i + 1200)}" fill="${r() < 0.5 ? "#6f6b48" : "#9a9566"}" fill-opacity="${f(R(0.04, 0.1))}" filter="url(#m-b6)"/>`);
  }
  for (let i = 0; i < 24 * k + 3; i++) {
    const [x, y, rad] = [R(0, W), R(0, H), R(25, 65)];
    s += at(x, y, `<path d="${roundBlob(rad, 5, i + 40)}" fill="#b2ae84" fill-opacity=".14" stroke="#8b875f" stroke-opacity=".18" stroke-width="3" filter="url(#m-b6)"/>`);
  }
  // Bolhas: poucas, pequenas e apagadas (claras demais roubam a atenção das células).
  for (let i = 0; i < 6 * k + 1; i++) {
    const [x, y, rad] = [R(0, W), R(0, H), R(3, 10)];
    s += at(x, y, `<g filter="url(#m-b05)"><circle r="${f(rad)}" fill="#f4f2e2" fill-opacity=".12" stroke="#5e5b40" stroke-opacity=".2" stroke-width="1.6"/><circle r="${f(Math.max(1, rad - 1.4))}" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width=".8"/></g>`);
  }
  for (let i = 0; i < 55 * k + 6; i++) {
    const [x, y, a, len] = [R(0, W), R(0, H), R(0, TAU), R(60, 220)];
    const [ex, ey] = [x + Math.cos(a) * len, y + Math.sin(a) * len];
    s += `<path d="M${f(x)} ${f(y)}C${f(x + R(-60, 60))} ${f(y + R(-60, 60))} ${f(ex + R(-60, 60))} ${f(ey + R(-60, 60))} ${f(ex)} ${f(ey)}" fill="none" stroke="#7d7a58" stroke-opacity="${f(R(0.08, 0.2))}" stroke-width="${f(R(0.6, 1.6))}" ${r() < 0.5 ? 'filter="url(#m-b1)"' : ""}/>`;
  }
  for (let i = 0; i < 40 * k + 4; i++) {
    const [cx, cy] = [R(0, W), R(0, H)], blur = r() < 0.5;
    for (let j = 0; j < 3 + r() * 5; j++) {
      const [len, a] = [R(7, 15), R(0, 360)];
      s += `<rect x="${f(-len / 2)}" y="-1.6" width="${f(len)}" height="3.2" rx="1.6" fill="#8e8b67" fill-opacity=".4" stroke="#6c6948" stroke-opacity=".45" stroke-width=".5" transform="translate(${f(cx + R(-18, 18))} ${f(cy + R(-18, 18))}) rotate(${f(a)})" ${blur ? 'filter="url(#m-b1)"' : ""}/>`;
    }
  }
  for (let i = 0; i < 25 * k + 3; i++) {
    let [x, y, a] = [R(0, W), R(0, H), R(0, TAU)];
    for (let j = 0; j < 5 + r() * 5; j++) {
      s += `<circle cx="${f(x)}" cy="${f(y)}" r="1.6" fill="#8a8763" fill-opacity=".45" stroke="#66634a" stroke-opacity=".4" stroke-width=".4"/>`;
      a += R(-0.5, 0.5);
      [x, y] = [x + Math.cos(a) * 3.3, y + Math.sin(a) * 3.3];
    }
  }
  for (let i = 0; i < 16 * k + 2; i++) {
    const [x, y, a, len] = [R(0, W), R(0, H), R(0, 180), R(18, 32)];
    let st = `<ellipse rx="${f(len / 2)}" ry="${f(len / 6)}" fill="#c9c59d" fill-opacity=".35" stroke="#6f6c4c" stroke-opacity=".45" stroke-width=".8"/>`;
    for (let u = -len / 2 + 3; u < len / 2 - 2; u += 2) {
      const hh = (len / 6) * Math.sqrt(1 - (u / (len / 2)) ** 2) - 0.8;
      st += `<path d="M${f(u)} ${f(-hh)}V${f(hh)}" stroke="#6f6c4c" stroke-opacity=".25" stroke-width=".5"/>`;
    }
    s += `<g transform="translate(${f(x)} ${f(y)}) rotate(${f(a)})" ${r() < 0.4 ? 'filter="url(#m-b1)"' : ""}>${st}</g>`;
  }
  for (let i = 0; i < 30 * k + 4; i++) {
    const [x, y, rad] = [R(0, W), R(0, H), R(5, 16)];
    s += at(x, y, `<path d="${roundBlob(rad, rad * 0.35, i + 600)}" fill="#8f8a63" fill-opacity="${f(R(0.1, 0.22))}" filter="url(#${r() < 0.5 ? "m-b3" : "m-b1"})"/>`);
  }
  for (let i = 0; i < 22 * k + 3; i++) {
    const [x, y, rad, a] = [R(0, W), R(0, H), R(14, 40), r()];
    const P = contour(-rad, -rad, 2 * rad, 2 * rad, rad, { amp: rad * 0.12, seed: i + 700 });
    s += at(x, y, `<path d="${smooth(stretch(P, a, a + R(0.12, 0.35)), false)}" fill="none" stroke="#6e6a4a" stroke-opacity="${f(R(0.18, 0.38))}" stroke-width="${f(R(0.8, 1.8))}" stroke-linecap="round" ${r() < 0.5 ? 'filter="url(#m-b1)"' : ""}/>`);
  }
  for (let i = 0; i < 120 * k + 12; i++) {
    s += at(R(0, W), R(0, H), `<path d="${roundBlob(R(1.5, 6), 1.2, i + 900)}" fill="#7a7656" fill-opacity="${f(R(0.2, 0.45))}" ${r() < 0.5 ? 'filter="url(#m-b05)"' : ""}/>`);
  }
  for (let i = 0; i < 800 * k + 80; i++) {
    s += `<circle cx="${f(R(0, W))}" cy="${f(R(0, H))}" r="${f(R(0.3, 1.1))}" fill="#4f4c35" fill-opacity="${f(R(0.18, 0.5))}"/>`;
  }
  return s + `<rect width="${W}" height="${H}" fill="url(#m-vig)"/>`;
}

// ───────────────────────── Caixas ─────────────────────────

const K_DEFS = `
<radialGradient id="k-pos" cx=".34" cy=".3" r=".78"><stop offset="0" stop-color="#eaf2ff"/><stop offset=".22" stop-color="#86aefc"/><stop offset=".62" stop-color="#2f68e2"/><stop offset="1" stop-color="#143a96"/></radialGradient>
<radialGradient id="k-neg" cx=".34" cy=".3" r=".78"><stop offset="0" stop-color="#fff0ec"/><stop offset=".22" stop-color="#ff9a8c"/><stop offset=".62" stop-color="#dc3a2c"/><stop offset="1" stop-color="#8b1910"/></radialGradient>
<linearGradient id="k-ppos" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7aa7ff"/><stop offset="1" stop-color="#2a5cd5"/></linearGradient>
<linearGradient id="k-pneg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff8b7c"/><stop offset="1" stop-color="#c4342a"/></linearGradient>
<linearGradient id="k-fpos" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4e86f3"/><stop offset="1" stop-color="#2c5bcc"/></linearGradient>
<linearGradient id="k-fneg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ec5a4b"/><stop offset="1" stop-color="#b9352a"/></linearGradient>
<linearGradient id="k-tpos" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#86aeff"/><stop offset="1" stop-color="#5a8cf6"/></linearGradient>
<linearGradient id="k-tneg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff8e80"/><stop offset="1" stop-color="#ea5c4d"/></linearGradient>
<radialGradient id="k-vig" cx=".5" cy=".5" r=".75"><stop offset=".55" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".38"/></radialGradient>
<filter id="k-wood" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".004 .085" numOctaves="4" seed="11"/><feColorMatrix values=".55 0 0 0 .3  .4 0 0 0 .17  .22 0 0 0 .07  0 0 0 0 1"/></filter>
<filter id="k-speck" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".75" numOctaves="2" seed="5"/><feColorMatrix values="0 0 0 0 .3  0 0 0 0 .19  0 0 0 0 .08  0 0 0 -1.6 1.05"/><feComposite in2="SourceGraphic" operator="in"/></filter>
<filter id="k-speckle" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".375" numOctaves="2" seed="5" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .3  0 0 0 0 .19  0 0 0 0 .08  0 0 0 -1.6 1.05"/></filter>
<filter id="k-sh" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="2.2"/></filter>
<filter id="k-sh2" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="1.2"/></filter>`;

function crateUnit(sg: Sign) {
  const [grad, dark, swirl] = sg === "pos" ? ["k-pos", "#0f2c74", "#bcd4ff"] : ["k-neg", "#6d1209", "#ffd0c8"];
  return `<ellipse cx="2.4" cy="3.6" rx="8.6" ry="6.4" fill="#1c0f04" opacity=".45" filter="url(#k-sh2)"/>
    <circle r="9" fill="url(#${grad})"/>
    <path d="M-6.5 2.5C-3.5 -2.5 .5 5.5 6.2 -.5" fill="none" stroke="${swirl}" stroke-opacity=".55" stroke-width="1.5" stroke-linecap="round"/>
    <path d="M-4 5.5C-1 2.5 2 7 5 4" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width="1" stroke-linecap="round"/>
    <circle r="8.6" fill="none" stroke="${dark}" stroke-opacity=".45" stroke-width=".8"/>
    <ellipse cx="-3.2" cy="-3.8" rx="3" ry="1.8" transform="rotate(-35 -3.2 -3.8)" fill="#fff" fill-opacity=".9"/>
    <circle cx="3.6" cy="4.2" r="1" fill="#fff" fill-opacity=".45"/>`;
}

/** Peça de círculo de frações: plástico com borda chanfrada e uma fresta entre as peças. */
function crateSlice(sg: Sign, n: number) {
  const a0 = -Math.PI / 2, a1 = a0 + TAU / n, m = (a0 + a1) / 2, [ox, oy] = [0.9 * Math.cos(m), 0.9 * Math.sin(m)];
  const p = wedge(PIE - 0.6, a0, a1, ox, oy);
  const dark = sg === "pos" ? "#173c94" : "#7e1d14";
  return `<path d="${p}" transform="translate(1.6 2.4)" fill="#1c0f04" opacity=".4" filter="url(#k-sh2)"/>
    <path d="${p}" fill="url(#k-p${sg})" stroke="${dark}" stroke-width="1" stroke-linejoin="round"/>
    <path d="${arc(PIE - 3.4, a0 + 0.14, a1 - 0.14, ox, oy)}" fill="none" stroke="#fff" stroke-opacity=".42" stroke-width="1.1" stroke-linecap="round"/>
    <path d="${arc(PIE - 1.7, a0 + 0.08, a1 - 0.08, ox, oy)}" fill="none" stroke="#fff" stroke-opacity=".22" stroke-width=".9" stroke-linecap="round"/>`;
}

/** Caixa pintada vista meio de frente: tampa em cima (com fita), etiqueta na frente (a letra vem por cima). */
function crateBox(sg: Sign, part: BoxPart) {
  const edge = sg === "pos" ? "#1b3a8f" : "#7e1d14";
  const open = part === "open";
  let s = "";
  if (part !== "lid") {
    s += rect(-17, -12, 39, 34, 2, `fill="#1c0f04" opacity=".45" filter="url(#k-sh)"`);
    if (open) {
      s += `<polygon points="-19,-20 -3,-20 -6,-27 -22,-26" fill="url(#k-t${sg})" stroke="${edge}" stroke-width=".9" stroke-linejoin="round"/>`;
      s += `<polygon points="19,-20 3,-20 6,-27 22,-26" fill="url(#k-t${sg})" stroke="${edge}" stroke-width=".9" stroke-linejoin="round"/>`;
      s += rect(-19, -20, 38, 11, 1.5, `fill="#24140a" stroke="${edge}" stroke-width="1"`);
    }
    // Aberta (de perto): a frente fica clara, para o que tem dentro aparecer por cima.
    s += rect(-19, -9, 38, 28, 1.5, `fill="url(#k-f${sg})" fill-opacity="${open ? 0.35 : 1}" stroke="${edge}" stroke-width="1"`);
    if (!open) s += rect(-19, -9, 38, 28, 1.5, `filter="url(#k-speck)" opacity=".55"`);
    s += `<path d="M-18.5 -8.3H18.5" stroke="#fff" stroke-opacity=".28"/>`;
    if (!open) {
      s += rect(-3.6, -9, 7.2, 4.5, 0, `fill="#ecdcae" fill-opacity=".92"`);
      s += rect(-11.5, -4.5, 23, 17, 2, `fill="#fbf6ea" stroke="#d6cbb0" stroke-width=".6"`);
    }
  }
  if (part === "whole" || part === "lid") {
    s += rect(-19.5, -20, 39, 11, 1.5, `fill="url(#k-t${sg})" stroke="${edge}" stroke-width="1"`);
    s += rect(-19.5, -20, 39, 11, 1.5, `filter="url(#k-speck)" opacity=".45"`);
    s += rect(-3.6, -20, 7.2, 11, 0, `fill="#ecdcae" fill-opacity=".92"`);
    s += `<path d="M-2 -19.4V-9.6" stroke="#fff" stroke-opacity=".5" stroke-width=".8"/>`;
  }
  return s;
}

function crateBackdrop(W: number, H: number) {
  let s = `<rect width="${W}" height="${H}" filter="url(#k-wood)"/>`;
  for (let y = 95; y < H; y += 120) {
    s += `<path d="M0 ${y}H${W}" stroke="#2e1b0c" stroke-opacity=".55" stroke-width="2.2"/><path d="M0 ${y + 1.8}H${W}" stroke="#f3d6a8" stroke-opacity=".14"/>`;
  }
  return s + `<rect width="${W}" height="${H}" fill="url(#k-vig)"/>`;
}

// ───────────────────────── Texturas ─────────────────────────

/** Desenha o SVG em pixels: `res` pixels por unidade da cena. */
export async function rasterize(id: SkinId, vb: [number, number, number, number], inner: string, res: number) {
  const [x, y, w, h] = vb;
  const W = Math.ceil(w * res), H = Math.ceil(h * res);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="${x} ${y} ${w} ${h}"><defs>${
    id === "microscope" ? M_DEFS : K_DEFS
  }</defs>${inner}</svg>`;
  const img = new Image();
  img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
  await img.decode();
  const canvas = document.createElement("canvas");
  canvas.width = W;
  canvas.height = H;
  canvas.getContext("2d")!.drawImage(img, 0, 0, W, H);
  return new Texture({ source: new CanvasSource({ resource: canvas, resolution: res }) });
}

/** Maior denominador com gomo pronto (ESPEC-v3 §6: até 1/24). */
export const MAX_PARTS = 24;
/** Quadro das peças, em unidades da cena (centro no meio). */
export const UNIT_HALF = 14;
export const SLICE_HALF = 21;
export const BOX_HALF = 28;
/** Moldes de organela que se alternam (Microscópio). */
export const UNIT_VARIANTS = 4;

const loaded = new Map<SkinId, Map<string, Texture>>();
const loading = new Map<SkinId, Promise<void>>();

/** Gera de uma vez as texturas das peças do estilo (algumas centenas de ms, fora do quadro). */
export function loadSkin(id: SkinId): Promise<void> {
  const ready = loading.get(id);
  if (ready) return ready;
  const p = (async () => {
    const map = new Map<string, Texture>();
    const jobs: Promise<void>[] = [];
    const add = (key: string, vb: [number, number, number, number], inner: string, res: number) =>
      jobs.push(rasterize(id, vb, inner, res).then((t) => void map.set(key, t)));
    const unit: [number, number, number, number] = [-UNIT_HALF, -UNIT_HALF, 2 * UNIT_HALF, 2 * UNIT_HALF];
    const slice: [number, number, number, number] = [-SLICE_HALF, -SLICE_HALF, 2 * SLICE_HALF, 2 * SLICE_HALF];
    const box: [number, number, number, number] = [-BOX_HALF, -BOX_HALF, 2 * BOX_HALF, 2 * BOX_HALF];
    for (const sg of ["pos", "neg"] as Sign[]) {
      const variants = id === "microscope" ? UNIT_VARIANTS : 1;
      for (let v = 0; v < variants; v++) add(`unit-${sg}-${v}`, unit, id === "microscope" ? microUnit(sg, v) : crateUnit(sg), 14);
      for (let n = 2; n <= MAX_PARTS; n++) add(`slice-${sg}-${n}`, slice, id === "microscope" ? microSlice(sg, n) : crateSlice(sg, n), 10);
      for (let d = 1; d <= 3; d++) {
        for (const part of ["whole", "body", "lid", "open"] as BoxPart[]) {
          add(`box-${sg}-${d}-${part}`, box, id === "microscope" ? microBox(sg, d, part) : crateBox(sg, part), 12);
        }
      }
    }
    // Texturas de preenchimento das células, que se repetem sem emenda.
    add(
      "fill",
      [0, 0, 256, 256],
      `<rect width="256" height="256" filter="url(#${id === "microscope" ? "m-mottle" : "k-speckle"})"/>`,
      1,
    );
    await Promise.all(jobs);
    loaded.set(id, map);
  })();
  loading.set(id, p);
  return p;
}

/** Textura de uma peça do estilo, ou null se o estilo ainda não carregou. */
export function skinTexture(id: SkinId, key: string): Texture | null {
  return loaded.get(id)?.get(key) ?? null;
}

export const skinReady = (id: SkinId) => loaded.has(id);

/** O fundo do estilo, do tamanho da tela. */
export function backdropTexture(id: SkinId, w: number, h: number, res: number) {
  return rasterize(id, [0, 0, w, h], id === "microscope" ? microBackdrop(w, h) : crateBackdrop(w, h), res);
}
