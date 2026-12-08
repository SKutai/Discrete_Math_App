//! Equivalence classes and partitions (Notes §3.2, Definition 3.2.0.4, p. 70; Notes §3.3,
//! Definition 3.3.0.2, p. 76, Propositions 3.3.0.3 and 3.3.0.4, pp. 76–77).

use super::properties::{check, Property, Verdict, Witness};
use super::relation::{Relation, MAX_N};

/// The equivalence class `[a] = {x : x ∼ a}` (Notes §3.2, Definition 3.2.0.4, p. 70; the element
/// is on the left, C11), as a sorted list. For `a ≥ n` the result is empty.
pub fn class_of(r: &Relation, a: usize) -> Vec<usize> {
    if a >= r.n() {
        return Vec::new();
    }
    (0..r.n()).filter(|&x| r.contains(x, a)).collect()
}

/// A partition of `{0, …, n−1}` into nonempty blocks (Notes §3.3, Definition 3.3.0.2, p. 76).
/// Stored canonically: each block sorted, blocks ordered by their smallest element, so that
/// equal partitions compare equal. Obtain one from [`classes`] or [`check_partition`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    blocks: Vec<Vec<usize>>,
}

impl Partition {
    /// Canonical form of arbitrary blocks: sort and dedup elements, drop empty and repeated blocks
    /// (Λ is a set, C16), order by minimum element.
    fn canonical(blocks: &[Vec<usize>]) -> Partition {
        let mut out: Vec<Vec<usize>> = blocks
            .iter()
            .map(|b| {
                let mut b = b.clone();
                b.sort_unstable();
                b.dedup();
                b
            })
            .filter(|b| !b.is_empty())
            .collect();
        out.sort();
        out.dedup();
        Partition { blocks: out }
    }

    /// The blocks of the partition (Notes §3.3, Definition 3.3.0.2, p. 76), ordered by minimum element.
    pub fn blocks(&self) -> &[Vec<usize>] {
        &self.blocks
    }

    /// The block containing `x` (Notes §3.3, Definition 3.3.0.2, p. 76), or `None` if `x` is in no block.
    pub fn block_of(&self, x: usize) -> Option<&[usize]> {
        self.blocks
            .iter()
            .find(|b| b.binary_search(&x).is_ok())
            .map(|b| b.as_slice())
    }

    /// Number of blocks `|Λ|` (Notes §3.3, Definition 3.3.0.2, p. 76).
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Whether there are no blocks (the partition of the empty set).
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
}

/// The set of classes `{[a] : a ∈ S}` of an equivalence relation (Notes §3.3, Proposition 3.3.0.3,
/// pp. 76–77, says it is a partition). If `r` is not an equivalence relation (Notes §3.2,
/// Definition 3.2.0.1, p. 68) the witness of the first failing property in the order reflexive,
/// symmetric, transitive (C3) is returned instead.
pub fn classes(r: &Relation) -> Result<Partition, Witness> {
    for p in [
        Property::Reflexive,
        Property::Symmetric,
        Property::Transitive,
    ] {
        if let Verdict::Fails(w) = check(r, p) {
            return Err(w);
        }
    }
    let blocks: Vec<Vec<usize>> = (0..r.n()).map(|a| class_of(r, a)).collect();
    Ok(Partition::canonical(&blocks))
}

fn empty_relation(n: usize) -> Relation {
    match Relation::empty(n) {
        Ok(r) => r,
        // Unreachable: `n` is at most `MAX_N` and `empty(0)` always succeeds.
        Err(_) => empty_relation(0),
    }
}

/// The relation induced by a partition: `x ∼ y` iff `x` and `y` lie in the same block (Notes §3.3,
/// Proposition 3.3.0.4, p. 77). Elements `≥ n` are ignored and `n` is capped at [`MAX_N`].
pub fn relation_from_partition(n: usize, p: &Partition) -> Relation {
    let mut r = empty_relation(n.min(MAX_N));
    for b in p.blocks() {
        for &x in b {
            for &y in b {
                r.set(x, y, true);
            }
        }
    }
    r
}

/// A reason why a list of blocks is not a partition of `{0, …, n−1}` (Notes §3.3, Definition
/// 3.3.0.2, p. 76 and the nonempty-blocks decision C15). Block numbers index the input list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartitionViolation {
    /// Block number `block` is empty (the notes are silent; blocks are taken to be nonempty, C15).
    EmptyBlock {
        /// Index of the (first) empty block in the input list.
        block: usize,
    },
    /// Block number `block` contains `elem ≥ n`, an element outside `S` (not a subset of `S`).
    NotSubset {
        /// Index of the offending block.
        block: usize,
        /// The element outside `S`.
        elem: usize,
    },
    /// Two different blocks share an element (they are not pairwise disjoint, Definition 3.3.0.2).
    Overlap {
        /// Index of the earlier block.
        b1: usize,
        /// Index of the later block.
        b2: usize,
        /// A shared element.
        elem: usize,
    },
    /// The element `elem < n` of `S` lies in no block (the union is not all of `S`).
    Missing {
        /// The uncovered element.
        elem: usize,
    },
}

/// Largest number of [`PartitionViolation::Missing`] entries `check_partition` reports (only reachable
/// with an absurdly large `n`; real sets have at most [`MAX_N`] elements).
const MISSING_CAP: usize = 1 << 20;

/// Checks Notes §3.3, Definition 3.3.0.2 (p. 76) for `blocks` on `S = {0, …, n−1}` and reports ALL
/// violations: empty blocks first (C15), then elements outside `S`, then overlaps (one per shared
/// element), then missing elements. A block listed twice is merged, not an overlap (C16): only its
/// first occurrence is examined. Cost is bounded even for absurd `n` (about a million `Missing` entries at most); pass `n ≤ MAX_N`.
pub fn check_partition(
    n: usize,
    blocks: &[Vec<usize>],
) -> Result<Partition, Vec<PartitionViolation>> {
    let norm: Vec<Vec<usize>> = blocks
        .iter()
        .map(|b| {
            let mut b = b.clone();
            b.sort_unstable();
            b.dedup();
            b
        })
        .collect();
    // Indices of first occurrences only (C16).
    let kept: Vec<usize> = (0..norm.len())
        .filter(|&i| !norm[..i].iter().any(|o| *o == norm[i]))
        .collect();
    let mut bad = Vec::new();
    for &i in &kept {
        if norm[i].is_empty() {
            bad.push(PartitionViolation::EmptyBlock { block: i });
        }
    }
    for &i in &kept {
        for &elem in norm[i].iter().filter(|&&e| e >= n) {
            bad.push(PartitionViolation::NotSubset { block: i, elem });
        }
    }
    for (pos, &i) in kept.iter().enumerate() {
        for &j in &kept[pos + 1..] {
            for &elem in norm[i].iter().filter(|e| norm[j].binary_search(e).is_ok()) {
                bad.push(PartitionViolation::Overlap { b1: i, b2: j, elem });
            }
        }
    }
    // Missing elements: a bitmap for `0..size`, a sorted list for covered elements in `size..n`.
    // At most `MISSING_CAP` are reported, so a huge `n` neither allocates nor loops for long.
    let size = n.min(1 << 20);
    let mut covered = vec![false; size];
    let mut high: Vec<usize> = Vec::new();
    for b in &norm {
        for &e in b.iter().filter(|&&e| e < n) {
            if e < size {
                covered[e] = true;
            } else {
                high.push(e);
            }
        }
    }
    high.sort_unstable();
    high.dedup();
    let mut reported = 0usize;
    for elem in 0..n {
        let is_covered = if elem < size {
            covered[elem]
        } else {
            high.binary_search(&elem).is_ok()
        };
        if !is_covered {
            bad.push(PartitionViolation::Missing { elem });
            reported += 1;
            if reported >= MISSING_CAP {
                break;
            }
        }
    }
    if bad.is_empty() {
        Ok(Partition::canonical(&norm))
    } else {
        Err(bad)
    }
}

/// Whether two lists of blocks are equal as sets of sets (order of blocks and of elements, and
/// repeated elements or blocks, do not matter; Notes §2.1, Definition 2.1.0.7, p. 50, set equality).
pub fn same_partition(a: &[Vec<usize>], b: &[Vec<usize>]) -> bool {
    fn norm(x: &[Vec<usize>]) -> Vec<Vec<usize>> {
        let mut v: Vec<Vec<usize>> = x
            .iter()
            .map(|b| {
                let mut b = b.clone();
                b.sort_unstable();
                b.dedup();
                b
            })
            .collect();
        v.sort();
        v.dedup();
        v
    }
    norm(a) == norm(b)
}

#[cfg(test)]
mod tests {
    use super::super::properties::is_witness;
    use super::*;

    fn rel(n: usize, p: &[(usize, usize)]) -> Relation {
        Relation::from_pairs(n, p).unwrap()
    }

    fn v(b: &[&[usize]]) -> Vec<Vec<usize>> {
        b.iter().map(|x| x.to_vec()).collect()
    }

    /// All set partitions of `0..n` as canonical block lists (restricted growth strings).
    fn all_partitions(n: usize) -> Vec<Vec<Vec<usize>>> {
        fn go(i: usize, n: usize, cur: &mut Vec<Vec<usize>>, out: &mut Vec<Vec<Vec<usize>>>) {
            if i == n {
                out.push(cur.clone());
                return;
            }
            for k in 0..cur.len() {
                cur[k].push(i);
                go(i + 1, n, cur, out);
                cur[k].pop();
            }
            cur.push(vec![i]);
            go(i + 1, n, cur, out);
            cur.pop();
        }
        let mut out = Vec::new();
        go(0, n, &mut Vec::new(), &mut out);
        out
    }

    fn from_bits(n: usize, bits: u64) -> Relation {
        let mut r = Relation::empty(n).unwrap();
        for i in 0..n {
            for j in 0..n {
                if (bits >> (i * n + j)) & 1 == 1 {
                    r.set(i, j, true);
                }
            }
        }
        r
    }

    #[test]
    fn class_of_basics() {
        let r = rel(4, &[(0, 0), (1, 1), (2, 2), (3, 3), (0, 2), (2, 0)]);
        assert_eq!(class_of(&r, 0), vec![0, 2]);
        assert_eq!(class_of(&r, 1), vec![1]);
        assert_eq!(class_of(&r, 4), Vec::<usize>::new());
        assert_eq!(class_of(&r, usize::MAX), Vec::<usize>::new());
        // element on the left: x R a, so a one-way pair shows in the class of its second entry
        let one = rel(2, &[(0, 1)]);
        assert_eq!(class_of(&one, 1), vec![0]);
        assert_eq!(class_of(&one, 0), Vec::<usize>::new());
        assert_eq!(
            class_of(&Relation::empty(0).unwrap(), 0),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn classes_edge_cases() {
        let p0 = classes(&Relation::empty(0).unwrap()).unwrap();
        assert!(p0.is_empty());
        assert_eq!(p0.len(), 0);
        assert_eq!(
            classes(&Relation::empty(1).unwrap()),
            Err(Witness::MissingLoop { a: 0 })
        );
        let p1 = classes(&Relation::full(1).unwrap()).unwrap();
        assert_eq!(p1.blocks(), &[vec![0]]);
        let p = classes(&Relation::full(3).unwrap()).unwrap();
        assert_eq!(p.blocks(), &[vec![0, 1, 2]]);
        assert_eq!(p.block_of(1), Some(&[0usize, 1, 2][..]));
        assert_eq!(p.block_of(3), None);
        let id = classes(&Relation::identity(3).unwrap()).unwrap();
        assert_eq!(id.blocks(), &[vec![0], vec![1], vec![2]]);
        // failing property order: reflexive, then symmetric, then transitive
        let mut r = Relation::identity(3).unwrap();
        r.set(0, 1, true);
        assert_eq!(classes(&r), Err(Witness::OneWay { a: 0, b: 1 }));
        let mut r = Relation::full(3).unwrap();
        r.set(2, 2, false);
        assert_eq!(classes(&r), Err(Witness::MissingLoop { a: 2 }));
        let r = rel(3, &[(0, 0), (1, 1), (2, 2), (0, 1), (1, 0), (1, 2), (2, 1)]);
        assert_eq!(classes(&r), Err(Witness::BrokenChain { a: 0, b: 1, c: 2 }));
    }

    #[test]
    fn relation_from_partition_edges() {
        let p = check_partition(4, &v(&[&[3, 0, 2], &[1]])).unwrap();
        let r = relation_from_partition(4, &p);
        assert_eq!(r.len(), 3 * 3 + 1); // sum of squares of block sizes
        assert!(r.contains(0, 2) && r.contains(3, 0) && !r.contains(0, 1));
        // n smaller than the partition: elements >= n ignored; n capped at MAX_N
        let small = relation_from_partition(2, &p);
        assert_eq!(small.n(), 2);
        assert_eq!(small.pairs(), vec![(0, 0), (1, 1)]);
        assert_eq!(relation_from_partition(usize::MAX, &p).n(), MAX_N);
        assert_eq!(relation_from_partition(0, &p).n(), 0);
    }

    #[test]
    fn check_partition_special_cases() {
        assert_eq!(check_partition(0, &[]).unwrap().blocks().len(), 0);
        assert_eq!(
            check_partition(3, &[]),
            Err(vec![
                PartitionViolation::Missing { elem: 0 },
                PartitionViolation::Missing { elem: 1 },
                PartitionViolation::Missing { elem: 2 },
            ])
        );
        // n = 0 with an empty block: only the empty-block violation
        assert_eq!(
            check_partition(0, &[vec![]]),
            Err(vec![PartitionViolation::EmptyBlock { block: 0 }])
        );
        // a block listed twice is merged, not an overlap (C16)
        let p = check_partition(3, &v(&[&[0, 1], &[1, 0], &[2], &[0, 1, 1]])).unwrap();
        assert_eq!(p.blocks(), &[vec![0, 1], vec![2]]);
        // two different overlapping blocks
        assert_eq!(
            check_partition(3, &v(&[&[0, 1], &[1, 2]])),
            Err(vec![PartitionViolation::Overlap {
                b1: 0,
                b2: 1,
                elem: 1
            }])
        );
        // all violations at once
        let errs = check_partition(3, &v(&[&[0, 1], &[], &[1, 5]])).unwrap_err();
        assert_eq!(
            errs,
            vec![
                PartitionViolation::EmptyBlock { block: 1 },
                PartitionViolation::NotSubset { block: 2, elem: 5 },
                PartitionViolation::Overlap {
                    b1: 0,
                    b2: 2,
                    elem: 1
                },
                PartitionViolation::Missing { elem: 2 },
            ]
        );
        // huge n and huge elements never panic
        assert!(check_partition(5, &[vec![usize::MAX, 0]]).is_err());
    }

    #[test]
    fn same_partition_cases() {
        assert!(same_partition(&v(&[&[0, 1], &[2]]), &v(&[&[2], &[1, 0]])));
        assert!(!same_partition(&v(&[&[0, 1], &[2]]), &v(&[&[0], &[1, 2]])));
        assert!(same_partition(&[], &[]));
        assert!(!same_partition(&[], &v(&[&[]])));
        assert!(same_partition(&v(&[&[0], &[0]]), &v(&[&[0]])));
    }

    #[test]
    fn bell_numbers_and_round_trip_partitions() {
        let bell = [1usize, 1, 2, 5, 15, 52, 203];
        for n in 0..=6 {
            let all = all_partitions(n);
            assert_eq!(all.len(), bell[n], "Bell({n})");
            for blocks in &all {
                let p = check_partition(n, blocks).unwrap();
                assert!(same_partition(p.blocks(), blocks));
                let r = relation_from_partition(n, &p);
                assert_eq!(classes(&r).unwrap(), p);
                let sq: usize = p.blocks().iter().map(|b| b.len() * b.len()).sum();
                assert_eq!(r.len(), sq);
                for x in 0..n {
                    assert_eq!(class_of(&r, x), p.block_of(x).unwrap().to_vec());
                }
            }
        }
    }

    #[test]
    fn relation_partition_relation_all_n_le_4() {
        let bell = [1usize, 1, 2, 5, 15];
        for n in 0..=4usize {
            let mut equivalences = 0;
            for bits in 0..(1u64 << (n * n)) {
                let r = from_bits(n, bits);
                match classes(&r) {
                    Ok(p) => {
                        equivalences += 1;
                        assert_eq!(relation_from_partition(n, &p), r);
                    }
                    Err(w) => assert!(is_witness(&r, &w)),
                }
            }
            assert_eq!(equivalences, bell[n]);
        }
    }

    /// Literal conditions of C14 (+ C15) on the lists of at most three subsets of {0,1,2,3}, n = 3.
    #[test]
    fn check_partition_matches_literal_conditions() {
        let n = 3usize;
        let subsets: Vec<Vec<usize>> = (0..16u32)
            .map(|m| (0..4usize).filter(|&i| (m >> i) & 1 == 1).collect())
            .collect();
        let mut lists: Vec<Vec<Vec<usize>>> = vec![vec![]];
        for a in &subsets {
            lists.push(vec![a.clone()]);
            for b in &subsets {
                lists.push(vec![a.clone(), b.clone()]);
                for c in &subsets {
                    lists.push(vec![a.clone(), b.clone(), c.clone()]);
                }
            }
        }
        assert_eq!(lists.len(), 1 + 16 + 256 + 4096);
        for list in &lists {
            // Λ as a set: first occurrences only
            let kept: Vec<usize> = (0..list.len())
                .filter(|&i| !list[..i].contains(&list[i]))
                .collect();
            let mut expect = Vec::new();
            for &i in &kept {
                if list[i].is_empty() {
                    expect.push(PartitionViolation::EmptyBlock { block: i });
                }
            }
            for &i in &kept {
                for &e in &list[i] {
                    if e >= n {
                        expect.push(PartitionViolation::NotSubset { block: i, elem: e });
                    }
                }
            }
            for &i in &kept {
                for &j in &kept {
                    if i < j {
                        for e in 0..4 {
                            if list[i].contains(&e) && list[j].contains(&e) {
                                expect.push(PartitionViolation::Overlap {
                                    b1: i,
                                    b2: j,
                                    elem: e,
                                });
                            }
                        }
                    }
                }
            }
            for e in 0..n {
                if !list.iter().any(|b| b.contains(&e)) {
                    expect.push(PartitionViolation::Missing { elem: e });
                }
            }
            match check_partition(n, list) {
                Ok(p) => {
                    assert!(expect.is_empty(), "{list:?}");
                    assert!(same_partition(p.blocks(), list));
                }
                Err(got) => assert_eq!(got, expect, "{list:?}"),
            }
        }
    }

    // ================= adversarial tests (independent review) =================
    struct Xs(u64);
    impl Xs {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, m: usize) -> usize {
            (self.next() % m as u64) as usize
        }
    }

    /// Literal reading of C14/C15/C16 for arbitrary n and element values (independent of the implementation).
    fn literal_violations(n: usize, list: &[Vec<usize>]) -> Vec<PartitionViolation> {
        let set = |b: &Vec<usize>| {
            let mut s = b.clone();
            s.sort_unstable();
            s.dedup();
            s
        };
        let sets: Vec<Vec<usize>> = list.iter().map(set).collect();
        let kept: Vec<usize> = (0..sets.len())
            .filter(|&i| !sets[..i].contains(&sets[i]))
            .collect();
        let mut out = Vec::new();
        for &i in &kept {
            if sets[i].is_empty() {
                out.push(PartitionViolation::EmptyBlock { block: i });
            }
        }
        for &i in &kept {
            for &e in &sets[i] {
                if e >= n {
                    out.push(PartitionViolation::NotSubset { block: i, elem: e });
                }
            }
        }
        for &i in &kept {
            for &j in &kept {
                if i < j {
                    for &e in &sets[i] {
                        if sets[j].contains(&e) {
                            out.push(PartitionViolation::Overlap {
                                b1: i,
                                b2: j,
                                elem: e,
                            });
                        }
                    }
                }
            }
        }
        for e in 0..n {
            if !sets.iter().any(|b| b.contains(&e)) {
                out.push(PartitionViolation::Missing { elem: e });
            }
        }
        out
    }

    #[test]
    fn adv_check_partition_random_vs_literal_at_max_n() {
        let mut x = Xs(0x5EED_0000_1111_2222);
        for i in 0..4000 {
            let n = [0usize, 1, 2, 5, MAX_N, MAX_N + 1][i % 6];
            let nb = x.below(6);
            let list: Vec<Vec<usize>> = (0..nb)
                .map(|_| {
                    let len = x.below(5);
                    (0..len)
                        .map(|_| match x.below(12) {
                            0 => usize::MAX,
                            1 => n + x.below(3),
                            _ => x.below(n.max(1) + 1),
                        })
                        .collect()
                })
                .collect();
            let want = literal_violations(n, &list);
            match check_partition(n, &list) {
                Ok(p) => {
                    assert!(want.is_empty(), "n={n} {list:?}");
                    assert!(same_partition(p.blocks(), &list));
                    let sq: usize = p.blocks().iter().map(|b| b.len() * b.len()).sum();
                    assert_eq!(
                        relation_from_partition(n, &p).len(),
                        if n <= MAX_N {
                            sq
                        } else {
                            relation_from_partition(n, &p).len()
                        }
                    );
                }
                Err(got) => assert_eq!(got, want, "n={n} {list:?}"),
            }
        }
    }

    #[test]
    fn adv_check_partition_degenerate_inputs() {
        // empty blocks only
        assert_eq!(
            check_partition(2, &[vec![], vec![], vec![0, 1]]),
            Err(vec![PartitionViolation::EmptyBlock { block: 0 }])
        );
        // duplicate blocks in every order and with repeated elements
        let p = check_partition(
            4,
            &[
                vec![3],
                vec![0, 1, 1],
                vec![3, 3],
                vec![1, 0],
                vec![2],
                vec![2],
            ],
        )
        .unwrap();
        assert_eq!(p.blocks(), &[vec![0, 1], vec![2], vec![3]]);
        assert_eq!(p.len(), 3);
        // a duplicated bad block is reported once, at its first position
        assert_eq!(
            check_partition(1, &[vec![0], vec![7], vec![7]]),
            Err(vec![PartitionViolation::NotSubset { block: 1, elem: 7 }])
        );
        // a block that is a strict subset of another is an overlap, not a duplicate
        assert_eq!(
            check_partition(2, &[vec![0, 1], vec![1]]),
            Err(vec![PartitionViolation::Overlap {
                b1: 0,
                b2: 1,
                elem: 1
            }])
        );
        // elements >= n
        assert_eq!(
            check_partition(0, &[vec![0]]),
            Err(vec![PartitionViolation::NotSubset { block: 0, elem: 0 }])
        );
        assert_eq!(
            check_partition(1, &[vec![0], vec![1]]).unwrap_err().len(),
            1
        );
        // n = MAX_N, MAX_N + 1
        let all: Vec<usize> = (0..MAX_N).collect();
        assert!(check_partition(MAX_N, &[all.clone()]).is_ok());
        assert_eq!(
            check_partition(MAX_N + 1, &[all.clone()]),
            Err(vec![PartitionViolation::Missing { elem: MAX_N }])
        );
        let singles: Vec<Vec<usize>> = (0..MAX_N).map(|i| vec![i]).collect();
        let p = check_partition(MAX_N, &singles).unwrap();
        assert_eq!(p.len(), MAX_N);
        assert_eq!(
            relation_from_partition(MAX_N, &p),
            Relation::identity(MAX_N).unwrap()
        );
        // huge n terminates, reports Missing, and never panics
        let e = check_partition(usize::MAX, &[vec![0]]).unwrap_err();
        assert!(e
            .iter()
            .all(|v| matches!(v, PartitionViolation::Missing { .. })));
        assert!(check_partition(1 << 40, &[]).is_err());
        // many blocks
        let many: Vec<Vec<usize>> = (0..300).map(|i| vec![i % 7]).collect();
        let p = check_partition(7, &many).unwrap();
        assert_eq!(p.len(), 7);
    }

    #[test]
    fn adv_huge_n_with_everything_covered_is_not_accepted() {
        // n larger than the internal bitmap cap: elements beyond the cap are not covered by this input.
        let n = (1usize << 20) + 5;
        let block: Vec<usize> = (0..(1usize << 20)).collect();
        assert!(check_partition(n, &[block]).is_err());
    }

    #[test]
    fn adv_block_of_and_partition_accessors() {
        let p = check_partition(5, &[vec![4, 0], vec![2], vec![1, 3]]).unwrap();
        assert_eq!(p.blocks(), &[vec![0, 4], vec![1, 3], vec![2]]);
        for (i, b) in p.blocks().iter().enumerate() {
            for &x in b {
                assert_eq!(p.block_of(x), Some(&p.blocks()[i][..]));
            }
        }
        for x in [5usize, 6, 1 << 40, usize::MAX] {
            assert_eq!(p.block_of(x), None);
        }
        let z = check_partition(0, &[]).unwrap();
        assert!(z.is_empty() && z.block_of(0).is_none());
    }

    #[test]
    fn adv_classes_of_random_equivalences_up_to_max_n() {
        use super::super::properties::{equivalence_closure, is_equivalence};
        let mut x = Xs(0xC1A5_5E5_0001);
        for i in 0..800 {
            let n = i % (MAX_N + 1);
            let mut r = Relation::empty(n).unwrap();
            for _ in 0..x.below(2 * n + 1) {
                if n > 0 {
                    r.set(x.below(n), x.below(n), true);
                }
            }
            let eq = equivalence_closure(&r);
            assert!(is_equivalence(&eq));
            let p = classes(&eq).unwrap();
            // blocks are exactly the sets {x : x R a}
            for a in 0..n {
                let c = class_of(&eq, a);
                assert!(c.contains(&a));
                assert_eq!(p.block_of(a).unwrap(), &c[..]);
            }
            // pairwise disjoint and covering
            let mut seen = vec![0usize; n];
            for b in p.blocks() {
                assert!(!b.is_empty());
                for &e in b {
                    seen[e] += 1;
                }
            }
            assert!(seen.iter().all(|&c| c == 1));
            // ordered by min element
            assert!(p.blocks().windows(2).all(|w| w[0][0] < w[1][0]));
            // round trip
            assert_eq!(relation_from_partition(n, &p), eq);
            assert_eq!(check_partition(n, p.blocks()).unwrap(), p);
            // a non-equivalence is rejected with a real witness
            let mut broken = eq.clone();
            if n >= 2 {
                broken.toggle(0, 1);
                match classes(&broken) {
                    Ok(q) => assert_eq!(relation_from_partition(n, &q), broken),
                    Err(w) => assert!(is_witness(&broken, &w)),
                }
            }
        }
    }

    #[test]
    fn adv_same_partition_properties() {
        let mut x = Xs(0xBEEF_0000_0042);
        for _ in 0..2000 {
            let nb = x.below(5);
            let a: Vec<Vec<usize>> = (0..nb)
                .map(|_| (0..x.below(4)).map(|_| x.below(6)).collect())
                .collect();
            // shuffle blocks, reverse and duplicate elements: still the same partition
            let mut b: Vec<Vec<usize>> = a.iter().rev().cloned().collect();
            for blk in b.iter_mut() {
                blk.reverse();
                if let Some(&f) = blk.first() {
                    blk.push(f);
                }
            }
            if let Some(f) = b.first().cloned() {
                b.push(f);
            }
            assert!(same_partition(&a, &b));
            assert!(same_partition(&b, &a));
            assert!(same_partition(&a, &a));
            // adding an element somewhere changes it unless it was already there
            let mut c = a.clone();
            c.push(vec![99]);
            assert!(!same_partition(&a, &c));
        }
        assert!(same_partition(&[vec![]], &[vec![], vec![]]));
        assert!(!same_partition(&[vec![usize::MAX]], &[vec![0]]));
    }

    #[test]
    fn adv_relation_from_partition_ignores_outside_elements() {
        let p = check_partition(20, &[(0..20).collect()]).unwrap();
        let r = relation_from_partition(5, &p);
        assert_eq!(r, Relation::full(5).unwrap());
        let r = relation_from_partition(MAX_N, &p);
        assert_eq!(r, Relation::full(MAX_N).unwrap());
        assert_eq!(relation_from_partition(MAX_N + 1, &p).n(), MAX_N);
        assert_eq!(relation_from_partition(0, &p), Relation::empty(0).unwrap());
    }
}
