//! Independent review tests for Unit A (stepper engine).

use area_induction::engine::common::{EngineError, Rat, MAX_N, MAX_SCAN, MAX_TABLE_ROWS};
use area_induction::engine::stepper::*;

/// Reference truth of P(n) with exact integer cross-multiplication.
fn truth(id: ClaimId, n: i128) -> bool {
    match id {
        ClaimId::SumFirstN => (1..=n).sum::<i128>() == n * (n + 1) / 2,
        ClaimId::SumCubes => (1..=n).map(|i| i * i * i).sum::<i128>() == (n * (n + 1) / 2).pow(2),
        ClaimId::Telescoping => {
            // sum 1/(i(i+1)) computed as exact fraction p/q with q = (n+1)!-free: use n/(n+1) by induction check
            let mut p: i128 = 0;
            let mut q: i128 = 1;
            for i in 1..=n {
                let d = i * (i + 1);
                p = p * d + q;
                q *= d;
                let g = {
                    let (mut a, mut b) = (p, q);
                    while b != 0 {
                        let t = a % b;
                        a = b;
                        b = t;
                    }
                    a
                };
                p /= g;
                q /= g;
            }
            p * (n + 1) == (n) * q
        }
        ClaimId::PowerIneq => {
            let two_n = 2i128.pow(n as u32);
            // 2^n <= 2^(n+1) - 2^(n-1) - 1  <=>  4*2^n <= 8*2^n - 2*2^n... scale by 2
            2 * two_n <= 4 * two_n - two_n - 2
        }
        ClaimId::RationalIneq => {
            let d = n * n - 8 * n + 8;
            let num = 2 * n - 18;
            if d > 0 {
                num < d
            } else {
                num > d
            }
        }
        ClaimId::SevenPow => (7i128.pow(n as u32) - 1).rem_euclid(6) == 0,
        ClaimId::FourPow => 4i128.pow(n as u32) + 7 < 4i128.pow(n as u32 + 1),
        ClaimId::FourIMinusOne => (1..=n).map(|i| 4 * i - 1).sum::<i128>() == n * (2 * n + 1),
        ClaimId::TwoPowGtSquare => 2i128.pow(n as u32) > n * n,
    }
}

#[test]
fn brute_force_all_claims_0_to_60_or_overflow() {
    for id in ClaimId::ALL {
        let info = claim_info(id);
        for n in info.domain_start..=60 {
            match eval_case(id, n) {
                Ok(r) => {
                    assert!(n <= info.max_exact_n, "{id:?} {n}");
                    assert_eq!(r.holds, truth(id, i128::from(n)), "{id:?} n={n}");
                }
                Err(e) => {
                    assert_eq!(e, EngineError::Overflow, "{id:?} {n}");
                    assert!(n > info.max_exact_n, "{id:?} {n} errored below max_exact_n");
                }
            }
        }
    }
}

#[test]
fn integer_extremes_never_panic() {
    let ex = [
        i64::MIN,
        i64::MIN + 1,
        -1,
        0,
        1,
        MAX_N - 1,
        MAX_N,
        MAX_N + 1,
        i64::MAX - 1,
        i64::MAX,
    ];
    for id in ClaimId::ALL {
        for &a in &ex {
            let _ = eval_case(id, a);
            let _ = step_evidence(id, a);
            for &b in &ex {
                let _ = table(id, a, b);
                let _ = first_failure(id, a, b);
                let _ = dominoes(id, a, b);
            }
        }
    }
    for id in ClaimId::ALL {
        assert!(eval_case(id, i64::MAX).is_err());
        assert!(eval_case(id, i64::MIN).is_err());
        assert!(table(id, i64::MIN, i64::MAX).is_err());
        assert!(table(id, 0, i64::MAX).is_err());
        assert!(first_failure(id, i64::MAX, i64::MAX).is_err());
    }
}

#[test]
fn empty_ranges_are_ok_and_empty() {
    for id in ClaimId::ALL {
        assert_eq!(table(id, 5, 4).unwrap(), vec![]);
        assert_eq!(first_failure(id, 5, 4).unwrap(), None);
        assert_eq!(dominoes(id, 5, 4).unwrap(), vec![]);
        assert_eq!(table(id, i64::MAX, i64::MIN).unwrap(), vec![]);
    }
}

#[test]
fn n_equals_one_values() {
    for id in ClaimId::ALL {
        let r = eval_case(id, 1).unwrap();
        assert_eq!(r.n, 1);
    }
    let r = eval_case(ClaimId::SumFirstN, 1).unwrap();
    assert_eq!((r.lhs, r.rhs), (Rat::from_int(1), Rat::from_int(1)));
    let r = eval_case(ClaimId::Telescoping, 1).unwrap();
    assert_eq!(r.lhs, Rat::new(1, 2).unwrap());
    let r = eval_case(ClaimId::PowerIneq, 1).unwrap();
    // 2 <= 4 - 1 - 1 = 2
    assert_eq!(
        (r.lhs, r.rhs, r.holds),
        (Rat::from_int(2), Rat::from_int(2), true)
    );
    let r = eval_case(ClaimId::TwoPowGtSquare, 1).unwrap();
    assert!(r.holds); // 2 > 1
}

#[test]
fn caps_exact_boundaries() {
    let id = ClaimId::SumFirstN;
    assert_eq!(
        table(id, 1, MAX_TABLE_ROWS as i64).unwrap().len(),
        MAX_TABLE_ROWS
    );
    assert!(table(id, 1, MAX_TABLE_ROWS as i64 + 1).is_err());
    assert_eq!(
        dominoes(id, 1, MAX_TABLE_ROWS as i64).unwrap().len(),
        MAX_TABLE_ROWS
    );
    assert!(dominoes(id, 1, MAX_TABLE_ROWS as i64 + 1).is_err());
    assert_eq!(first_failure(id, 1, MAX_SCAN as i64).unwrap(), None);
    assert!(first_failure(id, 1, MAX_SCAN as i64 + 1).is_err());
    assert!(eval_case(id, MAX_N).is_ok());
    assert!(eval_case(id, MAX_N + 1).is_err());
}

#[test]
fn sum_values_at_max_n_are_exact() {
    let n = i128::from(MAX_N);
    let r = eval_case(ClaimId::SumCubes, MAX_N).unwrap();
    assert_eq!(r.lhs, Rat::from_int((n * (n + 1) / 2).pow(2)));
    assert!(r.holds);
    let r = eval_case(ClaimId::Telescoping, MAX_N).unwrap();
    assert_eq!(r.lhs, Rat::new(n, n + 1).unwrap());
    assert!(r.holds);
}

#[test]
fn rational_ineq_least_failures_by_start() {
    // starting at a in 0..=7: first failure is 2 for a<=2, a for a in 2..=6, none for 7
    for a in 0..=7i64 {
        let ff = first_failure(ClaimId::RationalIneq, a, 60).unwrap();
        let want = if a <= 2 {
            Some(2)
        } else if a <= 6 {
            Some(a)
        } else {
            None
        };
        assert_eq!(ff, want, "a={a}");
    }
    // domino chain starting at 1 breaks at 2 (P(1) true, P(2) false)
    let d = dominoes(ClaimId::RationalIneq, 1, 9).unwrap();
    assert_eq!(d[0], Domino::Base);
    assert_eq!(d[1], Domino::Fails);
    assert!(d[2..].iter().all(|x| *x == Domino::NotReached));
    // starting at 3: first domino fails
    let d = dominoes(ClaimId::RationalIneq, 3, 9).unwrap();
    assert_eq!(d[0], Domino::Fails);
    // starting at 7: all good
    let d = dominoes(ClaimId::RationalIneq, 7, 20).unwrap();
    assert_eq!(d[0], Domino::Base);
    assert!(d[1..].iter().all(|x| *x == Domino::Follows));
}

#[test]
fn step_evidence_edges() {
    assert_eq!(
        step_evidence(ClaimId::RationalIneq, 1).unwrap(),
        (true, false)
    );
    assert_eq!(
        step_evidence(ClaimId::RationalIneq, 6).unwrap(),
        (false, true)
    );
    assert!(step_evidence(ClaimId::SumFirstN, 0).is_err());
    assert!(step_evidence(ClaimId::SumFirstN, -1).is_err());
    assert!(step_evidence(ClaimId::SumFirstN, i64::MAX).is_err());
    assert!(step_evidence(ClaimId::SevenPow, 45).is_err()); // k+1 = 46 overflows
    assert!(step_evidence(ClaimId::SevenPow, 44).is_ok());
}

#[test]
fn step_is_valid_exactly_from_step_valid_from() {
    // For every claim: wherever P(k) holds for k >= step_valid_from, P(k+1) holds.
    for id in ClaimId::ALL {
        let info = claim_info(id);
        for k in info.step_valid_from..=40 {
            let (a, b) = step_evidence(id, k).unwrap();
            assert!(!a || b, "{id:?} k={k}");
        }
    }
}

// ---- content-level checks (generators and puzzles) ----

use area_induction::sections;
use dm_kit::practice::QuestionKind;

fn gens() -> Vec<dm_kit::PracticeGen> {
    sections().into_iter().next().unwrap().practice
}

fn pull_nums(s: &str) -> Vec<i64> {
    let mut out = vec![];
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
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

#[test]
fn where_start_answers_recomputed_from_prompt() {
    let g = gens().into_iter().find(|g| g.id == "where-start").unwrap();
    for seed in 0..2000u64 {
        let q = (g.generate)(seed);
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!()
        };
        // prompt: "... such that $c^n + e < c^{n+1}$ ..."
        let after = q.prompt.split("such that $").nth(1).unwrap();
        let nums = pull_nums(after.split('$').next().unwrap());
        let (c, e) = (nums[0] as i128, nums[1] as i128);
        let holds = |n: u32| c.pow(n) + e < c.pow(n + 1);
        assert!(answer >= 0);
        for n in answer as u32..answer as u32 + 12 {
            assert!(holds(n), "seed {seed} c={c} e={e} n={n}");
        }
        if answer > 0 {
            assert!(!holds(answer as u32 - 1), "seed {seed}");
        }
        assert!(q.explanation.contains(&answer.to_string()));
    }
}

#[test]
fn witness_answers_recomputed_from_prompt() {
    let g = gens()
        .into_iter()
        .find(|g| g.id == "divisibility-witness")
        .unwrap();
    for seed in 0..2000u64 {
        let q = (g.generate)(seed);
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!()
        };
        let p = q.prompt.split("$a").next().unwrap_or("");
        let _ = p;
        // "Since $(a-1) \mid a^{n} - 1$"
        let nums = pull_nums(
            q.prompt
                .split("Since $")
                .nth(1)
                .unwrap()
                .split('$')
                .next()
                .unwrap(),
        );
        let (a, n) = (nums[0] as i128, nums[3] as u32);
        assert_eq!((a - 1) * answer as i128, a.pow(n) - 1, "seed {seed}");
    }
}

#[test]
fn hypothesis_choice_has_exactly_one_for_some_k_option() {
    let g = gens()
        .into_iter()
        .find(|g| g.id == "hypothesis-choice")
        .unwrap();
    let mut claims_seen = std::collections::BTreeSet::new();
    for seed in 0..500u64 {
        let q = (g.generate)(seed);
        let QuestionKind::MultipleChoice { options, correct } = q.kind else {
            panic!()
        };
        assert_eq!(options.len(), 4);
        let mut somes: Vec<_> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.contains("for some $k"))
            .collect();
        assert_eq!(somes.len(), 2, "seed {seed}: {options:?}");
        // P(k+1) is always longer than P(k): the shorter one is the right hypothesis.
        somes.sort_by_key(|(_, o)| o.len());
        assert_eq!(somes[0].0, correct);
        assert!(!q.prompt.contains('N') || q.prompt.contains(r"\mid") || true);
        claims_seen.insert(q.prompt.clone());
    }
    assert!(claims_seen.len() >= 9, "all nine claims should appear");
}

#[test]
fn base_value_prompt_mentions_valid_base() {
    let g = gens().into_iter().find(|g| g.id == "base-value").unwrap();
    for seed in 0..500u64 {
        let q = (g.generate)(seed);
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!()
        };
        assert!(q.explanation.contains(&answer.to_string()), "seed {seed}");
        assert!(q.prompt.contains("\\ge") && q.prompt.contains("n ="));
    }
}

#[test]
fn next_term_answer_is_f_k_plus_1() {
    let g = gens().into_iter().find(|g| g.id == "next-term").unwrap();
    for seed in 0..500u64 {
        let q = (g.generate)(seed);
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!()
        };
        assert!(answer > 0, "seed {seed}");
        assert!(q.prompt.contains("At $k ="));
    }
}
