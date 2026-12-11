import { BUILT_IN, colorsOf, toNumber, type Colors } from "../palette";

/** Cores do canvas: as da paleta à vista (ESPEC-v5). Quem desenha lê daqui na hora de desenhar. */
export const theme = {
  background: 0,
  cellFill: 0,
  /** Fundo da balança, entre a cena e as células dos lados. */
  balanceFill: 0,
  cellStroke: 0,
  selected: 0,
  candidate: 0,
  groupStroke: 0,
  pos: 0,
  neg: 0,
  text: 0,
  pill: 0,
  tag: 0,
  /** Tons do modo Por quê? (ESPEC-v4 §3). */
  lessonA: 0,
  lessonB: 0,
  lessonB2: 0,
  lessonBoth: 0,
  lessonPart: 0,
  font: "system-ui, -apple-system, 'Segoe UI', sans-serif",
};

/** Troca as cores do canvas; as vistas já desenhadas só mudam ao redesenhar. */
export function applyColors(c: Colors) {
  Object.assign(theme, {
    background: toNumber(c.background),
    cellFill: toNumber(c.cell),
    balanceFill: toNumber(c.balance),
    cellStroke: toNumber(c.stroke),
    selected: toNumber(c.accent),
    candidate: toNumber(c.candidate),
    groupStroke: toNumber(c.groupStroke),
    pos: toNumber(c.pos),
    neg: toNumber(c.neg),
    text: toNumber(c.text),
    pill: toNumber(c.pill),
    tag: toNumber(c.tag),
    lessonA: toNumber(c.lessonA),
    lessonB: toNumber(c.lessonB),
    lessonB2: toNumber(c.lessonB2),
    lessonBoth: toNumber(c.lessonBoth),
    lessonPart: toNumber(c.lessonPart),
  });
}

applyColors(colorsOf(BUILT_IN[0]));
