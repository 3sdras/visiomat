// Espelho dos DTOs de src-tauri/src/dto.rs.

export type Sign = "pos" | "neg";
export type CellKind = "loose" | "assembled" | "evaluated";
export type Level = "ok" | "warning" | "error";
export type OpName = "add" | "sub" | "mul" | "div" | "pow" | "subst";
export type Module = "integers" | "algebra" | "mystery" | "fractions";

export interface GlobDto {
  id: number;
  sign: Sign;
  /** 0 = ponto; ≥ 1 = caixa x^grau. */
  degree: number;
  /** Tamanho da peça (ESPEC-v2 §10): 1 = inteiro; d = 1/d. */
  parts: number;
}

export interface CellDto {
  id: number;
  value: string;
  label: string;
  globs: GlobDto[];
  x: number;
  y: number;
  kind: CellKind;
  children: number[];
  opSymbol: string | null;
  topLevel: boolean;
  tag: string | null;
  identity: string | null;
}

export interface StatusDto {
  level: Level;
  message: string;
}

export interface SceneDto {
  module: Module;
  cells: CellDto[];
  equations: EquationDto[];
  /** Só no módulo Caixa-mistério. */
  game: GameDto | null;
  status: StatusDto;
  /** Histórico do módulo (ESPEC-v3 §4). */
  canUndo: boolean;
  canRedo: boolean;
}

/** Placar da Caixa-mistério (ESPEC-v2 §9); `secret` só depois do acerto. */
export interface GameDto {
  level: number;
  score: number;
  streak: number;
  active: boolean;
  solved: boolean;
  secret: number | null;
}

/** Resposta de um palpite: errou → `correct` falso; acertou → um roteiro por lado aberto. */
export interface GuessDto {
  scene: SceneDto;
  /** Acertou: a cena com os lados montados em `[? = s]`, de onde parte a abertura. */
  assembled: SceneDto | null;
  correct: boolean;
  reactions: { mother: number; script: Script }[];
}

/** Balança (ESPEC-v2 §8): `left` e `right` são células de `cells`, com `topLevel: false`. */
export interface EquationDto {
  id: number;
  left: number;
  right: number;
  x: number;
  y: number;
  label: string;
  topLevel: boolean;
  /** Ausente durante a montagem e quando não há o que dizer. */
  verdict: StatusDto | null;
  /** Resolvida: o botão Conferir aparece. */
  checkable: boolean;
}

/** Passo de roteiro (src-tauri/src/engine/script.rs); pares e jogadas são `[id, id]`. */
export type Step =
  | { type: "wrap"; mother: number; children: number[] }
  | { type: "flip"; globs: number[] }
  | { type: "merge"; globs: number[]; into: number }
  | { type: "annihilate"; pairs: [number, number][] }
  | { type: "clone"; trigger: number; source: number[]; created: number[] }
  | { type: "consume"; globs: number[] }
  | { type: "makeGroups"; markers: number[] }
  | { type: "deal"; moves: [number, number][] }
  | { type: "setAside"; globs: number[] }
  | { type: "pack"; globs: number[]; by: number }
  | { type: "unpack"; boxes: [number, number[]][]; flip: boolean }
  | {
      type: "refine";
      globs: number[];
      created: number[][];
      parts: number;
      /** Soma: o texto da célula repartida (`8/6`) e, na primeira lupa, a legenda (ESPEC-v3 §6). */
      label?: string;
      caption?: string;
    }
  | { type: "coarsen"; groups: [number[], number][] }
  /** ÷ por fração (ESPEC-v4 §6): cada grupo do dividendo, medido pela régua, vira `[peças, criados, parts]`. */
  | { type: "measure"; into: number; ruler: number[]; groups: [number[], number[], number][] }
  | { type: "collapse"; mother: number; result: number[] }
  | { type: "spawn"; cell: number };

/** Fases em sequência; passos de uma fase em paralelo. */
export type Script = Step[][];

/** Um roteiro por mãe avaliada: um por lado montado numa balança; vazio em erro. */
export interface EvalDto {
  scene: SceneDto;
  reactions: { mother: number; script: Script }[];
  /** Grupos (ESPEC-v3 §2): a cena antes de cada reação, tocadas uma depois da outra; vazio quando tocam juntas. */
  stages: SceneDto[];
}

/** x conhecido (célula reaberta de uma substituição): `count` itens em cada caixa, sinal trocado se `flip`. */
export interface Known {
  label: string;
  count: number;
  flip: boolean;
}

/** Célula aberta: mãe como estava montada, filhos e roteiro para reexecutar. */
export interface OpenedDto {
  mother: CellDto;
  children: CellDto[];
  script: Script;
  known: Known | null;
}

export interface OpenDto {
  status: StatusDto;
  opened: OpenedDto | null;
}

/** Modo Por quê? (ESPEC-v4 §3). */
export type Topic =
  | "fractionOfFraction"
  | "divideByWhole"
  | "divideByFraction"
  | "minusTimesMinus"
  | "decimalSquare";
export type Tone = "empty" | "a" | "b" | "b2" | "both" | "part" | "pos" | "neg";

export interface UnitDto {
  x: number;
  y: number;
  strip: boolean;
  cols: number;
  rows: number;
  /** Linha a linha. */
  cells: Tone[];
  /** 0: sem número. */
  numbers: number[];
}

export interface BraceDto {
  axis: "x" | "y";
  line: number;
  from: number;
  to: number;
  after: boolean;
  text: string;
}

export interface PictureDto {
  units: UnitDto[];
  braces: BraceDto[];
}

export interface LessonStepDto {
  caption: string;
  picture: PictureDto;
}

export interface Lesson {
  title: string;
  steps: LessonStepDto[];
}

export interface LessonDto {
  lesson: Lesson | null;
  error: string | null;
}

/** Oficina (ESPEC-v7): uma expressão das listas, como o Typst a desenha. */
export type MathNode =
  | { k: "num"; v: number }
  | { k: "var"; v: string }
  | { k: "neg"; e: MathNode }
  | { k: "group"; e: MathNode }
  /** `dots[i]`: `·` escrito antes de `items[i + 1]`. */
  | { k: "mul"; items: MathNode[]; dots: boolean[] }
  /** `ops[i]` ("+" ou "−") antes de `items[i + 1]`. */
  | { k: "sum"; items: MathNode[]; ops: string[] }
  | { k: "pow"; base: MathNode; exp: MathNode }
  | { k: "frac"; num: MathNode; den: MathNode }
  | { k: "root"; index: number; e: MathNode }
  /** Cadeia de igualdades nos passos: `(2x)² = 4x²`. */
  | { k: "eq"; items: MathNode[] }
  | { k: "gt"; a: MathNode; b: MathNode }
  /** Cadeia de comparações: `−3 < x < 3`; `ops[i]` antes de `items[i + 1]`. */
  | { k: "rel"; items: MathNode[]; ops: string[] }
  /** Alternativas: `x = −4 ou x = 4`. */
  | { k: "or"; items: MathNode[] }
  /** Composição: `f∘g`. */
  | { k: "compose"; items: MathNode[] }
  /** Contas lado a lado: `x ≠ −2 e x ≠ 2`. */
  | { k: "list"; items: MathNode[]; sep: string }
  /** Logaritmo: `log₂ 8`. */
  | { k: "log"; base: MathNode; arg: MathNode }
  /** Intervalo: `[0, 2π]`; `left`/`right`: a ponta entra. */
  | { k: "interval"; a: MathNode; b: MathNode; left: boolean; right: boolean }
  /** Índice: `vₓ`. */
  | { k: "sub"; base: MathNode; sub: MathNode }
  | { k: "bold"; e: MathNode }
  /** Módulo: `|v|`. */
  | { k: "abs"; e: MathNode }
  /** Graus: `30°`. */
  | { k: "deg"; e: MathNode }
  | { k: "tuple"; items: MathNode[] }
  /** `cos θ`, `tan 30°`. */
  | { k: "fun"; name: string; arg: MathNode };

/** Um pedaço de um texto com contas. */
export type Part = { k: "text"; t: string } | { k: "math"; node: MathNode };

export interface SheetItemDto {
  node: MathNode;
  cond: string;
  /** O enunciado com texto e contas, no lugar de `node` e `cond`. */
  parts: Part[] | null;
}

export interface SheetDto {
  id: string;
  title: string;
  intro: Part[];
  /** A tabela de consulta; a primeira linha é o cabeçalho. */
  table: MathNode[][] | null;
  levels: { name: string; items: SheetItemDto[] }[];
}

export interface Chip {
  node: MathNode;
  /** "+", "−", "0" ou "±"; null enquanto não foi decidido. */
  sign: string | null;
  mark: boolean;
}

export type Show =
  | { k: "math"; node: MathNode }
  | { k: "chips"; chips: Chip[] }
  | { k: "lines"; nodes: MathNode[] }
  | { k: "answer"; text: string; node: MathNode | null };

export interface SolutionStep {
  say: string;
  show: Show | null;
  why: string | null;
}

export interface SolutionDto {
  steps: SolutionStep[] | null;
  error: string | null;
}
