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
    /// A size parameter is past its cap (see [`MAX_AROUND`]).
    OutOfRange,
}

impl DivError {
    pub fn message(self) -> &'static str {
        match self {
            DivError::ZeroDivisor => {
                "The divisor must not be 0: no remainder r can satisfy 0 ≤ r < |0|."
            }
            DivError::Overflow => "The quotient is too large to represent. Try smaller numbers.",
            DivError::OutOfRange => "That many multiples is more than the lab shows.",
        }
    }
}

/// Largest `k` accepted by [`multiples_around`].
pub const MAX_AROUND: u8 = 5;

/// Quotient and remainder of a division, with a marker for the extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivResult {
    pub q: i64,
    pub r: i64,
    /// `true` when `n < 0`: the notes only state the theorem for `n > 0`.
    pub beyond_notes: bool,
}

/// Which conditions of the theorem a proposed pair `(q, r)` satisfies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairCheck {
    /// `m = n·q + r`.
    pub identity: bool,
    /// `0 <= r`.
    pub r_nonneg: bool,
    /// `r < n` for `n > 0`; `r < |n|` for `n < 0` (extension); false for `n = 0`.
    pub r_below_n: bool,
}

impl PairCheck {
    /// All three conditions hold.
    pub fn all(self) -> bool {
        self.identity && self.r_nonneg && self.r_below_n
    }
}

/// Quotient and remainder of `m` divided by `n`: `m = n·q + r`, `0 <= r < |n|`.
pub fn divide(m: i64, n: i64) -> Result<DivResult, DivError> {
    if n == 0 {
        return Err(DivError::ZeroDivisor);
    }
    let q = m.checked_div_euclid(n).ok_or(DivError::Overflow)?;
    let r = m.checked_rem_euclid(n).ok_or(DivError::Overflow)?;
    Ok(DivResult {
        q,
        r,
        beyond_notes: n < 0,
    })
}

/// Checks a proposed pair `(q, r)` against the identity and both remainder
/// inequalities, separately. Exact (i128), never panics.
pub fn check_pair(m: i64, n: i64, q: i64, r: i64) -> PairCheck {
    let (m, n, q, r) = (i128::from(m), i128::from(n), i128::from(q), i128::from(r));
    PairCheck {
        identity: n * q + r == m,
        r_nonneg: r >= 0,
        r_below_n: n != 0 && r < n.abs(),
    }
}

/// The multiples of `n` around `m`, ascending, for number-line ticks: for
/// `n > 0` these are `n·j` for `j = q-k ..= q+k+1` (so `n·q <= m < n·(q+1)`
/// sit in the middle). For `n < 0` the same set of multiples is returned
/// (`|n|·i`, ascending), centred on the bracket `n·q <= m < n·q + |n|`.
/// `k > 5` is past the cap and gives `Err(OutOfRange)`.
pub fn multiples_around(m: i64, n: i64, k: u8) -> Result<Vec<i128>, DivError> {
    if k > MAX_AROUND {
        return Err(DivError::OutOfRange);
    }
    let d = divide(m, n)?;
    let k = i128::from(k);
    let low = i128::from(n) * i128::from(d.q); // n·q <= m < n·q + |n|
    let step = i128::from(n).abs();
    Ok((-k..=k + 1).map(|i| low + i * step).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dv(m: i64, n: i64) -> Result<(i64, i64), DivError> {
        divide(m, n).map(|d| (d.q, d.r))
    }

    #[test]
    fn basic_and_negative_dividend() {
        assert_eq!(dv(17, 5), Ok((3, 2)));
        assert_eq!(dv(-7, 3), Ok((-3, 2)));
        assert_eq!(dv(-1, 5), Ok((-1, 4)));
        assert_eq!(dv(0, 5), Ok((0, 0)));
        assert_eq!(dv(3, 5), Ok((0, 3)));
        assert_eq!(dv(-15, 5), Ok((-3, 0)));
        assert_eq!(dv(-23, 5), Ok((-5, 2)));
    }

    #[test]
    fn beyond_notes_flag() {
        assert!(!divide(7, 3).unwrap().beyond_notes);
        assert!(!divide(0, 1).unwrap().beyond_notes);
        assert!(divide(7, -3).unwrap().beyond_notes);
        assert!(divide(i64::MIN, i64::MIN).unwrap().beyond_notes);
        assert_eq!(dv(7, -3), Ok((-2, 1)));
        assert_eq!(dv(-7, -3), Ok((3, 2)));
        assert_eq!(dv(0, -4), Ok((0, 0)));
    }

    #[test]
    fn unit_divisor_and_m_equals_plus_minus_n() {
        assert_eq!(dv(42, 1), Ok((42, 0)));
        assert_eq!(dv(-42, 1), Ok((-42, 0)));
        assert_eq!(dv(0, 1), Ok((0, 0)));
        assert_eq!(dv(42, -1), Ok((-42, 0)));
        assert_eq!(dv(9, 9), Ok((1, 0)));
        assert_eq!(dv(-9, 9), Ok((-1, 0)));
        assert_eq!(dv(9, -9), Ok((-1, 0)));
    }

    #[test]
    fn zero_divisor_and_extremes() {
        assert_eq!(dv(5, 0), Err(DivError::ZeroDivisor));
        assert_eq!(dv(0, 0), Err(DivError::ZeroDivisor));
        assert_eq!(dv(i64::MIN, 0), Err(DivError::ZeroDivisor));
        assert_eq!(dv(i64::MIN, -1), Err(DivError::Overflow));
        assert_eq!(dv(i64::MAX, -1), Ok((-i64::MAX, 0)));
        assert_eq!(dv(i64::MIN, 1), Ok((i64::MIN, 0)));
        assert_eq!(dv(i64::MAX, 1), Ok((i64::MAX, 0)));
        assert_eq!(dv(i64::MAX, i64::MAX), Ok((1, 0)));
        assert_eq!(dv(i64::MIN, i64::MAX), Ok((-2, i64::MAX - 1)));
        assert_eq!(dv(i64::MAX, i64::MIN), Ok((0, i64::MAX)));
        assert_eq!(dv(i64::MIN, i64::MIN), Ok((1, 0)));
        for (m, n) in [
            (i64::MIN, 7),
            (i64::MAX, 7),
            (i64::MIN, -7),
            (i64::MAX, i64::MIN),
        ] {
            let d = divide(m, n).unwrap();
            assert!(check_pair(m, n, d.q, d.r).all(), "m={m} n={n}");
        }
        assert!(!DivError::Overflow.message().is_empty());
        assert!(!DivError::ZeroDivisor.message().is_empty());
    }

    #[test]
    fn brute_force_agrees() {
        for m in -60i64..=60 {
            for n in (-12i64..=-1).chain(1..=12) {
                let hits: Vec<(i64, i64)> = (0..n.abs())
                    .flat_map(|r| (-61i64..=61).map(move |q| (q, r)))
                    .filter(|&(q, r)| n * q + r == m)
                    .collect();
                assert_eq!(hits.len(), 1, "m={m} n={n}");
                assert_eq!(dv(m, n), Ok(hits[0]), "m={m} n={n}");
                assert!(check_pair(m, n, hits[0].0, hits[0].1).all());
            }
        }
    }

    #[test]
    fn check_pair_reports_each_condition() {
        let c = |m, n, q, r| check_pair(m, n, q, r);
        // plan example: identity true, remainder negative
        let x = c(-7, 3, -2, -1);
        assert!(x.identity && !x.r_nonneg && x.r_below_n);
        assert!(c(17, 5, 3, 2).all());
        let x = c(17, 5, 4, -3);
        assert!(x.identity && !x.r_nonneg && x.r_below_n);
        let x = c(17, 5, 2, 7);
        assert!(x.identity && x.r_nonneg && !x.r_below_n);
        let x = c(17, 5, 3, 3);
        assert!(!x.identity && x.r_nonneg && x.r_below_n);
        // n = 0: nothing is below n; identity can still hold
        let x = c(1, 0, 5, 1);
        assert!(x.identity && x.r_nonneg && !x.r_below_n);
        // negative divisor uses |n|
        assert!(c(7, -3, -2, 1).all());
        // extreme values do not overflow
        let x = c(i64::MIN, i64::MIN, i64::MAX, i64::MAX);
        assert!(!x.identity && x.r_nonneg && x.r_below_n);
        assert!(!c(0, 1, 0, i64::MIN).r_nonneg);
    }

    #[test]
    fn multiples_around_ticks() {
        assert_eq!(multiples_around(17, 5, 0), Ok(vec![15, 20]));
        assert_eq!(multiples_around(17, 5, 1), Ok(vec![10, 15, 20, 25]));
        assert_eq!(multiples_around(-7, 3, 1), Ok(vec![-12, -9, -6, -3]));
        // negative divisor: same multiples, ascending, bracket -9 <= -7 < -6
        assert_eq!(multiples_around(-7, -3, 0), Ok(vec![-9, -6]));
        assert_eq!(multiples_around(0, 1, 0), Ok(vec![0, 1]));
        assert_eq!(multiples_around(1, 0, 2), Err(DivError::ZeroDivisor));
        assert_eq!(multiples_around(i64::MIN, -1, 1), Err(DivError::Overflow));
        // length 2k+2; cap boundary k = 5 ok, 6 is out of range
        assert_eq!(multiples_around(3, 2, 5).unwrap().len(), 12);
        assert_eq!(multiples_around(3, 2, 6), Err(DivError::OutOfRange));
        assert_eq!(multiples_around(3, 2, u8::MAX), Err(DivError::OutOfRange));
        assert!(!DivError::OutOfRange.message().is_empty());
        let big = multiples_around(i64::MAX, 2, 1).unwrap();
        assert_eq!(big[3], i128::from(i64::MAX) + 3);
        let min = multiples_around(i64::MIN, i64::MAX, 5).unwrap();
        assert!(min.windows(2).all(|w| w[1] > w[0]));
        // brute force: m lies between the two middle ticks, all multiples of n
        for m in -40i64..=40 {
            for n in (-7i64..=-1).chain(1..=7) {
                let t = multiples_around(m, n, 2).unwrap();
                assert_eq!(t.len(), 6);
                assert!(t[2] <= i128::from(m) && i128::from(m) < t[3], "m={m} n={n}");
                assert!(t.iter().all(|v| v % i128::from(n) == 0));
            }
        }
    }
}
