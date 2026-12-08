//! Division algorithm by well-ordering (Notes §4.1.1, Theorem 4.1.1.3).
//!
//! `S = {m - n x >= 0 : x in Z}`; its least element is the remainder `r`.

use crate::engine::common::{cadd, cmul, EngineError};

/// Largest `count` accepted by [`s_elements`].
pub const MAX_S_ELEMENTS: usize = 30;

/// Checks `n > 0` (the divisor of the division algorithm).
fn check_divisor(n: i128) -> Result<(), EngineError> {
    if n <= 0 {
        return Err(EngineError::Invalid("the divisor n must be positive"));
    }
    Ok(())
}

/// Returns `(q, r)` with `m = n q + r` and `0 <= r < n`; `n <= 0` is `Invalid`.
pub fn div_alg(m: i128, n: i128) -> Result<(i128, i128), EngineError> {
    check_divisor(n)?;
    let q = m.checked_div_euclid(n).ok_or(EngineError::Overflow)?;
    let r = m.checked_rem_euclid(n).ok_or(EngineError::Overflow)?;
    Ok((q, r))
}

/// The `count` smallest elements of `S` as pairs `(x, m - n x)`, ascending
/// from `r` (`x = q, q - 1, ...`). `count > 30` is `OutOfRange`; `n <= 0` is
/// `Invalid`; a value that does not fit `i128` is `Overflow`.
pub fn s_elements(m: i128, n: i128, count: usize) -> Result<Vec<(i128, i128)>, EngineError> {
    check_divisor(n)?;
    if count > MAX_S_ELEMENTS {
        return Err(EngineError::OutOfRange("count is at most 30"));
    }
    let (q, r) = div_alg(m, n)?;
    let mut out = Vec::with_capacity(count);
    let mut x = q;
    let mut v = r;
    for i in 0..count {
        out.push((x, v));
        if i.saturating_add(1) < count {
            x = x.checked_sub(1).ok_or(EngineError::Overflow)?;
            v = cadd(v, n)?;
        }
    }
    Ok(out)
}

/// The witness that `S` is nonempty: `(x, m - n x)` with `x = -|m|`, value `>= 0`.
/// `n <= 0` is `Invalid`; `m = i128::MIN` (no `|m|`) is `Overflow`.
pub fn nonempty_witness(m: i128, n: i128) -> Result<(i128, i128), EngineError> {
    check_divisor(n)?;
    let abs = i128::try_from(m.unsigned_abs()).map_err(|_| EngineError::Overflow)?;
    let x = abs.checked_neg().ok_or(EngineError::Overflow)?;
    let v = m.checked_sub(cmul(n, x)?).ok_or(EngineError::Overflow)?;
    Ok((x, v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_brute_force() {
        for m in -50i128..=50 {
            for n in 1i128..=12 {
                let (q, r) = div_alg(m, n).unwrap();
                let bf = (-200i128..=200)
                    .map(|x| m - n * x)
                    .filter(|v| *v >= 0)
                    .min()
                    .unwrap();
                assert_eq!(r, bf, "m={m} n={n}");
                assert_eq!(m, n * q + r);
                assert!((0..n).contains(&r));
                let (x, v) = nonempty_witness(m, n).unwrap();
                assert_eq!(x, -m.abs());
                assert!(v >= 0);
                assert_eq!(v, m - n * x);
                let s = s_elements(m, n, 5).unwrap();
                assert_eq!(s[0], (q, r));
                for (i, (xx, vv)) in s.iter().enumerate() {
                    assert_eq!(*vv, m - n * *xx);
                    assert_eq!(*vv, r + n * i as i128);
                }
            }
        }
    }

    #[test]
    fn named_cases() {
        assert_eq!(div_alg(-7, 3), Ok((-3, 2)));
        assert_eq!(div_alg(-17, 5), Ok((-4, 3)));
        assert_eq!(div_alg(0, 7), Ok((0, 0)));
        assert_eq!(div_alg(9, 1), Ok((9, 0)));
        assert_eq!(div_alg(-9, 1), Ok((-9, 0)));
        assert_eq!(s_elements(-17, 5, 3), Ok(vec![(-4, 3), (-5, 8), (-6, 13)]));
        assert_eq!(nonempty_witness(-17, 5), Ok((-17, 68)));
        assert_eq!(nonempty_witness(0, 4), Ok((0, 0)));
    }

    #[test]
    fn bad_divisor() {
        for n in [0i128, -1, -5, i128::MIN] {
            assert!(matches!(div_alg(3, n), Err(EngineError::Invalid(_))));
            assert!(matches!(s_elements(3, n, 2), Err(EngineError::Invalid(_))));
            assert!(matches!(
                nonempty_witness(3, n),
                Err(EngineError::Invalid(_))
            ));
        }
    }

    #[test]
    fn counts_and_extremes() {
        assert_eq!(s_elements(5, 3, 0), Ok(vec![]));
        assert_eq!(s_elements(5, 3, 30).map(|v| v.len()), Ok(30));
        assert!(matches!(
            s_elements(5, 3, 31),
            Err(EngineError::OutOfRange(_))
        ));
        assert_eq!(div_alg(i128::MAX, 1), Ok((i128::MAX, 0)));
        assert_eq!(div_alg(i128::MIN, 1), Ok((i128::MIN, 0)));
        assert_eq!(
            div_alg(i128::MIN, i128::MAX).map(|(_, r)| r),
            Ok(i128::MAX - 1)
        );
        assert_eq!(div_alg(i128::MAX, i128::MAX), Ok((1, 0)));
        assert_eq!(nonempty_witness(i128::MIN, 1), Err(EngineError::Overflow));
        assert_eq!(nonempty_witness(i128::MAX, 2), Err(EngineError::Overflow));
        assert_eq!(nonempty_witness(i128::MAX, 1), Err(EngineError::Overflow));
        assert_eq!(s_elements(i128::MAX, i128::MAX, 2).map(|v| v.len()), Ok(2));
        assert!(s_elements(i128::MAX - 1, i128::MAX, 2).is_err());
        assert!(s_elements(i128::MIN, 5, 30).is_ok());
    }
}
