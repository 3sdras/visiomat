// Espelho dos DTOs de src-tauri/src/dto.rs.

export type Sign = "pos" | "neg";
export type CellKind = "loose" | "assembled" | "evaluated";
export type Level = "ok" | "warning" | "error";
export type OpName = "add" | "sub" | "mul" | "div" | "pow" | "subst";
export type Module = "integers" | "algebra";

export interface GlobDto {
  id: number;
  sign: Sign;
  /** 0 = ponto; ≥ 1 = caixa x^grau. */
  degree: number;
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
  status: StatusDto;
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
  | { type: "collapse"; mother: number; result: number[] }
  | { type: "spawn"; cell: number };

/** Fases em sequência; passos de uma fase em paralelo. */
export type Script = Step[][];

export interface EvalDto {
  scene: SceneDto;
  script: Script | null;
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
