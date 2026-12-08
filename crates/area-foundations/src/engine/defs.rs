//! Definitions of Notes §1.1: order, divides, parity, prime/composite, gcd, |x|.
//!
//! Conventions (Notes §1.1): 0 is a natural number (Def 1.1.0.3); `b | a`
//! needs `b != 0` (Def 1.1.0.5); primes are integers p > 1 (Def 1.1.0.6);
//! composite means n > 1 and not prime (Def 1.1.0.7); gcd is taken here for
//! positive arguments (Def 1.1.0.11). Every search is capped and every function
//! is total: nothing here panics.

/// Largest `|n|` accepted by [`positive_divisors`] and [`classify`].
pub const MAX_DIVISOR_INPUT: u64 = 1_000_000_000_000;
/// Largest argument accepted by [`gcd_by_def`].
pub const MAX_GCD_INPUT: u64 = 10_000_000;

/// Errors of the searching functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefsError {
    /// The input is 0 where a nonzero integer is required.
    Zero,
    /// The input is not positive where a positive integer is required.
    NotPositive,
    /// The input exceeds the search cap.
    OutOfRange,
}

/// Certificate for `a >= b` and `a > b` (Def 1.1.0.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderCert {
    /// `a - b`, computed exactly.
    pub diff: i128,
    /// `a >= b` iff `a - b` is in the naturals (0 included).
    pub ge: bool,
    /// `a > b` iff `a >= b` and `a - b != 0`.
    pub gt: bool,
}

/// `a >= b` and `a > b` by the definition.
pub fn order(a: i64, b: i64) -> OrderCert {
    let diff = i128::from(a) - i128::from(b);
    OrderCert {
        diff,
        ge: diff >= 0,
        gt: diff >= 1,
    }
}

/// Outcome of asking whether `b | a` (Def 1.1.0.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Divides {
    /// `b = 0`: the statement is not defined, so it is neither true nor false.
    Undefined,
    /// `a = b * n`.
    Yes { n: i128 },
    /// No integer `n` works: `below < a < above` are consecutive multiples of `b`.
    No { below: i128, above: i128 },
}

/// Does `b` divide `a`? Negative values are allowed; `b = 0` is `Undefined`.
pub fn divides(b: i64, a: i64) -> Divides {
    if b == 0 {
        return Divides::Undefined;
    }
    let bb = i128::from(b);
    let aa = i128::from(a);
    if aa % bb == 0 {
        return Divides::Yes { n: aa / bb };
    }
    let m = bb.abs();
    let q = aa.div_euclid(m);
    Divides::No {
        below: q * m,
        above: (q + 1) * m,
    }
}

/// Parity witnesses (Defs 1.1.0.9-10, Prop 1.2.0.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parity {
    /// `n = 2k`.
    Even { k: i128 },
    /// `n = 2k + 1` and also `n = 2l - 1`.
    Odd { k: i128, l: i128 },
}

/// Even or odd, with witnesses (0 is even; negatives work).
pub fn parity(n: i64) -> Parity {
    let nn = i128::from(n);
    let k = nn.div_euclid(2);
    if nn.rem_euclid(2) == 0 {
        Parity::Even { k }
    } else {
        Parity::Odd { k, l: k + 1 }
    }
}

/// Ascending positive divisors of `|n|`, found in pairs up to the square root.
pub fn positive_divisors(n: i64) -> Result<Vec<u64>, DefsError> {
    if n == 0 {
        return Err(DefsError::Zero);
    }
    let m = n.unsigned_abs();
    if m > MAX_DIVISOR_INPUT {
        return Err(DefsError::OutOfRange);
    }
    let mut small = Vec::new();
    let mut large = Vec::new();
    let mut d: u64 = 1;
    while d * d <= m {
        if m.is_multiple_of(d) {
            small.push(d);
            if d != m / d {
                large.push(m / d);
            }
        }
        d += 1;
    }
    large.reverse();
    small.extend(large);
    Ok(small)
}

/// Why an integer is neither prime nor composite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeitherReason {
    /// n < 0.
    Negative,
    /// n = 0.
    Zero,
    /// n = 1.
    One,
}

/// Prime, composite or neither (Defs 1.1.0.6-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primality {
    /// n <= 1: the definitions both require n > 1.
    Neither {
        reason: NeitherReason,
    },
    Prime,
    /// `n = a * b` with `a` the least divisor above 1, and `1 < a <= b < n`.
    Composite {
        a: u64,
        b: u64,
    },
    /// `n` exceeds the search cap [`MAX_DIVISOR_INPUT`].
    TooLarge,
}

/// Classify `n`. Integers `<= 1` are neither (no search needed, whatever their size).
pub fn classify(n: i64) -> Primality {
    if n < 0 {
        return Primality::Neither {
            reason: NeitherReason::Negative,
        };
    }
    if n == 0 {
        return Primality::Neither {
            reason: NeitherReason::Zero,
        };
    }
    if n == 1 {
        return Primality::Neither {
            reason: NeitherReason::One,
        };
    }
    let m = n.unsigned_abs();
    if m > MAX_DIVISOR_INPUT {
        return Primality::TooLarge;
    }
    let mut a: u64 = 2;
    while a * a <= m {
        if m.is_multiple_of(a) {
            return Primality::Composite { a, b: m / a };
        }
        a += 1;
    }
    Primality::Prime
}

/// Certificate for gcd by definition (Def 1.1.0.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GcdCert {
    /// All positive common divisors, ascending.
    pub common: Vec<u64>,
    /// The largest of them.
    pub d: u64,
}

/// gcd of two positive integers, by listing common divisors.
pub fn gcd_by_def(m: i64, n: i64) -> Result<GcdCert, DefsError> {
    if m <= 0 || n <= 0 {
        return Err(DefsError::NotPositive);
    }
    let (m, n) = (m.unsigned_abs(), n.unsigned_abs());
    if m > MAX_GCD_INPUT || n > MAX_GCD_INPUT {
        return Err(DefsError::OutOfRange);
    }
    let common: Vec<u64> = (1..=m.min(n))
        .filter(|d| m % d == 0 && n % d == 0)
        .collect();
    // 1 always divides both, so `common` is nonempty.
    let d = common.last().copied().unwrap_or(1);
    Ok(GcdCert { common, d })
}

/// Which branch of the piecewise definition of `|x|` applies (Def 1.1.0.13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbsBranch {
    /// x >= 0 (including 0): |x| = x.
    NonNegative,
    /// x < 0: |x| = -x.
    Negative,
}

/// `|x|` with the branch used.
pub fn abs_piecewise(x: i64) -> (AbsBranch, i128) {
    let v = i128::from(x);
    if v >= 0 {
        (AbsBranch::NonNegative, v)
    } else {
        (AbsBranch::Negative, -v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_basics() {
        assert_eq!(
            order(9, 2),
            OrderCert {
                diff: 7,
                ge: true,
                gt: true
            }
        );
        assert_eq!(
            order(3, 8),
            OrderCert {
                diff: -5,
                ge: false,
                gt: false
            }
        );
        assert_eq!(
            order(4, 4),
            OrderCert {
                diff: 0,
                ge: true,
                gt: false
            }
        );
        assert!(order(0, 0).ge);
        assert!(order(-3, -5).gt);
    }

    #[test]
    fn order_extremes() {
        let c = order(i64::MIN, i64::MAX);
        assert_eq!(c.diff, i128::from(i64::MIN) - i128::from(i64::MAX));
        assert!(!c.ge && !c.gt);
        let c = order(i64::MAX, i64::MIN);
        assert_eq!(c.diff, (1i128 << 64) - 1);
        assert!(c.ge && c.gt);
        assert!(order(i64::MIN, i64::MIN).ge);
    }

    #[test]
    fn divides_edge_cases() {
        for a in -5..=5 {
            assert_eq!(divides(0, a), Divides::Undefined);
        }
        assert_eq!(divides(-4, 0), Divides::Yes { n: 0 });
        assert_eq!(divides(-3, 12), Divides::Yes { n: -4 });
        assert_eq!(divides(1, -7), Divides::Yes { n: -7 });
        assert_eq!(
            divides(4, 10),
            Divides::No {
                below: 8,
                above: 12
            }
        );
        assert_eq!(
            divides(-4, 10),
            Divides::No {
                below: 8,
                above: 12
            }
        );
        assert_eq!(
            divides(4, -10),
            Divides::No {
                below: -12,
                above: -8
            }
        );
        assert_eq!(divides(i64::MIN, i64::MIN), Divides::Yes { n: 1 });
        assert_eq!(
            divides(-1, i64::MIN),
            Divides::Yes {
                n: -(i64::MIN as i128)
            }
        );
        assert_eq!(
            divides(i64::MAX, i64::MIN),
            Divides::No {
                below: -2 * i128::from(i64::MAX),
                above: -i128::from(i64::MAX),
            }
        );
    }

    #[test]
    fn divides_matches_naive() {
        for b in -30i64..=30 {
            for a in -30i64..=30 {
                let got = divides(b, a);
                if b == 0 {
                    assert_eq!(got, Divides::Undefined);
                    continue;
                }
                let naive = (-70i128..=70).find(|n| i128::from(b) * n == i128::from(a));
                match (got, naive) {
                    (Divides::Yes { n }, Some(m)) => assert_eq!(n, m, "b={b} a={a}"),
                    (Divides::No { below, above }, None) => {
                        let m = i128::from(b).abs();
                        assert!(below < i128::from(a) && i128::from(a) < above);
                        assert_eq!(above - below, m);
                        assert_eq!(below % m, 0);
                    }
                    other => panic!("b={b} a={a}: {other:?}"),
                }
            }
        }
    }

    #[test]
    fn parity_cases() {
        assert_eq!(parity(0), Parity::Even { k: 0 });
        assert_eq!(parity(-7), Parity::Odd { k: -4, l: -3 });
        assert_eq!(parity(-8), Parity::Even { k: -4 });
        assert_eq!(parity(1), Parity::Odd { k: 0, l: 1 });
        assert_eq!(
            parity(i64::MIN),
            Parity::Even {
                k: i128::from(i64::MIN) / 2
            }
        );
        assert_eq!(
            parity(i64::MAX),
            Parity::Odd {
                k: i128::from(i64::MAX) / 2,
                l: i128::from(i64::MAX) / 2 + 1,
            }
        );
        for n in -200i64..=200 {
            match parity(n) {
                Parity::Even { k } => assert_eq!(2 * k, i128::from(n)),
                Parity::Odd { k, l } => {
                    assert_eq!(2 * k + 1, i128::from(n));
                    assert_eq!(2 * l - 1, i128::from(n));
                }
            }
        }
    }

    fn naive_divisors(n: i64) -> Vec<u64> {
        let m = n.unsigned_abs();
        (1..=m).filter(|d| m.is_multiple_of(*d)).collect()
    }

    #[test]
    fn positive_divisors_matches_naive() {
        for n in -300i64..=300 {
            if n == 0 {
                assert_eq!(positive_divisors(0), Err(DefsError::Zero));
            } else {
                assert_eq!(positive_divisors(n), Ok(naive_divisors(n)), "n={n}");
            }
        }
        assert_eq!(positive_divisors(1), Ok(vec![1]));
        assert_eq!(
            positive_divisors(-36),
            Ok(vec![1, 2, 3, 4, 6, 9, 12, 18, 36])
        );
    }

    #[test]
    fn positive_divisors_cap() {
        let cap = MAX_DIVISOR_INPUT as i64;
        let d = positive_divisors(cap).map(|v| v.len());
        assert_eq!(d, Ok(169)); // 10^12 = 2^12 * 5^12, 13 * 13 divisors
        assert_eq!(positive_divisors(-cap).map(|v| v.len()), Ok(169));
        assert_eq!(positive_divisors(cap + 1), Err(DefsError::OutOfRange));
        assert_eq!(positive_divisors(-cap - 1), Err(DefsError::OutOfRange));
        assert_eq!(positive_divisors(i64::MAX), Err(DefsError::OutOfRange));
        assert_eq!(positive_divisors(i64::MIN), Err(DefsError::OutOfRange));
    }

    fn naive_class(n: i64) -> Primality {
        if n <= 1 {
            let reason = match n {
                1 => NeitherReason::One,
                0 => NeitherReason::Zero,
                _ => NeitherReason::Negative,
            };
            return Primality::Neither { reason };
        }
        match (2..n).find(|d| n % d == 0) {
            Some(a) => Primality::Composite {
                a: a as u64,
                b: (n / a) as u64,
            },
            None => Primality::Prime,
        }
    }

    #[test]
    fn classify_matches_naive() {
        for n in -20i64..=3000 {
            assert_eq!(classify(n), naive_class(n), "n={n}");
        }
        assert_eq!(classify(91), Primality::Composite { a: 7, b: 13 });
        assert_eq!(classify(4), Primality::Composite { a: 2, b: 2 });
        assert_eq!(classify(2), Primality::Prime);
    }

    #[test]
    fn classify_large() {
        assert_eq!(
            classify(i64::MIN),
            Primality::Neither {
                reason: NeitherReason::Negative
            }
        );
        let cap = MAX_DIVISOR_INPUT as i64;
        assert_eq!(classify(cap + 1), Primality::TooLarge);
        assert_eq!(classify(i64::MAX), Primality::TooLarge);
        assert_eq!(
            classify(cap),
            Primality::Composite {
                a: 2,
                b: (cap / 2) as u64
            }
        );
        // a prime and a composite just below the cap, confirmed by a naive loop
        let p = (2..cap).rev().find(|&n| {
            let mut d = 2;
            while d * d <= n {
                if n % d == 0 {
                    return false;
                }
                d += 1;
            }
            true
        });
        let p = p.expect("a prime exists below the cap");
        assert!(p > cap - 1000);
        assert_eq!(classify(p), Primality::Prime);
        let c = p - 1; // even, hence composite
        assert_eq!(
            classify(c),
            Primality::Composite {
                a: 2,
                b: (c / 2) as u64
            }
        );
        // a large composite with a large least factor: product of two primes near 10^6
        let q = 999_983i64; // largest prime below 10^6
        assert_eq!(
            classify(q * q),
            Primality::Composite {
                a: q as u64,
                b: q as u64
            }
        );
    }

    fn euclid(a: u64, b: u64) -> u64 {
        if b == 0 {
            a
        } else {
            euclid(b, a % b)
        }
    }

    #[test]
    fn gcd_matches_euclid() {
        for m in 1i64..=80 {
            for n in 1i64..=80 {
                let c = gcd_by_def(m, n).expect("positive input");
                assert_eq!(c.d, euclid(m as u64, n as u64), "m={m} n={n}");
                assert_eq!(c.common.last(), Some(&c.d));
                assert!(c
                    .common
                    .iter()
                    .all(|d| (m as u64).is_multiple_of(*d) && (n as u64).is_multiple_of(*d)));
            }
        }
        assert_eq!(gcd_by_def(84, 36).map(|c| c.d), Ok(12));
        assert_eq!(gcd_by_def(1, 1).map(|c| c.common), Ok(vec![1]));
    }

    #[test]
    fn gcd_errors_and_cap() {
        assert_eq!(gcd_by_def(0, 5), Err(DefsError::NotPositive));
        assert_eq!(gcd_by_def(5, 0), Err(DefsError::NotPositive));
        assert_eq!(gcd_by_def(-4, 6), Err(DefsError::NotPositive));
        assert_eq!(gcd_by_def(i64::MIN, 6), Err(DefsError::NotPositive));
        let cap = MAX_GCD_INPUT as i64;
        assert!(gcd_by_def(cap, 1).is_ok());
        assert_eq!(gcd_by_def(cap + 1, 1), Err(DefsError::OutOfRange));
        assert_eq!(gcd_by_def(1, i64::MAX), Err(DefsError::OutOfRange));
    }

    #[test]
    fn abs_cases() {
        assert_eq!(abs_piecewise(0), (AbsBranch::NonNegative, 0));
        assert_eq!(abs_piecewise(5), (AbsBranch::NonNegative, 5));
        assert_eq!(abs_piecewise(-5), (AbsBranch::Negative, 5));
        assert_eq!(abs_piecewise(i64::MIN), (AbsBranch::Negative, 1i128 << 63));
        assert_eq!(
            abs_piecewise(i64::MAX),
            (AbsBranch::NonNegative, i128::from(i64::MAX))
        );
    }
}
