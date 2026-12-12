//! Polinômios de várias letras com coeficientes racionais (ESPEC-v7 §3.3), para desenvolver e fatorar.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::node::Node;
use crate::engine::q::Q;

/// As letras e os expoentes de um termo, em ordem alfabética; expoentes > 0.
pub type Mono = Vec<(char, u32)>;

/// Um termo com sinal: coeficiente e letras.
pub type Term = (Q, Mono);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poly {
    terms: BTreeMap<Mono, Q>,
}

const ERR_BIG: &str = "número grande demais";

pub fn add_q(a: Q, b: Q) -> Result<Q, String> {
    a.checked_add(b).ok_or_else(|| ERR_BIG.to_string())
}

pub fn mul_q(a: Q, b: Q) -> Result<Q, String> {
    a.checked_mul(b).ok_or_else(|| ERR_BIG.to_string())
}

fn mul_mono(a: &Mono, b: &Mono) -> Mono {
    let mut m: BTreeMap<char, u32> = a.iter().copied().collect();
    for (c, e) in b {
        *m.entry(*c).or_insert(0) += e;
    }
    m.into_iter().collect()
}

pub fn mul_term(a: &Term, b: &Term) -> Result<Term, String> {
    Ok((mul_q(a.0, b.0)?, mul_mono(&a.1, &b.1)))
}

/// `a ÷ b` quando dá um termo (expoentes ≥ 0).
pub fn div_term(a: &Term, b: &Term) -> Option<Term> {
    if b.0 == Q::ZERO {
        return None;
    }
    let inv = Q::new(i64::try_from(b.0.den).ok()? * b.0.num.signum(), b.0.num.unsigned_abs());
    let mut m: BTreeMap<char, i64> = a.1.iter().map(|(c, e)| (*c, *e as i64)).collect();
    for (c, e) in &b.1 {
        *m.entry(*c).or_insert(0) -= *e as i64;
    }
    if m.values().any(|e| *e < 0) {
        return None;
    }
    let mono = m.into_iter().filter(|(_, e)| *e > 0).map(|(c, e)| (c, e as u32)).collect();
    Some((a.0.checked_mul(inv)?, mono))
}

/// A raiz de um termo que é quadrado perfeito com coeficiente positivo: `9a²` → `3a`.
pub fn sqrt_term(t: &Term) -> Option<Term> {
    if t.0.num <= 0 {
        return None;
    }
    let num = isqrt(t.0.num as u64)?;
    let den = isqrt(t.0.den)?;
    let mut mono = Vec::new();
    for (c, e) in &t.1 {
        if e % 2 != 0 {
            return None;
        }
        mono.push((*c, e / 2));
    }
    Some((Q::new(num as i64, den), mono))
}

/// Raiz quadrada inteira exata, por busca binária.
fn isqrt(n: u64) -> Option<u64> {
    let (mut lo, mut hi) = (0u64, n.min(u32::MAX as u64) + 1);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if mid * mid <= n { lo = mid } else { hi = mid }
    }
    (lo * lo == n).then_some(lo)
}

/// Ordem lexicográfica: a primeira letra em potências decrescentes (`x² + 2xy + y²`).
pub fn lex(a: &Mono, b: &Mono) -> Ordering {
    let mut letters: Vec<char> = a.iter().chain(b).map(|(c, _)| *c).collect();
    letters.sort();
    letters.dedup();
    for c in letters {
        let ea = a.iter().find(|(x, _)| *x == c).map_or(0, |(_, e)| *e);
        let eb = b.iter().find(|(x, _)| *x == c).map_or(0, |(_, e)| *e);
        if ea != eb {
            return eb.cmp(&ea);
        }
    }
    Ordering::Equal
}

impl Poly {
    pub fn constant(q: Q) -> Poly {
        Poly::from_terms(&[(q, vec![])]).unwrap_or_default()
    }

    pub fn from_terms(ts: &[Term]) -> Result<Poly, String> {
        let mut p = Poly::default();
        for (q, m) in ts {
            let e = p.terms.entry(m.clone()).or_insert(Q::ZERO);
            *e = add_q(*e, *q)?;
        }
        p.terms.retain(|_, q| *q != Q::ZERO);
        Ok(p)
    }

    /// Os termos na ordem de escrever.
    pub fn terms(&self) -> Vec<Term> {
        let mut ts: Vec<Term> = self.terms.iter().map(|(m, q)| (*q, m.clone())).collect();
        ts.sort_by(|a, b| lex(&a.1, &b.1));
        ts
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn add(&self, o: &Poly) -> Result<Poly, String> {
        let mut ts = self.terms();
        ts.extend(o.terms());
        Poly::from_terms(&ts)
    }

    pub fn neg(&self) -> Poly {
        Poly {
            terms: self.terms.iter().map(|(m, q)| (m.clone(), -*q)).collect(),
        }
    }

    pub fn mul(&self, o: &Poly) -> Result<Poly, String> {
        let mut ts = Vec::new();
        for a in self.terms() {
            for b in o.terms() {
                ts.push(mul_term(&a, &b)?);
            }
        }
        Poly::from_terms(&ts)
    }

    pub fn pow(&self, k: u64) -> Result<Poly, String> {
        let mut p = Poly::constant(Q::int(1));
        for _ in 0..k {
            p = p.mul(self)?;
        }
        Ok(p)
    }

    /// O valor de uma expressão, desenvolvido; frações e raízes ficam de fora deste tópico.
    pub fn of(n: &Node) -> Result<Poly, String> {
        match n {
            Node::Num { v } => Ok(Poly::constant(Q::int(i64::try_from(*v).map_err(|_| ERR_BIG)?))),
            Node::Var { v } => Poly::from_terms(&[(Q::int(1), vec![(*v, 1)])]),
            Node::Neg { e } => Ok(Poly::of(e)?.neg()),
            Node::Group { e } => Poly::of(e),
            Node::Mul { items, .. } => {
                let mut p = Poly::constant(Q::int(1));
                for i in items {
                    p = p.mul(&Poly::of(i)?)?;
                }
                Ok(p)
            }
            Node::Sum { items, ops } => {
                let mut p = Poly::of(&items[0])?;
                for (op, i) in ops.iter().zip(&items[1..]) {
                    let q = Poly::of(i)?;
                    p = p.add(&if op == "+" { q } else { q.neg() })?;
                }
                Ok(p)
            }
            Node::Pow { base, exp } => match exp.inner() {
                Node::Num { v } if *v <= 12 => Poly::of(base)?.pow(*v),
                _ => Err("expoente que não é um número pequeno".into()),
            },
            Node::Frac { .. } | Node::Root { .. } | Node::Eq { .. } => {
                Err("frações e raízes não entram aqui".into())
            }
            _ => Err(format!("{} não é um polinômio", n.text())),
        }
    }

    pub fn node(&self) -> Node {
        seq_node(&self.terms())
    }
}

/// Um termo sem o sinal: `4x²`, `xy`, `9`.
pub fn mono_node(coef: Q, m: &Mono) -> Node {
    let mut items = Vec::new();
    let c = if coef.is_negative() { -coef } else { coef };
    if c != Q::int(1) || m.is_empty() {
        let num = Node::num(c.num.unsigned_abs());
        items.push(if c.den == 1 {
            num
        } else {
            Node::Frac {
                num: Box::new(num),
                den: Box::new(Node::num(c.den)),
            }
        });
    }
    for (v, e) in m {
        let var = Node::Var { v: *v };
        items.push(if *e == 1 {
            var
        } else {
            Node::Pow {
                base: Box::new(var),
                exp: Box::new(Node::num(*e as u64)),
            }
        });
    }
    if items.len() == 1 {
        items.remove(0)
    } else {
        let dots = vec![false; items.len() - 1];
        Node::Mul { items, dots }
    }
}

/// Um termo com o sinal, sozinho: `−6x`.
pub fn term_node(t: &Term) -> Node {
    let n = mono_node(t.0, &t.1);
    if t.0.is_negative() { Node::minus(n) } else { n }
}

/// Termos em sequência, sem juntar nem reordenar: `9 − 6x + x²`.
pub fn seq_node(ts: &[Term]) -> Node {
    let ts: Vec<&Term> = ts.iter().filter(|t| t.0 != Q::ZERO).collect();
    if ts.is_empty() {
        return Node::num(0);
    }
    let mut items = vec![term_node(ts[0])];
    let mut ops = Vec::new();
    for t in &ts[1..] {
        ops.push(if t.0.is_negative() { "−" } else { "+" }.to_string());
        items.push(mono_node(t.0, &t.1));
    }
    if ops.is_empty() {
        items.remove(0)
    } else {
        Node::Sum { items, ops }
    }
}

/// Os termos de uma soma como está escrita, cada um com o seu sinal; `None` se algum não for um termo.
pub fn written_terms(n: &Node) -> Option<Vec<Term>> {
    let (items, ops): (Vec<&Node>, Vec<&str>) = match n.inner() {
        Node::Sum { items, ops } => (items.iter().collect(), ops.iter().map(|s| s.as_str()).collect()),
        n => (vec![n], vec![]),
    };
    let mut out = Vec::new();
    for (i, it) in items.iter().enumerate() {
        if !is_term(it) {
            return None;
        }
        let p = Poly::of(it).ok()?;
        let mut t = match p.terms().as_slice() {
            [t] => t.clone(),
            [] => (Q::ZERO, vec![]),
            _ => return None,
        };
        if i > 0 && ops[i - 1] == "−" {
            t.0 = -t.0;
        }
        out.push(t);
    }
    Some(out)
}

/// Número, letra, potências deles e produtos colados, com ou sem um menos na frente.
pub fn is_term(n: &Node) -> bool {
    match n {
        Node::Num { .. } | Node::Var { .. } => true,
        Node::Neg { e } => is_term(e),
        Node::Pow { base, exp } => {
            matches!(**base, Node::Num { .. } | Node::Var { .. }) && matches!(**exp, Node::Num { .. })
        }
        Node::Mul { items, .. } => items.iter().all(is_term),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::typst::expr;
    use super::*;

    fn p(s: &str) -> Poly {
        Poly::of(&expr(s).unwrap()).unwrap()
    }

    #[test]
    fn expands_and_writes_in_order() {
        assert_eq!(p("(a+b+c)^2").node().text(), "a² + 2ab + 2ac + b² + 2bc + c²");
        assert_eq!(p("(3-x)^2").node().text(), "x² − 6x + 9");
        assert_eq!(p("(x+y)^2-(x+y)(x-y)").node().text(), "2xy + 2y²");
        assert!(p("(x-3)^2-(3-x)^2").is_zero());
        assert_eq!(p("-(x+2)^2").node().text(), "−x² − 4x − 4");
    }

    #[test]
    fn square_roots_of_terms() {
        let t = p("9a^2 b^4").terms()[0].clone();
        assert_eq!(term_node(&sqrt_term(&t).unwrap()).text(), "3ab²");
        assert!(sqrt_term(&p("5").terms()[0]).is_none());
        assert!(sqrt_term(&p("-4x^2").terms()[0]).is_none());
        let q = div_term(&p("-6a").terms()[0], &p("2a").terms()[0]).unwrap();
        assert_eq!(term_node(&q).text(), "−3");
    }
}
