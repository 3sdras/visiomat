import { invoke } from "@tauri-apps/api/core";
import type { EvalDto, GuessDto, Module, OpenDto, OpName, SceneDto } from "./types";

export const setModule = (module: Module) => invoke<SceneDto>("set_module", { module });

export const createVar = (x: number, y: number) => invoke<SceneDto>("create_var", { x, y });

export const createCell = (value: number, x: number, y: number) =>
  invoke<SceneDto>("create_cell", { value, x, y });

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

export const cancelAssembly = (mother: number) =>
  invoke<SceneDto>("cancel_assembly", { mother });

export const evaluate = (mother: number) => invoke<EvalDto>("evaluate", { mother });

/** `mother` pode ser uma balança (um roteiro por lado). `path`: item de nível superior seguido dos filhos abertos dentro dele. */
export const openCell = (path: number[]) => invoke<OpenDto>("open_cell", { path });
