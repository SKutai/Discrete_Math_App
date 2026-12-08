//! Exact rational and surd arithmetic for §1.6 (√2 is irrational, no smallest positive real).
//!
//! All arithmetic is checked: nothing here panics, every overflow or bad input is an `Err`.

use std::cmp::Ordering;
use std::fmt;

/// Largest absolute value accepted by [`Frac::new`] and [`near_miss`].
pub const INPUT_LIMIT: i64 = 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RationalError {
    /// A denominator of 0.
    ZeroDenominator,
    /// An input with absolute value above `INPUT_LIMIT`, or a result that does not fit in `i64`.
    TooLarge,
    /// Adding or multiplying surds with different square roots.
    DifferentRadicals,
}

impl fmt::Display for RationalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RationalError::ZeroDenominator => write!(f, "The denominator cannot be 0."),
            RationalError::TooLarge => write!(
                f,
                "That number is too large (keep every integer within 10^9 in absolute value)."
            ),
            RationalError::DifferentRadicals => {
                write!(f, "These two numbers involve different square roots.")
            }
        }
    }
}

impl std::error::Error for RationalError {}

/// Greatest common divisor, always non-negative; `gcd(0, 0) = 0`.
pub fn gcd(a: i64, b: i64) -> u64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A fraction in lowest terms with `den > 0` (zero is `0/1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frac {
    pub num: i64,
    pub den: i64,
}

#[allow(clippy::should_implement_trait)] // the operations are fallible, so the std traits do not fit
impl Frac {
    pub const ZERO: Frac = Frac { num: 0, den: 1 };
    pub const ONE: Frac = Frac { num: 1, den: 1 };

    /// Reduce `num/den`. Errors: `den == 0`, or either input above `INPUT_LIMIT` in absolute value.
    pub fn new(num: i64, den: i64) -> Result<Frac, RationalError> {
        if den == 0 {
            return Err(RationalError::ZeroDenominator);
        }
        if num.unsigned_abs() > INPUT_LIMIT as u64 || den.unsigned_abs() > INPUT_LIMIT as u64 {
            return Err(RationalError::TooLarge);
        }
        Frac::from_i128(i128::from(num), i128::from(den))
    }

    /// An integer as a fraction (checked against `INPUT_LIMIT`).
    pub fn int(n: i64) -> Result<Frac, RationalError> {
        Frac::new(n, 1)
    }

    fn from_i128(num: i128, den: i128) -> Result<Frac, RationalError> {
        if den == 0 {
            return Err(RationalError::ZeroDenominator);
        }
        let (mut n, mut d) = (num, den);
        if d < 0 {
            n = n.checked_neg().ok_or(RationalError::TooLarge)?;
            d = d.checked_neg().ok_or(RationalError::TooLarge)?;
        }
        let (mut a, mut b) = (n.unsigned_abs(), d.unsigned_abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let g = a.max(1) as i128;
        let (n, d) = (n / g, d / g);
        match (i64::try_from(n), i64::try_from(d)) {
            (Ok(num), Ok(den)) => Ok(Frac { num, den }),
            _ => Err(RationalError::TooLarge),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    pub fn add(self, o: Frac) -> Result<Frac, RationalError> {
        let (a, b, c, d) = self.parts(o);
        Frac::from_i128(
            a.checked_mul(d)
                .and_then(|x| c.checked_mul(b).and_then(|y| x.checked_add(y)))
                .ok_or(RationalError::TooLarge)?,
            b.checked_mul(d).ok_or(RationalError::TooLarge)?,
        )
    }

    pub fn neg(self) -> Result<Frac, RationalError> {
        Frac::from_i128(-i128::from(self.num), i128::from(self.den))
    }

    pub fn sub(self, o: Frac) -> Result<Frac, RationalError> {
        self.add(o.neg()?)
    }

    pub fn mul(self, o: Frac) -> Result<Frac, RationalError> {
        let (a, b, c, d) = self.parts(o);
        Frac::from_i128(a * c, b * d) // each factor fits i64, so the i128 product cannot overflow
    }

    /// Quotient; dividing by zero is `ZeroDenominator`.
    pub fn div(self, o: Frac) -> Result<Frac, RationalError> {
        if o.is_zero() {
            return Err(RationalError::ZeroDenominator);
        }
        self.mul(Frac::from_i128(i128::from(o.den), i128::from(o.num))?)
    }

    fn parts(self, o: Frac) -> (i128, i128, i128, i128) {
        (
            i128::from(self.num),
            i128::from(self.den),
            i128::from(o.num),
            i128::from(o.den),
        )
    }

    /// KaTeX: `3`, `-\frac{7}{5}`.
    pub fn to_tex(&self) -> String {
        let sign = if self.num < 0 { "-" } else { "" };
        if self.den == 1 {
            format!("{}{}", sign, self.num.unsigned_abs())
        } else {
            format!(
                r"{}\frac{{{}}}{{{}}}",
                sign,
                self.num.unsigned_abs(),
                self.den
            )
        }
    }

    /// Plain text: `3`, `-7/5`.
    pub fn to_text(&self) -> String {
        if self.den == 1 {
            self.num.to_string()
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }
}

impl PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Frac {
    fn cmp(&self, other: &Self) -> Ordering {
        (i128::from(self.num) * i128::from(other.den))
            .cmp(&(i128::from(other.num) * i128::from(self.den)))
    }
}

/// Half of a fraction: the challenger in "there is no smallest positive real" (Prop 1.6.0.4).
pub fn halve(f: Frac) -> Result<Frac, RationalError> {
    f.div(Frac { num: 2, den: 1 })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    Even,
    Odd,
}

impl Parity {
    pub fn of(n: i64) -> Parity {
        if n % 2 == 0 {
            Parity::Even
        } else {
            Parity::Odd
        }
    }
}

/// How far `a/b` is from squaring to 2, after reducing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NearMiss {
    /// `a/b` in lowest terms (`den > 0`).
    pub reduced: Frac,
    /// `p² − 2q²` for the reduced `p/q`; never 0 (that is Theorem 1.6.0.3).
    pub a2_minus_2b2: i64,
    /// Parity of the reduced numerator and denominator (never both even).
    pub parity_a: Parity,
    pub parity_b: Parity,
}

/// Reduce `a/b` and compute `p² − 2q²` for the reduced `p/q`. `b = 0` or `|a|, |b| > 10^9` is an error.
pub fn near_miss(a: i64, b: i64) -> Result<NearMiss, RationalError> {
    let reduced = Frac::new(a, b)?;
    let (p, q) = (i128::from(reduced.num), i128::from(reduced.den));
    // |p|, q <= 10^9, so p² − 2q² is within ±2·10^18, which fits in i64.
    let v = i64::try_from(p * p - 2 * q * q).map_err(|_| RationalError::TooLarge)?;
    Ok(NearMiss {
        reduced,
        a2_minus_2b2: v,
        parity_a: Parity::of(reduced.num),
        parity_b: Parity::of(reduced.den),
    })
}

/// The halving chain of the descent argument: `(a, b), (a/2, b/2), …` while both are even.
/// `(0, 0)` and anything with an odd entry give a single pair. Never longer than 64 pairs.
pub fn descent(a: i64, b: i64) -> Vec<(i64, i64)> {
    let mut v = vec![(a, b)];
    let (mut x, mut y) = (a, b);
    while (x, y) != (0, 0) && x % 2 == 0 && y % 2 == 0 && v.len() < 64 {
        x /= 2;
        y /= 2;
        v.push((x, y));
    }
    v
}

/// Integer square root: the largest `r` with `r² ≤ n`.
pub fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while u128::from(r) * u128::from(r) > u128::from(n) {
        r -= 1;
    }
    while u128::from(r + 1) * u128::from(r + 1) <= u128::from(n) {
        r += 1;
    }
    r
}

/// Is `n` a perfect square (0 and 1 included)?
pub fn is_square(n: u64) -> bool {
    let r = isqrt(n);
    u128::from(r) * u128::from(r) == u128::from(n)
}

/// Write `m = k²·s` with `s` squarefree; returns `(k, s)`. For `m = 0` returns `(0, 0)`.
pub fn square_split(m: u32) -> (u32, u32) {
    if m == 0 {
        return (0, 0);
    }
    let (mut rest, mut k) = (m, 1u32);
    let mut p = 2u32;
    while u64::from(p) * u64::from(p) <= u64::from(rest) {
        while rest % (p * p) == 0 {
            rest /= p * p;
            k *= p;
        }
        p += 1;
    }
    (k, rest)
}

/// The squarefree part `s` of `m = k²·s` (`squarefree_part(12) = 3`, `squarefree_part(0) = 0`).
pub fn squarefree_part(m: u32) -> u32 {
    square_split(m).1
}

/// `rational + coef·√m`, normalised: `m` squarefree, and `m = 1`, `coef = 0` when it is just rational.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surd {
    pub rational: Frac,
    pub coef: Frac,
    pub m: u32,
}

impl Surd {
    /// Normalising constructor: `√(k²s) = k√s`; `√0 = 0`; `√1 = 1`; zero coefficient drops the radical.
    pub fn new(rational: Frac, coef: Frac, m: u32) -> Result<Surd, RationalError> {
        let (k, s) = square_split(m);
        match s {
            0 => Ok(Surd::rational(rational)),
            1 => Ok(Surd::rational(
                rational.add(coef.mul(Frac::int(i64::from(k))?)?)?,
            )),
            _ => {
                let coef = coef.mul(Frac::int(i64::from(k))?)?;
                if coef.is_zero() {
                    Ok(Surd::rational(rational))
                } else {
                    Ok(Surd {
                        rational,
                        coef,
                        m: s,
                    })
                }
            }
        }
    }

    pub fn rational(r: Frac) -> Surd {
        Surd {
            rational: r,
            coef: Frac::ZERO,
            m: 1,
        }
    }

    /// True iff the value is irrational: `coef ≠ 0` and the squarefree part of `m` exceeds 1.
    pub fn is_irrational(&self) -> bool {
        !self.coef.is_zero() && squarefree_part(self.m) > 1
    }

    fn common(&self, o: &Surd) -> Result<u32, RationalError> {
        if self.coef.is_zero() {
            Ok(o.m)
        } else if o.coef.is_zero() || self.m == o.m {
            Ok(self.m)
        } else {
            Err(RationalError::DifferentRadicals)
        }
    }

    pub fn add(&self, o: &Surd) -> Result<Surd, RationalError> {
        let m = self.common(o)?;
        Surd::new(self.rational.add(o.rational)?, self.coef.add(o.coef)?, m)
    }

    pub fn mul(&self, o: &Surd) -> Result<Surd, RationalError> {
        let m = self.common(o)?;
        let mf = Frac::int(i64::from(m))?;
        let rational = self
            .rational
            .mul(o.rational)?
            .add(self.coef.mul(o.coef)?.mul(mf)?)?;
        let coef = self.rational.mul(o.coef)?.add(self.coef.mul(o.rational)?)?;
        Surd::new(rational, coef, m)
    }

    /// KaTeX, e.g. `\frac{1}{2} + \frac{3}{4}\sqrt{5}`.
    pub fn to_tex(&self) -> String {
        if self.coef.is_zero() {
            return self.rational.to_tex();
        }
        let c = if self.coef == Frac::ONE {
            String::new()
        } else if self.coef.num < 0 && self.coef.den == 1 && self.coef.num == -1 {
            "-".to_string()
        } else {
            self.coef.to_tex()
        };
        let radical = format!(r"{}\sqrt{{{}}}", c, self.m);
        if self.rational.is_zero() {
            radical
        } else if self.coef.num < 0 {
            format!("{} {}", self.rational.to_tex(), radical)
        } else {
            format!("{} + {}", self.rational.to_tex(), radical)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(n: i64, d: i64) -> Frac {
        Frac::new(n, d).unwrap()
    }

    #[test]
    fn gcd_basics() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(-12, 18), 6);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
        assert_eq!(gcd(0, 0), 0);
        assert_eq!(gcd(i64::MIN, 0), 1u64 << 63);
        assert_eq!(gcd(i64::MIN, i64::MIN), 1u64 << 63);
        for a in -40..=40 {
            for b in -40..=40 {
                let g = gcd(a, b) as i64;
                if (a, b) != (0, 0) {
                    assert!(g > 0 && a % g == 0 && b % g == 0);
                    // no larger common divisor
                    assert!(((g + 1)..=80).all(|d| !(a % d == 0 && b % d == 0)));
                }
            }
        }
    }

    #[test]
    fn frac_reduce_and_errors() {
        assert_eq!(f(14, 10), Frac { num: 7, den: 5 });
        assert_eq!(f(-14, 10), Frac { num: -7, den: 5 });
        assert_eq!(f(14, -10), Frac { num: -7, den: 5 });
        assert_eq!(f(-14, -10), Frac { num: 7, den: 5 });
        assert_eq!(f(0, -7), Frac::ZERO);
        assert_eq!(Frac::new(1, 0), Err(RationalError::ZeroDenominator));
        assert_eq!(Frac::new(0, 0), Err(RationalError::ZeroDenominator));
        assert_eq!(Frac::new(i64::MIN, 1), Err(RationalError::TooLarge));
        assert_eq!(Frac::new(1, i64::MIN), Err(RationalError::TooLarge));
        assert_eq!(Frac::new(i64::MAX, 3), Err(RationalError::TooLarge));
        assert_eq!(Frac::new(99_999_999_999, 1), Err(RationalError::TooLarge));
        assert!(Frac::new(INPUT_LIMIT, -INPUT_LIMIT).is_ok());
        assert_eq!(Frac::new(INPUT_LIMIT + 1, 1), Err(RationalError::TooLarge));
    }

    #[test]
    fn frac_arithmetic() {
        assert_eq!(f(1, 2).add(f(1, 3)).unwrap(), f(5, 6));
        assert_eq!(f(1, 2).sub(f(1, 2)).unwrap(), Frac::ZERO);
        assert_eq!(f(2, 3).mul(f(3, 4)).unwrap(), f(1, 2));
        assert_eq!(f(2, 3).div(f(4, 3)).unwrap(), f(1, 2));
        assert_eq!(f(2, 3).div(Frac::ZERO), Err(RationalError::ZeroDenominator));
        assert!(f(1, 3) < f(1, 2));
        assert!(f(-1, 2) < f(-1, 3));
        assert_eq!(f(1, 2), f(2, 4));
        // overflow is an error, not a panic
        let big = f(INPUT_LIMIT, 1);
        let mut x = big;
        let mut failed = false;
        for _ in 0..10 {
            match x.mul(big) {
                Ok(y) => x = y,
                Err(e) => {
                    assert_eq!(e, RationalError::TooLarge);
                    failed = true;
                    break;
                }
            }
        }
        assert!(failed);
        assert_eq!(f(-3, 5).neg().unwrap(), f(3, 5));
    }

    #[test]
    fn frac_printing() {
        assert_eq!(f(-7, 5).to_tex(), r"-\frac{7}{5}");
        assert_eq!(f(4, 2).to_tex(), "2");
        assert_eq!(f(-7, 5).to_text(), "-7/5");
        assert_eq!(f(0, 5).to_text(), "0");
    }

    #[test]
    fn halving() {
        // 1/1000 -> 1/2000
        assert_eq!(halve(f(1, 1000)).unwrap(), f(1, 2000));
        assert_eq!(halve(f(3, 4)).unwrap(), f(3, 8));
        assert_eq!(halve(f(4, 1)).unwrap(), f(2, 1));
        // always strictly between 0 and the original
        for n in 1..40 {
            for d in 1..40 {
                let a = f(n, d);
                let h = halve(a).unwrap();
                assert!(Frac::ZERO < h && h < a);
            }
        }
        // den doubling past the i64 range is an error: den is a reduced i64 near the limit
        let a = Frac {
            num: 1,
            den: i64::MAX,
        };
        assert_eq!(halve(a), Err(RationalError::TooLarge));
    }

    #[test]
    fn near_miss_values() {
        for (a, b, v) in [(3, 2, 1), (7, 5, -1), (17, 12, 1), (41, 29, -1)] {
            let nm = near_miss(a, b).unwrap();
            assert_eq!(nm.a2_minus_2b2, v, "{a}/{b}");
            assert_eq!(nm.reduced, f(a, b));
        }
        let nm = near_miss(14, 10).unwrap();
        assert_eq!(nm.reduced, f(7, 5));
        assert_eq!(nm.a2_minus_2b2, -1);
        assert_eq!((nm.parity_a, nm.parity_b), (Parity::Odd, Parity::Odd));
        let nm = near_miss(3, 2).unwrap();
        assert_eq!((nm.parity_a, nm.parity_b), (Parity::Odd, Parity::Even));
        let nm = near_miss(-7, -5).unwrap();
        assert_eq!(nm.reduced, f(7, 5));
        assert_eq!(near_miss(5, 0), Err(RationalError::ZeroDenominator));
        assert_eq!(near_miss(99_999_999_999, 1), Err(RationalError::TooLarge));
        assert_eq!(near_miss(i64::MIN, 1), Err(RationalError::TooLarge));
        assert_eq!(near_miss(1, i64::MIN), Err(RationalError::TooLarge));
        // largest inputs: no overflow
        let nm = near_miss(INPUT_LIMIT, 1).unwrap();
        assert_eq!(nm.a2_minus_2b2, 1_000_000_000_000_000_000 - 2);
        let nm = near_miss(1, INPUT_LIMIT - 1).unwrap();
        assert!(nm.a2_minus_2b2 < 0);
    }

    #[test]
    fn a2_minus_2b2_never_zero() {
        for a in -2000i64..=2000 {
            for b in -2000i64..=2000 {
                if b == 0 {
                    continue;
                }
                let nm = near_miss(a, b).unwrap();
                assert_ne!(nm.a2_minus_2b2, 0, "{a}/{b}");
                // reduced numerator and denominator are never both even
                assert!(!(nm.parity_a == Parity::Even && nm.parity_b == Parity::Even));
            }
        }
    }

    #[test]
    fn descent_chain() {
        assert_eq!(descent(7, 5), vec![(7, 5)]);
        assert_eq!(descent(8, 4), vec![(8, 4), (4, 2), (2, 1)]);
        assert_eq!(descent(-8, 12), vec![(-8, 12), (-4, 6), (-2, 3)]);
        assert_eq!(descent(0, 0), vec![(0, 0)]);
        assert_eq!(descent(0, 8), vec![(0, 8), (0, 4), (0, 2), (0, 1)]);
        assert_eq!(descent(6, 0), vec![(6, 0), (3, 0)]);
        assert!(descent(i64::MIN, i64::MIN).len() <= 64);
        assert_eq!(descent(i64::MIN, 0).len(), 64);
        assert_eq!(descent(i64::MIN, i64::MIN).last(), Some(&(-1, -1)));
        for a in -50..=50 {
            for b in -50..=50 {
                let ch = descent(a, b);
                let (x, y) = *ch.last().unwrap();
                if (a, b) != (0, 0) {
                    assert!(x % 2 != 0 || y % 2 != 0);
                }
            }
        }
    }

    #[test]
    fn squares_vs_brute_force() {
        let mut next = 0u64;
        for n in 0..=1_000_000u64 {
            while next * next < n {
                next += 1;
            }
            let brute = next * next == n;
            assert_eq!(is_square(n), brute, "{n}");
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n);
        }
        assert!(is_square(4_294_967_295u64 * 4_294_967_295u64));
        assert!(!is_square(u64::MAX));
        assert_eq!(isqrt(u64::MAX), 4_294_967_295);
    }

    #[test]
    fn squarefree_vs_brute_force() {
        for m in 1..=1_000_000u32 {
            let s = squarefree_part(m);
            // m = k² s with s squarefree
            assert_eq!(m % s, 0);
            assert!(is_square(u64::from(m / s)), "{m}");
        }
        // brute force squarefree check for small m
        for m in 1..=2000u32 {
            let s = squarefree_part(m);
            assert!(
                (2..s.max(2)).all(|d| !s.is_multiple_of(d * d)),
                "{m} -> {s}"
            );
            // the largest square dividing m
            let k = (1..=m)
                .rev()
                .find(|k| k * k <= m && m % (k * k) == 0)
                .unwrap();
            assert_eq!(s, m / (k * k), "{m}");
        }
        assert_eq!(squarefree_part(0), 0);
        assert_eq!(squarefree_part(1), 1);
        assert_eq!(squarefree_part(12), 3);
        assert_eq!(squarefree_part(49), 1);
        assert_eq!(squarefree_part(50), 2);
        // 2^32 − 1 = 3·5·17·257·65537 is squarefree
        assert_eq!(squarefree_part(u32::MAX), u32::MAX);
    }

    #[test]
    fn surd_normalisation() {
        // √12 = 2√3
        let s = Surd::new(Frac::ZERO, Frac::ONE, 12).unwrap();
        assert_eq!((s.coef, s.m), (f(2, 1), 3));
        // √49 = 7 is rational
        let s = Surd::new(f(1, 2), f(1, 1), 49).unwrap();
        assert_eq!(s, Surd::rational(f(15, 2)));
        assert!(!s.is_irrational());
        // coefficient 0 drops the radical; √0 = 0
        assert!(!Surd::new(f(1, 3), Frac::ZERO, 2).unwrap().is_irrational());
        assert_eq!(
            Surd::new(f(1, 3), f(5, 1), 0).unwrap(),
            Surd::rational(f(1, 3))
        );
        assert!(Surd::new(Frac::ZERO, Frac::ONE, 2).unwrap().is_irrational());
        assert!(Surd::new(f(5, 7), f(-1, 3), 8).unwrap().is_irrational());
        assert!(!Surd::new(f(5, 7), f(-1, 3), 9).unwrap().is_irrational());
    }

    #[test]
    fn surd_arithmetic() {
        let r2 = Surd::new(Frac::ZERO, Frac::ONE, 2).unwrap();
        let neg_r2 = Surd::new(Frac::ZERO, f(-1, 1), 2).unwrap();
        // √2 + (−√2) = 0: a sum of two irrationals that is rational
        let z = r2.add(&neg_r2).unwrap();
        assert_eq!(z, Surd::rational(Frac::ZERO));
        assert!(!z.is_irrational());
        // √2 · √2 = 2
        assert_eq!(r2.mul(&r2).unwrap(), Surd::rational(f(2, 1)));
        // (1 + √2)(1 − √2) = −1
        let a = Surd::new(Frac::ONE, Frac::ONE, 2).unwrap();
        let b = Surd::new(Frac::ONE, f(-1, 1), 2).unwrap();
        assert_eq!(a.mul(&b).unwrap(), Surd::rational(f(-1, 1)));
        // irrational times nonzero rational is irrational (Prop 1.6.0.2)
        let q = Surd::rational(f(-3, 7));
        assert!(r2.mul(&q).unwrap().is_irrational());
        // times zero is rational
        assert!(!r2.mul(&Surd::rational(Frac::ZERO)).unwrap().is_irrational());
        // different radicals
        let r3 = Surd::new(Frac::ZERO, Frac::ONE, 3).unwrap();
        assert_eq!(r2.add(&r3), Err(RationalError::DifferentRadicals));
        assert_eq!(r2.mul(&r3), Err(RationalError::DifferentRadicals));
        // rational + surd
        assert_eq!(
            r2.add(&Surd::rational(f(1, 2))).unwrap(),
            Surd::new(f(1, 2), Frac::ONE, 2).unwrap()
        );
        // numeric cross-check with f64
        let x = Surd::new(f(1, 2), f(3, 4), 5).unwrap();
        let y = Surd::new(f(-2, 3), f(5, 6), 5).unwrap();
        let p = x.mul(&y).unwrap();
        let val = |s: &Surd| {
            s.rational.num as f64 / s.rational.den as f64
                + (s.coef.num as f64 / s.coef.den as f64) * (s.m as f64).sqrt()
        };
        assert!((val(&p) - val(&x) * val(&y)).abs() < 1e-9);
        let s = x.add(&y).unwrap();
        assert!((val(&s) - (val(&x) + val(&y))).abs() < 1e-9);
    }

    #[test]
    fn surd_overflow_is_error() {
        let big = Frac {
            num: i64::MAX,
            den: 1,
        };
        let s = Surd {
            rational: big,
            coef: big,
            m: 2,
        };
        assert!(s.mul(&s).is_err());
        assert!(Surd::new(big, big, u32::MAX).is_ok());
        assert!(Surd::new(Frac::ZERO, Frac::ONE, u32::MAX)
            .unwrap()
            .mul(&Surd::new(Frac::ZERO, Frac::ONE, u32::MAX).unwrap())
            .is_err());
    }

    #[test]
    fn surd_printing() {
        let s = Surd::new(f(1, 2), f(3, 4), 5).unwrap();
        assert_eq!(s.to_tex(), r"\frac{1}{2} + \frac{3}{4}\sqrt{5}");
        let s = Surd::new(Frac::ZERO, f(-1, 1), 2).unwrap();
        assert_eq!(s.to_tex(), r"-\sqrt{2}");
        let s = Surd::new(f(3, 1), f(-2, 1), 2).unwrap();
        assert_eq!(s.to_tex(), r"3 -2\sqrt{2}");
        assert_eq!(Surd::rational(f(3, 1)).to_tex(), "3");
    }
}
