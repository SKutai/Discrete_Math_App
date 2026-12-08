//! The Induction Stepper: a curated library of claims `P(n)`, exact evaluation,
//! domino chains and hand-written inductive steps (display data).
//!
//! Conventions: `0 ∈ ℕ`; divisibility `6 | x` holds for `x = 0`; empty sums are
//! avoided, so the sum claims start at `n = 1`.

use crate::engine::common::{
    cadd, cdiv, cmul, cpow, csub, EngineError, Rat, MAX_N, MAX_SCAN, MAX_TABLE_ROWS,
};
use std::cmp::Ordering;

/// The nine claims of the stepper library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClaimId {
    /// `1 + 2 + … + n = n(n+1)/2` (Notes §4.1, Proposition 4.1.0.2).
    SumFirstN,
    /// `1³ + … + n³ = (n(n+1)/2)²` (Notes §4.1, Proposition 4.1.0.3); true from 1.
    SumCubes,
    /// `Σ 1/(i(i+1)) = 1 − 1/(n+1)` (Notes §4.1, Proposition 4.1.0.4).
    Telescoping,
    /// `2ⁿ ≤ 2^{n+1} − 2^{n−1} − 1` (Notes §4.1, Proposition 4.1.0.8).
    PowerIneq,
    /// `(2n−18)/(n²−8n+8) < 1` (Notes §4.1, Proposition 4.1.0.9); fails on 2..=6.
    RationalIneq,
    /// `6 | 7ⁿ − 1` (Notes §4.1, Proposition 4.1.0.10).
    SevenPow,
    /// `4ⁿ + 7 < 4^{n+1}`; false at 0 only.
    FourPow,
    /// `3 + 7 + … + (4n−1) = n(2n+1)`; true from 1.
    FourIMinusOne,
    /// `2ⁿ > n²`; true from 5, fails at 2, 3, 4.
    TwoPowGtSquare,
}

impl ClaimId {
    /// All claims, in library order.
    pub const ALL: [ClaimId; 9] = [
        ClaimId::SumFirstN,
        ClaimId::SumCubes,
        ClaimId::Telescoping,
        ClaimId::PowerIneq,
        ClaimId::RationalIneq,
        ClaimId::SevenPow,
        ClaimId::FourPow,
        ClaimId::FourIMinusOne,
        ClaimId::TwoPowGtSquare,
    ];
}

/// How the two sides of a claim are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    /// `lhs = rhs`.
    Eq,
    /// `lhs < rhs`.
    Lt,
    /// `lhs ≤ rhs`.
    Le,
    /// `lhs > rhs`.
    Gt,
    /// `rhs` divides `lhs` (and `rhs ≠ 0`).
    DivisibleBy,
}

/// One line of a hand-written inductive step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepLine {
    /// KaTeX-compatible TeX (no `$`), prose inside `\text{...}`.
    pub tex: &'static str,
    /// `true` when the line applies the inductive hypothesis (to be highlighted).
    pub uses_hypothesis: bool,
}

/// Static description and display data of one claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimInfo {
    /// Which claim this describes.
    pub id: ClaimId,
    /// Short plain-text name for the claim list.
    pub name: &'static str,
    /// Citation in the form "Notes §X, Kind N (p. P)", or `None` for our own claims.
    pub notes_ref: Option<&'static str>,
    /// How `lhs` and `rhs` are compared.
    pub relation: Relation,
    /// `P(n)` as KaTeX-compatible TeX.
    pub statement_tex: &'static str,
    /// Left side of `P(n)` (table column heading).
    pub lhs_tex: &'static str,
    /// Right side of `P(n)` (table column heading).
    pub rhs_tex: &'static str,
    /// The start `a` the claim is stated with.
    pub stated_start: i64,
    /// Smallest `n` the engine evaluates (the claim must make sense there).
    pub domain_start: i64,
    /// Smallest `k` from which the hand-written step is valid.
    pub step_valid_from: i64,
    /// Hard range cap: `n` above this is `OutOfRange`.
    pub max_n: i64,
    /// Largest `n` for which `eval_case` succeeds (`Overflow` above it, or `max_n`).
    pub max_exact_n: i64,
    /// The inductive step, in order: hypothesis, goal, computation, remark.
    pub step: &'static [StepLine],
}

/// One row of the table of cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseRow {
    /// The case `n`.
    pub n: i64,
    /// Exact value of the left side.
    pub lhs: Rat,
    /// Exact value of the right side.
    pub rhs: Rat,
    /// Whether `P(n)` holds.
    pub holds: bool,
}

/// State of one domino in the chain started at `start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domino {
    /// `n = start` and `P(start)` holds: the base case stands.
    Base,
    /// The previous domino stands and `P(n)` holds.
    Follows,
    /// The chain breaks here: `P(n)` is false (for `n > start`, `P(n-1)` holds).
    Fails,
    /// An earlier domino fell, so truth never reaches `n`.
    NotReached,
}

const fn plain(tex: &'static str) -> StepLine {
    StepLine {
        tex,
        uses_hypothesis: false,
    }
}

const fn hyp(tex: &'static str) -> StepLine {
    StepLine {
        tex,
        uses_hypothesis: true,
    }
}

const STEP_SUM_FIRST_N: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 1,\ 1+2+\cdots+k=\dfrac{k(k+1)}{2}"),
    plain(r"\text{Goal } P(k+1):\ 1+2+\cdots+k+(k+1)=\dfrac{(k+1)(k+2)}{2}"),
    hyp(r"1+2+\cdots+k+(k+1)=\dfrac{k(k+1)}{2}+(k+1)\quad\text{(first } k \text{ terms replaced)}"),
    plain(r"\dfrac{k(k+1)}{2}+(k+1)=(k+1)\left(\dfrac{k}{2}+1\right)=\dfrac{(k+1)(k+2)}{2}"),
    plain(r"\text{So } P(k)\Rightarrow P(k+1) \text{ for every } k \ge 1."),
];

const STEP_SUM_CUBES: &[StepLine] = &[
    plain(
        r"\text{Hypothesis: for some } k \ge 3,\ 1^3+2^3+\cdots+k^3=\left(\dfrac{k(k+1)}{2}\right)^2",
    ),
    plain(r"\text{Goal } P(k+1):\ 1^3+\cdots+k^3+(k+1)^3=\left(\dfrac{(k+1)(k+2)}{2}\right)^2"),
    hyp(
        r"1^3+\cdots+k^3+(k+1)^3=\dfrac{k^2(k+1)^2}{4}+(k+1)^3\quad\text{(first } k \text{ cubes replaced)}",
    ),
    plain(
        r"\dfrac{k^2(k+1)^2}{4}+(k+1)^3=\dfrac{(k+1)^2\left(k^2+4(k+1)\right)}{4}=\dfrac{(k+1)^2(k+2)^2}{4}",
    ),
    plain(
        r"\text{The argument needs only } k \ge 1 \text{; the claim is also true for } n=1,2 \text{, so a start at } 1 \text{ works too.}",
    ),
];

const STEP_TELESCOPING: &[StepLine] = &[
    plain(
        r"\text{Hypothesis: for some } k \ge 1,\ \sum_{i=1}^{k}\dfrac{1}{i(i+1)}=1-\dfrac{1}{k+1}",
    ),
    plain(r"\text{Goal } P(k+1):\ \sum_{i=1}^{k+1}\dfrac{1}{i(i+1)}=1-\dfrac{1}{k+2}"),
    hyp(
        r"\sum_{i=1}^{k+1}\dfrac{1}{i(i+1)}=\sum_{i=1}^{k}\dfrac{1}{i(i+1)}+\dfrac{1}{(k+1)(k+2)}=1-\dfrac{1}{k+1}+\dfrac{1}{(k+1)(k+2)}",
    ),
    plain(r"1-\dfrac{1}{k+1}+\dfrac{1}{(k+1)(k+2)}=1-\dfrac{(k+2)-1}{(k+1)(k+2)}=1-\dfrac{1}{k+2}"),
    plain(r"\text{So } P(k)\Rightarrow P(k+1) \text{ for every } k \ge 1."),
];

const STEP_POWER_INEQ: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 1,\ 2^{k}\le 2^{k+1}-2^{k-1}-1"),
    plain(r"\text{Goal } P(k+1):\ 2^{k+1}\le 2^{k+2}-2^{k}-1"),
    hyp(
        r"2^{k+1}=2\cdot 2^{k}\le 2\left(2^{k+1}-2^{k-1}-1\right)=2^{k+2}-2^{k}-2\quad\text{(hypothesis doubled)}",
    ),
    plain(r"2^{k+2}-2^{k}-2\le 2^{k+2}-2^{k}-1\quad\text{(loosen the constant)}"),
    plain(
        r"\text{Chaining the two inequalities gives } 2^{k+1}\le 2^{k+2}-2^{k}-1 \text{ for every } k \ge 1.",
    ),
];

const STEP_RATIONAL_INEQ: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 7,\ \dfrac{2k-18}{k^2-8k+8}<1"),
    plain(r"\text{Goal } P(k+1):\ \dfrac{2k-16}{k^2-6k+1}<1"),
    plain(r"\text{For } k\ge 7:\ k^2-8k+8=(k-4)^2-8\ge 1>0 \text{ and } k^2-6k+1=(k-3)^2-8\ge 8>0"),
    hyp(r"\text{Multiply the hypothesis by the positive } k^2-8k+8:\ 2k-18<k^2-8k+8"),
    hyp(r"\text{Add } 2:\ 2k-16<k^2-8k+10\le k^2-6k+1 \text{ because } 2k\ge 9"),
    plain(r"\text{Divide by the positive } k^2-6k+1:\ \dfrac{2k-16}{k^2-6k+1}<1"),
    plain(
        r"\text{Valid only for } k\ge 7\text{: for } 2\le k\le 6 \text{ the denominator } k^2-8k+8 \text{ is negative, so multiplying by it flips the inequality.}",
    ),
];

const STEP_SEVEN_POW: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 0,\ 7^{k}-1=6m \text{ with } m\in\mathbb{Z}"),
    plain(r"\text{Goal } P(k+1):\ 7^{k+1}-1=6m' \text{ for some } m'\in\mathbb{Z}"),
    hyp(r"7^{k+1}-1=7\cdot 7^{k}-1=7(6m+1)-1=42m+6\quad\text{(} 7^k=6m+1 \text{ substituted)}"),
    plain(r"42m+6=6(7m+1) \text{, and } 7m+1\in\mathbb{Z}"),
    plain(r"\text{So } P(k)\Rightarrow P(k+1) \text{ for every } k \ge 0."),
];

const STEP_FOUR_POW: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 1,\ 4^{k}+7<4^{k+1}"),
    plain(r"\text{Goal } P(k+1):\ 4^{k+1}+7<4^{k+2}"),
    hyp(r"4^{k+1}+28<4^{k+2}\quad\text{(hypothesis times 4)}"),
    plain(r"4^{k+1}+7<4^{k+1}+28<4^{k+2}"),
    plain(
        r"\text{The step is valid for every } k\ge 0 \text{, but } P(0) \text{ is false (8 is not below 4), so a chain cannot start at } 0 \text{; the base case must be } n=1.",
    ),
];

const STEP_FOUR_I_MINUS_ONE: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 1,\ 3+7+\cdots+(4k-1)=k(2k+1)"),
    plain(r"\text{Goal } P(k+1):\ 3+7+\cdots+(4k-1)+(4k+3)=(k+1)(2k+3)"),
    hyp(r"3+7+\cdots+(4k-1)+(4k+3)=k(2k+1)+(4k+3)\quad\text{(first } k \text{ terms replaced)}"),
    plain(r"k(2k+1)+(4k+3)=2k^2+5k+3=(k+1)(2k+3)"),
    plain(r"\text{So } P(k)\Rightarrow P(k+1) \text{ for every } k \ge 1."),
];

const STEP_TWO_POW: &[StepLine] = &[
    plain(r"\text{Hypothesis: for some } k \ge 5,\ 2^{k}>k^2"),
    plain(r"\text{Goal } P(k+1):\ 2^{k+1}>(k+1)^2"),
    hyp(r"2^{k+1}=2\cdot 2^{k}>2k^2\quad\text{(hypothesis doubled)}"),
    plain(r"2k^2-(k+1)^2=(k-1)^2-2>0 \text{ exactly when } k\ge 3"),
    plain(r"2^{k+1}>2k^2>(k+1)^2"),
    plain(
        r"\text{The argument works for every } k\ge 3 \text{ and breaks for } k\le 2 \text{; since } P(3) \text{ and } P(4) \text{ are false, the chain of true cases begins at } 5.",
    ),
];

/// Static description and display data of a claim.
pub fn claim_info(id: ClaimId) -> ClaimInfo {
    match id {
        ClaimId::SumFirstN => ClaimInfo {
            id,
            name: "Sum of 1..n",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.2 (p. 82)"),
            relation: Relation::Eq,
            statement_tex: r"\sum_{i=1}^{n} i = \dfrac{n(n+1)}{2}",
            lhs_tex: r"\sum_{i=1}^{n} i",
            rhs_tex: r"\dfrac{n(n+1)}{2}",
            stated_start: 1,
            domain_start: 1,
            step_valid_from: 1,
            max_n: MAX_N,
            max_exact_n: MAX_N,
            step: STEP_SUM_FIRST_N,
        },
        ClaimId::SumCubes => ClaimInfo {
            id,
            name: "Sum of cubes",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.3 (p. 84)"),
            relation: Relation::Eq,
            statement_tex: r"\sum_{i=1}^{n} i^{3} = \left(\dfrac{n(n+1)}{2}\right)^{2}",
            lhs_tex: r"\sum_{i=1}^{n} i^{3}",
            rhs_tex: r"\left(\dfrac{n(n+1)}{2}\right)^{2}",
            stated_start: 3,
            domain_start: 1,
            step_valid_from: 1,
            max_n: MAX_N,
            max_exact_n: MAX_N,
            step: STEP_SUM_CUBES,
        },
        ClaimId::Telescoping => ClaimInfo {
            id,
            name: "Telescoping sum",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.4 (p. 84)"),
            relation: Relation::Eq,
            statement_tex: r"\sum_{i=1}^{n} \dfrac{1}{i(i+1)} = 1 - \dfrac{1}{n+1}",
            lhs_tex: r"\sum_{i=1}^{n} \dfrac{1}{i(i+1)}",
            rhs_tex: r"1 - \dfrac{1}{n+1}",
            stated_start: 1,
            domain_start: 1,
            step_valid_from: 1,
            max_n: MAX_N,
            max_exact_n: MAX_N,
            step: STEP_TELESCOPING,
        },
        ClaimId::PowerIneq => ClaimInfo {
            id,
            name: "Power inequality",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.8 (p. 86)"),
            relation: Relation::Le,
            statement_tex: r"2^{n} \le 2^{n+1} - 2^{n-1} - 1",
            lhs_tex: r"2^{n}",
            rhs_tex: r"2^{n+1} - 2^{n-1} - 1",
            stated_start: 1,
            domain_start: 0,
            step_valid_from: 1,
            max_n: MAX_N,
            max_exact_n: 125,
            step: STEP_POWER_INEQ,
        },
        ClaimId::RationalIneq => ClaimInfo {
            id,
            name: "Rational inequality",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.9 (p. 87)"),
            relation: Relation::Lt,
            statement_tex: r"\dfrac{2n-18}{n^{2}-8n+8} < 1",
            lhs_tex: r"\dfrac{2n-18}{n^{2}-8n+8}",
            rhs_tex: r"1",
            stated_start: 7,
            domain_start: 0,
            step_valid_from: 7,
            max_n: MAX_N,
            max_exact_n: MAX_N,
            step: STEP_RATIONAL_INEQ,
        },
        ClaimId::SevenPow => ClaimInfo {
            id,
            name: "6 divides 7^n - 1",
            notes_ref: Some("Notes §4.1, Proposition 4.1.0.10 (p. 89)"),
            relation: Relation::DivisibleBy,
            statement_tex: r"6 \mid 7^{n} - 1",
            lhs_tex: r"7^{n} - 1",
            rhs_tex: r"6",
            stated_start: 0,
            domain_start: 0,
            step_valid_from: 0,
            max_n: MAX_N,
            max_exact_n: 45,
            step: STEP_SEVEN_POW,
        },
        ClaimId::FourPow => ClaimInfo {
            id,
            name: "4^n + 7 < 4^(n+1)",
            notes_ref: None,
            relation: Relation::Lt,
            statement_tex: r"4^{n} + 7 < 4^{n+1}",
            lhs_tex: r"4^{n} + 7",
            rhs_tex: r"4^{n+1}",
            stated_start: 1,
            domain_start: 0,
            step_valid_from: 0,
            max_n: MAX_N,
            max_exact_n: 62,
            step: STEP_FOUR_POW,
        },
        ClaimId::FourIMinusOne => ClaimInfo {
            id,
            name: "Sum of 3, 7, 11, …",
            notes_ref: None,
            relation: Relation::Eq,
            statement_tex: r"\sum_{i=1}^{n} (4i-1) = n(2n+1)",
            lhs_tex: r"\sum_{i=1}^{n} (4i-1)",
            rhs_tex: r"n(2n+1)",
            stated_start: 1,
            domain_start: 1,
            step_valid_from: 1,
            max_n: MAX_N,
            max_exact_n: MAX_N,
            step: STEP_FOUR_I_MINUS_ONE,
        },
        ClaimId::TwoPowGtSquare => ClaimInfo {
            id,
            name: "2^n > n^2",
            notes_ref: None,
            relation: Relation::Gt,
            statement_tex: r"2^{n} > n^{2}",
            lhs_tex: r"2^{n}",
            rhs_tex: r"n^{2}",
            stated_start: 5,
            domain_start: 0,
            step_valid_from: 3,
            max_n: MAX_N,
            max_exact_n: 126,
            step: STEP_TWO_POW,
        },
    }
}

/// `1 + 2 + … ` style sum of `f(i)` for `i = 1..=n`.
fn sum_to<F>(n: i64, f: F) -> Result<i128, EngineError>
where
    F: Fn(i128) -> Result<i128, EngineError>,
{
    let mut acc: i128 = 0;
    for i in 1..=i128::from(n) {
        acc = cadd(acc, f(i)?)?;
    }
    Ok(acc)
}

/// `n(n+1)/2` as an exact integer.
fn triangular(n: i128) -> Result<i128, EngineError> {
    cdiv(cmul(n, cadd(n, 1)?)?, 2)
}

/// Exact values of both sides of `P(n)` (range already checked).
fn sides(id: ClaimId, n: i64) -> Result<(Rat, Rat), EngineError> {
    let nn = i128::from(n);
    let next = n.checked_add(1).ok_or(EngineError::Overflow)?;
    match id {
        ClaimId::SumFirstN => Ok((
            Rat::from_int(sum_to(n, Ok)?),
            Rat::from_int(triangular(nn)?),
        )),
        ClaimId::SumCubes => {
            let lhs = sum_to(n, |i| cmul(cmul(i, i)?, i))?;
            let t = triangular(nn)?;
            Ok((Rat::from_int(lhs), Rat::from_int(cmul(t, t)?)))
        }
        ClaimId::Telescoping => {
            let mut acc = Rat::from_int(0);
            for i in 1..=nn {
                let term = Rat::new(1, cmul(i, cadd(i, 1)?)?)?;
                acc = acc.checked_add(&term)?;
            }
            let rhs = Rat::from_int(1).checked_sub(&Rat::new(1, cadd(nn, 1)?)?)?;
            Ok((acc, rhs))
        }
        ClaimId::PowerIneq => {
            let p = cpow(2, n)?;
            let rhs = Rat::from_int(cpow(2, next)?)
                .checked_sub(&Rat::new(p, 2)?)?
                .checked_sub(&Rat::from_int(1))?;
            Ok((Rat::from_int(p), rhs))
        }
        ClaimId::RationalIneq => {
            let num = csub(cmul(2, nn)?, 18)?;
            let den = cadd(csub(cmul(nn, nn)?, cmul(8, nn)?)?, 8)?;
            Ok((Rat::new(num, den)?, Rat::from_int(1)))
        }
        ClaimId::SevenPow => Ok((Rat::from_int(csub(cpow(7, n)?, 1)?), Rat::from_int(6))),
        ClaimId::FourPow => Ok((
            Rat::from_int(cadd(cpow(4, n)?, 7)?),
            Rat::from_int(cpow(4, next)?),
        )),
        ClaimId::FourIMinusOne => Ok((
            Rat::from_int(sum_to(n, |i| csub(cmul(4, i)?, 1))?),
            Rat::from_int(cmul(nn, cadd(cmul(2, nn)?, 1)?)?),
        )),
        ClaimId::TwoPowGtSquare => Ok((Rat::from_int(cpow(2, n)?), Rat::from_int(cmul(nn, nn)?))),
    }
}

/// Whether `lhs relation rhs` holds. Divisibility uses the notes' convention:
/// `0` divides nothing, every nonzero number divides `0`.
fn relation_holds(rel: Relation, lhs: &Rat, rhs: &Rat) -> Result<bool, EngineError> {
    match rel {
        Relation::Eq => Ok(lhs == rhs),
        Relation::Lt => Ok(lhs.compare(rhs)? == Ordering::Less),
        Relation::Le => Ok(lhs.compare(rhs)? != Ordering::Greater),
        Relation::Gt => Ok(lhs.compare(rhs)? == Ordering::Greater),
        Relation::DivisibleBy => match (lhs.as_integer(), rhs.as_integer()) {
            (Some(_), Some(0)) => Ok(false),
            (Some(a), Some(b)) => Ok(a.checked_rem(b).ok_or(EngineError::Overflow)? == 0),
            _ => Err(EngineError::Invalid("divisibility needs integer sides")),
        },
    }
}

/// Evaluates `P(n)` exactly. `n` below the claim's domain start (including
/// negatives, and `0` for the sum claims) or above `MAX_N` is `OutOfRange`;
/// values beyond `i128` are `Overflow`.
pub fn eval_case(id: ClaimId, n: i64) -> Result<CaseRow, EngineError> {
    let info = claim_info(id);
    if n < info.domain_start {
        return Err(EngineError::OutOfRange("n is below the start of the claim"));
    }
    if n > info.max_n {
        return Err(EngineError::OutOfRange("n is too large"));
    }
    let (lhs, rhs) = sides(id, n)?;
    let holds = relation_holds(info.relation, &lhs, &rhs)?;
    Ok(CaseRow { n, lhs, rhs, holds })
}

/// Checks a non-empty range `from..=to` against the claim and a row cap.
fn check_range(id: ClaimId, from: i64, to: i64, max_rows: usize) -> Result<(), EngineError> {
    let info = claim_info(id);
    if from < info.domain_start {
        return Err(EngineError::OutOfRange(
            "from is below the start of the claim",
        ));
    }
    if to > info.max_n {
        return Err(EngineError::OutOfRange("to is too large"));
    }
    let rows = i128::from(to)
        .checked_sub(i128::from(from))
        .and_then(|d| d.checked_add(1))
        .ok_or(EngineError::Overflow)?;
    let cap = i128::try_from(max_rows).map_err(|_| EngineError::Overflow)?;
    if rows > cap {
        return Err(EngineError::OutOfRange("too many rows requested"));
    }
    Ok(())
}

/// The table of cases `from..=to` (at most `MAX_TABLE_ROWS` rows, `from` at or
/// above the claim's domain start). An empty range (`to < from`) gives `Ok(vec![])`.
pub fn table(id: ClaimId, from: i64, to: i64) -> Result<Vec<CaseRow>, EngineError> {
    if to < from {
        return Ok(Vec::new());
    }
    check_range(id, from, to, MAX_TABLE_ROWS)?;
    let mut rows = Vec::new();
    for n in from..=to {
        rows.push(eval_case(id, n)?);
    }
    Ok(rows)
}

/// The least `n` in `from..=to` where `P(n)` is false, or `None` (also for an
/// empty range). At most `MAX_SCAN` cases are scanned.
pub fn first_failure(id: ClaimId, from: i64, to: i64) -> Result<Option<i64>, EngineError> {
    if to < from {
        return Ok(None);
    }
    check_range(id, from, to, MAX_SCAN)?;
    for n in from..=to {
        if !eval_case(id, n)?.holds {
            return Ok(Some(n));
        }
    }
    Ok(None)
}

/// The domino chain for an induction that starts at `start`, over `start..=to`
/// (at most `MAX_TABLE_ROWS`). The first domino is `Base` if `P(start)` holds,
/// else `Fails`. Afterwards a domino is `Follows` while the chain stands and
/// `P(n)` holds; the first false case is `Fails` (so `P(n-1)` holds, `P(n)`
/// does not); everything after a `Fails` is `NotReached` (and not evaluated).
pub fn dominoes(id: ClaimId, start: i64, to: i64) -> Result<Vec<Domino>, EngineError> {
    if to < start {
        return Ok(Vec::new());
    }
    check_range(id, start, to, MAX_TABLE_ROWS)?;
    let mut out = Vec::new();
    let mut standing = false;
    for n in start..=to {
        let state = if n == start {
            standing = eval_case(id, n)?.holds;
            if standing {
                Domino::Base
            } else {
                Domino::Fails
            }
        } else if !standing {
            Domino::NotReached
        } else if eval_case(id, n)?.holds {
            Domino::Follows
        } else {
            standing = false;
            Domino::Fails
        };
        out.push(state);
    }
    Ok(out)
}

/// `(P(k), P(k+1))` — the two truth values the step connects.
pub fn step_evidence(id: ClaimId, k: i64) -> Result<(bool, bool), EngineError> {
    let now = eval_case(id, k)?.holds;
    let next = k.checked_add(1).ok_or(EngineError::Overflow)?;
    let later = eval_case(id, next)?.holds;
    Ok((now, later))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Independent recomputation with plain i128 (no engine helpers).
    fn brute(id: ClaimId, n: i128) -> bool {
        match id {
            ClaimId::SumFirstN => (1..=n).sum::<i128>() == n * (n + 1) / 2,
            ClaimId::SumCubes => {
                (1..=n).map(|i| i * i * i).sum::<i128>() == (n * (n + 1) / 2).pow(2)
            }
            ClaimId::Telescoping => {
                // sum 1/(i(i+1)) = n/(n+1): compare over the common denominator.
                let mut num: i128 = 0;
                let mut den: i128 = 1;
                for i in 1..=n {
                    num = num * (i * (i + 1)) + den;
                    den *= i * (i + 1);
                    let g = gcd(num, den);
                    num /= g;
                    den /= g;
                }
                num * (n + 1) == n * den
            }
            ClaimId::PowerIneq => {
                // 2^n <= 2^(n+1) - 2^(n-1) - 1, scaled by 2 to stay integral.
                2 * 2i128.pow(n as u32) <= 4 * 2i128.pow(n as u32) - 2i128.pow(n as u32) - 2
            }
            ClaimId::RationalIneq => {
                let d = n * n - 8 * n + 8;
                assert_ne!(d, 0);
                // (2n-18)/d < 1
                if d > 0 {
                    2 * n - 18 < d
                } else {
                    2 * n - 18 > d
                }
            }
            ClaimId::SevenPow => (7i128.pow(n as u32) - 1) % 6 == 0,
            ClaimId::FourPow => 4i128.pow(n as u32) + 7 < 4i128.pow(n as u32 + 1),
            ClaimId::FourIMinusOne => (1..=n).map(|i| 4 * i - 1).sum::<i128>() == n * (2 * n + 1),
            ClaimId::TwoPowGtSquare => 2i128.pow(n as u32) > n * n,
        }
    }

    fn gcd(a: i128, b: i128) -> i128 {
        if b == 0 {
            a.abs().max(1)
        } else {
            gcd(b, a % b)
        }
    }

    fn failures(id: ClaimId, from: i64, to: i64) -> Vec<i64> {
        (from..=to)
            .filter(|&n| !eval_case(id, n).unwrap().holds)
            .collect()
    }

    #[test]
    fn every_claim_matches_brute_force_up_to_40() {
        for id in ClaimId::ALL {
            let info = claim_info(id);
            for n in info.domain_start..=40 {
                let row = eval_case(id, n).unwrap();
                assert_eq!(row.n, n);
                assert_eq!(row.holds, brute(id, i128::from(n)), "{id:?} at n={n}");
            }
        }
    }

    #[test]
    fn sides_match_plain_integer_formulas() {
        for n in 1i64..=40 {
            let nn = i128::from(n);
            let r = eval_case(ClaimId::SumFirstN, n).unwrap();
            assert_eq!(r.lhs, Rat::from_int(nn * (nn + 1) / 2));
            let r = eval_case(ClaimId::FourIMinusOne, n).unwrap();
            assert_eq!(
                (r.lhs, r.rhs),
                (
                    Rat::from_int(nn * (2 * nn + 1)),
                    Rat::from_int(nn * (2 * nn + 1))
                )
            );
            let r = eval_case(ClaimId::Telescoping, n).unwrap();
            assert_eq!(r.lhs, Rat::new(nn, nn + 1).unwrap());
            assert_eq!(r.rhs, Rat::new(nn, nn + 1).unwrap());
        }
        let r = eval_case(ClaimId::PowerIneq, 0).unwrap();
        assert_eq!((r.lhs, r.rhs), (Rat::from_int(1), Rat::new(1, 2).unwrap()));
        let r = eval_case(ClaimId::RationalIneq, 1).unwrap();
        assert_eq!(r.lhs, Rat::from_int(-16));
        let r = eval_case(ClaimId::RationalIneq, 0).unwrap();
        assert_eq!(r.lhs, Rat::new(-9, 4).unwrap());
        let r = eval_case(ClaimId::SevenPow, 3).unwrap();
        assert_eq!((r.lhs, r.rhs), (Rat::from_int(342), Rat::from_int(6)));
        let r = eval_case(ClaimId::SevenPow, 0).unwrap();
        assert!(r.holds, "6 | 0 by the notes' convention");
    }

    #[test]
    fn rational_ineq_fails_exactly_on_2_to_6() {
        assert_eq!(failures(ClaimId::RationalIneq, 0, 40), vec![2, 3, 4, 5, 6]);
        assert!(eval_case(ClaimId::RationalIneq, 0).unwrap().holds);
        assert!(eval_case(ClaimId::RationalIneq, 1).unwrap().holds);
        for n in 0..=40i128 {
            assert_ne!(n * n - 8 * n + 8, 0, "denominator never 0 on integers");
        }
    }

    #[test]
    fn four_pow_fails_at_zero_only() {
        assert_eq!(failures(ClaimId::FourPow, 0, 40), vec![0]);
    }

    #[test]
    fn two_pow_fails_at_2_3_4() {
        assert_eq!(failures(ClaimId::TwoPowGtSquare, 0, 40), vec![2, 3, 4]);
        assert!(eval_case(ClaimId::TwoPowGtSquare, 0).unwrap().holds);
        assert!(eval_case(ClaimId::TwoPowGtSquare, 1).unwrap().holds);
    }

    #[test]
    fn other_claims_never_fail() {
        for id in [
            ClaimId::SumFirstN,
            ClaimId::SumCubes,
            ClaimId::Telescoping,
            ClaimId::SevenPow,
            ClaimId::FourIMinusOne,
        ] {
            let d = claim_info(id).domain_start;
            assert_eq!(failures(id, d, 40), Vec::<i64>::new(), "{id:?}");
        }
        // PowerIneq: false at 0 only (domain extended below the stated start 1).
        assert_eq!(failures(ClaimId::PowerIneq, 0, 40), vec![0]);
    }

    #[test]
    fn stated_claims_are_true_from_their_stated_start() {
        for id in ClaimId::ALL {
            let info = claim_info(id);
            assert_eq!(
                first_failure(id, info.stated_start, 40).unwrap(),
                None,
                "{id:?}"
            );
        }
    }

    #[test]
    fn negative_and_below_domain_are_out_of_range() {
        for id in ClaimId::ALL {
            for n in [-1, -100, i64::MIN] {
                assert!(matches!(eval_case(id, n), Err(EngineError::OutOfRange(_))));
            }
        }
        for id in [
            ClaimId::SumFirstN,
            ClaimId::SumCubes,
            ClaimId::Telescoping,
            ClaimId::FourIMinusOne,
        ] {
            assert!(
                matches!(eval_case(id, 0), Err(EngineError::OutOfRange(_))),
                "{id:?}"
            );
        }
        for id in [
            ClaimId::PowerIneq,
            ClaimId::RationalIneq,
            ClaimId::SevenPow,
            ClaimId::FourPow,
            ClaimId::TwoPowGtSquare,
        ] {
            assert!(eval_case(id, 0).is_ok(), "{id:?}");
        }
    }

    #[test]
    fn overflow_boundaries() {
        assert!(eval_case(ClaimId::SevenPow, 41).is_ok());
        assert_eq!(eval_case(ClaimId::SevenPow, 60), Err(EngineError::Overflow));
        for id in ClaimId::ALL {
            let info = claim_info(id);
            assert!(
                eval_case(id, info.max_exact_n).is_ok(),
                "{id:?} at max_exact_n"
            );
            let beyond = info.max_exact_n + 1;
            let expected = if info.max_exact_n == info.max_n {
                EngineError::OutOfRange("n is too large")
            } else {
                EngineError::Overflow
            };
            assert_eq!(eval_case(id, beyond), Err(expected), "{id:?} beyond");
        }
    }

    #[test]
    fn cap_boundary_for_n() {
        for id in [
            ClaimId::RationalIneq,
            ClaimId::SumFirstN,
            ClaimId::Telescoping,
        ] {
            assert!(eval_case(id, MAX_N).is_ok());
            assert!(matches!(
                eval_case(id, MAX_N + 1),
                Err(EngineError::OutOfRange(_))
            ));
        }
        assert!(matches!(
            eval_case(ClaimId::SumFirstN, i64::MAX),
            Err(EngineError::OutOfRange(_))
        ));
    }

    #[test]
    fn table_basics_and_caps() {
        let t = table(ClaimId::SumFirstN, 1, 5).unwrap();
        assert_eq!(t.len(), 5);
        assert_eq!(t[4].lhs, Rat::from_int(15));
        // empty range
        assert_eq!(table(ClaimId::SumFirstN, 5, 1).unwrap(), vec![]);
        assert_eq!(table(ClaimId::SumFirstN, -5, -10).unwrap(), vec![]);
        // exactly MAX_TABLE_ROWS rows is fine, one more is not
        assert_eq!(
            table(ClaimId::RationalIneq, 0, 40).unwrap().len(),
            MAX_TABLE_ROWS
        );
        assert!(matches!(
            table(ClaimId::RationalIneq, 0, 41),
            Err(EngineError::OutOfRange(_))
        ));
        // from below the domain start
        assert!(matches!(
            table(ClaimId::SumFirstN, 0, 3),
            Err(EngineError::OutOfRange(_))
        ));
        assert!(matches!(
            table(ClaimId::RationalIneq, -1, 3),
            Err(EngineError::OutOfRange(_))
        ));
        // extreme inputs never panic
        assert!(table(ClaimId::RationalIneq, i64::MIN, i64::MAX).is_err());
        assert!(table(ClaimId::RationalIneq, MAX_N, MAX_N + 1).is_err());
        assert_eq!(table(ClaimId::RationalIneq, MAX_N, MAX_N).unwrap().len(), 1);
        // an overflowing row makes the whole table an error
        assert_eq!(table(ClaimId::SevenPow, 40, 50), Err(EngineError::Overflow));
    }

    #[test]
    fn first_failure_cases() {
        assert_eq!(
            first_failure(ClaimId::RationalIneq, 0, 40).unwrap(),
            Some(2)
        );
        assert_eq!(first_failure(ClaimId::RationalIneq, 7, 40).unwrap(), None);
        assert_eq!(first_failure(ClaimId::RationalIneq, 3, 3).unwrap(), Some(3));
        assert_eq!(first_failure(ClaimId::FourPow, 0, 0).unwrap(), Some(0));
        assert_eq!(first_failure(ClaimId::FourPow, 1, 50).unwrap(), None);
        assert_eq!(first_failure(ClaimId::TwoPowGtSquare, 5, 4).unwrap(), None);
        assert_eq!(first_failure(ClaimId::SumFirstN, 9, 3).unwrap(), None);
        // cap: exactly MAX_SCAN cases ok, one more is not
        let to = 1 + i64::try_from(MAX_SCAN).unwrap() - 1;
        assert_eq!(first_failure(ClaimId::SumFirstN, 1, to).unwrap(), None);
        assert!(matches!(
            first_failure(ClaimId::SumFirstN, 1, to + 1),
            Err(EngineError::OutOfRange(_))
        ));
        assert!(first_failure(ClaimId::SumFirstN, 0, 5).is_err());
        assert!(first_failure(ClaimId::SumFirstN, i64::MIN, i64::MAX).is_err());
    }

    #[test]
    fn dominoes_rational_ineq() {
        use Domino::*;
        // start 1: base holds, step breaks at 2, rest not reached
        let d = dominoes(ClaimId::RationalIneq, 1, 9).unwrap();
        assert_eq!(
            d,
            vec![
                Base, Fails, NotReached, NotReached, NotReached, NotReached, NotReached,
                NotReached, NotReached
            ]
        );
        // start 7: all green
        let d = dominoes(ClaimId::RationalIneq, 7, 20).unwrap();
        assert_eq!(d.len(), 14);
        assert_eq!(d[0], Base);
        assert!(d[1..].iter().all(|x| *x == Follows));
        // start 3: base itself fails
        let d = dominoes(ClaimId::RationalIneq, 3, 6).unwrap();
        assert_eq!(d, vec![Fails, NotReached, NotReached, NotReached]);
        // start 0: holds at 0 and 1, fails at 2
        let d = dominoes(ClaimId::RationalIneq, 0, 3).unwrap();
        assert_eq!(d, vec![Base, Follows, Fails, NotReached]);
    }

    #[test]
    fn dominoes_other_claims_and_edges() {
        use Domino::*;
        assert_eq!(
            dominoes(ClaimId::FourPow, 0, 2).unwrap(),
            vec![Fails, NotReached, NotReached]
        );
        assert_eq!(
            dominoes(ClaimId::TwoPowGtSquare, 5, 7).unwrap(),
            vec![Base, Follows, Follows]
        );
        assert_eq!(
            dominoes(ClaimId::TwoPowGtSquare, 0, 3).unwrap(),
            vec![Base, Follows, Fails, NotReached]
        );
        assert_eq!(dominoes(ClaimId::SumFirstN, 3, 3).unwrap(), vec![Base]);
        assert_eq!(dominoes(ClaimId::SumFirstN, 5, 4).unwrap(), vec![]);
        assert!(dominoes(ClaimId::SumFirstN, 0, 3).is_err());
        assert!(dominoes(ClaimId::RationalIneq, 0, 41).is_err());
        assert_eq!(dominoes(ClaimId::RationalIneq, 0, 40).unwrap().len(), 41);
        assert!(dominoes(ClaimId::RationalIneq, i64::MIN, i64::MAX).is_err());
        // a not-reached region is not evaluated, so it cannot overflow
        let d = dominoes(ClaimId::SevenPow, 0, 40).unwrap();
        assert!(d[1..].iter().all(|x| *x == Follows));
        assert_eq!(dominoes(ClaimId::FourPow, 0, 40).unwrap().len(), 41);
        // ... but a standing chain that overflows is an error
        assert_eq!(
            dominoes(ClaimId::SevenPow, 30, 71),
            Err(EngineError::OutOfRange("too many rows requested"))
        );
        assert_eq!(
            dominoes(ClaimId::SevenPow, 30, 70),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            dominoes(ClaimId::SevenPow, 40, 60),
            Err(EngineError::Overflow)
        );
    }

    #[test]
    fn at_most_one_fails_in_any_chain_and_it_is_the_first_failure() {
        for id in ClaimId::ALL {
            let d0 = claim_info(id).domain_start;
            for start in d0..=d0 + 12 {
                let chain = dominoes(id, start, start + 20).unwrap();
                let fails: Vec<usize> = chain
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| **x == Domino::Fails)
                    .map(|(i, _)| i)
                    .collect();
                assert!(fails.len() <= 1, "{id:?} start {start}");
                let ff = first_failure(id, start, start + 20).unwrap();
                match (fails.first(), ff) {
                    (None, None) => {}
                    (Some(i), Some(m)) => assert_eq!(start + *i as i64, m),
                    other => panic!("mismatch {other:?} for {id:?} start {start}"),
                }
            }
        }
    }

    #[test]
    fn step_evidence_values() {
        assert_eq!(
            step_evidence(ClaimId::RationalIneq, 1).unwrap(),
            (true, false)
        );
        assert_eq!(
            step_evidence(ClaimId::RationalIneq, 6).unwrap(),
            (false, true)
        );
        assert_eq!(
            step_evidence(ClaimId::RationalIneq, 7).unwrap(),
            (true, true)
        );
        assert_eq!(step_evidence(ClaimId::FourPow, 0).unwrap(), (false, true));
        assert_eq!(
            step_evidence(ClaimId::TwoPowGtSquare, 1).unwrap(),
            (true, false)
        );
        assert_eq!(
            step_evidence(ClaimId::TwoPowGtSquare, 4).unwrap(),
            (false, true)
        );
        assert!(step_evidence(ClaimId::SumFirstN, 0).is_err());
        assert!(step_evidence(ClaimId::SumFirstN, -3).is_err());
        assert!(step_evidence(ClaimId::SumFirstN, i64::MAX).is_err());
        assert!(step_evidence(ClaimId::SumFirstN, MAX_N).is_err());
        assert_eq!(
            step_evidence(ClaimId::SevenPow, 100),
            Err(EngineError::Overflow)
        );
    }

    #[test]
    fn step_implication_holds_from_step_valid_from() {
        // From step_valid_from on, P(k) true implies P(k+1) true (checked on 40 values).
        for id in ClaimId::ALL {
            let info = claim_info(id);
            let top = info.max_exact_n.min(60).saturating_sub(1);
            for k in info.step_valid_from..=top {
                let (now, next) = step_evidence(id, k).unwrap();
                assert!(!now || next, "{id:?}: step broken at k={k}");
            }
        }
    }

    #[test]
    fn step_breaks_below_step_valid_from_for_the_three_special_claims() {
        // RationalIneq: P(1) true, P(2) false.
        assert_eq!(
            step_evidence(ClaimId::RationalIneq, 1).unwrap(),
            (true, false)
        );
        // TwoPowGtSquare: P(1) true, P(2) false.
        assert_eq!(
            step_evidence(ClaimId::TwoPowGtSquare, 1).unwrap(),
            (true, false)
        );
        // FourPow: the step is valid from 0, but P(0) is false.
        assert_eq!(claim_info(ClaimId::FourPow).step_valid_from, 0);
    }

    #[test]
    fn claim_info_is_consistent() {
        for (i, id) in ClaimId::ALL.iter().enumerate() {
            let info = claim_info(*id);
            assert_eq!(info.id, *id);
            assert!(ClaimId::ALL.iter().position(|x| x == id) == Some(i));
            assert!(!info.name.is_empty());
            assert!(!info.statement_tex.is_empty());
            assert!(!info.lhs_tex.is_empty() && !info.rhs_tex.is_empty());
            assert!(info.stated_start >= info.domain_start);
            assert!(info.step_valid_from >= info.domain_start);
            assert!(info.max_exact_n <= info.max_n);
            assert!(info.step.len() >= 4);
            assert!(info.step.iter().any(|l| l.uses_hypothesis));
            assert!(
                !info.step[0].uses_hypothesis,
                "the hypothesis line only states it"
            );
            assert!(info.step[0].tex.contains("Hypothesis"));
            assert!(info.step[1].tex.contains("P(k+1)"));
            if let Some(r) = info.notes_ref {
                assert!(r.starts_with("Notes §") && r.contains("(p. "));
            }
        }
        assert_eq!(claim_info(ClaimId::SumCubes).stated_start, 3);
        assert_eq!(claim_info(ClaimId::SumCubes).domain_start, 1);
        assert_eq!(claim_info(ClaimId::RationalIneq).stated_start, 7);
        assert_eq!(claim_info(ClaimId::SevenPow).stated_start, 0);
        assert_eq!(claim_info(ClaimId::TwoPowGtSquare).stated_start, 5);
    }

    #[test]
    fn special_steps_say_where_they_are_valid() {
        for id in [
            ClaimId::TwoPowGtSquare,
            ClaimId::RationalIneq,
            ClaimId::FourPow,
        ] {
            let info = claim_info(id);
            let last = info.step[info.step.len() - 1].tex;
            assert!(
                last.to_lowercase().contains("valid") || last.contains("works"),
                "{id:?}: {last}"
            );
        }
    }

    const ALLOWED_COMMANDS: &[&str] = &[
        "text",
        "dfrac",
        "sum",
        "cdots",
        "cdot",
        "ge",
        "le",
        "mathbb",
        "left",
        "right",
        "quad",
        "mid",
        "Rightarrow",
        "in",
    ];

    /// KaTeX-compatibility hygiene: no `$`, balanced braces, known commands only,
    /// plain words inside `\text{}`.
    fn check_tex(tex: &str) {
        assert!(!tex.contains('$'), "dollar in {tex}");
        let mut depth = 0i32;
        for c in tex.chars() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            assert!(depth >= 0, "unbalanced in {tex}");
        }
        assert_eq!(depth, 0, "unbalanced in {tex}");
        let chars: Vec<char> = tex.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '\\' {
                let mut j = i + 1;
                let mut word = String::new();
                while j < chars.len() && chars[j].is_ascii_alphabetic() {
                    word.push(chars[j]);
                    j += 1;
                }
                if word.is_empty() {
                    let next = chars.get(j).copied().unwrap_or('?');
                    assert!(matches!(next, ' ' | ',' | ';'), "bad escape in {tex}");
                } else {
                    assert!(
                        ALLOWED_COMMANDS.contains(&word.as_str()),
                        "command {word} in {tex}"
                    );
                }
                i = j;
            } else {
                i += 1;
            }
        }
        // contents of \text{...}
        let mut rest = tex;
        while let Some(pos) = rest.find(r"\text{") {
            let after = &rest[pos + 6..];
            let mut depth = 1;
            let mut end = None;
            for (idx, c) in after.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(idx);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let end = end.expect("text block closed");
            let body = &after[..end];
            for c in body.chars() {
                assert!(
                    c.is_ascii() && !matches!(c, '\\' | '^' | '_' | '&' | '%' | '#' | '$'),
                    "bad char {c:?} in \\text of {tex}"
                );
            }
            rest = &after[end..];
        }
    }

    #[test]
    fn all_tex_is_katex_safe() {
        for id in ClaimId::ALL {
            let info = claim_info(id);
            check_tex(info.statement_tex);
            check_tex(info.lhs_tex);
            check_tex(info.rhs_tex);
            for line in info.step {
                check_tex(line.tex);
            }
        }
        // the checker itself rejects bad input
        let bad = std::panic::catch_unwind(|| check_tex(r"\newcommand{\x}{1}"));
        assert!(bad.is_err());
        let bad = std::panic::catch_unwind(|| check_tex("$x$"));
        assert!(bad.is_err());
        let bad = std::panic::catch_unwind(|| check_tex(r"\text{a_b}"));
        assert!(bad.is_err());
    }

    #[test]
    fn relation_holds_edge_cases() {
        let z = Rat::from_int(0);
        let six = Rat::from_int(6);
        assert!(relation_holds(Relation::DivisibleBy, &z, &six).unwrap());
        assert!(!relation_holds(Relation::DivisibleBy, &six, &z).unwrap());
        assert!(!relation_holds(Relation::DivisibleBy, &z, &z).unwrap());
        assert!(relation_holds(Relation::DivisibleBy, &Rat::from_int(-12), &six).unwrap());
        assert!(!relation_holds(Relation::DivisibleBy, &Rat::from_int(7), &six).unwrap());
        assert_eq!(
            relation_holds(
                Relation::DivisibleBy,
                &Rat::from_int(i128::MIN),
                &Rat::from_int(-1)
            ),
            Err(EngineError::Overflow)
        );
        assert!(matches!(
            relation_holds(Relation::DivisibleBy, &Rat::new(1, 2).unwrap(), &six),
            Err(EngineError::Invalid(_))
        ));
        assert!(relation_holds(Relation::Le, &six, &six).unwrap());
        assert!(!relation_holds(Relation::Lt, &six, &six).unwrap());
        assert!(!relation_holds(Relation::Gt, &six, &six).unwrap());
        assert!(relation_holds(Relation::Eq, &six, &six).unwrap());
    }
}
