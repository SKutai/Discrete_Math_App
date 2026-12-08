//! Independent review tests for Unit B (Notes 4.1.1): engine edge cases,
//! brute-force cross-checks and generator answers recomputed from the prompt.

use area_induction::content::s4_1_1;
use area_induction::engine::common::EngineError;
use area_induction::engine::divalg::{div_alg, nonempty_witness, s_elements, MAX_S_ELEMENTS};
use area_induction::engine::numtheory::{euclid_chain, ext_gcd};
use dm_kit::practice::{Answer, QuestionKind};

fn brute_gcd(m: i128, n: i128) -> i128 {
    (1..=m.abs().min(n.abs()))
        .rev()
        .find(|k| m % k == 0 && n % k == 0)
        .unwrap()
}

#[test]
fn div_alg_exhaustive_small_with_negative_and_zero() {
    for m in -60i128..=60 {
        for n in 1i128..=15 {
            let (q, r) = div_alg(m, n).unwrap();
            assert_eq!(m, n * q + r);
            assert!((0..n).contains(&r), "m={m} n={n}");
            // r is the least element of S by brute force
            let least = (-100i128..=100)
                .map(|x| m - n * x)
                .filter(|v| *v >= 0)
                .min()
                .unwrap();
            assert_eq!(r, least);
        }
    }
}

#[test]
fn div_alg_rejects_nonpositive_divisor_and_handles_extremes() {
    for n in [0, -1, i128::MIN, -7] {
        assert!(matches!(div_alg(5, n), Err(EngineError::Invalid(_))));
        assert!(matches!(s_elements(5, n, 3), Err(EngineError::Invalid(_))));
        assert!(matches!(
            nonempty_witness(5, n),
            Err(EngineError::Invalid(_))
        ));
    }
    assert_eq!(div_alg(0, 1), Ok((0, 0)));
    assert_eq!(div_alg(-1, 1), Ok((-1, 0)));
    assert_eq!(div_alg(-1, 2), Ok((-1, 1)));
    assert_eq!(div_alg(i128::MIN, 2), Ok((i128::MIN / 2, 0)));
    assert_eq!(div_alg(i128::MIN, i128::MAX), Ok((-2, i128::MAX - 1)));
    let (q, r) = div_alg(i128::MIN + 1, 3).unwrap();
    assert!((0..3).contains(&r));
    assert_eq!(q.wrapping_mul(3).wrapping_add(r), i128::MIN + 1);
}

#[test]
fn s_elements_caps_and_empty() {
    assert_eq!(s_elements(-5, 3, 0), Ok(vec![]));
    assert_eq!(s_elements(-5, 3, 1).unwrap(), vec![(-2, 1)]);
    assert_eq!(
        s_elements(0, 1, MAX_S_ELEMENTS).unwrap().len(),
        MAX_S_ELEMENTS
    );
    assert!(matches!(
        s_elements(0, 1, MAX_S_ELEMENTS + 1),
        Err(EngineError::OutOfRange(_))
    ));
    assert!(matches!(
        s_elements(0, 1, usize::MAX),
        Err(EngineError::OutOfRange(_))
    ));
    // consecutive elements differ by exactly n, x decreases by 1
    let v = s_elements(-1000, 7, 30).unwrap();
    for w in v.windows(2) {
        assert_eq!(w[1].0, w[0].0 - 1);
        assert_eq!(w[1].1, w[0].1 + 7);
    }
    // near the top of i128: must be Err(Overflow), never panic or wrap
    assert!(matches!(
        s_elements(i128::MAX - 3, i128::MAX - 2, 2),
        Err(EngineError::Overflow)
    ));
    assert!(s_elements(i128::MIN, i128::MAX, 30).is_err());
    assert!(s_elements(i128::MAX, 1, 30).is_ok());
}

#[test]
fn witness_is_always_valid_when_ok() {
    for m in [
        -1000i128,
        -17,
        -1,
        0,
        1,
        17,
        1000,
        i128::MAX / 3,
        i128::MIN / 3,
    ] {
        for n in [1i128, 2, 5, 1_000_000] {
            if let Ok((x, v)) = nonempty_witness(m, n) {
                assert_eq!(x, -m.abs());
                assert_eq!(v, m - n * x);
                assert!(v >= 0);
            }
        }
    }
    assert_eq!(nonempty_witness(i128::MIN, 1), Err(EngineError::Overflow));
    assert_eq!(nonempty_witness(-1, 1), Ok((-1, 0)));
    assert_eq!(nonempty_witness(0, 1_000), Ok((0, 0)));
}

#[test]
fn ext_gcd_all_sign_combinations_vs_brute_force() {
    for m in -35i128..=35 {
        for n in -35i128..=35 {
            if m == 0 || n == 0 {
                assert!(matches!(ext_gcd(m, n), Err(EngineError::Invalid(_))));
                assert!(matches!(euclid_chain(m, n), Err(EngineError::Invalid(_))));
                continue;
            }
            let (d, s, t) = ext_gcd(m, n).unwrap();
            assert!(d > 0);
            assert_eq!(d, brute_gcd(m, n), "m={m} n={n}");
            assert_eq!(s * m + t * n, d, "m={m} n={n}");
            // d is the least positive combination (brute force over a window)
            let least = (-40i128..=40)
                .flat_map(|x| (-40i128..=40).map(move |y| x * m + y * n))
                .filter(|v| *v > 0)
                .min()
                .unwrap();
            assert_eq!(least, d, "m={m} n={n}");
            let chain = euclid_chain(m, n).unwrap();
            assert_eq!(chain.first().unwrap().a, m.abs().max(n.abs()));
            assert_eq!(chain.last().unwrap().r, 0);
            assert_eq!(chain.last().unwrap().b, d);
            for w in chain.windows(2) {
                assert_eq!((w[1].a, w[1].b), (w[0].b, w[0].r));
            }
        }
    }
}

#[test]
fn gcd_edge_values() {
    assert_eq!(ext_gcd(1, 1).map(|x| x.0), Ok(1));
    assert_eq!(ext_gcd(-1, -1).map(|x| x.0), Ok(1));
    assert_eq!(ext_gcd(1, -1).map(|x| x.0), Ok(1));
    assert_eq!(ext_gcd(5, 5).map(|x| x.0), Ok(5));
    assert_eq!(ext_gcd(-5, 15).map(|x| x.0), Ok(5));
    assert_eq!(ext_gcd(i128::MAX, 1).map(|x| x.0), Ok(1));
    assert_eq!(ext_gcd(i128::MAX, i128::MAX).map(|x| x.0), Ok(i128::MAX));
    assert_eq!(ext_gcd(i128::MAX, -i128::MAX).map(|x| x.0), Ok(i128::MAX));
    assert_eq!(ext_gcd(i128::MIN, 1), Err(EngineError::Overflow));
    assert_eq!(ext_gcd(1, i128::MIN), Err(EngineError::Overflow));
    assert_eq!(
        euclid_chain(i128::MIN, i128::MIN),
        Err(EngineError::Overflow)
    );
    // consecutive Fibonacci numbers: the longest Euclid runs; no overflow in coefficients
    let (mut a, mut b) = (1i128, 1i128);
    for _ in 0..170 {
        let c = a + b;
        a = b;
        b = c;
        if let Ok((d, s, t)) = ext_gcd(b, a) {
            assert_eq!(d, 1);
            assert_eq!(s.wrapping_mul(b).wrapping_add(t.wrapping_mul(a)), 1);
        }
    }
}

// ---- generators -----------------------------------------------------------

fn nums(prompt: &str) -> Vec<i128> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = prompt.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if c.is_ascii_digit() || (*c == '-' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            cur.push(*c);
        } else if !cur.is_empty() {
            out.push(cur.parse().unwrap());
            cur.clear();
        }
    }
    if !cur.is_empty() {
        out.push(cur.parse().unwrap());
    }
    out
}

fn gens() -> Vec<dm_kit::PracticeGen> {
    s4_1_1::section().practice
}

#[test]
fn generators_are_deterministic_and_never_panic_at_extreme_seeds() {
    for g in gens() {
        for seed in [0u64, 1, 2, 7, 1 << 32, u64::MAX / 2, u64::MAX - 1, u64::MAX] {
            let a = (g.generate)(seed);
            let b = (g.generate)(seed);
            assert_eq!(a.prompt, b.prompt, "{} {seed}", g.id);
            assert!(!a.prompt.is_empty() && !a.explanation.is_empty());
            assert!(
                !a.prompt.contains("NaN") && !a.prompt.contains("{"),
                "{}",
                a.prompt
            );
            assert!(a.grade(&a.correct_answer()).correct);
        }
    }
}

#[test]
fn division_generators_match_recomputation() {
    for seed in 0..400u64 {
        for g in gens() {
            if g.id != "bwo-remainder" && g.id != "bwo-quotient" {
                continue;
            }
            let q = (g.generate)(seed);
            let v = nums(&q.prompt);
            // prompt contains "0 le r < n" so digits: 0, m, n; find m and n by the tail
            let (m, n) = (v[v.len() - 2], v[v.len() - 1]);
            let (qq, rr) = div_alg(m, n).unwrap();
            let want = if g.id == "bwo-remainder" { rr } else { qq };
            match q.kind {
                QuestionKind::Numeric { answer } => {
                    assert_eq!(i128::from(answer), want, "{}", q.prompt)
                }
                _ => panic!("numeric expected"),
            }
            assert!(n >= 2 && m.abs() <= 200);
            assert!(q.explanation.contains(&format!("{rr}")));
        }
    }
}

#[test]
fn gcd_generator_matches_recomputation_and_pairs_are_unambiguous() {
    for seed in 0..400u64 {
        let g = gens().into_iter().find(|g| g.id == "gcd-value").unwrap();
        let q = (g.generate)(seed);
        let v = nums(&q.prompt);
        assert_eq!(v.len(), 2, "{}", q.prompt);
        let d = brute_gcd(v[0], v[1]);
        match q.kind {
            QuestionKind::Numeric { answer } => assert_eq!(i128::from(answer), d, "{}", q.prompt),
            _ => panic!(),
        }
        assert!(q.explanation.contains(&format!("{d}")));
    }
}

#[test]
fn bezout_generator_truth_matches_arithmetic() {
    let g = gens().into_iter().find(|g| g.id == "bezout-pair").unwrap();
    let (mut yes, mut no) = (0, 0);
    for seed in 0..400u64 {
        let q = (g.generate)(seed);
        // "(s) cdot (m) + (t) cdot (n) equals gcd(m, n)"
        let v = nums(&q.prompt);
        assert_eq!(v.len(), 6, "{}", q.prompt);
        let (s, m, t, n, m2, n2) = (v[0], v[1], v[2], v[3], v[4], v[5]);
        assert_eq!((m, n), (m2, n2));
        let truth = s * m + t * n == brute_gcd(m, n);
        match q.kind {
            QuestionKind::TrueFalse { answer } => {
                assert_eq!(answer, truth, "{}", q.prompt);
                if answer {
                    yes += 1
                } else {
                    no += 1
                }
            }
            _ => panic!(),
        }
    }
    assert!(yes > 50 && no > 50, "{yes} {no}");
}

#[test]
fn digit_generator_truth_matches_arithmetic() {
    let g = gens().into_iter().find(|g| g.id == "digit-test").unwrap();
    for seed in 0..600u64 {
        let q = (g.generate)(seed);
        let v = nums(&q.prompt);
        let (p, n) = (v[v.len() - 2], v[v.len() - 1]);
        assert!(p == 3 || p == 11);
        match q.kind {
            QuestionKind::TrueFalse { answer } => assert_eq!(answer, n % p == 0, "{}", q.prompt),
            _ => panic!(),
        }
        let verdict = if n % p == 0 { r"\mid" } else { r"\nmid" };
        assert!(q.explanation.contains(verdict), "{}", q.explanation);
    }
}

#[test]
fn flaw_generators_have_one_correct_option_and_distinct_texts() {
    for id in ["flaw-gcd-set", "flaw-division-set"] {
        let g = gens().into_iter().find(|g| g.id == id).unwrap();
        let q = (g.generate)(3);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        assert_eq!(options.len(), 5);
        assert!(*correct < options.len());
        assert!(q.explanation.contains(&format!("Step {}", correct + 1)));
        for wrong in 0..options.len() {
            assert_eq!(q.grade(&Answer::Choice(wrong)).correct, wrong == *correct);
        }
    }
}
