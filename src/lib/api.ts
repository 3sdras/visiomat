import { invoke } from "@tauri-apps/api/core";
import type { SceneDto } from "./types";

export const getScene = () => invoke<SceneDto>("get_scene");

export const createCell = (value: number, x: number, y: number) =>
  invoke<SceneDto>("create_cell", { value, x, y });

export const moveCell = (id: number, x: number, y: number) =>
  invoke<SceneDto>("move_cell", { id, x, y });

export const deleteCells = (ids: number[]) =>
  invoke<SceneDto>("delete_cells", { ids });
