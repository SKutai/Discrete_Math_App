//! Independent review tests for the §2.2 P2 lab "Claim refuter": `engine::refuter`
//! (`parse_claim`, `refute`, `Triple::nth`, `eval_relation`).
//! Expected values come from code written here: an own set evaluator, an own enumeration of the
//! 512 triples, and an own decision procedure (membership patterns of one element).

use std::collections::BTreeSet;

use area_logic_sets::engine::expr::{BinOp, Expr, Rel};
use area_logic_sets::engine::refuter::{
    eval_relation, parse_claim, refute, Claim, Relation, Triple, TRIPLES,
};

type S = BTreeSet<i64>;

fn set(v: &[i64]) -> S {
    v.iter().copied().collect()
}

/// Subset number m of {1, 2, 3}: bit k puts k + 1 in.
fn sub(m: usize) -> S {
    (0..3)
        .filter(|k| m >> k & 1 == 1)
        .map(|k| k as i64 + 1)
        .collect()
}

/// Own evaluator: complement in U = {1, 2, 3}.
fn ev(e: &Expr, a: &S, b: &S, c: &S) -> S {
    let u = set(&[1, 2, 3]);
    match e {
        Expr::Const(true) => u,
        Expr::Const(false) => S::new(),
        Expr::Var('A') => a.clone(),
        Expr::Var('B') => b.clone(),
        Expr::Var('C') => c.clone(),
        Expr::Var(v) => panic!("unexpected variable {v}"),
        Expr::Not(x) => u.difference(&ev(x, a, b, c)).copied().collect(),
        Expr::Bin(op, x, y) => {
            let (x, y) = (ev(x, a, b, c), ev(y, a, b, c));
            u.iter()
                .copied()
                .filter(|z| op.apply(x.contains(z), y.contains(z)))
                .collect()
        }
    }
}

fn holds(r: &Relation, a: &S, b: &S, c: &S) -> bool {
    let (l, rr) = (ev(&r.lhs, a, b, c), ev(&r.rhs, a, b, c));
    match r.rel {
        Rel::Subset => l.is_subset(&rr),
        Rel::Equal => l == rr,
    }
}

/// Own brute force: (first counterexample (a, b, c), hypothesis-true count, counterexample count),
/// in the documented order (A slowest, C fastest, each by its bit number).
fn brute(cl: &Claim) -> (Option<(S, S, S)>, usize, usize) {
    let (mut first, mut h, mut bad) = (None, 0, 0);
    for ma in 0..8 {
        for mb in 0..8 {
            for mc in 0..8 {
                let (a, b, c) = (sub(ma), sub(mb), sub(mc));
                if holds(&cl.hyp, &a, &b, &c) {
                    h += 1;
                    if !holds(&cl.concl, &a, &b, &c) {
                        bad += 1;
                        if first.is_none() {
                            first = Some((a, b, c));
                        }
                    }
                }
            }
        }
    }
    (first, h, bad)
}

fn claim(s: &str) -> Claim {
    parse_claim(s).unwrap_or_else(|e| panic!("{s:?}: {} at {:?}", e.message, e.span))
}

/// Pointwise truth of a relation for one membership pattern (x ∈ A, x ∈ B, x ∈ C), universe {x}.
fn point(r: &Relation, p: usize) -> bool {
    let one = |bit: usize| {
        if p >> bit & 1 == 1 {
            set(&[1])
        } else {
            S::new()
        }
    };
    // universe {1} simulated: evaluate in {1,2,3} with 2, 3 given the same pattern as 1
    let fill = |bit: usize| {
        if one(bit).is_empty() {
            S::new()
        } else {
            set(&[1, 2, 3])
        }
    };
    holds(r, &fill(0), &fill(1), &fill(2))
}

const CLAIMS: &[&str] = &[
    "A ∪ C = B ∪ C ⇒ A = B",
    "A ∩ C = B ∩ C ⇒ A = B",
    "A ⊆ B ⇒ A ∩ C ⊆ B ∩ C",
    "A - C ⊆ B ⇒ A ⊆ B ∪ C",
    "A ∩ B ⊆ C ⇒ A ⊆ C",
    "A ⊆ B ⇒ B^U ⊆ A^U",
    "A ∪ B = A ∩ B ⇒ A = B",
    "A - B = ∅ ⇒ A ⊆ B",
    "A - B = B - A ⇒ A = B",
    "A Δ C = B Δ C ⇒ A = B",
    "A ⊆ B ∪ C ⇒ A ⊆ B",
    "A ∪ B = U ⇒ A^U ⊆ B",
    "A ⊆ B ⇒ A - C ⊆ B - C",
    "A ⊆ B ⇒ C - B ⊆ C - A",
    "A ⊆ B ⇒ C - A ⊆ C - B",
    "(A ∪ B)^U = A^U ⇒ B ⊆ A",
    "A'' = B ⇒ A = B",
    "A = ∅ ⇒ A ∪ B = B",
    "{} = A ⇒ B ⊆ A",
    "U ⊆ A ⇒ A = U",
    "A ∩ B = ∅ ⇒ A - B = A",
    "A ∩ (B ∪ C) = (A ∩ B) ∪ C ⇒ C ⊆ A",
];

#[test]
fn refute_matches_own_brute_force_on_many_claims() {
    for s in CLAIMS {
        let cl = claim(s);
        let r = refute(&cl).unwrap();
        let (first, h, bad) = brute(&cl);
        assert_eq!(r.hyp_true, h, "{s}");
        assert_eq!(r.counterexamples, bad, "{s}");
        match (&r.counterexample, first) {
            (None, None) => {}
            (Some(ce), Some((a, b, c))) => {
                assert_eq!(
                    (&ce.triple.a, &ce.triple.b, &ce.triple.c),
                    (&a, &b, &c),
                    "{s}"
                );
                // the index really is that triple's position
                assert_eq!(Triple::nth(ce.index), ce.triple, "{s}");
                // both sides evaluated by the engine agree with the own evaluator
                assert_eq!(ce.hyp.lhs, ev(&cl.hyp.lhs, &a, &b, &c), "{s}");
                assert_eq!(ce.hyp.rhs, ev(&cl.hyp.rhs, &a, &b, &c), "{s}");
                assert_eq!(ce.concl.lhs, ev(&cl.concl.lhs, &a, &b, &c), "{s}");
                assert_eq!(ce.concl.rhs, ev(&cl.concl.rhs, &a, &b, &c), "{s}");
                assert!(ce.hyp.holds && !ce.concl.holds, "{s}");
            }
            (got, want) => panic!("{s}: engine {got:?}, own {want:?}"),
        }
        assert_eq!(r.vacuous(), h == 0, "{s}");
    }
}

#[test]
fn known_verdicts() {
    let refuted = |s: &str| refute(&claim(s)).unwrap().counterexample.is_some();
    // false claims
    for s in [
        "A ∪ C = B ∪ C ⇒ A = B",
        "A ∩ C = B ∩ C ⇒ A = B",
        "A ∩ B ⊆ C ⇒ A ⊆ C",
        "A ⊆ B ∪ C ⇒ A ⊆ B",
        "A ⊆ B ⇒ C - A ⊆ C - B",
    ] {
        assert!(refuted(s), "{s}");
    }
    // true claims (each provable by an element argument)
    for s in [
        "A ⊆ B ⇒ A ∩ C ⊆ B ∩ C",
        "A - C ⊆ B ⇒ A ⊆ B ∪ C",
        "A ⊆ B ⇒ B^U ⊆ A^U",
        "A ∪ B = A ∩ B ⇒ A = B",
        "A - B = ∅ ⇒ A ⊆ B",
        "A - B = B - A ⇒ A = B",
        "A Δ C = B Δ C ⇒ A = B",
        "A ⊆ B ⇒ C - B ⊆ C - A",
        "A'' = B ⇒ A = B",
        "A ∩ B = ∅ ⇒ A - B = A",
    ] {
        assert!(!refuted(s), "{s}");
    }
}

#[test]
fn search_order_is_the_documented_one() {
    let mut i = 0;
    for ma in 0..8 {
        for mb in 0..8 {
            for mc in 0..8 {
                let t = Triple::nth(i);
                assert_eq!((t.a, t.b, t.c), (sub(ma), sub(mb), sub(mc)), "{i}");
                i += 1;
            }
        }
    }
    assert_eq!(i, TRIPLES);
    // all 512 triples are distinct
    let all: BTreeSet<_> = (0..TRIPLES)
        .map(|i| {
            let t = Triple::nth(i);
            (t.a, t.b, t.c)
        })
        .collect();
    assert_eq!(all.len(), 512);
}

#[test]
fn witnesses_are_smallest_and_real() {
    for s in CLAIMS {
        let cl = claim(s);
        for i in (0..TRIPLES).step_by(7) {
            let t = Triple::nth(i);
            for r in [&cl.hyp, &cl.concl] {
                let e = eval_relation(r, &t).unwrap();
                assert_eq!(e.holds, holds(r, &t.a, &t.b, &t.c), "{s} #{i}");
                match r.rel {
                    Rel::Subset => {
                        let want = e.lhs.difference(&e.rhs).next().copied();
                        assert_eq!(e.missing, want, "{s} #{i}");
                        assert_eq!(e.differing, None);
                    }
                    Rel::Equal => {
                        let want = e.lhs.symmetric_difference(&e.rhs).min().copied();
                        assert_eq!(e.differing, want, "{s} #{i}");
                        assert_eq!(e.missing, None);
                    }
                }
            }
        }
    }
}

/// The accepted claims are pointwise ("for every x in U, φ(x) ⇒ ..."), so a counterexample exists
/// for some sets iff one membership pattern makes H true and K false; the 512 search then always
/// finds one (give 1, 2, 3 that pattern). This test checks that the engine agrees with that
/// decision procedure: "none found" is in fact exact for every claim the lab accepts, so a text
/// saying a counterexample "could need sets with more elements" is false for this lab.
#[test]
fn search_agrees_with_one_element_patterns() {
    for s in CLAIMS {
        let cl = claim(s);
        let exists = (0..8).any(|p| point(&cl.hyp, p) && !point(&cl.concl, p));
        assert_eq!(refute(&cl).unwrap().counterexample.is_some(), exists, "{s}");
    }
}

#[test]
fn arrow_and_if_then_forms() {
    let base = claim("A ⊆ B ⇒ B ⊆ A");
    for s in [
        "A⊆B⇒B⊆A",
        "A<=B=>B<=A",
        "A <= B -> B <= A",
        "A ⊆ B ⟹ B ⊆ A",
        "  if A ⊆ B then B ⊆ A  ",
        "IF A ⊆ B THEN B ⊆ A",
        "if A ⊆ B ⇒ B ⊆ A",
    ] {
        assert_eq!(claim(s), base, "{s}");
    }
    // "-" as difference next to the ASCII arrow
    let c = claim("A - B ⊆ C -> A ⊆ B ∪ C");
    assert_eq!(
        c.hyp.lhs,
        Expr::bin(BinOp::Diff, Expr::var('A'), Expr::var('B'))
    );
    assert!(refute(&c).unwrap().counterexample.is_none());
}

#[test]
#[ignore = "finding (minor): the natural 'If H, then K' with a comma is rejected"]
fn comma_before_then_is_accepted() {
    assert!(parse_claim("If A ⊆ B, then A ∩ C ⊆ B ∩ C").is_ok());
}

#[test]
#[ignore = "finding (minor): brackets around each statement are rejected with 'put an operator between two expressions' at the '='"]
fn bracketed_statements_are_accepted() {
    assert!(parse_claim("(A ∪ C = B ∪ C) ⇒ (A ∩ C = B ∩ C)").is_ok());
}

#[test]
fn junk_never_panics_and_spans_stay_inside() {
    let long = "A ∪ ".repeat(200) + "A = B ⇒ A = B";
    let deep = format!("{}A{} = B ⇒ A = B", "(".repeat(70), ")".repeat(70));
    let comps = format!("A{} = B ⇒ A = B", "^U".repeat(80));
    let inputs = [
        "if",
        "if ",
        "then",
        " then ",
        "if then",
        "A = B then",
        "if A = B then then B = A",
        "A = B ⇒ ⇒ B = A",
        "A = B ⇔ B = A",
        "A = B <=> B = A",
        "A ⊂ B ⇒ A = B",
        "A ⊇ B ⇒ A = B",
        "a = b ⇒ a = c",
        "D ⊆ A ⇒ A = B",
        "A = B ⇒ A = B = C",
        "A ⊆ B ⊆ C ⇒ A ⊆ C",
        "A ∪ B ∩ C = A ⇒ A = B",
        "A ∧ B = A ⇒ A = B",
        "∼A = B ⇒ A = B",
        "A = B ⇒ A = B\u{0}",
        "\u{202e}A = B ⇒ A = B",
        "ﬁ A = B then A = B",
        "İf A = B then A = B",
        "A = B ⇒ 𝔸 = B",
        "{1} = A ⇒ A = B",
        "-> ->",
        "=>",
        "A=>",
        "A = B =>",
        "\t\n",
        &long,
        &deep,
        &comps,
    ];
    for s in inputs {
        let n = s.chars().count();
        match parse_claim(s) {
            Ok(c) => {
                // whatever parses must search cleanly
                assert!(refute(&c).is_ok(), "{s:?}");
            }
            Err(e) => {
                assert!(
                    e.span.start <= e.span.end && e.span.end <= n,
                    "{s:?}: span {:?} of {n}",
                    e.span
                );
                assert!(!e.message.is_empty(), "{s:?}");
            }
        }
    }
}

#[test]
fn error_spans_with_if_prefix_point_at_the_side() {
    let s = "if A = X then B = C";
    let e = parse_claim(s).unwrap_err();
    assert!(e.message.contains('X'), "{}", e.message);
    let chars: Vec<char> = s.chars().collect();
    let marked: String = chars[e.span.clone()].iter().collect();
    assert!(marked.contains('X'), "{marked:?}");
    assert!(!marked.contains("then"), "{marked:?}");
    // a parse error inside the conclusion is shifted into the conclusion
    let s = "A ∪ C = B ∪ C ⇒ A ∩ = B";
    let e = parse_claim(s).unwrap_err();
    assert!(e.span.start >= 16, "{:?}", e.span);
}

#[test]
fn vacuous_and_trivial() {
    let r = refute(&claim("A ∩ A^U = U ⇒ B = C")).unwrap();
    assert!(r.vacuous() && r.counterexample.is_none());
    let r = refute(&claim("A = A ⇒ B ⊆ U")).unwrap();
    assert_eq!((r.hyp_true, r.counterexamples), (512, 0));
    // hypothesis true everywhere, conclusion false somewhere: first triple fails
    let r = refute(&claim("A ⊆ U ⇒ A = U")).unwrap();
    let ce = r.counterexample.unwrap();
    assert_eq!(ce.index, 0);
    assert_eq!(ce.concl.differing, Some(1));
    assert_eq!(r.counterexamples, 7 * 64);
}
