// Geometria da célula (ESPEC §7): grade de ceil(√n) colunas; n > 100 → 10×10 esmaecida + badge.

export const GLOB_R = 9;
const STEP = 24;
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
  /** Posições relativas ao centro da célula, na ordem dos glóbulos. */
  slots: Slot[];
  faded: boolean;
}

/** `capped`: acima de 100 glóbulos mostra só a grade 10×10 esmaecida (célula em repouso). */
export function cellLayout(n: number, capped = true): CellLayout {
  const faded = capped && n > MAX_SHOWN;
  const shown = capped ? Math.min(n, MAX_SHOWN) : n;
  const cols = faded ? 10 : Math.ceil(Math.sqrt(n));
  const rows = cols === 0 ? 0 : Math.ceil(shown / cols);
  const slots: Slot[] = [];
  for (let i = 0; i < shown; i++) {
    const col = i % cols;
    const row = Math.floor(i / cols);
    slots.push({ x: (col - (cols - 1) / 2) * STEP, y: (row - (rows - 1) / 2) * STEP });
  }
  return {
    width: Math.max(MIN_SIDE, cols * STEP + 2 * PAD),
    height: Math.max(MIN_SIDE, rows * STEP + 2 * PAD),
    slots,
    faded,
  };
}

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
