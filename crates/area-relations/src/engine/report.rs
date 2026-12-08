//! Plain-text report on a relation for the relation editor: one row per property of Notes §3.1,
//! Definition 3.1.0.5 (p. 65) in the order of C3, plus the partial-order row (p. 66), and helpers
//! that keep the grid and the set-of-pairs text field in sync (Remark 3.1.0.2, p. 64).
//!
//! Elements are shown 1-based (`1..n`). Nothing here panics on any input.

use super::partition::{class_of, classes};
use super::properties::{check, is_partial_order, Property, Verdict, Witness, PROPERTIES};
use super::relation::{EngineError, Labels, Relation};

/// One verdict row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Test-id suffix: `reflexive`, `symmetric`, `transitive`, `antisymmetric`, `partial-order`.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// `"yes"`, `"vacuous"` or `"no"` (the `data-verdict` attribute).
    pub verdict: &'static str,
    /// `"yes"`, `"yes (vacuously)"` or `"no"`.
    pub answer: &'static str,
    /// Witness elements, 1-based, comma separated (`""` if none; the `data-witness` attribute).
    pub witness: String,
    /// One sentence saying why.
    pub sentence: String,
}

fn prop_id(p: Property) -> (&'static str, &'static str) {
    match p {
        Property::Reflexive => ("reflexive", "Reflexive"),
        Property::Symmetric => ("symmetric", "Symmetric"),
        Property::Transitive => ("transitive", "Transitive"),
        Property::Antisymmetric => ("antisymmetric", "Antisymmetric"),
    }
}

fn witness_parts(w: &Witness) -> (String, String) {
    match *w {
        Witness::MissingLoop { a } => (
            format!("{}", a + 1),
            format!(
                "{} is not related to itself, so the pair ({0},{0}) is missing.",
                a + 1
            ),
        ),
        Witness::OneWay { a, b } => (
            format!("{},{}", a + 1, b + 1),
            format!(
                "The pair ({},{}) is in R but ({},{}) is not.",
                a + 1,
                b + 1,
                b + 1,
                a + 1
            ),
        ),
        Witness::BrokenChain { a, b, c } => (
            format!("{},{},{}", a + 1, b + 1, c + 1),
            format!(
                "The pairs ({},{}) and ({},{}) are in R but ({},{}) is not.",
                a + 1,
                b + 1,
                b + 1,
                c + 1,
                a + 1,
                c + 1
            ),
        ),
        Witness::TwoWay { a, b } => (
            format!("{},{}", a + 1, b + 1),
            format!(
                "The pairs ({},{}) and ({},{}) are both in R, but {} and {} are different.",
                a + 1,
                b + 1,
                b + 1,
                a + 1,
                a + 1,
                b + 1
            ),
        ),
    }
}

fn holds_sentence(p: Property, vacuous: bool) -> &'static str {
    match (p, vacuous) {
        (Property::Reflexive, false) => "Every element is related to itself.",
        (Property::Reflexive, true) => "There are no elements, so there is nothing to check.",
        (Property::Symmetric, false) => "Whenever aRb holds, bRa holds too.",
        (Property::Symmetric, true) => "R has no pairs, so there is nothing to check.",
        (Property::Transitive, false) => "Whenever aRb and bRc hold, aRc holds too.",
        (Property::Transitive, true) => {
            "No pair aRb is followed by a pair bRc, so there is nothing to check."
        }
        (Property::Antisymmetric, false) => "Whenever aRb and bRa both hold, a = b.",
        (Property::Antisymmetric, true) => {
            "No a, b (equal or not) have both aRb and bRa, so the condition never applies."
        }
    }
}

/// The five rows for `r`: the four properties in the order of C3, then partial order.
pub fn report(r: &Relation) -> Vec<Row> {
    let mut rows: Vec<Row> = PROPERTIES
        .iter()
        .map(|&p| {
            let (id, name) = prop_id(p);
            match check(r, p) {
                Verdict::Holds { vacuous } => Row {
                    id,
                    name,
                    verdict: if vacuous { "vacuous" } else { "yes" },
                    answer: if vacuous { "yes (vacuously)" } else { "yes" },
                    witness: String::new(),
                    sentence: holds_sentence(p, vacuous).to_string(),
                },
                Verdict::Fails(w) => {
                    let (witness, sentence) = witness_parts(&w);
                    Row {
                        id,
                        name,
                        verdict: "no",
                        answer: "no",
                        witness,
                        sentence,
                    }
                }
            }
        })
        .collect();
    // Partial order = reflexive + antisymmetric + transitive (p. 66); the witness is the first
    // failing one among those three.
    let po = if is_partial_order(r) {
        Row {
            id: "partial-order",
            name: "Partial order",
            verdict: "yes",
            answer: "yes",
            witness: String::new(),
            sentence: "R is reflexive, antisymmetric and transitive.".to_string(),
        }
    } else {
        let failing = [
            Property::Reflexive,
            Property::Antisymmetric,
            Property::Transitive,
        ]
        .into_iter()
        .find_map(|p| match check(r, p) {
            Verdict::Fails(w) => Some((p, w)),
            _ => None,
        });
        match failing {
            Some((p, w)) => {
                let (witness, sentence) = witness_parts(&w);
                Row {
                    id: "partial-order",
                    name: "Partial order",
                    verdict: "no",
                    answer: "no",
                    witness,
                    sentence: format!("Not {}: {}", prop_id(p).0, lower_first(&sentence)),
                }
            }
            None => Row {
                id: "partial-order",
                name: "Partial order",
                verdict: "no",
                answer: "no",
                witness: String::new(),
                sentence: "Some required property fails.".to_string(),
            },
        }
    };
    rows.push(po);
    rows
}

/// One class `[x]` of an equivalence relation (Notes §3.2, Definition 3.2.0.4, p. 70), 1-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassRow {
    /// The representative `x` (the smallest member), 1-based.
    pub rep: usize,
    /// The members, 1-based, ascending.
    pub members: Vec<usize>,
    /// `"[1] = {1, 3}"` (element on the left, C11).
    pub text: String,
}

/// What the classes panel shows: the classes of an equivalence relation, or the first failing
/// property (C3 order) with its witness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassesView {
    Classes(Vec<ClassRow>),
    NotEquivalence {
        /// `reflexive`, `symmetric` or `transitive`.
        property: &'static str,
        /// Witness elements, 1-based, comma separated (the `data-witness` attribute).
        witness: String,
        sentence: String,
    },
}

/// The classes `[x]` of `r` when it is an equivalence relation (Definition 3.2.0.1, p. 68),
/// otherwise the first failing property among reflexive, symmetric, transitive and its witness.
pub fn classes_view(r: &Relation) -> ClassesView {
    match classes(r) {
        Ok(p) => ClassesView::Classes(
            p.blocks()
                .iter()
                .filter_map(|b| {
                    let rep = *b.first()?;
                    let members: Vec<usize> = class_of(r, rep).iter().map(|x| x + 1).collect();
                    let list = members
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    Some(ClassRow {
                        rep: rep + 1,
                        text: format!("[{}] = {{{list}}}", rep + 1),
                        members,
                    })
                })
                .collect(),
        ),
        Err(w) => {
            let (witness, sentence) = witness_parts(&w);
            let property = match w {
                Witness::MissingLoop { .. } => "reflexive",
                Witness::OneWay { .. } => "symmetric",
                _ => "transitive",
            };
            ClassesView::NotEquivalence {
                property,
                witness,
                sentence,
            }
        }
    }
}

fn lower_first(s: &str) -> String {
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_alphabetic() => c.to_lowercase().chain(it).collect(),
        _ => s.to_string(),
    }
}

/// The pairs of `r` as text, 1-based: `"(1,1), (1,2)"`; the empty relation is `""`.
pub fn pairs_text(r: &Relation) -> String {
    r.pairs()
        .iter()
        .map(|&(a, b)| format!("({},{})", a + 1, b + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Reads `text` as a relation on `1..n`. The error is a message for the learner.
pub fn relation_from_text(n: usize, text: &str) -> Result<Relation, String> {
    let labels = Labels::numbered(n);
    let pairs = super::relation::parse_pairs(&labels, text).map_err(|e| match e {
        EngineError::Parse(m) => format!(
            "Could not read the pairs ({m}). Write pairs of elements from 1 to {n}, for example (1,2), (2,3)."
        ),
        other => format!("Could not read the pairs ({other})."),
    })?;
    Relation::from_pairs(n, &pairs).map_err(|e| format!("Could not build the relation ({e})."))
}

/// `r` restricted to `1..n` (pairs mentioning a removed element are dropped); `r` itself if `n`
/// is not allowed.
pub fn resized(r: &Relation, n: usize) -> Relation {
    let kept: Vec<(usize, usize)> = r
        .pairs()
        .into_iter()
        .filter(|&(a, b)| a < n && b < n)
        .collect();
    Relation::from_pairs(n, &kept).unwrap_or_else(|_| r.clone())
}

/// The 3-cycle `1R2, 2R3, 3R1` on `max(n, 3)` elements (Notes §3.1, Example 3.1.0.8, p. 66).
pub fn three_cycle(n: usize) -> Result<Relation, EngineError> {
    Relation::from_pairs(n.max(3), &[(0, 1), (1, 2), (2, 0)])
}

#[cfg(test)]
mod tests {
    use super::super::properties::is_equivalence;
    use super::*;

    fn rel(n: usize, p: &[(usize, usize)]) -> Relation {
        Relation::from_pairs(n, p).unwrap()
    }
    fn row<'a>(rows: &'a [Row], id: &str) -> &'a Row {
        rows.iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn plan_acceptance_sequence() {
        let mut r = rel(3, &[(0, 0), (1, 1), (2, 2)]);
        assert_eq!(row(&report(&r), "reflexive").verdict, "yes");
        r.set(0, 1, true);
        let rows = report(&r);
        assert_eq!(row(&rows, "symmetric").verdict, "no");
        assert_eq!(row(&rows, "symmetric").witness, "1,2");
        r.set(1, 0, true);
        assert_eq!(row(&report(&r), "symmetric").verdict, "yes");
        r.set(1, 2, true);
        let rows = report(&r);
        assert_eq!(row(&rows, "transitive").verdict, "no");
        assert_eq!(row(&rows, "transitive").witness, "1,2,3");
    }

    #[test]
    fn empty_and_cycle() {
        let rows = report(&Relation::empty(3).unwrap());
        assert_eq!(row(&rows, "symmetric").verdict, "vacuous");
        assert_eq!(row(&rows, "symmetric").answer, "yes (vacuously)");
        assert_eq!(row(&rows, "reflexive").witness, "1");
        assert_eq!(row(&rows, "partial-order").verdict, "no");
        let rows = report(&three_cycle(3).unwrap());
        assert_eq!(row(&rows, "antisymmetric").verdict, "vacuous");
        assert_eq!(row(&rows, "transitive").witness, "1,2,3");
        assert_eq!(row(&rows, "partial-order").witness, "1");
        let rows = report(&Relation::identity(4).unwrap());
        assert_eq!(row(&rows, "partial-order").verdict, "yes");
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].id, "reflexive");
        assert_eq!(rows[3].id, "antisymmetric");
    }

    #[test]
    fn text_round_trip_and_garbage() {
        let r = three_cycle(4).unwrap();
        assert_eq!(relation_from_text(4, &pairs_text(&r)), Ok(r));
        assert_eq!(pairs_text(&Relation::empty(2).unwrap()), "");
        assert_eq!(relation_from_text(2, ""), Ok(Relation::empty(2).unwrap()));
        for bad in [
            "abc", "(1,", "((1,2))", "(1,2,3)", "(1,9)", "1", "(0,1)", "\u{0}", "💥", ";;;",
        ] {
            let _ = relation_from_text(3, bad);
        }
        assert!(relation_from_text(3, "abc").is_err());
        assert!(relation_from_text(2, "(1,3)").is_err());
        assert_eq!(
            relation_from_text(3, ";;;"),
            Ok(Relation::empty(3).unwrap())
        );
    }

    #[test]
    fn resize_drops_pairs() {
        let r = Relation::full(4).unwrap();
        let s = resized(&r, 2);
        assert_eq!(s, Relation::full(2).unwrap());
        assert_eq!(resized(&s, 4).len(), 4);
        assert_eq!(three_cycle(1).unwrap().n(), 3);
    }

    #[test]
    fn classes_view_lists_classes_or_the_witness() {
        // {1,3} and {2}
        let r = rel(3, &[(0, 0), (1, 1), (2, 2), (0, 2), (2, 0)]);
        match classes_view(&r) {
            ClassesView::Classes(rows) => {
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0].text, "[1] = {1, 3}");
                assert_eq!(rows[1].members, vec![2]);
            }
            other => panic!("{other:?}"),
        }
        let v = classes_view(&Relation::empty(3).unwrap());
        assert!(
            matches!(&v, ClassesView::NotEquivalence { property: "reflexive", witness, .. } if witness == "1")
        );
        let v = classes_view(&rel(2, &[(0, 0), (1, 1), (0, 1)]));
        assert!(
            matches!(&v, ClassesView::NotEquivalence { property: "symmetric", witness, .. } if witness == "1,2")
        );
        let v = classes_view(&rel(
            3,
            &[(0, 0), (1, 1), (2, 2), (0, 1), (1, 0), (1, 2), (2, 1)],
        ));
        assert!(
            matches!(&v, ClassesView::NotEquivalence { property: "transitive", witness, .. } if witness == "1,2,3")
        );
        assert_eq!(
            classes_view(&Relation::empty(0).unwrap()),
            ClassesView::Classes(vec![])
        );
        // every relation on <= 3 elements: classes iff is_equivalence, rows cover 1..=n once
        for n in 0..=3usize {
            for bits in 0u32..(1 << (n * n)) {
                let mut r = Relation::empty(n).unwrap();
                for k in 0..n * n {
                    if bits >> k & 1 == 1 {
                        r.set(k / n, k % n, true);
                    }
                }
                match classes_view(&r) {
                    ClassesView::Classes(rows) => {
                        assert!(is_equivalence(&r));
                        let mut all: Vec<usize> =
                            rows.iter().flat_map(|c| c.members.clone()).collect();
                        all.sort_unstable();
                        assert_eq!(all, (1..=n).collect::<Vec<_>>());
                    }
                    ClassesView::NotEquivalence { .. } => assert!(!is_equivalence(&r)),
                }
            }
        }
    }
}
