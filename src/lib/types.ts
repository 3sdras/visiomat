// Espelho dos DTOs de src-tauri/src/dto.rs.

export type Sign = "pos" | "neg";
export type CellKind = "loose" | "assembled" | "evaluated";
export type Level = "ok" | "warning" | "error";
export type OpName = "add" | "sub" | "mul" | "div";

export interface GlobDto {
  id: number;
  sign: Sign;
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
  cells: CellDto[];
  status: StatusDto;
}
