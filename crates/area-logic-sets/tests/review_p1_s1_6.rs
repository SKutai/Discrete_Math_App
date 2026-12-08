//! Independent review tests for the §1.6 P1 items: `engine::defeat` (the "Defeat the
//! candidate" lab: Proposition 1.6.0.4, p. 45, and Proposition 1.6.0.2, pp. 43-44), practice
//! G4 (a sum of two composites) and G5 (a counterexample with surds). Expected values are
//! worked out by hand here. Tests marked `#[ignore]` document open review findings; they fail
//! until the finding is fixed.

use dm_kit::practice::{Answer, Question, QuestionKind};

use area_logic_sets::content::s1_6::section;
use area_logic_sets::engine::defeat::{
    challenge, halving_chain, pretend_product, reduction_gcd, DefeatError,
};
use area_logic_sets::engine::rational::{Frac, Parity};

fn gen(id: &str, seed: u64) -> Question {
    let sec = section();
    let g = sec
        .practice
        .iter()
        .find(|g| g.id == id)
        .unwrap_or_else(|| panic!("generator {id}"));
    (g.generate)(seed)
}

fn f(n: i64, d: i64) -> Frac {
    Frac::new(n, d).unwrap()
}

fn text_ok(q: &Question, t: &str) -> bool {
    q.grade(&Answer::Text(t.to_string())).correct
}

// ---------------------------------------------------------------------------
// engine::defeat, pane 1: no smallest positive real (Prop 1.6.0.4)
// ---------------------------------------------------------------------------

#[test]
fn halves_by_hand() {
    // 3/7 -> 3/14; 2/4 is 1/2 -> 1/4; 1 -> 1/2; 5 -> 5/2; 10^9 -> 5*10^8
    for ((n, d), (hn, hd)) in [
        ((3, 7), (3, 14)),
        ((2, 4), (1, 4)),
        ((1, 1), (1, 2)),
        ((5, 1), (5, 2)),
        ((-6, -4), (3, 4)),
        ((1_000_000_000, 1), (500_000_000, 1)),
        ((1, 1_000_000_000), (1, 2_000_000_000)),
    ] {
        let c = challenge(f(n, d)).unwrap();
        assert_eq!((c.challenger.num, c.challenger.den), (hn, hd), "{n}/{d}");
        assert!(Frac::ZERO < c.challenger && c.challenger < c.candidate);
    }
}

#[test]
fn chain_by_hand_and_limits() {
    let v = halving_chain(f(1, 1000), 4).unwrap();
    let want = [1000, 2000, 4000, 8000, 16000];
    assert_eq!(v.len(), 5);
    for (x, d) in v.iter().zip(want) {
        assert_eq!((x.num, x.den), (1, d));
    }
    // 0 steps is just the candidate; 20 halvings of 1/10^9 still fit an i64
    assert_eq!(halving_chain(f(3, 7), 0).unwrap(), vec![f(3, 7)]);
    let long = halving_chain(f(1, 1_000_000_000), 20).unwrap();
    assert_eq!(long.last().unwrap().den, 1_000_000_000i64 << 20);
    assert!(long.windows(2).all(|w| w[1] < w[0] && Frac::ZERO < w[1]));
    // odd numerators keep the numerator
    let odd = halving_chain(f(999_999_999, 1), 3).unwrap();
    assert_eq!((odd[3].num, odd[3].den), (999_999_999, 8));
}

#[test]
fn non_positive_and_malformed_candidates_are_errors_not_panics() {
    assert_eq!(
        challenge(Frac::ZERO),
        Err(DefeatError::NotPositive { zero: true })
    );
    assert_eq!(
        challenge(f(1, -2)),
        Err(DefeatError::NotPositive { zero: false })
    );
    assert!(halving_chain(f(-1, 2), 4).is_err());
    // Frac has public fields: values that bypass `Frac::new` must not panic either.
    let huge = Frac {
        num: 1,
        den: i64::MAX,
    };
    assert_eq!(challenge(huge), Err(DefeatError::TooLarge));
    let m = Frac {
        num: i64::MAX,
        den: 1,
    };
    assert!(challenge(m).is_ok());
    assert!(halving_chain(
        Frac {
            num: 1,
            den: 1 << 60
        },
        20
    )
    .is_err());
}

// ---------------------------------------------------------------------------
// engine::defeat, pane 2: sqrt 2 times a non-zero rational (Prop 1.6.0.2)
// ---------------------------------------------------------------------------

#[test]
fn pretend_by_hand() {
    // preset q = -2/7, r/s = 3/1: sqrt2 = 3*7 / (-2*1) = 21/(-2) = -21/2; 441 - 8 = 433
    let p = pretend_product(-2, 7, 3, 1).unwrap();
    assert_eq!((p.numer, p.denom), (21, -2));
    assert_eq!(p.solved, f(-21, 2));
    assert_eq!(reduction_gcd(&p), 1);
    assert_eq!(p.near_miss, 433);
    assert_eq!((p.parity_p, p.parity_q), (Parity::Odd, Parity::Even));

    // q = 2/3, r/s = 4/6: 4*3 / (2*6) = 12/12 = 1; 1 - 2 = -1
    let p = pretend_product(2, 3, 4, 6).unwrap();
    assert_eq!((p.numer, p.denom), (12, 12));
    assert_eq!(reduction_gcd(&p), 12);
    assert_eq!(p.solved, Frac::ONE);
    assert_eq!(p.near_miss, -1);

    // q = 1, r/s = 7/5: sqrt2 = 7/5, 49 - 50 = -1 (the best near miss with small numbers)
    let p = pretend_product(1, 1, 7, 5).unwrap();
    assert_eq!(p.solved, f(7, 5));
    assert_eq!(p.near_miss, -1);

    // q = 5/12, r/s = 17/... : choose r/s = 85/144 so that sqrt2 = 85*12/(5*144) = 1020/720 = 17/12
    let p = pretend_product(5, 12, 85, 144).unwrap();
    assert_eq!((p.numer, p.denom), (1020, 720));
    assert_eq!(reduction_gcd(&p), 60);
    assert_eq!(p.solved, f(17, 12));
    assert_eq!(p.near_miss, 289 - 288);

    // r = 0: sqrt2 = 0 / (as), gcd = |as|
    let p = pretend_product(-3, 4, 0, 6).unwrap();
    assert_eq!(p.solved, Frac::ZERO);
    assert_eq!(reduction_gcd(&p), 18);
    assert_eq!(p.near_miss, -2);
}

#[test]
fn pretend_q_zero_and_zero_denominators() {
    // q = 0 in every spelling of a = 0 is refused (the proof divides by a)
    for b in [1, -1, 5, 1_000_000_000] {
        assert_eq!(pretend_product(0, b, 1, 2), Err(DefeatError::QIsZero));
        assert_eq!(pretend_product(0, b, 0, 2), Err(DefeatError::QIsZero));
    }
    assert_eq!(pretend_product(3, 0, 5, 6), Err(DefeatError::ZeroB));
    assert_eq!(pretend_product(3, 4, 5, 0), Err(DefeatError::ZeroS));
    assert_eq!(pretend_product(0, 0, 0, 0), Err(DefeatError::ZeroB));
    for bad in [1_000_000_001, -1_000_000_001, i64::MAX, i64::MIN] {
        assert_eq!(pretend_product(bad, 1, 1, 1), Err(DefeatError::TooLarge));
        assert_eq!(pretend_product(1, bad, 1, 1), Err(DefeatError::TooLarge));
        assert_eq!(pretend_product(1, 1, bad, 1), Err(DefeatError::TooLarge));
        assert_eq!(pretend_product(1, 1, 1, bad), Err(DefeatError::TooLarge));
    }
    // the q = 0 message names the reason
    assert!(DefeatError::QIsZero.to_string().contains("divide by 0"));
}

#[test]
fn pretend_extremes_by_hand() {
    let m = 1_000_000_000i64;
    // a = 10^9, b = 1, r = -10^9, s = 10^9 - 1: -10^9 / (10^9 (10^9 - 1)) = -1/999999999
    let p = pretend_product(m, 1, -m, m - 1).unwrap();
    assert_eq!(p.solved, f(-1, 999_999_999));
    assert_eq!(reduction_gcd(&p), 1_000_000_000);
    // 1 - 2 * 999999999^2 = 1 - 1999999996000000002
    assert_eq!(p.near_miss, -1_999_999_996_000_000_001);
    // sqrt2 = 10^18 / 1
    let p = pretend_product(1, m, m, 1).unwrap();
    assert_eq!(p.solved.num, 1_000_000_000_000_000_000);
    assert_eq!(p.near_miss, 10i128.pow(36) - 2);
    // and its reciprocal
    let p = pretend_product(m, 1, 1, m).unwrap();
    assert_eq!(p.solved.den, 1_000_000_000_000_000_000);
    assert_eq!(p.near_miss, 1 - 2 * 10i128.pow(36));
    // signs: all four negative is the same as all positive
    assert_eq!(
        pretend_product(-3, -4, -5, -6).unwrap().solved,
        pretend_product(3, 4, 5, 6).unwrap().solved
    );
}

#[test]
fn pretend_solution_really_satisfies_the_pretend_equation() {
    // solved * (a/b) must equal r/s exactly, for many inputs
    for a in [-9i64, -4, -1, 1, 2, 7, 1_000_000_000] {
        for b in [-5i64, 1, 3, 8, 999_999_937] {
            for (r, s) in [(0i64, 1i64), (5, 6), (-7, 3), (1_000_000_000, -1)] {
                let p = pretend_product(a, b, r, s).unwrap();
                let back = p.solved.mul(f(a, b)).unwrap();
                assert_eq!(back, f(r, s), "{a} {b} {r} {s}");
                assert!(p.solved.den > 0);
                assert_ne!(p.near_miss, 0);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// G4: a sum of two composites (three seeds by hand)
// ---------------------------------------------------------------------------

#[test]
fn g4_three_seeds_by_hand() {
    // seed 0: n = 52 = 4 + 48 (even); seed 1: n = 57 = 9 + 48 (odd); seed 2: n = 20 = 4 + 16
    let cases: [(u64, i64, &str, &[&str], &[&str]); 3] = [
        (
            0,
            52,
            "4 + 48",
            &["48 + 4", "8 + 44", "26 + 26", "25 + 27", "10, 42"],
            &["2 + 50", "1 + 51", "13 + 39", "0 + 52", "4 + 47", "52"],
        ),
        (
            1,
            57,
            "9 + 48",
            &["15 + 42", "21 + 36", "45 + 12", "25 + 32"],
            &["2 + 55", "3 + 54", "1 + 56", "23 + 34", "-3 + 60", "57 + 0"],
        ),
        (
            2,
            20,
            "4 + 16",
            &["10 + 10", "8 + 12", "6 + 14", "16 + 4"],
            &[
                "5 + 15",
                "7 + 13",
                "2 + 18",
                "1 + 19",
                "9 + 11",
                "4 + 4 + 12",
            ],
        ),
    ];
    for (seed, n, sample, good, bad) in cases {
        let q = gen("two-composites", seed);
        assert_eq!(
            q.prompt,
            format!("Write ${n}$ as a sum of two composite numbers.")
        );
        let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
            panic!("custom expected")
        };
        assert_eq!(sample_answer, sample);
        assert!(text_ok(&q, sample));
        for t in good {
            assert!(text_ok(&q, t), "seed {seed}: {t} should be accepted");
        }
        for t in bad {
            assert!(!text_ok(&q, t), "seed {seed}: {t} should be refused");
        }
        assert!(q
            .explanation
            .contains("an integer greater than $1$ that is not prime"));
    }
}

#[test]
fn g4_never_panics_on_junk() {
    let q = gen("two-composites", 0);
    for t in [
        "",
        " ",
        "−4 + 56",
        "4 + −0",
        "٤ + ٤٨",
        "99999999999999999999 + 1",
        "-9223372036854775808 + 1",
        "9223372036854775807 + 9223372036854775807",
        &"1".repeat(10_000),
        &"4 + ".repeat(2_000),
    ] {
        let g = q.grade(&Answer::Text(t.to_string()));
        assert!(!g.correct, "{t:.40}");
    }
}

/// Finding: the grader ignores the operator, so a difference or a product of the right
/// two numbers is graded "Correct: 4 + 48 = 52".
#[test]
#[ignore = "review finding: G4 accepts 4 - 48, 4 * 48 and 4 / 48 as a sum"]
fn g4_operator_other_than_plus_is_not_a_sum() {
    let q = gen("two-composites", 0); // n = 52
    for t in ["4 - 48", "4 * 48", "4 × 48", "4 / 48", "4 · 48"] {
        assert!(!text_ok(&q, t), "{t} graded correct");
    }
}

// ---------------------------------------------------------------------------
// G5: counterexample with surds (three seeds by hand)
// ---------------------------------------------------------------------------

fn options(q: &Question) -> (Vec<String>, usize) {
    let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
        panic!("multiple choice expected")
    };
    (options.clone(), *correct)
}

#[test]
fn g5_three_seeds_by_hand() {
    // seed 0: sqrt5 * (-sqrt5) = -5 rational; (2+sqrt5)^2 = 9 + 4sqrt5;
    //   (2-3sqrt5)(4-3sqrt5) = 8 - 6sqrt5 - 12sqrt5 + 45 = 53 - 18sqrt5; (3-sqrt5)(4+sqrt5) = 7 - sqrt5
    // seed 1: 3sqrt6 * sqrt6 = 18; (1-3sqrt6)(4-3sqrt6) = 58 - 15sqrt6;
    //   (4-2sqrt6)(4+sqrt6) = 4 - 4sqrt6; (4+2sqrt6)(4-sqrt6) = 4 + 4sqrt6
    // seed 2: (3+sqrt2)(2-3sqrt2) = -7sqrt2; (-1-2sqrt2)(1+sqrt2) = -5 - 3sqrt2;
    //   (-1+sqrt2)(-1-sqrt2) = 1 - 2 = -1 rational; (-2+3sqrt2)(2+2sqrt2) = 8 + 2sqrt2
    let want: [(u64, &str, usize, [&str; 4]); 3] = [
        (
            0,
            r"$\sqrt{5}$ and $-\sqrt{5}$",
            0,
            [
                "= -5$",
                r"= 9 + 4\sqrt{5}$",
                r"= 53 -18\sqrt{5}$",
                r"= 7 -\sqrt{5}$",
            ],
        ),
        (
            1,
            r"$3\sqrt{6}$ and $\sqrt{6}$",
            0,
            [
                "= 18$",
                r"= 58 -15\sqrt{6}$",
                r"= 4 -4\sqrt{6}$",
                r"= 4 + 4\sqrt{6}$",
            ],
        ),
        (
            2,
            r"$(-1 + \sqrt{2})$ and $(-1 -\sqrt{2})$",
            2,
            [
                r"= -7\sqrt{2}$",
                r"= -5 -3\sqrt{2}$",
                "= -1$",
                r"= 8 + 2\sqrt{2}$",
            ],
        ),
    ];
    for (seed, good, idx, results) in want {
        let q = gen("irrational-counterexample", seed);
        assert!(q.prompt.contains("product of two irrational numbers"));
        let (opts, correct) = options(&q);
        assert_eq!(correct, idx, "seed {seed}");
        assert_eq!(opts[correct], good, "seed {seed}");
        assert!(q.grade(&Answer::Choice(idx)).correct);
        for wrong in (0..4).filter(|&i| i != idx) {
            assert!(!q.grade(&Answer::Choice(wrong)).correct);
        }
        for r in results {
            assert!(q.explanation.contains(r), "seed {seed}: {r}");
        }
        assert_eq!(
            q.explanation.matches("rational, a counterexample").count(),
            1
        );
    }
}

#[test]
fn g5_sum_questions_appear_and_are_right() {
    // a sum question: the right pair is (a + sqrt m) and (b - sqrt m) with a rational sum a + b
    let mut found = 0;
    for seed in 0..60 {
        let q = gen("irrational-counterexample", seed);
        if !q.prompt.contains("sum of two irrational") {
            continue;
        }
        found += 1;
        let (opts, correct) = options(&q);
        let ans = &opts[correct];
        // the radical parts cancel: one +sqrt, one -sqrt with the same m and coefficient 1
        assert!(
            ans.contains(r"\sqrt{") && ans.matches(r"-\sqrt{").count() == 1,
            "{ans}"
        );
    }
    assert!(found >= 10, "{found}");
}

/// Finding: a negative factor or summand is not bracketed in the explanation, e.g.
/// `\sqrt{5} \cdot -\sqrt{5} = -5` (seed 0); ARCHITECTURE §10 asks to parenthesise negatives.
#[test]
#[ignore = "review finding: G5 explanation writes x \\cdot -y and x + -y"]
fn g5_negative_operands_are_bracketed() {
    for seed in 0..200 {
        let q = gen("irrational-counterexample", seed);
        for bad in [r"\cdot -", "+ -"] {
            assert!(
                !q.explanation.contains(bad),
                "seed {seed}: {bad} in {}",
                q.explanation
            );
        }
    }
}
