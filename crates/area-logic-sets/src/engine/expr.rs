//! The one AST shared by statements (Logic mode) and sets (Set mode).
//!
//! Duality: `And` is ∧ or ∩, `Or` is ∨ or ∪, `Not` is ∼ or complement in the
//! universe, `Const(true)` is T or U, `Const(false)` is F or ∅.

use std::collections::BTreeSet;

/// Which reading of the symbols is in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    Logic,
    Set,
}

/// Binary operators. `Diff` is `X ∧ ∼Y` (set difference `X - Y`), `SymDiff` is exclusive or.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BinOp {
    And,
    Or,
    Implies,
    Iff,
    Diff,
    SymDiff,
}

impl BinOp {
    /// The operator's truth function.
    pub fn apply(self, a: bool, b: bool) -> bool {
        match self {
            BinOp::And => a && b,
            BinOp::Or => a || b,
            BinOp::Implies => !a || b,
            BinOp::Iff => a == b,
            BinOp::Diff => a && !b,
            BinOp::SymDiff => a != b,
        }
    }

    /// Symbol for plain text in the given mode.
    pub fn symbol(self, mode: Mode) -> &'static str {
        match (self, mode) {
            (BinOp::And, Mode::Logic) => "∧",
            (BinOp::And, Mode::Set) => "∩",
            (BinOp::Or, Mode::Logic) => "∨",
            (BinOp::Or, Mode::Set) => "∪",
            (BinOp::Implies, _) => "⇒",
            (BinOp::Iff, _) => "⇔",
            (BinOp::Diff, _) => "−",
            (BinOp::SymDiff, _) => "Δ",
        }
    }
}

/// An expression. Variables are single capital letters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Expr {
    Const(bool),
    Var(char),
    Not(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
}

/// Relation between two set expressions (`⊆` or `=`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rel {
    Subset,
    Equal,
}

impl Expr {
    pub fn var(c: char) -> Expr {
        Expr::Var(c)
    }
    #[allow(clippy::should_implement_trait)]
    pub fn not(e: Expr) -> Expr {
        Expr::Not(Box::new(e))
    }
    pub fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
        Expr::Bin(op, Box::new(a), Box::new(b))
    }
    pub fn and(a: Expr, b: Expr) -> Expr {
        Expr::bin(BinOp::And, a, b)
    }
    pub fn or(a: Expr, b: Expr) -> Expr {
        Expr::bin(BinOp::Or, a, b)
    }
    pub fn implies(a: Expr, b: Expr) -> Expr {
        Expr::bin(BinOp::Implies, a, b)
    }
    pub fn iff(a: Expr, b: Expr) -> Expr {
        Expr::bin(BinOp::Iff, a, b)
    }
    pub fn diff(a: Expr, b: Expr) -> Expr {
        Expr::bin(BinOp::Diff, a, b)
    }
    /// True for a variable or a constant.
    pub fn is_atomic(&self) -> bool {
        matches!(self, Expr::Const(_) | Expr::Var(_))
    }
    /// Number of nodes.
    pub fn size(&self) -> usize {
        match self {
            Expr::Const(_) | Expr::Var(_) => 1,
            Expr::Not(a) => 1 + a.size(),
            Expr::Bin(_, a, b) => 1 + a.size() + b.size(),
        }
    }
}

/// Distinct variables, sorted alphabetically.
pub fn vars(e: &Expr) -> Vec<char> {
    fn go(e: &Expr, out: &mut BTreeSet<char>) {
        match e {
            Expr::Const(_) => {}
            Expr::Var(c) => {
                out.insert(*c);
            }
            Expr::Not(a) => go(a, out),
            Expr::Bin(_, a, b) => {
                go(a, out);
                go(b, out);
            }
        }
    }
    let mut s = BTreeSet::new();
    go(e, &mut s);
    s.into_iter().collect()
}

/// Non-atomic subformulas in post-order, without duplicates; the expression itself comes
/// last (unless it is atomic, then the list is empty).
pub fn subformulas(e: &Expr) -> Vec<Expr> {
    fn go(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Const(_) | Expr::Var(_) => return,
            Expr::Not(a) => go(a, out),
            Expr::Bin(_, a, b) => {
                go(a, out);
                go(b, out);
            }
        }
        if !out.contains(e) {
            out.push(e.clone());
        }
    }
    let mut v = Vec::new();
    go(e, &mut v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vars_sorted_and_deduped() {
        let e = Expr::and(
            Expr::var('Q'),
            Expr::or(Expr::var('P'), Expr::not(Expr::var('Q'))),
        );
        assert_eq!(vars(&e), vec!['P', 'Q']);
        assert!(vars(&Expr::Const(true)).is_empty());
    }

    #[test]
    fn subformulas_post_order_dedup() {
        let nq = Expr::not(Expr::var('Q'));
        let e = Expr::and(
            Expr::implies(Expr::var('P'), nq.clone()),
            Expr::implies(nq.clone(), Expr::var('P')),
        );
        let s = subformulas(&e);
        assert_eq!(s.len(), 4);
        assert_eq!(s[0], nq);
        assert_eq!(s[3], e);
        assert!(subformulas(&Expr::var('P')).is_empty());
    }

    #[test]
    fn op_truth_functions() {
        assert!(!BinOp::Implies.apply(true, false));
        assert!(BinOp::Implies.apply(false, false));
        assert!(BinOp::Diff.apply(true, false));
        assert!(!BinOp::Diff.apply(true, true));
    }
}
