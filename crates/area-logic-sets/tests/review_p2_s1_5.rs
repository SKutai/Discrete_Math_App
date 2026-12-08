//! Independent review tests for the §1.5 P2 lab "Negation stepper and contrapositive on
//! integers": `engine::logic::negation_steps` (one named law per step, every step equivalent,
//! the end form) and `engine::intpred` (menu predicates, counterexample lists).
//! Expected values are computed here by hand-written code, not by the engine's own helpers.

use area_logic_sets::engine::expr::{BinOp, Expr, Mode};
use area_logic_sets::engine::intpred::{counterexamples, scan, IntPred, SCAN_HI, SCAN_LO};
use area_logic_sets::engine::logic::{negation_steps, NegRule, MAX_NEGATION_SIZE};
use area_logic_sets::engine::parser::parse;

fn p(s: &str) -> Expr {
    parse(s, Mode::Logic).unwrap_or_else(|e| panic!("{s:?}: {e}"))
}

/// Own evaluator (does not use `engine::eval`).
fn ev(e: &Expr, a: u32, vs: &[char]) -> bool {
    match e {
        Expr::Const(b) => *b,
        Expr::Var(c) => {
            let i = vs.iter().position(|v| v == c).unwrap();
            a >> i & 1 == 1
        }
        Expr::Not(x) => !ev(x, a, vs),
        Expr::Bin(op, x, y) => {
            let (x, y) = (ev(x, a, vs), ev(y, a, vs));
            match op {
                BinOp::And => x && y,
                BinOp::Or => x || y,
                BinOp::Implies => !x || y,
                BinOp::Iff => x == y,
                BinOp::Diff => x && !y,
                BinOp::SymDiff => x != y,
            }
        }
    }
}

fn letters(e: &Expr, out: &mut Vec<char>) {
    match e {
        Expr::Const(_) => {}
        Expr::Var(c) => {
            if !out.contains(c) {
                out.push(*c)
            }
        }
        Expr::Not(x) => letters(x, out),
        Expr::Bin(_, x, y) => {
            letters(x, out);
            letters(y, out);
        }
    }
}

fn same_table(a: &Expr, b: &Expr) -> bool {
    let mut vs = Vec::new();
    letters(a, &mut vs);
    letters(b, &mut vs);
    assert!(vs.len() <= 12);
    (0..1u32 << vs.len()).all(|r| ev(a, r, &vs) == ev(b, r, &vs))
}

/// Every `∼` sits on a letter (constants never stay negated either).
fn is_nnf(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Var(_) => true,
        Expr::Not(x) => matches!(**x, Expr::Var(_)),
        Expr::Bin(_, x, y) => is_nnf(x) && is_nnf(y),
    }
}

fn n(e: Expr) -> Expr {
    Expr::Not(Box::new(e))
}
fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// What one application of `rule` to `before` (a `∼(...)` node) must give.
fn rewrite(before: &Expr, rule: NegRule) -> Option<Expr> {
    let Expr::Not(inner) = before else {
        return None;
    };
    Some(match (&**inner, rule) {
        (Expr::Bin(BinOp::And, x, y), NegRule::DeMorganAnd) => {
            bin(BinOp::Or, n((**x).clone()), n((**y).clone()))
        }
        (Expr::Bin(BinOp::Or, x, y), NegRule::DeMorganOr) => {
            bin(BinOp::And, n((**x).clone()), n((**y).clone()))
        }
        (Expr::Not(x), NegRule::DoubleNegation) => (**x).clone(),
        (Expr::Bin(BinOp::Implies, x, y), NegRule::NegImplication) => {
            bin(BinOp::And, (**x).clone(), n((**y).clone()))
        }
        (Expr::Bin(BinOp::Iff, x, y), NegRule::NegIff) => bin(
            BinOp::Or,
            bin(BinOp::And, (**x).clone(), n((**y).clone())),
            bin(BinOp::And, (**y).clone(), n((**x).clone())),
        ),
        (Expr::Const(b), NegRule::NegConst) => Expr::Const(!*b),
        _ => return None,
    })
}

/// `after` is `before` with exactly one subterm rewritten by `rule`.
fn one_law(before: &Expr, after: &Expr, rule: NegRule) -> bool {
    if rewrite(before, rule).as_ref() == Some(after) {
        return true;
    }
    match (before, after) {
        (Expr::Not(a), Expr::Not(b)) => one_law(a, b, rule),
        (Expr::Bin(o1, a1, b1), Expr::Bin(o2, a2, b2)) if o1 == o2 => {
            (a1 == a2 && one_law(b1, b2, rule)) || (b1 == b2 && one_law(a1, a2, rule))
        }
        _ => false,
    }
}

fn check_chain(input: &Expr) -> Vec<NegRule> {
    let steps = negation_steps(input);
    let mut prev = n(input.clone());
    for (i, s) in steps.iter().enumerate() {
        assert!(
            one_law(&prev, &s.expr, s.rule),
            "{input:?}: step {} is not one {:?}",
            i + 1,
            s.rule
        );
        assert!(same_table(&prev, &s.expr), "{input:?}: step {}", i + 1);
        prev = s.expr.clone();
    }
    steps.into_iter().map(|s| s.rule).collect()
}

// ---------------------------------------------------------------------------
// Stepper engine
// ---------------------------------------------------------------------------

#[test]
fn laws_of_the_plan_each_named_once() {
    use NegRule::*;
    assert_eq!(check_chain(&p("A & B")), vec![DeMorganAnd]);
    assert_eq!(check_chain(&p("A | B")), vec![DeMorganOr]);
    assert_eq!(check_chain(&p("~A")), vec![DoubleNegation]);
    assert_eq!(check_chain(&p("A => B")), vec![NegImplication]);
    assert_eq!(check_chain(&p("A <=> B")), vec![NegIff]);
    assert_eq!(check_chain(&p("F")), vec![NegConst]);
    assert!(check_chain(&p("A")).is_empty());
}

#[test]
fn notes_p41_parity_example_end_form() {
    // ∼([A(m) ∧ A(n)] ∨ [∼A(m) ∧ ∼A(n)]) with letters M, N.
    let input = p("(M & N) | (~M & ~N)");
    let rules = check_chain(&input);
    assert_eq!(rules.first(), Some(&NegRule::DeMorganOr));
    let last = negation_steps(&input).pop().unwrap().expr;
    assert_eq!(last, p("(~M | ~N) & (M | N)"));
}

#[test]
fn own_examples_reach_nnf_with_one_law_per_step() {
    for s in [
        "P => (Q & ~R)",
        "(P & Q) | (~P & ~Q)",
        "~(P | ~Q) => R",
        "(P => Q) <=> (~Q => ~P)",
        "~~~~(P & ~(Q | ~R))",
        "(P <=> Q) & (Q => (R | T))",
        "~(P => ~(Q <=> ~R)) | F",
        "[(P & Q) => R] <=> [P => (Q => R)]",
    ] {
        let e = p(s);
        check_chain(&e);
        let end = negation_steps(&e)
            .pop()
            .map(|s| s.expr)
            .unwrap_or(n(e.clone()));
        assert!(is_nnf(&end), "{s}: {end:?}");
    }
}

/// Small deterministic LCG, no new crates.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn random_expr(r: &mut Lcg, depth: u32) -> Expr {
    if depth == 0 || r.next() % 5 == 0 {
        return match r.next() % 8 {
            0 => Expr::Const(r.next() % 2 == 0),
            k => Expr::Var(['P', 'Q', 'R', 'S'][(k % 4) as usize]),
        };
    }
    match r.next() % 6 {
        0 => n(random_expr(r, depth - 1)),
        k => {
            let op = [
                BinOp::And,
                BinOp::Or,
                BinOp::Implies,
                BinOp::Iff,
                BinOp::And,
            ][(k - 1) as usize];
            bin(op, random_expr(r, depth - 1), random_expr(r, depth - 1))
        }
    }
}

#[test]
fn random_formulas_every_step_one_law_and_equivalent() {
    let mut r = Lcg(0x5eed_1505);
    for _ in 0..1500 {
        let e = random_expr(&mut r, 4);
        check_chain(&e);
        let end = negation_steps(&e)
            .pop()
            .map(|s| s.expr)
            .unwrap_or(n(e.clone()));
        assert!(is_nnf(&end), "{e:?}");
    }
}

/// A balanced tree of biconditionals over `depth` levels, as typed text.
fn iff_tree(depth: u32, next: &mut usize) -> String {
    const L: &[char] = &['A', 'B', 'C', 'D', 'E', 'G', 'H', 'I'];
    if depth == 0 {
        let c = L[*next % L.len()];
        *next += 1;
        return c.to_string();
    }
    let a = iff_tree(depth - 1, next);
    let b = iff_tree(depth - 1, next);
    format!("({a}⇔{b})")
}

/// Every input the parser accepts either gets a complete list of steps (ending with every `∼`
/// on a letter) or none at all. The lab says "Done ... every ∼ now sits directly on a letter"
/// as soon as the last listed step is shown, so a list cut off by the engine's internal caps
/// would be reported as finished when it is not.
#[test]
fn balanced_iff_trees_get_complete_lists() {
    for depth in 1..=6u32 {
        let mut k = 0;
        let text = iff_tree(depth, &mut k);
        let Ok(e) = parse(&text, Mode::Logic) else {
            continue;
        };
        assert!(e.size() <= MAX_NEGATION_SIZE);
        let steps = negation_steps(&e);
        let end = steps.last().map(|s| s.expr.clone()).unwrap_or(n(e.clone()));
        assert!(
            is_nnf(&end),
            "depth {depth} ({} chars): {} steps listed, end form still has ∼ on a compound",
            text.chars().count(),
            steps.len()
        );
    }
}

// ---------------------------------------------------------------------------
// Integer predicates
// ---------------------------------------------------------------------------

fn own_holds(p: IntPred, n: i64) -> bool {
    let m = n as i128;
    let sq = m * m;
    match p {
        IntPred::Even => m % 2 == 0,
        IntPred::Odd => m % 2 != 0,
        IntPred::Div3 => m % 3 == 0,
        IntPred::Div4 => m % 4 == 0,
        IntPred::Prime => m >= 2 && (2..m).all(|d| m % d != 0),
        IntPred::Positive => m > 0,
        IntPred::Negative => m < 0,
        IntPred::SqEven => sq % 2 == 0,
        IntPred::SqOdd => sq % 2 != 0,
        IntPred::SqNegative => sq < 0,
        IntPred::SqNonNegative => sq >= 0,
        IntPred::SqGt25 => sq > 25,
    }
}

#[test]
fn predicates_match_their_definitions_on_the_window() {
    for p in IntPred::ALL {
        for k in SCAN_LO..=SCAN_HI {
            assert_eq!(p.holds(k), own_holds(p, k), "{p:?} at {k}");
        }
    }
    assert_eq!((SCAN_LO, SCAN_HI), (-50, 50));
}

#[test]
fn texts_are_balanced_tex_and_use_mid() {
    for p in IntPred::ALL {
        let t = p.to_tex();
        assert!(!t.contains('$') && !t.contains('|'), "{t}");
        assert_eq!(t.matches('{').count(), t.matches('}').count(), "{t}");
    }
    assert_eq!(IntPred::Div3.to_tex(), r"3 \mid n");
}

#[test]
fn every_pair_both_lists_equal_own_brute_force() {
    for p in IntPred::ALL {
        for q in IntPred::ALL {
            let c = scan(p, q);
            let own: Vec<i64> = (-50..=50)
                .filter(|&k| own_holds(p, k) && !own_holds(q, k))
                .collect();
            // ∼Q ⇒ ∼P fails where ∼Q is true and ∼P is false
            let own_cp: Vec<i64> = (-50..=50)
                .filter(|&k| !own_holds(q, k) && own_holds(p, k))
                .collect();
            assert_eq!(c.implication, own, "{p:?} ⇒ {q:?}");
            assert_eq!(c.contrapositive, own_cp, "{p:?} ⇒ {q:?}");
            assert_eq!(c.q_count, (-50..=50).filter(|&k| own_holds(q, k)).count());
            assert_eq!(c.vacuous(), p == IntPred::SqNegative, "{p:?}");
            assert_eq!(c.scanned, 101);
        }
    }
}

#[test]
fn notes_prop_1504_and_vacuous_case() {
    // Proposition 1.5.0.4 direction: n² even ⇒ n even has no counterexample, and its
    // converse direction n even ⇒ n² even has none either; n² > 25 ⇒ n > 0 fails at −50..−6.
    assert!(scan(IntPred::SqEven, IntPred::Even).implication_holds());
    assert!(scan(IntPred::Even, IntPred::SqEven).implication_holds());
    let c = scan(IntPred::SqGt25, IntPred::Positive);
    assert_eq!(c.implication, (-50..=-6).collect::<Vec<_>>());
    // n² < 0 ⇒ anything: vacuous; anything ⇒ n² < 0 fails at every n where P holds.
    for q in IntPred::ALL {
        let c = scan(IntPred::SqNegative, q);
        assert!(c.vacuous() && c.implication.is_empty() && c.contrapositive.is_empty());
    }
    let c = scan(IntPred::SqNonNegative, IntPred::SqNegative);
    assert_eq!(c.implication.len(), 101);
}

#[test]
fn windows_at_the_extremes_do_not_overflow() {
    let c = counterexamples(IntPred::SqGt25, IntPred::Even, i64::MIN, i64::MIN + 3);
    assert_eq!(c.scanned, 4);
    assert_eq!(c.implication, vec![i64::MIN + 1, i64::MIN + 3]);
    let c = counterexamples(IntPred::Odd, IntPred::Div4, i64::MAX - 3, i64::MAX);
    assert_eq!(c.implication, vec![i64::MAX - 2, i64::MAX]);
    assert_eq!(c.implication, c.contrapositive);
    // reversed and clamped windows
    assert_eq!(
        counterexamples(IntPred::Even, IntPred::Odd, 1, -1).scanned,
        0
    );
    let c = counterexamples(IntPred::Even, IntPred::Odd, 0, i64::MAX);
    assert_eq!((c.lo, c.hi, c.scanned), (0, 100_000, 100_001));
}

/// The 251-character input below (accepted by the parser, 189 nodes, 8 letters).
fn deep_iff(depth: u32, next: &mut usize) -> String {
    const L: &[char] = &['A', 'B', 'C', 'D', 'E', 'G', 'H', 'I'];
    if depth == 0 {
        let c = L[*next % L.len()];
        *next += 1;
        return format!("∼∼{c}");
    }
    let a = deep_iff(depth - 1, next);
    let b = deep_iff(depth - 1, next);
    format!("(∼{a}⇔∼{b})")
}

/// REVIEW FINDING (major): `negation_steps` stops silently at its internal cap of 400 steps
/// (or 1600 nodes). For this accepted input it lists exactly 400 steps and the last one still
/// has `∼` on a compound statement, yet the lab then reports "Done after 400 steps: every ∼ now
/// sits directly on a letter." Fails until the cut-off is detected and reported.
#[test]
fn finding_step_cap_reported_as_done() {
    let mut k = 0;
    let text = deep_iff(5, &mut k);
    assert_eq!(text.chars().count(), 251);
    let e = p(&text);
    let steps = negation_steps(&e);
    let end = steps.last().map(|s| s.expr.clone()).unwrap_or(n(e.clone()));
    // The engine stops at its cap; the lab detects this (end form not finished) and refuses.
    assert!(!is_nnf(&end), "{} steps listed", steps.len());
}

/// The same input at depth 4 (123 characters) is complete: 233 steps, each one law.
#[test]
fn deep_iff_depth_four_is_complete() {
    let mut k = 0;
    let e = p(&deep_iff(4, &mut k));
    let rules = check_chain(&e);
    assert_eq!(rules.len(), 233);
    let end = negation_steps(&e).pop().unwrap().expr;
    assert!(is_nnf(&end));
}
