//! Equivalence, classification and the implication family.

use super::eval::{eval, Assignment};
use super::expr::{vars, BinOp, Expr};
use super::table::{rows, RowOrder};
use std::fmt;

/// Most variables `equivalent` and `classify` will enumerate (1024 rows).
pub const MAX_LOGIC_VARS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Equivalence {
    Same,
    /// First differing row (standard order) with both values.
    Differ {
        assignment: Assignment,
        left: bool,
        right: bool,
    },
    /// The union of variables exceeds `MAX_LOGIC_VARS`.
    TooManyVars {
        found: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Class {
    Tautology,
    Contradiction,
    /// First row (standard order) where it is true and first where it is false.
    Neither {
        true_at: Assignment,
        false_at: Assignment,
    },
    /// More than `MAX_LOGIC_VARS` variables.
    TooManyVars {
        found: usize,
    },
}

fn assignments(vs: &[char]) -> impl Iterator<Item = Assignment> + '_ {
    rows(vs.len(), RowOrder::Standard)
        .into_iter()
        .map(move |bits| vs.iter().copied().zip(bits).collect())
}

fn union_vars(a: &Expr, b: &Expr) -> Vec<char> {
    let mut v = vars(a);
    v.extend(vars(b));
    v.sort_unstable();
    v.dedup();
    v
}

/// Do `a` and `b` have the same truth table (over the union of their variables)?
pub fn equivalent(a: &Expr, b: &Expr) -> Equivalence {
    let vs = union_vars(a, b);
    if vs.len() > MAX_LOGIC_VARS {
        return Equivalence::TooManyVars { found: vs.len() };
    }
    for asg in assignments(&vs) {
        let (l, r) = (eval(a, &asg), eval(b, &asg));
        if l != r {
            return Equivalence::Differ {
                assignment: asg,
                left: l,
                right: r,
            };
        }
    }
    Equivalence::Same
}

/// Tautology, contradiction or neither (with a true row and a false row).
pub fn classify(e: &Expr) -> Class {
    let vs = vars(e);
    if vs.len() > MAX_LOGIC_VARS {
        return Class::TooManyVars { found: vs.len() };
    }
    let (mut t, mut f): (Option<Assignment>, Option<Assignment>) = (None, None);
    for asg in assignments(&vs) {
        if eval(e, &asg) {
            t.get_or_insert(asg);
        } else {
            f.get_or_insert(asg);
        }
        if t.is_some() && f.is_some() {
            break;
        }
    }
    match (t, f) {
        (Some(true_at), Some(false_at)) => Class::Neither { true_at, false_at },
        (Some(_), None) => Class::Tautology,
        _ => Class::Contradiction,
    }
}

/// The five relatives of `X ⇒ Y`. No simplification is applied (`∼∼X` stays as written).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    pub original: Expr,
    /// `Y ⇒ X`
    pub converse: Expr,
    /// `∼Y ⇒ ∼X`
    pub contrapositive: Expr,
    /// The notes' "negation" `∼X ⇒ ∼Y` (most books: the inverse). It is NOT `∼(X ⇒ Y)`.
    pub notes_negation: Expr,
    /// The genuine negation `X ∧ ∼Y`, equivalent to `∼(X ⇒ Y)`.
    pub true_negation: Expr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAnImplication;

impl fmt::Display for NotAnImplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "The main connective must be ⇒ to form converse and contrapositive."
        )
    }
}

impl std::error::Error for NotAnImplication {}

pub fn implication_family(e: &Expr) -> Result<Family, NotAnImplication> {
    let Expr::Bin(BinOp::Implies, x, y) = e else {
        return Err(NotAnImplication);
    };
    let (x, y) = ((**x).clone(), (**y).clone());
    Ok(Family {
        original: e.clone(),
        converse: Expr::implies(y.clone(), x.clone()),
        contrapositive: Expr::implies(Expr::not(y.clone()), Expr::not(x.clone())),
        notes_negation: Expr::implies(Expr::not(x.clone()), Expr::not(y.clone())),
        true_negation: Expr::and(x, Expr::not(y)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::expr::Mode;
    use crate::engine::parser::parse;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }
    fn same(a: &str, b: &str) -> bool {
        equivalent(&p(a), &p(b)) == Equivalence::Same
    }

    #[test]
    fn tautologies_and_contradictions() {
        assert_eq!(
            classify(&p("(X => Y) & (~Y => ~X)")),
            Class::Neither {
                true_at: vec![('X', true), ('Y', true)],
                false_at: vec![('X', true), ('Y', false)],
            }
        );
        // Ex 1.5.1.5: the conjunction of an implication with its contrapositive is NOT a
        // tautology; the biconditional of the two is.
        assert_eq!(classify(&p("(X => Y) <=> (~Y => ~X)")), Class::Tautology);
        // Ex 1.5.1.6 transitivity
        assert_eq!(classify(&p("(P=>Q)&(Q=>R) => (P=>R)")), Class::Tautology);
        assert_eq!(classify(&p("X & ~X")), Class::Contradiction);
        assert_eq!(classify(&p("T")), Class::Tautology);
        assert_eq!(classify(&p("F")), Class::Contradiction);
        assert_eq!(
            classify(&p("P")),
            Class::Neither {
                true_at: vec![('P', true)],
                false_at: vec![('P', false)]
            }
        );
    }

    #[test]
    fn equivalences() {
        // Ex 1.5.1.2
        assert!(same("P => (Q & R)", "(P => Q) & (P => R)"));
        assert!(same("A | (B & C)", "(A | B) & (A | C)"));
        assert!(same("X => Y", "~Y => ~X"));
        // Ex 1.5.1.9: the notes' "negation" is equivalent to the converse
        assert!(same("~X => ~Y", "Y => X"));
        assert!(same("P", "P & T"));
        assert!(same("P", "P"));
    }

    #[test]
    fn converse_differs() {
        // Ex 1.5.1.4
        match equivalent(&p("X => Y"), &p("Y => X")) {
            Equivalence::Differ {
                assignment,
                left,
                right,
            } => {
                assert_eq!(assignment, vec![('X', true), ('Y', false)]);
                assert!(!left);
                assert!(right);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn different_variable_sets() {
        assert!(!same("P", "Q"));
        assert!(same("P | ~P", "Q | ~Q"));
        let big = |extra: char| {
            "ABCDEGHIJK"
                .chars()
                .chain(std::iter::once(extra))
                .map(Expr::Var)
                .reduce(Expr::and)
                .unwrap()
        };
        let (l, m) = (big('L'), big('M'));
        let both = Expr::and(l.clone(), m.clone());
        assert!(matches!(
            equivalent(&l, &both),
            Equivalence::TooManyVars { found: 12 }
        ));
        assert!(matches!(classify(&l), Class::TooManyVars { found: 11 }));
    }

    #[test]
    fn family() {
        let f = implication_family(&p("X => Y")).unwrap();
        assert_eq!(f.converse, p("Y => X"));
        assert_eq!(f.contrapositive, p("~Y => ~X"));
        assert_eq!(f.notes_negation, p("~X => ~Y"));
        assert_eq!(f.true_negation, p("X & ~Y"));
        assert_eq!(
            equivalent(&f.original, &f.contrapositive),
            Equivalence::Same
        );
        assert_eq!(
            equivalent(&f.notes_negation, &f.converse),
            Equivalence::Same
        );
        assert_eq!(
            equivalent(&f.true_negation, &Expr::not(f.original.clone())),
            Equivalence::Same
        );
        assert_ne!(equivalent(&f.original, &f.converse), Equivalence::Same);
        assert_ne!(
            equivalent(&f.original, &f.notes_negation),
            Equivalence::Same
        );
        assert!(implication_family(&p("X & Y")).is_err());
        assert!(implication_family(&p("X")).is_err());
    }
}
