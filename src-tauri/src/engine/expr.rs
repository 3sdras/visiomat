use std::fmt;

use super::q::Q;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        }
    }

    fn precedence(self) -> u8 {
        match self {
            Op::Add | Op::Sub => 1,
            Op::Mul | Op::Div => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Q),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
}

impl Expr {
    /// Texto de `self` como operando de `parent` (ESPEC §3).
    fn operand(&self, parent: Op, right: bool) -> String {
        let wrap = match self {
            Expr::Lit(q) => q.is_negative(),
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
            Expr::Neg(e) => write!(f, "−({e})"),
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
