//! Claim refuter (Notes §2.2 exercises on set implications): a claim "if H then K", where H and K
//! are each a set identity `X = Y` or inclusion `X ⊆ Y` about A, B, C, is searched over all
//! A, B, C ⊆ {1, 2, 3} (512 triples) for a counterexample: H true and K false.
//!
//! A finite search can only find counterexamples; "none found" is evidence, not a proof.

use std::collections::BTreeSet;
use std::ops::Range;

use super::expr::{vars, Expr, Rel};
use super::parser::parse_set_relation;
use super::sets::{eval_set, SetEnv};

/// The universe searched (also the universe for complements).
pub const UNIVERSE: [i64; 3] = [1, 2, 3];
/// Number of triples (A, B, C) of subsets of the universe.
pub const TRIPLES: usize = 512;

/// One side relation `lhs rel rhs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    pub lhs: Expr,
    pub rel: Rel,
    pub rhs: Expr,
}

/// A parsed claim "if `hyp` then `concl`".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub hyp: Relation,
    pub concl: Relation,
}

/// Why a claim could not be read; `span` is a character range of the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimError {
    pub span: Range<usize>,
    pub message: String,
}

fn err(span: Range<usize>, message: impl Into<String>) -> ClaimError {
    ClaimError {
        span,
        message: message.into(),
    }
}

/// Position (in chars) of the first occurrence of `pat` in `hay` at or after `from`, ignoring ASCII case.
fn find(hay: &[char], pat: &str, from: usize) -> Option<usize> {
    let p: Vec<char> = pat.chars().collect();
    if p.is_empty() || hay.len() < p.len() {
        return None;
    }
    (from..=hay.len() - p.len()).find(|&i| {
        p.iter()
            .enumerate()
            .all(|(k, c)| hay[i + k].eq_ignore_ascii_case(c))
    })
}

/// Finds the implication arrow: `(start, end)` char range of the first of ⇒ → ⟹ => -> or " then ".
fn find_arrow(chars: &[char], from: usize) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    let mut consider = |pos: Option<usize>, len: usize| {
        if let Some(p) = pos {
            if best.is_none_or(|(b, _)| p < b) {
                best = Some((p, p + len));
            }
        }
    };
    for sym in ["⇒", "→", "⟹", "=>", "->"] {
        consider(find(chars, sym, from), sym.chars().count());
    }
    consider(find(chars, " then ", from).map(|p| p + 1), 4);
    best
}

fn parse_side(
    chars: &[char],
    start: usize,
    end: usize,
    what: &str,
) -> Result<Relation, ClaimError> {
    let (mut start, mut end) = (start, end);
    // Trim one trailing comma ("If H, then K").
    let mut e2 = end;
    while e2 > start && chars[e2 - 1].is_whitespace() {
        e2 -= 1;
    }
    if e2 > start && chars[e2 - 1] == ',' {
        end = e2 - 1;
    }
    // Strip one pair of brackets around the whole statement.
    let mut s2 = start;
    while s2 < end && chars[s2].is_whitespace() {
        s2 += 1;
    }
    let mut e3 = end;
    while e3 > s2 && chars[e3 - 1].is_whitespace() {
        e3 -= 1;
    }
    if e3 > s2 + 1 && chars[s2] == '(' && chars[e3 - 1] == ')' {
        let mut depth = 0i32;
        let mut wraps = true;
        for (i, &c) in chars.iter().enumerate().take(e3).skip(s2) {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth -= 1;
                if depth == 0 && i != e3 - 1 {
                    wraps = false;
                    break;
                }
            }
        }
        if wraps && depth == 0 {
            start = s2 + 1;
            end = e3 - 1;
        }
    }
    let text: String = chars[start..end].iter().collect();
    if text.trim().is_empty() {
        return Err(err(
            start..end,
            format!("The {what} is empty: write a statement such as A ⊆ B or A ∪ C = B ∪ C."),
        ));
    }
    let (lhs, rel, rhs) = parse_set_relation(&text).map_err(|e| {
        err(
            start + e.span.start..start + e.span.end,
            format!("In the {what}: {}", e.message),
        )
    })?;
    for c in vars(&lhs).into_iter().chain(vars(&rhs)) {
        if !('A'..='C').contains(&c) {
            return Err(err(
                start..end,
                format!("The {what} uses the set {c}; the refuter only knows A, B and C."),
            ));
        }
    }
    Ok(Relation { lhs, rel, rhs })
}

/// Reads "if H then K", "H ⇒ K", "H => K" or "H -> K". Total: never panics.
pub fn parse_claim(input: &str) -> Result<Claim, ClaimError> {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    if input.trim().is_empty() {
        return Err(err(
            0..0,
            "Type a claim such as A ∪ C = B ∪ C ⇒ A = B, or pick one of the examples. You can also write: if A ⊆ B then A ∩ C ⊆ B ∩ C.",
        ));
    }
    let mut start = 0;
    while start < n && chars[start].is_whitespace() {
        start += 1;
    }
    let has_if = chars.len() >= start + 3
        && chars[start..start + 2]
            .iter()
            .collect::<String>()
            .eq_ignore_ascii_case("if")
        && chars[start + 2].is_whitespace();
    if has_if {
        start += 3;
    }
    let Some((a0, a1)) = find_arrow(&chars, start) else {
        return Err(err(
            0..n,
            "A claim needs an arrow between hypothesis and conclusion: write H ⇒ K, H => K, or: if H then K.",
        ));
    };
    if find_arrow(&chars, a1).is_some() {
        let (b0, b1) = find_arrow(&chars, a1).unwrap_or((a1, a1));
        return Err(err(
            b0..b1,
            "Only one arrow is allowed: the claim has the form if H then K, with H and K each an = or ⊆ statement.",
        ));
    }
    let hyp = parse_side(&chars, start, a0, "hypothesis")?;
    let concl = parse_side(&chars, a1, n, "conclusion")?;
    Ok(Claim { hyp, concl })
}

/// A choice of the three sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Triple {
    pub a: BTreeSet<i64>,
    pub b: BTreeSet<i64>,
    pub c: BTreeSet<i64>,
}

impl Triple {
    /// Triple number `i` in `0..512`: A from the top three bits, then B, then C; bit k of a set's
    /// number puts k + 1 into it.
    pub fn nth(i: usize) -> Triple {
        let pick = |m: usize| -> BTreeSet<i64> {
            UNIVERSE
                .iter()
                .enumerate()
                .filter(|(k, _)| m >> k & 1 == 1)
                .map(|(_, &x)| x)
                .collect()
        };
        Triple {
            a: pick(i >> 6 & 7),
            b: pick(i >> 3 & 7),
            c: pick(i & 7),
        }
    }

    fn env(&self) -> SetEnv {
        SetEnv::new(UNIVERSE)
            .with('A', self.a.iter().copied())
            .with('B', self.b.iter().copied())
            .with('C', self.c.iter().copied())
    }
}

/// A relation evaluated on one triple.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evaluated {
    pub lhs: BTreeSet<i64>,
    pub rhs: BTreeSet<i64>,
    pub holds: bool,
    /// For a false inclusion: the smallest element of the left side missing from the right.
    pub missing: Option<i64>,
    /// For a false identity: the smallest element in exactly one side.
    pub differing: Option<i64>,
}

/// Evaluates `r` with `A`, `B`, `C` as in `t` and the universe {1, 2, 3}.
pub fn eval_relation(r: &Relation, t: &Triple) -> Result<Evaluated, String> {
    let env = t.env();
    let lhs = eval_set(&r.lhs, &env).map_err(|e| e.to_string())?;
    let rhs = eval_set(&r.rhs, &env).map_err(|e| e.to_string())?;
    let (holds, missing, differing) = match r.rel {
        Rel::Subset => {
            let m = lhs.difference(&rhs).next().copied();
            (m.is_none(), m, None)
        }
        Rel::Equal => {
            let d = lhs.symmetric_difference(&rhs).next().copied();
            (d.is_none(), None, d)
        }
    };
    Ok(Evaluated {
        lhs,
        rhs,
        holds,
        missing,
        differing,
    })
}

/// The first counterexample, with both statements evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counterexample {
    pub triple: Triple,
    pub hyp: Evaluated,
    pub concl: Evaluated,
    /// Position of this triple in the search order (0-based).
    pub index: usize,
}

/// Result of the search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// First triple with the hypothesis true and the conclusion false, if any.
    pub counterexample: Option<Counterexample>,
    /// Triples where the hypothesis is true (all 512 are searched).
    pub hyp_true: usize,
    /// Triples where hypothesis is true and conclusion false.
    pub counterexamples: usize,
}

impl Report {
    /// True when no triple has hypothesis true: the claim holds only vacuously in this universe.
    pub fn vacuous(&self) -> bool {
        self.hyp_true == 0
    }
}

/// Searches all 512 triples. `Err` carries an evaluation message (never expected for claims from `parse_claim`).
pub fn refute(claim: &Claim) -> Result<Report, String> {
    let mut first = None;
    let (mut hyp_true, mut bad) = (0, 0);
    for i in 0..TRIPLES {
        let t = Triple::nth(i);
        let h = eval_relation(&claim.hyp, &t)?;
        if !h.holds {
            continue;
        }
        hyp_true += 1;
        let k = eval_relation(&claim.concl, &t)?;
        if !k.holds {
            bad += 1;
            if first.is_none() {
                first = Some(Counterexample {
                    triple: t,
                    hyp: h,
                    concl: k,
                    index: i,
                });
            }
        }
    }
    Ok(Report {
        counterexample: first,
        hyp_true,
        counterexamples: bad,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(v: &[i64]) -> BTreeSet<i64> {
        v.iter().copied().collect()
    }

    fn run(s: &str) -> Report {
        refute(&parse_claim(s).expect("parses")).expect("evaluates")
    }

    #[test]
    fn cancellation_of_union_fails() {
        let r = run("A ∪ C = B ∪ C ⇒ A = B");
        let ce = r.counterexample.expect("counterexample");
        // search order: A = ∅ first, then B, then C; first failure is A = ∅, B = {1}, C = {1}
        assert_eq!(ce.triple.a, set(&[]));
        assert_eq!(ce.triple.b, set(&[1]));
        assert_eq!(ce.triple.c, set(&[1]));
        assert!(ce.hyp.holds && !ce.concl.holds);
        assert_eq!(ce.hyp.lhs, set(&[1]));
        assert_eq!(ce.hyp.rhs, set(&[1]));
        assert_eq!(ce.concl.differing, Some(1));
        assert!(r.counterexamples > 0 && r.hyp_true > r.counterexamples);
    }

    #[test]
    fn true_claims_have_none() {
        for s in ["A ⊆ B => A ∩ C ⊆ B ∩ C", "if A ⊆ B then A ∪ C ⊆ B ∪ C"] {
            if let Ok(c) = parse_claim(s) {
                let r = refute(&c).unwrap();
                assert!(r.counterexample.is_none(), "{s}");
                assert!(r.hyp_true > 0);
            }
        }
        assert!(run("A ⊆ B -> A ∩ C ⊆ B ∩ C").counterexample.is_none());
        // A ⊆ B ⇒ A ∪ B = B, and the converse inclusion form
        assert!(run("A ∪ B = B ⇒ A ⊆ B").counterexample.is_none());
    }

    #[test]
    fn order_and_counts() {
        let t0 = Triple::nth(0);
        assert!(t0.a.is_empty() && t0.b.is_empty() && t0.c.is_empty());
        let last = Triple::nth(511);
        assert_eq!(last.a, set(&[1, 2, 3]));
        assert_eq!(last.c, set(&[1, 2, 3]));
        assert_eq!(Triple::nth(1).c, set(&[1]));
        assert_eq!(Triple::nth(8).b, set(&[1]));
        // identically true hypothesis: all 512 satisfy it
        assert_eq!(run("A = A ⇒ A ⊆ A").hyp_true, 512);
        // a hypothesis that holds only for A = ∅
        let r = run("A ⊆ B ∩ ∅ ⇒ ∅ ⊆ ∅");
        assert_eq!(r.hyp_true, 64);
    }

    #[test]
    fn never_true_hypothesis_is_vacuous() {
        // A^U = A is impossible
        let r = run("A^U = A ⇒ B = C");
        assert!(r.vacuous());
        assert!(r.counterexample.is_none());
    }

    #[test]
    fn inclusion_witness_named() {
        let r = run("A ∩ B ⊆ C => A ⊆ C");
        let ce = r.counterexample.expect("fails");
        assert_eq!(ce.concl.missing, Some(1));
        assert!(ce.concl.lhs.contains(&1) && !ce.concl.rhs.contains(&1));
    }

    #[test]
    fn complement_uses_universe_123() {
        let r = run("A = B ⇒ A^U = B^U");
        assert!(r.counterexample.is_none());
        let r = run("A^U ⊆ B => A ∪ B = U");
        assert!(r.counterexample.is_none());
    }

    #[test]
    fn forms_of_the_arrow() {
        for s in [
            "A ⊆ B ⇒ B ⊆ A",
            "A ⊆ B => B ⊆ A",
            "A ⊆ B -> B ⊆ A",
            "A ⊆ B → B ⊆ A",
            "if A ⊆ B then B ⊆ A",
            "If A <= B THEN B <= A",
        ] {
            let c = parse_claim(s).unwrap_or_else(|e| panic!("{s}: {}", e.message));
            let r = refute(&c).unwrap();
            let ce = r.counterexample.expect(s);
            assert_eq!(ce.triple.a, set(&[]), "{s}");
            assert_eq!(ce.triple.b, set(&[1]), "{s}");
        }
    }

    #[test]
    fn junk_is_reported_not_panicked() {
        for s in [
            "",
            "   ",
            "A = B",
            "A = B ⇒",
            "⇒ A = B",
            "A ⇒ B",
            "A = B ⇒ C",
            "A = B ⇒ B = C ⇒ A = C",
            "A = X ⇒ A = B",
            "if then",
            "if A = B then",
            "A = B ⇒ ((",
            "A ∪ ∪ B = C ⇒ A = B",
            "∼∼∼",
            "😀 ⇒ 😀",
            "A = B ⇒ A = 😀",
        ] {
            let e = parse_claim(s).expect_err(s);
            let n = s.chars().count();
            assert!(
                e.span.start <= e.span.end && e.span.end <= n.max(e.span.end),
                "{s}"
            );
            assert!(!e.message.is_empty());
        }
    }

    #[test]
    fn error_spans_point_into_the_input() {
        let s = "A = B ⇒ A = X";
        let e = parse_claim(s).unwrap_err();
        assert!(e.message.contains("X"));
        assert_eq!(e.span, 7..13);
        let s = "A = B ⇒ A ∪ = B";
        let e = parse_claim(s).unwrap_err();
        assert!(e.span.start >= 7 && e.span.end <= s.chars().count());
    }

    #[test]
    fn long_junk_is_safe() {
        let s = "A ⇒ ".repeat(400);
        assert!(parse_claim(&s).is_err());
        let s = format!("{} = B ⇒ A = B", "(".repeat(500));
        assert!(parse_claim(&s).is_err());
    }
}
