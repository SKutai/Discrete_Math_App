//! Shared error type, exact rationals and cap constants.

use std::cmp::Ordering;
use std::fmt;

/// Largest number of rows `table` and `dominoes` will produce.
pub const MAX_TABLE_ROWS: usize = 41;
/// Largest number of cases `first_failure` will scan.
pub const MAX_SCAN: usize = 1_000;
/// Largest `n` the stepper evaluates (sums are computed term by term).
pub const MAX_N: i64 = 10_000;
/// Largest search cap accepted by `least_element`.
pub const MAX_SEARCH: u64 = 100_000;
/// Longest descending chain `descending_chain` will produce.
pub const MAX_CHAIN: usize = 20;
/// Largest `upto` accepted by `quotient_sequence`.
pub const MAX_SEQ_TERMS: u32 = 200;

/// The one error type of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// An intermediate value does not fit in `i128`.
    Overflow,
    /// An input is outside the range the engine accepts (or a cap was hit).
    OutOfRange(&'static str),
    /// An input is malformed (for example a zero denominator).
    Invalid(&'static str),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Overflow => write!(f, "the number is too large"),
            EngineError::OutOfRange(m) => write!(f, "out of range: {m}"),
            EngineError::Invalid(m) => write!(f, "invalid input: {m}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Checked `a + b`, mapping overflow to [`EngineError::Overflow`].
pub fn cadd(a: i128, b: i128) -> Result<i128, EngineError> {
    a.checked_add(b).ok_or(EngineError::Overflow)
}

/// Checked `a - b`, mapping overflow to [`EngineError::Overflow`].
pub fn csub(a: i128, b: i128) -> Result<i128, EngineError> {
    a.checked_sub(b).ok_or(EngineError::Overflow)
}

/// Checked `a * b`, mapping overflow to [`EngineError::Overflow`].
pub fn cmul(a: i128, b: i128) -> Result<i128, EngineError> {
    a.checked_mul(b).ok_or(EngineError::Overflow)
}

/// Checked truncating `a / b`; a zero divisor is `Invalid`, `MIN / -1` is `Overflow`.
pub fn cdiv(a: i128, b: i128) -> Result<i128, EngineError> {
    if b == 0 {
        return Err(EngineError::Invalid("division by zero"));
    }
    a.checked_div(b).ok_or(EngineError::Overflow)
}

/// `base^exp` in `i128`; a negative exponent is `Invalid`, a too-large result is `Overflow`.
pub fn cpow(base: i128, exp: i64) -> Result<i128, EngineError> {
    let e = u32::try_from(exp).map_err(|_| EngineError::Invalid("negative exponent"))?;
    base.checked_pow(e).ok_or(EngineError::Overflow)
}

/// Greatest common divisor of two unsigned numbers (`gcd(0, 0) = 0`).
pub fn gcd_u128(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let r = a.checked_rem(b).unwrap_or(0);
        a = b;
        b = r;
    }
    a
}

/// Builds a signed value from a sign and a magnitude, accepting `i128::MIN`.
fn signed_from_magnitude(negative: bool, mag: u128) -> Result<i128, EngineError> {
    if !negative {
        return i128::try_from(mag).map_err(|_| EngineError::Overflow);
    }
    if mag == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let m = i128::try_from(mag).map_err(|_| EngineError::Overflow)?;
    m.checked_neg().ok_or(EngineError::Overflow)
}

/// An exact rational number `num/den` with `den > 0` and `gcd(|num|, den) = 1`.
///
/// The fields are private so the invariant cannot be broken; use [`Rat::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    /// Builds `num/den` in lowest terms. A zero denominator is `Invalid`;
    /// a result whose reduced form does not fit `i128` is `Overflow`.
    pub fn new(num: i128, den: i128) -> Result<Rat, EngineError> {
        if den == 0 {
            return Err(EngineError::Invalid("denominator is zero"));
        }
        let negative = num != 0 && ((num < 0) != (den < 0));
        let n_abs = num.unsigned_abs();
        let d_abs = den.unsigned_abs();
        let g = gcd_u128(n_abs, d_abs);
        let n_red = n_abs
            .checked_div(g)
            .ok_or(EngineError::Invalid("zero gcd"))?;
        let d_red = d_abs
            .checked_div(g)
            .ok_or(EngineError::Invalid("zero gcd"))?;
        let den = i128::try_from(d_red).map_err(|_| EngineError::Overflow)?;
        let num = signed_from_magnitude(negative, n_red)?;
        Ok(Rat { num, den })
    }

    /// The integer `n` as a rational (`n/1`).
    pub fn from_int(n: i128) -> Rat {
        Rat { num: n, den: 1 }
    }

    /// The numerator (carries the sign).
    pub fn num(&self) -> i128 {
        self.num
    }

    /// The denominator (always positive).
    pub fn den(&self) -> i128 {
        self.den
    }

    /// `true` when the denominator is 1.
    pub fn is_integer(&self) -> bool {
        self.den == 1
    }

    /// The value as an integer, or `None` when it is not one.
    pub fn as_integer(&self) -> Option<i128> {
        if self.den == 1 {
            Some(self.num)
        } else {
            None
        }
    }

    /// Exact `-self`; `Overflow` only for numerator `i128::MIN`.
    pub fn checked_neg(&self) -> Result<Rat, EngineError> {
        let num = self.num.checked_neg().ok_or(EngineError::Overflow)?;
        Ok(Rat { num, den: self.den })
    }

    /// Exact `self + other`.
    pub fn checked_add(&self, other: &Rat) -> Result<Rat, EngineError> {
        let g = gcd_u128(self.den.unsigned_abs(), other.den.unsigned_abs());
        let g = i128::try_from(g).map_err(|_| EngineError::Overflow)?;
        let b_part = cdiv(self.den, g)?;
        let d_part = cdiv(other.den, g)?;
        let left = cmul(self.num, d_part)?;
        let right = cmul(other.num, b_part)?;
        let num = cadd(left, right)?;
        let den = cmul(self.den, d_part)?;
        Rat::new(num, den)
    }

    /// Exact `self - other`.
    pub fn checked_sub(&self, other: &Rat) -> Result<Rat, EngineError> {
        self.checked_add(&other.checked_neg()?)
    }

    /// Exact `self * other`.
    pub fn checked_mul(&self, other: &Rat) -> Result<Rat, EngineError> {
        let g1 = gcd_u128(self.num.unsigned_abs(), other.den.unsigned_abs());
        let g2 = gcd_u128(other.num.unsigned_abs(), self.den.unsigned_abs());
        let g1 = i128::try_from(g1).map_err(|_| EngineError::Overflow)?;
        let g2 = i128::try_from(g2).map_err(|_| EngineError::Overflow)?;
        let num = cmul(cdiv(self.num, g1)?, cdiv(other.num, g2)?)?;
        let den = cmul(cdiv(self.den, g2)?, cdiv(other.den, g1)?)?;
        Rat::new(num, den)
    }

    /// Exact `self / other`; dividing by zero is `Invalid`.
    pub fn checked_div(&self, other: &Rat) -> Result<Rat, EngineError> {
        if other.num == 0 {
            return Err(EngineError::Invalid("division by zero"));
        }
        let inverse = Rat::new(other.den, other.num)?;
        self.checked_mul(&inverse)
    }

    /// Exact comparison; `Overflow` when the cross products do not fit.
    pub fn compare(&self, other: &Rat) -> Result<Ordering, EngineError> {
        let left = cmul(self.num, other.den)?;
        let right = cmul(other.num, self.den)?;
        Ok(left.cmp(&right))
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rat {
        Rat::new(n, d).unwrap()
    }

    #[test]
    fn new_reduces_and_normalises_sign() {
        let x = r(6, -8);
        assert_eq!((x.num(), x.den()), (-3, 4));
        let z = r(0, -5);
        assert_eq!((z.num(), z.den()), (0, 1));
        assert_eq!(r(-4, -2), Rat::from_int(2));
        assert!(r(7, 1).is_integer());
        assert!(!r(7, 2).is_integer());
        assert_eq!(r(9, 3).as_integer(), Some(3));
        assert_eq!(r(1, 3).as_integer(), None);
    }

    #[test]
    fn new_rejects_zero_denominator() {
        assert!(matches!(Rat::new(1, 0), Err(EngineError::Invalid(_))));
        assert!(matches!(Rat::new(0, 0), Err(EngineError::Invalid(_))));
        assert!(matches!(
            Rat::new(i128::MIN, 0),
            Err(EngineError::Invalid(_))
        ));
    }

    #[test]
    fn new_handles_extreme_values() {
        assert_eq!(Rat::new(i128::MIN, i128::MIN).unwrap(), Rat::from_int(1));
        assert_eq!(Rat::new(i128::MIN, 1).unwrap().num(), i128::MIN);
        assert_eq!(Rat::new(i128::MAX, i128::MAX).unwrap(), Rat::from_int(1));
        // den would be +2^127 after normalising the sign: does not fit.
        assert_eq!(Rat::new(1, i128::MIN), Err(EngineError::Overflow));
        assert_eq!(Rat::new(i128::MIN, -1), Err(EngineError::Overflow));
        let half = Rat::new(i128::MIN, i128::MIN.checked_add(2).unwrap()).unwrap();
        assert!(half.den() > 0);
        assert_eq!(Rat::new(i128::MIN, 2).unwrap().num(), i128::MIN / 2);
    }

    #[test]
    fn arithmetic_exact_values() {
        assert_eq!(r(1, 2).checked_add(&r(1, 3)).unwrap(), r(5, 6));
        assert_eq!(r(1, 2).checked_sub(&r(1, 2)).unwrap(), Rat::from_int(0));
        assert_eq!(r(2, 3).checked_mul(&r(3, 4)).unwrap(), r(1, 2));
        assert_eq!(r(2, 3).checked_div(&r(4, 9)).unwrap(), r(3, 2));
        assert_eq!(r(1, 2).checked_div(&r(-1, 4)).unwrap(), Rat::from_int(-2));
        assert_eq!(r(3, 5).checked_neg().unwrap(), r(-3, 5));
    }

    #[test]
    fn division_by_zero_and_overflow_are_errors() {
        assert!(matches!(
            r(1, 2).checked_div(&Rat::from_int(0)),
            Err(EngineError::Invalid(_))
        ));
        let big = Rat::from_int(i128::MAX);
        assert_eq!(
            big.checked_add(&Rat::from_int(1)),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            big.checked_mul(&Rat::from_int(2)),
            Err(EngineError::Overflow)
        );
        let min = Rat::from_int(i128::MIN);
        assert_eq!(min.checked_neg(), Err(EngineError::Overflow));
        assert_eq!(
            min.checked_sub(&Rat::from_int(1)),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            Rat::from_int(i128::MAX).compare(&r(1, 2)),
            Err(EngineError::Overflow)
        );
    }

    #[test]
    fn mul_cross_reduces_to_avoid_false_overflow() {
        let a = r(i128::MAX, 3);
        let b = r(3, i128::MAX);
        assert_eq!(a.checked_mul(&b).unwrap(), Rat::from_int(1));
    }

    #[test]
    fn compare_matches_cross_multiplication() {
        assert_eq!(r(1, 3).compare(&r(1, 2)).unwrap(), Ordering::Less);
        assert_eq!(r(2, 4).compare(&r(1, 2)).unwrap(), Ordering::Equal);
        assert_eq!(r(-1, 2).compare(&r(-1, 3)).unwrap(), Ordering::Less);
        assert_eq!(r(5, 1).compare(&r(-5, 1)).unwrap(), Ordering::Greater);
    }

    #[test]
    fn brute_force_add_mul_against_i128_fractions() {
        for a in -6i128..=6 {
            for b in 1i128..=6 {
                for c in -6i128..=6 {
                    for d in 1i128..=6 {
                        let x = r(a, b);
                        let y = r(c, d);
                        let sum = x.checked_add(&y).unwrap();
                        assert_eq!(sum, r(a * d + c * b, b * d));
                        let prod = x.checked_mul(&y).unwrap();
                        assert_eq!(prod, r(a * c, b * d));
                        let ord = x.compare(&y).unwrap();
                        assert_eq!(ord, (a * d).cmp(&(c * b)));
                    }
                }
            }
        }
    }

    #[test]
    fn helpers_checked() {
        assert_eq!(cadd(i128::MAX, 1), Err(EngineError::Overflow));
        assert_eq!(csub(i128::MIN, 1), Err(EngineError::Overflow));
        assert_eq!(cmul(i128::MIN, -1), Err(EngineError::Overflow));
        assert_eq!(cdiv(i128::MIN, -1), Err(EngineError::Overflow));
        assert!(matches!(cdiv(1, 0), Err(EngineError::Invalid(_))));
        assert_eq!(cpow(2, 126).unwrap(), 1i128 << 126);
        assert_eq!(cpow(2, 127), Err(EngineError::Overflow));
        assert!(matches!(cpow(2, -1), Err(EngineError::Invalid(_))));
        assert_eq!(cpow(0, 0).unwrap(), 1);
        assert_eq!(gcd_u128(0, 0), 0);
        assert_eq!(gcd_u128(12, 18), 6);
        assert_eq!(gcd_u128(0, 7), 7);
    }

    #[test]
    fn display_and_error_messages() {
        assert_eq!(r(3, 4).to_string(), "3/4");
        assert_eq!(r(-6, 3).to_string(), "-2");
        assert!(!EngineError::Overflow.to_string().is_empty());
        assert!(EngineError::OutOfRange("x").to_string().contains('x'));
        assert!(EngineError::Invalid("y").to_string().contains('y'));
    }
}
