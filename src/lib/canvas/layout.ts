// Geometria da célula (ESPEC §7, ESPEC-v2 §7): uma faixa por grau, do maior (em cima) aos pontos
// (embaixo); cada faixa em grade de ceil(√n) colunas; pontos > 100 → 10×10 esmaecida + badge.

export const GLOB_R = 9;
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

/** `degrees`: o grau de cada item, na ordem dos glóbulos (0 = ponto). */
export function cellLayout(degrees: number[], capped = true): CellLayout {
  const groups = new Map<number, number[]>();
  degrees.forEach((d, i) => groups.set(d, [...(groups.get(d) ?? []), i]));
  const bands = [...groups.entries()]
    .sort(([a], [b]) => b - a)
    .map(([degree, items]) => {
      const step = degree === 0 ? STEP : BOX_STEP;
      const faded = capped && degree === 0 && items.length > MAX_SHOWN;
      const visible = faded ? MAX_SHOWN : items.length;
      const cols = faded ? 10 : Math.ceil(Math.sqrt(items.length));
      const rows = Math.ceil(visible / cols);
      return { degree, items, step, faded, cols, rows, w: cols * step, h: rows * step };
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
      const i = b.faded ? k % MAX_SHOWN : k;
      const col = i % b.cols;
      const row = Math.floor(i / b.cols);
      slots[item] = { x: (col - (b.cols - 1) / 2) * b.step, y: cy + (row - (b.rows - 1) / 2) * b.step };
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
