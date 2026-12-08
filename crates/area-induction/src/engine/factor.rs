//! Factor tree for the Fundamental Theorem of Arithmetic (Notes §4.2, Theorem 4.2.0.6).
//!
//! A prime is an integer `p > 1` whose only positive divisors are `1` and `p`. Every
//! `n >= 2` is a prime or a product `a * b` with `2 <= a, b < n`; splitting again and
//! again ends in primes. Everything here is exact `u64` arithmetic with explicit loop
//! caps, and returns `Err` instead of panicking.

use crate::engine::common::EngineError;

/// Largest `n` the engine accepts.
pub const MAX_FACTOR_N: u64 = 1_000_000_000;
/// Largest trial divisor ever needed: `31_623^2 > MAX_FACTOR_N`.
const MAX_TRIAL: u64 = 31_623;
/// Most nodes a [`FactorTree`] holds (a tree for `n <= 10^9` has at most `2 * 29 + 1 = 59`).
pub const MAX_TREE_NODES: usize = 64;

fn check(n: u64) -> Result<(), EngineError> {
    if n < 2 {
        return Err(EngineError::Invalid("n must be at least 2"));
    }
    if n > MAX_FACTOR_N {
        return Err(EngineError::OutOfRange("n is at most 1000000000"));
    }
    Ok(())
}

/// The smallest divisor of `n` that is larger than 1; it is always prime, and equals
/// `n` exactly when `n` is prime. `n < 2` is `Invalid`, `n > 10^9` is `OutOfRange`.
pub fn smallest_factor(n: u64) -> Result<u64, EngineError> {
    check(n)?;
    if n.is_multiple_of(2) {
        return Ok(2);
    }
    let mut d = 3u64;
    for _ in 0..=MAX_TRIAL {
        if d.saturating_mul(d) > n {
            return Ok(n);
        }
        if n.is_multiple_of(d) {
            return Ok(d);
        }
        d += 2;
    }
    Err(EngineError::OutOfRange("trial division cap reached"))
}

/// Whether `n` is prime (`n >= 2` and no divisor strictly between 1 and `n`).
pub fn is_prime(n: u64) -> Result<bool, EngineError> {
    Ok(smallest_factor(n)? == n)
}

/// The prime factorisation `n = p1^e1 * ... * ps^es` as `(p, e)` pairs with
/// `p1 < p2 < ... < ps` and every `e >= 1`.
pub fn factor(n: u64) -> Result<Vec<(u64, u32)>, EngineError> {
    check(n)?;
    let mut m = n;
    let mut out: Vec<(u64, u32)> = Vec::new();
    let mut d = 2u64;
    let mut finished = false;
    for _ in 0..=(2 * MAX_TRIAL) {
        if d.saturating_mul(d) > m {
            finished = true;
            break;
        }
        if m.is_multiple_of(d) {
            let mut e = 0u32;
            while m.is_multiple_of(d) {
                m /= d;
                e += 1;
            }
            out.push((d, e));
        }
        d = if d == 2 { 3 } else { d + 2 };
    }
    if !finished {
        return Err(EngineError::OutOfRange("trial division cap reached"));
    }
    if m > 1 {
        out.push((m, 1));
    }
    Ok(out)
}

/// All splits `n = a * b` with `2 <= a <= b`, in increasing order of `a`. A prime has
/// none. `n < 2` is `Invalid`, `n > 10^9` is `OutOfRange`.
pub fn splits(n: u64) -> Result<Vec<(u64, u64)>, EngineError> {
    check(n)?;
    let mut out = Vec::new();
    let mut finished = false;
    for a in 2..=(MAX_TRIAL + 1) {
        if a.saturating_mul(a) > n {
            finished = true;
            break;
        }
        if n.is_multiple_of(a) {
            out.push((a, n / a));
        }
    }
    if !finished {
        return Err(EngineError::OutOfRange("trial division cap reached"));
    }
    Ok(out)
}

/// One node of a [`FactorTree`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// The number at this node (at least 2).
    pub value: u64,
    /// Whether `value` is prime.
    pub prime: bool,
    /// The two child node ids (`left <= right` as numbers) once this node is split.
    pub children: Option<(usize, usize)>,
}

/// A factor tree: the root holds `n`; splitting a composite leaf `v` into `a * b`
/// (`2 <= a, b < v`) gives it two children. Node 0 is the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorTree {
    nodes: Vec<Node>,
}

impl FactorTree {
    /// A tree with the single leaf `n` (`2 <= n <= 10^9`).
    pub fn new(n: u64) -> Result<FactorTree, EngineError> {
        let prime = is_prime(n)?;
        Ok(FactorTree {
            nodes: vec![Node {
                value: n,
                prime,
                children: None,
            }],
        })
    }

    /// All nodes; the index is the node id.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The number at the root.
    pub fn root_value(&self) -> u64 {
        self.nodes.first().map_or(0, |n| n.value)
    }

    /// The node with this id, if any.
    pub fn node(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// Splits the leaf `id` (value `v`) into `a * (v / a)` with `a` a divisor of `v`,
    /// `1 < a < v`. The smaller factor becomes the left child. Returns the child ids.
    pub fn split(&mut self, id: usize, a: u64) -> Result<(usize, usize), EngineError> {
        let node = self
            .nodes
            .get(id)
            .ok_or(EngineError::Invalid("no such node"))?;
        if node.children.is_some() {
            return Err(EngineError::Invalid("this node is already split"));
        }
        let v = node.value;
        if node.prime {
            return Err(EngineError::Invalid("a prime cannot be split"));
        }
        if a < 2 || a >= v {
            return Err(EngineError::OutOfRange("a must satisfy 1 < a < v"));
        }
        if !v.is_multiple_of(a) {
            return Err(EngineError::Invalid("a does not divide v"));
        }
        if self.nodes.len() + 2 > MAX_TREE_NODES {
            return Err(EngineError::OutOfRange("the tree is full"));
        }
        let b = v / a;
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        let left = self.nodes.len();
        let right = left + 1;
        let lo_node = Node {
            value: lo,
            prime: is_prime(lo)?,
            children: None,
        };
        let hi_node = Node {
            value: hi,
            prime: is_prime(hi)?,
            children: None,
        };
        self.nodes.push(lo_node);
        self.nodes.push(hi_node);
        if let Some(n) = self.nodes.get_mut(id) {
            n.children = Some((left, right));
        }
        Ok((left, right))
    }

    /// Splits the leaf `id` at its smallest prime factor `p`: `v = p * (v / p)`.
    pub fn auto_split(&mut self, id: usize) -> Result<(usize, usize), EngineError> {
        let v = self
            .nodes
            .get(id)
            .ok_or(EngineError::Invalid("no such node"))?
            .value;
        let p = smallest_factor(v)?;
        self.split(id, p)
    }

    /// Splits every composite leaf (smallest factor first) until all leaves are prime.
    pub fn auto_all(&mut self) -> Result<(), EngineError> {
        for _ in 0..=MAX_TREE_NODES {
            let next = self
                .nodes
                .iter()
                .position(|n| n.children.is_none() && !n.prime);
            match next {
                None => return Ok(()),
                Some(id) => {
                    self.auto_split(id)?;
                }
            }
        }
        Err(EngineError::OutOfRange("too many splits"))
    }

    /// The leaf ids from left to right.
    pub fn leaves(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![0usize];
        let mut guard = 0usize;
        while let Some(id) = stack.pop() {
            guard += 1;
            if guard > 2 * MAX_TREE_NODES + 2 {
                break;
            }
            match self.nodes.get(id) {
                Some(Node {
                    children: Some((l, r)),
                    ..
                }) => {
                    stack.push(*r);
                    stack.push(*l);
                }
                Some(_) => out.push(id),
                None => {}
            }
        }
        out
    }

    /// The values at the leaves, sorted increasingly (the multiset the theorem is about).
    pub fn leaf_values_sorted(&self) -> Vec<u64> {
        let mut v: Vec<u64> = self
            .leaves()
            .into_iter()
            .filter_map(|id| self.nodes.get(id).map(|n| n.value))
            .collect();
        v.sort_unstable();
        v
    }

    /// Whether every leaf is prime.
    pub fn is_complete(&self) -> bool {
        self.leaves()
            .into_iter()
            .all(|id| self.nodes.get(id).is_some_and(|n| n.prime))
    }

    /// The leaves grouped as `(p, e)` pairs, increasing in `p`.
    pub fn exponents(&self) -> Vec<(u64, u32)> {
        let mut out: Vec<(u64, u32)> = Vec::new();
        for v in self.leaf_values_sorted() {
            match out.last_mut() {
                Some((p, e)) if *p == v => *e += 1,
                _ => out.push((v, 1)),
            }
        }
        out
    }

    /// A compact description of the shape, e.g. `((2*3)*(2*5))`; leaves are numbers.
    pub fn shape(&self) -> String {
        fn go(t: &FactorTree, id: usize, depth: usize, out: &mut String) {
            if depth > MAX_TREE_NODES {
                return;
            }
            match t.nodes.get(id) {
                Some(Node {
                    children: Some((l, r)),
                    ..
                }) => {
                    out.push('(');
                    go(t, *l, depth + 1, out);
                    out.push('*');
                    go(t, *r, depth + 1, out);
                    out.push(')');
                }
                Some(n) => out.push_str(&n.value.to_string()),
                None => {}
            }
        }
        let mut s = String::new();
        go(self, 0, 0, &mut s);
        s
    }

    /// Number of splits made so far.
    pub fn split_count(&self) -> usize {
        self.nodes.len().saturating_sub(1) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_prime(n: u64) -> bool {
        n >= 2 && (2..n).all(|d| !n.is_multiple_of(d))
    }

    #[test]
    fn out_of_range() {
        for n in [0u64, 1] {
            assert!(matches!(smallest_factor(n), Err(EngineError::Invalid(_))));
            assert!(matches!(factor(n), Err(EngineError::Invalid(_))));
            assert!(matches!(splits(n), Err(EngineError::Invalid(_))));
            assert!(matches!(FactorTree::new(n), Err(EngineError::Invalid(_))));
        }
        for n in [MAX_FACTOR_N + 1, u64::MAX] {
            assert!(matches!(
                smallest_factor(n),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(factor(n), Err(EngineError::OutOfRange(_))));
            assert!(matches!(splits(n), Err(EngineError::OutOfRange(_))));
        }
    }

    #[test]
    fn small_values() {
        assert_eq!(smallest_factor(2), Ok(2));
        assert_eq!(smallest_factor(9), Ok(3));
        assert_eq!(smallest_factor(25), Ok(5));
        assert_eq!(factor(360), Ok(vec![(2, 3), (3, 2), (5, 1)]));
        assert_eq!(factor(2), Ok(vec![(2, 1)]));
        assert_eq!(factor(97), Ok(vec![(97, 1)]));
        assert_eq!(splits(2), Ok(vec![]));
        assert_eq!(splits(4), Ok(vec![(2, 2)]));
        assert_eq!(splits(12), Ok(vec![(2, 6), (3, 4)]));
        assert_eq!(splits(13), Ok(vec![]));
        assert_eq!(splits(36), Ok(vec![(2, 18), (3, 12), (4, 9), (6, 6)]));
    }

    #[test]
    fn brute_force_up_to_10000() {
        for n in 2..=10_000u64 {
            let sf = smallest_factor(n).unwrap();
            let expected = (2..=n).find(|d| n % d == 0).unwrap();
            assert_eq!(sf, expected, "smallest_factor({n})");
            assert_eq!(is_prime(n).unwrap(), brute_prime(n), "is_prime({n})");
            let f = factor(n).unwrap();
            let mut prod = 1u64;
            let mut last = 0u64;
            for &(p, e) in &f {
                assert!(brute_prime(p), "{p} from factor({n})");
                assert!(p > last && e >= 1);
                last = p;
                for _ in 0..e {
                    prod *= p;
                }
            }
            assert_eq!(prod, n, "product of factor({n})");
            let sp = splits(n).unwrap();
            let brute: Vec<(u64, u64)> = (2..n)
                .filter(|a| n % a == 0 && a <= &(n / a))
                .map(|a| (a, n / a))
                .collect();
            assert_eq!(sp, brute, "splits({n})");
            assert_eq!(sp.is_empty(), brute_prime(n));
        }
    }

    #[test]
    fn boundaries() {
        assert_eq!(factor(MAX_FACTOR_N), Ok(vec![(2, 9), (5, 9)]));
        assert_eq!(smallest_factor(999_999_937), Ok(999_999_937));
        assert_eq!(factor(999_999_937), Ok(vec![(999_999_937, 1)]));
        assert_eq!(factor(536_870_912), Ok(vec![(2, 29)]));
        let mut p = 31_622u64;
        while !brute_prime(p) {
            p -= 1;
        }
        assert_eq!(factor(p * p), Ok(vec![(p, 2)]));
        assert_eq!(splits(p * p), Ok(vec![(p, p)]));
        assert_eq!(smallest_factor(p * p), Ok(p));
        assert!(!is_prime(p * p).unwrap());
        // largest value with two distinct large prime factors
        assert_eq!(factor(999_999_999), Ok(vec![(3, 4), (37, 1), (333_667, 1)]));
        // splits at the top of the range stay within the cap
        assert!(!splits(MAX_FACTOR_N).unwrap().is_empty());
    }

    #[test]
    fn tree_basic() {
        let mut t = FactorTree::new(360).unwrap();
        assert!(!t.is_complete());
        assert_eq!(t.leaves(), vec![0]);
        assert_eq!(t.split(0, 20), Ok((1, 2)));
        assert_eq!(t.node(1).unwrap().value, 18);
        assert_eq!(t.node(2).unwrap().value, 20);
        assert_eq!(t.shape(), "(18*20)");
        assert_eq!(t.leaves(), vec![1, 2]);
        t.auto_all().unwrap();
        assert!(t.is_complete());
        assert_eq!(t.leaf_values_sorted(), vec![2, 2, 2, 3, 3, 5]);
        assert_eq!(t.exponents(), vec![(2, 3), (3, 2), (5, 1)]);
        assert_eq!(t.split_count(), 5);
        assert_eq!(t.nodes().len(), 11);
    }

    #[test]
    fn tree_errors() {
        let mut t = FactorTree::new(12).unwrap();
        assert!(t.split(5, 2).is_err());
        assert!(t.split(0, 0).is_err());
        assert!(t.split(0, 1).is_err());
        assert!(t.split(0, 12).is_err());
        assert!(t.split(0, 5).is_err());
        assert!(t.split(0, 13).is_err());
        assert!(t.split(0, u64::MAX).is_err());
        assert_eq!(t.nodes().len(), 1);
        t.split(0, 3).unwrap();
        assert!(t.split(0, 2).is_err()); // already split
        assert!(t.auto_split(0).is_err());
        assert!(t.split(1, 3).is_err()); // node 1 holds the prime 3
        assert!(t.split(2, 4).is_err()); // node 2 holds 4: a = 4 is not allowed (a < v)
        assert!(t.split(2, 2).is_ok());
        let mut p = FactorTree::new(13).unwrap();
        assert!(p.node(0).unwrap().prime);
        assert!(p.split(0, 13).is_err());
        assert!(p.auto_split(0).is_err());
        assert!(p.is_complete());
        assert_eq!(p.exponents(), vec![(13, 1)]);
        p.auto_all().unwrap();
        assert_eq!(p.nodes().len(), 1);
    }

    #[test]
    fn every_route_gives_the_same_primes() {
        // pseudo-random choices of splits, many routes per n
        let mut state = 12345u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as usize
        };
        for n in (2..=400u64).chain([720, 1024, 5040, 65_536, 999_999_999, MAX_FACTOR_N]) {
            let expected: Vec<u64> = factor(n)
                .unwrap()
                .into_iter()
                .flat_map(|(p, e)| std::iter::repeat_n(p, e as usize))
                .collect();
            for _ in 0..6 {
                let mut t = FactorTree::new(n).unwrap();
                for _ in 0..200 {
                    let open: Vec<usize> = t
                        .nodes()
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| x.children.is_none() && !x.prime)
                        .map(|(i, _)| i)
                        .collect();
                    if open.is_empty() {
                        break;
                    }
                    let id = open[next() % open.len()];
                    let v = t.node(id).unwrap().value;
                    let sp = splits(v).unwrap();
                    assert!(!sp.is_empty());
                    let (a, b) = sp[next() % sp.len()];
                    let a = if next() % 2 == 0 { a } else { b };
                    t.split(id, a).unwrap();
                }
                assert!(t.is_complete(), "n = {n}");
                assert_eq!(t.leaf_values_sorted(), expected, "n = {n}");
                let prod: u64 = t.leaf_values_sorted().iter().product();
                assert_eq!(prod, n);
                // every internal node is the product of its children, children smaller
                for node in t.nodes() {
                    if let Some((l, r)) = node.children {
                        let (lv, rv) = (t.node(l).unwrap().value, t.node(r).unwrap().value);
                        assert_eq!(lv * rv, node.value);
                        assert!(lv >= 2 && rv >= 2 && lv <= rv && rv < node.value);
                    }
                }
            }
        }
    }

    #[test]
    fn tree_capacity_is_enough() {
        let mut t = FactorTree::new(536_870_912).unwrap();
        t.auto_all().unwrap();
        assert_eq!(t.leaves().len(), 29);
        assert_eq!(t.nodes().len(), 57);
        assert!(t.nodes().len() <= MAX_TREE_NODES);
    }
}
