//! Independent review tests for the P1 factor tree lab (Notes §4.2, Theorem 4.2.0.6,
//! the Fundamental Theorem of Arithmetic): edge cases, a sieve cross-check, every
//! possible tree for small n, and random large n.

use area_induction::engine::common::EngineError;
use area_induction::engine::factor::{
    factor, is_prime, smallest_factor, splits, FactorTree, MAX_FACTOR_N, MAX_TREE_NODES,
};

/// Smallest prime factor for every m <= limit (index 0 and 1 hold 0).
fn spf_sieve(limit: usize) -> Vec<u32> {
    let mut spf = vec![0u32; limit + 1];
    for i in 2..=limit {
        if spf[i] == 0 {
            let mut j = i;
            while j <= limit {
                if spf[j] == 0 {
                    spf[j] = i as u32;
                }
                j += i;
            }
        }
    }
    spf
}

/// Independent factorisation by plain trial division over every d (no odd-step trick).
fn slow_factor(mut n: u64) -> Vec<(u64, u32)> {
    let mut out = Vec::new();
    let mut d = 2u64;
    while d * d <= n {
        let mut e = 0;
        while n.is_multiple_of(d) {
            n /= d;
            e += 1;
        }
        if e > 0 {
            out.push((d, e));
        }
        d += 1;
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

fn expand(f: &[(u64, u32)]) -> Vec<u64> {
    f.iter()
        .flat_map(|&(p, e)| std::iter::repeat_n(p, e as usize))
        .collect()
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state >> 11
}

/// Product of the leaves, computed in u128 so a wrong tree cannot wrap.
fn leaf_product(t: &FactorTree) -> u128 {
    t.leaf_values_sorted()
        .iter()
        .map(|&x| u128::from(x))
        .product()
}

fn check_invariants(t: &FactorTree, n: u64) {
    assert_eq!(t.root_value(), n);
    assert_eq!(
        leaf_product(t),
        u128::from(n),
        "leaf product of {}",
        t.shape()
    );
    assert!(t.nodes().len() <= MAX_TREE_NODES);
    assert_eq!(t.nodes().len(), 2 * t.split_count() + 1);
    assert_eq!(t.leaves().len(), t.split_count() + 1);
    for node in t.nodes() {
        assert!(node.value >= 2);
        assert_eq!(node.prime, slow_factor(node.value) == vec![(node.value, 1)]);
        if let Some((l, r)) = node.children {
            let (lv, rv) = (t.node(l).unwrap().value, t.node(r).unwrap().value);
            assert_eq!(u128::from(lv) * u128::from(rv), u128::from(node.value));
            assert!(2 <= lv && lv <= rv && rv < node.value);
            assert!(!node.prime);
        }
    }
    // shape string: the numbers in it are exactly the leaves, left to right
    let nums: Vec<u64> = t
        .shape()
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    let leaves: Vec<u64> = t
        .leaves()
        .into_iter()
        .map(|id| t.node(id).unwrap().value)
        .collect();
    assert_eq!(nums, leaves);
}

#[test]
fn sieve_cross_check_up_to_200000() {
    let limit = 200_000usize;
    let spf = spf_sieve(limit);
    for n in 2..=limit as u64 {
        let s = u64::from(spf[n as usize]);
        assert_eq!(smallest_factor(n), Ok(s), "smallest_factor({n})");
        assert_eq!(is_prime(n), Ok(s == n), "is_prime({n})");
        // factorisation from the sieve
        let mut m = n;
        let mut f: Vec<(u64, u32)> = Vec::new();
        while m > 1 {
            let p = u64::from(spf[m as usize]);
            match f.last_mut() {
                Some((q, e)) if *q == p => *e += 1,
                _ => f.push((p, 1)),
            }
            m /= p;
        }
        assert_eq!(factor(n), Ok(f), "factor({n})");
    }
}

#[test]
fn split_count_matches_divisor_count() {
    // a split a * b with 2 <= a <= b pairs the divisors other than 1 and n;
    // so #splits = ceil(tau(n) / 2) - 1
    let mut st = 7u64;
    let mut ns: Vec<u64> = (2..=3000).collect();
    for _ in 0..300 {
        ns.push(2 + lcg(&mut st) % (MAX_FACTOR_N - 1));
    }
    ns.extend([
        MAX_FACTOR_N,
        999_999_999,
        735_134_400, // highly composite, 1344 divisors
        997_002_999,
        31_607 * 31_607,
    ]);
    for n in ns {
        let tau: u64 = factor(n)
            .unwrap()
            .iter()
            .map(|&(_, e)| u64::from(e) + 1)
            .product();
        let sp = splits(n).unwrap();
        assert_eq!(sp.len() as u64, tau.div_ceil(2) - 1, "splits({n})");
        let mut last = 1u64;
        for &(a, b) in &sp {
            assert!(
                a > last && a <= b && a * b == n,
                "splits({n}) has ({a},{b})"
            );
            last = a;
        }
    }
}

#[test]
fn random_large_values_agree_with_slow_trial_division() {
    let mut st = 2026u64;
    for _ in 0..400 {
        let n = 2 + lcg(&mut st) % (MAX_FACTOR_N - 1);
        let f = factor(n).unwrap();
        assert_eq!(f, slow_factor(n), "factor({n})");
        assert_eq!(smallest_factor(n).unwrap(), f[0].0);
        assert_eq!(is_prime(n).unwrap(), f == vec![(n, 1)]);
        let mut t = FactorTree::new(n).unwrap();
        t.auto_all().unwrap();
        assert!(t.is_complete());
        assert_eq!(t.exponents(), f);
        check_invariants(&t, n);
    }
}

#[test]
fn hard_edges() {
    // smallest inputs
    assert_eq!(factor(2), Ok(vec![(2, 1)]));
    assert_eq!(factor(3), Ok(vec![(3, 1)]));
    assert_eq!(factor(4), Ok(vec![(2, 2)]));
    assert_eq!(splits(3), Ok(vec![]));
    // near the cap: primes, prime squares, products of two primes close to sqrt(10^9)
    assert_eq!(factor(999_999_937), Ok(vec![(999_999_937, 1)])); // largest prime <= 10^9
    assert_eq!(factor(999_999_929), Ok(vec![(999_999_929, 1)]));
    assert!(is_prime(31_607).unwrap());
    assert_eq!(factor(31_607 * 31_607), Ok(vec![(31_607, 2)]));
    assert!(is_prime(31_601).unwrap());
    assert_eq!(factor(31_601 * 31_607), Ok(vec![(31_601, 1), (31_607, 1)]));
    assert_eq!(smallest_factor(31_601 * 31_607), Ok(31_601));
    assert_eq!(splits(31_601 * 31_607), Ok(vec![(31_601, 31_607)]));
    // 2 * (large prime): the cofactor is prime and above the trial bound
    assert_eq!(factor(2 * 499_999_993), Ok(slow_factor(2 * 499_999_993)));
    // outside the range: errors, no panic
    for n in [0u64, 1] {
        assert!(matches!(factor(n), Err(EngineError::Invalid(_))));
        assert!(matches!(is_prime(n), Err(EngineError::Invalid(_))));
    }
    for n in [MAX_FACTOR_N + 1, 1 << 40, u64::MAX - 1, u64::MAX] {
        assert!(matches!(factor(n), Err(EngineError::OutOfRange(_))));
        assert!(matches!(is_prime(n), Err(EngineError::OutOfRange(_))));
        assert!(FactorTree::new(n).is_err());
    }
}

/// Every complete tree for n, built by always splitting the first open leaf in every
/// possible way (the order of splits does not change which trees exist).
fn all_complete_trees(t: FactorTree, out: &mut Vec<FactorTree>) {
    let open = t
        .leaves()
        .into_iter()
        .find(|&id| !t.node(id).unwrap().prime);
    let Some(id) = open else {
        out.push(t);
        return;
    };
    let v = t.node(id).unwrap().value;
    for (a, _) in splits(v).unwrap() {
        let mut c = t.clone();
        c.split(id, a).unwrap();
        check_invariants(&c, c.root_value());
        all_complete_trees(c, out);
    }
}

#[test]
fn every_possible_tree_for_n_up_to_256_has_the_same_leaves() {
    for n in 2..=256u64 {
        let expected = expand(&factor(n).unwrap());
        let mut trees = Vec::new();
        all_complete_trees(FactorTree::new(n).unwrap(), &mut trees);
        assert!(!trees.is_empty());
        let mut shapes: Vec<String> = trees.iter().map(|t| t.shape()).collect();
        shapes.sort();
        shapes.dedup();
        assert_eq!(shapes.len(), trees.len(), "duplicate trees for {n}");
        for t in &trees {
            assert!(t.is_complete());
            assert_eq!(
                t.leaf_values_sorted(),
                expected,
                "n = {n}, tree {}",
                t.shape()
            );
            assert_eq!(t.exponents(), factor(n).unwrap());
            assert_eq!(t.split_count(), expected.len() - 1);
        }
    }
    // a hand count: 12 has the trees (2*(2*3)) and (3*(2*2))
    let mut trees = Vec::new();
    all_complete_trees(FactorTree::new(12).unwrap(), &mut trees);
    let mut shapes: Vec<String> = trees.iter().map(|t| t.shape()).collect();
    shapes.sort();
    assert_eq!(shapes, vec!["(2*(2*3))", "(3*(2*2))"]);
}

#[test]
fn failed_operations_leave_the_tree_unchanged() {
    let mut t = FactorTree::new(360).unwrap();
    t.split(0, 18).unwrap();
    let before = t.clone();
    for (id, a) in [
        (0usize, 2u64), // already split
        (1, 1),
        (1, 18),
        (1, 0),
        (1, 7),
        (1, 36),
        (1, u64::MAX),
        (99, 2),
        (usize::MAX, 2),
    ] {
        assert!(t.split(id, a).is_err(), "split({id}, {a})");
        assert_eq!(t, before);
    }
    assert!(t.auto_split(0).is_err());
    assert!(t.auto_split(usize::MAX).is_err());
    assert_eq!(t, before);
    // splitting with the larger factor puts the smaller one on the left
    t.split(2, 5).unwrap();
    assert_eq!(t.node(3).unwrap().value, 4);
    assert_eq!(t.node(4).unwrap().value, 5);
    assert!(t.node(5).is_none());
}

#[test]
fn tree_capacity_holds_for_the_deepest_inputs() {
    // the most prime factors (with multiplicity) for n <= 10^9 is 29, at 2^29; also try
    // nearby values with 28 or 29 factors
    for n in [1u64 << 29, 3 << 28, 5 << 27, (3 * 3) << 26] {
        assert!(n <= MAX_FACTOR_N);
        let mut t = FactorTree::new(n).unwrap();
        // split off the largest proper divisor each time (a skewed tree, maximal depth)
        loop {
            let open = t
                .leaves()
                .into_iter()
                .find(|&id| !t.node(id).unwrap().prime);
            let Some(id) = open else { break };
            let v = t.node(id).unwrap().value;
            let p = smallest_factor(v).unwrap();
            t.split(id, v / p).unwrap();
        }
        assert!(t.is_complete());
        assert_eq!(t.exponents(), factor(n).unwrap());
        check_invariants(&t, n);
    }
}

#[test]
fn incomplete_trees_report_honestly() {
    let mut t = FactorTree::new(1024).unwrap();
    assert!(!t.is_complete());
    t.split(0, 32).unwrap();
    assert!(!t.is_complete());
    assert_eq!(t.leaf_values_sorted(), vec![32, 32]);
    check_invariants(&t, 1024);
    let p = FactorTree::new(2).unwrap();
    assert!(p.is_complete());
    assert_eq!(p.shape(), "2");
    assert_eq!(p.split_count(), 0);
    assert_eq!(p.exponents(), vec![(2, 1)]);
}
