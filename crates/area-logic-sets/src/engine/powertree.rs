//! The power-set decision tree (Notes §2.1, Definition 2.1.0.10 and Proposition 2.1.0.11).
//!
//! A subset of `S = {x_1, …, x_n}` is fixed by deciding, element by element, "in" or "out". The
//! tree has one level per element and `2^n` leaves, one per subset. Elements are taken in the
//! canonical order of [`SetVal`]; the left branch is "in", so the leaves read left to right as
//! binary counting with "in" first (all-in first, `∅` last).

use super::error::ParseError;
use super::roster::{parse_roster, power_set_list, RosterError, SetVal};
use std::fmt;

/// Most elements the lab draws (2^5 = 32 leaves).
pub const MAX_TREE_BASE: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeError {
    /// The value is not a set.
    NotASet,
    /// More than [`MAX_TREE_BASE`] distinct elements.
    TooManyElements { n: usize, max: usize },
}

impl fmt::Display for TreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TreeError::NotASet => write!(f, "Write a set: put the elements in braces, like {{1, 2}}."),
            TreeError::TooManyElements { n, max } => write!(
                f,
                "That set has {n} distinct elements, so its power set has {} subsets. The tree is drawn for at most {max} elements ({} subsets); remove {} element(s) and try again.",
                if *n < 128 {
                    format!("2^{n} = {}", 1u128 << *n)
                } else {
                    format!("2^{n}")
                },
                1u64 << max,
                n - max
            ),
        }
    }
}

impl std::error::Error for TreeError {}

/// Why typed text could not be turned into a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputError {
    /// The roster text is malformed (carries the span to underline).
    Parse(ParseError),
    /// The roster is fine but cannot be drawn.
    Tree(TreeError),
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::Parse(e) => write!(f, "{e}"),
            InputError::Tree(e) => write!(f, "{e}"),
        }
    }
}

/// One leaf: the decisions made and the resulting subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    /// `flags[i]` is true when the i-th element is in.
    pub flags: Vec<bool>,
    pub subset: SetVal,
}

impl Leaf {
    /// `"101"`: 1 = in, 0 = out (empty for the one leaf of the empty set).
    pub fn code(&self) -> String {
        self.flags
            .iter()
            .map(|&f| if f { '1' } else { '0' })
            .collect()
    }

    /// `"in, out, in"`.
    pub fn in_out(&self) -> String {
        self.flags
            .iter()
            .map(|&f| if f { "in" } else { "out" })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerTree {
    pub set: SetVal,
    /// The distinct elements in canonical order (the tree's levels, top to bottom).
    pub elements: Vec<SetVal>,
    /// The `2^n` leaves, left to right.
    pub leaves: Vec<Leaf>,
}

impl PowerTree {
    /// Number of elements `n = |S|`.
    pub fn n(&self) -> usize {
        self.elements.len()
    }

    /// `|𝒫(S)| = 2^n`, also the number of leaves.
    pub fn count(&self) -> usize {
        self.leaves.len()
    }

    /// Number of nodes of the whole tree, `2^(n+1) − 1`.
    pub fn node_count(&self) -> usize {
        2 * self.leaves.len() - 1
    }

    /// The power set itself as a set of sets.
    pub fn power_set(&self) -> SetVal {
        SetVal::set(self.leaves.iter().map(|l| l.subset.clone()))
    }

    /// The decisions on the way to leaf `k`: each element with in/out (empty if `k` is out of range).
    pub fn path(&self, k: usize) -> Vec<(&SetVal, bool)> {
        match self.leaves.get(k) {
            Some(l) => self.elements.iter().zip(l.flags.iter().copied()).collect(),
            None => Vec::new(),
        }
    }
}

/// The tree of a set (≤ [`MAX_TREE_BASE`] distinct elements).
pub fn build(s: &SetVal) -> Result<PowerTree, TreeError> {
    let n = s.card().ok_or(TreeError::NotASet)?;
    if n > MAX_TREE_BASE {
        return Err(TreeError::TooManyElements {
            n,
            max: MAX_TREE_BASE,
        });
    }
    let list = power_set_list(s).map_err(|e| match e {
        RosterError::NotASet => TreeError::NotASet,
        RosterError::TooLarge { size, .. } => TreeError::TooManyElements {
            n: size,
            max: MAX_TREE_BASE,
        },
    })?;
    Ok(PowerTree {
        set: s.clone(),
        elements: s.elements().into_iter().cloned().collect(),
        leaves: list
            .into_iter()
            .map(|(flags, subset)| Leaf { flags, subset })
            .collect(),
    })
}

/// Roster text to tree; never panics.
pub fn read(text: &str) -> Result<PowerTree, InputError> {
    let s = parse_roster(text).map_err(InputError::Parse)?;
    build(&s).map_err(InputError::Tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::rng::Rng;
    use std::collections::BTreeSet;

    fn t(s: &str) -> PowerTree {
        read(s).unwrap()
    }

    #[test]
    fn acceptance_empty_and_its_singleton() {
        let tree = t("{∅, {∅}}");
        assert_eq!(tree.n(), 2);
        assert_eq!(tree.count(), 4);
        let texts: Vec<String> = tree.leaves.iter().map(|l| l.subset.to_text()).collect();
        assert_eq!(texts, ["{∅, {∅}}", "{∅}", "{{∅}}", "∅"]);
        assert_eq!(tree.leaves[2].code(), "01");
        assert_eq!(tree.leaves[2].in_out(), "out, in");
        assert_eq!(tree.leaves[2].subset.to_tex(), r"\{\{\varnothing\}\}");
        assert_eq!(tree.node_count(), 7);
    }

    #[test]
    fn six_elements_refused_politely() {
        match read("{1, 2, 3, 4, 5, 6}") {
            Err(InputError::Tree(TreeError::TooManyElements { n: 6, max: 5 })) => {}
            other => panic!("{other:?}"),
        }
        let msg = read("{1, 2, 3, 4, 5, 6, 7}").unwrap_err().to_string();
        assert!(
            msg.contains("7 distinct elements") && msg.contains("128"),
            "{msg}"
        );
        // repeats collapse: six typed items, five distinct elements
        assert_eq!(t("{1, 2, 3, 4, 5, 5}").count(), 32);
        assert!(read("{1, 2, 3, 4, 5}").is_ok());
    }

    #[test]
    fn small_and_degenerate() {
        let e = t("{}");
        assert_eq!((e.n(), e.count(), e.node_count()), (0, 1, 1));
        assert_eq!(e.leaves[0].code(), "");
        assert_eq!(e.leaves[0].subset, SetVal::empty());
        assert!(e.path(0).is_empty() && e.path(9).is_empty());
        assert_eq!(t("∅").count(), 1);
        assert_eq!(t("{7}").count(), 2);
        assert_eq!(t("{a, a, {a}}").n(), 2);
        assert!(matches!(read("{1,"), Err(InputError::Parse(_))));
        assert!(matches!(read("5"), Err(InputError::Parse(_))));
        assert!(matches!(read(""), Err(InputError::Parse(_))));
        assert_eq!(build(&SetVal::Int(3)), Err(TreeError::NotASet));
    }

    /// Independent bitmask enumeration of every subset.
    fn brute(elems: &[SetVal]) -> BTreeSet<SetVal> {
        (0..1usize << elems.len())
            .map(|m| {
                SetVal::set(
                    elems
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| m >> i & 1 == 1)
                        .map(|(_, e)| e.clone()),
                )
            })
            .collect()
    }

    #[test]
    fn matches_brute_force_on_random_sets() {
        let mut rng = Rng::new(7);
        let pool = [
            "1", "-2", "a", "b", "∅", "{∅}", "{a}", "{a, b}", "(1, a)", "{{∅}}",
        ];
        for _ in 0..300 {
            let k = rng.index(8);
            let items: Vec<&str> = (0..k).map(|_| pool[rng.index(pool.len())]).collect();
            let text = format!("{{{}}}", items.join(", "));
            let s = parse_roster(&text).unwrap();
            let n = s.card().unwrap();
            match build(&s) {
                Err(TreeError::TooManyElements { n: m, .. }) => assert!(n > 5 && m == n),
                Err(e) => panic!("{text}: {e:?}"),
                Ok(tree) => {
                    assert!(n <= 5);
                    assert_eq!(tree.count(), 1 << n, "{text}");
                    assert_eq!(tree.node_count(), (1 << (n + 1)) - 1);
                    let elems: Vec<SetVal> = s.elements().into_iter().cloned().collect();
                    assert_eq!(tree.elements, elems);
                    assert_eq!(tree.power_set().elements().len(), 1 << n, "distinct leaves");
                    let want = brute(&elems);
                    let got: BTreeSet<SetVal> =
                        tree.leaves.iter().map(|l| l.subset.clone()).collect();
                    assert_eq!(got, want, "{text}");
                    for (k, l) in tree.leaves.iter().enumerate() {
                        assert!(l.subset.is_subset(&s));
                        // leaf k reads as binary counting, "in" = 0 bit: k = sum of out-flags
                        let idx = l.flags.iter().fold(0usize, |a, &f| a * 2 + usize::from(!f));
                        assert_eq!(idx, k);
                        assert_eq!(
                            l.subset.card(),
                            Some(l.flags.iter().filter(|f| **f).count())
                        );
                        assert_eq!(l.code().len(), n);
                        assert_eq!(tree.path(k).len(), n);
                    }
                    // first leaf is S itself, last is ∅
                    assert_eq!(tree.leaves[0].subset, s);
                    assert_eq!(tree.leaves[tree.count() - 1].subset, SetVal::empty());
                }
            }
        }
    }

    #[test]
    fn junk_never_panics() {
        for junk in [
            "",
            " ",
            "}",
            "{{{{{{{{",
            "{1 2}",
            "{😀}",
            "{99999999999999999999}",
            "{a,,b}",
            "∅∅",
        ] {
            let _ = read(junk);
        }
        let long = format!("{{{}}}", "1,".repeat(400));
        assert!(matches!(read(&long), Err(InputError::Parse(_))));
    }
}
