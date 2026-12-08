//! The four properties of a relation on a set and the "repair" closures
//! (Notes §3.1, Definition 3.1.0.5, p. 65; equivalence relations Notes §3.2, Definition 3.2.0.1, p. 68).

use super::relation::Relation;

/// One of exactly four properties of `R ⊆ A×A` (Notes §3.1, Definition 3.1.0.5, p. 65), in the
/// notes' order (C3): reflexive (`aRa`), symmetric (`aRb ⇒ bRa`), transitive (`aRb ∧ bRc ⇒ aRc`),
/// antisymmetric (`aRb ∧ bRa ⇒ a = b`). Irreflexive, asymmetric etc. are not notes vocabulary (C5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Property {
    /// For every `a ∈ A`: `aRa`.
    Reflexive,
    /// For all `a, b ∈ A`: `aRb ⇒ bRa`.
    Symmetric,
    /// For all `a, b, c ∈ A`: `aRb ∧ bRc ⇒ aRc`.
    Transitive,
    /// For all `a, b ∈ A`: `aRb ∧ bRa ⇒ a = b`.
    Antisymmetric,
}

/// The four properties in the order of Notes §3.1, Definition 3.1.0.5 (p. 65) (C3).
pub const PROPERTIES: [Property; 4] = [
    Property::Reflexive,
    Property::Symmetric,
    Property::Transitive,
    Property::Antisymmetric,
];

/// A counterexample showing that a property fails (Notes §3.1, p. 66: to disprove, give one
/// specific counterexample).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Witness {
    /// Reflexivity fails: `a` is not related to itself (`a \not R a`).
    MissingLoop {
        /// The element with no loop.
        a: usize,
    },
    /// Symmetry fails: `aRb` but not `bRa`.
    OneWay {
        /// First element, `aRb` holds.
        a: usize,
        /// Second element, `bRa` fails.
        b: usize,
    },
    /// Transitivity fails: `aRb` and `bRc` but not `aRc` (elements may coincide, e.g. `(a,b,a)`).
    BrokenChain {
        /// Start of the chain.
        a: usize,
        /// Middle of the chain.
        b: usize,
        /// End of the chain, `aRc` fails.
        c: usize,
    },
    /// Antisymmetry fails: `a ≠ b`, `aRb` and `bRa`.
    TwoWay {
        /// First element.
        a: usize,
        /// Second element, different from `a`.
        b: usize,
    },
}

/// Result of checking one property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The property holds. `vacuous` is true when the hypothesis of its defining implication never
    /// fires: reflexive with `n = 0`; symmetric with `R = ∅`; transitive with no `aRb ∧ bRc`;
    /// antisymmetric with no `a, b` (`a = b` allowed) satisfying `aRb ∧ bRa`, i.e. no loops and no
    /// two-way pairs (the 3-cycle of Notes §3.1, Example 3.1.0.8, p. 66, C19).
    Holds {
        /// Whether the property holds only because its hypothesis is never satisfied.
        vacuous: bool,
    },
    /// The property fails; carries the lexicographically smallest counterexample.
    Fails(Witness),
}

/// Checks one property of Notes §3.1, Definition 3.1.0.5 (p. 65). A failure carries the
/// lexicographically smallest witness (by `(a)`, `(a,b)` or `(a,b,c)`).
pub fn check(r: &Relation, p: Property) -> Verdict {
    let n = r.n();
    match p {
        Property::Reflexive => {
            for a in 0..n {
                if !r.contains(a, a) {
                    return Verdict::Fails(Witness::MissingLoop { a });
                }
            }
            Verdict::Holds { vacuous: n == 0 }
        }
        Property::Symmetric => {
            let mut fired = false;
            for a in 0..n {
                for b in 0..n {
                    if r.contains(a, b) {
                        fired = true;
                        if !r.contains(b, a) {
                            return Verdict::Fails(Witness::OneWay { a, b });
                        }
                    }
                }
            }
            Verdict::Holds { vacuous: !fired }
        }
        Property::Transitive => {
            let mut fired = false;
            for a in 0..n {
                for b in 0..n {
                    if !r.contains(a, b) {
                        continue;
                    }
                    for c in 0..n {
                        if r.contains(b, c) {
                            fired = true;
                            if !r.contains(a, c) {
                                return Verdict::Fails(Witness::BrokenChain { a, b, c });
                            }
                        }
                    }
                }
            }
            Verdict::Holds { vacuous: !fired }
        }
        Property::Antisymmetric => {
            let mut fired = false;
            for a in 0..n {
                for b in 0..n {
                    if r.contains(a, b) && r.contains(b, a) {
                        fired = true;
                        if a != b {
                            return Verdict::Fails(Witness::TwoWay { a, b });
                        }
                    }
                }
            }
            Verdict::Holds { vacuous: !fired }
        }
    }
}

/// Checks all four properties, in the order of [`PROPERTIES`] (Notes §3.1, Definition 3.1.0.5, p. 65).
pub fn check_all(r: &Relation) -> [(Property, Verdict); 4] {
    [
        (PROPERTIES[0], check(r, PROPERTIES[0])),
        (PROPERTIES[1], check(r, PROPERTIES[1])),
        (PROPERTIES[2], check(r, PROPERTIES[2])),
        (PROPERTIES[3], check(r, PROPERTIES[3])),
    ]
}

fn holds(r: &Relation, p: Property) -> bool {
    matches!(check(r, p), Verdict::Holds { .. })
}

/// Equivalence relation: reflexive, symmetric and transitive (Notes §3.2, Definition 3.2.0.1, p. 68).
pub fn is_equivalence(r: &Relation) -> bool {
    holds(r, Property::Reflexive) && holds(r, Property::Symmetric) && holds(r, Property::Transitive)
}

/// Partial order: reflexive, antisymmetric and transitive (Notes §3.1, unnumbered definition, p. 66).
pub fn is_partial_order(r: &Relation) -> bool {
    holds(r, Property::Reflexive)
        && holds(r, Property::Antisymmetric)
        && holds(r, Property::Transitive)
}

/// Grades a (student's) witness: true exactly when `w` really is a counterexample in `r`
/// (Notes §3.1, p. 66). Indices out of range give false; `BrokenChain` elements may repeat
/// (e.g. `(a,b,a)`); `TwoWay` needs `a ≠ b`.
pub fn is_witness(r: &Relation, w: &Witness) -> bool {
    match *w {
        Witness::MissingLoop { a } => a < r.n() && !r.contains(a, a),
        Witness::OneWay { a, b } => r.contains(a, b) && !r.contains(b, a),
        Witness::BrokenChain { a, b, c } => {
            r.contains(a, b) && r.contains(b, c) && !r.contains(a, c)
        }
        Witness::TwoWay { a, b } => a != b && r.contains(a, b) && r.contains(b, a),
    }
}

/// Smallest reflexive relation containing `r`: adds every loop `(a,a)`. Extra, not in the notes (C5).
pub fn reflexive_closure(r: &Relation) -> Relation {
    let mut out = r.clone();
    for a in 0..r.n() {
        out.set(a, a, true);
    }
    out
}

/// Smallest symmetric relation containing `r`: adds `(b,a)` for every `(a,b)`. Extra, not in the notes (C5).
pub fn symmetric_closure(r: &Relation) -> Relation {
    r.union(&r.inverse())
}

/// Smallest transitive relation containing `r` (Warshall's algorithm). Extra, not in the notes (C5).
pub fn transitive_closure(r: &Relation) -> Relation {
    let mut out = r.clone();
    let n = r.n();
    for k in 0..n {
        for i in 0..n {
            if out.contains(i, k) {
                for j in 0..n {
                    if out.contains(k, j) {
                        out.set(i, j, true);
                    }
                }
            }
        }
    }
    out
}

/// Smallest equivalence relation containing `r`: transitive closure of the symmetric closure of the
/// reflexive closure. Extra, not in the notes (C5).
pub fn equivalence_closure(r: &Relation) -> Relation {
    transitive_closure(&symmetric_closure(&reflexive_closure(r)))
}

/// The pairs in `after` that are not in `before`, lexicographically (what a repair added); the
/// relations may have different sizes.
pub fn added_pairs(before: &Relation, after: &Relation) -> Vec<(usize, usize)> {
    after
        .pairs()
        .into_iter()
        .filter(|&(a, b)| !before.contains(a, b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::relation::MAX_N;
    use super::*;

    fn rel(n: usize, p: &[(usize, usize)]) -> Relation {
        Relation::from_pairs(n, p).unwrap()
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

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    // ---------- naive definitions ----------
    fn naive(r: &Relation, p: Property) -> Verdict {
        let n = r.n();
        let c = |a, b| r.contains(a, b);
        let mut fired = false;
        match p {
            Property::Reflexive => {
                for a in 0..n {
                    if !c(a, a) {
                        return Verdict::Fails(Witness::MissingLoop { a });
                    }
                }
                return Verdict::Holds { vacuous: n == 0 };
            }
            Property::Symmetric => {
                for a in 0..n {
                    for b in 0..n {
                        if c(a, b) {
                            fired = true;
                            if !c(b, a) {
                                return Verdict::Fails(Witness::OneWay { a, b });
                            }
                        }
                    }
                }
            }
            Property::Transitive => {
                for a in 0..n {
                    for b in 0..n {
                        for d in 0..n {
                            if c(a, b) && c(b, d) {
                                fired = true;
                                if !c(a, d) {
                                    return Verdict::Fails(Witness::BrokenChain { a, b, c: d });
                                }
                            }
                        }
                    }
                }
            }
            Property::Antisymmetric => {
                for a in 0..n {
                    for b in 0..n {
                        if c(a, b) && c(b, a) {
                            fired = true;
                            if a != b {
                                return Verdict::Fails(Witness::TwoWay { a, b });
                            }
                        }
                    }
                }
            }
        }
        Verdict::Holds { vacuous: !fired }
    }

    fn def_witness(r: &Relation, w: &Witness) -> bool {
        let n = r.n();
        let c = |a: usize, b: usize| a < n && b < n && r.contains(a, b);
        match *w {
            Witness::MissingLoop { a } => a < n && !c(a, a),
            Witness::OneWay { a, b } => c(a, b) && !c(b, a),
            Witness::BrokenChain { a, b, c: d } => c(a, b) && c(b, d) && !c(a, d),
            Witness::TwoWay { a, b } => a != b && c(a, b) && c(b, a),
        }
    }

    fn check_everything(r: &Relation, all_tuples: bool) {
        let n = r.n();
        for p in PROPERTIES {
            let v = check(r, p);
            assert_eq!(v, naive(r, p), "{p:?} on {:?}", r.pairs());
            if let Verdict::Fails(w) = v {
                assert!(is_witness(r, &w), "{w:?} on {:?}", r.pairs());
            }
        }
        let all = check_all(r);
        for (i, p) in PROPERTIES.iter().enumerate() {
            assert_eq!(all[i], (*p, check(r, *p)));
        }
        let top = if all_tuples { n + 2 } else { n };
        for a in 0..top {
            assert_eq!(
                is_witness(r, &Witness::MissingLoop { a }),
                def_witness(r, &Witness::MissingLoop { a })
            );
            for b in 0..top {
                assert_eq!(
                    is_witness(r, &Witness::OneWay { a, b }),
                    def_witness(r, &Witness::OneWay { a, b })
                );
                assert_eq!(
                    is_witness(r, &Witness::TwoWay { a, b }),
                    def_witness(r, &Witness::TwoWay { a, b })
                );
                for c in 0..top {
                    let w = Witness::BrokenChain { a, b, c };
                    assert_eq!(is_witness(r, &w), def_witness(r, &w));
                }
            }
        }
        let refl = holds(r, Property::Reflexive);
        let sym = holds(r, Property::Symmetric);
        let tr = holds(r, Property::Transitive);
        let anti = holds(r, Property::Antisymmetric);
        assert_eq!(is_equivalence(r), refl && sym && tr);
        assert_eq!(is_partial_order(r), refl && anti && tr);
    }

    // ---------- edge cases ----------
    #[test]
    fn n_zero() {
        let r = Relation::empty(0).unwrap();
        for p in PROPERTIES {
            assert_eq!(check(&r, p), Verdict::Holds { vacuous: true }, "{p:?}");
        }
        assert!(is_equivalence(&r) && is_partial_order(&r));
        assert_eq!(Relation::full(0).unwrap(), r);
        assert_eq!(transitive_closure(&r), r);
        assert_eq!(equivalence_closure(&r), r);
        assert!(added_pairs(&r, &r).is_empty());
        assert!(!is_witness(&r, &Witness::MissingLoop { a: 0 }));
    }

    #[test]
    fn n_one() {
        let e = Relation::empty(1).unwrap();
        assert_eq!(
            check(&e, Property::Reflexive),
            Verdict::Fails(Witness::MissingLoop { a: 0 })
        );
        assert_eq!(
            check(&e, Property::Symmetric),
            Verdict::Holds { vacuous: true }
        );
        assert_eq!(
            check(&e, Property::Transitive),
            Verdict::Holds { vacuous: true }
        );
        assert_eq!(
            check(&e, Property::Antisymmetric),
            Verdict::Holds { vacuous: true }
        );
        assert!(!is_equivalence(&e) && !is_partial_order(&e));
        let f = Relation::full(1).unwrap();
        assert_eq!(
            check(&f, Property::Reflexive),
            Verdict::Holds { vacuous: false }
        );
        assert_eq!(
            check(&f, Property::Symmetric),
            Verdict::Holds { vacuous: false }
        );
        assert_eq!(
            check(&f, Property::Transitive),
            Verdict::Holds { vacuous: false }
        );
        assert_eq!(
            check(&f, Property::Antisymmetric),
            Verdict::Holds { vacuous: false }
        );
        assert!(is_equivalence(&f) && is_partial_order(&f));
    }

    #[test]
    fn empty_relation_larger_n() {
        for n in 2..=MAX_N {
            let e = Relation::empty(n).unwrap();
            assert_eq!(
                check(&e, Property::Reflexive),
                Verdict::Fails(Witness::MissingLoop { a: 0 })
            );
            for p in [
                Property::Symmetric,
                Property::Transitive,
                Property::Antisymmetric,
            ] {
                assert_eq!(check(&e, p), Verdict::Holds { vacuous: true });
            }
            assert!(!is_equivalence(&e) && !is_partial_order(&e));
        }
    }

    #[test]
    fn full_relation() {
        for n in 2..=MAX_N {
            let f = Relation::full(n).unwrap();
            assert_eq!(
                check(&f, Property::Reflexive),
                Verdict::Holds { vacuous: false }
            );
            assert_eq!(
                check(&f, Property::Symmetric),
                Verdict::Holds { vacuous: false }
            );
            assert_eq!(
                check(&f, Property::Transitive),
                Verdict::Holds { vacuous: false }
            );
            assert_eq!(
                check(&f, Property::Antisymmetric),
                Verdict::Fails(Witness::TwoWay { a: 0, b: 1 })
            );
            assert!(is_equivalence(&f));
            assert!(!is_partial_order(&f));
        }
    }

    #[test]
    fn identity_is_both() {
        let i = Relation::identity(5).unwrap();
        assert!(is_equivalence(&i) && is_partial_order(&i));
        assert_eq!(
            check(&i, Property::Antisymmetric),
            Verdict::Holds { vacuous: false }
        );
    }

    #[test]
    fn rock_paper_scissors_cycle() {
        // Notes §3.1, Example 3.1.0.8 (p. 66), C19: only antisymmetric holds, vacuously.
        let r = rel(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(
            check(&r, Property::Reflexive),
            Verdict::Fails(Witness::MissingLoop { a: 0 })
        );
        assert_eq!(
            check(&r, Property::Symmetric),
            Verdict::Fails(Witness::OneWay { a: 0, b: 1 })
        );
        assert_eq!(
            check(&r, Property::Transitive),
            Verdict::Fails(Witness::BrokenChain { a: 0, b: 1, c: 2 })
        );
        assert_eq!(
            check(&r, Property::Antisymmetric),
            Verdict::Holds { vacuous: true }
        );
        assert!(!is_equivalence(&r) && !is_partial_order(&r));
        let holding: Vec<_> = check_all(&r)
            .iter()
            .filter(|(_, v)| matches!(v, Verdict::Holds { .. }))
            .map(|(p, _)| *p)
            .collect();
        assert_eq!(holding, vec![Property::Antisymmetric]);
    }

    #[test]
    fn antisymmetric_with_loops_is_not_vacuous() {
        let r = rel(3, &[(0, 0), (0, 1)]);
        assert_eq!(
            check(&r, Property::Antisymmetric),
            Verdict::Holds { vacuous: false }
        );
        // transitive vacuity: only (0,1) with nothing leaving 1
        let s = rel(3, &[(0, 1)]);
        assert_eq!(
            check(&s, Property::Transitive),
            Verdict::Holds { vacuous: true }
        );
        // a loop alone fires transitivity: (0,0),(0,0)
        assert_eq!(
            check(&rel(1, &[(0, 0)]), Property::Transitive),
            Verdict::Holds { vacuous: false }
        );
    }

    #[test]
    fn order_of_properties_is_c3() {
        assert_eq!(
            PROPERTIES,
            [
                Property::Reflexive,
                Property::Symmetric,
                Property::Transitive,
                Property::Antisymmetric
            ]
        );
        let all = check_all(&Relation::empty(2).unwrap());
        for i in 0..4 {
            assert_eq!(all[i].0, PROPERTIES[i]);
        }
    }

    #[test]
    fn witness_is_lexicographically_smallest() {
        let r = rel(4, &[(2, 3), (1, 0), (3, 3)]);
        assert_eq!(
            check(&r, Property::Symmetric),
            Verdict::Fails(Witness::OneWay { a: 1, b: 0 })
        );
        assert_eq!(
            check(&r, Property::Reflexive),
            Verdict::Fails(Witness::MissingLoop { a: 0 })
        );
        let s = rel(4, &[(0, 0), (1, 1), (3, 3), (2, 3), (3, 2), (0, 1), (1, 0)]);
        assert_eq!(
            check(&s, Property::Antisymmetric),
            Verdict::Fails(Witness::TwoWay { a: 0, b: 1 })
        );
    }

    #[test]
    fn is_witness_semantics() {
        let r = rel(3, &[(0, 1), (1, 0), (1, 2)]);
        assert!(is_witness(&r, &Witness::BrokenChain { a: 1, b: 0, c: 1 }));
        assert!(is_witness(&r, &Witness::BrokenChain { a: 0, b: 1, c: 0 }));
        assert!(!is_witness(&r, &Witness::BrokenChain { a: 0, b: 1, c: 1 })); // 1R1 not needed: 0R1 holds
        assert!(!is_witness(&r, &Witness::BrokenChain { a: 0, b: 2, c: 2 })); // 0R2 fails but chain 0R2 absent
        assert!(is_witness(&r, &Witness::TwoWay { a: 0, b: 1 }));
        assert!(!is_witness(&r, &Witness::TwoWay { a: 1, b: 1 }));
        assert!(!is_witness(&r, &Witness::TwoWay { a: 1, b: 2 }));
        assert!(is_witness(&r, &Witness::OneWay { a: 1, b: 2 }));
        assert!(!is_witness(&r, &Witness::OneWay { a: 0, b: 1 }));
        assert!(is_witness(&r, &Witness::MissingLoop { a: 2 }));
        let l = rel(2, &[(0, 0)]);
        assert!(
            !is_witness(&l, &Witness::TwoWay { a: 0, b: 0 }),
            "a = b is never a TwoWay witness"
        );
        assert!(!is_witness(&l, &Witness::MissingLoop { a: 0 }));
    }

    #[test]
    fn out_of_range_never_panics() {
        let r = rel(3, &[(0, 1)]);
        let big = usize::MAX;
        for &x in &[3usize, 4, 100, big] {
            assert!(!is_witness(&r, &Witness::MissingLoop { a: x }));
            assert!(!is_witness(&r, &Witness::OneWay { a: x, b: 0 }));
            assert!(!is_witness(&r, &Witness::OneWay { a: 0, b: x }));
            assert!(!is_witness(&r, &Witness::BrokenChain { a: x, b: x, c: x }));
            assert!(!is_witness(&r, &Witness::BrokenChain { a: 0, b: 1, c: x }));
            assert!(!is_witness(&r, &Witness::TwoWay { a: x, b: x - 1 }));
        }
    }

    // ---------- brute force ----------
    #[test]
    fn brute_force_all_relations_up_to_3() {
        for n in 0..=3usize {
            for bits in 0..(1u64 << (n * n)) {
                check_everything(&from_bits(n, bits), true);
            }
        }
    }

    #[test]
    fn brute_force_random_4_to_6() {
        let mut rng = Rng(0x9E3779B97F4A7C15);
        for i in 0..2000 {
            let n = 4 + i % 3;
            let (a, b) = (rng.next(), rng.next());
            let mut bits = match i % 4 {
                0 => a,
                1 => a & b,
                2 => a | b,
                _ => a & b & rng.next(),
            };
            let mut r = Relation::empty(n).unwrap();
            for x in 0..n {
                for y in 0..n {
                    if bits & 1 == 1 {
                        r.set(x, y, true);
                    }
                    bits = bits.rotate_right(1);
                }
            }
            // make a share of them reflexive or symmetric or transitive so "holds" branches are hit
            match (i / 4) % 4 {
                1 => r = reflexive_closure(&r),
                2 => r = symmetric_closure(&r),
                3 => r = transitive_closure(&r),
                _ => {}
            }
            check_everything(&r, i % 5 == 0);
        }
    }

    #[test]
    fn counts_up_to_4() {
        let refl = [1u64, 1, 4, 64, 4096];
        let sym = [1u64, 2, 8, 64, 1024];
        let trans = [1u64, 2, 13, 171, 3994];
        let po = [1u64, 1, 3, 19, 219];
        let eq = [1u64, 1, 2, 5, 15];
        for n in 0..=4usize {
            let (mut cr, mut cs, mut ct, mut ca, mut cp, mut ce) =
                (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
            for bits in 0..(1u64 << (n * n)) {
                let r = from_bits(n, bits);
                cr += holds(&r, Property::Reflexive) as u64;
                cs += holds(&r, Property::Symmetric) as u64;
                ct += holds(&r, Property::Transitive) as u64;
                ca += holds(&r, Property::Antisymmetric) as u64;
                cp += is_partial_order(&r) as u64;
                ce += is_equivalence(&r) as u64;
            }
            assert_eq!(cr, 1u64 << (n * n - n), "reflexive n={n}");
            assert_eq!(cr, refl[n]);
            assert_eq!(cs, 1u64 << (n * (n + 1) / 2), "symmetric n={n}");
            assert_eq!(cs, sym[n]);
            assert_eq!(
                ca,
                (1u64 << n) * 3u64.pow((n * (n.saturating_sub(1)) / 2) as u32),
                "antisymmetric n={n}"
            );
            assert_eq!(ct, trans[n], "transitive n={n}");
            assert_eq!(cp, po[n], "partial orders n={n}");
            assert_eq!(ce, eq[n], "equivalences n={n}");
        }
    }

    #[test]
    fn closure_minimality_up_to_3() {
        type Closure = fn(&Relation) -> Relation;
        let kinds: [(Closure, fn(&Relation) -> bool); 4] = [
            (reflexive_closure, |r| holds(r, Property::Reflexive)),
            (symmetric_closure, |r| holds(r, Property::Symmetric)),
            (transitive_closure, |r| holds(r, Property::Transitive)),
            (equivalence_closure, is_equivalence),
        ];
        for n in 0..=3usize {
            let all: Vec<Relation> = (0..(1u64 << (n * n))).map(|b| from_bits(n, b)).collect();
            for (closure, has) in kinds.iter() {
                let good: Vec<&Relation> = all.iter().filter(|s| has(s)).collect();
                for r in &all {
                    let c = closure(r);
                    assert_eq!(c.n(), n);
                    assert!(r.is_subset(&c), "closure contains R");
                    assert!(has(&c), "closure has the property");
                    assert_eq!(closure(&c), c, "idempotent");
                    for s in &good {
                        if r.is_subset(s) {
                            assert!(
                                c.is_subset(s),
                                "closure of {:?} not minimal vs {:?}",
                                r.pairs(),
                                s.pairs()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn closures_examples() {
        let chain = rel(4, &[(0, 1), (1, 2), (2, 3)]);
        let t = transitive_closure(&chain);
        assert_eq!(
            t.pairs(),
            vec![(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]
        );
        assert_eq!(added_pairs(&chain, &t), vec![(0, 2), (0, 3), (1, 3)]);
        let cyc = rel(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(transitive_closure(&cyc), Relation::full(3).unwrap());
        assert_eq!(
            equivalence_closure(&Relation::empty(3).unwrap()),
            Relation::identity(3).unwrap()
        );
        assert_eq!(equivalence_closure(&chain), Relation::full(4).unwrap());
        assert_eq!(
            reflexive_closure(&Relation::empty(2).unwrap()),
            Relation::identity(2).unwrap()
        );
        assert_eq!(
            symmetric_closure(&rel(2, &[(0, 1)])).pairs(),
            vec![(0, 1), (1, 0)]
        );
        assert_eq!(
            added_pairs(&rel(2, &[(0, 1)]), &rel(3, &[(0, 1), (2, 2)])),
            vec![(2, 2)]
        );
        assert!(added_pairs(&cyc, &cyc).is_empty());
        // MAX_N does not overflow Warshall
        let big = Relation::from_pairs(
            MAX_N,
            &(0..MAX_N - 1).map(|i| (i, i + 1)).collect::<Vec<_>>(),
        )
        .unwrap();
        assert_eq!(transitive_closure(&big).len(), MAX_N * (MAX_N - 1) / 2);
        assert!(is_equivalence(&equivalence_closure(&big)));
    }

    // ================= adversarial tests (independent review) =================
    fn random_rel(rng: &mut Rng, n: usize, density: u64) -> Relation {
        let mut r = Relation::empty(n).unwrap();
        for a in 0..n {
            for b in 0..n {
                if rng.next() % 100 < density {
                    r.set(a, b, true);
                }
            }
        }
        r
    }

    /// Every witness of a failing property, found by plain enumeration; `check` must return the first.
    fn all_witnesses(r: &Relation, p: Property) -> Vec<Witness> {
        let n = r.n();
        let mut out = Vec::new();
        for a in 0..n {
            match p {
                Property::Reflexive => {
                    if !r.contains(a, a) {
                        out.push(Witness::MissingLoop { a });
                    }
                }
                _ => {
                    for b in 0..n {
                        match p {
                            Property::Symmetric => {
                                if r.contains(a, b) && !r.contains(b, a) {
                                    out.push(Witness::OneWay { a, b });
                                }
                            }
                            Property::Antisymmetric => {
                                if a != b && r.contains(a, b) && r.contains(b, a) {
                                    out.push(Witness::TwoWay { a, b });
                                }
                            }
                            _ => {
                                for c in 0..n {
                                    if r.contains(a, b) && r.contains(b, c) && !r.contains(a, c) {
                                        out.push(Witness::BrokenChain { a, b, c });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn adv_witness_is_first_of_all_up_to_max_n() {
        let mut rng = Rng(0xFEED_FACE_0BAD_CAFE);
        for i in 0..1500 {
            let n = i % (MAX_N + 1);
            let dens = [3u64, 10, 30, 60, 90, 99][i % 6];
            let mut r = random_rel(&mut rng, n, dens);
            if i % 7 == 0 {
                r = reflexive_closure(&r);
            }
            if i % 11 == 0 {
                r = transitive_closure(&r);
            }
            for p in PROPERTIES {
                let all = all_witnesses(&r, p);
                match check(&r, p) {
                    Verdict::Fails(w) => {
                        assert_eq!(Some(&w), all.first(), "{p:?} n={n} {:?}", r.pairs());
                        for w2 in &all {
                            assert!(is_witness(&r, w2));
                        }
                    }
                    Verdict::Holds { .. } => assert!(all.is_empty(), "{p:?} n={n}"),
                }
                assert_eq!(check(&r, p), naive(&r, p));
            }
        }
    }

    #[test]
    fn adv_max_n_special_relations() {
        let n = MAX_N;
        let e = Relation::empty(n).unwrap();
        let id = Relation::identity(n).unwrap();
        let f = Relation::full(n).unwrap();
        assert_eq!(
            check(&id, Property::Transitive),
            Verdict::Holds { vacuous: false }
        );
        assert_eq!(
            check(&id, Property::Antisymmetric),
            Verdict::Holds { vacuous: false }
        );
        assert_eq!(
            check(&e, Property::Reflexive),
            Verdict::Fails(Witness::MissingLoop { a: 0 })
        );
        assert_eq!(
            check(&f, Property::Antisymmetric),
            Verdict::Fails(Witness::TwoWay { a: 0, b: 1 })
        );
        // a single missing loop in the last position is found
        let mut g = f.clone();
        g.set(n - 1, n - 1, false);
        assert_eq!(
            check(&g, Property::Reflexive),
            Verdict::Fails(Witness::MissingLoop { a: n - 1 })
        );
        // a strict chain: only the last link breaks transitivity witness order
        let chain =
            Relation::from_pairs(n, &(0..n - 1).map(|i| (i, i + 1)).collect::<Vec<_>>()).unwrap();
        assert_eq!(
            check(&chain, Property::Transitive),
            Verdict::Fails(Witness::BrokenChain { a: 0, b: 1, c: 2 })
        );
        assert_eq!(
            check(&chain, Property::Antisymmetric),
            Verdict::Holds { vacuous: true }
        );
        // the order <= on 0..n is a partial order, not an equivalence
        let le = Relation::from_pairs(
            n,
            &(0..n)
                .flat_map(|i| (i..n).map(move |j| (i, j)))
                .collect::<Vec<_>>(),
        )
        .unwrap();
        assert!(is_partial_order(&le) && !is_equivalence(&le));
        assert_eq!(le.len(), n * (n + 1) / 2);
        // n = 0 and n = 1 vacuity table in one place
        let z = Relation::empty(0).unwrap();
        assert!(check_all(&z)
            .iter()
            .all(|(_, v)| *v == Verdict::Holds { vacuous: true }));
        let one = Relation::full(1).unwrap();
        assert!(check_all(&one)
            .iter()
            .all(|(_, v)| *v == Verdict::Holds { vacuous: false }));
    }

    #[test]
    fn adv_is_witness_with_wild_indices() {
        let r = rel(3, &[(0, 1), (1, 0), (2, 2)]);
        let wild = [
            0usize,
            1,
            2,
            3,
            4,
            11,
            12,
            13,
            1 << 32,
            usize::MAX - 1,
            usize::MAX,
        ];
        for &a in &wild {
            assert_eq!(
                is_witness(&r, &Witness::MissingLoop { a }),
                def_witness(&r, &Witness::MissingLoop { a })
            );
            for &b in &wild {
                assert_eq!(
                    is_witness(&r, &Witness::OneWay { a, b }),
                    def_witness(&r, &Witness::OneWay { a, b })
                );
                assert_eq!(
                    is_witness(&r, &Witness::TwoWay { a, b }),
                    def_witness(&r, &Witness::TwoWay { a, b })
                );
                for &c in &wild {
                    let w = Witness::BrokenChain { a, b, c };
                    assert_eq!(is_witness(&r, &w), def_witness(&r, &w));
                }
            }
        }
        let z = Relation::empty(0).unwrap();
        for &a in &wild {
            assert!(!is_witness(&z, &Witness::MissingLoop { a }));
            assert!(!is_witness(&z, &Witness::OneWay { a, b: a }));
            assert!(!is_witness(&z, &Witness::TwoWay { a, b: a }));
            assert!(!is_witness(&z, &Witness::BrokenChain { a, b: a, c: a }));
        }
    }

    /// Transitive closure against repeated squaring-style brute force (path of any length).
    fn naive_transitive_closure(r: &Relation) -> Relation {
        let n = r.n();
        let mut out = r.clone();
        loop {
            let mut changed = false;
            for a in 0..n {
                for b in 0..n {
                    for c in 0..n {
                        if out.contains(a, b) && out.contains(b, c) && !out.contains(a, c) {
                            out.set(a, c, true);
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                return out;
            }
        }
    }

    #[test]
    fn adv_closures_vs_naive_up_to_max_n() {
        let mut rng = Rng(0x7777_1234_ABCD_9999);
        for i in 0..600 {
            let n = i % (MAX_N + 1);
            let r = random_rel(&mut rng, n, [2u64, 6, 15, 40][i % 4]);
            let t = transitive_closure(&r);
            assert_eq!(t, naive_transitive_closure(&r));
            assert!(holds(&t, Property::Transitive) && r.is_subset(&t));
            let eq = equivalence_closure(&r);
            assert!(is_equivalence(&eq) && r.is_subset(&eq) && eq.n() == n);
            // equivalence closure = connectivity: x ~ y iff reachable in the undirected graph
            let und = naive_transitive_closure(&reflexive_closure(&symmetric_closure(&r)));
            assert_eq!(eq, und);
            // added_pairs: exactly the difference, lexicographic, and empty when nothing is added
            let added = added_pairs(&r, &eq);
            assert_eq!(added.len(), eq.len() - r.len());
            assert!(added.windows(2).all(|w| w[0] < w[1]));
            assert!(added
                .iter()
                .all(|&(a, b)| eq.contains(a, b) && !r.contains(a, b)));
            assert!(added_pairs(&eq, &eq).is_empty());
            assert!(added_pairs(&eq, &r).len() == 0);
        }
    }

    #[test]
    fn adv_added_pairs_mixed_sizes() {
        let small = Relation::empty(0).unwrap();
        let big = Relation::full(MAX_N).unwrap();
        assert_eq!(added_pairs(&small, &big).len(), MAX_N * MAX_N);
        assert!(added_pairs(&big, &small).is_empty());
        assert!(added_pairs(&small, &small).is_empty());
    }
}
