//! Cartesian products of small integer sets as grids (Notes §2.2, Definition 2.2.0.10,
//! Proposition 2.2.0.12): the cell sets `A × B`, the overlay of `A × (B ∩ C)` with
//! `(A × B) ∩ (A × C)`, and the comparison of `A × B` with `B × A`.

use std::collections::BTreeSet;

use super::expr::{Expr, Mode};
use super::parser::parse;
use super::sets::{eval_set, SetEnv};

/// An ordered pair `(a, b)`.
pub type Cell = (i64, i64);

/// `A × B` as a set of cells (first entry from `a`).
pub fn cells(a: &BTreeSet<i64>, b: &BTreeSet<i64>) -> BTreeSet<Cell> {
    let mut out = BTreeSet::new();
    for &x in a {
        for &y in b {
            out.insert((x, y));
        }
    }
    out
}

/// Where a cell lies in the overlay of two sets of cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Both,
    LeftOnly,
    RightOnly,
    Neither,
}

impl Place {
    pub fn of(in_left: bool, in_right: bool) -> Place {
        match (in_left, in_right) {
            (true, true) => Place::Both,
            (true, false) => Place::LeftOnly,
            (false, true) => Place::RightOnly,
            (false, false) => Place::Neither,
        }
    }
    /// Stable key for test ids and attributes.
    pub fn key(self) -> &'static str {
        match self {
            Place::Both => "both",
            Place::LeftOnly => "left-only",
            Place::RightOnly => "right-only",
            Place::Neither => "none",
        }
    }
}

/// `B ∩ C` computed with the set evaluator (the same engine as the Venn lab).
fn intersection(b: &BTreeSet<i64>, c: &BTreeSet<i64>) -> BTreeSet<i64> {
    let env = SetEnv::new(b.iter().chain(c.iter()).copied())
        .with('B', b.iter().copied())
        .with('C', c.iter().copied());
    match parse("B & C", Mode::Set)
        .ok()
        .map(|e: Expr| eval_set(&e, &env))
    {
        Some(Ok(s)) => s,
        _ => b.intersection(c).copied().collect(),
    }
}

/// Proposition 2.2.0.12 on concrete sets: `A × (B ∩ C)` against `(A × B) ∩ (A × C)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlay {
    /// `B ∩ C`.
    pub b_and_c: BTreeSet<i64>,
    /// `A × (B ∩ C)`.
    pub left: BTreeSet<Cell>,
    /// `A × B`, `A × C`.
    pub ab: BTreeSet<Cell>,
    pub ac: BTreeSet<Cell>,
    /// `(A × B) ∩ (A × C)`.
    pub right: BTreeSet<Cell>,
}

impl Overlay {
    pub fn place(&self, cell: Cell) -> Place {
        Place::of(self.left.contains(&cell), self.right.contains(&cell))
    }
    /// Cells in exactly one side (empty by the proposition).
    pub fn differing(&self) -> Vec<Cell> {
        self.left
            .symmetric_difference(&self.right)
            .copied()
            .collect()
    }
}

pub fn overlay(a: &BTreeSet<i64>, b: &BTreeSet<i64>, c: &BTreeSet<i64>) -> Overlay {
    let b_and_c = intersection(b, c);
    let left = cells(a, &b_and_c);
    let ab = cells(a, b);
    let ac = cells(a, c);
    let right = ab.intersection(&ac).copied().collect();
    Overlay {
        b_and_c,
        left,
        ab,
        ac,
        right,
    }
}

/// Why a pair is, or is not, in `A × B`: the first failing coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    In,
    /// The first entry is not in the first set.
    FirstOut,
    /// The second entry is not in the second set.
    SecondOut,
    /// Neither entry is in its set.
    BothOut,
}

pub fn reason(a: &BTreeSet<i64>, b: &BTreeSet<i64>, cell: Cell) -> Reason {
    match (a.contains(&cell.0), b.contains(&cell.1)) {
        (true, true) => Reason::In,
        (false, true) => Reason::FirstOut,
        (true, false) => Reason::SecondOut,
        (false, false) => Reason::BothOut,
    }
}

/// A pair in one product and not in the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DifferingPair {
    pub pair: Cell,
    /// `true`: the pair is in `A × B` but not in `B × A`; `false`: the other way round.
    pub in_ab: bool,
}

/// `A × B` against `B × A`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swap {
    pub ab: BTreeSet<Cell>,
    pub ba: BTreeSet<Cell>,
    /// Smallest pair of `A × B` missing from `B × A`, else smallest of `B × A` missing from `A × B`.
    pub differing: Option<DifferingPair>,
}

impl Swap {
    pub fn equal(&self) -> bool {
        self.differing.is_none()
    }
    pub fn place(&self, cell: Cell) -> Place {
        Place::of(self.ab.contains(&cell), self.ba.contains(&cell))
    }
}

pub fn swap(a: &BTreeSet<i64>, b: &BTreeSet<i64>) -> Swap {
    let ab = cells(a, b);
    let ba = cells(b, a);
    let differing = ab
        .difference(&ba)
        .next()
        .map(|&pair| DifferingPair { pair, in_ab: true })
        .or_else(|| {
            ba.difference(&ab)
                .next()
                .map(|&pair| DifferingPair { pair, in_ab: false })
        });
    Swap { ab, ba, differing }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::roster::{product, SetVal};

    fn s(v: &[i64]) -> BTreeSet<i64> {
        v.iter().copied().collect()
    }

    fn as_val(x: &BTreeSet<i64>) -> SetVal {
        SetVal::set(x.iter().map(|v| SetVal::Int(*v)))
    }

    #[test]
    fn notes_example_2_2_0_11() {
        let p = cells(&s(&[1, 2, 3]), &s(&[3, 4]));
        let want: BTreeSet<Cell> = [(1, 3), (1, 4), (2, 3), (2, 4), (3, 3), (3, 4)]
            .into_iter()
            .collect();
        assert_eq!(p, want);
    }

    #[test]
    fn empty_factors_give_empty_products() {
        assert!(cells(&s(&[]), &s(&[1, 2])).is_empty());
        assert!(cells(&s(&[1, 2]), &s(&[])).is_empty());
        let w = swap(&s(&[]), &s(&[1]));
        assert!(w.equal() && w.ab.is_empty());
        let o = overlay(&s(&[]), &s(&[1]), &s(&[1]));
        assert!(o.left.is_empty() && o.differing().is_empty());
    }

    fn all_subsets(n: i64) -> Vec<BTreeSet<i64>> {
        (0u32..1 << n)
            .map(|m| (1..=n).filter(|i| m >> (i - 1) & 1 == 1).collect())
            .collect()
    }

    #[test]
    fn product_agrees_with_roster_product() {
        for a in all_subsets(3) {
            for b in all_subsets(3) {
                let want: BTreeSet<Cell> = match product(&as_val(&a), &as_val(&b)) {
                    Ok(v) => v
                        .elements()
                        .into_iter()
                        .filter_map(|e| match e {
                            SetVal::Pair(x, y) => match (&**x, &**y) {
                                (SetVal::Int(x), SetVal::Int(y)) => Some((*x, *y)),
                                _ => None,
                            },
                            _ => None,
                        })
                        .collect(),
                    Err(_) => panic!(),
                };
                assert_eq!(cells(&a, &b), want);
                assert_eq!(cells(&a, &b).len(), a.len() * b.len());
            }
        }
    }

    #[test]
    fn proposition_2_2_0_12_brute_force() {
        // all A, B, C subset {1..4}: 4096 triples
        let subs = all_subsets(4);
        for a in &subs {
            for b in &subs {
                for c in &subs {
                    let o = overlay(a, b, c);
                    assert!(o.differing().is_empty());
                    assert_eq!(o.left, o.right);
                    assert_eq!(o.b_and_c, b.intersection(c).copied().collect());
                }
            }
        }
    }

    #[test]
    fn swap_witness_is_valid_and_minimal() {
        let subs = all_subsets(4);
        for a in &subs {
            for b in &subs {
                let w = swap(a, b);
                // equal exactly when A = B or one factor is empty
                assert_eq!(w.equal(), a == b || a.is_empty() || b.is_empty());
                if let Some(d) = &w.differing {
                    let (x, y) = d.pair;
                    if d.in_ab {
                        assert!(a.contains(&x) && b.contains(&y));
                        assert!(!(b.contains(&x) && a.contains(&y)));
                    } else {
                        assert!(b.contains(&x) && a.contains(&y));
                        assert!(!(a.contains(&x) && b.contains(&y)));
                        assert!(w.ab.is_subset(&w.ba));
                    }
                }
            }
        }
        // the notes' pitfall: {1,2} x {3} has (1,3) which {3} x {1,2} lacks
        let w = swap(&s(&[1, 2]), &s(&[3]));
        assert_eq!(
            w.differing,
            Some(DifferingPair {
                pair: (1, 3),
                in_ab: true
            })
        );
        // subset case: the pair comes from B x A
        let w = swap(&s(&[]), &s(&[1]));
        assert!(w.equal());
        let w = swap(&s(&[1]), &s(&[1, 2]));
        assert_eq!(w.differing.as_ref().map(|d| d.in_ab), Some(true));
    }

    #[test]
    fn reasons() {
        let (a, b) = (s(&[1]), s(&[2]));
        assert_eq!(reason(&a, &b, (1, 2)), Reason::In);
        assert_eq!(reason(&a, &b, (2, 2)), Reason::FirstOut);
        assert_eq!(reason(&a, &b, (1, 1)), Reason::SecondOut);
        assert_eq!(reason(&a, &b, (5, 5)), Reason::BothOut);
        assert_eq!(Place::of(true, false).key(), "left-only");
    }
}
