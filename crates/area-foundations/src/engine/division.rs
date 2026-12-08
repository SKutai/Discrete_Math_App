//! Division with remainder (Notes §1.3, Theorem 1.3.0.1).
//!
//! The notes state the theorem for a divisor `n > 0`: `m = n·q + r` with
//! `0 <= r < n`. [`divide`] also accepts a negative divisor and then uses the
//! natural extension `0 <= r < |n|` (marked as an extension in the UI).
//!
//! Never use Rust's `/` and `%` here: they truncate toward zero, so
//! `-7 % 3 == -1`, which is not the notes' remainder.

/// Why a division could not be carried out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivError {
    /// The divisor is 0: no remainder can satisfy `0 <= r < |0|`.
    ZeroDivisor,
    /// The quotient does not fit in an `i64` (only `i64::MIN` divided by `-1`).
    Overflow,
}

impl DivError {
    pub fn message(self) -> &'static str {
        match self {
            DivError::ZeroDivisor => {
                "The divisor must not be 0: no remainder r can satisfy 0 ≤ r < |0|."
            }
            DivError::Overflow => "The quotient is too large to represent. Try smaller numbers.",
        }
    }
}

/// Quotient and remainder of `m` divided by `n`: `m = n·q + r`, `0 <= r < |n|`.
pub fn divide(m: i64, n: i64) -> Result<(i64, i64), DivError> {
    if n == 0 {
        return Err(DivError::ZeroDivisor);
    }
    let q = m.checked_div_euclid(n).ok_or(DivError::Overflow)?;
    let r = m.checked_rem_euclid(n).ok_or(DivError::Overflow)?;
    Ok((q, r))
}

/// Checks a proposed pair `(q, r)` against both conditions of the theorem.
/// Returns the list of failed conditions (empty = valid). Exact (i128).
pub fn check_pair(m: i64, n: i64, q: i64, r: i64) -> Vec<&'static str> {
    let mut failed = Vec::new();
    if n == 0 {
        failed.push("the divisor is 0");
        return failed;
    }
    if i128::from(n) * i128::from(q) + i128::from(r) != i128::from(m) {
        failed.push("the identity m = n·q + r fails");
    }
    if r < 0 {
        failed.push("the remainder is negative");
    }
    if i128::from(r) >= i128::from(n).abs() {
        failed.push("the remainder is not smaller than the divisor");
    }
    failed
}

/// The multiples `n·(q + k)` for `k` in `-before..=after`, as `(k, value)`,
/// where `q` is the quotient of `m` by `n`. Exact (i128). Empty on error.
pub fn multiples_near(m: i64, n: i64, before: i64, after: i64) -> Vec<(i64, i128)> {
    let Ok((q, _)) = divide(m, n) else {
        return Vec::new();
    };
    // For n < 0 the multiples n·(q+k) decrease as k grows; step along |n|
    // instead so the picture always runs left to right.
    let step = i128::from(n).abs();
    let base = i128::from(n) * i128::from(q);
    (-before..=after)
        .map(|k| (k, base + i128::from(k) * step))
        .collect()
}

/// `n | m` in the notes' sense (Definition 1.1.0.5): `None` when `n = 0`,
/// because the notation is only used for a non-zero divisor.
pub fn divides(n: i64, m: i64) -> Option<bool> {
    if n == 0 {
        None
    } else {
        Some(i128::from(m).rem_euclid(i128::from(n)) == 0)
    }
}

/// `gcd(|m|, |n|)` for non-zero `m, n` (Corollary 1.3.0.2), `None` if either is 0.
pub fn gcd(m: i64, n: i64) -> Option<u64> {
    if m == 0 || n == 0 {
        return None;
    }
    let (mut a, mut b) = (m.unsigned_abs(), n.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Some(a)
}

/// `(d, s, t)` with `d = gcd(m, n) = s·m + t·n` (extended Euclid), for
/// non-zero `m, n`. Exact (i128).
pub fn bezout(m: i64, n: i64) -> Option<(i128, i128, i128)> {
    if m == 0 || n == 0 {
        return None;
    }
    let (mut r0, mut r1) = (i128::from(m), i128::from(n));
    let (mut s0, mut s1) = (1i128, 0i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0.div_euclid(r1);
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if r0 < 0 {
        (r0, s0, t0) = (-r0, -s0, -t0);
    }
    Some((r0, s0, t0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_and_negative_dividend() {
        assert_eq!(divide(17, 5), Ok((3, 2)));
        assert_eq!(divide(-7, 3), Ok((-3, 2)));
        assert_eq!(divide(-1, 5), Ok((-1, 4)));
        assert_eq!(divide(0, 5), Ok((0, 0)));
        assert_eq!(divide(3, 5), Ok((0, 3)));
        assert_eq!(divide(-15, 5), Ok((-3, 0)));
    }

    #[test]
    fn negative_divisor_extension() {
        assert_eq!(divide(7, -3), Ok((-2, 1)));
        assert_eq!(divide(-7, -3), Ok((3, 2)));
    }

    #[test]
    fn unit_divisor_and_a_equals_plus_minus_b() {
        assert_eq!(divide(42, 1), Ok((42, 0)));
        assert_eq!(divide(-42, 1), Ok((-42, 0)));
        assert_eq!(divide(42, -1), Ok((-42, 0)));
        assert_eq!(divide(9, 9), Ok((1, 0)));
        assert_eq!(divide(-9, 9), Ok((-1, 0)));
        assert_eq!(divide(9, -9), Ok((-1, 0)));
    }

    #[test]
    fn zero_divisor_and_extremes() {
        assert_eq!(divide(5, 0), Err(DivError::ZeroDivisor));
        assert_eq!(divide(0, 0), Err(DivError::ZeroDivisor));
        assert_eq!(divide(i64::MIN, -1), Err(DivError::Overflow));
        assert_eq!(divide(i64::MIN, 1), Ok((i64::MIN, 0)));
        assert_eq!(divide(i64::MAX, i64::MAX), Ok((1, 0)));
        assert_eq!(divide(i64::MIN, i64::MAX), Ok((-2, i64::MAX - 1)));
        assert_eq!(divide(i64::MAX, i64::MIN), Ok((0, i64::MAX)));
        let (q, r) = divide(i64::MIN, 7).unwrap();
        assert!(check_pair(i64::MIN, 7, q, r).is_empty());
        assert!(!DivError::Overflow.message().is_empty());
    }

    #[test]
    fn brute_force_agrees() {
        for m in -60i64..=60 {
            for n in -12i64..=12 {
                if n == 0 {
                    continue;
                }
                // The unique r in 0..|n| with n | (m - r), found by search.
                let r = (0..n.abs()).find(|r| (m - r) % n == 0).unwrap();
                let q = (m - r) / n;
                assert_eq!(divide(m, n), Ok((q, r)), "m={m} n={n}");
                assert!(check_pair(m, n, q, r).is_empty());
            }
        }
    }

    #[test]
    fn check_pair_reports_each_condition() {
        assert!(check_pair(17, 5, 3, 2).is_empty());
        assert_eq!(check_pair(17, 5, 4, -3), vec!["the remainder is negative"]);
        assert_eq!(
            check_pair(17, 5, 2, 7),
            vec!["the remainder is not smaller than the divisor"]
        );
        assert_eq!(
            check_pair(17, 5, 3, 3),
            vec!["the identity m = n·q + r fails"]
        );
        assert_eq!(check_pair(1, 0, 0, 1), vec!["the divisor is 0"]);
    }

    #[test]
    fn multiples_around() {
        assert_eq!(
            multiples_near(17, 5, 1, 2),
            vec![(-1, 10), (0, 15), (1, 20), (2, 25)]
        );
        assert_eq!(multiples_near(-7, -3, 0, 1), vec![(0, -9), (1, -6)]);
        assert!(multiples_near(1, 0, 1, 1).is_empty());
        let big = multiples_near(i64::MAX, 2, 1, 1);
        assert_eq!(big[2].1, i128::from(i64::MAX) + 1);
    }

    #[test]
    fn divides_gcd_bezout() {
        assert_eq!(divides(3, 12), Some(true));
        assert_eq!(divides(-3, 12), Some(true));
        assert_eq!(divides(5, 0), Some(true));
        assert_eq!(divides(4, 6), Some(false));
        assert_eq!(divides(0, 0), None);
        assert_eq!(divides(-1, i64::MIN), Some(true));
        assert_eq!(gcd(75, 30), Some(15));
        assert_eq!(gcd(-4, 6), Some(2));
        assert_eq!(gcd(0, 6), None);
        assert_eq!(gcd(i64::MIN, i64::MIN), Some(1u64 << 63));
        for m in -30i64..=30 {
            for n in -30i64..=30 {
                match bezout(m, n) {
                    None => assert!(m == 0 || n == 0),
                    Some((d, s, t)) => {
                        assert_eq!(d, i128::from(gcd(m, n).unwrap()));
                        assert_eq!(s * i128::from(m) + t * i128::from(n), d);
                    }
                }
            }
        }
        assert_eq!(bezout(75, 30).map(|x| x.0), Some(15));
    }
}
