//! Existence and witness checks (Notes §1.4): a candidate witness for "there is a
//! composite number above a bound", a common multiple of 2, ..., n, and the
//! representations m = qn + r (Exercise 1.4.1.2, uniqueness of the division algorithm).
//!
//! Conventions (plan §0): composite means n > 1 and not prime (Def 1.1.0.7); k | m needs
//! k != 0 (Def 1.1.0.5) and every k >= 2 divides 0. Searches are capped and every
//! function is total: nothing here panics.

/// Largest `n` accepted by [`lcm_upto`] (lcm(1..=40) still fits in `u128`).
pub const MAX_LCM_N: u32 = 40;
/// Largest `|n|` for which [`composite_above`] searches for a divisor.
pub const MAX_CANDIDATE: i64 = 1_000_000_000_000;
/// Largest window half-width `qwin` accepted by [`representations`].
pub const MAX_QWIN: i64 = 1000;

/// Errors of this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExistError {
    /// An input exceeds its cap (or is below its minimum, e.g. `n = 0` for [`lcm_upto`]).
    OutOfRange,
    /// The divisor `n` must be positive (Theorem 1.3.0.1).
    NotPositive,
}

/// Outcome of the "is it composite?" check (Def 1.1.0.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Composite {
    /// `n = divisor * cofactor` with `1 < divisor <= cofactor < n`; `divisor` is the least one.
    Yes { divisor: i64, cofactor: i64 },
    /// `n` is prime.
    Prime,
    /// `n <= 1`: 0, 1 and negative integers are neither prime nor composite.
    Neither,
    /// `n` is too large for the capped search.
    OutOfRange,
}

/// The two checks a candidate `n` has to pass: `n > bound` and `n` composite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateVerdict {
    pub n: i64,
    pub bound: i64,
    /// `n > bound`.
    pub above_bound: bool,
    pub composite: Composite,
}

impl CandidateVerdict {
    /// The candidate is a valid witness: both checks pass.
    pub fn accepted(&self) -> bool {
        self.above_bound && matches!(self.composite, Composite::Yes { .. })
    }
}

/// Check candidate `n` for "there is a composite integer above `bound`".
pub fn composite_above(n: i64, bound: i64) -> CandidateVerdict {
    let composite = if n <= 1 {
        Composite::Neither
    } else if n > MAX_CANDIDATE {
        Composite::OutOfRange
    } else {
        let mut d: i64 = 2;
        let mut found = None;
        while d * d <= n {
            if n % d == 0 {
                found = Some(d);
                break;
            }
            d += 1;
        }
        match found {
            Some(d) => Composite::Yes {
                divisor: d,
                cofactor: n / d,
            },
            None => Composite::Prime,
        }
    };
    CandidateVerdict {
        n,
        bound,
        above_bound: n > bound,
        composite,
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Least positive common multiple of 2, ..., n. For n = 1 the list is empty and the
/// answer is 1. `n = 0` or `n > 40` is `OutOfRange`.
pub fn lcm_upto(n: u32) -> Result<u128, ExistError> {
    if n == 0 || n > MAX_LCM_N {
        return Err(ExistError::OutOfRange);
    }
    let mut l: u128 = 1;
    for k in 2..=u128::from(n) {
        l = l / gcd_u128(l, k) * k;
    }
    Ok(l)
}

/// Least `k` in `[2, n]` that does not divide `m` (`None` if every one does; `m = 0` and
/// `n < 2` give `None`).
pub fn first_non_divisor(m: i128, n: u32) -> Option<u32> {
    if m == 0 {
        return None; // every k divides 0; also avoids scanning a huge range
    }
    (2..=n).find(|&k| m.rem_euclid(i128::from(k)) != 0)
}

/// Pairs `(q, r)` with `m = q*n + r` and `q` in `[-qwin, qwin]`. With `ranged`, only those
/// with `0 <= r < n` (Ex 1.4.1.2: at most one, and exactly one when the true quotient lies
/// in the window); without it, one pair for every `q` in the window (2*qwin + 1 pairs).
pub fn representations(
    m: i64,
    n: i64,
    qwin: i64,
    ranged: bool,
) -> Result<Vec<(i64, i64)>, ExistError> {
    if n <= 0 {
        return Err(ExistError::NotPositive);
    }
    if !(0..=MAX_QWIN).contains(&qwin) {
        return Err(ExistError::OutOfRange);
    }
    let mut out = Vec::new();
    for q in -qwin..=qwin {
        let r = i128::from(m) - i128::from(q) * i128::from(n);
        if ranged && !(0..i128::from(n)).contains(&r) {
            continue;
        }
        let r = i64::try_from(r).map_err(|_| ExistError::OutOfRange)?;
        out.push((q, r));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_composite(n: i64) -> bool {
        n > 1 && (2..n).any(|d| n % d == 0)
    }

    #[test]
    fn composite_matches_brute_force() {
        for n in -50..=2000i64 {
            let v = composite_above(n, 100);
            assert_eq!(v.above_bound, n > 100);
            match v.composite {
                Composite::Yes { divisor, cofactor } => {
                    assert!(naive_composite(n), "{n}");
                    assert!(divisor > 1 && divisor <= cofactor && divisor * cofactor == n);
                    assert!((2..divisor).all(|d| n % d != 0), "least divisor of {n}");
                }
                Composite::Prime => assert!(n > 1 && !naive_composite(n), "{n}"),
                Composite::Neither => assert!(n <= 1),
                Composite::OutOfRange => panic!("{n}"),
            }
        }
    }

    #[test]
    fn composite_edge_cases() {
        assert!(composite_above(102, 100).accepted());
        assert!(!composite_above(101, 100).accepted());
        assert_eq!(composite_above(101, 100).composite, Composite::Prime);
        assert!(!composite_above(100, 100).accepted()); // 100 is composite but not above
        assert_eq!(
            composite_above(100, 100).composite,
            Composite::Yes {
                divisor: 2,
                cofactor: 50
            }
        );
        assert_eq!(composite_above(0, -5).composite, Composite::Neither);
        assert_eq!(composite_above(1, -5).composite, Composite::Neither);
        assert_eq!(
            composite_above(i64::MIN, i64::MIN).composite,
            Composite::Neither
        );
        assert!(!composite_above(i64::MIN, i64::MIN).above_bound);
        assert_eq!(
            composite_above(i64::MAX, 0).composite,
            Composite::OutOfRange
        );
        assert!(composite_above(4, 3).accepted());
        // the cap boundary: 10^12 = 2 * 5*10^11, and the prime 999999999989 is below it
        assert!(composite_above(MAX_CANDIDATE, 0).accepted());
        assert_eq!(
            composite_above(999_999_999_989, 0).composite,
            Composite::Prime
        );
        assert_eq!(
            composite_above(MAX_CANDIDATE + 1, 0).composite,
            Composite::OutOfRange
        );
    }

    #[test]
    fn lcm_matches_brute_force() {
        for n in 1..=12u32 {
            let l = lcm_upto(n).unwrap();
            assert!(l >= 1);
            assert_eq!(first_non_divisor(l as i128, n), None);
            // least: no smaller positive number is a common multiple
            assert!(
                (1..l).all(|m| first_non_divisor(m as i128, n).is_some()),
                "n={n}"
            );
        }
        assert_eq!(lcm_upto(1), Ok(1));
        assert_eq!(lcm_upto(10), Ok(2520));
        assert_eq!(lcm_upto(40), Ok(5_342_931_457_063_200));
        assert_eq!(lcm_upto(0), Err(ExistError::OutOfRange));
        assert_eq!(lcm_upto(41), Err(ExistError::OutOfRange));
        for n in 1..=40 {
            let l = lcm_upto(n).unwrap();
            assert_eq!(first_non_divisor(l as i128, n), None);
        }
    }

    #[test]
    fn non_divisor_cases() {
        assert_eq!(first_non_divisor(0, 40), None); // every k divides 0
        assert_eq!(first_non_divisor(7, 1), None); // [2, 1] is empty
        assert_eq!(first_non_divisor(7, 0), None);
        assert_eq!(first_non_divisor(6, 5), Some(4));
        assert_eq!(first_non_divisor(-6, 5), Some(4));
        assert_eq!(first_non_divisor(1, 5), Some(2));
        assert_eq!(first_non_divisor(i128::MIN, 3), Some(3));
        // non-uniqueness: 0, L, 2L, -L all work
        let l = lcm_upto(8).unwrap() as i128;
        for m in [0, l, 2 * l, -l, 7 * l] {
            assert_eq!(first_non_divisor(m, 8), None);
        }
        for m in -300..=300i128 {
            let naive = (2..=6u32).find(|&k| m % i128::from(k) != 0);
            assert_eq!(first_non_divisor(m, 6), naive);
        }
    }

    #[test]
    fn representations_unique_with_range() {
        for m in -60..=60i64 {
            for n in 1..=9i64 {
                let one = representations(m, n, 70, true).unwrap();
                assert_eq!(one.len(), 1, "m={m} n={n}");
                let (q, r) = one[0];
                assert_eq!(q, m.div_euclid(n));
                assert_eq!(r, m.rem_euclid(n));
                let all = representations(m, n, 3, false).unwrap();
                assert_eq!(all.len(), 7);
                assert!(all.iter().all(|&(q, r)| q * n + r == m));
                // brute force over the same window
                let naive: Vec<_> = (-3..=3)
                    .map(|q| (q, m - q * n))
                    .filter(|&(_, r)| 0 <= r && r < n)
                    .collect();
                assert_eq!(representations(m, n, 3, true).unwrap(), naive);
            }
        }
    }

    #[test]
    fn representations_edges() {
        assert_eq!(representations(0, 5, 0, true).unwrap(), vec![(0, 0)]);
        assert_eq!(representations(7, 1, 10, true).unwrap(), vec![(7, 0)]);
        assert_eq!(representations(-7, 3, 5, true).unwrap(), vec![(-3, 2)]);
        // the true quotient lies outside the window: empty
        assert!(representations(100, 3, 2, true).unwrap().is_empty());
        assert_eq!(representations(5, 0, 1, true), Err(ExistError::NotPositive));
        assert_eq!(
            representations(5, -2, 1, false),
            Err(ExistError::NotPositive)
        );
        assert_eq!(representations(5, 2, -1, true), Err(ExistError::OutOfRange));
        assert_eq!(
            representations(5, 2, MAX_QWIN + 1, true),
            Err(ExistError::OutOfRange)
        );
        assert_eq!(representations(5, 2, MAX_QWIN, false).unwrap().len(), 2001);
        // extremes
        assert_eq!(
            representations(i64::MAX, i64::MAX, 1, true).unwrap(),
            vec![(1, 0)]
        );
        assert!(representations(i64::MIN, i64::MAX, 1, true)
            .unwrap()
            .is_empty());
        assert_eq!(
            representations(i64::MIN, 1, 1, false),
            Err(ExistError::OutOfRange)
        );
    }
}
