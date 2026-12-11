// Paletas de cores (ESPEC-v5): assunto só do front. Oito cores principais; as outras saem delas por
// mistura, e cada uma pode ser fixada à mão (`extra`).

export const MAIN = ["background", "panel", "cell", "stroke", "text", "accent", "pos", "neg"] as const;
export const EXTRA = [
  "control",
  "controlHover",
  "line",
  "muted",
  "balance",
  "groupStroke",
  "candidate",
  "pill",
  "tag",
  "ok",
  "warning",
  "error",
  "lessonA",
  "lessonB",
  "lessonB2",
  "lessonBoth",
  "lessonPart",
] as const;
export type MainRole = (typeof MAIN)[number];
export type ExtraRole = (typeof EXTRA)[number];
export type Role = MainRole | ExtraRole;
/** Cores em `#rrggbb`. */
export type Colors = Record<Role, string>;

export interface Palette {
  id: string;
  name: string;
  builtIn?: boolean;
  base: Record<MainRole, string>;
  /** Cores derivadas fixadas à mão. */
  extra: Partial<Record<ExtraRole, string>>;
}

export const ROLE_LABEL: Record<Role, string> = {
  background: "Fundo",
  panel: "Painéis",
  cell: "Célula",
  stroke: "Contorno",
  text: "Texto",
  accent: "Destaque",
  pos: "Positivo",
  neg: "Negativo",
  control: "Botões",
  controlHover: "Botão sob o mouse",
  line: "Linhas",
  muted: "Texto apagado",
  balance: "Fundo da balança",
  groupStroke: "Contorno de grupo",
  candidate: "Célula candidata",
  pill: "Rótulo",
  tag: "Etiqueta do resultado",
  ok: "Certo",
  warning: "Aviso",
  error: "Erro",
  lessonA: "Aula: primeiro número",
  lessonB: "Aula: segundo número",
  lessonB2: "Aula: segundo número (cópia)",
  lessonBoth: "Aula: as duas coisas",
  lessonPart: "Aula: parte de uma cópia",
};

export const isHex = (s: unknown): s is string => typeof s === "string" && /^#[0-9a-f]{6}$/i.test(s);
export const toNumber = (hex: string) => parseInt(hex.slice(1), 16);
const channels = (hex: string) => [16, 8, 0].map((s) => (toNumber(hex) >> s) & 0xff);

/** `a` misturada com `b` na proporção `k` (0: só `a`). */
export function mix(a: string, b: string, k: number) {
  const [x, y] = [channels(a), channels(b)];
  return "#" + x.map((c, i) => Math.round(c + (y[i] - c) * k).toString(16).padStart(2, "0")).join("");
}

/** Luminância relativa (WCAG). */
export function luminance(hex: string) {
  const [r, g, b] = channels(hex).map((c) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Razão de contraste (WCAG), de 1 a 21. */
export function contrast(a: string, b: string) {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

/** Positivo e negativo parecidos demais para distinguir (distância "redmean"). */
export function tooSimilar(a: string, b: string) {
  const [[r1, g1, b1], [r2, g2, b2]] = [channels(a), channels(b)];
  const rm = (r1 + r2) / 2;
  const [dr, dg, db] = [r1 - r2, g1 - g2, b1 - b2];
  const d = Math.sqrt((2 + rm / 256) * dr * dr + 4 * dg * dg + (2 + (255 - rm) / 256) * db * db);
  return d < 250;
}

/** Como cada cor derivada sai das outras, na ordem (as de aula usam as anteriores). */
const DERIVE: Record<ExtraRole, (c: Colors) => string> = {
  control: (c) => mix(c.panel, c.stroke, 0.15),
  controlHover: (c) => mix(c.panel, c.stroke, 0.31),
  line: (c) => mix(c.panel, c.stroke, 0.36),
  muted: (c) => mix(c.text, c.stroke, 0.65),
  balance: (c) => mix(c.cell, c.background, 0.46),
  groupStroke: (c) => mix(c.stroke, c.text, 0.26),
  candidate: (c) => mix(c.pos, c.text, 0.58),
  pill: (c) => mix(c.cell, c.stroke, 0.21),
  tag: (c) => mix(c.accent, c.background, 0.5),
  ok: () => "#4cd07d",
  warning: (c) => c.accent,
  error: (c) => c.neg,
  lessonA: (c) => mix(c.pos, c.background, 0.41),
  lessonB: (c) => mix(c.accent, c.neg, 0.2),
  lessonB2: (c) => mix(c.lessonB, c.background, 0.3),
  lessonBoth: (c) => mix(c.ok, c.background, 0.06),
  lessonPart: (c) => mix(c.lessonB, c.background, 0.55),
};

/** Cor automática (derivada) de `role`, ignorando o que foi fixado nela. */
export function automatic(p: Palette, role: ExtraRole): string {
  const c = { ...p.base } as Colors;
  for (const r of EXTRA) {
    if (r === role) return DERIVE[r](c);
    c[r] = p.extra[r] ?? DERIVE[r](c);
  }
  return c[role];
}

/** Todas as cores de uma paleta. */
export function colorsOf(p: Palette): Colors {
  const c = { ...p.base } as Colors;
  for (const r of EXTRA) c[r] = p.extra[r] ?? DERIVE[r](c);
  return c;
}

/** Paletas prontas (ESPEC-v5 §2). A Escura é a de sempre. */
export const BUILT_IN: Palette[] = [
  {
    id: "dark",
    name: "Escura",
    builtIn: true,
    base: {
      background: "#0e1117",
      panel: "#151a24",
      cell: "#1a2130",
      stroke: "#5a6a8a",
      text: "#e8ecf4",
      accent: "#ffd54a",
      pos: "#3d8bff",
      neg: "#ff4d5e",
    },
    extra: { tag: "#8a6d1e", warning: "#ffcc33", error: "#ff5a66", lessonB: "#d9a521" },
  },
  {
    id: "light",
    name: "Clara",
    builtIn: true,
    base: {
      background: "#e3e7ee",
      panel: "#f6f7fa",
      cell: "#ffffff",
      stroke: "#8e9ab0",
      text: "#1c2433",
      accent: "#b06800",
      pos: "#1f6fe0",
      neg: "#d8323f",
    },
    extra: { tag: "#f2c66b", ok: "#1d9150", warning: "#a86a00", lessonB: "#e8a838" },
  },
  {
    id: "chalkboard",
    name: "Lousa",
    builtIn: true,
    base: {
      background: "#1d3b2f",
      panel: "#152c23",
      cell: "#25493a",
      stroke: "#8fb5a2",
      text: "#f1eee2",
      accent: "#ffe066",
      pos: "#5aa9ff",
      neg: "#ff6b6b",
    },
    extra: { tag: "#8a7a2e", lessonB: "#e6b54a", ok: "#7ee08f" },
  },
  {
    id: "paper",
    name: "Papel",
    builtIn: true,
    base: {
      background: "#efe4cc",
      panel: "#e4d5b5",
      cell: "#fbf5e8",
      stroke: "#9c8562",
      text: "#3a2e20",
      accent: "#985800",
      pos: "#2b62b5",
      neg: "#c0392b",
    },
    extra: { tag: "#e8be78", ok: "#3a8a45", warning: "#a86400", lessonB: "#dfa548" },
  },
];

/**
 * Cores fixas dos estilos de arte sob medida (ESPEC-v5 §7): a arte foi pintada para elas, então
 * o editor de Cores só vale no Clássico.
 */
export const STYLE_PALETTES: Record<"microscope" | "boxes", Palette> = {
  microscope: {
    id: "style-microscope",
    name: "Microscópio",
    builtIn: true,
    base: {
      background: "#e9e6cc",
      panel: "#f6f4e6",
      cell: "#f1d6e3",
      stroke: "#6e2f61",
      text: "#33301f",
      accent: "#b0600a",
      pos: "#3d4fb8",
      neg: "#c0354e",
    },
    extra: {
      control: "#e8e4c8",
      controlHover: "#ddd8b6",
      line: "#c4bf95",
      muted: "#77724f",
      pill: "#fbf9ee",
      groupStroke: "#6e2f61",
      balance: "#ebe3d4",
      tag: "#f0c27a",
      ok: "#2f8a45",
      warning: "#a86400",
    },
  },
  boxes: {
    id: "style-boxes",
    name: "Caixas",
    builtIn: true,
    base: {
      background: "#eadfc6",
      panel: "#f4ecda",
      cell: "#c99a62",
      stroke: "#6a4624",
      text: "#3a2a18",
      accent: "#c4561c",
      pos: "#2f6be0",
      neg: "#d4402f",
    },
    extra: {
      control: "#e7d9b9",
      controlHover: "#dccaa2",
      line: "#bfa275",
      muted: "#7a6446",
      pill: "#f6edd8",
      groupStroke: "#4a2f16",
      balance: "#d8c29a",
      tag: "#f0c27a",
      ok: "#3a8a45",
      warning: "#a86400",
    },
  },
};

/** Paleta salva no localStorage, se estiver inteira; senão null. */
export function parsePalette(v: unknown): Palette | null {
  if (typeof v !== "object" || v === null) return null;
  const o = v as Partial<Palette>;
  if (typeof o.id !== "string" || typeof o.name !== "string" || typeof o.base !== "object" || !o.base) return null;
  const base = o.base as Record<string, unknown>;
  if (!MAIN.every((r) => isHex(base[r]))) return null;
  const extra: Partial<Record<ExtraRole, string>> = {};
  const e = (o.extra ?? {}) as Record<string, unknown>;
  for (const r of EXTRA) {
    const x = e[r];
    if (isHex(x)) extra[r] = x;
  }
  return { id: o.id, name: o.name, base: { ...(o.base as Record<MainRole, string>) }, extra };
}
