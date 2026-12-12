import { invoke } from "@tauri-apps/api/core";
import type {
  EvalDto,
  GuessDto,
  LessonDto,
  Module,
  OpenDto,
  OpName,
  SceneDto,
  SheetDto,
  SolutionDto,
  Topic,
} from "./types";

export const setModule = (module: Module) => invoke<SceneDto>("set_module", { module });

export const createVar = (x: number, y: number) => invoke<SceneDto>("create_var", { x, y });

/** `parts`: tamanho da peça no módulo Frações (1 = inteiro). */
export const createCell = (value: number, x: number, y: number, parts = 1) =>
  invoke<SceneDto>("create_cell", { value, x, y, parts });

/** Lupa (ESPEC-v2 §10.1): reparte a célula em peças de 1/`parts`; uma reação da própria célula. */
export const refine = (cell: number, parts: number) => invoke<EvalDto>("refine", { cell, parts });

/** Juntar: grupos completos de peças viram pontos inteiros. */
export const coarsen = (cell: number) => invoke<EvalDto>("coarsen", { cell });

/** Simplificar (ESPEC-v2 §10.2): cada MDC de peças iguais vira uma peça maior. */
export const simplify = (cell: number) => invoke<EvalDto>("simplify", { cell });

export const moveCell = (id: number, x: number, y: number) =>
  invoke<SceneDto>("move_cell", { id, x, y });

export const deleteCells = (ids: number[]) =>
  invoke<SceneDto>("delete_cells", { ids });

export const assemble = (a: number, op: OpName, b: number) =>
  invoke<SceneDto>("assemble", { a, op, b });

/** A e B viram os lados de uma balança. */
export const assembleEquation = (a: number, b: number) =>
  invoke<SceneDto>("assemble_equation", { a, b });

/** Conferir: balança nova com os lados originais montados como `[x = n]`. */
export const checkEquation = (equation: number) =>
  invoke<SceneDto>("check_equation", { equation });

/** Caixa-mistério: limpa a cena e monta uma rodada do nível dado em (x, y). */
export const newChallenge = (level: number, x: number, y: number) =>
  invoke<SceneDto>("new_challenge", { level, x, y });

export const guess = (value: number) => invoke<GuessDto>("guess", { value });

export const assembleNeg = (a: number) => invoke<SceneDto>("assemble_neg", { a });

/** `)` (ESPEC-v3 §2): a mãe montada vira um grupo, operando de outra conta. */
export const group = (mother: number) => invoke<SceneDto>("group", { mother });

/** Botões ² e ³ (ESPEC-v3 §3). */
export const assemblePower = (a: number, n: number) => invoke<SceneDto>("assemble_power", { a, n });

/** Histórico de 10 passos por módulo e Apagar tudo (ESPEC-v3 §4). */
export const undo = () => invoke<SceneDto>("undo");
export const redo = () => invoke<SceneDto>("redo");
export const clear = () => invoke<SceneDto>("clear");

export const cancelAssembly = (mother: number) =>
  invoke<SceneDto>("cancel_assembly", { mother });

export const evaluate = (mother: number) => invoke<EvalDto>("evaluate", { mother });

/** `mother` pode ser uma balança (um roteiro por lado). `path`: item de nível superior seguido dos filhos abertos dentro dele. */
export const openCell = (path: number[]) => invoke<OpenDto>("open_cell", { path });

/** Modo Por quê? (ESPEC-v4): `a` e `b` são `[numerador, denominador]`. */
export const lesson = (topic: Topic, a: [number, number], b: [number, number]) =>
  invoke<LessonDto>("lesson", { topic, a, b });

/** Oficina (ESPEC-v7): as listas e a solução passo a passo de um item. */
export const oficinaSheets = () => invoke<SheetDto[]>("oficina_sheets");

export const oficinaSolution = (sheet: string, level: number, index: number) =>
  invoke<SolutionDto>("oficina_solution", { sheet, level, index });
