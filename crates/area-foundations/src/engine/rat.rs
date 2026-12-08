//! Exact rationals for Notes §1.2 (absolute value of non-integers).
//!
//! A [`Rat`] is `num/den` with `den > 0`, in lowest terms, and
//! `|num| <= i128::MAX` (so negation and absolute value never overflow).
//! Every operation is total: overflow is reported as [`RatError::Overflow`],
//! never a panic. Comparison is exact and cannot overflow.

use std::cmp::Ordering;
use std::fmt;

/// Most digits accepted in one numeric part of the input text.
pub const MAX_DIGITS: usize = 30;

/// Why a rational could not be built, parsed or computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatError {
    /// The denominator is 0.
    ZeroDenominator,
    /// The input text is empty (or only spaces).
    Empty,
    /// The input text is not a number, a fraction `a/b` or a decimal.
    Invalid,
    /// A numeric part has more than [`MAX_DIGITS`] digits.
    TooLong,
    /// The exact result does not fit in the representation.
    Overflow,
}

impl RatError {
    pub fn message(self) -> &'static str {
        match self {
            RatError::ZeroDenominator => "The denominator must not be 0: a fraction like 1/0 is not defined.",
            RatError::Empty => "Enter a number such as 3, -2, 7/4 or -0.25.",
            RatError::Invalid => "That is not a number. Use an integer, a fraction like 7/4, or a decimal like -0.25.",
            RatError::TooLong => "That number has too many digits (at most 30 per part).",
            RatError::Overflow => "The exact result is too large to represent. Try smaller numbers.",
        }
    }
}

/// An exact rational number in lowest terms with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rat {
    num: i128,
    den: i128,
}

fn gcd_u(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rat {
    pub const ZERO: Rat = Rat { num: 0, den: 1 };

    /// `n/d` reduced; the sign moves to the numerator.
    /// `d = 0` gives `ZeroDenominator`; a reduced numerator of magnitude
    /// above `i128::MAX` (only possible from `i128::MIN`) gives `Overflow`.
    pub fn new(n: i128, d: i128) -> Result<Rat, RatError> {
        if d == 0 {
            return Err(RatError::ZeroDenominator);
        }
        if n == 0 {
            return Ok(Rat::ZERO);
        }
        let negative = (n < 0) != (d < 0);
        let (nu, du) = (n.unsigned_abs(), d.unsigned_abs());
        let g = gcd_u(nu, du);
        let (nu, du) = (nu / g, du / g);
        let den = i128::try_from(du).map_err(|_| RatError::Overflow)?;
        let mag = i128::try_from(nu).map_err(|_| RatError::Overflow)?;
        Ok(Rat {
            num: if negative { -mag } else { mag },
            den,
        })
    }

    /// The integer `n` as a rational (`n` must not be `i128::MIN`).
    pub fn from_int(n: i128) -> Result<Rat, RatError> {
        Rat::new(n, 1)
    }

    pub fn from_i64(n: i64) -> Rat {
        Rat {
            num: i128::from(n),
            den: 1,
        }
    }

    /// Numerator (carries the sign).
    pub fn num(&self) -> i128 {
        self.num
    }

    /// Denominator (always positive).
    pub fn den(&self) -> i128 {
        self.den
    }

    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    pub fn is_negative(&self) -> bool {
        self.num < 0
    }

    pub fn is_integer(&self) -> bool {
        self.den == 1
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        match self.num.cmp(&0) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }
    }

    /// Nearest `f64`, for drawing only (never for decisions).
    pub fn to_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// |x| as in Def 1.1.0.13: x if x ≥ 0, −x otherwise.
    pub fn abs(self) -> Rat {
        if self.num < 0 {
            -self
        } else {
            self
        }
    }

    pub fn checked_add(self, o: Rat) -> Result<Rat, RatError> {
        let g = gcd_u(self.den.unsigned_abs(), o.den.unsigned_abs()) as i128;
        let ls = o.den / g; // multiplier for self
        let lo = self.den / g; // multiplier for o
        let den = self.den.checked_mul(ls).ok_or(RatError::Overflow)?;
        let a = self.num.checked_mul(ls).ok_or(RatError::Overflow)?;
        let b = o.num.checked_mul(lo).ok_or(RatError::Overflow)?;
        match a.checked_add(b) {
            Some(sum) => Rat::new(sum, den),
            None => {
                // The sum of the numerators does not fit; if it is even and the
                // denominator is even, halve both (the value is unchanged).
                if den % 2 == 0 && (a & 1) == (b & 1) {
                    let half = (a >> 1) + (b >> 1) + (a & 1);
                    Rat::new(half, den / 2)
                } else {
                    Err(RatError::Overflow)
                }
            }
        }
    }

    pub fn checked_sub(self, o: Rat) -> Result<Rat, RatError> {
        self.checked_add(-o)
    }

    pub fn checked_mul(self, o: Rat) -> Result<Rat, RatError> {
        // cross-reduce first so that only genuinely large results overflow
        let g1 = gcd_u(self.num.unsigned_abs(), o.den.unsigned_abs()).max(1) as i128;
        let g2 = gcd_u(o.num.unsigned_abs(), self.den.unsigned_abs()).max(1) as i128;
        let n = (self.num / g1)
            .checked_mul(o.num / g2)
            .ok_or(RatError::Overflow)?;
        let d = (self.den / g2)
            .checked_mul(o.den / g1)
            .ok_or(RatError::Overflow)?;
        Rat::new(n, d)
    }
}

/// Exact comparison of `a/b` and `c/d` (`b, d > 0`) without overflow.
fn cmp_frac(mut a: i128, mut b: i128, mut c: i128, mut d: i128) -> Ordering {
    loop {
        let (qa, qc) = (a.div_euclid(b), c.div_euclid(d));
        if qa != qc {
            return qa.cmp(&qc);
        }
        let (ra, rc) = (a.rem_euclid(b), c.rem_euclid(d));
        match (ra == 0, rc == 0) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
        // ra/b vs rc/d (both in (0,1)) is the reverse of b/ra vs d/rc
        (a, b, c, d) = (d, rc, b, ra);
    }
}

impl std::ops::Neg for Rat {
    type Output = Rat;
    /// −x (cannot overflow: `|num| <= i128::MAX`).
    fn neg(self) -> Rat {
        Rat {
            num: -self.num,
            den: self.den,
        }
    }
}

impl Ord for Rat {
    fn cmp(&self, o: &Rat) -> Ordering {
        cmp_frac(self.num, self.den, o.num, o.den)
    }
}

impl PartialOrd for Rat {
    fn partial_cmp(&self, o: &Rat) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Rat {
    /// `5`, `-3/2` (ASCII minus).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

/// One signed decimal or integer token as (numerator, power-of-ten denominator).
fn parse_decimal(s: &str) -> Result<(i128, i128), RatError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(RatError::Invalid);
    }
    let (neg, body) = if let Some(r) = s.strip_prefix('-').or_else(|| s.strip_prefix('\u{2212}')) {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let (int_part, frac_part) = match body.split_once('.') {
        Some((i, f)) => (i, f),
        None => (body, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        return Err(RatError::Invalid);
    }
    if !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(RatError::Invalid);
    }
    if int_part.len() + frac_part.len() > MAX_DIGITS {
        return Err(RatError::TooLong);
    }
    let mut n: i128 = 0;
    for b in int_part.bytes().chain(frac_part.bytes()) {
        n = n * 10 + i128::from(b - b'0'); // at most 30 digits: below 10^30
    }
    let mut d: i128 = 1;
    for _ in 0..frac_part.len() {
        d *= 10;
    }
    Ok((if neg { -n } else { n }, d))
}

/// Parse "−3", "7/4", "-0.25", "  5 ", "1/-2". Accepts ASCII `-` and the
/// minus sign `−` (U+2212). Rejects "", "1/0", "abc", and parts over 30 digits.
pub fn parse_rat(s: &str) -> Result<Rat, RatError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(RatError::Empty);
    }
    match s.split_once('/') {
        None => {
            let (n, d) = parse_decimal(s)?;
            Rat::new(n, d)
        }
        Some((a, b)) => {
            if b.contains('/') {
                return Err(RatError::Invalid);
            }
            let (an, ad) = parse_decimal(a)?;
            let (bn, bd) = parse_decimal(b)?;
            if bn == 0 {
                return Err(RatError::ZeroDenominator);
            }
            // (an/ad) / (bn/bd) = an*bd / (ad*bn)
            let n = an.checked_mul(bd).ok_or(RatError::Overflow)?;
            let d = ad.checked_mul(bn).ok_or(RatError::Overflow)?;
            Rat::new(n, d)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rat {
        Rat::new(n, d).unwrap()
    }

    #[test]
    fn normalisation() {
        assert_eq!(r(6, -4), r(-3, 2));
        assert_eq!((r(6, -4).num(), r(6, -4).den()), (-3, 2));
        assert_eq!((r(0, 5).num(), r(0, 5).den()), (0, 1));
        assert_eq!((r(0, -5).num(), r(0, -5).den()), (0, 1));
        assert_eq!(r(-6, -4), r(3, 2));
        assert_eq!(Rat::new(1, 0), Err(RatError::ZeroDenominator));
        assert_eq!(Rat::new(0, 0), Err(RatError::ZeroDenominator));
        assert_eq!(Rat::new(i128::MIN, 1), Err(RatError::Overflow));
        assert_eq!(Rat::new(1, i128::MIN), Err(RatError::Overflow));
        assert_eq!(Rat::new(i128::MIN, i128::MIN), Ok(Rat::from_i64(1)));
        assert_eq!(Rat::new(i128::MIN, 2).map(|x| x.den()), Ok(1));
        assert_eq!(Rat::from_i64(i64::MIN).num(), i128::from(i64::MIN));
        assert_eq!(Rat::from_int(i128::MAX).map(|x| x.num()), Ok(i128::MAX));
    }

    #[test]
    fn parse_good() {
        assert_eq!(parse_rat("−3"), Ok(r(-3, 1)));
        assert_eq!(parse_rat("-3"), Ok(r(-3, 1)));
        assert_eq!(parse_rat("+3"), Ok(r(3, 1)));
        assert_eq!(parse_rat("7/4"), Ok(r(7, 4)));
        assert_eq!(parse_rat("-0.25"), Ok(r(-1, 4)));
        assert_eq!(parse_rat("  \t 5 "), Ok(r(5, 1)));
        assert_eq!(parse_rat("0"), Ok(Rat::ZERO));
        assert_eq!(parse_rat("-0"), Ok(Rat::ZERO));
        assert_eq!(parse_rat("0/5"), Ok(Rat::ZERO));
        assert_eq!(parse_rat("6/-4"), Ok(r(-3, 2)));
        assert_eq!(parse_rat(" 3 / 6 "), Ok(r(1, 2)));
        assert_eq!(parse_rat(".5"), Ok(r(1, 2)));
        assert_eq!(parse_rat("2."), Ok(r(2, 1)));
        assert_eq!(parse_rat("1.5/0.5"), Ok(r(3, 1)));
        assert_eq!(parse_rat("−7/4"), Ok(r(-7, 4)));
    }

    #[test]
    fn parse_bad() {
        assert_eq!(parse_rat(""), Err(RatError::Empty));
        assert_eq!(parse_rat("   "), Err(RatError::Empty));
        assert_eq!(parse_rat("1/0"), Err(RatError::ZeroDenominator));
        assert_eq!(parse_rat("0/0"), Err(RatError::ZeroDenominator));
        assert_eq!(parse_rat("1/0.0"), Err(RatError::ZeroDenominator));
        for bad in [
            "abc", "-", ".", "1/", "/2", "1/2/3", "1e5", "--1", "1 2", "0x10", "3/x", "1.2.3",
        ] {
            assert_eq!(parse_rat(bad), Err(RatError::Invalid), "{bad}");
        }
        let thirty = "9".repeat(30);
        let thirty_one = "9".repeat(31);
        assert!(parse_rat(&thirty).is_ok());
        assert_eq!(parse_rat(&thirty_one), Err(RatError::TooLong));
        assert_eq!(parse_rat(&format!("-{thirty_one}")), Err(RatError::TooLong));
        assert_eq!(
            parse_rat(&format!("1/{thirty_one}")),
            Err(RatError::TooLong)
        );
        assert_eq!(
            parse_rat(&format!("0.{}", "1".repeat(31))),
            Err(RatError::TooLong)
        );
        // two 30-digit parts whose cross product overflows: Err, not panic
        assert_eq!(
            parse_rat(&format!("{thirty}/{thirty}")),
            Ok(Rat::from_i64(1))
        );
        let p = "1".repeat(30);
        let q = "3".repeat(30);
        assert!(parse_rat(&format!("{p}.{}/{q}", "1")).is_err());
        // non-ASCII garbage is rejected, never panics
        assert_eq!(parse_rat("٣"), Err(RatError::Invalid));
        assert_eq!(parse_rat("½"), Err(RatError::Invalid));
    }

    #[test]
    fn arithmetic_small_grid_matches_cross_multiplication() {
        for a in -12i128..=12 {
            for b in 1i128..=6 {
                for c in -12i128..=12 {
                    for d in 1i128..=6 {
                        let x = r(a, b);
                        let y = r(c, d);
                        assert_eq!(x.checked_add(y), Ok(r(a * d + c * b, b * d)));
                        assert_eq!(x.checked_sub(y), Ok(r(a * d - c * b, b * d)));
                        assert_eq!(x.checked_mul(y), Ok(r(a * c, b * d)));
                        assert_eq!(x.cmp(&y), (a * d).cmp(&(c * b)), "{a}/{b} vs {c}/{d}");
                        assert_eq!(x == y, a * d == c * b);
                    }
                }
            }
        }
    }

    #[test]
    fn neg_abs_signum() {
        assert_eq!(-r(3, 2), r(-3, 2));
        assert_eq!(-Rat::ZERO, Rat::ZERO);
        assert_eq!(r(-3, 2).abs(), r(3, 2));
        assert_eq!(r(3, 2).abs(), r(3, 2));
        assert_eq!(Rat::ZERO.abs(), Rat::ZERO);
        let big = Rat::new(i128::MAX, 1).unwrap();
        assert_eq!((-big).abs(), big);
        assert_eq!(
            (r(-1, 3).signum(), Rat::ZERO.signum(), r(1, 3).signum()),
            (-1, 0, 1)
        );
        assert!(r(4, 2).is_integer() && !r(1, 2).is_integer());
        assert_eq!(
            format!("{} {} {}", r(-3, 2), r(4, 2), Rat::ZERO),
            "-3/2 2 0"
        );
        assert!((r(-3, 2).to_f64() + 1.5).abs() < 1e-12);
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let big = Rat::new(i128::MAX, 1).unwrap();
        assert_eq!(big.checked_add(big), Err(RatError::Overflow));
        assert_eq!((-big).checked_sub(big), Err(RatError::Overflow));
        assert_eq!(big.checked_mul(big), Err(RatError::Overflow));
        assert_eq!(big.checked_mul(r(1, 2)).map(|x| x.den()), Ok(2));
        let tiny = Rat::new(1, i128::MAX).unwrap();
        assert_eq!(tiny.checked_mul(tiny), Err(RatError::Overflow));
        assert_eq!(
            tiny.checked_add(Rat::new(1, i128::MAX - 1).unwrap()),
            Err(RatError::Overflow)
        );
        // cancelling large values still works
        assert_eq!(big.checked_sub(big), Ok(Rat::ZERO));
        assert_eq!(
            big.checked_mul(Rat::new(1, i128::MAX).unwrap()),
            Ok(Rat::from_i64(1))
        );
    }

    #[test]
    fn comparison_never_overflows() {
        let a = Rat::new(i128::MAX, i128::MAX - 1).unwrap();
        let b = Rat::new(i128::MAX - 1, i128::MAX - 2).unwrap();
        // a = 1 + 1/(M-1), b = 1 + 1/(M-2): b is larger
        assert!(a < b && b > a && a == a);
        let m = Rat::new(-i128::MAX, 1).unwrap();
        let p = Rat::new(i128::MAX, 1).unwrap();
        assert!(m < p && m < Rat::ZERO && p > Rat::ZERO);
        assert!(Rat::new(-1, i128::MAX).unwrap() < Rat::ZERO);
        assert!(Rat::new(-1, 2).unwrap() > Rat::new(-2, 3).unwrap());
    }
}
