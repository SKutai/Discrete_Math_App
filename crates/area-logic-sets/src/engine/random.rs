//! Seeded random formulas, set expressions and "laws" for practice generators.
//!
//! Everything is deterministic for a given [`Rng`] state, bounded in size, and never panics.

use super::expr::{BinOp, Expr};
use super::logic::{equivalent, Equivalence};
use dm_kit::rng::Rng;

/// Deepest tree these functions build (at most 2^7 − 1 nodes).
pub const MAX_RANDOM_DEPTH: usize = 6;

#[derive(Clone, Copy)]
enum Flavour {
    Logic,
    Set,
}

fn leaf(rng: &mut Rng, vars: &[char]) -> Expr {
    match rng.pick(vars) {
        Some(c) => Expr::Var(*c),
        None => Expr::Const(rng.coin()),
    }
}

fn negate(e: Expr) -> Expr {
    match e {
        Expr::Not(_) => e, // no stacked negations in generated exercises
        other => Expr::not(other),
    }
}

fn build(rng: &mut Rng, vars: &[char], depth: usize, force_op: bool, fl: Flavour) -> Expr {
    if depth == 0 || vars.is_empty() || (!force_op && rng.index(4) == 0) {
        return leaf(rng, vars);
    }
    // Weighted choice among the operators of this flavour.
    let table: &[(Option<BinOp>, usize)] = match fl {
        Flavour::Logic => &[
            (None, 2),
            (Some(BinOp::And), 3),
            (Some(BinOp::Or), 3),
            (Some(BinOp::Implies), 2),
            (Some(BinOp::Iff), 1),
        ],
        Flavour::Set => &[
            (None, 2),
            (Some(BinOp::And), 3),
            (Some(BinOp::Or), 3),
            (Some(BinOp::Diff), 2),
            (Some(BinOp::SymDiff), 1),
        ],
    };
    let total: usize = table.iter().map(|(_, w)| w).sum();
    let mut pick = rng.index(total);
    let mut op = None;
    for (o, w) in table {
        if pick < *w {
            op = *o;
            break;
        }
        pick -= w;
    }
    match op {
        None => negate(build(rng, vars, depth - 1, false, fl)),
        Some(op) => {
            let a = build(rng, vars, depth - 1, false, fl);
            let b = build(rng, vars, depth - 1, false, fl);
            Expr::bin(op, a, b)
        }
    }
}

/// A random statement over `vars` (∼ ∧ ∨ ⇒ ⇔) with nesting depth at most `depth` (capped at 6).
/// `depth = 0` or no variables gives a single variable or constant; otherwise the top node is an operator.
pub fn random_formula(rng: &mut Rng, vars: &[char], depth: usize) -> Expr {
    build(rng, vars, depth.min(MAX_RANDOM_DEPTH), true, Flavour::Logic)
}

/// A random set expression over `sets` (∩ ∪ − Δ and complement), depth at most `depth` (capped at 6).
pub fn random_set_expr(rng: &mut Rng, sets: &[char], depth: usize) -> Expr {
    build(rng, sets, depth.min(MAX_RANDOM_DEPTH), true, Flavour::Set)
}

/// Equal-looking but wrong rewrites of `e`: bad De Morgan, converse, the notes' "negation", a wrong
/// distribution, swapped connectives.
fn wrong_candidates(e: &Expr) -> Vec<Expr> {
    let n = |x: &Expr| Expr::not(x.clone());
    let mut c = Vec::new();
    match e {
        Expr::Not(inner) => {
            if let Expr::Bin(op, x, y) = &**inner {
                match op {
                    BinOp::And => {
                        c.push(Expr::and(n(x), n(y)));
                        c.push(Expr::or(n(x), (**y).clone()));
                    }
                    BinOp::Or => {
                        c.push(Expr::or(n(x), n(y)));
                        c.push(Expr::and(n(x), (**y).clone()));
                    }
                    BinOp::Implies => {
                        c.push(Expr::implies(n(x), n(y)));
                        c.push(Expr::and(n(x), (**y).clone()));
                        c.push(Expr::implies((**x).clone(), n(y)));
                    }
                    BinOp::Iff => {
                        c.push(Expr::iff(n(x), (**y).clone()));
                        c.push(Expr::iff(n(x), n(y)));
                    }
                    _ => {}
                }
            }
            c.push((**inner).clone());
        }
        Expr::Bin(BinOp::Implies, x, y) => {
            c.push(Expr::implies((**y).clone(), (**x).clone()));
            c.push(Expr::implies(n(x), n(y)));
            c.push(Expr::or((**x).clone(), n(y)));
            c.push(Expr::and((**x).clone(), n(y)));
        }
        Expr::Bin(BinOp::Iff, x, y) => {
            c.push(Expr::implies((**x).clone(), (**y).clone()));
            c.push(Expr::iff((**x).clone(), n(y)));
        }
        Expr::Bin(BinOp::Diff, x, y) => {
            c.push(Expr::diff((**y).clone(), (**x).clone()));
            c.push(Expr::and(n(x), (**y).clone()));
        }
        Expr::Bin(op @ (BinOp::And | BinOp::Or), x, y) => {
            let other = if *op == BinOp::And {
                BinOp::Or
            } else {
                BinOp::And
            };
            c.push(Expr::bin(other, (**x).clone(), (**y).clone()));
            c.push(Expr::bin(*op, n(x), n(y)));
            c.push(n(&Expr::bin(*op, n(x), n(y))));
            if let Expr::Bin(inner_op, p, q) = &**y {
                if *inner_op == other {
                    // x ∧ (p ∨ q) ≟ (x ∧ p) ∨ q: the distribution done on one side only
                    c.push(Expr::bin(
                        other,
                        Expr::bin(*op, (**x).clone(), (**p).clone()),
                        (**q).clone(),
                    ));
                }
            }
        }
        _ => {}
    }
    c.push(Expr::not(e.clone()));
    c
}

/// A plausible but wrong "law": an expression that is **not** equivalent to `e` (a checked guarantee for
/// up to 10 variables; beyond that only `∼e` is returned, which always differs).
pub fn wrong_law(rng: &mut Rng, e: &Expr) -> Expr {
    let mut good: Vec<Expr> = wrong_candidates(e)
        .into_iter()
        .filter(|c| matches!(equivalent(e, c), Equivalence::Differ { .. }))
        .collect();
    if good.len() > 1 {
        // `∼e` is the lazy answer; prefer the structured ones when they exist.
        good.retain(|c| *c != Expr::not(e.clone()));
    }
    match rng.pick(&good) {
        Some(c) => c.clone(),
        None => Expr::not(e.clone()),
    }
}

/// A true law applied to the top of `e`: an expression equivalent to `e` (De Morgan, contrapositive,
/// distribution, commutativity, ...). Falls back to commutativity or a double negation.
pub fn valid_law(rng: &mut Rng, e: &Expr) -> Expr {
    let n = |x: &Expr| Expr::not(x.clone());
    let mut c = Vec::new();
    match e {
        Expr::Not(inner) => match &**inner {
            Expr::Bin(BinOp::And, x, y) => c.push(Expr::or(n(x), n(y))),
            Expr::Bin(BinOp::Or, x, y) => c.push(Expr::and(n(x), n(y))),
            Expr::Bin(BinOp::Implies, x, y) => c.push(Expr::and((**x).clone(), n(y))),
            Expr::Not(x) => c.push((**x).clone()),
            _ => {}
        },
        Expr::Bin(BinOp::Implies, x, y) => {
            c.push(Expr::implies(n(y), n(x)));
            c.push(Expr::or(n(x), (**y).clone()));
        }
        Expr::Bin(BinOp::Iff, x, y) => {
            c.push(Expr::iff((**y).clone(), (**x).clone()));
            c.push(Expr::and(
                Expr::implies((**x).clone(), (**y).clone()),
                Expr::implies((**y).clone(), (**x).clone()),
            ));
        }
        Expr::Bin(BinOp::Diff, x, y) => c.push(Expr::and((**x).clone(), n(y))),
        Expr::Bin(op @ (BinOp::And | BinOp::Or), x, y) => {
            c.push(Expr::bin(*op, (**y).clone(), (**x).clone()));
            let other = if *op == BinOp::And {
                BinOp::Or
            } else {
                BinOp::And
            };
            if let Expr::Bin(inner, p, q) = &**y {
                if *inner == other {
                    c.push(Expr::bin(
                        other,
                        Expr::bin(*op, (**x).clone(), (**p).clone()),
                        Expr::bin(*op, (**x).clone(), (**q).clone()),
                    ));
                }
            }
        }
        _ => {}
    }
    if c.is_empty() {
        c.push(match e {
            Expr::Bin(op @ (BinOp::SymDiff | BinOp::Iff), x, y) => {
                Expr::bin(*op, (**y).clone(), (**x).clone())
            }
            _ => Expr::not(Expr::not(e.clone())),
        });
    }
    match rng.pick(&c) {
        Some(x) => x.clone(),
        None => e.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::expr::{vars, Mode};
    use crate::engine::parser::parse;
    use crate::engine::print::to_text;

    fn depth(e: &Expr) -> usize {
        match e {
            Expr::Const(_) | Expr::Var(_) => 0,
            Expr::Not(a) => 1 + depth(a),
            Expr::Bin(_, a, b) => 1 + depth(a).max(depth(b)),
        }
    }

    #[test]
    fn deterministic_per_seed() {
        for seed in 0..50 {
            let a = random_formula(&mut Rng::new(seed), &['P', 'Q', 'R'], 3);
            let b = random_formula(&mut Rng::new(seed), &['P', 'Q', 'R'], 3);
            assert_eq!(a, b);
            let a = random_set_expr(&mut Rng::new(seed), &['A', 'B'], 3);
            let b = random_set_expr(&mut Rng::new(seed), &['A', 'B'], 3);
            assert_eq!(a, b);
        }
        // and the seeds are not all the same
        let all: std::collections::BTreeSet<_> = (0..50)
            .map(|s| random_formula(&mut Rng::new(s), &['P', 'Q', 'R'], 3))
            .collect();
        assert!(all.len() > 20);
    }

    #[test]
    fn edge_cases() {
        let mut rng = Rng::new(1);
        // no variables: a constant, whatever the depth
        assert!(matches!(random_formula(&mut rng, &[], 5), Expr::Const(_)));
        assert!(matches!(random_set_expr(&mut rng, &[], 0), Expr::Const(_)));
        // depth 0: a single variable
        assert!(matches!(
            random_formula(&mut rng, &['P'], 0),
            Expr::Var('P')
        ));
        // one variable, any depth
        for d in 0..8 {
            let e = random_formula(&mut rng, &['P'], d);
            assert!(vars(&e).len() <= 1);
        }
        // absurd depth is capped
        let e = random_formula(&mut rng, &['P', 'Q'], usize::MAX);
        assert!(depth(&e) <= MAX_RANDOM_DEPTH && e.size() < 128);
        let w = wrong_law(&mut rng, &Expr::Const(true));
        assert_eq!(w, Expr::not(Expr::Const(true)));
        let w = wrong_law(&mut rng, &Expr::Var('P'));
        assert_eq!(
            equivalent(&Expr::Var('P'), &w),
            equivalent(&Expr::Var('P'), &Expr::not(Expr::Var('P')))
        );
    }

    #[test]
    fn depth_and_variables_respected() {
        for seed in 0..500 {
            let mut rng = Rng::new(seed);
            let d = (seed % 5) as usize;
            let e = random_formula(&mut rng, &['P', 'Q', 'R'], d);
            assert!(depth(&e) <= d, "{}", to_text(&e, Mode::Logic));
            if d > 0 {
                assert!(!e.is_atomic());
            }
            assert!(vars(&e).iter().all(|v| "PQR".contains(*v)));
            let s = random_set_expr(&mut rng, &['A', 'B', 'C'], d);
            assert!(depth(&s) <= d);
            assert!(vars(&s).iter().all(|v| "ABC".contains(*v)));
        }
    }

    #[test]
    fn print_parse_round_trip() {
        for seed in 0..500 {
            let mut rng = Rng::new(seed);
            let e = random_formula(&mut rng, &['P', 'Q', 'R', 'S'], 4);
            let t = to_text(&e, Mode::Logic);
            assert_eq!(parse(&t, Mode::Logic).as_ref(), Ok(&e), "{t}");
            let s = random_set_expr(&mut rng, &['A', 'B', 'C', 'D'], 4);
            let t = to_text(&s, Mode::Set);
            assert_eq!(parse(&t, Mode::Set).as_ref(), Ok(&s), "{t}");
        }
    }

    #[test]
    fn wrong_laws_are_wrong() {
        for seed in 0..1000 {
            let mut rng = Rng::new(seed);
            let e = random_formula(&mut rng, &['P', 'Q', 'R'], 3);
            let w = wrong_law(&mut rng, &e);
            assert!(
                matches!(equivalent(&e, &w), Equivalence::Differ { .. }),
                "{} vs {}",
                to_text(&e, Mode::Logic),
                to_text(&w, Mode::Logic)
            );
        }
    }

    #[test]
    fn wrong_law_shapes() {
        let p = |s: &str| parse(s, Mode::Logic).unwrap();
        // the classic slips appear among the possibilities
        let mut seen_converse = false;
        let mut seen_notes_neg = false;
        let mut seen_bad_demorgan = false;
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let w = wrong_law(&mut rng, &p("X => Y"));
            seen_converse |= w == p("Y => X");
            seen_notes_neg |= w == p("~X => ~Y");
            let w = wrong_law(&mut rng, &p("~(X & Y)"));
            seen_bad_demorgan |= w == p("~X & ~Y");
        }
        assert!(seen_converse && seen_notes_neg && seen_bad_demorgan);
    }

    #[test]
    fn valid_laws_are_valid() {
        for seed in 0..1000 {
            let mut rng = Rng::new(seed);
            let e = random_formula(&mut rng, &['P', 'Q', 'R'], 3);
            let v = valid_law(&mut rng, &e);
            assert_eq!(equivalent(&e, &v), Equivalence::Same);
            let s = random_set_expr(&mut rng, &['A', 'B', 'C'], 3);
            let v = valid_law(&mut rng, &s);
            assert_eq!(equivalent(&s, &v), Equivalence::Same);
        }
    }
}
