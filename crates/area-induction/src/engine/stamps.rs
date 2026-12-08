//! Stamp lab: which earlier case does the strong step use? (Notes §4.2, Prop 4.2.0.5)
//!
//! `n` is representable when `n = a c + b d` with `a, b >= 0`.

use crate::engine::common::{gcd_u128, EngineError, MAX_N};
use std::ops::RangeInclusive;

/// Largest `n` the brute-force search scans (the cap [`MAX_N`] as `u64`).
const MAX_STAMP_N: u64 = MAX_N as u64;

/// Brute force over `b`: returns `(a, b)` with `n = a c + b d`, smallest `b`
/// first, or `None` if `n` is impossible. `c = 0`, `d = 0` is `Invalid`;
/// `n > MAX_N` is `OutOfRange`.
pub fn represent(n: u64, c: u64, d: u64) -> Result<Option<(u64, u64)>, EngineError> {
    if c == 0 || d == 0 {
        return Err(EngineError::Invalid("coin values must be positive"));
    }
    if n > MAX_STAMP_N {
        return Err(EngineError::OutOfRange("n is at most 10000"));
    }
    let max_b = n.checked_div(d).ok_or(EngineError::Invalid("zero coin"))?;
    for b in 0..=max_b {
        let rest = n
            .checked_sub(b.checked_mul(d).ok_or(EngineError::Overflow)?)
            .ok_or(EngineError::Overflow)?;
        if rest.checked_rem(c) == Some(0) {
            let a = rest
                .checked_div(c)
                .ok_or(EngineError::Invalid("zero coin"))?;
            return Ok(Some((a, b)));
        }
    }
    Ok(None)
}

/// Largest value that is not `a c + b d`. Requires `0 < c < d` and
/// `gcd(c, d) = 1` (else `Invalid`); `c = 1` gives `Ok(None)` (nothing is
/// impossible). The search is cross-checked with `c d - c - d`; `c d > MAX_N`
/// is `OutOfRange`.
pub fn largest_impossible(c: u64, d: u64) -> Result<Option<u64>, EngineError> {
    if c == 0 || c >= d {
        return Err(EngineError::Invalid("need 0 < c < d"));
    }
    if gcd_u128(u128::from(c), u128::from(d)) != 1 {
        return Err(EngineError::Invalid(
            "gcd(c, d) must be 1, otherwise infinitely many values are impossible",
        ));
    }
    if c == 1 {
        return Ok(None);
    }
    let cd = c.checked_mul(d).ok_or(EngineError::Overflow)?;
    if cd > MAX_STAMP_N {
        return Err(EngineError::OutOfRange("c * d is at most 10000"));
    }
    let mut found = None;
    for n in 0..=cd {
        if represent(n, c, d)?.is_none() {
            found = Some(n);
        }
    }
    let formula = cd
        .checked_sub(c)
        .and_then(|v| v.checked_sub(d))
        .ok_or(EngineError::Overflow)?;
    if found != Some(formula) {
        return Err(EngineError::Invalid("search disagrees with c d - c - d"));
    }
    Ok(found)
}

/// The base block `F+1 ..= F+d` (`0 ..= d-1` when `c = 1`); same errors as
/// [`largest_impossible`].
pub fn base_block(c: u64, d: u64) -> Result<RangeInclusive<u64>, EngineError> {
    let start = match largest_impossible(c, d)? {
        Some(f) => f.checked_add(1).ok_or(EngineError::Overflow)?,
        None => 0,
    };
    let end = start
        .checked_add(d)
        .and_then(|v| v.checked_sub(1))
        .ok_or(EngineError::Overflow)?;
    Ok(start..=end)
}

/// For `n` beyond the base block, the one earlier case `n - d` the strong
/// step uses (always inside the block or beyond it); `None` inside the block.
pub fn step_source(n: u64, c: u64, d: u64) -> Result<Option<u64>, EngineError> {
    let block = base_block(c, d)?;
    if n <= *block.end() {
        return Ok(None);
    }
    Ok(Some(n.checked_sub(d).ok_or(EngineError::Overflow)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn represent_vs_double_loop() {
        for c in 1u64..=12 {
            for d in 1u64..=12 {
                for n in 0u64..=200 {
                    let mut bf = false;
                    for a in 0..=n {
                        for b in 0..=n {
                            if a * c + b * d == n {
                                bf = true;
                            }
                        }
                    }
                    let got = represent(n, c, d).unwrap();
                    assert_eq!(got.is_some(), bf, "n={n} c={c} d={d}");
                    if let Some((a, b)) = got {
                        assert_eq!(a * c + b * d, n);
                    }
                }
            }
        }
    }

    #[test]
    fn frobenius_formula_vs_brute_force() {
        for c in 1u64..=20 {
            for d in (c + 1)..=20 {
                let g = gcd_u128(c as u128, d as u128);
                let r = largest_impossible(c, d);
                if g != 1 {
                    assert!(matches!(r, Err(EngineError::Invalid(_))));
                    continue;
                }
                let bf = (0..=c * d)
                    .filter(|n| represent(*n, c, d).unwrap().is_none())
                    .max();
                assert_eq!(r.unwrap(), bf);
                if c > 1 {
                    assert_eq!(bf, Some(c * d - c - d));
                }
            }
        }
    }

    #[test]
    fn named_cases() {
        assert_eq!(largest_impossible(4, 5), Ok(Some(11)));
        assert_eq!(base_block(4, 5), Ok(12..=16));
        assert_eq!(largest_impossible(1, 7), Ok(None));
        assert_eq!(base_block(1, 7), Ok(0..=6));
        assert_eq!(represent(0, 4, 5), Ok(Some((0, 0))));
        assert_eq!(represent(11, 4, 5), Ok(None));
        assert_eq!(step_source(23, 4, 5), Ok(Some(18)));
        assert_eq!(step_source(17, 4, 5), Ok(Some(12)));
        assert_eq!(step_source(16, 4, 5), Ok(None));
        assert_eq!(step_source(0, 4, 5), Ok(None));
        assert_eq!(step_source(5, 1, 7), Ok(None));
        assert_eq!(step_source(7, 1, 7), Ok(Some(0)));
    }

    #[test]
    fn step_stays_in_range() {
        for (c, d) in [(2u64, 3u64), (4, 5), (3, 7), (5, 12), (1, 9)] {
            let block = base_block(c, d).unwrap();
            for n in (*block.end() + 1)..=(*block.end() + 60) {
                let src = step_source(n, c, d).unwrap().unwrap();
                assert!(src >= *block.start() && src < n);
                assert!(represent(src, c, d).unwrap().is_some());
            }
        }
    }

    #[test]
    fn errors() {
        for (c, d) in [(0u64, 5u64), (5, 5), (6, 5), (2, 4), (6, 9), (0, 0)] {
            assert!(matches!(
                largest_impossible(c, d),
                Err(EngineError::Invalid(_))
            ));
            assert!(base_block(c, d).is_err());
            assert!(step_source(3, c, d).is_err());
        }
        assert!(matches!(represent(3, 0, 5), Err(EngineError::Invalid(_))));
        assert!(matches!(represent(3, 5, 0), Err(EngineError::Invalid(_))));
    }

    #[test]
    fn caps_and_extremes() {
        assert!(represent(10_000, 3, 7).is_ok());
        assert!(matches!(
            represent(10_001, 3, 7),
            Err(EngineError::OutOfRange(_))
        ));
        assert!(matches!(
            represent(u64::MAX, 3, 7),
            Err(EngineError::OutOfRange(_))
        ));
        assert_eq!(represent(0, u64::MAX, u64::MAX), Ok(Some((0, 0))));
        assert!(matches!(
            largest_impossible(100, 101),
            Err(EngineError::OutOfRange(_))
        )); // c d = 10100 > cap
        assert!(matches!(largest_impossible(99, 100), Ok(Some(_))));
        assert!(matches!(
            largest_impossible(u64::MAX - 1, u64::MAX),
            Err(EngineError::Overflow)
        ));
        assert_eq!(largest_impossible(2, u64::MAX), Err(EngineError::Overflow));
        assert!(step_source(u64::MAX, 4, 5).is_ok());
    }
}
