use serde::Serialize;

use super::expr::{Expr, Op};
use super::ops::mixed;
use super::poly::{Degree, Poly};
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

/// Item de uma célula: ponto (grau 0) ou caixa x^grau (ESPEC-v2 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glob {
    pub id: GlobId,
    pub sign: Sign,
    pub degree: Degree,
    /// Tamanho da peça (ESPEC-v2 §10): 1 = item inteiro; d = peça de 1/d (só no módulo Frações).
    pub parts: u8,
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
    /// Resultado como as peças o mostram (módulo Frações): `15/12 = 1 e 3/12`, não `5/4` (ESPEC-v3
    /// §6, ESPEC-v4 §6).
    pub pieces: Option<String>,
}

/// Cópia completa do filho no momento da avaliação, com a própria história (abertura recursiva).
pub type CellSnapshot = Cell;

pub const REMAINDER_TAG: &str = "resto";

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub id: CellId,
    pub value: Poly,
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
        let expr = self.expr.ungrouped();
        let CellState::Evaluated { history } = &self.state else {
            // Peças criadas que passam de um inteiro: `6/4 = 1 e 2/4` (ESPEC-v4 §6).
            if let Expr::Pieces(n, d) = expr
                && let Some(m) = mixed(*n, u64::from(*d))
            {
                return format!("{expr} = {m}");
            }
            return expr.to_string();
        };
        match division_with_remainder(history, &self.value) {
            Some((div, _, r)) if self.tag.as_deref() == Some(REMAINDER_TAG) => {
                format!("resto de {div} = {r}")
            }
            Some((div, q, _)) => format!("{div} → {q}"),
            // O resultado de `[x = n]` segue como literal; a substituição fica na história.
            None if history.op == Some(Op::Subst) => match &history.children[..] {
                [a, b] => format!("{} = {}", compose(history.op, a, Some(b)), self.value),
                _ => unreachable!("substituição com número de filhos diferente de 2"),
            },
            // `x²` em vez de `x² = x²` (ESPEC-v2 §4.1).
            None if expr.to_string() == self.value.to_string() => expr.to_string(),
            None => match &history.pieces {
                Some(p) => format!("{expr} = {p}"),
                None => format!("{expr} = {}", self.value),
            },
        }
    }

    /// `7 = 2 × 3 + 1`, para o quociente e o resto de uma divisão com resto.
    pub fn division_identity(&self) -> Option<String> {
        let CellState::Evaluated { history } = &self.state else {
            return None;
        };
        let (_, q, r) = division_with_remainder(history, &self.value)?;
        let [a, b] = &history.children[..] else {
            return None;
        };
        Some(format!("{} = {} × {q} + {r}", a.value, b.value))
    }
}

/// (`a ÷ b`, quociente, resto) quando a história é uma divisão com resto > 0. `value` é o da
/// própria célula: fracionário, a divisão foi sem resto (módulo Frações, ESPEC-v2 §10.2).
fn division_with_remainder(history: &History, value: &Poly) -> Option<(Expr, Q, Q)> {
    let [a, b] = &history.children[..] else {
        return None;
    };
    if history.op != Some(Op::Div) || !value.coef(0).is_integer() {
        return None;
    }
    let (av, bv) = (a.value.as_constant()?, b.value.as_constant()?);
    let (q, r) = av.div_euclid_int(bv);
    let div = Expr::Bin(Op::Div, Box::new(a.expr.clone()), Box::new(b.expr.clone()));
    (r != Q::ZERO).then_some((div, q, r))
}

/// Expressão da mãe montada com estes filhos. Expoente e valor de x entram pelo valor:
/// `x³`, `2x + 6 [x = 4]` (ESPEC-v2 §4.1).
pub fn compose(op: Option<Op>, a: &Cell, b: Option<&Cell>) -> Expr {
    let a_expr = Box::new(a.expr.clone());
    match (op, b) {
        (None, _) => Expr::Neg(a_expr),
        (Some(op @ (Op::Pow | Op::Subst)), Some(b)) => {
            let n = b.value.as_constant().unwrap_or(Q::ZERO);
            Expr::Bin(op, a_expr, Box::new(Expr::Lit(n)))
        }
        (Some(op), Some(b)) => Expr::Bin(op, a_expr, Box::new(b.expr.clone())),
        (Some(_), None) => unreachable!("operação binária sem o segundo operando"),
    }
}
