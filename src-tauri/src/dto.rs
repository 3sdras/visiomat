//! Formato de fio entre Rust e front (ESPEC §6). O front só desenha o que chega aqui.

use serde::Serialize;

use crate::engine::cell::{Cell, CellState, Sign};
use crate::engine::scene::{Level, Scene, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SignDto {
    Pos,
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CellKind {
    Loose,
    Assembled,
    Evaluated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LevelDto {
    Ok,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GlobDto {
    pub id: u64,
    pub sign: SignDto,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDto {
    pub id: u64,
    pub value: String,
    pub label: String,
    pub globs: Vec<GlobDto>,
    pub x: f64,
    pub y: f64,
    pub kind: CellKind,
    /// Filhos de uma mãe montada; vazio nos demais casos.
    pub children: Vec<u64>,
    pub top_level: bool,
    pub tag: Option<String>,
    /// `7 = 2 × 3 + 1` para quociente e resto de divisão com resto.
    pub identity: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StatusDto {
    pub level: LevelDto,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SceneDto {
    pub cells: Vec<CellDto>,
    pub status: StatusDto,
}

impl From<Status> for StatusDto {
    fn from(s: Status) -> Self {
        let level = match s.level {
            Level::Ok => LevelDto::Ok,
            Level::Warning => LevelDto::Warning,
            Level::Error => LevelDto::Error,
        };
        StatusDto {
            level,
            message: s.message,
        }
    }
}

impl CellDto {
    fn new(cell: &Cell, top_level: bool) -> Self {
        let (kind, children) = match &cell.state {
            CellState::Loose => (CellKind::Loose, vec![]),
            CellState::Assembled { children, .. } => {
                (CellKind::Assembled, children.iter().map(|c| c.0).collect())
            }
            CellState::Evaluated { .. } => (CellKind::Evaluated, vec![]),
        };
        let globs = cell
            .globs
            .iter()
            .map(|g| GlobDto {
                id: g.id.0,
                sign: match g.sign {
                    Sign::Pos => SignDto::Pos,
                    Sign::Neg => SignDto::Neg,
                },
            })
            .collect();
        CellDto {
            id: cell.id.0,
            value: cell.value.to_string(),
            label: cell.label(),
            globs,
            x: cell.x,
            y: cell.y,
            kind,
            children,
            top_level,
            tag: cell.tag.clone(),
            identity: cell.division_identity(),
        }
    }
}

impl SceneDto {
    pub fn new(scene: &Scene, status: StatusDto) -> Self {
        let top = scene.top_level();
        let cells = scene
            .cells()
            .map(|c| CellDto::new(c, top.contains(&c.id)))
            .collect();
        SceneDto { cells, status }
    }
}
