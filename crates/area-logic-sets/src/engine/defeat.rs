//! "Defeat the candidate" (Notes §1.6): the two small computations behind
//! Proposition 1.6.0.4 (no smallest positive real number) and Proposition 1.6.0.2
//! (an irrational times a non-zero rational is irrational, here with `√2`).
//!
//! Nothing here panics; bad input is an `Err` that says what is wrong.

use super::rational::{halve, Frac, Parity, RationalError};

/// Why a candidate or a pretend-product was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefeatError {
    /// The candidate for "smallest positive" is 0 or negative.
    NotPositive { zero: bool },
    /// `q = a/b` with `a = 0`: then `q = 0`, and the argument divides by `a`.
    QIsZero,
    /// `b = 0`.
    ZeroB,
    /// `s = 0`.
    ZeroS,
    /// Some number is too large for exact arithmetic.
    TooLarge,
}

impl std::fmt::Display for DefeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DefeatError::NotPositive { zero: true } => write!(
                f,
                "0 is not a positive number, so it cannot be a candidate for the smallest positive one."
            ),
            DefeatError::NotPositive { zero: false } => write!(
                f,
                "A candidate must be positive: a negative number is not even in the running."
            ),
            DefeatError::QIsZero => write!(
                f,
                "q = a/b must be non-zero: with a = 0 we get q = 0, and then the proof would have to divide by 0."
            ),
            DefeatError::ZeroB => write!(f, "The denominator b of q cannot be 0."),
            DefeatError::ZeroS => write!(f, "The denominator s cannot be 0."),
            DefeatError::TooLarge => write!(
                f,
                "That number is too large (keep every integer within 10^9 in absolute value)."
            ),
        }
    }
}

impl std::error::Error for DefeatError {}

fn conv(e: RationalError) -> DefeatError {
    match e {
        RationalError::ZeroDenominator => DefeatError::ZeroB,
        _ => DefeatError::TooLarge,
    }
}

/// The answer to a candidate `c > 0`: its half `h = c/2` satisfies `0 < h < c`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Challenge {
    pub candidate: Frac,
    pub challenger: Frac,
}

/// Defeat a candidate: the half of a positive fraction is smaller and still positive.
pub fn challenge(candidate: Frac) -> Result<Challenge, DefeatError> {
    if candidate.num <= 0 {
        return Err(DefeatError::NotPositive {
            zero: candidate.num == 0,
        });
    }
    let challenger = halve(candidate).map_err(conv)?;
    Ok(Challenge {
        candidate,
        challenger,
    })
}

/// `c, c/2, c/4, …` with `steps` halvings (at most 20), every entry positive and smaller than the one before.
pub fn halving_chain(candidate: Frac, steps: usize) -> Result<Vec<Frac>, DefeatError> {
    challenge(candidate)?;
    let mut v = vec![candidate];
    let mut cur = candidate;
    for _ in 0..steps.min(20) {
        cur = halve(cur).map_err(conv)?;
        v.push(cur);
    }
    Ok(v)
}

/// The pretend-product of Proposition 1.6.0.2 for `x = √2`:
/// assume `√2·(a/b) = r/s`; then `√2 = rb/(as)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pretend {
    pub a: i64,
    pub b: i64,
    pub r: i64,
    pub s: i64,
    /// The unreduced numerator `r·b` and denominator `a·s` (denominator may be negative; it is never 0).
    pub numer: i128,
    pub denom: i128,
    /// `rb/(as)` in lowest terms, `den > 0`.
    pub solved: Frac,
    /// `p² − 2q²` for the reduced `p/q = rb/(as)`; never 0 (Theorem 1.6.0.3).
    pub near_miss: i128,
    pub parity_p: Parity,
    pub parity_q: Parity,
}

/// Solve `√2 = rb/(as)` from the pretended `√2·(a/b) = r/s`.
/// Errors: `b = 0`, `s = 0`, `a = 0` (q must be non-zero), or an input above 10^9 in absolute value.
pub fn pretend_product(a: i64, b: i64, r: i64, s: i64) -> Result<Pretend, DefeatError> {
    let lim = super::rational::INPUT_LIMIT as u64;
    if [a, b, r, s].iter().any(|n| n.unsigned_abs() > lim) {
        return Err(DefeatError::TooLarge);
    }
    if b == 0 {
        return Err(DefeatError::ZeroB);
    }
    if s == 0 {
        return Err(DefeatError::ZeroS);
    }
    if a == 0 {
        return Err(DefeatError::QIsZero);
    }
    let q = Frac::new(a, b).map_err(conv)?;
    let rs = Frac::new(r, s).map_err(conv)?;
    let solved = rs.div(q).map_err(conv)?;
    let (p, qq) = (i128::from(solved.num), i128::from(solved.den));
    Ok(Pretend {
        a,
        b,
        r,
        s,
        numer: i128::from(r) * i128::from(b),
        denom: i128::from(a) * i128::from(s),
        solved,
        near_miss: p * p - 2 * qq * qq,
        parity_p: Parity::of(solved.num),
        parity_q: Parity::of(solved.den),
    })
}

/// Greatest common divisor of the two unreduced entries, for display ("divide both by …").
pub fn reduction_gcd(p: &Pretend) -> u128 {
    let (n, d) = (p.numer.unsigned_abs(), p.denom.unsigned_abs());
    let (mut x, mut y) = (n, d);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(n: i64, d: i64) -> Frac {
        Frac::new(n, d).unwrap()
    }

    #[test]
    fn thousandth_halves_to_two_thousandth() {
        let c = challenge(f(1, 1000)).unwrap();
        assert_eq!(c.challenger, f(1, 2000));
        assert!(c.challenger > Frac::ZERO && c.challenger < c.candidate);
    }

    #[test]
    fn challenge_rejects_zero_and_negative() {
        assert_eq!(
            challenge(Frac::ZERO),
            Err(DefeatError::NotPositive { zero: true })
        );
        assert_eq!(
            challenge(f(-1, 3)),
            Err(DefeatError::NotPositive { zero: false })
        );
    }

    #[test]
    fn challenge_chain_holds_for_many_fractions() {
        for n in 1..=60 {
            for d in 1..=60 {
                let c = f(n, d);
                let h = challenge(c).unwrap().challenger;
                assert!(Frac::ZERO < h && h < c, "{n}/{d}");
                assert_eq!(h.add(h).unwrap(), c);
            }
        }
        // extreme sizes
        let tiny = f(1, 1_000_000_000);
        assert_eq!(
            challenge(tiny).unwrap().challenger,
            Frac {
                num: 1,
                den: 2_000_000_000
            }
        );
        let big = f(1_000_000_000, 1);
        assert_eq!(challenge(big).unwrap().challenger, f(500_000_000, 1));
        let odd = f(999_999_999, 1);
        assert_eq!(challenge(odd).unwrap().challenger.to_text(), "999999999/2");
    }

    #[test]
    fn halving_chain_is_strictly_decreasing() {
        let v = halving_chain(f(3, 7), 5).unwrap();
        assert_eq!(v.len(), 6);
        assert_eq!(v[5], f(3, 224));
        assert!(v.windows(2).all(|w| Frac::ZERO < w[1] && w[1] < w[0]));
        assert_eq!(halving_chain(f(3, 7), 1000).unwrap().len(), 21);
        assert!(halving_chain(Frac::ZERO, 3).is_err());
    }

    #[test]
    fn pretend_solves_for_sqrt2() {
        // q = 3/4, pretend r/s = 5/6: sqrt2 = (5*4)/(3*6) = 20/18 = 10/9
        let p = pretend_product(3, 4, 5, 6).unwrap();
        assert_eq!((p.numer, p.denom), (20, 18));
        assert_eq!(p.solved, f(10, 9));
        assert_eq!(reduction_gcd(&p), 2);
        assert_eq!(p.near_miss, 100 - 162);
    }

    #[test]
    fn pretend_signs_and_zero_numerator() {
        let p = pretend_product(-3, 4, 5, 6).unwrap();
        assert_eq!(p.solved, f(-10, 9));
        let p = pretend_product(3, -4, 5, -6).unwrap();
        assert_eq!(p.solved, f(10, 9));
        let p = pretend_product(2, 3, 0, 5).unwrap();
        assert_eq!(p.solved, Frac::ZERO);
        assert_eq!(p.near_miss, -2);
    }

    #[test]
    fn pretend_rejects_bad_input() {
        assert_eq!(pretend_product(0, 5, 1, 2), Err(DefeatError::QIsZero));
        assert_eq!(pretend_product(0, 0, 1, 2), Err(DefeatError::ZeroB));
        assert_eq!(pretend_product(1, 5, 1, 0), Err(DefeatError::ZeroS));
        assert_eq!(
            pretend_product(1_000_000_001, 1, 1, 1),
            Err(DefeatError::TooLarge)
        );
        assert_eq!(
            pretend_product(i64::MIN, 1, 1, 1),
            Err(DefeatError::TooLarge)
        );
    }

    #[test]
    fn pretend_never_gives_zero_near_miss_brute_force() {
        for a in -12..=12i64 {
            for b in -12..=12i64 {
                for r in -12..=12i64 {
                    for s in -12..=12i64 {
                        match pretend_product(a, b, r, s) {
                            Ok(p) => {
                                assert_ne!(p.near_miss, 0, "{a} {b} {r} {s}");
                                // cross-check against floats: (r b)/(a s) = (r/s)/(a/b)
                                let x = (r as f64 * b as f64) / (a as f64 * s as f64);
                                let y = p.solved.num as f64 / p.solved.den as f64;
                                assert!((x - y).abs() < 1e-9);
                                assert!(
                                    !(p.parity_p == Parity::Even && p.parity_q == Parity::Even)
                                );
                            }
                            Err(e) => {
                                assert!(a == 0 || b == 0 || s == 0, "{e:?}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn pretend_at_the_limits_does_not_overflow() {
        let m = 1_000_000_000;
        let p = pretend_product(m, m - 1, m - 1, m).unwrap();
        assert_ne!(p.near_miss, 0);
        let p = pretend_product(-m, 1, m, 1).unwrap();
        assert_eq!(p.solved, f(-1, 1));
        let p = pretend_product(1, m, m, 1).unwrap();
        assert_eq!(p.numer, i128::from(m) * i128::from(m));
        assert_ne!(p.near_miss, 0);
    }
}
