//! Absolute value cases and the triangle inequality (Notes §1.2.1).
//!
//! * Definition 1.1.0.13: |x| = x for x ≥ 0 and −x for x < 0, so |0| = 0.
//! * Proposition 1.2.1.1: |xy| = |x||y|, in three sign cases. Case 1: x, y ≥ 0.
//!   Case 2: x, y < 0. Case 3: one is ≥ 0 and the other < 0 (we read Case 3 as
//!   "x ≥ 0, y < 0", which includes x = 0, and swap when it is the other way).
//! * Theorem 1.2.1.3: |x + y| ≤ |x| + |y|, with equality exactly when x and y
//!   do not have opposite signs (xy ≥ 0); when xy < 0 the gap is 2·min(|x|, |y|).
//!
//! Everything works on exact [`Rat`]s and is total: overflow gives
//! `Err(RatError::Overflow)`.

use super::defs::AbsBranch;
use super::rat::{Rat, RatError};

/// Which branch of the definition applies to `x`, and the value |x|.
pub fn abs_case(x: Rat) -> (AbsBranch, Rat) {
    if x.is_negative() {
        (AbsBranch::Negative, -x)
    } else {
        (AbsBranch::NonNegative, x)
    }
}

/// The sign case of Proposition 1.2.1.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignCase {
    /// Case 1: x ≥ 0 and y ≥ 0.
    BothNonNeg,
    /// Case 2: x < 0 and y < 0.
    BothNeg,
    /// Case 3: exactly one of them is < 0 (the other is ≥ 0, possibly 0).
    /// `swapped` is false for x ≥ 0 > y (the case as stated) and true for
    /// y ≥ 0 > x (reduced to the stated case by swapping x and y).
    Mixed { swapped: bool },
}

/// Both sides of |xy| = |x||y| with the case used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductCase {
    pub case: SignCase,
    pub abs_xy: Rat,
    pub abs_x_times_abs_y: Rat,
}

/// Classify (x, y) as in Proposition 1.2.1.1 and compute |xy| and |x||y|.
/// (Returns `Result`, unlike the plan's bare struct: the product can overflow.)
pub fn product_case(x: Rat, y: Rat) -> Result<ProductCase, RatError> {
    let case = match (x.is_negative(), y.is_negative()) {
        (false, false) => SignCase::BothNonNeg,
        (true, true) => SignCase::BothNeg,
        (false, true) => SignCase::Mixed { swapped: false },
        (true, false) => SignCase::Mixed { swapped: true },
    };
    let abs_xy = x.checked_mul(y)?.abs();
    let abs_x_times_abs_y = x.abs().checked_mul(y.abs())?;
    Ok(ProductCase {
        case,
        abs_xy,
        abs_x_times_abs_y,
    })
}

/// |x + y|, |x| + |y| and their difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub lhs: Rat,
    pub rhs: Rat,
    /// `rhs − lhs`, always ≥ 0 (Theorem 1.2.1.3).
    pub gap: Rat,
    /// `lhs = rhs`, which holds iff xy ≥ 0.
    pub equality: bool,
}

/// Evaluate the triangle inequality for x and y.
pub fn triangle(x: Rat, y: Rat) -> Result<Triangle, RatError> {
    let lhs = x.checked_add(y)?.abs();
    let rhs = x.abs().checked_add(y.abs())?;
    let gap = rhs.checked_sub(lhs)?;
    Ok(Triangle {
        lhs,
        rhs,
        gap,
        equality: gap.is_zero(),
    })
}

/// xy ≥ 0, decided from the signs (no multiplication, so no overflow).
pub fn same_or_zero_sign(x: Rat, y: Rat) -> bool {
    x.is_zero() || y.is_zero() || x.is_negative() == y.is_negative()
}

/// 2·min(|x|, |y|): the gap when x and y have opposite signs (xy < 0).
pub fn strict_gap(x: Rat, y: Rat) -> Result<Rat, RatError> {
    let m = x.abs().min(y.abs());
    m.checked_add(m)
}

/// Lemma 1.2.1.2: x² and |x|² (equal).
pub fn square_lemma(x: Rat) -> Result<(Rat, Rat), RatError> {
    let sq = x.checked_mul(x)?;
    let a = x.abs();
    Ok((sq, a.checked_mul(a)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rat {
        Rat::new(n, d).unwrap()
    }

    fn half_grid() -> Vec<Rat> {
        (-20i128..=20).map(|k| r(k, 2)).collect()
    }

    #[test]
    fn abs_case_branches() {
        assert_eq!(abs_case(Rat::ZERO), (AbsBranch::NonNegative, Rat::ZERO));
        assert_eq!(abs_case(r(3, 2)), (AbsBranch::NonNegative, r(3, 2)));
        assert_eq!(abs_case(r(-3, 2)), (AbsBranch::Negative, r(3, 2)));
        let big = Rat::new(i128::MAX, 1).unwrap();
        assert_eq!(abs_case(-big), (AbsBranch::Negative, big));
    }

    #[test]
    fn grid_triangle_and_product() {
        let g = half_grid();
        for &x in &g {
            for &y in &g {
                let t = triangle(x, y).unwrap();
                // independent computation with integers (k/2 each)
                let (a, b) = (x.num() * 2 / x.den(), y.num() * 2 / y.den());
                assert_eq!(t.lhs, r((a + b).abs(), 2));
                assert_eq!(t.rhs, r(a.abs() + b.abs(), 2));
                assert!(t.lhs <= t.rhs, "x={x} y={y}");
                assert_eq!(t.gap, t.rhs.checked_sub(t.lhs).unwrap());
                let xy = x.checked_mul(y).unwrap();
                let nonneg = xy >= Rat::ZERO;
                assert_eq!(t.equality, nonneg, "x={x} y={y}");
                assert_eq!(same_or_zero_sign(x, y), nonneg);
                if !t.equality {
                    let m = x.abs().min(y.abs());
                    assert_eq!(t.gap, m.checked_add(m).unwrap(), "x={x} y={y}");
                    assert_eq!(t.gap, strict_gap(x, y).unwrap());
                    assert!(t.gap > Rat::ZERO);
                } else {
                    assert_eq!(t.gap, Rat::ZERO);
                }

                let p = product_case(x, y).unwrap();
                assert_eq!(p.abs_xy, p.abs_x_times_abs_y, "x={x} y={y}");
                assert_eq!(p.abs_xy, xy.abs());
                let expected = match (x >= Rat::ZERO, y >= Rat::ZERO) {
                    (true, true) => SignCase::BothNonNeg,
                    (false, false) => SignCase::BothNeg,
                    (true, false) => SignCase::Mixed { swapped: false },
                    (false, true) => SignCase::Mixed { swapped: true },
                };
                assert_eq!(p.case, expected);

                let (s, a2) = square_lemma(x).unwrap();
                assert_eq!(s, a2);
                assert_eq!(s, x.checked_mul(x).unwrap());
            }
        }
    }

    #[test]
    fn specific_examples() {
        let t = triangle(r(2, 1), r(-3, 1)).unwrap();
        assert_eq!(
            (t.lhs, t.rhs, t.gap, t.equality),
            (r(1, 1), r(5, 1), r(4, 1), false)
        );
        let t = triangle(Rat::ZERO, r(-4, 1)).unwrap();
        assert_eq!(
            (t.lhs, t.rhs, t.gap, t.equality),
            (r(4, 1), r(4, 1), Rat::ZERO, true)
        );
        let t = triangle(Rat::ZERO, Rat::ZERO).unwrap();
        assert!(t.equality && t.lhs.is_zero());
        let t = triangle(r(-1, 2), r(-1, 3)).unwrap();
        assert_eq!((t.lhs, t.equality), (r(5, 6), true));
        // x = 0 or y = 0 with the other negative is Mixed (Case 3)
        assert_eq!(
            product_case(Rat::ZERO, r(-4, 1)).unwrap().case,
            SignCase::Mixed { swapped: false }
        );
        assert_eq!(
            product_case(r(-4, 1), Rat::ZERO).unwrap().case,
            SignCase::Mixed { swapped: true }
        );
        assert_eq!(
            product_case(Rat::ZERO, Rat::ZERO).unwrap().case,
            SignCase::BothNonNeg
        );
    }

    #[test]
    fn overflow_is_reported() {
        let big = Rat::new(i128::MAX, 1).unwrap();
        assert_eq!(triangle(big, big), Err(RatError::Overflow));
        assert_eq!(triangle(-big, -big), Err(RatError::Overflow));
        assert_eq!(product_case(big, big), Err(RatError::Overflow));
        assert_eq!(square_lemma(big), Err(RatError::Overflow));
        // opposite signs: x + y is fine but |x| + |y| overflows
        assert_eq!(triangle(big, -big), Err(RatError::Overflow));
        // largest i64 values are fine
        let a = Rat::from_i64(i64::MIN);
        let b = Rat::from_i64(i64::MAX);
        let t = triangle(a, b).unwrap();
        assert_eq!(t.lhs, r(1, 1));
        assert_eq!(t.rhs, r(i128::from(i64::MAX) + (1i128 << 63), 1));
        assert!(!t.equality);
        assert!(product_case(a, a).unwrap().case == SignCase::BothNeg);
    }
}
