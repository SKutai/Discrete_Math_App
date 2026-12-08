//! Extended gcd, common divisors, Bézout family (§1.3, Corollary 1.3.0.2).
//!
//! App rule (plan §0): for nonzero `m`, `n` the gcd is `gcd(|m|, |n|) > 0`
//! (Def 1.1.0.11 defines it for positive numbers, Cor 1.3.0.2 allows nonzero
//! ones). A zero argument is "not defined in the notes": `Err(ZeroArg)`.
//! Pure Rust; all arithmetic in `i128`, never panics.

/// Largest `|m|`, `|n|` for which [`common_divisors`] lists the divisors.
pub const DIVISOR_CAP: u64 = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GcdError {
    /// One of the arguments is 0: the gcd is not defined in the notes.
    ZeroArg,
    /// An input is larger than the cap of the search.
    OutOfRange,
}

impl GcdError {
    pub fn message(self) -> &'static str {
        match self {
            GcdError::ZeroArg => {
                "The gcd is not defined in the notes when m or n is 0; use non-zero integers."
            }
            GcdError::OutOfRange => {
                "Too large to list all common divisors: use |m| and |n| up to 10 000 000."
            }
        }
    }
}

/// `d = gcd(m, n) > 0` with `d = s·m + t·n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bezout {
    pub d: i128,
    pub s: i128,
    pub t: i128,
}

/// Extended Euclidean algorithm for nonzero `m`, `n` (any sign).
pub fn ext_gcd(m: i64, n: i64) -> Result<Bezout, GcdError> {
    if m == 0 || n == 0 {
        return Err(GcdError::ZeroArg);
    }
    let (am, an) = (i128::from(m).abs(), i128::from(n).abs());
    // Invariant: r_i = x_i·am + y_i·an.
    let (mut r0, mut r1) = (am, an);
    let (mut x0, mut x1) = (1i128, 0i128);
    let (mut y0, mut y1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (x0, x1) = (x1, x0 - q * x1);
        (y0, y1) = (y1, y0 - q * y1);
    }
    // Coefficients of |m|, |n| become coefficients of m, n after fixing signs.
    let s = if m < 0 { -x0 } else { x0 };
    let t = if n < 0 { -y0 } else { y0 };
    Ok(Bezout { d: r0, s, t })
}

/// All positive common divisors of `m` and `n`, ascending. Both must be
/// nonzero with `|m|, |n| ≤ 10⁷`.
pub fn common_divisors(m: i64, n: i64) -> Result<Vec<u64>, GcdError> {
    if m == 0 || n == 0 {
        return Err(GcdError::ZeroArg);
    }
    if m.unsigned_abs() > DIVISOR_CAP || n.unsigned_abs() > DIVISOR_CAP {
        return Err(GcdError::OutOfRange);
    }
    // Every common divisor divides d = gcd, and d ≤ 10⁷ (trial pairs up to √d).
    let d = ext_gcd(m, n)?.d as u64;
    let (mut small, mut large) = (Vec::new(), Vec::new());
    let mut i = 1u64;
    while i * i <= d {
        if d % i == 0 {
            small.push(i);
            if i != d / i {
                large.push(d / i);
            }
        }
        i += 1;
    }
    large.reverse();
    small.extend(large);
    Ok(small)
}

/// The k-th Bézout pair: `(s + k·n/d, t − k·m/d)`; `k = 0` gives `(s, t)`.
pub fn bezout_family(b: &Bezout, m: i64, n: i64, k: i64) -> (i128, i128) {
    let d = if b.d == 0 { 1 } else { b.d };
    let k = i128::from(k);
    let s = b.s.saturating_add(k.saturating_mul(i128::from(n) / d));
    let t = b.t.saturating_sub(k.saturating_mul(i128::from(m) / d));
    (s, t)
}

/// Exercise 1.3.1.2 mode: are there integers `s, t` with `s·p + t·q = 1`?
/// `Some((s, t))` exactly when `gcd(p, q) = 1`, else `None`.
pub fn solvable_one(p: i64, q: i64) -> Result<Option<(i128, i128)>, GcdError> {
    let b = ext_gcd(p, q)?;
    Ok((b.d == 1).then_some((b.s, b.t)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(b: &Bezout, m: i64, n: i64) -> bool {
        b.s * i128::from(m) + b.t * i128::from(n) == b.d
    }

    #[test]
    fn matches_brute_force_for_small_inputs() {
        for m in -40i64..=40 {
            for n in -40i64..=40 {
                if m == 0 || n == 0 {
                    assert_eq!(ext_gcd(m, n), Err(GcdError::ZeroArg));
                    assert_eq!(common_divisors(m, n), Err(GcdError::ZeroArg));
                    continue;
                }
                let brute: Vec<u64> = (1..=40u64)
                    .filter(|c| m.unsigned_abs() % c == 0 && n.unsigned_abs() % c == 0)
                    .collect();
                let cd = common_divisors(m, n).unwrap();
                assert_eq!(cd, brute, "({m}, {n})");
                let b = ext_gcd(m, n).unwrap();
                assert_eq!(b.d, i128::from(*brute.last().unwrap()));
                assert_eq!(b.d, i128::from(*cd.iter().max().unwrap()));
                assert!(identity(&b, m, n), "({m}, {n})");
                for k in -6..=6 {
                    let (s, t) = bezout_family(&b, m, n, k);
                    assert_eq!(
                        s * i128::from(m) + t * i128::from(n),
                        b.d,
                        "({m}, {n}, k={k})"
                    );
                }
                assert_eq!(bezout_family(&b, m, n, 0), (b.s, b.t));
                let one = solvable_one(m, n).unwrap();
                assert_eq!(one.is_some(), b.d == 1);
                if let Some((s, t)) = one {
                    assert_eq!(s * i128::from(m) + t * i128::from(n), 1);
                }
            }
        }
    }

    #[test]
    fn known_values() {
        let b = ext_gcd(84, 36).unwrap();
        assert_eq!(b.d, 12);
        assert!(identity(&b, 84, 36));
        assert_eq!(common_divisors(84, 36).unwrap(), vec![1, 2, 3, 4, 6, 12]);
        assert_eq!(common_divisors(-84, 36).unwrap(), vec![1, 2, 3, 4, 6, 12]);
        for n in [1i64, 2, 7, 97, -5, -97] {
            assert_eq!(ext_gcd(1, n).unwrap().d, 1);
            assert_eq!(ext_gcd(n, 1).unwrap().d, 1);
            assert_eq!(ext_gcd(n, n).unwrap().d, i128::from(n.unsigned_abs()));
            assert_eq!(ext_gcd(n, -n).unwrap().d, i128::from(n.unsigned_abs()));
        }
        assert_eq!(solvable_one(8, 15).unwrap().map(|_| ()), Some(()));
        assert_eq!(solvable_one(6, 15).unwrap(), None);
        assert_eq!(solvable_one(0, 5), Err(GcdError::ZeroArg));
    }

    #[test]
    fn extreme_inputs_do_not_panic() {
        for &(m, n) in &[
            (i64::MIN, i64::MIN),
            (i64::MIN, i64::MAX),
            (i64::MAX, i64::MIN),
            (i64::MIN, 1),
            (i64::MIN, -1),
            (i64::MAX, i64::MAX),
            (i64::MIN, 3),
            (i64::MAX - 1, i64::MAX),
        ] {
            let b = ext_gcd(m, n).unwrap();
            assert!(b.d > 0);
            assert!(identity(&b, m, n), "({m}, {n})");
            for k in [i64::MIN, -1, 1, i64::MAX] {
                let _ = bezout_family(&b, m, n, k);
            }
            assert_eq!(common_divisors(m, n), Err(GcdError::OutOfRange));
            let _ = solvable_one(m, n);
        }
        assert_eq!(ext_gcd(i64::MIN, i64::MIN).unwrap().d, 1i128 << 63);
        assert_eq!(ext_gcd(i64::MIN, i64::MAX).unwrap().d, 1);
    }

    #[test]
    fn divisor_cap_boundary() {
        let cap = DIVISOR_CAP as i64;
        assert!(common_divisors(cap, cap).is_ok());
        assert!(common_divisors(-cap, 5).is_ok());
        assert_eq!(common_divisors(cap + 1, 5), Err(GcdError::OutOfRange));
        assert_eq!(common_divisors(5, -(cap + 1)), Err(GcdError::OutOfRange));
        let v = common_divisors(cap, cap).unwrap();
        assert_eq!(v.first(), Some(&1));
        assert_eq!(v.last(), Some(&DIVISOR_CAP));
        assert!(v.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn family_with_a_zero_d_is_harmless() {
        let b = Bezout { d: 0, s: 0, t: 0 };
        let _ = bezout_family(&b, 3, 4, 2);
    }
}
