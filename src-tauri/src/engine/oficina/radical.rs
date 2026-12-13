//! Números exatos da forma a + b√2 + c√3 + d√6, com a, b, c, d racionais: as respostas das componentes
//! de vetores com os ângulos da tabela.

use std::cmp::Ordering;

use super::node::Node;
use super::poly::{add_q, mul_q};
use crate::engine::q::Q;

/// As raízes da base: 1, √2, √3, √6.
const BASE: [u64; 4] = [1, 2, 3, 6];
/// A ordem de escrever: `5√3 − 5`, `√3 + 1`, `(√6 + √2)/4`.
const ORDER: [usize; 4] = [3, 2, 1, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R {
    c: [Q; 4],
}

fn base_index(k: u64) -> Option<usize> {
    BASE.iter().position(|b| *b == k)
}

/// `n = s²·k` com `k` sem quadrados: devolve `(s, k)`.
fn split_square(n: u64) -> (u64, u64) {
    let mut best = 1;
    let mut s = 1u64;
    while s.saturating_mul(s) <= n {
        if n.is_multiple_of(s * s) {
            best = s;
        }
        s += 1;
    }
    (best, n / (best * best))
}

fn inv(q: Q) -> Result<Q, String> {
    if q == Q::ZERO {
        return Err("divisão por zero".into());
    }
    let den = i64::try_from(q.den).map_err(|_| "número grande demais")?;
    Ok(Q::new(den * q.num.signum(), q.num.unsigned_abs()))
}

impl R {
    pub fn q(q: Q) -> R {
        let mut c = [Q::ZERO; 4];
        c[0] = q;
        R { c }
    }

    pub fn int(n: i64) -> R {
        R::q(Q::int(n))
    }

    /// `q√k`, com `k` em 1, 2, 3, 6.
    pub fn rad(q: Q, k: u64) -> R {
        let mut c = [Q::ZERO; 4];
        c[base_index(k).unwrap_or(0)] = q;
        R { c }
    }

    pub fn is_zero(&self) -> bool {
        self.c.iter().all(|q| *q == Q::ZERO)
    }

    pub fn add(&self, o: &R) -> Result<R, String> {
        let mut c = self.c;
        for (a, b) in c.iter_mut().zip(o.c) {
            *a = add_q(*a, b)?;
        }
        Ok(R { c })
    }

    pub fn neg(&self) -> R {
        R { c: self.c.map(|q| -q) }
    }

    pub fn sub(&self, o: &R) -> Result<R, String> {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &R) -> Result<R, String> {
        let mut c = [Q::ZERO; 4];
        for i in 0..4 {
            for j in 0..4 {
                if self.c[i] == Q::ZERO || o.c[j] == Q::ZERO {
                    continue;
                }
                // √a · √b = s√k, com a·b = s²k.
                let (s, k) = split_square(BASE[i] * BASE[j]);
                let at = base_index(k).ok_or("raiz fora da base")?;
                let t = mul_q(mul_q(self.c[i], o.c[j])?, Q::int(s as i64))?;
                c[at] = add_q(c[at], t)?;
            }
        }
        Ok(R { c })
    }

    /// O único termo: `(q, índice)`; `None` se tiver mais de um ou for zero.
    fn single(&self) -> Option<(Q, usize)> {
        let mut found = None;
        for (i, q) in self.c.iter().enumerate() {
            if *q != Q::ZERO {
                if found.is_some() {
                    return None;
                }
                found = Some((*q, i));
            }
        }
        found
    }

    /// Divide por um número de um termo só (`q√k`): multiplica por `√k / (q·k)`.
    pub fn div(&self, d: &R) -> Result<R, String> {
        let (q, i) = d.single().ok_or("divisão por zero ou por uma soma")?;
        let f = inv(mul_q(q, Q::int(BASE[i] as i64))?)?;
        self.mul(&R::rad(f, BASE[i]))
    }

    pub fn rational(&self) -> Option<Q> {
        self.c[1..].iter().all(|q| *q == Q::ZERO).then_some(self.c[0])
    }

    /// O sinal, quando dá para ver: zero, racional ou um termo só.
    pub fn sign(&self) -> Option<Ordering> {
        if self.is_zero() {
            return Some(Ordering::Equal);
        }
        self.single().map(|(q, _)| q.num.cmp(&0))
    }

    /// Tem parte com raiz e parte sem: `5√3 − 5`.
    pub fn is_mixed(&self) -> bool {
        self.c[0] != Q::ZERO && self.c[1..].iter().any(|q| *q != Q::ZERO)
    }

    /// A raiz quadrada de um racional ≥ 0; com `√(16 · 2)` para mostrar quando a raiz sai simplificada.
    pub fn sqrt(&self) -> Result<(R, Option<Node>), String> {
        let q = self.rational().ok_or("raiz de um número com raiz")?;
        if q.is_negative() {
            return Err("raiz de um número negativo".into());
        }
        if q == Q::ZERO {
            return Ok((R::int(0), None));
        }
        // √(n/d) = √(n·d)/d.
        let m = (q.num as u64).checked_mul(q.den).ok_or("número grande demais")?;
        let (s, k) = split_square(m);
        if base_index(k).is_none() {
            return Err(format!("√{k} fora da base"));
        }
        let r = R::rad(Q::new(s as i64, q.den), k);
        let shown = (q.den == 1 && s > 1 && k > 1).then(|| Node::Root {
            index: 2,
            e: Box::new(Node::Mul {
                items: vec![Node::num(s * s), Node::num(k)],
                dots: vec![true],
            }),
        });
        Ok((r, shown))
    }

    /// O valor de uma conta escrita com números, raízes quadradas e frações.
    pub fn of(n: &Node) -> Result<R, String> {
        match n {
            Node::Num { v } => Ok(R::int(i64::try_from(*v).map_err(|_| "número grande demais")?)),
            Node::Neg { e } => Ok(R::of(e)?.neg()),
            Node::Group { e } => R::of(e),
            Node::Root { index: 2, e } => Ok(R::of(e)?.sqrt()?.0),
            Node::Mul { items, .. } => {
                let mut r = R::int(1);
                for i in items {
                    r = r.mul(&R::of(i)?)?;
                }
                Ok(r)
            }
            Node::Sum { items, ops } => {
                let mut r = R::of(&items[0])?;
                for (op, i) in ops.iter().zip(&items[1..]) {
                    let v = R::of(i)?;
                    r = if op == "+" { r.add(&v)? } else { r.sub(&v)? };
                }
                Ok(r)
            }
            Node::Frac { num, den } => R::of(num)?.div(&R::of(den)?),
            n => Err(format!("{} não é um número", n.text())),
        }
    }

    /// Como escrever: `5√3 − 5`, `√3/3`, `(15√3 + 15)/2`, `−7/13`.
    pub fn node(&self) -> Node {
        let ts: Vec<(Q, usize)> = ORDER
            .iter()
            .filter(|i| self.c[**i] != Q::ZERO)
            .map(|i| (self.c[*i], *i))
            .collect();
        if ts.is_empty() {
            return Node::num(0);
        }
        // Mesmo denominador em todos: uma fração só.
        let d = ts[0].0.den;
        if ts.len() > 1 && d > 1 && ts.iter().all(|t| t.0.den == d) {
            let nums: Vec<(Q, usize)> = ts.iter().map(|(q, i)| (Q::int(q.num), *i)).collect();
            let top = signed_sum(&nums);
            let frac = |top: Node| Node::Frac {
                num: Box::new(top),
                den: Box::new(Node::num(d)),
            };
            return match top {
                Node::Neg { e } => Node::minus(frac(*e)),
                top => frac(top),
            };
        }
        signed_sum(&ts)
    }
}

fn signed_sum(ts: &[(Q, usize)]) -> Node {
    // Positivos primeiro: `(√6 − √2)/4`, não `(−√2 + √6)/4`.
    let mut ts = ts.to_vec();
    ts.sort_by_key(|t| t.0.is_negative());
    let mut items = Vec::new();
    let mut ops = Vec::new();
    for (j, (q, i)) in ts.iter().enumerate() {
        let t = term(*q, *i);
        if j == 0 {
            items.push(if q.is_negative() { Node::minus(t) } else { t });
        } else {
            ops.push(if q.is_negative() { "−" } else { "+" }.to_string());
            items.push(t);
        }
    }
    if items.len() == 1 {
        items.remove(0)
    } else {
        Node::Sum { items, ops }
    }
}

/// Um termo sem sinal: `5`, `√3`, `6√2`, `√3/3`, `3/5`.
fn term(q: Q, i: usize) -> Node {
    let p = q.num.unsigned_abs();
    let top = if i == 0 {
        Node::num(p)
    } else {
        let root = Node::Root {
            index: 2,
            e: Box::new(Node::num(BASE[i])),
        };
        if p == 1 {
            root
        } else {
            Node::Mul {
                items: vec![Node::num(p), root],
                dots: vec![false],
            }
        }
    };
    if q.den == 1 {
        top
    } else {
        Node::Frac {
            num: Box::new(top),
            den: Box::new(Node::num(q.den)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::typst::expr;
    use super::*;

    fn r(s: &str) -> R {
        R::of(&expr(s).unwrap()).unwrap()
    }

    #[test]
    fn exact_arithmetic() {
        assert_eq!(r("sqrt(2) dot sqrt(3)"), r("sqrt(6)"));
        assert_eq!(r("sqrt(6) dot sqrt(3)"), r("3sqrt(2)"));
        assert_eq!(r("6sqrt(3)/(sqrt(3)/2)"), R::int(12));
        assert_eq!(r("1/sqrt(3)").node().text(), "√3/3");
        assert_eq!(r("5sqrt(3)-5").node().text(), "5√3 − 5");
        assert_eq!(r("15(sqrt(3)+1)/2").node().text(), "(15√3 + 15)/2");
        assert_eq!(r("-7/13").node().text(), "−7/13");
        let (v, shown) = R::int(32).sqrt().unwrap();
        assert_eq!(v.node().text(), "4√2");
        assert_eq!(shown.unwrap().text(), "√(16 · 2)");
        assert!(R::int(5).sqrt().is_err());
        assert_eq!(r("(5sqrt(2))").mul(&r("5sqrt(2)")).unwrap(), R::int(50));
    }
}
