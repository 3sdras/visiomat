//! Valor de uma célula na v2 (ESPEC-v2 §3): polinômio em x com coeficientes `Q`.
//! Grau 0 = pontos; grau ≥ 1 = caixas. Sem caixas, é o número da v1.

use std::collections::BTreeMap;
use std::fmt;

use super::q::Q;

pub type Degree = u8;

/// Sem coeficiente zero; vazio = 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poly {
    terms: BTreeMap<Degree, Q>,
}

impl Poly {
    pub fn constant(q: Q) -> Poly {
        Poly::default().with(0, q)
    }

    pub fn x() -> Poly {
        Poly::default().with(1, Q::int(1))
    }

    fn with(mut self, degree: Degree, q: Q) -> Poly {
        if q != Q::ZERO {
            self.terms.insert(degree, q);
        }
        self
    }

    /// (grau, coeficiente) em ordem crescente de grau.
    pub fn terms(&self) -> impl DoubleEndedIterator<Item = (Degree, Q)> + '_ {
        self.terms.iter().map(|(&d, &q)| (d, q))
    }

    pub fn coef(&self, degree: Degree) -> Q {
        self.terms.get(&degree).copied().unwrap_or(Q::ZERO)
    }

    /// Maior grau (0 para constantes e para o zero).
    pub fn degree(&self) -> Degree {
        self.terms.keys().next_back().copied().unwrap_or(0)
    }

    pub fn has_boxes(&self) -> bool {
        self.degree() > 0
    }

    /// O número, se não houver caixas.
    pub fn as_constant(&self) -> Option<Q> {
        (!self.has_boxes()).then(|| self.coef(0))
    }

    /// Quantidade de itens (pontos e caixas) da célula simplificada.
    pub fn items(&self) -> u64 {
        self.terms.values().map(|q| q.num.unsigned_abs()).sum()
    }

    pub fn checked_add(&self, o: &Poly) -> Option<Poly> {
        let mut out = self.clone();
        for (d, q) in o.terms() {
            let sum = out.coef(d).checked_add(q)?;
            out.terms.remove(&d);
            out = out.with(d, sum);
        }
        Some(out)
    }

    pub fn neg(&self) -> Poly {
        Poly {
            terms: self.terms.iter().map(|(&d, &q)| (d, -q)).collect(),
        }
    }

    /// Graus acima de 9 aparecem aqui; quem chama confere os limites.
    pub fn checked_mul(&self, o: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (da, qa) in self.terms() {
            for (db, qb) in o.terms() {
                let term = Poly::default().with(da.checked_add(db)?, qa.checked_mul(qb)?);
                out = out.checked_add(&term)?;
            }
        }
        Some(out)
    }

    /// Divide cada coeficiente pelo inteiro `k` ≠ 0; None se algum não for múltiplo.
    pub fn div_exact(&self, k: i64) -> Option<Poly> {
        let mut out = Poly::default();
        for (d, q) in self.terms() {
            if !q.is_integer() || q.num % k != 0 {
                return None;
            }
            out = out.with(d, Q::int(q.num / k));
        }
        Some(out)
    }

    /// Valor com x = n.
    pub fn eval(&self, n: Q) -> Option<Q> {
        let mut acc = Q::ZERO;
        for (d, q) in self.terms().rev() {
            let mut p = q;
            for _ in 0..d {
                p = p.checked_mul(n)?;
            }
            acc = acc.checked_add(p)?;
        }
        Some(acc)
    }
}

impl From<Q> for Poly {
    fn from(q: Q) -> Poly {
        Poly::constant(q)
    }
}

impl PartialEq<Q> for Poly {
    fn eq(&self, q: &Q) -> bool {
        self.as_constant() == Some(*q)
    }
}

/// Expoente em algarismos sobrescritos: 12 → "¹²".
pub fn superscript(n: u64) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string()
        .chars()
        .map(|c| DIGITS[c.to_digit(10).unwrap_or(0) as usize])
        .collect()
}

/// `2x² − 3x + 1`, do maior grau para o menor; coeficiente 1 omitido nas caixas.
impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return write!(f, "0");
        }
        for (i, (d, q)) in self.terms().rev().enumerate() {
            match (i, q.is_negative()) {
                (0, true) => write!(f, "−")?,
                (0, false) => {}
                (_, true) => write!(f, " − ")?,
                (_, false) => write!(f, " + ")?,
            }
            let abs = if q.is_negative() { -q } else { q };
            if d == 0 || abs != Q::int(1) {
                write!(f, "{abs}")?;
            }
            match d {
                0 => {}
                1 => write!(f, "x")?,
                _ => write!(f, "x{}", superscript(u64::from(d)))?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(terms: &[(Degree, i64)]) -> Poly {
        terms
            .iter()
            .fold(Poly::default(), |acc, &(d, c)| acc.with(d, Q::int(c)))
    }

    #[test]
    fn display() {
        assert_eq!(p(&[]).to_string(), "0");
        assert_eq!(p(&[(0, -3)]).to_string(), "−3");
        assert_eq!(p(&[(1, 2), (0, 6)]).to_string(), "2x + 6");
        assert_eq!(p(&[(2, 2), (1, -3), (0, 1)]).to_string(), "2x² − 3x + 1");
        assert_eq!(p(&[(1, -1)]).to_string(), "−x");
        assert_eq!(p(&[(2, -1), (0, -1)]).to_string(), "−x² − 1");
        assert_eq!(p(&[(10, 1)]).to_string(), "x¹⁰");
    }

    #[test]
    fn arithmetic() {
        let x1 = p(&[(1, 1), (0, 1)]);
        let xm1 = p(&[(1, 1), (0, -1)]);
        assert_eq!(x1.checked_mul(&xm1), Some(p(&[(2, 1), (0, -1)])));
        assert_eq!(x1.checked_add(&x1.neg()), Some(Poly::default()));
        assert_eq!(p(&[(1, 2), (0, 6)]).div_exact(2), Some(p(&[(1, 1), (0, 3)])));
        assert_eq!(x1.div_exact(2), None);
        assert_eq!(p(&[(2, 1), (1, -2)]).eval(Q::int(-3)), Some(Q::int(15)));
        assert_eq!(p(&[(2, 1), (1, -1), (0, 3)]).items(), 5);
        assert_eq!(Poly::constant(Q::int(4)), Q::int(4));
        assert!(x1 != Q::int(1));
    }
}
