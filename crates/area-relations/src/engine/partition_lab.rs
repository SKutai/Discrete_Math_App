//! Pure helpers for the relation ↔ partition lab (Notes §3.3, Definition 3.3.0.2, p. 76;
//! Propositions 3.3.0.3 and 3.3.0.4, pp. 76–77): element letters, block text, moving an element
//! between numbered blocks, and the witness text for a relation that is not an equivalence.
//!
//! Elements `0..n` are shown as the letters `a..g` (n ≤ 7). Nothing here panics on any input.

use super::partition::{check_partition, relation_from_partition, Partition};
use super::properties::{Property, Witness};
use super::relation::Relation;

/// Largest set the lab uses (letters `a` to `g`).
pub const LAB_MAX_N: usize = 7;

/// The letter of element `x` (`0 → 'a'`); `'?'` beyond `g`.
pub fn letter(x: usize) -> char {
    if x < LAB_MAX_N {
        (b'a' + x as u8) as char
    } else {
        '?'
    }
}

/// `{a, b, c}` for a block; `{ }` for an empty one.
pub fn block_text(block: &[usize]) -> String {
    if block.is_empty() {
        return "{ }".to_string();
    }
    let inner: Vec<String> = block.iter().map(|&x| letter(x).to_string()).collect();
    format!("{{{}}}", inner.join(", "))
}

/// Block slots `0..n` as lists of elements: element `x` lies in slot `assign[x]`. Slots may be
/// empty (an empty slot is not a block).
pub fn slots(n: usize, assign: &[usize]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); n];
    for (x, &s) in assign.iter().enumerate().take(n) {
        if s < n {
            out[s].push(x);
        }
    }
    out
}

/// The partition given by an assignment of elements to slots (the nonempty slots).
pub fn partition_of(n: usize, assign: &[usize]) -> Partition {
    let blocks: Vec<Vec<usize>> = slots(n, assign)
        .into_iter()
        .filter(|b| !b.is_empty())
        .collect();
    match check_partition(n, &blocks) {
        Ok(p) => p,
        // Unreachable for an assignment produced by this module; fall back to singletons.
        Err(_) => {
            let single: Vec<Vec<usize>> = (0..n).map(|x| vec![x]).collect();
            check_partition(n, &single).unwrap_or_else(|_| empty_partition())
        }
    }
}

fn empty_partition() -> Partition {
    match check_partition(0, &[]) {
        Ok(p) => p,
        // `check_partition(0, [])` is always `Ok`.
        Err(_) => empty_partition(),
    }
}

/// Every element in its own slot (all singletons).
pub fn singletons(n: usize) -> Vec<usize> {
    (0..n).collect()
}

/// One block: every element in slot 0.
pub fn one_block(n: usize) -> Vec<usize> {
    vec![0; n]
}

/// Moves element `x` to slot `slot`; out-of-range arguments change nothing.
pub fn move_element(n: usize, assign: &[usize], x: usize, slot: usize) -> Vec<usize> {
    let mut out = fit(n, assign);
    if x < n && slot < n {
        out[x] = slot;
    }
    out
}

/// The assignment for a set of `n` elements: keeps the old slots, truncates, and puts every new
/// element (or one whose slot no longer exists) into a slot of its own that is still empty.
pub fn fit(n: usize, assign: &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(n);
    let mut used = vec![false; n];
    for x in 0..n {
        match assign.get(x) {
            Some(&s) if s < n => {
                out.push(s);
                used[s] = true;
            }
            _ => out.push(usize::MAX),
        }
    }
    for slot in out.iter_mut().filter(|s| **s == usize::MAX) {
        // There are at most `n` elements and at least one is unplaced, so a free slot exists.
        let free = used.iter().position(|u| !u).unwrap_or(0);
        *slot = free;
        if free < n {
            used[free] = true;
        }
    }
    out
}

/// The relation induced by the assignment (Proposition 3.3.0.4, p. 77).
pub fn induced(n: usize, assign: &[usize]) -> Relation {
    relation_from_partition(n, &partition_of(n, assign))
}

/// `Σ |A|²` over the blocks `A` (the number of pairs of the induced relation).
pub fn pair_count(p: &Partition) -> usize {
    p.blocks().iter().map(|b| b.len() * b.len()).sum()
}

/// The property a witness refutes.
pub fn witness_property(w: &Witness) -> Property {
    match w {
        Witness::MissingLoop { .. } => Property::Reflexive,
        Witness::OneWay { .. } => Property::Symmetric,
        Witness::BrokenChain { .. } => Property::Transitive,
        Witness::TwoWay { .. } => Property::Antisymmetric,
    }
}

/// Lowercase property name for the `data-property` attribute.
pub fn property_name(p: Property) -> &'static str {
    match p {
        Property::Reflexive => "reflexive",
        Property::Symmetric => "symmetric",
        Property::Transitive => "transitive",
        Property::Antisymmetric => "antisymmetric",
    }
}

/// The witness elements as letters, comma separated (`"b"`, `"a,b"`, `"a,b,c"`).
pub fn witness_attr(w: &Witness) -> String {
    let l = |x: &usize| letter(*x).to_string();
    let v: Vec<String> = match w {
        Witness::MissingLoop { a } => vec![l(a)],
        Witness::OneWay { a, b } | Witness::TwoWay { a, b } => vec![l(a), l(b)],
        Witness::BrokenChain { a, b, c } => vec![l(a), l(b), l(c)],
    };
    v.join(",")
}

/// One sentence saying which property fails and why, in letters.
pub fn witness_sentence(w: &Witness) -> String {
    let l = |x: usize| letter(x);
    match *w {
        Witness::MissingLoop { a } => format!(
            "Not reflexive: {0} is not related to itself, so the pair ({0},{0}) is missing.",
            l(a)
        ),
        Witness::OneWay { a, b } => format!(
            "Not symmetric: ({0},{1}) is in R but ({1},{0}) is not.",
            l(a),
            l(b)
        ),
        Witness::BrokenChain { a, b, c } => format!(
            "Not transitive: ({0},{1}) and ({1},{2}) are in R but ({0},{2}) is not.",
            l(a),
            l(b),
            l(c)
        ),
        Witness::TwoWay { a, b } => format!(
            "Not antisymmetric: ({0},{1}) and ({1},{0}) are both in R, with {0} and {1} different.",
            l(a),
            l(b)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::partition::classes;

    #[test]
    fn letters_and_text() {
        assert_eq!(letter(0), 'a');
        assert_eq!(letter(6), 'g');
        assert_eq!(letter(7), '?');
        assert_eq!(block_text(&[0, 1, 2]), "{a, b, c}");
        assert_eq!(block_text(&[3]), "{d}");
        assert_eq!(block_text(&[]), "{ }");
    }

    #[test]
    fn plan_acceptance_blocks_abc_d() {
        let a = move_element(4, &move_element(4, &singletons(4), 1, 0), 2, 0);
        let p = partition_of(4, &a);
        assert_eq!(p.blocks(), &[vec![0, 1, 2], vec![3]]);
        assert_eq!(pair_count(&p), 10);
        assert!(induced(4, &a).contains(0, 2));
        assert!(!induced(4, &a).contains(0, 3));
    }

    #[test]
    fn extremes() {
        for n in 0..=LAB_MAX_N {
            assert_eq!(pair_count(&partition_of(n, &singletons(n))), n);
            assert_eq!(pair_count(&partition_of(n, &one_block(n))), n * n);
            assert_eq!(induced(n, &one_block(n)).len(), n * n);
        }
    }

    #[test]
    fn pair_count_is_relation_size_for_every_assignment() {
        // all assignments for n = 4 (4^4)
        let n: usize = 4;
        for code in 0..n.pow(n as u32) {
            let mut c = code;
            let assign: Vec<usize> = (0..n)
                .map(|_| {
                    let s = c % n;
                    c /= n;
                    s
                })
                .collect();
            let p = partition_of(n, &assign);
            let r = induced(n, &assign);
            assert_eq!(pair_count(&p), r.len());
            assert_eq!(classes(&r).unwrap(), p);
        }
    }

    #[test]
    fn move_ignores_out_of_range_and_fit_resizes() {
        let a = singletons(3);
        assert_eq!(move_element(3, &a, 5, 0), a);
        assert_eq!(move_element(3, &a, 0, 9), a);
        assert_eq!(move_element(3, &a, 2, 0), vec![0, 1, 0]);
        // grow: new element takes a free slot
        assert_eq!(fit(4, &[0, 0, 0]), vec![0, 0, 0, 1]);
        // shrink: slot 3 no longer exists
        let f = fit(3, &[0, 1, 3, 3]);
        assert_eq!(f.len(), 3);
        assert!(f.iter().all(|&s| s < 3));
        for n in 0..=LAB_MAX_N {
            for m in 0..=LAB_MAX_N {
                let f = fit(m, &fit(n, &singletons(n)));
                assert_eq!(f.len(), m);
                assert!(f.iter().all(|&s| s < m.max(1)));
            }
        }
    }

    #[test]
    fn witness_texts() {
        let w = Witness::MissingLoop { a: 1 };
        assert_eq!(witness_property(&w), Property::Reflexive);
        assert_eq!(witness_attr(&w), "b");
        assert!(witness_sentence(&w).contains("(b,b)"));
        assert_eq!(
            witness_attr(&Witness::BrokenChain { a: 0, b: 1, c: 2 }),
            "a,b,c"
        );
        assert_eq!(property_name(Property::Transitive), "transitive");
    }
}
