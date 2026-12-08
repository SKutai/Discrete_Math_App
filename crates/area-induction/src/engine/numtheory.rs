//! Euclid's algorithm and Bézout coefficients (Notes §4.1.1, Corollary 4.1.1.4).
//!
//! The gcd is defined only for nonzero integers and is always positive:
//! `gcd(m, n) = gcd(|m|, |n|)`.

use crate::engine::common::{cmul, csub, EngineError};

/// One division step `a = b q + r` of Euclid's algorithm (`0 <= r < b`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EuclidStep {
    pub a: i128,
    pub b: i128,
    pub q: i128,
    pub r: i128,
}

fn abs_checked(x: i128) -> Result<i128, EngineError> {
    i128::try_from(x.unsigned_abs()).map_err(|_| EngineError::Overflow)
}

fn check_nonzero(m: i128, n: i128) -> Result<(), EngineError> {
    if m == 0 || n == 0 {
        return Err(EngineError::Invalid("the gcd needs nonzero integers"));
    }
    Ok(())
}

/// The division steps of Euclid's algorithm on `|m|, |n|` (larger first); the
/// last remainder of the list is `0` and the `b` of the last step is the gcd.
pub fn euclid_chain(m: i128, n: i128) -> Result<Vec<EuclidStep>, EngineError> {
    check_nonzero(m, n)?;
    let (x, y) = (abs_checked(m)?, abs_checked(n)?);
    let (mut a, mut b) = if x >= y { (x, y) } else { (y, x) };
    let mut out = Vec::new();
    while b != 0 {
        let q = a.checked_div(b).ok_or(EngineError::Overflow)?;
        let r = a.checked_rem(b).ok_or(EngineError::Overflow)?;
        out.push(EuclidStep { a, b, q, r });
        a = b;
        b = r;
    }
    Ok(out)
}

/// `(d, s, t)` with `d = gcd(m, n) > 0` and `d = s m + t n`; zero inputs are `Invalid`.
pub fn ext_gcd(m: i128, n: i128) -> Result<(i128, i128, i128), EngineError> {
    check_nonzero(m, n)?;
    let (mut r0, mut r1) = (abs_checked(m)?, abs_checked(n)?);
    let (mut s0, mut s1) = (1i128, 0i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0.checked_div(r1).ok_or(EngineError::Overflow)?;
        let r2 = csub(r0, cmul(q, r1)?)?;
        let s2 = csub(s0, cmul(q, s1)?)?;
        let t2 = csub(t0, cmul(q, t1)?)?;
        (r0, r1) = (r1, r2);
        (s0, s1) = (s1, s2);
        (t0, t1) = (t1, t2);
    }
    let s = if m < 0 {
        s0.checked_neg().ok_or(EngineError::Overflow)?
    } else {
        s0
    };
    let t = if n < 0 {
        t0.checked_neg().ok_or(EngineError::Overflow)?
    } else {
        t0
    };
    Ok((r0, s, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_gcd(m: i128, n: i128) -> i128 {
        (1..=m.abs().min(n.abs()))
            .rev()
            .find(|k| m % k == 0 && n % k == 0)
            .unwrap()
    }

    #[test]
    fn matches_brute_force_and_bezout_holds() {
        for m in -40i128..=40 {
            for n in -40i128..=40 {
                if m == 0 || n == 0 {
                    continue;
                }
                let (d, s, t) = ext_gcd(m, n).unwrap();
                assert_eq!(d, brute_gcd(m, n), "m={m} n={n}");
                assert_eq!(s * m + t * n, d, "m={m} n={n}");
                let chain = euclid_chain(m, n).unwrap();
                assert_eq!(chain.last().map(|c| c.b), Some(d));
                for c in &chain {
                    assert_eq!(c.a, c.b * c.q + c.r);
                    assert!((0..c.b).contains(&c.r));
                }
            }
        }
    }

    #[test]
    fn named_cases_and_errors() {
        assert_eq!(ext_gcd(12, -18).map(|x| x.0), Ok(6));
        assert_eq!(ext_gcd(7, 7).map(|x| x.0), Ok(7));
        assert!(matches!(ext_gcd(0, 5), Err(EngineError::Invalid(_))));
        assert!(matches!(euclid_chain(5, 0), Err(EngineError::Invalid(_))));
        assert_eq!(ext_gcd(i128::MIN, 3), Err(EngineError::Overflow));
        assert_eq!(euclid_chain(3, i128::MIN), Err(EngineError::Overflow));
        let (d, s, t) = ext_gcd(i128::MAX, i128::MAX - 1).unwrap();
        assert_eq!(d, 1);
        assert_eq!(s * i128::MAX + t * (i128::MAX - 1), 1);
    }
}
