//! Claims and the counterexample search (Notes §1.4).
//!
//! A claim has the shape "for all variables in a domain, hypothesis implies
//! conclusion". A counterexample satisfies the hypothesis and breaks the
//! conclusion (Notes §1.4, 1.4.0.8). Claims whose statement has no separate
//! hypothesis (only a domain such as "n > 1") have the hypothesis `true`.
//!
//! Conventions (Notes §1.1): primes are integers p > 1, composite means
//! n > 1 and not prime, so 0, 1 and negatives are neither. Everything is
//! exact: values are computed in `i128`/`u128` with checked arithmetic, every
//! search is capped, and nothing here panics.

use super::defs::{classify, Primality, MAX_DIVISOR_INPUT};

/// Largest search bound for one-variable claims.
pub const MAX_BOUND_1: u32 = 10_000;
/// Largest search bound for two-variable claims.
pub const MAX_BOUND_2: u32 = 1_000;
/// Largest search bound for three-variable claims.
pub const MAX_BOUND_3: u32 = 60;
/// Trial-division cap for the numbers 2^p + 1.
pub const MAX_TRIAL: u64 = 1_000_000;
/// Largest exponent p accepted by [`ClaimId::TwoPowPlusOne`].
pub const MAX_EXPONENT: i64 = 100;

/// The claims of the counterexample hunter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClaimId {
    /// 1.4.0.8: p prime implies 2^p + 1 prime.
    TwoPowPlusOne,
    /// 1.4.0.10: no integer n > 100 is composite.
    NoCompositeAbove100,
    /// 1.4.0.12: 4 | n^2 - 1 implies 4 | n - 1.
    FourSquareMinusOne,
    /// 1.4.1.7: a | bc implies a | b or a | c (a, b, c >= 1).
    ProductSplit,
    /// 1.4.1.9: a^(b^c) = (a^b)^c (a, b, c >= 1).
    TowerPower,
    /// 1.4.1.10: each n > 1 has a prime divisor p with p^2 not dividing n.
    PrimeOnce,
    /// 1.4.1.12: one of n, n+2, n+4 is composite (n >= 1).
    TripleComposite,
    /// 1.4.1.13: m^2 - 4 is composite (m > 1).
    SquareMinusFour,
    /// True decoy (Prop 1.2.0.5): n odd implies n^2 odd.
    OddSquareOdd,
    /// True decoy (Ex 1.3.1.2): distinct primes p, q have gcd 1.
    TwoPrimesCoprime,
}

impl ClaimId {
    /// All claims, in the order the lab lists them.
    pub const ALL: [ClaimId; 10] = [
        ClaimId::TwoPowPlusOne,
        ClaimId::NoCompositeAbove100,
        ClaimId::FourSquareMinusOne,
        ClaimId::ProductSplit,
        ClaimId::TowerPower,
        ClaimId::PrimeOnce,
        ClaimId::TripleComposite,
        ClaimId::SquareMinusFour,
        ClaimId::OddSquareOdd,
        ClaimId::TwoPrimesCoprime,
    ];
}

/// One variable of a claim: its name and the accepted integer range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VarSpec {
    pub name: &'static str,
    pub min: i64,
    pub max: i64,
}

/// Static description of a claim (TeX fragments are rich-text safe).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimInfo {
    pub tex: &'static str,
    pub hypothesis_tex: &'static str,
    pub conclusion_tex: &'static str,
    pub vars: &'static [VarSpec],
    pub citation: &'static str,
    pub known_true: bool,
    pub repair_tex: Option<&'static str>,
}

const fn v(name: &'static str, min: i64, max: i64) -> VarSpec {
    VarSpec { name, min, max }
}

const TOP: i64 = MAX_DIVISOR_INPUT as i64;

static V_P: [VarSpec; 1] = [v("p", 0, MAX_EXPONENT)];
static V_N_ABOVE_100: [VarSpec; 1] = [v("n", 101, TOP)];
static V_N_ANY: [VarSpec; 1] = [v("n", i64::MIN, i64::MAX)];
static V_ABC: [VarSpec; 3] = [
    v("a", 1, i64::MAX),
    v("b", 1, i64::MAX),
    v("c", 1, i64::MAX),
];
static V_N_GT1: [VarSpec; 1] = [v("n", 2, TOP)];
static V_N_GE1: [VarSpec; 1] = [v("n", 1, TOP - 4)];
static V_M: [VarSpec; 1] = [v("m", 2, i64::MAX)];
static V_PQ: [VarSpec; 2] = [v("p", 1, TOP), v("q", 1, TOP)];

/// Description of a claim.
pub fn claim_info(id: ClaimId) -> ClaimInfo {
    match id {
        ClaimId::TwoPowPlusOne => ClaimInfo {
            tex: r"For every prime $p$, the number $2^p + 1$ is prime.",
            hypothesis_tex: r"$p$ is prime",
            conclusion_tex: r"$2^p + 1$ is prime",
            vars: &V_P,
            citation: "Notes §1.4, Prove or disprove 1.4.0.8 (p. 31)",
            known_true: false,
            repair_tex: Some(r"true for $p = 2$ (since $5$ is prime), but false for $p = 3$"),
        },
        ClaimId::NoCompositeAbove100 => ClaimInfo {
            tex: r"No integer $n > 100$ is composite.",
            hypothesis_tex: r"$n > 100$",
            conclusion_tex: r"$n$ is not composite",
            vars: &V_N_ABOVE_100,
            citation: "Notes §1.4, Prove or disprove 1.4.0.10 (p. 31)",
            known_true: false,
            repair_tex: None,
        },
        ClaimId::FourSquareMinusOne => ClaimInfo {
            tex: r"For every integer $n$: if $4 \mid n^2 - 1$ then $4 \mid n - 1$.",
            hypothesis_tex: r"$4 \mid n^2 - 1$",
            conclusion_tex: r"$4 \mid n - 1$",
            vars: &V_N_ANY,
            citation: "Notes §1.4, Prove or disprove 1.4.0.12 (p. 32)",
            known_true: false,
            repair_tex: Some(r"true with the conclusion $4 \mid n - 1$ or $4 \mid n + 1$"),
        },
        ClaimId::ProductSplit => ClaimInfo {
            tex: r"For positive integers $a, b, c$: if $a \mid bc$ then $a \mid b$ or $a \mid c$.",
            hypothesis_tex: r"$a \mid bc$",
            conclusion_tex: r"$a \mid b$ or $a \mid c$",
            vars: &V_ABC,
            citation: "Notes §1.4, Exercise 1.4.1.7 (p. 33)",
            known_true: false,
            repair_tex: Some(r"true when $a$ is prime (Proposition 1.3.0.5)"),
        },
        ClaimId::TowerPower => ClaimInfo {
            tex: r"For positive integers $a, b, c$: $a^{(b^c)} = (a^b)^c$.",
            hypothesis_tex: r"$a, b, c \ge 1$",
            conclusion_tex: r"$a^{(b^c)} = (a^b)^c$",
            vars: &V_ABC,
            citation: "Notes §1.4, Exercise 1.4.1.9 (p. 33)",
            known_true: false,
            repair_tex: Some(r"true when $a = 1$, or $c = 1$, or $b = c = 2$"),
        },
        ClaimId::PrimeOnce => ClaimInfo {
            tex: r"Every integer $n > 1$ has a prime divisor $p$ such that $p^2 \nmid n$.",
            hypothesis_tex: r"$n > 1$",
            conclusion_tex: r"some prime $p \mid n$ has $p^2 \nmid n$",
            vars: &V_N_GT1,
            citation: "Notes §1.4, Exercise 1.4.1.10 (p. 33)",
            known_true: false,
            repair_tex: Some(r"true when $n$ is squarefree"),
        },
        ClaimId::TripleComposite => ClaimInfo {
            tex: r"For every positive integer $n$, one of $n$, $n+2$, $n+4$ is composite.",
            hypothesis_tex: r"$n \ge 1$",
            conclusion_tex: r"one of $n, n+2, n+4$ is composite",
            vars: &V_N_GE1,
            citation: "Notes §1.4, Exercise 1.4.1.12 (p. 33)",
            known_true: false,
            repair_tex: Some(
                r"true for $n \ge 4$ (one of the three is a multiple of $3$ above $3$)",
            ),
        },
        ClaimId::SquareMinusFour => ClaimInfo {
            tex: r"For every integer $m > 1$, the number $m^2 - 4$ is composite.",
            hypothesis_tex: r"$m > 1$",
            conclusion_tex: r"$m^2 - 4$ is composite",
            vars: &V_M,
            citation: "Notes §1.4, Exercise 1.4.1.13 (p. 33)",
            known_true: false,
            repair_tex: Some(r"true for $m > 3$"),
        },
        ClaimId::OddSquareOdd => ClaimInfo {
            tex: r"For every integer $n$: if $n$ is odd then $n^2$ is odd.",
            hypothesis_tex: r"$n$ is odd",
            conclusion_tex: r"$n^2$ is odd",
            vars: &V_N_ANY,
            citation: "Notes §1.2, Proposition 1.2.0.5 (p. 17)",
            known_true: true,
            repair_tex: None,
        },
        ClaimId::TwoPrimesCoprime => ClaimInfo {
            tex: r"For primes $p \ne q$: $\gcd(p, q) = 1$.",
            hypothesis_tex: r"$p$ and $q$ are prime and $p \ne q$",
            conclusion_tex: r"$\gcd(p, q) = 1$",
            vars: &V_PQ,
            citation: "Notes §1.3, Exercise 1.3.1.2 (p. 26)",
            known_true: true,
            repair_tex: None,
        },
    }
}

/// Result of evaluating a claim at one tuple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub hypothesis: bool,
    pub conclusion: bool,
    /// TeX lines: the certificate for each part.
    pub why: Vec<String>,
}

impl Instance {
    /// A counterexample satisfies the hypothesis and breaks the conclusion.
    pub fn is_counterexample(&self) -> bool {
        self.hypothesis && !self.conclusion
    }
}

/// Errors of [`check`] and [`first_counterexample`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimError {
    /// Wrong number of values.
    Arity,
    /// The named variable is outside its accepted range.
    OutOfRange(&'static str),
    /// The search bound exceeds the cap for this claim.
    BoundTooLarge { cap: u32 },
    /// A primality or divisor search exceeded its cap.
    SearchCap,
    /// The bound is below the smallest value the claim is about, so nothing would be tried.
    BoundBelowDomain { min: i64 },
}

impl ClaimError {
    pub fn message(self) -> String {
        match self {
            ClaimError::Arity => "Wrong number of values for this claim.".into(),
            ClaimError::OutOfRange(n) => {
                format!("The value of {n} is outside the range the lab handles.")
            }
            ClaimError::BoundTooLarge { cap } => {
                format!("The search bound is at most {cap} for this claim.")
            }
            ClaimError::BoundBelowDomain { min } => format!(
                "The claim is only about values from {min} upward, so the search bound must be at least {min}."
            ),
            ClaimError::SearchCap => "The numbers involved are too large to test exactly.".into(),
        }
    }
}

/// Outcome of [`first_counterexample`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Search {
    Found(Vec<i64>),
    /// No counterexample with all values within the bound: evidence, not a proof.
    NoneUpTo(u32),
}

// ---------------------------------------------------------------- helpers

/// Why `n` is prime / composite / neither, as a TeX line.
fn primality_line(n: i64) -> Result<(bool, bool, String), ClaimError> {
    // returns (is_prime, is_composite, line)
    Ok(match classify(n) {
        Primality::Prime => (true, false, format!("${n}$ is prime: $n>1$ and its only positive divisors are $1$ and ${n}$")),
        Primality::Composite { a, b } => (
            false,
            true,
            format!("${n} = {a} \\cdot {b}$, so ${a}$ is a positive divisor other than $1$ and ${n}$: ${n}$ is composite"),
        ),
        Primality::Neither { .. } => (
            false,
            false,
            format!("${n} \\le 1$, so ${n}$ is neither prime nor composite"),
        ),
        _ => return Err(ClaimError::SearchCap),
    })
}

/// Smallest divisor above 1 of `2^p + 1`, found by trial division up to the cap.
/// `Ok(None)` means no divisor up to min(sqrt, cap) was found and sqrt <= cap
/// (prime); `Err` means undecided within the cap.
fn small_divisor_u128(n: u128) -> Result<Option<u128>, ClaimError> {
    let mut d: u128 = 2;
    while d * d <= n {
        if d > u128::from(MAX_TRIAL) {
            return Err(ClaimError::SearchCap);
        }
        if n.is_multiple_of(d) {
            return Ok(Some(d));
        }
        d += 1;
    }
    Ok(None)
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn factorize(n: i64) -> Vec<(u64, u32)> {
    let mut m = n.unsigned_abs();
    let mut out = Vec::new();
    let mut d = 2u64;
    while d * d <= m {
        if m.is_multiple_of(d) {
            let mut e = 0;
            while m.is_multiple_of(d) {
                m /= d;
                e += 1;
            }
            out.push((d, e));
        }
        d += 1;
    }
    if m > 1 {
        out.push((m, 1));
    }
    out
}

fn power_tex(f: &[(u64, u32)]) -> String {
    f.iter()
        .map(|&(p, e)| {
            if e == 1 {
                format!("{p}")
            } else {
                format!("{p}^{{{e}}}")
            }
        })
        .collect::<Vec<_>>()
        .join(" \\cdot ")
}

fn dv(b: i128, a: i128) -> bool {
    b != 0 && a % b == 0
}

fn tf(x: bool) -> &'static str {
    if x {
        "holds"
    } else {
        "fails"
    }
}

// ------------------------------------------------------------------ check

/// Evaluate claim `id` at `vals`. A counterexample has `hypothesis && !conclusion`.
pub fn check(id: ClaimId, vals: &[i64]) -> Result<Instance, ClaimError> {
    let info = claim_info(id);
    if vals.len() != info.vars.len() {
        return Err(ClaimError::Arity);
    }
    for (spec, &x) in info.vars.iter().zip(vals) {
        if x < spec.min || x > spec.max {
            return Err(ClaimError::OutOfRange(spec.name));
        }
    }
    match id {
        ClaimId::TwoPowPlusOne => {
            let p = vals[0];
            let (is_p, _, pline) = primality_line(p)?;
            let mut why = vec![pline];
            // p <= 100 here, so 2^p + 1 fits in u128 (p <= 127 would).
            let n: u128 = (1u128 << p) + 1;
            let concl = match small_divisor_u128(n)? {
                Some(d) => {
                    why.push(format!("$2^{{{p}}} + 1 = {n} = {d} \\cdot {}$, so ${d}$ is a positive divisor other than $1$ and ${n}$: it is composite", n / d));
                    false
                }
                None => {
                    why.push(format!("$2^{{{p}}} + 1 = {n}$ has no divisor between $2$ and its square root: it is prime"));
                    true
                }
            };
            Ok(Instance {
                hypothesis: is_p,
                conclusion: concl,
                why,
            })
        }
        ClaimId::NoCompositeAbove100 => {
            let n = vals[0];
            let (_, comp, line) = primality_line(n)?;
            Ok(Instance {
                hypothesis: true,
                conclusion: !comp,
                why: vec![format!("${n} > 100$"), line],
            })
        }
        ClaimId::FourSquareMinusOne => {
            let n = i128::from(vals[0]);
            let sq = n * n - 1;
            let hyp = dv(4, sq);
            let concl = dv(4, n - 1);
            Ok(Instance {
                hypothesis: hyp,
                conclusion: concl,
                why: vec![
                    format!(
                        "$n^2 - 1 = {sq}$, and $4$ {} it",
                        if hyp { "divides" } else { "does not divide" }
                    ),
                    format!(
                        "$n - 1 = {}$, and $4$ {} it",
                        n - 1,
                        if concl { "divides" } else { "does not divide" }
                    ),
                ],
            })
        }
        ClaimId::ProductSplit => {
            let (a, b, c) = (
                i128::from(vals[0]),
                i128::from(vals[1]),
                i128::from(vals[2]),
            );
            let prod = b * c;
            let hyp = dv(a, prod);
            let (ab, ac) = (dv(a, b), dv(a, c));
            Ok(Instance {
                hypothesis: hyp,
                conclusion: ab || ac,
                why: vec![
                    format!(
                        "$bc = {prod}$, and ${a}$ {} it",
                        if hyp { "divides" } else { "does not divide" }
                    ),
                    format!("${a} \\mid {b}$ {}; ${a} \\mid {c}$ {}", tf(ab), tf(ac)),
                ],
            })
        }
        ClaimId::TowerPower => {
            let (a, b, c) = (vals[0], vals[1], vals[2]);
            let (eq, line) = tower_equal(a, b, c);
            Ok(Instance {
                hypothesis: true,
                conclusion: eq,
                why: vec![line],
            })
        }
        ClaimId::PrimeOnce => {
            let n = vals[0];
            let f = factorize(n);
            let once = f.iter().find(|&&(_, e)| e == 1).map(|&(p, _)| p);
            let fact = format!("${n} = {}$", power_tex(&f));
            let line = match once {
                Some(p) => {
                    format!("the prime ${p}$ divides ${n}$ exactly once, so ${p}^2 \\nmid {n}$")
                }
                None => "every prime divisor appears at least twice, so its square divides $n$"
                    .to_string(),
            };
            Ok(Instance {
                hypothesis: true,
                conclusion: once.is_some(),
                why: vec![fact, line],
            })
        }
        ClaimId::TripleComposite => {
            let n = vals[0];
            let mut why = Vec::new();
            let mut any = false;
            for k in [n, n + 2, n + 4] {
                let (_, comp, line) = primality_line(k)?;
                any |= comp;
                why.push(line);
            }
            Ok(Instance {
                hypothesis: true,
                conclusion: any,
                why,
            })
        }
        ClaimId::SquareMinusFour => {
            let m = vals[0];
            let val = i128::from(m) * i128::from(m) - 4;
            let (comp, line) = if m >= 4 {
                (
                    true,
                    format!(
                        "$m^2 - 4 = {val} = {} \\cdot {}$ with $1 < {} < {}$: it is composite",
                        m - 2,
                        i128::from(m) + 2,
                        m - 2,
                        i128::from(m) + 2
                    ),
                )
            } else {
                // m = 2 gives 0, m = 3 gives 5.
                let (_, c, l) = primality_line(val as i64)?;
                (c, format!("$m^2 - 4 = {val}$: {l}"))
            };
            Ok(Instance {
                hypothesis: true,
                conclusion: comp,
                why: vec![line],
            })
        }
        ClaimId::OddSquareOdd => {
            let n = i128::from(vals[0]);
            let sq = n * n;
            let (ho, co) = (n.rem_euclid(2) == 1, sq.rem_euclid(2) == 1);
            Ok(Instance {
                hypothesis: ho,
                conclusion: co,
                why: vec![
                    format!("${n}$ is {}", if ho { "odd" } else { "even" }),
                    format!("$n^2 = {sq}$ is {}", if co { "odd" } else { "even" }),
                ],
            })
        }
        ClaimId::TwoPrimesCoprime => {
            let (p, q) = (vals[0], vals[1]);
            let (pp, _, l1) = primality_line(p)?;
            let (qp, _, l2) = primality_line(q)?;
            let hyp = pp && qp && p != q;
            let g = gcd_u64(p.unsigned_abs(), q.unsigned_abs());
            let mut why = vec![l1, l2];
            if p == q {
                why.push(format!("$p = q = {p}$, so $p \\ne q$ fails"));
            }
            why.push(format!("$\\gcd({p}, {q}) = {g}$"));
            Ok(Instance {
                hypothesis: hyp,
                conclusion: g == 1,
                why,
            })
        }
    }
}

/// Is a^(b^c) = (a^b)^c? Compares exponents b^c and b*c; never builds a^(b^c).
fn tower_equal(a: i64, b: i64, c: i64) -> (bool, String) {
    if a == 1 {
        return (true, "$a = 1$: both sides equal $1$".to_string());
    }
    let bc = u128::from(b.unsigned_abs()) * u128::from(c.unsigned_abs());
    let pow = u32::try_from(c)
        .ok()
        .and_then(|e| (b as u128).checked_pow(e))
        .or(if b == 1 { Some(1) } else { None });
    // For a >= 2 the map x -> a^x is injective, so the sides agree iff b^c = b*c.
    match pow {
        Some(bp) => {
            let eq = bp == bc;
            (
                eq,
                format!(
                    "$a^{{(b^c)}} = {a}^{{{bp}}}$ and $(a^b)^c = {a}^{{{bc}}}$; the exponents ${bp}$ and ${bc}$ are {}",
                    if eq { "equal, so the sides agree" } else { "different, so the sides differ" }
                ),
            )
        }
        None => (
            false,
            format!("$b^c$ exceeds $2^{{128}}$ while $bc = {bc}$ is smaller, so the exponents of ${a}$ differ and the sides differ"),
        ),
    }
}

// ----------------------------------------------------------------- search

/// Search order, caps and the first tuple that is a counterexample.
///
/// One variable over the integers: `0, 1, -1, 2, -2, ...` up to `|v| <= bound`.
/// One variable with a lower bound: ascending from the minimum up to `v <= bound`.
/// Several variables: by maximum coordinate, then lexicographically (all values
/// from each variable's minimum up to the bound). Caps: 10 000 (one variable,
/// 100 for [`ClaimId::TwoPowPlusOne`]), 1 000 (two), 60 (three).
pub fn first_counterexample(id: ClaimId, bound: u32) -> Result<Search, ClaimError> {
    let info = claim_info(id);
    let n = info.vars.len();
    let mut cap = match n {
        1 => MAX_BOUND_1,
        2 => MAX_BOUND_2,
        _ => MAX_BOUND_3,
    };
    if id == ClaimId::TwoPowPlusOne {
        cap = MAX_EXPONENT as u32;
    }
    if bound > cap {
        return Err(ClaimError::BoundTooLarge { cap });
    }
    let b = i64::from(bound);
    if n == 1 {
        let spec = info.vars[0];
        if spec.min == i64::MIN {
            if is_cx(id, &[0])? {
                return Ok(Search::Found(vec![0]));
            }
            for k in 1..=b {
                for x in [k, -k] {
                    if is_cx(id, &[x])? {
                        return Ok(Search::Found(vec![x]));
                    }
                }
            }
        } else {
            if b < spec.min && spec.min > 1 {
                return Err(ClaimError::BoundBelowDomain { min: spec.min });
            }
            let hi = b.min(spec.max);
            let mut x = spec.min;
            while x <= hi {
                if is_cx(id, &[x])? {
                    return Ok(Search::Found(vec![x]));
                }
                x += 1;
            }
        }
        return Ok(Search::NoneUpTo(bound));
    }
    // several variables: maximum coordinate k = min..=bound, lexicographic inside
    let lo = info.vars.iter().map(|s| s.min).max().unwrap_or(0);
    let mut cur = vec![0i64; n];
    for k in lo..=b {
        if enumerate(id, &info, lo, k, 0, false, &mut cur)? {
            return Ok(Search::Found(cur));
        }
    }
    Ok(Search::NoneUpTo(bound))
}

fn is_cx(id: ClaimId, vals: &[i64]) -> Result<bool, ClaimError> {
    Ok(check(id, vals)?.is_counterexample())
}

/// Lexicographic enumeration of tuples in [lo, k]^n with maximum exactly k.
fn enumerate(
    id: ClaimId,
    info: &ClaimInfo,
    lo: i64,
    k: i64,
    i: usize,
    hit: bool,
    cur: &mut Vec<i64>,
) -> Result<bool, ClaimError> {
    let n = info.vars.len();
    let from = if i == n - 1 && !hit { k } else { lo };
    for x in from..=k {
        cur[i] = x;
        let h = hit || x == k;
        if i == n - 1 {
            if h && is_cx(id, cur)? {
                return Ok(true);
            }
        } else if enumerate(id, info, lo, k, i + 1, h, cur)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_prime(n: i64) -> bool {
        n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }
    fn naive_composite(n: i64) -> bool {
        n > 1 && !naive_prime(n)
    }

    /// Independent statement of each claim: Some(true) iff counterexample.
    fn naive_cx(id: ClaimId, x: &[i64]) -> bool {
        match id {
            ClaimId::TwoPowPlusOne => {
                let p = x[0];
                let n = (1i128 << p) + 1;
                let np = n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0);
                naive_prime(p) && !np
            }
            ClaimId::NoCompositeAbove100 => naive_composite(x[0]),
            ClaimId::FourSquareMinusOne => {
                let n = x[0];
                (n * n - 1).rem_euclid(4) == 0 && (n - 1).rem_euclid(4) != 0
            }
            ClaimId::ProductSplit => {
                let (a, b, c) = (x[0], x[1], x[2]);
                (b * c) % a == 0 && b % a != 0 && c % a != 0
            }
            ClaimId::TowerPower => {
                let (a, b, c) = (x[0] as u128, x[1] as u32, x[2] as u32);
                // small values only: compare a^(b^c) with a^(b*c) literally
                let l = a.checked_pow(b.pow(c));
                let r = a.checked_pow(b * c);
                match (l, r) {
                    (Some(l), Some(r)) => l != r,
                    _ => panic!("naive test window too large"),
                }
            }
            ClaimId::PrimeOnce => {
                let n = x[0];
                !(2..=n).any(|p| naive_prime(p) && n % p == 0 && n % (p * p) != 0)
            }
            ClaimId::TripleComposite => {
                let n = x[0];
                !(naive_composite(n) || naive_composite(n + 2) || naive_composite(n + 4))
            }
            ClaimId::SquareMinusFour => !naive_composite(x[0] * x[0] - 4),
            ClaimId::OddSquareOdd => x[0].rem_euclid(2) == 1 && (x[0] * x[0]).rem_euclid(2) == 0,
            ClaimId::TwoPrimesCoprime => {
                let (p, q) = (x[0], x[1]);
                let g = (1..=p.min(q))
                    .rev()
                    .find(|d| p % d == 0 && q % d == 0)
                    .unwrap_or(0);
                naive_prime(p) && naive_prime(q) && p != q && g != 1
            }
        }
    }

    fn naive_first(id: ClaimId, bound: i64) -> Option<Vec<i64>> {
        let n = claim_info(id).vars.len();
        let mut tuples: Vec<Vec<i64>> = Vec::new();
        match n {
            1 => {
                let mn = claim_info(id).vars[0].min;
                let xs: Vec<i64> = if mn == i64::MIN {
                    std::iter::once(0)
                        .chain((1..=bound).flat_map(|k| [k, -k]))
                        .collect()
                } else {
                    (mn..=bound).collect()
                };
                tuples.extend(xs.into_iter().map(|x| vec![x]));
            }
            2 => {
                for a in 1..=bound {
                    for b in 1..=bound {
                        tuples.push(vec![a, b]);
                    }
                }
                tuples.sort_by_key(|t| (*t.iter().max().unwrap(), t.clone()));
            }
            _ => {
                for a in 1..=bound {
                    for b in 1..=bound {
                        for c in 1..=bound {
                            tuples.push(vec![a, b, c]);
                        }
                    }
                }
                tuples.sort_by_key(|t| (*t.iter().max().unwrap(), t.clone()));
            }
        }
        tuples.into_iter().find(|t| naive_cx(id, t))
    }

    fn found(id: ClaimId, bound: u32) -> Option<Vec<i64>> {
        match first_counterexample(id, bound).unwrap() {
            Search::Found(v) => Some(v),
            Search::NoneUpTo(b) => {
                assert_eq!(b, bound);
                None
            }
        }
    }

    #[test]
    fn expected_firsts() {
        let want: [(ClaimId, Option<Vec<i64>>, u32); 10] = [
            (ClaimId::TwoPowPlusOne, Some(vec![3]), 100),
            (ClaimId::NoCompositeAbove100, Some(vec![102]), 500),
            (ClaimId::FourSquareMinusOne, Some(vec![-1]), 500),
            (ClaimId::ProductSplit, Some(vec![4, 2, 2]), 12),
            (ClaimId::TowerPower, Some(vec![2, 1, 2]), 6),
            (ClaimId::PrimeOnce, Some(vec![4]), 500),
            (ClaimId::TripleComposite, Some(vec![1]), 500),
            (ClaimId::SquareMinusFour, Some(vec![2]), 500),
            (ClaimId::OddSquareOdd, None, 1000),
            (ClaimId::TwoPrimesCoprime, None, 40),
        ];
        for (id, expect, bound) in want {
            assert_eq!(found(id, bound), expect, "{id:?}");
        }
    }

    #[test]
    fn naive_search_agrees() {
        // TowerPower: naive literal powers overflow quickly, so a small window.
        let windows: [(ClaimId, i64); 10] = [
            (ClaimId::TwoPowPlusOne, 60),
            (ClaimId::NoCompositeAbove100, 300),
            (ClaimId::FourSquareMinusOne, 300),
            (ClaimId::ProductSplit, 10),
            (ClaimId::TowerPower, 3),
            (ClaimId::PrimeOnce, 300),
            (ClaimId::TripleComposite, 300),
            (ClaimId::SquareMinusFour, 300),
            (ClaimId::OddSquareOdd, 200),
            (ClaimId::TwoPrimesCoprime, 30),
        ];
        for (id, w) in windows {
            let mine = found(id, w as u32);
            assert_eq!(mine, naive_first(id, w), "{id:?}");
        }
    }

    #[test]
    fn check_agrees_with_naive_on_window() {
        for x in -40..=40 {
            assert_eq!(
                is_cx(ClaimId::FourSquareMinusOne, &[x]).unwrap(),
                naive_cx(ClaimId::FourSquareMinusOne, &[x])
            );
            assert!(!is_cx(ClaimId::OddSquareOdd, &[x]).unwrap());
        }
        for p in 0..=60 {
            assert_eq!(
                is_cx(ClaimId::TwoPowPlusOne, &[p]).unwrap(),
                naive_cx(ClaimId::TwoPowPlusOne, &[p]),
                "p={p}"
            );
        }
        for n in 2..=400 {
            assert_eq!(
                is_cx(ClaimId::PrimeOnce, &[n]).unwrap(),
                naive_cx(ClaimId::PrimeOnce, &[n])
            );
            assert_eq!(
                is_cx(ClaimId::SquareMinusFour, &[n]).unwrap(),
                naive_cx(ClaimId::SquareMinusFour, &[n])
            );
        }
        for n in 1..=400 {
            assert_eq!(
                is_cx(ClaimId::TripleComposite, &[n]).unwrap(),
                naive_cx(ClaimId::TripleComposite, &[n])
            );
        }
        for a in 1..=3 {
            for b in 1..=3 {
                for c in 1..=3 {
                    assert_eq!(
                        is_cx(ClaimId::TowerPower, &[a, b, c]).unwrap(),
                        naive_cx(ClaimId::TowerPower, &[a, b, c]),
                        "{a} {b} {c}"
                    );
                }
            }
        }
    }

    #[test]
    fn lab_scenarios_for_two_pow() {
        let i = check(ClaimId::TwoPowPlusOne, &[2]).unwrap();
        assert!(i.hypothesis && i.conclusion && !i.is_counterexample());
        let i = check(ClaimId::TwoPowPlusOne, &[4]).unwrap();
        assert!(!i.hypothesis && i.conclusion); // 17 is prime, 4 is not
        let i = check(ClaimId::TwoPowPlusOne, &[3]).unwrap();
        assert!(i.is_counterexample());
        assert!(i.why.iter().any(|l| l.contains("3 \\cdot 3")));
        // exact at the cap: 2^100 + 1 is composite (17 divides it)
        let i = check(ClaimId::TwoPowPlusOne, &[100]).unwrap();
        assert!(!i.hypothesis && !i.conclusion);
        let i = check(ClaimId::TwoPowPlusOne, &[97]).unwrap();
        assert!(i.is_counterexample());
        // p = 0, 1: hypothesis fails
        assert!(!check(ClaimId::TwoPowPlusOne, &[0]).unwrap().hypothesis);
        assert!(!check(ClaimId::TwoPowPlusOne, &[1]).unwrap().hypothesis);
    }

    #[test]
    fn two_pow_every_exponent_decides() {
        for p in 0..=MAX_EXPONENT {
            assert!(check(ClaimId::TwoPowPlusOne, &[p]).is_ok(), "p={p}");
        }
    }

    #[test]
    fn errors_arity_and_range() {
        assert_eq!(check(ClaimId::PrimeOnce, &[]), Err(ClaimError::Arity));
        assert_eq!(check(ClaimId::PrimeOnce, &[4, 5]), Err(ClaimError::Arity));
        assert_eq!(
            check(ClaimId::ProductSplit, &[1, 1]),
            Err(ClaimError::Arity)
        );
        assert_eq!(
            check(ClaimId::PrimeOnce, &[1]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::PrimeOnce, &[0]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::PrimeOnce, &[-5]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::PrimeOnce, &[i64::MAX]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::PrimeOnce, &[i64::MIN]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert!(check(ClaimId::PrimeOnce, &[MAX_DIVISOR_INPUT as i64]).is_ok());
        assert_eq!(
            check(ClaimId::PrimeOnce, &[MAX_DIVISOR_INPUT as i64 + 1]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::TwoPowPlusOne, &[101]),
            Err(ClaimError::OutOfRange("p"))
        );
        assert_eq!(
            check(ClaimId::TwoPowPlusOne, &[-1]),
            Err(ClaimError::OutOfRange("p"))
        );
        assert_eq!(
            check(ClaimId::NoCompositeAbove100, &[100]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert!(check(ClaimId::NoCompositeAbove100, &[101]).is_ok());
        assert_eq!(
            check(ClaimId::TripleComposite, &[0]),
            Err(ClaimError::OutOfRange("n"))
        );
        assert_eq!(
            check(ClaimId::SquareMinusFour, &[1]),
            Err(ClaimError::OutOfRange("m"))
        );
        assert_eq!(
            check(ClaimId::ProductSplit, &[1, 0, 1]),
            Err(ClaimError::OutOfRange("b"))
        );
        assert_eq!(
            check(ClaimId::ProductSplit, &[1, 1, -1]),
            Err(ClaimError::OutOfRange("c"))
        );
        assert_eq!(
            check(ClaimId::TwoPrimesCoprime, &[0, 3]),
            Err(ClaimError::OutOfRange("p"))
        );
    }

    #[test]
    fn i64_extremes_never_panic() {
        for id in ClaimId::ALL {
            let n = claim_info(id).vars.len();
            for x in [i64::MIN, i64::MAX, 0, -1, 1] {
                let _ = check(id, &vec![x; n]);
            }
        }
        // full-range claims work exactly
        let i = check(ClaimId::FourSquareMinusOne, &[i64::MIN]).unwrap();
        assert!(!i.hypothesis); // n even: n^2 - 1 odd
        let i = check(ClaimId::FourSquareMinusOne, &[i64::MAX]).unwrap();
        // n odd: 4 | n^2-1 (n^2-1 = (n-1)(n+1)); n - 1 = 2^63 - 2 = 2(2^62 - 1), not divisible by 4
        assert!(i.hypothesis && !i.conclusion);
        assert!(
            !check(ClaimId::OddSquareOdd, &[i64::MIN])
                .unwrap()
                .conclusion
        );
        let i = check(ClaimId::OddSquareOdd, &[i64::MAX]).unwrap();
        assert!(i.hypothesis && i.conclusion);
        let i = check(ClaimId::SquareMinusFour, &[i64::MAX]).unwrap();
        assert!(i.conclusion);
        let i = check(ClaimId::ProductSplit, &[i64::MAX, i64::MAX, i64::MAX]).unwrap();
        assert!(i.hypothesis && i.conclusion);
        let i = check(ClaimId::ProductSplit, &[i64::MAX, 1, 1]).unwrap();
        assert!(!i.hypothesis);
        let i = check(ClaimId::TowerPower, &[i64::MAX, i64::MAX, i64::MAX]).unwrap();
        assert!(!i.conclusion);
        let i = check(ClaimId::TowerPower, &[1, i64::MAX, i64::MAX]).unwrap();
        assert!(i.conclusion);
        let i = check(ClaimId::TowerPower, &[i64::MAX, 1, 1]).unwrap();
        assert!(i.conclusion); // c = 1: b^c = bc
        let i = check(ClaimId::TowerPower, &[7, 2, 2]).unwrap();
        assert!(i.conclusion);
        let i = check(ClaimId::TowerPower, &[2, 1, 2]).unwrap();
        assert!(!i.conclusion); // 2^1 vs 2^2
        let i = check(ClaimId::TowerPower, &[2, 2, 3]).unwrap();
        assert!(!i.conclusion); // 256 vs 64
        let i = check(ClaimId::TowerPower, &[3, 1, i64::MAX]).unwrap();
        assert!(!i.conclusion);
    }

    #[test]
    fn edge_cases() {
        // n = 1 for TripleComposite: 1, 3, 5, none composite
        assert!(check(ClaimId::TripleComposite, &[1])
            .unwrap()
            .is_counterexample());
        // n = 3: 3, 5, 7
        assert!(check(ClaimId::TripleComposite, &[3])
            .unwrap()
            .is_counterexample());
        assert!(!check(ClaimId::TripleComposite, &[2])
            .unwrap()
            .is_counterexample());
        // 0 is not composite: m = 2 gives m^2 - 4 = 0
        let i = check(ClaimId::SquareMinusFour, &[2]).unwrap();
        assert!(!i.conclusion);
        assert!(check(ClaimId::SquareMinusFour, &[3])
            .unwrap()
            .is_counterexample());
        assert!(!check(ClaimId::SquareMinusFour, &[4])
            .unwrap()
            .is_counterexample());
        // 0 (n^2 - 1 = -1) and negatives in the integer claims
        assert!(!check(ClaimId::FourSquareMinusOne, &[0]).unwrap().hypothesis);
        assert!(check(ClaimId::FourSquareMinusOne, &[-1])
            .unwrap()
            .is_counterexample());
        assert!(check(ClaimId::FourSquareMinusOne, &[3])
            .unwrap()
            .is_counterexample());
        assert!(!check(ClaimId::FourSquareMinusOne, &[5])
            .unwrap()
            .is_counterexample());
        let i = check(ClaimId::OddSquareOdd, &[-3]).unwrap();
        assert!(i.hypothesis && i.conclusion);
        assert!(!check(ClaimId::OddSquareOdd, &[0]).unwrap().hypothesis);
        // PrimeOnce: 12 = 2^2 * 3 has 3 once
        assert!(!check(ClaimId::PrimeOnce, &[12])
            .unwrap()
            .is_counterexample());
        assert!(check(ClaimId::PrimeOnce, &[36])
            .unwrap()
            .is_counterexample());
        assert!(!check(ClaimId::PrimeOnce, &[2]).unwrap().is_counterexample());
        // ProductSplit
        assert!(!check(ClaimId::ProductSplit, &[6, 2, 3]).unwrap().conclusion);
        assert!(check(ClaimId::ProductSplit, &[4, 2, 2])
            .unwrap()
            .is_counterexample());
        assert!(!check(ClaimId::ProductSplit, &[5, 2, 3]).unwrap().hypothesis);
        // coprime decoy
        let i = check(ClaimId::TwoPrimesCoprime, &[3, 3]).unwrap();
        assert!(!i.hypothesis && !i.conclusion);
        let i = check(ClaimId::TwoPrimesCoprime, &[2, 3]).unwrap();
        assert!(i.hypothesis && i.conclusion);
        let i = check(ClaimId::TwoPrimesCoprime, &[1, 4]).unwrap();
        assert!(!i.hypothesis && i.conclusion);
        // large composite near the cap
        let i = check(ClaimId::NoCompositeAbove100, &[MAX_DIVISOR_INPUT as i64]).unwrap();
        assert!(i.is_counterexample());
    }

    #[test]
    fn why_lines_present_and_balanced() {
        for id in ClaimId::ALL {
            let vals: Vec<i64> = claim_info(id)
                .vars
                .iter()
                .map(|s| s.min.max(-5).max(if s.min > 0 { s.min } else { 3 }))
                .collect();
            let vals: Vec<i64> = vals.iter().map(|&x| x.max(3)).collect();
            let inst = check(id, &vals).unwrap();
            assert!(!inst.why.is_empty());
            for l in &inst.why {
                assert_eq!(l.matches('$').count() % 2, 0, "{l}");
            }
        }
    }

    #[test]
    fn bounds_and_caps() {
        for id in ClaimId::ALL {
            let vars = claim_info(id).vars;
            if vars.len() == 1 && vars[0].min > 1 && vars[0].min != i64::MIN {
                assert_eq!(
                    first_counterexample(id, 0),
                    Err(ClaimError::BoundBelowDomain { min: vars[0].min })
                );
                continue;
            }
            assert_eq!(found_or_none(id, 0), Search::NoneUpTo(0), "{id:?} bound 0");
        }
        assert_eq!(
            first_counterexample(ClaimId::PrimeOnce, MAX_BOUND_1).unwrap(),
            Search::Found(vec![4])
        );
        assert_eq!(
            first_counterexample(ClaimId::PrimeOnce, MAX_BOUND_1 + 1),
            Err(ClaimError::BoundTooLarge { cap: MAX_BOUND_1 })
        );
        assert_eq!(
            first_counterexample(ClaimId::TwoPowPlusOne, 101),
            Err(ClaimError::BoundTooLarge { cap: 100 })
        );
        assert_eq!(
            first_counterexample(ClaimId::OddSquareOdd, MAX_BOUND_1).unwrap(),
            Search::NoneUpTo(MAX_BOUND_1)
        );
        assert_eq!(
            first_counterexample(ClaimId::ProductSplit, MAX_BOUND_3 + 1),
            Err(ClaimError::BoundTooLarge { cap: 60 })
        );
        assert_eq!(
            first_counterexample(ClaimId::TowerPower, MAX_BOUND_3).unwrap(),
            Search::Found(vec![2, 1, 2])
        );
        assert_eq!(
            first_counterexample(ClaimId::TwoPrimesCoprime, MAX_BOUND_2 + 1),
            Err(ClaimError::BoundTooLarge { cap: 1000 })
        );
        assert_eq!(
            first_counterexample(ClaimId::TwoPrimesCoprime, 200).unwrap(),
            Search::NoneUpTo(200)
        );
        // the bound is inclusive and values start at the minimum
        assert_eq!(
            first_counterexample(ClaimId::NoCompositeAbove100, 101).unwrap(),
            Search::NoneUpTo(101)
        );
        assert_eq!(
            first_counterexample(ClaimId::NoCompositeAbove100, 102).unwrap(),
            Search::Found(vec![102])
        );
        assert_eq!(
            first_counterexample(ClaimId::PrimeOnce, 3).unwrap(),
            Search::NoneUpTo(3)
        );
        assert_eq!(
            first_counterexample(ClaimId::FourSquareMinusOne, 0).unwrap(),
            Search::NoneUpTo(0)
        );
        assert_eq!(
            first_counterexample(ClaimId::FourSquareMinusOne, 1).unwrap(),
            Search::Found(vec![-1])
        );
        assert_eq!(
            first_counterexample(ClaimId::ProductSplit, 3).unwrap(),
            Search::NoneUpTo(3)
        );
        assert_eq!(
            first_counterexample(ClaimId::ProductSplit, 4).unwrap(),
            Search::Found(vec![4, 2, 2])
        );
    }

    fn found_or_none(id: ClaimId, b: u32) -> Search {
        first_counterexample(id, b).unwrap()
    }

    #[test]
    fn decoys_are_true_and_flagged() {
        for id in ClaimId::ALL {
            let info = claim_info(id);
            let decoy = matches!(id, ClaimId::OddSquareOdd | ClaimId::TwoPrimesCoprime);
            assert_eq!(info.known_true, decoy, "{id:?}");
            if !decoy {
                // every false claim has a counterexample within its cap
                let cap = match (info.vars.len(), id) {
                    (3, _) => 60,
                    (_, ClaimId::TwoPowPlusOne) => 100,
                    _ => 200,
                };
                assert!(
                    matches!(first_counterexample(id, cap).unwrap(), Search::Found(_)),
                    "{id:?}"
                );
            }
        }
    }
}
