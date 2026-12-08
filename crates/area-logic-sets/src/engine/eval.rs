//! Evaluation of expressions under an assignment.

use super::expr::{subformulas, Expr};

/// Ordered `(variable, value)` pairs. Variables not listed evaluate to false.
pub type Assignment = Vec<(char, bool)>;

/// Value of `e` under `a`.
pub fn eval(e: &Expr, a: &[(char, bool)]) -> bool {
    match e {
        Expr::Const(b) => *b,
        Expr::Var(c) => a.iter().find(|(v, _)| v == c).is_some_and(|(_, b)| *b),
        Expr::Not(x) => !eval(x, a),
        Expr::Bin(op, x, y) => op.apply(eval(x, a), eval(y, a)),
    }
}

/// Value of every non-atomic subformula (post-order, as `subformulas`), ending with `e`.
pub fn eval_trace(e: &Expr, a: &[(char, bool)]) -> Vec<(Expr, bool)> {
    subformulas(e)
        .into_iter()
        .map(|s| {
            let v = eval(&s, a);
            (s, v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::expr::Mode;
    use crate::engine::parser::parse;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }

    #[test]
    fn basics() {
        let a = vec![('P', true), ('Q', false)];
        assert!(!eval(&p("P => Q"), &a));
        assert!(eval(&p("~P => Q"), &a));
        assert!(eval(&p("P <=> ~Q"), &a));
        assert!(eval(&p("T"), &[]));
        assert!(!eval(&p("R"), &a), "unknown variables are false");
    }

    #[test]
    fn trace_ends_with_whole_formula() {
        let e = p("(P & Q) => ~P");
        let tr = eval_trace(&e, &[('P', true), ('Q', true)]);
        assert_eq!(tr.len(), 3);
        assert_eq!(tr[0], (p("P & Q"), true));
        assert_eq!(tr[1], (p("~P"), false));
        assert_eq!(tr[2], (e, false));
        assert!(eval_trace(&p("P"), &[]).is_empty());
    }
}
