//! Set expressions over concrete sets, Venn regions, membership tables and identity checking
//! (Notes §2.2). Set mode of the shared AST: `Const(true)` is the universe U, `Const(false)` is ∅,
//! `Not` is the complement in U (defined only for a subset of U, as in the notes).

use super::eval::eval;
use super::expr::{subformulas, vars, Expr, Mode, Rel};
use super::print::to_tex;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Most distinct sets in an identity check or membership table (2^5 = 32 regions).
pub const MAX_SET_VARS: usize = 5;
/// Deepest expression `eval_set` will walk (the parser never builds anything deeper than 64).
pub const MAX_EVAL_DEPTH: usize = 200;

/// A universe and named sets (single capital letters).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetEnv {
    pub universe: BTreeSet<i64>,
    pub sets: BTreeMap<char, BTreeSet<i64>>,
}

impl SetEnv {
    pub fn new(universe: impl IntoIterator<Item = i64>) -> SetEnv {
        SetEnv {
            universe: universe.into_iter().collect(),
            sets: BTreeMap::new(),
        }
    }

    /// Builder-style: define (or replace) set `name`.
    pub fn with(mut self, name: char, elems: impl IntoIterator<Item = i64>) -> SetEnv {
        self.sets.insert(name, elems.into_iter().collect());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetError {
    /// The expression uses a set the environment does not define.
    UnknownSet(char),
    /// A complement was taken of a set that is not a subset of the universe; `witness` is an
    /// element of the set outside U (the smallest one).
    NotSubsetOfUniverse { set: String, witness: i64 },
    /// Too many distinct sets for a region table.
    TooManyVars { found: usize, max: usize },
    /// Expression nested deeper than `MAX_EVAL_DEPTH`.
    TooDeep,
}

impl fmt::Display for SetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetError::UnknownSet(c) => write!(f, "The set {c} has not been given any elements."),
            SetError::NotSubsetOfUniverse { set, witness } => write!(
                f,
                "A complement needs a set inside the universe, but {set} contains {witness}, which is not in U."
            ),
            SetError::TooManyVars { found, max } => write!(
                f,
                "{found} different sets would need too many regions; at most {max} are supported."
            ),
            SetError::TooDeep => write!(f, "That expression is nested too deeply."),
        }
    }
}

impl std::error::Error for SetError {}

fn fmt_set(s: &BTreeSet<i64>) -> String {
    let inner: Vec<String> = s.iter().take(12).map(|x| x.to_string()).collect();
    if s.len() > 12 {
        format!("{{{}, …}}", inner.join(", "))
    } else {
        format!("{{{}}}", inner.join(", "))
    }
}

/// Value of `e` in `env`: ∩, ∪, `−`, Δ and complement in the universe.
pub fn eval_set(e: &Expr, env: &SetEnv) -> Result<BTreeSet<i64>, SetError> {
    go(e, env, 0)
}

fn go(e: &Expr, env: &SetEnv, depth: usize) -> Result<BTreeSet<i64>, SetError> {
    use super::expr::BinOp;
    if depth > MAX_EVAL_DEPTH {
        return Err(SetError::TooDeep);
    }
    match e {
        Expr::Const(true) => Ok(env.universe.clone()),
        Expr::Const(false) => Ok(BTreeSet::new()),
        Expr::Var(c) => env.sets.get(c).cloned().ok_or(SetError::UnknownSet(*c)),
        Expr::Not(x) => {
            let v = go(x, env, depth + 1)?;
            if let Some(w) = v.iter().find(|a| !env.universe.contains(a)) {
                return Err(SetError::NotSubsetOfUniverse {
                    set: fmt_set(&v),
                    witness: *w,
                });
            }
            Ok(env.universe.difference(&v).copied().collect())
        }
        Expr::Bin(op, a, b) => {
            let x = go(a, env, depth + 1)?;
            let y = go(b, env, depth + 1)?;
            Ok(match op {
                BinOp::And => x.intersection(&y).copied().collect(),
                BinOp::Or => x.union(&y).copied().collect(),
                BinOp::Diff => x.difference(&y).copied().collect(),
                BinOp::SymDiff => x.symmetric_difference(&y).copied().collect(),
                // Not set operators; read as the corresponding statements about elements of U:
                // X ⇒ Y is (U − X) ∪ Y, X ⇔ Y is the set of elements on which they agree.
                BinOp::Implies => env
                    .universe
                    .difference(&x)
                    .chain(y.iter())
                    .copied()
                    .collect(),
                BinOp::Iff => env
                    .universe
                    .iter()
                    .filter(|a| x.contains(a) == y.contains(a))
                    .copied()
                    .collect(),
            })
        }
    }
}

/// Which of the first `n` sets A, B, C (n in 1..=3) the region `mask` lies in: bit 0 = A, bit 1 = B,
/// bit 2 = C. Mask 0 is the part of the universe outside every circle.
fn region_assignment(names: &[char], mask: usize) -> Vec<(char, bool)> {
    names
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, (mask >> i) & 1 == 1))
        .collect()
}

/// Region mask of the `k`-th table row of `n` sets, in truth-table order (first set varies slowest,
/// "in" before "out"): for two sets TT, TF, FT, FF.
fn table_mask(n: usize, k: usize) -> usize {
    (0..n)
        .filter(|i| (k >> (n - 1 - i)) & 1 == 0)
        .fold(0, |m, i| m | (1 << i))
}

/// Is region `mask` part of `e`? Venn indexing: bit i of `mask` says "in the i-th set" (A, B, C, …
/// in alphabetical order of the names given).
fn region_in(e: &Expr, names: &[char], mask: usize) -> bool {
    eval(e, &region_assignment(names, mask))
}

/// Shading of `e` on a Venn diagram of the first `n` sets (A, B for 2; A, B, C for 3): entry `m`
/// says whether region `m` is inside `e`; bit 0 of `m` = in A, bit 1 = in B, bit 2 = in C.
/// Region 0 is the universe outside all circles. Returns an empty vector unless `n` is 1, 2 or 3.
/// Sets other than the first `n` letters are treated as empty.
pub fn venn_regions(e: &Expr, n: usize) -> Vec<bool> {
    if !(1..=3).contains(&n) {
        return Vec::new();
    }
    let names: Vec<char> = ('A'..='C').take(n).collect();
    (0..1usize << n).map(|m| region_in(e, &names, m)).collect()
}

/// Plain-words name of a region mask, e.g. "in A; not in B".
pub fn region_label(names: &[char], mask: usize) -> String {
    let inn: Vec<String> = names
        .iter()
        .enumerate()
        .filter(|(i, _)| (mask >> i) & 1 == 1)
        .map(|(_, c)| c.to_string())
        .collect();
    let out: Vec<String> = names
        .iter()
        .enumerate()
        .filter(|(i, _)| (mask >> i) & 1 == 0)
        .map(|(_, c)| c.to_string())
        .collect();
    match (inn.is_empty(), out.is_empty()) {
        (true, true) => "the universe".to_string(),
        (true, false) => format!("in none of {}", out.join(", ")),
        (false, true) => format!("in all of {}", inn.join(", ")),
        (false, false) => format!("in {}; not in {}", inn.join(", "), out.join(", ")),
    }
}

/// One column of a membership table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemColumn {
    pub expr: Expr,
    /// KaTeX source of the header.
    pub tex: String,
}

/// One row: whether an element lies in each set, then in each column's expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemRow {
    /// Region mask (bit i = in the i-th name of `MembershipTable::names`).
    pub mask: usize,
    /// `(set, element is in it)` for each input set.
    pub inputs: Vec<(char, bool)>,
    /// One per column; true renders ∈, false ∉.
    pub values: Vec<bool>,
}

/// Membership table: "does an element in these sets lie in this expression?" (∈ / ∉ cells).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembershipTable {
    pub names: Vec<char>,
    pub columns: Vec<MemColumn>,
    /// Column index of each requested target expression, in request order.
    pub targets: Vec<usize>,
    /// Rows in truth-table order: all ∈ first, first set varying slowest.
    pub rows: Vec<MemRow>,
}

impl MembershipTable {
    /// Row indices where the target columns do not all agree.
    pub fn differing_rows(&self) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                let mut it = self.targets.iter().map(|t| r.values[*t]);
                match it.next() {
                    Some(first) => it.any(|v| v != first),
                    None => false,
                }
            })
            .map(|(i, _)| i)
            .collect()
    }
}

/// Membership table for `targets` (intermediate subformulas first, then each target's final column
/// last). Sets are the union of the variables, alphabetical, at most `MAX_SET_VARS`. Rows follow
/// truth-table order with ∈ for T (for A, B: ∈∈, ∈∉, ∉∈, ∉∉).
pub fn membership_table(targets: &[Expr]) -> Result<MembershipTable, SetError> {
    let mut names: BTreeSet<char> = BTreeSet::new();
    for t in targets {
        names.extend(vars(t));
    }
    let names: Vec<char> = names.into_iter().collect();
    if names.len() > MAX_SET_VARS {
        return Err(SetError::TooManyVars {
            found: names.len(),
            max: MAX_SET_VARS,
        });
    }
    let mut exprs: Vec<Expr> = Vec::new();
    let mut idx: Vec<usize> = Vec::new();
    for t in targets {
        for s in subformulas(t) {
            if !exprs.contains(&s) {
                exprs.push(s);
            }
        }
        if !exprs.contains(t) {
            exprs.push(t.clone());
        }
        idx.push(exprs.iter().position(|x| x == t).unwrap_or(0));
    }
    let columns: Vec<MemColumn> = exprs
        .into_iter()
        .map(|x| MemColumn {
            tex: to_tex(&x, Mode::Set),
            expr: x,
        })
        .collect();
    let n = names.len();
    let rows = (0..1usize << n)
        .map(|k| {
            let mask = table_mask(n, k);
            let inputs = region_assignment(&names, mask);
            let values = columns.iter().map(|c| eval(&c.expr, &inputs)).collect();
            MemRow {
                mask,
                inputs,
                values,
            }
        })
        .collect();
    Ok(MembershipTable {
        names,
        columns,
        targets: idx,
        rows,
    })
}

/// Result of testing `lhs ⊆ rhs` or `lhs = rhs` for all sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Holds for every choice of sets; `regions` is the number of rows compared.
    Holds {
        regions: usize,
    },
    /// Fails; the first failing region in truth-table row order with a concrete
    /// counterexample.
    Fails {
        /// Sets (alphabetical) the failing region lies in.
        region: Vec<char>,
        /// Mask of the failing region over `names`.
        mask: usize,
        /// Sets compared, alphabetical.
        names: Vec<char>,
        /// U = {1}; element 1 lies in exactly the sets of `region`.
        witness_env: SetEnv,
        /// Is the element 1 in the left side / right side?
        in_lhs: bool,
        in_rhs: bool,
    },
    TooManyVars {
        found: usize,
        max: usize,
    },
}

/// Test `lhs ⊆ rhs` or `lhs = rhs` over all possible sets by checking every region.
pub fn check_relation(lhs: &Expr, rel: Rel, rhs: &Expr) -> Verdict {
    let mut ns: BTreeSet<char> = vars(lhs).into_iter().collect();
    ns.extend(vars(rhs));
    let names: Vec<char> = ns.into_iter().collect();
    if names.len() > MAX_SET_VARS {
        return Verdict::TooManyVars {
            found: names.len(),
            max: MAX_SET_VARS,
        };
    }
    let n = names.len();
    for k in 0..1usize << n {
        let mask = table_mask(n, k);
        let a = region_assignment(&names, mask);
        let l = eval(lhs, &a);
        let r = eval(rhs, &a);
        let bad = match rel {
            Rel::Subset => l && !r,
            Rel::Equal => l != r,
        };
        if bad {
            let region: Vec<char> = a.iter().filter(|(_, b)| *b).map(|(c, _)| *c).collect();
            let mut env = SetEnv::new([1]);
            for (c, b) in &a {
                env.sets.insert(
                    *c,
                    if *b {
                        BTreeSet::from([1])
                    } else {
                        BTreeSet::new()
                    },
                );
            }
            return Verdict::Fails {
                region,
                mask,
                names,
                witness_env: env,
                in_lhs: l,
                in_rhs: r,
            };
        }
    }
    Verdict::Holds { regions: 1 << n }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::{parse, parse_set_relation};

    fn p(s: &str) -> Expr {
        parse(s, Mode::Set).unwrap()
    }
    fn env() -> SetEnv {
        SetEnv::new(1..=6)
            .with('A', [1, 2, 3])
            .with('B', [3, 4])
            .with('C', [])
    }
    fn s(v: &[i64]) -> BTreeSet<i64> {
        v.iter().copied().collect()
    }

    #[test]
    fn basic_operations() {
        let e = env();
        assert_eq!(eval_set(&p("A | B"), &e).unwrap(), s(&[1, 2, 3, 4]));
        assert_eq!(eval_set(&p("A & B"), &e).unwrap(), s(&[3]));
        assert_eq!(eval_set(&p("A - B"), &e).unwrap(), s(&[1, 2]));
        assert_eq!(eval_set(&p("A Δ B"), &e).unwrap(), s(&[1, 2, 4]));
        assert_eq!(eval_set(&p("A^U"), &e).unwrap(), s(&[4, 5, 6]));
        assert_eq!(eval_set(&p("A^U^U"), &e).unwrap(), s(&[1, 2, 3]));
        assert_eq!(eval_set(&p("C"), &e).unwrap(), s(&[]));
        assert_eq!(eval_set(&p("U"), &e).unwrap(), s(&[1, 2, 3, 4, 5, 6]));
        assert_eq!(eval_set(&p("∅"), &e).unwrap(), s(&[]));
    }

    #[test]
    fn errors() {
        let e = env();
        assert_eq!(eval_set(&p("D"), &e), Err(SetError::UnknownSet('D')));
        let bad = SetEnv::new([1, 2]).with('A', [2, 9, 7]);
        match eval_set(&p("A^U"), &bad) {
            Err(SetError::NotSubsetOfUniverse { witness, .. }) => assert_eq!(witness, 7),
            other => panic!("{other:?}"),
        }
        // Without a complement, a set outside U is allowed.
        assert_eq!(eval_set(&p("A | A"), &bad).unwrap(), s(&[2, 7, 9]));
    }

    #[test]
    fn empty_universe_and_single_set() {
        let e = SetEnv::new([]).with('A', []);
        assert_eq!(eval_set(&p("A^U"), &e).unwrap(), s(&[]));
        assert_eq!(eval_set(&p("U"), &e).unwrap(), s(&[]));
        let one = SetEnv::new([1]).with('A', [1]);
        assert_eq!(eval_set(&p("A - A"), &one).unwrap(), s(&[]));
        assert_eq!(eval_set(&p("A^U | A"), &one).unwrap(), s(&[1]));
    }

    #[test]
    fn deep_expression_is_an_error_not_a_crash() {
        let mut e = Expr::var('A');
        for _ in 0..(MAX_EVAL_DEPTH + 5) {
            e = Expr::bin(super::super::expr::BinOp::Or, e, Expr::var('A'));
        }
        assert_eq!(eval_set(&e, &env()), Err(SetError::TooDeep));
    }

    #[test]
    fn venn_regions_bitmask() {
        // bit 0 = A, bit 1 = B
        assert_eq!(venn_regions(&p("A"), 2), vec![false, true, false, true]);
        assert_eq!(
            venn_regions(&p("A & B"), 2),
            vec![false, false, false, true]
        );
        assert_eq!(
            venn_regions(&p("A - B"), 2),
            vec![false, true, false, false]
        );
        assert_eq!(venn_regions(&p("A^U"), 2), vec![true, false, true, false]);
        assert_eq!(venn_regions(&p("U"), 3), vec![true; 8]);
        assert_eq!(venn_regions(&p("∅"), 3), vec![false; 8]);
        assert_eq!(venn_regions(&p("C"), 3).iter().filter(|b| **b).count(), 4);
        assert_eq!(venn_regions(&p("A"), 1), vec![false, true]);
        assert!(venn_regions(&p("A"), 0).is_empty());
        assert!(venn_regions(&p("A"), 4).is_empty());
        // A set outside the first n letters counts as empty.
        assert_eq!(venn_regions(&p("C"), 2), vec![false; 4]);
    }

    #[test]
    fn region_labels() {
        assert_eq!(region_label(&['A', 'B'], 0b01), "in A; not in B");
        assert_eq!(region_label(&['A', 'B'], 0), "in none of A, B");
        assert_eq!(region_label(&['A', 'B'], 3), "in all of A, B");
        assert_eq!(region_label(&[], 0), "the universe");
    }

    fn rel(s: &str) -> Verdict {
        let (l, r, rr) = parse_set_relation(s).unwrap();
        check_relation(&l, r, &rr)
    }

    #[test]
    fn known_identities_hold() {
        for s in [
            "C - (A & B) = (C - A) | (C - B)",
            "(A | B)^U = A^U & B^U",
            "(A & B)^U = A^U | B^U",
            "A & (B | C) = (A & B) | (A & C)",
            "A | (B & C) = (A | B) & (A | C)",
            "A - (B | C) = (A - B) & (A - C)",
            "A - B = A & B^U",
            "A & B <= A",
            "A <= A | B",
            "A^U^U = A",
            "A Δ B = (A - B) | (B - A)",
            "(A - B) - C = A - (B | C)",
        ] {
            assert!(matches!(rel(s), Verdict::Holds { .. }), "{s}");
        }
    }

    #[test]
    fn non_identities_fail_with_valid_witness() {
        for s in [
            "A - (B | C) = (A - B) | (A - C)",
            "A | C = B | C",
            "A | B <= A & B",
            "(A | B) - B = A",
            "A = A^U",
        ] {
            let (l, r, rr) = parse_set_relation(s).unwrap();
            match check_relation(&l, r, &rr) {
                Verdict::Fails {
                    witness_env,
                    in_lhs,
                    in_rhs,
                    ..
                } => {
                    let lv = eval_set(&l, &witness_env).unwrap();
                    let rv = eval_set(&rr, &witness_env).unwrap();
                    assert_eq!(lv.contains(&1), in_lhs, "{s}");
                    assert_eq!(rv.contains(&1), in_rhs, "{s}");
                    match r {
                        Rel::Equal => assert_ne!(lv, rv, "{s}"),
                        Rel::Subset => assert!(!lv.is_subset(&rv), "{s}"),
                    }
                }
                v => panic!("{s}: {v:?}"),
            }
        }
    }

    #[test]
    fn region_of_witness_matches_env() {
        let (l, r, rr) = parse_set_relation("A | B <= A & B").unwrap();
        match check_relation(&l, r, &rr) {
            Verdict::Fails { region, mask, .. } => {
                // First failing row in table order: in A only.
                assert_eq!(region.len(), 1);
                assert_eq!(mask, 0b01);
            }
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn too_many_sets() {
        let (l, r, rr) = parse_set_relation("(A | B) | ((C | D) | (E | F)) = A").unwrap();
        assert!(matches!(
            check_relation(&l, r, &rr),
            Verdict::TooManyVars { found: 6, .. }
        ));
        assert!(membership_table(&[l]).is_err());
    }

    #[test]
    fn constants_and_no_variables() {
        assert!(matches!(rel("U = U"), Verdict::Holds { regions: 1 }));
        assert!(matches!(rel("∅ <= U"), Verdict::Holds { regions: 1 }));
        assert!(matches!(rel("U <= ∅"), Verdict::Fails { .. }));
    }

    #[test]
    fn membership_table_shape() {
        let (l, _, r) = parse_set_relation("A - B = A & B^U").unwrap();
        let t = membership_table(&[l, r]).unwrap();
        assert_eq!(t.names, vec!['A', 'B']);
        assert_eq!(t.rows.len(), 4);
        assert_eq!(t.targets.len(), 2);
        assert!(t.differing_rows().is_empty());
        // First row: in A and B.
        assert_eq!(t.rows[0].inputs, vec![('A', true), ('B', true)]);
        assert_eq!(t.rows[3].mask, 0);
        assert_eq!(t.rows[1].inputs, vec![('A', true), ('B', false)]);
        // A - B is true only in row "in A, not in B".
        let c = t.targets[0];
        let vals: Vec<bool> = t.rows.iter().map(|r| r.values[c]).collect();
        assert_eq!(vals, vec![false, true, false, false]);
    }

    #[test]
    fn membership_table_differing_rows() {
        let (l, _, r) = parse_set_relation("A - (B | C) = (A - B) | (A - C)").unwrap();
        let t = membership_table(&[l, r]).unwrap();
        assert_eq!(t.rows.len(), 8);
        let d = t.differing_rows();
        assert_eq!(d.len(), 2); // in A and exactly one of B, C
        assert!(membership_table(&[]).unwrap().rows.len() == 1);
    }
}
