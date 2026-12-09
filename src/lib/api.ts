import { invoke } from "@tauri-apps/api/core";
import type { EvalDto, Module, OpenDto, OpName, SceneDto } from "./types";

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

export const assembleNeg = (a: number) => invoke<SceneDto>("assemble_neg", { a });

export const cancelAssembly = (mother: number) =>
  invoke<SceneDto>("cancel_assembly", { mother });

export const evaluate = (mother: number) => invoke<EvalDto>("evaluate", { mother });

/** `path`: item de nível superior seguido dos filhos abertos dentro dele. */
export const openCell = (path: number[]) => invoke<OpenDto>("open_cell", { path });
