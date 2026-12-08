//! Printing. Fully bracketed except around ∼ and atoms; output parses back to the same tree.

use super::expr::{BinOp, Expr, Mode};

/// KaTeX source, e.g. `P \Rightarrow (Q \vee R)` or `(A \cup B)^{U}`.
pub fn to_tex(e: &Expr, mode: Mode) -> String {
    let mut s = String::new();
    go(e, mode, true, &mut s);
    s
}

/// Plain Unicode text, e.g. `P ⇒ (Q ∨ R)` or `(A ∪ B)^U`.
pub fn to_text(e: &Expr, mode: Mode) -> String {
    let mut s = String::new();
    go(e, mode, false, &mut s);
    s
}

fn op_tex(op: BinOp, mode: Mode) -> &'static str {
    match (op, mode) {
        (BinOp::And, Mode::Logic) => r"\wedge",
        (BinOp::And, Mode::Set) => r"\cap",
        (BinOp::Or, Mode::Logic) => r"\vee",
        (BinOp::Or, Mode::Set) => r"\cup",
        (BinOp::Implies, _) => r"\Rightarrow",
        (BinOp::Iff, _) => r"\Leftrightarrow",
        (BinOp::Diff, _) => "-",
        (BinOp::SymDiff, _) => r"\,\Delta\,",
    }
}

fn go(e: &Expr, mode: Mode, tex: bool, out: &mut String) {
    match e {
        Expr::Const(b) => out.push_str(match (mode, b, tex) {
            (Mode::Logic, true, _) => "T",
            (Mode::Logic, false, _) => "F",
            (Mode::Set, true, _) => "U",
            (Mode::Set, false, true) => r"\varnothing",
            (Mode::Set, false, false) => "∅",
        }),
        Expr::Var(c) => out.push(*c),
        Expr::Not(a) => match mode {
            Mode::Logic => {
                out.push_str(if tex { r"\sim " } else { "∼" });
                child(a, mode, tex, out, false);
            }
            Mode::Set => {
                // Postfix complement: a complement of a complement is bracketed.
                child(a, mode, tex, out, true);
                out.push_str(if tex { "^{U}" } else { "^U" });
            }
        },
        Expr::Bin(op, a, b) => {
            child(a, mode, tex, out, false);
            out.push(' ');
            out.push_str(if tex {
                op_tex(*op, mode)
            } else {
                op.symbol(mode)
            });
            out.push(' ');
            child(b, mode, tex, out, false);
        }
    }
}

/// Print a child, bracketed when it is a binary node, or a complement under a complement.
fn child(e: &Expr, mode: Mode, tex: bool, out: &mut String, under_complement: bool) {
    let wrap = match e {
        Expr::Bin(..) => true,
        Expr::Not(_) => under_complement,
        _ => false,
    };
    if wrap {
        out.push('(');
    }
    go(e, mode, tex, out);
    if wrap {
        out.push(')');
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::parse;

    fn t(s: &str, m: Mode) -> (String, String) {
        let e = parse(s, m).unwrap();
        (to_tex(&e, m), to_text(&e, m))
    }

    #[test]
    fn logic_printing() {
        let (tex, text) = t("P => Q | R", Mode::Logic);
        assert_eq!(tex, r"P \Rightarrow (Q \vee R)");
        assert_eq!(text, "P ⇒ (Q ∨ R)");
        let (tex, _) = t("~~P & ~(Q | R)", Mode::Logic);
        assert_eq!(tex, r"\sim \sim P \wedge \sim (Q \vee R)");
        assert_eq!(t("T", Mode::Logic).1, "T");
    }

    #[test]
    fn set_printing() {
        let (tex, text) = t("((A | B)^U & C'') - {}", Mode::Set);
        assert_eq!(tex, r"((A \cup B)^{U} \cap (C^{U})^{U}) - \varnothing");
        assert_eq!(text, "((A ∪ B)^U ∩ (C^U)^U) − ∅");
        assert_eq!(t("A Δ B", Mode::Set).0, r"A \,\Delta\, B");
    }
}
