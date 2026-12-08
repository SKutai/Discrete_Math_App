//! Independent review tests for the P1 lab "Recurrence versus closed form" (Notes §4.2,
//! Propositions 4.2.0.3 (p. 99) and 4.2.0.4 (p. 100), and our variants of Exercises
//! 4.2.1.1, 4.2.1.3 and 4.2.1.5 (p. 103)): edge cases, the overflow boundary, and
//! brute-force cross-checks written from the statements, not from the engine.

use area_induction::engine::common::EngineError;
use area_induction::engine::recur::{
    by_key, closed_form, closed_terms, first_mismatch, info, largest_safe_upto, proof_check,
    step_check, terms, RecId, ALL, MAX_UPTO,
};

/// The statement of each entry, typed in again: (start, a_start, a_{start+1}, p, q).
fn statement(rec: RecId) -> (u32, i128, i128, i128, i128) {
    match rec {
        RecId::TwoPowPlusOne => (1, 3, 5, 3, -2),
        RecId::ThreeTwoPow => (1, 1, 8, 1, 2),
        RecId::FourSix => (0, 1, 5, 10, -24),
        RecId::ThreePow => (1, 3, 9, 7, -12),
        RecId::DoubleRoot => (0, 1, 6, 6, -9),
        RecId::WrongClaim => (0, 0, 1, 1, 2),
    }
}

/// The claimed closed form as an `f64` (only used for magnitudes).
fn claim_f64(rec: RecId, n: u32) -> f64 {
    let n = f64::from(n);
    match rec {
        RecId::TwoPowPlusOne => 2f64.powf(n) + 1.0,
        RecId::ThreeTwoPow => 3.0 * 2f64.powf(n - 1.0),
        RecId::FourSix => (4f64.powf(n) + 6f64.powf(n)) / 2.0,
        RecId::ThreePow => 3f64.powf(n),
        RecId::DoubleRoot => (n + 1.0) * 3f64.powf(n),
        RecId::WrongClaim => 2f64.powf(n),
    }
}

/// Recurrence terms with checked arithmetic, `None` once anything overflows.
fn naive_terms(rec: RecId, upto: u32) -> Option<Vec<i128>> {
    let (s, a0, a1, p, q) = statement(rec);
    let mut v: Vec<i128> = Vec::new();
    for n in s..=upto {
        let i = (n - s) as usize;
        let x = match i {
            0 => a0,
            1 => a1,
            _ => p
                .checked_mul(v[i - 1])?
                .checked_add(q.checked_mul(v[i - 2])?)?,
        };
        v.push(x);
    }
    Some(v)
}

/// The claimed closed form, written from the statement with checked arithmetic.
fn naive_claim(rec: RecId, n: u32) -> Option<i128> {
    let nn = i128::from(n);
    match rec {
        RecId::TwoPowPlusOne => 2i128.checked_pow(n)?.checked_add(1),
        RecId::ThreeTwoPow => {
            let s = if n % 2 == 0 { 2 } else { -2 };
            3i128.checked_mul(2i128.checked_pow(n - 1)?)?.checked_add(s)
        }
        RecId::FourSix => Some(4i128.checked_pow(n)?.checked_add(6i128.checked_pow(n)?)? / 2),
        RecId::ThreePow => 3i128.checked_pow(n),
        RecId::DoubleRoot => (nn + 1).checked_mul(3i128.checked_pow(n)?),
        RecId::WrongClaim => 2i128.checked_pow(n)?.checked_sub(1),
    }
}

#[test]
fn library_matches_the_statements() {
    for rec in ALL {
        let inf = info(rec);
        let (s, a0, a1, p, q) = statement(rec);
        assert_eq!(
            (inf.start, inf.init, inf.p, inf.q),
            (s, [a0, a1], p, q),
            "{rec:?}"
        );
        // the TeX names the range where the recurrence is used: start + 2 onwards
        assert!(
            inf.rec_tex.contains(&format!(r"\ge {}", s + 2)),
            "{rec:?}: {}",
            inf.rec_tex
        );
        assert_eq!(by_key(inf.key), Some(rec));
    }
    // citations
    assert!(info(RecId::TwoPowPlusOne)
        .source
        .contains("Proposition 4.2.0.3 (p. 99)"));
    assert!(info(RecId::ThreeTwoPow)
        .source
        .contains("Proposition 4.2.0.4 (p. 100)"));
    for r in [RecId::FourSix, RecId::ThreePow, RecId::DoubleRoot] {
        assert!(info(r).source.contains("(p. 103)"), "{r:?}");
        assert!(info(r).source.starts_with("our variant"), "{r:?}");
    }
    // exactly one wrong claim
    assert_eq!(ALL.iter().filter(|r| !info(**r).correct).count(), 1);
    assert!(!info(RecId::WrongClaim).correct);
}

/// Characteristic roots: for a_n = p a_{n-1} + q a_{n-2}, each root r satisfies r^2 = p r + q,
/// and the claimed closed forms are combinations of r^n (or (c + d n) r^n for a double root).
#[test]
fn characteristic_roots_fit_the_closed_forms() {
    let roots: [(RecId, i128, i128); 5] = [
        (RecId::TwoPowPlusOne, 2, 1),
        (RecId::ThreeTwoPow, 2, -1),
        (RecId::FourSix, 4, 6),
        (RecId::ThreePow, 3, 4),
        (RecId::DoubleRoot, 3, 3),
    ];
    for (rec, r1, r2) in roots {
        let inf = info(rec);
        for r in [r1, r2] {
            assert_eq!(r * r, inf.p * r + inf.q, "{rec:?} root {r}");
        }
        assert_eq!(r1 + r2, inf.p, "{rec:?}");
        assert_eq!(-r1 * r2, inf.q, "{rec:?}");
    }
    // the wrong claim's recurrence has roots 2 and -1, but 2^n - 1 uses the root 1
    let w = info(RecId::WrongClaim);
    assert_ne!(1, w.p + w.q);
}

#[test]
fn brute_force_terms_and_claims_up_to_the_safe_bound() {
    for rec in ALL {
        let inf = info(rec);
        let top = largest_safe_upto(rec);
        for upto in 0..=top {
            let t = terms(rec, upto).expect("safe");
            let c = closed_terms(rec, upto).expect("safe");
            assert_eq!(Some(t.clone()), naive_terms(rec, upto), "{rec:?} {upto}");
            let want_len = if upto < inf.start {
                0
            } else {
                (upto - inf.start + 1) as usize
            };
            assert_eq!(t.len(), want_len);
            assert_eq!(c.len(), want_len);
            for (i, v) in c.iter().enumerate() {
                let n = inf.start + i as u32;
                assert_eq!(Some(*v), naive_claim(rec, n), "{rec:?} n={n}");
            }
        }
    }
}

#[test]
fn overflow_is_reported_only_near_the_i128_limit() {
    for rec in ALL {
        let top = largest_safe_upto(rec);
        if top < MAX_UPTO {
            let n = top + 1;
            assert!(terms(rec, n).is_err() || closed_terms(rec, n).is_err());
            // a spurious early overflow would show up as a small true value here
            let mag = claim_f64(rec, n).max(claim_f64(rec, n - 1) * 10.0);
            assert!(
                mag > 2f64.powi(120),
                "{rec:?} overflow at n = {n}, value {mag}"
            );
        }
        // errors are typed, never panics
        for upto in 0..=MAX_UPTO + 3 {
            match terms(rec, upto) {
                Ok(_) | Err(EngineError::Overflow) => assert!(upto <= MAX_UPTO),
                Err(EngineError::OutOfRange(_)) => assert!(upto > MAX_UPTO),
                Err(e) => panic!("{rec:?} {upto}: {e:?}"),
            }
            let _ = first_mismatch(rec, upto);
            let _ = proof_check(rec, upto);
            let _ = step_check(rec, upto);
            let _ = closed_form(rec, upto);
        }
    }
    // the expected boundaries: 2^60 and 3 * 2^59 fit, 6^n stops below 60
    assert_eq!(largest_safe_upto(RecId::TwoPowPlusOne), 60);
    assert_eq!(largest_safe_upto(RecId::ThreeTwoPow), 60);
    assert!(largest_safe_upto(RecId::FourSix) >= 45);
    assert_eq!(largest_safe_upto(RecId::ThreePow), 60);
}

#[test]
fn hand_values_from_the_notes() {
    // Prop 4.2.0.3: g_3 = 3*5 - 2*3 = 9 = 2^3 + 1
    assert_eq!(terms(RecId::TwoPowPlusOne, 3).unwrap(), vec![3, 5, 9]);
    // Prop 4.2.0.4: a_3 = 8 + 2 = 10, a_4 = 10 + 16 = 26, a_5 = 26 + 20 = 46, a_6 = 46 + 52 = 98
    assert_eq!(
        terms(RecId::ThreeTwoPow, 6).unwrap(),
        vec![1, 8, 10, 26, 46, 98]
    );
    assert_eq!(closed_form(RecId::ThreeTwoPow, 6).unwrap(), 3 * 32 + 2);
    assert_eq!(closed_form(RecId::ThreeTwoPow, 1).unwrap(), 1);
    // our variants
    assert_eq!(terms(RecId::FourSix, 4).unwrap(), vec![1, 5, 26, 140, 776]);
    assert_eq!(closed_form(RecId::FourSix, 4).unwrap(), (256 + 1296) / 2);
    assert_eq!(
        terms(RecId::DoubleRoot, 4).unwrap(),
        vec![1, 6, 27, 108, 405]
    );
    assert_eq!(closed_form(RecId::DoubleRoot, 4).unwrap(), 5 * 81);
    assert_eq!(terms(RecId::ThreePow, 5).unwrap(), vec![3, 9, 27, 81, 243]);
}

#[test]
fn edge_indices() {
    for rec in ALL {
        let inf = info(rec);
        // below the start: no terms, no mismatch, closed form is Invalid
        for upto in 0..inf.start {
            assert!(terms(rec, upto).unwrap().is_empty());
            assert!(closed_terms(rec, upto).unwrap().is_empty());
            assert_eq!(first_mismatch(rec, upto).unwrap(), None);
            assert!(matches!(
                closed_form(rec, upto),
                Err(EngineError::Invalid(_))
            ));
            assert!(matches!(
                step_check(rec, upto),
                Err(EngineError::Invalid(_))
            ));
        }
        // the two base indices have no step
        assert_eq!(step_check(rec, inf.start).unwrap(), None);
        assert_eq!(step_check(rec, inf.start + 1).unwrap(), None);
        assert!(step_check(rec, inf.start + 2).unwrap().is_some());
        // the cap
        for big in [MAX_UPTO + 1, 1000, u32::MAX] {
            assert!(matches!(terms(rec, big), Err(EngineError::OutOfRange(_))));
            assert!(matches!(
                closed_terms(rec, big),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(
                first_mismatch(rec, big),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(
                proof_check(rec, big),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(
                step_check(rec, big),
                Err(EngineError::OutOfRange(_))
            ));
        }
    }
}

#[test]
fn first_mismatch_is_brute_force_first_difference() {
    for rec in ALL {
        let top = largest_safe_upto(rec);
        for upto in 0..=top {
            let a = naive_terms(rec, upto).unwrap();
            let s = info(rec).start;
            let want = a
                .iter()
                .enumerate()
                .map(|(i, v)| (s + i as u32, *v))
                .find(|(n, v)| naive_claim(rec, *n) != Some(*v))
                .map(|(n, _)| n);
            assert_eq!(first_mismatch(rec, upto).unwrap(), want, "{rec:?} {upto}");
        }
    }
}

#[test]
fn wrong_claim_true_closed_form_and_failure_everywhere() {
    let r = RecId::WrongClaim;
    let top = largest_safe_upto(r);
    let t = terms(r, top).unwrap();
    for (n, v) in t.iter().enumerate() {
        let n = n as u32;
        // the true closed form (2^n - (-1)^n) / 3, as the lab's why-panel says
        let sign = if n % 2 == 0 { 1 } else { -1 };
        let num = 2i128.pow(n) - sign;
        assert_eq!(num % 3, 0);
        assert_eq!(*v, num / 3, "n={n}");
        // the claim 2^n - 1 is right exactly at n = 0, 1
        assert_eq!(*v == 2i128.pow(n) - 1, n <= 1, "n={n}");
    }
    // the step fails at every n >= 2 and always falls short by exactly 2
    for n in 2..=top {
        let s = step_check(r, n).unwrap().unwrap();
        assert!(!s.holds);
        assert_eq!(s.target - s.combined, 2, "n={n}");
        assert_eq!((s.k, s.n), (n - 1, n));
    }
    let pc = proof_check(r, top).unwrap();
    assert!(pc.bases_ok);
    assert_eq!(pc.first_bad_base, None);
    assert_eq!(pc.first_bad_step, Some(2));
    // with upto below the first step there is nothing to fail yet
    assert_eq!(proof_check(r, 1).unwrap().first_bad_step, None);
    assert_eq!(proof_check(r, 0).unwrap().first_bad_step, None);
}

#[test]
fn step_check_uses_k_and_k_minus_one() {
    for rec in ALL {
        let inf = info(rec);
        let top = largest_safe_upto(rec);
        for n in (inf.start + 2)..=top {
            let s = step_check(rec, n).unwrap().unwrap();
            assert_eq!(s.k, n - 1);
            assert_eq!(s.at_k, naive_claim(rec, n - 1).unwrap());
            assert_eq!(s.at_k_minus_1, naive_claim(rec, n - 2).unwrap());
            assert_eq!(s.target, naive_claim(rec, n).unwrap());
            assert_eq!(s.combined, inf.p * s.at_k + inf.q * s.at_k_minus_1);
            assert_eq!(s.holds, s.combined == s.target);
            assert_eq!(s.holds, inf.correct, "{rec:?} {n}");
        }
    }
}
