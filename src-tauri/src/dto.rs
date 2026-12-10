//! Formato de fio entre Rust e front (ESPEC §6). O front só desenha o que chega aqui.

use serde::{Deserialize, Serialize};

use crate::engine::cell::{Cell, CellState, Sign};
use crate::engine::expr::Op;
use crate::engine::ops::Module;
use crate::engine::scene::{Equation, Known, Level, Opened, Scene, Status, Verdict};
use crate::engine::script::Script;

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

/// Operação binária pedida pelo front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpDto {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Subst,
}

impl From<OpDto> for Op {
    fn from(op: OpDto) -> Op {
        match op {
            OpDto::Add => Op::Add,
            OpDto::Sub => Op::Sub,
            OpDto::Mul => Op::Mul,
            OpDto::Div => Op::Div,
            OpDto::Pow => Op::Pow,
            OpDto::Subst => Op::Subst,
        }
    }
}

/// Módulos disponíveis no front (ESPEC-v2 §2); Caixa-mistério e Frações chegam nos seus marcos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleDto {
    Integers,
    Algebra,
}

impl From<ModuleDto> for Module {
    fn from(m: ModuleDto) -> Module {
        match m {
            ModuleDto::Integers => Module::Integers,
            ModuleDto::Algebra => Module::Algebra,
        }
    }
}

impl From<Module> for ModuleDto {
    fn from(m: Module) -> ModuleDto {
        match m {
            Module::Algebra => ModuleDto::Algebra,
            _ => ModuleDto::Integers,
        }
    }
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
    /// 0 = ponto; ≥ 1 = caixa x^grau (ESPEC-v2 §3).
    pub degree: u8,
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
    /// Símbolo da operação de uma mãe montada (`−` também para o oposto).
    pub op_symbol: Option<String>,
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
    pub module: ModuleDto,
    pub cells: Vec<CellDto>,
    pub equations: Vec<EquationDto>,
    pub status: StatusDto,
}

/// Balança (ESPEC-v2 §8): `left` e `right` são células da lista (`topLevel: false`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquationDto {
    pub id: u64,
    pub left: u64,
    pub right: u64,
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub top_level: bool,
    /// Ausente durante a montagem e quando não há o que dizer.
    pub verdict: Option<StatusDto>,
    /// Resolvida: o botão Conferir aparece.
    pub checkable: bool,
}

impl EquationDto {
    pub fn new(scene: &Scene, e: &Equation) -> Self {
        let verdict = scene.verdict(e.id);
        EquationDto {
            id: e.id.0,
            left: e.left.0,
            right: e.right.0,
            x: e.x,
            y: e.y,
            label: scene.equation_label(e.id),
            top_level: true,
            verdict: verdict.map(|v| v.status().into()),
            checkable: matches!(verdict, Some(Verdict::Solved(_))),
        }
    }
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
    pub fn new(cell: &Cell, top_level: bool) -> Self {
        let (kind, children, op_symbol) = match &cell.state {
            CellState::Loose => (CellKind::Loose, vec![], None),
            CellState::Assembled { op, children } => (
                CellKind::Assembled,
                children.iter().map(|c| c.0).collect(),
                Some(op.map_or("−", Op::symbol).to_string()),
            ),
            CellState::Evaluated { .. } => (CellKind::Evaluated, vec![], None),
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
                degree: g.degree,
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
            op_symbol,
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
        let equations = scene.equations().map(|e| EquationDto::new(scene, e)).collect();
        SceneDto {
            module: scene.module().into(),
            cells,
            equations,
            status,
        }
    }
}

/// Resposta de `evaluate`: a cena final e um roteiro por mãe avaliada (um por lado numa balança;
/// vazio em erro).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EvalDto {
    pub scene: SceneDto,
    pub reactions: Vec<ReactionDto>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReactionDto {
    pub mother: u64,
    pub script: Script,
}

/// x conhecido na célula aberta: quantos itens há em cada caixa e se trocam de sinal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KnownDto {
    pub label: String,
    pub count: u64,
    pub flip: bool,
}

impl From<&Known> for KnownDto {
    fn from(k: &Known) -> Self {
        KnownDto {
            label: k.label.clone(),
            count: k.count,
            flip: k.flip,
        }
    }
}

/// Célula aberta: mãe montada (rótulo e símbolo da operação), filhos e roteiro para reexecutar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenedDto {
    pub mother: CellDto,
    pub children: Vec<CellDto>,
    pub script: Script,
    /// Ausente fora de uma substituição.
    pub known: Option<KnownDto>,
}

impl From<&Opened> for OpenedDto {
    fn from(o: &Opened) -> Self {
        OpenedDto {
            mother: CellDto::new(&o.mother, false),
            children: o.children.iter().map(|c| CellDto::new(c, false)).collect(),
            script: o.script.clone(),
            known: o.known.as_ref().map(Into::into),
        }
    }
}

/// Resposta de `open_cell`: a cena não muda; `opened` ausente em erro.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenDto {
    pub status: StatusDto,
    pub opened: Option<OpenedDto>,
}
