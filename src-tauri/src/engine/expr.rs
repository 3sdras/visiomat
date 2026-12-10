use std::fmt;

use super::poly::superscript;
use super::q::Q;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    /// aⁿ (ESPEC-v2 §4).
    Pow,
    /// a [x = n].
    Subst,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
            Op::Pow => "^",
            Op::Subst => "x =",
        }
    }

    fn precedence(self) -> u8 {
        match self {
            Op::Add | Op::Sub => 1,
            Op::Mul | Op::Div => 2,
            Op::Pow => 3,
            Op::Subst => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Q),
    /// Peças criadas no módulo Frações: `2/4` (n peças de 1/d), sem simplificar.
    Pieces(i64, u8),
    /// A caixa: x.
    Var,
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    /// Grupo digitado pelo usuário (ESPEC-v3 §2): `( )`, `[ ]` ou `{ }` pela profundidade.
    Group(Box<Expr>),
}

impl Expr {
    /// Níveis de grupo: 0 sem grupo; 1 = `( )`, 2 = `[ ]`, 3 = `{ }`.
    pub fn groups(&self) -> u8 {
        match self {
            Expr::Group(e) => 1 + e.groups(),
            Expr::Neg(e) => e.groups(),
            Expr::Bin(_, l, r) => l.groups().max(r.groups()),
            Expr::Lit(_) | Expr::Pieces(..) | Expr::Var => 0,
        }
    }

    /// A expressão sem o grupo de fora (o rótulo da própria célula não mostra os seus parênteses).
    pub fn ungrouped(&self) -> &Expr {
        match self {
            Expr::Group(e) => e,
            e => e,
        }
    }

    /// Texto de `self` como operando de `parent` (ESPEC §3).
    fn operand(&self, parent: Op, right: bool) -> String {
        let wrap = match self {
            Expr::Lit(q) => q.is_negative(),
            Expr::Pieces(n, _) => *n < 0,
            Expr::Var | Expr::Group(_) => false,
            Expr::Neg(_) => true,
            Expr::Bin(op, ..) if right => op.precedence() <= parent.precedence(),
            Expr::Bin(op, ..) => op.precedence() < parent.precedence(),
        };
        if wrap {
            format!("({self})")
        } else {
            self.to_string()
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Lit(q) => write!(f, "{q}"),
            Expr::Pieces(n, d) => write!(f, "{}/{d}", Q::int(*n)),
            Expr::Var => write!(f, "x"),
            Expr::Neg(e) if matches!(**e, Expr::Group(_)) => write!(f, "−{e}"),
            Expr::Neg(e) => write!(f, "−({e})"),
            Expr::Group(e) => {
                let (open, close) = match self.groups() {
                    1 => ("(", ")"),
                    2 => ("[", "]"),
                    _ => ("{", "}"),
                };
                write!(f, "{open}{e}{close}")
            }
            // Expoente e valor de x entram pelo valor (ESPEC-v2 §4.1).
            Expr::Bin(Op::Pow, base, exp) => {
                let base = match base.as_ref() {
                    Expr::Lit(q) if !q.is_negative() => base.to_string(),
                    Expr::Var | Expr::Group(_) => base.to_string(),
                    _ => format!("({base})"),
                };
                match exp.as_ref() {
                    Expr::Lit(n) if n.is_integer() && n.num >= 0 => {
                        write!(f, "{base}{}", superscript(n.num.unsigned_abs()))
                    }
                    _ => write!(f, "{base} ^ ({exp})"),
                }
            }
            Expr::Bin(Op::Subst, a, n) => write!(f, "{a} [x = {n}]"),
            Expr::Bin(op, l, r) => write!(
                f,
                "{} {} {}",
                l.operand(*op, false),
                op.symbol(),
                r.operand(*op, true)
            ),
        }
    }
}
