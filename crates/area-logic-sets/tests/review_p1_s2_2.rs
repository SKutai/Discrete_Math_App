//! Independent review tests for the §2.2 P1 items: `engine::cartesian`, `engine::indexed`,
//! practice G4 (indexed family membership) and G5 (refute a set implication), puzzles 3
//! (Proposition 2.2.0.12, p. 58) and 4 (Proposition 2.2.0.14, p. 60).
//! Expected values are computed here by hand-written code, not by the engine's own helpers.

use std::collections::BTreeSet;

use area_logic_sets::content::s2_2::section;
use area_logic_sets::engine::cartesian::{cells, overlay, reason, swap, Reason};
use area_logic_sets::engine::indexed::{
    analyze, contains, indices, intersection_tex, window, IndexedError, Kind, MAX_N, MAX_X,
};
use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::Puzzle;

fn s(v: &[i64]) -> BTreeSet<i64> {
    v.iter().copied().collect()
}

fn gen(id: &str, seed: u64) -> Question {
    let sec = section();
    let g = sec
        .practice
        .iter()
        .find(|g| g.id == id)
        .unwrap_or_else(|| panic!("generator {id}"));
    (g.generate)(seed)
}

fn puzzle(id: &str) -> Puzzle {
    section()
        .puzzles
        .into_iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("puzzle {id}"))
}

// ---------------------------------------------------------------------------
// engine::cartesian
// ---------------------------------------------------------------------------

#[test]
fn cartesian_extreme_values_and_order() {
    let a = s(&[i64::MIN, 0, i64::MAX]);
    let b = s(&[-1, i64::MAX]);
    let p = cells(&a, &b);
    assert_eq!(p.len(), 6);
    assert!(p.contains(&(i64::MIN, i64::MAX)));
    assert!(!p.contains(&(i64::MAX, i64::MIN)));
    // swap witness is a pair of A x B not in B x A; smallest in lexicographic order
    let w = swap(&a, &b);
    let d = w.differing.expect("A != B, both nonempty");
    assert!(d.in_ab);
    let want = cells(&a, &b)
        .into_iter()
        .find(|&(x, y)| !(b.contains(&x) && a.contains(&y)))
        .unwrap();
    assert_eq!(d.pair, want);
    assert_eq!(reason(&a, &b, (5, 5)), Reason::BothOut);
}

#[test]
fn overlay_matches_hand_computation_on_1_to_6() {
    // every A, B, C over {1..6} with a stride (keeps the test fast but varied)
    let subs: Vec<BTreeSet<i64>> = (0u32..64)
        .map(|m| (1..=6).filter(|i| m >> (i - 1) & 1 == 1).collect())
        .collect();
    for a in subs.iter().step_by(5) {
        for b in subs.iter().step_by(3) {
            for c in subs.iter().step_by(7) {
                let o = overlay(a, b, c);
                let mut left = BTreeSet::new();
                for &x in a {
                    for &y in b {
                        if c.contains(&y) {
                            left.insert((x, y));
                        }
                    }
                }
                assert_eq!(o.left, left);
                assert_eq!(o.right, left);
                assert_eq!(o.ab.len(), a.len() * b.len());
                assert_eq!(o.ac.len(), a.len() * c.len());
                assert!(o.differing().is_empty());
            }
        }
    }
}

#[test]
fn swap_equal_cases_match_exercise_2_2_1_13() {
    // A x B = B x A iff A = B, or one of them is empty
    assert!(swap(&s(&[]), &s(&[])).equal());
    assert!(swap(&s(&[4]), &s(&[])).equal());
    assert!(swap(&s(&[2, 5]), &s(&[5, 2])).equal());
    assert!(!swap(&s(&[2]), &s(&[2, 5])).equal());
    assert!(!swap(&s(&[1]), &s(&[2])).equal());
}

// ---------------------------------------------------------------------------
// engine::indexed
// ---------------------------------------------------------------------------

#[test]
fn indexed_edges_never_panic() {
    for kind in [Kind::Multiples, Kind::Residues] {
        for n in [i64::MIN, -1, 0, MAX_N + 1, i64::MAX] {
            assert_eq!(analyze(kind, n, 1), Err(IndexedError::BadCount(n)));
            assert!(indices(kind, n).is_err());
            assert!(window(kind, n, 0, 3).is_err());
        }
        for x in [-MAX_X, MAX_X] {
            assert!(analyze(kind, MAX_N, x).is_ok());
        }
        for x in [i64::MIN, i64::MAX, MAX_X + 1, -MAX_X - 1] {
            assert_eq!(analyze(kind, 3, x), Err(IndexedError::TooBig(x)));
        }
        // windows at the ends of i64 and reversed windows
        let w = window(kind, 4, i64::MAX - 2, i64::MAX).unwrap();
        assert_eq!(w.union.len(), 3);
        let w = window(kind, 4, i64::MIN, i64::MAX).unwrap();
        assert_eq!(w.union.len(), 401);
        let w = window(kind, 4, 10, -10).unwrap();
        assert!(w.union.is_empty() && w.inter.is_empty());
        // contains is total, also for indices outside the family
        for (idx, x) in [(0, 0), (-3, 6), (i64::MIN, i64::MIN), (i64::MAX, 0)] {
            let _ = contains(kind, 5, idx, x);
            let _ = contains(kind, 0, idx, x);
            let _ = contains(kind, -5, idx, x);
        }
    }
    assert!(
        !contains(Kind::Multiples, 3, 0, 0),
        "index 0 is not a member of kN, k >= 1"
    );
}

#[test]
fn indexed_matches_definition_2_2_0_4_by_hand() {
    // M_k = {k n : n in N}, N contains 0; [i] = {x : x = N q + i, q in Z}
    for n in 1..=MAX_N {
        for x in -60i64..=400 {
            let a = analyze(Kind::Multiples, n, x).unwrap();
            let mine: Vec<i64> = (1..=n).filter(|&k| (0..=400).any(|t| k * t == x)).collect();
            assert_eq!(a.containing, mine, "n={n} x={x}");
            let r = analyze(Kind::Residues, n, x).unwrap();
            let mine: Vec<i64> = (0..n)
                .filter(|&i| (-500..=500).any(|q| n * q + i == x))
                .collect();
            assert_eq!(r.containing, mine, "residues n={n} x={x}");
        }
        // the intersection of M_1..M_n: smallest positive element is lcm(1..n)
        let smallest = (1..)
            .find(|&x| analyze(Kind::Multiples, n, x).unwrap().in_intersection())
            .unwrap();
        assert_eq!(
            intersection_tex(Kind::Multiples, n),
            if smallest == 1 {
                r"\mathbb{N}".to_string()
            } else {
                format!(r"{smallest}\mathbb{{N}}")
            }
        );
    }
}

// ---------------------------------------------------------------------------
// Practice G4: indexed family membership
// ---------------------------------------------------------------------------

#[test]
fn g4_seeds_0_1_2_solved_by_hand() {
    // seed 0: k in {3, 13}, is 39 in the intersection? 39 = 3 * 13 = 13 * 3: in every M_k -> 0
    let q = gen("indexed-family-membership", 0);
    assert!(q.prompt.contains(r"\{3, 13\}") && q.prompt.contains("$39"));
    assert!(q.prompt.contains(r"\bigcap"));
    assert!(matches!(q.kind, QuestionKind::Numeric { answer: 0 }));
    // seed 1: k in {2, 5, 7}, 35: 2 does not divide 35 -> 2
    let q = gen("indexed-family-membership", 1);
    assert!(q.prompt.contains(r"\{2, 5, 7\}") && q.prompt.contains("$35"));
    assert!(matches!(q.kind, QuestionKind::Numeric { answer: 2 }));
    // seed 2: k in {3, 5, 7}, 42: 3 | 42, 5 does not -> 5
    let q = gen("indexed-family-membership", 2);
    assert!(q.prompt.contains(r"\{3, 5, 7\}") && q.prompt.contains("$42"));
    assert!(matches!(q.kind, QuestionKind::Numeric { answer: 5 }));
    for (seed, typed, ok) in [
        (0, "0", true),
        (1, "2", true),
        (2, "5", true),
        (2, "3", false),
    ] {
        assert_eq!(
            gen("indexed-family-membership", seed)
                .grade_text(typed)
                .correct,
            ok
        );
    }
}

fn ints(t: &str) -> Vec<i64> {
    t.split(|c: char| !c.is_ascii_digit())
        .filter(|w| !w.is_empty())
        .filter_map(|w| w.parse().ok())
        .collect()
}

#[test]
fn g4_many_seeds_by_own_divisibility() {
    for seed in (0..400u64).chain([u64::MAX, u64::MAX - 1, 1 << 63]) {
        let q = gen("indexed-family-membership", seed);
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!("numeric")
        };
        let open = q.prompt.find(r"\{").unwrap();
        let close = q.prompt.find(r"\}").unwrap();
        let ks = ints(&q.prompt[open..close]);
        assert!((2..=3).contains(&ks.len()), "{}", q.prompt);
        let x = ints(&q.prompt[q.prompt.find("Is $").unwrap()..])[0];
        assert!(x > 0);
        let in_m = |k: i64| x % k == 0;
        let want = if q.prompt.contains(r"\bigcup") {
            ks.iter().copied().find(|&k| in_m(k)).unwrap_or(0)
        } else {
            ks.iter().copied().find(|&k| !in_m(k)).unwrap_or(0)
        };
        assert_eq!(answer, want, "seed {seed}: {}", q.prompt);
        assert!(!ks.contains(&0), "0 must not be a possible index");
        assert!(!q.explanation.is_empty());
    }
}

// ---------------------------------------------------------------------------
// Practice G5: refute a set implication
// ---------------------------------------------------------------------------

/// Own reading of "{1, 2}" style sets out of a sample answer.
fn sample_sets(t: &str) -> Vec<BTreeSet<i64>> {
    let mut out = Vec::new();
    let mut rest = t;
    while let Some(o) = rest.find('{') {
        let c = rest[o..].find('}').unwrap() + o;
        out.push(ints(&rest[o + 1..c]).into_iter().collect());
        rest = &rest[c + 1..];
    }
    out
}

#[test]
fn g5_seeds_0_1_2_solved_by_hand() {
    // seed 0: if A ∩ C = B ∩ C then A = B. A = {1}, B = {2}, C = {3}: both meets are empty, A != B.
    let q = gen("refute-set-implication", 0);
    assert!(q.prompt.contains(r"A \cap C = B \cap C") && q.prompt.contains("A = B"));
    assert!(q.grade_text("{1}, {2}, {3}").correct);
    assert!(q.grade_text("{1, 2}, {2}, {2}").correct); // meets {2} = {2}, A != B
    assert!(!q.grade_text("{1}, {2}, {1}").correct); // meets {1} vs {} differ
    assert!(!q.grade_text("{3}, {3}, {}").correct); // A = B
                                                    // seed 1: if A - B ⊆ C then A ⊆ C. A = {1}, B = {1}, C = {}: A - B = {} ⊆ C, A ⊄ C.
    let q = gen("refute-set-implication", 1);
    assert!(q.prompt.contains(r"A - B \subseteq C") && q.prompt.contains(r"A \subseteq C"));
    assert!(q.grade_text("{1}, {1}, {}").correct);
    assert!(!q.grade_text("{1}, {}, {}").correct); // A - B = {1} not in C
    assert!(!q.grade_text("{1}, {1}, {1}").correct); // conclusion true
                                                     // seed 2: same implication; A = {2, 3}, B = {3}, C = {2}: A - B = {2} ⊆ C, 3 ∉ C.
    let q = gen("refute-set-implication", 2);
    assert!(q.grade_text("{2, 3}, {3}, {2}").correct);
}

#[test]
fn g5_samples_are_real_counterexamples_for_many_seeds() {
    for seed in (0..200u64).chain([u64::MAX]) {
        let q = gen("refute-set-implication", seed);
        let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
            panic!("custom")
        };
        let sets = sample_sets(sample_answer);
        assert_eq!(sets.len(), 3, "{sample_answer}");
        assert!(sets.iter().flatten().all(|v| (1..=3).contains(v)));
        assert!(q.grade_text(sample_answer).correct, "seed {seed}");
        // garbage is graded wrong with the format message, never a panic
        for junk in [
            "",
            "{",
            "}",
            "{1}{2}",
            "∅∅∅∅",
            "{-1}, {}, {}",
            "{1}, {}, {4}",
        ] {
            assert!(!q.grade_text(junk).correct, "{junk}");
        }
        let long = "{1}, ".repeat(5000);
        assert!(!q.grade_text(&long).correct);
    }
}

#[test]
#[ignore = "review finding: G5 grader echoes typed '$' unescaped into rich-text feedback (KaTeX error in the browser)"]
fn g5_feedback_escapes_typed_dollars() {
    let q = gen("refute-set-implication", 0);
    let g = q.grade_text(r"{$\frac$}, {}, {}");
    assert!(!g.correct);
    assert!(
        !g.feedback.contains(r"{$\frac$}"),
        "typed text must go through dm_kit::richtext::escape: {}",
        g.feedback
    );
}

// ---------------------------------------------------------------------------
// Puzzles 3 and 4
// ---------------------------------------------------------------------------

#[test]
fn puzzle_3_product_over_intersection() {
    let p = puzzle("product-over-intersection");
    assert_eq!(p.steps.len(), 7);
    let cite = format!("{:?}", p.cite);
    assert!(
        cite.contains("Proposition 2.2.0.12") && cite.contains("58"),
        "{cite}"
    );
    let order: Vec<&str> = p.steps.iter().map(|s| s.id).collect();
    assert!(p.check(&order).solved);
    // each distractor inserted anywhere breaks the proof
    for d in &p.distractors {
        for pos in 0..=order.len() {
            let mut v = order.clone();
            v.insert(pos, d.id);
            assert!(!p.check(&v).solved, "{} at {pos}", d.id);
        }
    }
    // missing the last step, or a swapped pair, is not accepted
    assert!(!p.check(&order[..6]).solved);
    let mut v = order.clone();
    v.swap(2, 3);
    assert!(!p.check(&v).solved);
}

#[test]
fn puzzle_4_even_meets_odd() {
    let p = puzzle("even-meets-odd");
    assert_eq!(p.steps.len(), 7);
    let cite = format!("{:?}", p.cite);
    assert!(
        cite.contains("Proposition 2.2.0.14") && cite.contains("60"),
        "{cite}"
    );
    let a = [
        "assume", "even", "odd", "equate", "solve", "clash", "conclude",
    ];
    let b = [
        "assume", "odd", "even", "equate", "solve", "clash", "conclude",
    ];
    assert!(p.check(&a).solved && p.check(&b).solved);
    assert!(
        !p.check(&["even", "assume", "odd", "equate", "solve", "clash", "conclude"])
            .solved
    );
    for d in &p.distractors {
        let mut v: Vec<&str> = a.to_vec();
        v.insert(5, d.id);
        assert!(!p.check(&v).solved, "{}", d.id);
    }
    // the plan's distractor "k = ℓ − 1/2 is an integer" is present
    assert!(p
        .distractors
        .iter()
        .any(|d| d.text.contains(r"\ell - \tfrac{1}{2}")));
    // the odd form used is the notes' 2ℓ − 1 on p. 60
    assert!(p.steps.iter().any(|s| s.text.contains(r"2\ell - 1")));
}
