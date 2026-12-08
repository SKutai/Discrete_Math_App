//! Independent review tests for Unit C (Notes 4.2): stamp engine edge cases,
//! brute-force cross-checks and generator answers recomputed from the prompt.

use area_induction::content::s4_2;
use area_induction::engine::common::EngineError;
use area_induction::engine::stamps::{base_block, largest_impossible, represent, step_source};
use dm_kit::practice::{Answer, Question, QuestionKind};

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

fn payable(n: u64, c: u64, d: u64) -> bool {
    (0..=n / d).any(|b| (n - b * d).is_multiple_of(c))
}

// ---- engine ---------------------------------------------------------------

#[test]
fn represent_is_valid_witness_for_every_small_triple() {
    for c in 1u64..=25 {
        for d in 1u64..=25 {
            for n in 0u64..=300 {
                let r = represent(n, c, d).unwrap();
                assert_eq!(r.is_some(), payable(n, c, d), "n={n} c={c} d={d}");
                if let Some((a, b)) = r {
                    assert_eq!(a * c + b * d, n);
                }
            }
        }
    }
}

#[test]
fn represent_accepts_c_greater_than_d_and_equal() {
    assert_eq!(represent(10, 5, 5).unwrap(), Some((2, 0)));
    assert_eq!(represent(7, 5, 5).unwrap(), None);
    assert_eq!(
        represent(14, 5, 4).unwrap().map(|(a, b)| 5 * a + 4 * b),
        Some(14)
    );
}

#[test]
fn represent_zero_negative_like_and_caps() {
    assert_eq!(represent(0, 1, 1).unwrap(), Some((0, 0)));
    assert_eq!(represent(1, 2, 3).unwrap(), None);
    assert_eq!(
        represent(10_000, 1, 2).unwrap().map(|(a, b)| a + 2 * b),
        Some(10_000)
    );
    assert!(matches!(
        represent(10_001, 1, 2),
        Err(EngineError::OutOfRange(_))
    ));
    assert!(matches!(represent(0, 0, 3), Err(EngineError::Invalid(_))));
    assert!(matches!(represent(0, 3, 0), Err(EngineError::Invalid(_))));
    // huge coin values are fine
    assert_eq!(represent(5, u64::MAX, u64::MAX).unwrap(), None);
    assert_eq!(represent(10_000, 10_000, u64::MAX).unwrap(), Some((1, 0)));
}

#[test]
fn largest_impossible_all_coprime_pairs_up_to_99() {
    for c in 2u64..=99 {
        for d in (c + 1)..=100 {
            if c * d > 10_000 {
                continue;
            }
            if gcd(c, d) != 1 {
                assert!(matches!(
                    largest_impossible(c, d),
                    Err(EngineError::Invalid(_))
                ));
                continue;
            }
            let f = largest_impossible(c, d).unwrap().unwrap();
            assert_eq!(f, c * d - c - d, "c={c} d={d}");
            assert!(!payable(f, c, d));
            assert!((f + 1..=f + d).all(|n| payable(n, c, d)));
            assert_eq!(base_block(c, d).unwrap(), f + 1..=f + d);
        }
    }
}

#[test]
fn c_equal_one_has_nothing_impossible() {
    for d in 2u64..=50 {
        assert_eq!(largest_impossible(1, d), Ok(None));
        assert_eq!(base_block(1, d), Ok(0..=d - 1));
        for n in 0..=100 {
            assert!(represent(n, 1, d).unwrap().is_some());
        }
    }
    assert_eq!(
        largest_impossible(1, 1),
        Err(EngineError::Invalid("need 0 < c < d"))
    );
    // huge d with c = 1 needs no search
    assert_eq!(largest_impossible(1, u64::MAX), Ok(None));
    assert_eq!(base_block(1, u64::MAX), Ok(0..=u64::MAX - 1));
    assert_eq!(step_source(u64::MAX, 1, u64::MAX), Ok(Some(0)));
}

#[test]
fn bad_pairs_never_panic() {
    let big = [
        0u64,
        1,
        2,
        3,
        4,
        5,
        10_000,
        10_001,
        u64::MAX / 2,
        u64::MAX - 1,
        u64::MAX,
    ];
    for c in big {
        for d in big {
            let _ = largest_impossible(c, d);
            let _ = base_block(c, d);
            for n in [0u64, 1, 10_000, 10_001, u64::MAX] {
                let _ = step_source(n, c, d);
                let _ = represent(n, c, d);
            }
        }
    }
}

#[test]
fn step_source_matches_definition_everywhere() {
    for c in 1u64..=12 {
        for d in (c + 1)..=12 {
            if gcd(c, d) != 1 {
                continue;
            }
            let block = base_block(c, d).unwrap();
            for n in 0..=(*block.end() + 40) {
                let s = step_source(n, c, d).unwrap();
                if n <= *block.end() {
                    assert_eq!(s, None);
                } else {
                    let src = s.unwrap();
                    assert_eq!(src, n - d);
                    assert!(src >= *block.start(), "n={n} c={c} d={d}");
                    // the one earlier case really gives the witness for n
                    let (a, b) = represent(src, c, d).unwrap().unwrap();
                    assert_eq!(a * c + (b + 1) * d, n);
                }
            }
        }
    }
}

#[test]
fn cap_boundary_of_c_times_d() {
    // c d = 10000 would be allowed but 100*100 is not coprime; 99*101 = 9999 is.
    assert_eq!(largest_impossible(99, 101), Ok(Some(99 * 101 - 99 - 101)));
    assert!(matches!(
        largest_impossible(100, 101),
        Err(EngineError::OutOfRange(_))
    ));
    assert!(matches!(
        largest_impossible(2, 5001),
        Err(EngineError::OutOfRange(_))
    ));
    assert_eq!(largest_impossible(2, 4999), Ok(Some(2 * 4999 - 2 - 4999)));
}

// ---- generators ------------------------------------------------------------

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

fn gen(id: &str, seed: u64) -> Question {
    let g = s4_2::section()
        .practice
        .into_iter()
        .find(|g| g.id == id)
        .unwrap();
    (g.generate)(seed)
}

fn dollars_balanced(s: &str) -> bool {
    s.matches('$').count().is_multiple_of(2)
}

#[test]
fn every_generator_is_deterministic_well_formed_and_self_grading() {
    for g in s4_2::section().practice {
        for seed in (0u64..400).chain([1 << 32, u64::MAX / 2, u64::MAX - 1, u64::MAX]) {
            let a = (g.generate)(seed);
            let b = (g.generate)(seed);
            assert_eq!(a.prompt, b.prompt, "{} {seed}", g.id);
            assert_eq!(a.explanation, b.explanation);
            assert!(!a.prompt.is_empty() && !a.explanation.is_empty());
            assert!(dollars_balanced(&a.prompt), "{} {seed}: {}", g.id, a.prompt);
            assert!(
                dollars_balanced(&a.explanation),
                "{} {seed}: {}",
                g.id,
                a.explanation
            );
            assert!(!a.prompt.contains("NaN") && !a.explanation.contains("NaN"));
            assert!(a.grade(&a.correct_answer()).correct);
            if let QuestionKind::MultipleChoice { options, correct } = &a.kind {
                for o in options {
                    assert!(dollars_balanced(o), "{o}");
                }
                for (i, _) in options.iter().enumerate() {
                    assert_eq!(a.grade(&Answer::Choice(i)).correct, i == *correct);
                }
            }
        }
    }
}

/// Evaluate "a_n = <rec>" as written in the prompt for given previous values.
fn eval_rec(rec: &str, prev: &[i128]) -> i128 {
    // prev[0] = a_{n-1}, prev[1] = a_{n-2}, ...
    let mut total = 0i128;
    let mut rest = rec.trim().to_string();
    if rest == "0" {
        return 0;
    }
    let mut sign = 1i128;
    if let Some(r) = rest.strip_prefix('-') {
        sign = -1;
        rest = r.to_string();
    }
    let mut token = String::new();
    let mut tokens: Vec<(i128, String)> = Vec::new();
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ' ' && matches!(chars.peek(), Some('+') | Some('-')) {
            let op = chars.next().unwrap();
            chars.next(); // space
            tokens.push((sign, std::mem::take(&mut token)));
            sign = if op == '-' { -1 } else { 1 };
        } else {
            token.push(c);
        }
    }
    tokens.push((sign, token));
    for (s, t) in tokens {
        let (coef, idx) = t.split_once("a_{n-").unwrap();
        let coef: i128 = if coef.is_empty() {
            1
        } else {
            coef.parse().unwrap()
        };
        let k: usize = idx.trim_end_matches('}').parse().unwrap();
        total += s * coef * prev[k - 1];
    }
    total
}

#[test]
fn nth_term_recomputed_from_prompt() {
    for seed in 0..500 {
        let q = gen("nth-term", seed);
        let p = &q.prompt;
        let a0: i128 = p
            .split("a_0 = ")
            .nth(1)
            .unwrap()
            .split('$')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let a1: i128 = p
            .split("a_1 = ")
            .nth(1)
            .unwrap()
            .split('$')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let rec = p
            .split("a_n = ")
            .nth(1)
            .unwrap()
            .split("$ for")
            .next()
            .unwrap();
        let big_n: usize = p
            .rsplit("Find $a_{")
            .next()
            .unwrap()
            .split('}')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let mut a = vec![a0, a1];
        for n in 2..=big_n {
            let prev = [a[n - 1], a[n - 2]];
            a.push(eval_rec(rec, &prev));
        }
        match q.kind {
            QuestionKind::Numeric { answer } => assert_eq!(i128::from(answer), a[big_n], "{p}"),
            _ => panic!(),
        }
    }
}

#[test]
fn base_case_count_matches_largest_lookback_in_prompt() {
    for seed in 0..500 {
        let q = gen("base-case-count", seed);
        let rec = q
            .prompt
            .split("a_n = ")
            .nth(1)
            .unwrap()
            .split("$ for")
            .next()
            .unwrap();
        let max_idx = rec
            .match_indices("a_{n-")
            .map(|(i, _)| {
                rec[i + 5..]
                    .split('}')
                    .next()
                    .unwrap()
                    .parse::<i64>()
                    .unwrap()
            })
            .max()
            .unwrap();
        match q.kind {
            QuestionKind::Numeric { answer } => assert_eq!(answer, max_idx, "{}", q.prompt),
            _ => panic!(),
        }
        // "for all n >= L" in the prompt agrees
        assert!(
            q.prompt.contains(&format!(r"n \ge {max_idx}$")),
            "{}",
            q.prompt
        );
        // no coefficient that is zero is printed
        assert!(!rec.contains("0a_"), "{rec}");
    }
}

#[test]
fn stamps_generator_recomputed() {
    let (mut t, mut f, mut n_) = (0, 0, 0);
    for seed in 0..600 {
        let q = gen("stamps", seed);
        let v = nums(&q.prompt);
        match q.kind {
            QuestionKind::TrueFalse { answer } => {
                assert_eq!(v.len(), 4, "{}", q.prompt);
                let (n, c, d) = (v[0] as u64, v[1] as u64, v[2] as u64);
                assert!(gcd(c, d) == 1 && (3..=9).contains(&c) && c < d && d <= 9);
                assert!((1..=60).contains(&n));
                assert_eq!(answer, payable(n, c, d), "{}", q.prompt);
                if answer {
                    t += 1
                } else {
                    f += 1
                }
            }
            QuestionKind::Numeric { answer } => {
                assert_eq!(v.len(), 3, "{}", q.prompt);
                let (c, d) = (v[0] as u64, v[1] as u64);
                let bf = (0..=c * d).filter(|n| !payable(*n, c, d)).max().unwrap();
                assert_eq!(answer as u64, bf);
                n_ += 1;
            }
            _ => panic!(),
        }
    }
    assert!(t > 30 && f > 30 && n_ > 100, "{t} {f} {n_}");
}

#[test]
fn binary_and_prime_generators_recomputed() {
    for seed in 0..600 {
        let q = gen("binary-powers", seed);
        let n = nums(&q.prompt)[0] as u64;
        match q.kind {
            QuestionKind::SetAnswer { answer } => {
                let want: std::collections::BTreeSet<i64> =
                    (0..63).filter(|e| n >> e & 1 == 1).collect();
                assert_eq!(answer, want, "{}", q.prompt);
            }
            _ => panic!(),
        }
        let q = gen("prime-divisors", seed);
        let n = nums(&q.prompt)[0] as u64;
        match q.kind {
            QuestionKind::SetAnswer { answer } => {
                let want: std::collections::BTreeSet<i64> = (2..=n)
                    .filter(|p| n.is_multiple_of(*p) && (2..*p).all(|d| p % d != 0))
                    .map(|p| p as i64)
                    .collect();
                assert_eq!(answer, want, "{}", q.prompt);
            }
            _ => panic!(),
        }
    }
}

#[test]
fn strong_hypothesis_exactly_one_correct_and_claim_true() {
    for seed in 0..400 {
        let q = gen("strong-hypothesis", seed);
        let v = nums(&q.prompt);
        // "n >= s is c a + d b" then base cases s..top
        let (s, c, d) = (v[0] as u64, v[1] as u64, v[2] as u64);
        let f = (0..=c * d).filter(|n| !payable(*n, c, d)).max().unwrap();
        assert!(s > f && s <= f + 4, "start must be past F: {}", q.prompt);
        let top = s + d - 1;
        assert_eq!(v[4] as u64, s);
        assert_eq!(v[5] as u64, top);
        if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
            let ranged: Vec<usize> = options
                .iter()
                .enumerate()
                .filter(|(_, o)| o.contains(&format!(r"{s} \le j \le k")))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(ranged, vec![*correct], "{options:?}");
        } else {
            panic!();
        }
    }
}

#[test]
fn flaw_generators_point_at_first_wrong_step() {
    for (id, step) in [
        ("flaw-stamps-start", 4usize),
        ("flaw-one-base", 1),
        ("flaw-prime-split", 5),
    ] {
        let q = gen(id, 7);
        match &q.kind {
            QuestionKind::MultipleChoice { options, correct } => {
                assert_eq!(*correct, step, "{id}");
                assert!(options[*correct].starts_with(&format!("Step {}", step + 1)));
            }
            _ => panic!(),
        }
    }
    // The flawed stamp claim really fails at 6, and the recurrence claim at u_1/u_2.
    assert!(!payable(6, 4, 5) && !payable(1, 4, 5));
    let (mut u0, mut u1) = (1i64, 4i64);
    assert_ne!(u1, (1 << 2) - 1);
    (u0, u1) = (u1, 3 * u1 - 2 * u0);
    assert_eq!(u0, 4);
    assert_ne!(u1, (1 << 3) - 1);
}

#[test]
fn caution_block_facts_are_arithmetically_true() {
    // 16! exponent vector and the forced-factor argument.
    let fact = |n: u32| -> u128 { (1..=n as u128).product() };
    assert_eq!(fact(4), fact(3) * fact(2) * fact(2));
    assert_eq!(fact(6), fact(5) * fact(3));
    assert_eq!(fact(10), fact(7) * fact(5) * fact(3));
    assert_eq!(fact(12), fact(11) * fact(3) * fact(2));
    assert_eq!(fact(16) / fact(13), 2u128.pow(5) * 3 * 5 * 7);
    assert_eq!(fact(7), 2u128.pow(4) * 9 * 5 * 7);
    // brute force: (p-1)! is a product of prime factorials exactly for these p.
    let primes = [2u32, 3, 5, 7, 11, 13, 17, 19];
    let good: Vec<u32> = primes
        .iter()
        .copied()
        .filter(|&p| {
            let target = fact(p - 1);
            let qs: Vec<u128> = primes
                .iter()
                .filter(|&&q| q < p)
                .map(|&q| fact(q))
                .collect();
            fn rec(t: u128, qs: &[u128]) -> bool {
                if t == 1 {
                    return true;
                }
                match qs.split_last() {
                    None => false,
                    Some((&last, rest)) => {
                        let mut t = t;
                        loop {
                            if rec(t, rest) {
                                return true;
                            }
                            if !t.is_multiple_of(last) {
                                return false;
                            }
                            t /= last;
                        }
                    }
                }
            }
            rec(target, &qs)
        })
        .collect();
    assert_eq!(good, vec![2, 3, 5, 7, 11, 13]);
}
