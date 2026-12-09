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

export function cellLayout(n: number): CellLayout {
  const faded = n > MAX_SHOWN;
  const shown = Math.min(n, MAX_SHOWN);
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
