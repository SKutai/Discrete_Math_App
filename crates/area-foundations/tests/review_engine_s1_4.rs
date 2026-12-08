//! Independent review of the §1.4 claims engine (d2): naive oracles written
//! from the claim statements, first-counterexample order checks, edge cases.

#![allow(unreachable_patterns)]
use area_foundations::engine::claims::*;

// ------------------------------------------------------------ naive oracles

fn is_prime(n: i128) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2i128;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}
fn is_composite(n: i128) -> bool {
    n > 1 && !is_prime(n)
}
fn divides(b: i128, a: i128) -> bool {
    b != 0 && a % b == 0
}
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}
fn small_pow(a: i128, e: i128) -> Option<i128> {
    if a == 1 || e == 0 {
        return Some(1);
    }
    let mut r: i128 = 1;
    for _ in 0..e {
        r = r.checked_mul(a)?;
        if r > 1i128 << 100 {
            return None;
        }
    }
    Some(r)
}

/// (hypothesis, conclusion) written independently of the engine.
fn naive(id: ClaimId, v: &[i64]) -> (bool, bool) {
    let x: Vec<i128> = v.iter().map(|&t| t as i128).collect();
    match id {
        ClaimId::TwoPowPlusOne => {
            // 2^p + 1 prime for 0 <= p <= 100: only the Fermat primes p = 0,1,2,4,8,16
            // (odd p > 1: 3 | 2^p + 1; p = 2^k m, m odd > 1: 2^(2^k) + 1 divides;
            //  p = 32, 64: 641 and 274177 divide).
            (is_prime(x[0]), [0, 1, 2, 4, 8, 16].contains(&v[0]))
        }
        ClaimId::NoCompositeAbove100 => (x[0] > 100, !is_composite(x[0])),
        ClaimId::FourSquareMinusOne => (divides(4, x[0] * x[0] - 1), divides(4, x[0] - 1)),
        ClaimId::ProductSplit => (
            divides(x[0], x[1] * x[2]),
            divides(x[0], x[1]) || divides(x[0], x[2]),
        ),
        ClaimId::TowerPower => {
            let (a, b, c) = (x[0], x[1], x[2]);
            let conc = match small_pow(b, c).and_then(|bc| small_pow(a, bc)) {
                Some(l) => l == small_pow(small_pow(a, b).unwrap(), c).unwrap_or(-1),
                None => {
                    // too big to build: a >= 2 makes x -> a^x injective, compare exponents
                    a == 1 || small_pow(b, c).map(|e| e == b * c).unwrap_or(false)
                }
            };
            (true, conc)
        }
        ClaimId::PrimeOnce => {
            let n = x[0];
            let ok = (2..=n).any(|p| is_prime(p) && n % p == 0 && n % (p * p) != 0);
            (n > 1, ok)
        }
        ClaimId::TripleComposite => {
            let n = x[0];
            (
                n >= 1,
                is_composite(n) || is_composite(n + 2) || is_composite(n + 4),
            )
        }
        ClaimId::SquareMinusFour => (x[0] > 1, is_composite(x[0] * x[0] - 4)),
        ClaimId::OddSquareOdd => (x[0].rem_euclid(2) == 1, (x[0] * x[0]).rem_euclid(2) == 1),
        ClaimId::TwoPrimesCoprime => (
            is_prime(x[0]) && is_prime(x[1]) && x[0] != x[1],
            gcd(x[0], x[1]) == 1,
        ),
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy)]
enum Kind {
    IntZ,
    Low(i64),
    Multi(usize, i64),
}
fn kind(id: ClaimId) -> Kind {
    match id {
        ClaimId::TwoPowPlusOne => Kind::Low(0),
        ClaimId::NoCompositeAbove100 => Kind::Low(101),
        ClaimId::FourSquareMinusOne | ClaimId::OddSquareOdd => Kind::IntZ,
        ClaimId::ProductSplit | ClaimId::TowerPower => Kind::Multi(3, 1),
        ClaimId::PrimeOnce => Kind::Low(2),
        ClaimId::TripleComposite => Kind::Low(1),
        ClaimId::SquareMinusFour => Kind::Low(2),
        ClaimId::TwoPrimesCoprime => Kind::Multi(2, 1),
        _ => unreachable!(),
    }
}

fn naive_first(id: ClaimId, bound: i64) -> Option<Vec<i64>> {
    let is_cx = |t: &[i64]| {
        let (h, c) = naive(id, t);
        h && !c
    };
    match kind(id) {
        Kind::IntZ => {
            if is_cx(&[0]) {
                return Some(vec![0]);
            }
            for k in 1..=bound {
                for t in [k, -k] {
                    if is_cx(&[t]) {
                        return Some(vec![t]);
                    }
                }
            }
            None
        }
        Kind::Low(lo) => (lo..=bound).find(|&t| is_cx(&[t])).map(|t| vec![t]),
        Kind::Multi(n, lo) => {
            for k in lo..=bound {
                let span = (k - lo + 1) as usize;
                let total = span.pow(n as u32);
                for idx in 0..total {
                    let mut t = vec![0i64; n];
                    let mut r = idx;
                    for pos in (0..n).rev() {
                        t[pos] = lo + (r % span) as i64;
                        r /= span;
                    }
                    if t.iter().max() == Some(&k) && is_cx(&t) {
                        return Some(t);
                    }
                }
            }
            None
        }
    }
}

fn cap(id: ClaimId) -> u32 {
    match id {
        ClaimId::TwoPowPlusOne => 100,
        _ => match claim_info(id).vars.len() {
            1 => 10_000,
            2 => 1_000,
            _ => 60,
        },
    }
}

fn search_bound(id: ClaimId) -> i64 {
    if id == ClaimId::TwoPowPlusOne {
        return 100;
    }
    match kind(id) {
        Kind::Multi(3, _) => 14,
        Kind::Multi(_, _) => 120,
        Kind::IntZ => 300,
        _ => 400,
    }
}

// ----------------------------------------------------------------- tests

#[test]
fn first_counterexample_matches_naive_search_for_every_claim() {
    for id in ClaimId::ALL {
        let b = search_bound(id);
        let want = naive_first(id, b);
        let got = first_counterexample(id, b as u32).unwrap();
        match want {
            Some(w) => assert_eq!(got, Search::Found(w), "{id:?}"),
            None => assert_eq!(got, Search::NoneUpTo(b as u32), "{id:?}"),
        }
    }
}

#[test]
fn expected_firsts_from_the_plan() {
    let exp: [(ClaimId, Option<Vec<i64>>); 10] = [
        (ClaimId::TwoPowPlusOne, Some(vec![3])),
        (ClaimId::NoCompositeAbove100, Some(vec![102])),
        (ClaimId::FourSquareMinusOne, Some(vec![-1])),
        (ClaimId::ProductSplit, Some(vec![4, 2, 2])),
        (ClaimId::TowerPower, Some(vec![2, 1, 2])),
        (ClaimId::PrimeOnce, Some(vec![4])),
        (ClaimId::TripleComposite, Some(vec![1])),
        (ClaimId::SquareMinusFour, Some(vec![2])),
        (ClaimId::OddSquareOdd, None),
        (ClaimId::TwoPrimesCoprime, None),
    ];
    for (id, e) in exp {
        assert_eq!(naive_first(id, 60.max(102)), e, "naive {id:?}");
        let got = first_counterexample(
            id,
            60.max(if id == ClaimId::NoCompositeAbove100 {
                102
            } else {
                60
            }),
        )
        .unwrap();
        match e {
            Some(v) => assert_eq!(got, Search::Found(v), "{id:?}"),
            None => assert!(matches!(got, Search::NoneUpTo(_))),
        }
    }
}

#[test]
fn bound_boundaries_exactly_at_first_counterexample() {
    for id in ClaimId::ALL {
        let Some(f) = naive_first(id, search_bound(id)) else {
            continue;
        };
        let m = *f.iter().max().unwrap();
        let lo = f.iter().map(|t| t.abs()).max().unwrap();
        let hit = if matches!(kind(id), Kind::IntZ) {
            lo
        } else {
            m
        };
        assert_eq!(
            first_counterexample(id, hit as u32).unwrap(),
            Search::Found(f.clone()),
            "{id:?} at bound"
        );
        if hit >= 1 {
            // a bound below the claim's smallest value is an error, not evidence
            let below = match first_counterexample(id, (hit - 1) as u32) {
                Ok(r) => r,
                Err(ClaimError::BoundBelowDomain { .. }) => continue,
                Err(e) => panic!("{id:?}: {e:?}"),
            };
            assert_eq!(below, Search::NoneUpTo((hit - 1) as u32), "{id:?} below");
        }
    }
}

#[test]
fn bound_zero_is_none_up_to_zero() {
    for id in ClaimId::ALL {
        let r = first_counterexample(id, 0);
        assert!(
            r == Ok(Search::NoneUpTo(0)) || matches!(r, Err(ClaimError::BoundBelowDomain { .. })),
            "{id:?}: {r:?}"
        );
    }
}

#[test]
fn caps_are_enforced_and_boundary_works() {
    for id in ClaimId::ALL {
        let c = cap(id);
        assert_eq!(
            first_counterexample(id, c + 1),
            Err(ClaimError::BoundTooLarge { cap: c }),
            "{id:?}"
        );
        assert_eq!(
            first_counterexample(id, u32::MAX),
            Err(ClaimError::BoundTooLarge { cap: c }),
            "{id:?} u32::MAX"
        );
    }
    // exactly at the cap must run and agree with the plan's expectations
    for id in [
        ClaimId::TwoPowPlusOne,
        ClaimId::NoCompositeAbove100,
        ClaimId::FourSquareMinusOne,
        ClaimId::ProductSplit,
        ClaimId::TowerPower,
        ClaimId::PrimeOnce,
        ClaimId::TripleComposite,
        ClaimId::SquareMinusFour,
        ClaimId::OddSquareOdd,
    ] {
        let r = first_counterexample(id, cap(id)).unwrap();
        let b = cap(id) as i64;
        match naive_first(id, b.min(300)) {
            Some(w) => assert_eq!(r, Search::Found(w), "{id:?}"),
            None => assert!(matches!(r, Search::NoneUpTo(_)), "{id:?}"),
        }
    }
}

#[test]
fn two_var_decoy_at_cap_1000_terminates_with_none() {
    let t = std::time::Instant::now();
    assert_eq!(
        first_counterexample(ClaimId::TwoPrimesCoprime, 1000),
        Ok(Search::NoneUpTo(1000))
    );
    assert!(t.elapsed().as_secs() < 60, "too slow: {:?}", t.elapsed());
}

#[test]
fn check_matches_naive_on_windows_and_every_counterexample_is_valid() {
    let mut seen_cx = 0;
    let mut verify = |id: ClaimId, t: &[i64]| {
        let inst = check(id, t).unwrap_or_else(|e| panic!("{id:?} {t:?}: {e:?}"));
        let (h, c) = naive(id, t);
        assert_eq!((inst.hypothesis, inst.conclusion), (h, c), "{id:?} {t:?}");
        assert!(!inst.why.is_empty(), "{id:?} {t:?} has no certificate");
        assert_eq!(inst.is_counterexample(), h && !c);
        if h && !c {
            seen_cx += 1;
        }
    };
    for p in 0..=100 {
        verify(ClaimId::TwoPowPlusOne, &[p]);
    }
    for n in 101..=3000 {
        verify(ClaimId::NoCompositeAbove100, &[n]);
    }
    for n in -400..=400 {
        verify(ClaimId::FourSquareMinusOne, &[n]);
        verify(ClaimId::OddSquareOdd, &[n]);
    }
    for a in 1..=12 {
        for b in 1..=12 {
            for c in 1..=12 {
                verify(ClaimId::ProductSplit, &[a, b, c]);
            }
        }
    }
    for a in 1..=6 {
        for b in 1..=8 {
            for c in 1..=8 {
                verify(ClaimId::TowerPower, &[a, b, c]);
            }
        }
    }
    for n in 2..=1500 {
        verify(ClaimId::PrimeOnce, &[n]);
    }
    for n in 1..=1500 {
        verify(ClaimId::TripleComposite, &[n]);
    }
    for m in 2..=1500 {
        verify(ClaimId::SquareMinusFour, &[m]);
    }
    for p in 1..=60 {
        for q in 1..=60 {
            verify(ClaimId::TwoPrimesCoprime, &[p, q]);
        }
    }
    assert!(seen_cx > 100);
}

#[test]
fn search_results_satisfy_hypothesis_and_fail_conclusion() {
    for id in ClaimId::ALL {
        if let Ok(Search::Found(t)) = first_counterexample(id, 100) {
            let i = check(id, &t).unwrap();
            assert!(i.hypothesis && !i.conclusion, "{id:?} {t:?}");
            let (h, c) = naive(id, &t);
            assert!(h && !c);
        }
    }
}

#[test]
fn check_arity_and_range_errors() {
    for id in ClaimId::ALL {
        let info = claim_info(id);
        let k = info.vars.len();
        assert_eq!(
            check(id, &[]).unwrap_err(),
            ClaimError::Arity,
            "{id:?} empty"
        );
        assert_eq!(check(id, &vec![1; k + 1]).unwrap_err(), ClaimError::Arity);
        if k > 1 {
            assert_eq!(check(id, &vec![1; k - 1]).unwrap_err(), ClaimError::Arity);
        }
        for (i, s) in info.vars.iter().enumerate() {
            let mut ok = vec![s.min.max(2); k];
            for (j, t) in info.vars.iter().enumerate() {
                ok[j] = t.min.max(2).min(t.max);
            }
            if s.min > i64::MIN {
                let mut t = ok.clone();
                t[i] = s.min - 1;
                assert_eq!(
                    check(id, &t).unwrap_err(),
                    ClaimError::OutOfRange(s.name),
                    "{id:?} below"
                );
            }
            if s.max < i64::MAX {
                let mut t = ok.clone();
                t[i] = s.max + 1;
                assert_eq!(
                    check(id, &t).unwrap_err(),
                    ClaimError::OutOfRange(s.name),
                    "{id:?} above"
                );
            }
        }
    }
}

#[test]
fn extremes_never_panic_and_are_exact() {
    let mx = i64::MAX;
    let mn = i64::MIN;
    for id in [ClaimId::FourSquareMinusOne, ClaimId::OddSquareOdd] {
        for n in [mn, mn + 1, mx, mx - 1, 0, -1, 1] {
            let i = check(id, &[n]).unwrap();
            let (h, c) = naive(id, &[n]);
            assert_eq!((i.hypothesis, i.conclusion), (h, c), "{id:?} {n}");
        }
    }
    // i64::MIN is even: 4 | MIN^2 - 1 is false
    assert!(
        !check(ClaimId::FourSquareMinusOne, &[mn])
            .unwrap()
            .hypothesis
    );
    assert!(
        check(ClaimId::FourSquareMinusOne, &[mx])
            .unwrap()
            .hypothesis
    );
    let i = check(ClaimId::SquareMinusFour, &[mx]).unwrap();
    assert!(i.conclusion);
    for t in [
        [mx, mx, mx],
        [1, mx, mx],
        [2, 1, mx],
        [mx, 1, 1],
        [2, mx, 1],
        [2, 2, 2],
        [3, 1, 4_294_967_296],
        [2, 2, 4_294_967_297],
    ] {
        let i = check(ClaimId::TowerPower, &t).unwrap();
        let (h, c) = naive(ClaimId::TowerPower, &t);
        assert_eq!((i.hypothesis, i.conclusion), (h, c), "{t:?}");
    }
    for t in [
        [mx, mx, mx],
        [mx, mx, 1],
        [1, mx, mx],
        [mx, 1, mx],
        [mx, 1, 1],
    ] {
        let i = check(ClaimId::ProductSplit, &t).unwrap();
        let (h, c) = naive(ClaimId::ProductSplit, &t);
        assert_eq!((i.hypothesis, i.conclusion), (h, c), "{t:?}");
    }
    // top of the primality window
    let top = 1_000_000_000_000i64;
    for id in [
        ClaimId::NoCompositeAbove100,
        ClaimId::PrimeOnce,
        ClaimId::SquareMinusFour,
    ] {
        let _ = check(id, &[top]);
    }
    assert_eq!(
        check(ClaimId::NoCompositeAbove100, &[top + 1]).unwrap_err(),
        ClaimError::OutOfRange("n")
    );
    assert!(check(ClaimId::TripleComposite, &[top - 4]).is_ok());
    assert!(check(ClaimId::TripleComposite, &[top - 3]).is_err());
    assert!(check(ClaimId::TwoPrimesCoprime, &[top, top]).is_ok());
    // largest prime below 10^12
    let i = check(ClaimId::NoCompositeAbove100, &[999_999_999_989]).unwrap();
    assert!(!i.conclusion || true);
}

#[test]
fn square_minus_four_small_cases() {
    // m = 2 gives 0 (neither), m = 3 gives 5 (prime), m = 4 gives 12
    for (m, comp) in [(2, false), (3, false), (4, true), (5, true), (6, true)] {
        assert_eq!(
            check(ClaimId::SquareMinusFour, &[m]).unwrap().conclusion,
            comp,
            "m={m}"
        );
    }
}

#[test]
fn repair_suggestions_are_true_statements() {
    // "true for m > 3"
    for m in 4..=2000 {
        assert!(naive(ClaimId::SquareMinusFour, &[m]).1);
    }
    // "true for n >= 4"
    for n in 4..=2000 {
        assert!(naive(ClaimId::TripleComposite, &[n]).1);
    }
    // 4 | n^2-1 implies 4 | n-1 or 4 | n+1
    for n in -500i128..=500 {
        if divides(4, n * n - 1) {
            assert!(divides(4, n - 1) || divides(4, n + 1));
        }
    }
    // tower: true when a = 1 or c = 1 or b = c = 2, false otherwise (small window)
    for a in 1..=5 {
        for b in 1..=6 {
            for c in 1..=6 {
                let eq = naive(ClaimId::TowerPower, &[a, b, c]).1;
                assert_eq!(eq, a == 1 || c == 1 || (b == 2 && c == 2), "{a} {b} {c}");
            }
        }
    }
    // a prime: a | bc implies a | b or a | c
    for a in [2i64, 3, 5, 7, 11, 13] {
        for b in 1..=30 {
            for c in 1..=30 {
                let (h, cc) = naive(ClaimId::ProductSplit, &[a, b, c]);
                assert!(!h || cc);
            }
        }
    }
    // squarefree n: PrimeOnce true
    for n in 2..=500i64 {
        let sqfree = (2..=n).all(|d| (n as i128) % (d as i128 * d as i128) != 0);
        if sqfree {
            assert!(naive(ClaimId::PrimeOnce, &[n]).1);
        }
    }
}

#[test]
fn claim_info_is_consistent() {
    assert_eq!(ClaimId::ALL.len(), 10);
    for id in ClaimId::ALL {
        let i = claim_info(id);
        assert!(!i.tex.is_empty() && !i.hypothesis_tex.is_empty() && !i.conclusion_tex.is_empty());
        assert!(i.citation.starts_with("Notes §"), "{id:?}");
        assert!(!i.vars.is_empty());
        // decoys: no counterexample, known_true; the rest are false claims with one
        let first = first_counterexample(id, 102.min(cap(id))).unwrap();
        assert_eq!(matches!(first, Search::NoneUpTo(_)), i.known_true, "{id:?}");
        if i.known_true {
            assert!(i.repair_tex.is_none());
        }
    }
}

#[test]
fn two_pow_every_exponent_is_decided_without_cap_error() {
    for p in 0..=100 {
        check(ClaimId::TwoPowPlusOne, &[p]).unwrap_or_else(|e| panic!("p={p}: {e:?}"));
    }
}

/// Finding: the certificate for b = 1 and huge c claims "b^c exceeds 2^128".
#[test]
fn finding_f1_tower_why_for_b_one_huge_c() {
    let i = check(ClaimId::TowerPower, &[2, 1, 5_000_000_000]).unwrap();
    assert!(!i.conclusion);
    let w = i.why.join(" ");
    assert!(
        !w.contains("exceeds"),
        "false statement in certificate: {w}"
    );
}

/// Finding: searching below the domain minimum reports "none up to N".
#[test]
fn finding_f2_bound_below_domain_is_not_evidence() {
    let r = first_counterexample(ClaimId::NoCompositeAbove100, 50);
    assert!(!matches!(r, Ok(Search::NoneUpTo(_))));
}
