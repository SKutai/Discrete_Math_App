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

/// The law used in one step of [`negation_steps`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NegRule {
    /// `∼(X ∧ Y) ≡ ∼X ∨ ∼Y`
    DeMorganAnd,
    /// `∼(X ∨ Y) ≡ ∼X ∧ ∼Y`
    DeMorganOr,
    /// `∼∼X ≡ X`
    DoubleNegation,
    /// `∼(X ⇒ Y) ≡ X ∧ ∼Y`
    NegImplication,
    /// `∼(X ⇔ Y) ≡ (X ∧ ∼Y) ∨ (Y ∧ ∼X)`
    NegIff,
    /// `∼(X − Y) ≡ ∼X ∨ Y` (Diff is `X ∧ ∼Y`)
    NegDiff,
    /// `∼(X Δ Y) ≡ X ⇔ Y`
    NegSymDiff,
    /// `∼T ≡ F`, `∼F ≡ T`
    NegConst,
}

/// One step of pushing a negation inward: the whole expression after applying `rule` once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub expr: Expr,
    pub rule: NegRule,
}

/// Largest formula (in nodes) `negation_steps` will work on; bigger input gives no steps.
pub const MAX_NEGATION_SIZE: usize = 400;
const MAX_NEGATION_STEPS: usize = 400;

fn neg(e: Expr) -> Expr {
    Expr::not(e)
}

/// Rewrite the leftmost-outermost `∼(compound)` once; `None` when every `∼` sits on a variable.
fn neg_step(e: &Expr) -> Option<(Expr, NegRule)> {
    match e {
        Expr::Const(_) | Expr::Var(_) => None,
        Expr::Not(inner) => {
            let rewritten = match &**inner {
                Expr::Var(_) => None,
                Expr::Const(b) => Some((Expr::Const(!*b), NegRule::NegConst)),
                Expr::Not(x) => Some(((**x).clone(), NegRule::DoubleNegation)),
                Expr::Bin(op, x, y) => {
                    let (x, y) = ((**x).clone(), (**y).clone());
                    Some(match op {
                        BinOp::And => (Expr::or(neg(x), neg(y)), NegRule::DeMorganAnd),
                        BinOp::Or => (Expr::and(neg(x), neg(y)), NegRule::DeMorganOr),
                        BinOp::Implies => (Expr::and(x, neg(y)), NegRule::NegImplication),
                        BinOp::Iff => (
                            Expr::or(Expr::and(x.clone(), neg(y.clone())), Expr::and(y, neg(x))),
                            NegRule::NegIff,
                        ),
                        BinOp::Diff => (Expr::or(neg(x), y), NegRule::NegDiff),
                        BinOp::SymDiff => (Expr::iff(x, y), NegRule::NegSymDiff),
                    })
                }
            };
            // A negation over a variable stays; nothing further inside can need rewriting.
            rewritten
        }
        Expr::Bin(op, x, y) => {
            if let Some((nx, r)) = neg_step(x) {
                return Some((Expr::Bin(*op, Box::new(nx), y.clone()), r));
            }
            let (ny, r) = neg_step(y)?;
            Some((Expr::Bin(*op, x.clone(), Box::new(ny)), r))
        }
    }
}

/// Push `∼e` inward one law at a time until every `∼` is on a variable.
///
/// The starting point `∼e` is not listed; step `i` is the formula after `i + 1` rewrites, each
/// equivalent to the one before. Empty when `e` is a variable or when `e` has more than
/// `MAX_NEGATION_SIZE` nodes. Example: `∼[(P ∧ Q) ∨ (∼P ∧ ∼Q)]` goes through De Morgan (∨),
/// De Morgan (∧) twice and double negation, ending in `(∼P ∨ ∼Q) ∧ (P ∨ Q)`.
pub fn negation_steps(e: &Expr) -> Vec<Step> {
    if e.size() > MAX_NEGATION_SIZE {
        return Vec::new();
    }
    let mut cur = neg(e.clone());
    let mut out = Vec::new();
    while out.len() < MAX_NEGATION_STEPS && cur.size() <= 4 * MAX_NEGATION_SIZE {
        let Some((next, rule)) = neg_step(&cur) else {
            break;
        };
        out.push(Step {
            expr: next.clone(),
            rule,
        });
        cur = next;
    }
    out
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

#[cfg(test)]
mod negation_tests {
    use super::*;
    use crate::engine::expr::Mode;
    use crate::engine::parser::parse;
    use crate::engine::print::to_text;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }

    /// No `∼` applies to anything but a variable.
    fn is_pushed_in(e: &Expr) -> bool {
        match e {
            Expr::Const(_) | Expr::Var(_) => true,
            Expr::Not(x) => matches!(**x, Expr::Var(_)),
            Expr::Bin(_, a, b) => is_pushed_in(a) && is_pushed_in(b),
        }
    }

    #[test]
    fn notes_example_p41() {
        // "m, n both even or both odd", with A(m) = P, A(n) = Q
        let steps = negation_steps(&p("(P & Q) | (~P & ~Q)"));
        let rules: Vec<_> = steps.iter().map(|s| s.rule).collect();
        assert_eq!(
            rules,
            vec![
                NegRule::DeMorganOr,
                NegRule::DeMorganAnd,
                NegRule::DeMorganAnd,
                NegRule::DoubleNegation,
                NegRule::DoubleNegation,
            ]
        );
        assert_eq!(steps.last().unwrap().expr, p("(~P | ~Q) & (P | Q)"));
        assert_eq!(
            to_text(&steps[0].expr, Mode::Logic),
            "∼(P ∧ Q) ∧ ∼(∼P ∧ ∼Q)"
        );
    }

    #[test]
    fn single_laws() {
        let one = |s: &str| {
            let v = negation_steps(&p(s));
            assert_eq!(v.len(), 1, "{s}");
            (v[0].rule, v[0].expr.clone())
        };
        assert_eq!(one("P & Q"), (NegRule::DeMorganAnd, p("~P | ~Q")));
        assert_eq!(one("P | Q"), (NegRule::DeMorganOr, p("~P & ~Q")));
        assert_eq!(one("P => Q"), (NegRule::NegImplication, p("P & ~Q")));
        assert_eq!(one("~P"), (NegRule::DoubleNegation, p("P")));
        assert_eq!(one("T"), (NegRule::NegConst, Expr::Const(false)));
        assert_eq!(one("F"), (NegRule::NegConst, Expr::Const(true)));
        assert_eq!(one("P <=> Q"), (NegRule::NegIff, p("(P & ~Q) | (Q & ~P)")));
    }

    #[test]
    fn edge_cases() {
        // a lone variable: ∼P is already pushed in
        assert!(negation_steps(&p("P")).is_empty());
        // ∼∼∼P: negating gives four ∼; two double negations remove them
        let steps = negation_steps(&p("~~~P"));
        assert_eq!(steps.len(), 2);
        // four ∼ in a row collapse to nothing
        assert_eq!(steps.last().unwrap().expr, p("P"));
    }

    #[test]
    fn every_step_equivalent_and_terminates_pushed_in() {
        use crate::engine::random::random_formula;
        use dm_kit::rng::Rng;
        for seed in 0..1000 {
            let mut rng = Rng::new(seed);
            let e = random_formula(&mut rng, &['P', 'Q', 'R'], 4);
            let steps = negation_steps(&e);
            let mut prev = Expr::not(e.clone());
            for s in &steps {
                assert_eq!(
                    equivalent(&prev, &s.expr),
                    Equivalence::Same,
                    "{} -> {} by {:?}",
                    to_text(&prev, Mode::Logic),
                    to_text(&s.expr, Mode::Logic),
                    s.rule
                );
                prev = s.expr.clone();
            }
            assert!(is_pushed_in(&prev), "{}", to_text(&prev, Mode::Logic));
        }
    }

    #[test]
    fn oversized_and_deep_input_do_not_panic() {
        let mut e = Expr::Var('P');
        for i in 0..2000 {
            e = if i % 2 == 0 {
                Expr::not(e)
            } else {
                Expr::and(e, Expr::Var('Q'))
            };
        }
        assert!(negation_steps(&e).is_empty());
        // within the limit, still finite
        let mut e = Expr::Var('P');
        for _ in 0..100 {
            e = Expr::iff(e, Expr::Var('Q'));
        }
        let steps = negation_steps(&e);
        assert!(steps.len() <= 400);
    }
}
