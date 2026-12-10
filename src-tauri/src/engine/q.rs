use std::fmt;
use std::ops::Neg;

/// Racional normalizado: den > 0 e mdc(|num|, den) = 1. Na v1, den == 1 sempre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q {
    pub num: i64,
    pub den: u64,
}

impl Q {
    pub const ZERO: Q = Q { num: 0, den: 1 };

    pub fn int(n: i64) -> Q {
        Q { num: n, den: 1 }
    }

    /// `num/den` normalizada; `den` > 0.
    pub fn new(num: i64, den: u64) -> Q {
        Q::normalized(i128::from(num), i128::from(den)).expect("cabe em i64")
    }

    pub fn is_integer(self) -> bool {
        self.den == 1
    }

    pub fn is_negative(self) -> bool {
        self.num < 0
    }

    pub fn checked_add(self, o: Q) -> Option<Q> {
        let num = i128::from(self.num)
            .checked_mul(i128::from(o.den))?
            .checked_add(i128::from(o.num).checked_mul(i128::from(self.den))?)?;
        Q::normalized(num, i128::from(self.den).checked_mul(i128::from(o.den))?)
    }

    pub fn checked_sub(self, o: Q) -> Option<Q> {
        self.checked_add(-o)
    }

    pub fn checked_mul(self, o: Q) -> Option<Q> {
        Q::normalized(
            i128::from(self.num).checked_mul(i128::from(o.num))?,
            i128::from(self.den).checked_mul(i128::from(o.den))?,
        )
    }

    /// Divisão euclidiana de inteiros com divisor > 0: self = b·q + r, 0 ≤ r < b.
    pub fn div_euclid_int(self, b: Q) -> (Q, Q) {
        (
            Q::int(self.num.div_euclid(b.num)),
            Q::int(self.num.rem_euclid(b.num)),
        )
    }

    /// `den` > 0.
    fn normalized(num: i128, den: i128) -> Option<Q> {
        let g = gcd(num.unsigned_abs(), den.unsigned_abs()) as i128;
        Some(Q {
            num: i64::try_from(num / g).ok()?,
            den: u64::try_from(den / g).ok()?,
        })
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Neg for Q {
    type Output = Q;
    fn neg(self) -> Q {
        Q {
            num: -self.num,
            den: self.den,
        }
    }
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.num < 0 {
            write!(f, "−")?;
        }
        write!(f, "{}", self.num.unsigned_abs())?;
        if self.den != 1 {
            write!(f, "/{}", self.den)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_normalizes() {
        let half = Q { num: 1, den: 2 };
        assert_eq!(half.checked_add(half), Some(Q::int(1)));
        assert_eq!(Q::int(3).checked_sub(Q::int(5)), Some(Q::int(-2)));
        assert_eq!(Q::int(-2).checked_mul(Q::int(-3)), Some(Q::int(6)));
        assert_eq!(Q::int(7).div_euclid_int(Q::int(2)), (Q::int(3), Q::int(1)));
    }

    #[test]
    fn display_uses_true_minus() {
        assert_eq!(Q::int(-3).to_string(), "−3");
        assert_eq!(Q::int(0).to_string(), "0");
    }
}
