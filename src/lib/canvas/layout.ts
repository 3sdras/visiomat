// Geometria da célula (ESPEC §7, ESPEC-v2 §7): uma faixa por grau, do maior (em cima) aos pontos
// (embaixo); cada faixa em grade de ceil(√n) colunas; pontos > 100 → 10×10 esmaecida + badge.

export const GLOB_R = 9;
/** Ponto e pizza do módulo Frações: maiores, para a fatia de 1/12 aparecer (ESPEC-v2 §10.1). */
export const PIE_R = 17;
const PIE_STEP = 2 * PIE_R + 8;
let bigDots = false;

/** Módulo Frações: pontos do tamanho da pizza. */
export function setBigDots(on: boolean) {
  bigDots = on;
}

/** Raio do ponto inteiro no módulo atual. */
export const dotRadius = () => (bigDots ? PIE_R : GLOB_R);

/**
 * Tipo de um item para o layout: o grau (caixa ≥ 1, ponto 0) ou, para uma peça de 1/d, −d.
 * Cada tipo ocupa uma faixa: caixas, pontos e, abaixo, as peças em pizzas.
 */
export const kindOf = (g: { degree: number; parts: number }) => (g.parts > 1 ? -g.parts : g.degree);

/** Lado da caixa: o espaço de 2×2 pontos. */
export const BOX = 40;
const STEP = 24;
const BOX_STEP = 48;
const BAND_GAP = 8;
const PAD = 14;
const MIN_SIDE = 56;
const MAX_SHOWN = 100;

export interface Slot {
  x: number;
  y: number;
  /** Giro da fatia (peças), em radianos. */
  r?: number;
}

export interface CellLayout {
  width: number;
  height: number;
  /**
   * Posição de cada item, relativa ao centro da célula, na ordem recebida. Pontos além dos 100
   * desenhados (`shown[i]` falso) ficam empilhados sob os primeiros.
   */
  slots: Slot[];
  shown: boolean[];
  /** Pontos acima de 100: a faixa de pontos fica esmaecida, com o valor por cima. */
  faded: boolean;
  /** Centro da faixa de pontos (onde vai o valor quando esmaecida). */
  badge: Slot;
}

/**
 * `degrees`: o tipo de cada item (`kindOf`), na ordem dos glóbulos: grau, ou −d para a peça de 1/d.
 * As peças de 1/d se arrumam em pizzas de d fatias, na ordem recebida. `apart`: itens que vão para
 * uma faixa própria logo abaixo da do mesmo tipo (Frações: os vermelhos longe dos azuis, ESPEC-v3 §6).
 */
export function cellLayout(degrees: number[], capped = true, apart?: boolean[]): CellLayout {
  const groups = new Map<string, { degree: number; below: boolean; items: number[] }>();
  degrees.forEach((degree, i) => {
    const below = apart?.[i] ?? false;
    const key = `${degree}|${below}`;
    const g = groups.get(key) ?? { degree, below, items: [] };
    g.items.push(i);
    groups.set(key, g);
  });
  const bands = [...groups.values()]
    .sort((a, b) => b.degree - a.degree || Number(a.below) - Number(b.below))
    .map(({ degree, items }) => {
      const pie = degree < 0 ? -degree : 1;
      const step = degree < 0 || (degree === 0 && bigDots) ? PIE_STEP : degree === 0 ? STEP : BOX_STEP;
      const faded = capped && degree === 0 && items.length > MAX_SHOWN;
      const cells = Math.ceil(items.length / pie);
      const visible = faded ? MAX_SHOWN : cells;
      const cols = faded ? 10 : Math.ceil(Math.sqrt(cells));
      const rows = Math.ceil(visible / cols);
      return { degree, items, pie, step, faded, cols, rows, w: cols * step, h: rows * step };
    });
  const inner = bands.reduce((s, b) => s + b.h, 0) + BAND_GAP * Math.max(0, bands.length - 1);
  const slots: Slot[] = new Array(degrees.length);
  const shown: boolean[] = new Array(degrees.length).fill(true);
  let badge = { x: 0, y: 0 };
  let top = -inner / 2;
  for (const b of bands) {
    const cy = top + b.h / 2;
    if (b.degree === 0) badge = { x: 0, y: cy };
    b.items.forEach((item, k) => {
      // Peças: `pie` fatias por posição da grade, cada uma girada.
      const i = b.faded ? k % MAX_SHOWN : Math.floor(k / b.pie);
      const col = i % b.cols;
      const row = Math.floor(i / b.cols);
      slots[item] = { x: (col - (b.cols - 1) / 2) * b.step, y: cy + (row - (b.rows - 1) / 2) * b.step };
      if (b.pie > 1) slots[item].r = ((k % b.pie) * 2 * Math.PI) / b.pie;
      shown[item] = k < MAX_SHOWN || !b.faded;
    });
    top += b.h + BAND_GAP;
  }
  return {
    width: Math.max(MIN_SIDE, Math.max(0, ...bands.map((b) => b.w)) + 2 * PAD),
    height: Math.max(MIN_SIDE, inner + 2 * PAD),
    slots,
    shown,
    faded: bands.some((b) => b.faded),
    badge,
  };
}

/** `n` pontos (graus todos 0). */
export const dots = (n: number) => new Array<number>(n).fill(0);

/** Espaço abaixo do corpo ocupado pela pílula do rótulo. */
export const LABEL_SPACE = 44;
const MOTHER_PAD = 18;
const MOTHER_GAP = 14;
const OP_WIDTH = 28;

export interface Size {
  width: number;
  height: number;
}

export interface MotherLayout {
  width: number;
  height: number;
  /** Centro do corpo de cada filho, relativo ao centro da mãe. */
  children: Slot[];
  /** Centro do símbolo da operação. */
  op: Slot;
}

/** Mãe montada: filhos lado a lado com o símbolo entre eles (oposto: símbolo antes). */
export function motherLayout(children: Size[], negation: boolean): MotherLayout {
  const widths = negation
    ? [OP_WIDTH, children[0].width]
    : [children[0].width, OP_WIDTH, children[1].width];
  const inner = widths.reduce((s, w) => s + w, 0) + MOTHER_GAP * (widths.length - 1);
  const bodyH = Math.max(...children.map((c) => c.height));
  const width = inner + 2 * MOTHER_PAD;
  const height = bodyH + LABEL_SPACE + 2 * MOTHER_PAD;
  const y = -height / 2 + MOTHER_PAD + bodyH / 2;
  let x = -inner / 2;
  const xs = widths.map((w) => {
    const c = x + w / 2;
    x += w + MOTHER_GAP;
    return c;
  });
  const [opX, kids] = negation ? [xs[0], [xs[1]]] : [xs[1], [xs[0], xs[2]]];
  return { width, height, children: kids.map((cx) => ({ x: cx, y })), op: { x: opX, y } };
}
