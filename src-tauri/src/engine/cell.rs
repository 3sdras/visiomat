use serde::Serialize;

use super::expr::{Expr, Op};
use super::q::Q;
use super::script::Script;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct CellId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct GlobId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Pos,
    Neg,
}

impl Sign {
    pub fn flipped(self) -> Sign {
        match self {
            Sign::Pos => Sign::Neg,
            Sign::Neg => Sign::Pos,
        }
    }
}

/// Vale 1/den da célula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glob {
    pub id: GlobId,
    pub sign: Sign,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CellState {
    /// Solta na tela.
    Loose,
    /// Montada, aguardando "=" (`op` None = oposto).
    Assembled {
        op: Option<Op>,
        children: Vec<CellId>,
    },
    /// Compacta; `history` permite abrir.
    Evaluated { history: History },
}

#[derive(Clone, Debug, PartialEq)]
pub struct History {
    pub op: Option<Op>,
    pub children: Vec<CellSnapshot>,
    pub script: Script,
}

/// Cópia completa do filho no momento da avaliação, com a própria história (abertura recursiva).
pub type CellSnapshot = Cell;

pub const REMAINDER_TAG: &str = "resto";

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub id: CellId,
    pub value: Q,
    pub expr: Expr,
    pub globs: Vec<Glob>,
    pub x: f64,
    pub y: f64,
    pub state: CellState,
    pub tag: Option<String>,
}

impl Cell {
    /// Rótulo da pílula (ESPEC §3).
    pub fn label(&self) -> String {
        let CellState::Evaluated { history } = &self.state else {
            return self.expr.to_string();
        };
        match division_with_remainder(history) {
            Some((div, _, r)) if self.tag.as_deref() == Some(REMAINDER_TAG) => {
                format!("resto de {div} = {r}")
            }
            Some((div, q, _)) => format!("{div} → {q}"),
            None => format!("{} = {}", self.expr, self.value),
        }
    }

    /// `7 = 2 × 3 + 1`, para o quociente e o resto de uma divisão com resto.
    pub fn division_identity(&self) -> Option<String> {
        let CellState::Evaluated { history } = &self.state else {
            return None;
        };
        let (_, q, r) = division_with_remainder(history)?;
        let [a, b] = &history.children[..] else {
            return None;
        };
        Some(format!("{} = {} × {q} + {r}", a.value, b.value))
    }
}

/// (`a ÷ b`, quociente, resto) quando a história é uma divisão com resto > 0.
fn division_with_remainder(history: &History) -> Option<(Expr, Q, Q)> {
    let [a, b] = &history.children[..] else {
        return None;
    };
    if history.op != Some(Op::Div) {
        return None;
    }
    let (q, r) = a.value.div_euclid_int(b.value);
    let div = Expr::Bin(Op::Div, Box::new(a.expr.clone()), Box::new(b.expr.clone()));
    (r != Q::ZERO).then_some((div, q, r))
}
