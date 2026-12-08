//! Brute-force cross-checks of the §1.5 engine against independent naive code,
//! plus the mandatory fuzz test. No external crates: a small LCG drives everything.

use area_logic_sets::engine::eval::eval;
use area_logic_sets::engine::expr::{vars, BinOp, Expr, Mode};
use area_logic_sets::engine::logic::{classify, equivalent, Class, Equivalence};
use area_logic_sets::engine::parser::{parse, parse_set_relation};
use area_logic_sets::engine::print::{to_tex, to_text};
use area_logic_sets::engine::table::{truth_table, RowOrder};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const LOGIC_VARS: [char; 4] = ['P', 'Q', 'R', 'S'];
const SET_VARS: [char; 4] = ['A', 'B', 'C', 'D'];

fn random_expr(r: &mut Lcg, mode: Mode, depth: usize) -> Expr {
    let names = if mode == Mode::Logic {
        LOGIC_VARS
    } else {
        SET_VARS
    };
    if depth == 0 || r.below(5) == 0 {
        return if r.below(8) == 0 {
            Expr::Const(r.below(2) == 0)
        } else {
            Expr::Var(names[r.below(names.len())])
        };
    }
    if r.below(4) == 0 {
        return Expr::not(random_expr(r, mode, depth - 1));
    }
    let ops: &[BinOp] = if mode == Mode::Logic {
        &[BinOp::And, BinOp::Or, BinOp::Implies, BinOp::Iff]
    } else {
        &[BinOp::And, BinOp::Or, BinOp::Diff, BinOp::SymDiff]
    };
    Expr::bin(
        ops[r.below(ops.len())],
        random_expr(r, mode, depth - 1),
        random_expr(r, mode, depth - 1),
    )
}

/// Independent evaluator over a bitmask (bit i = value of variable i of `names`).
fn naive(e: &Expr, names: &[char], mask: u32) -> bool {
    match e {
        Expr::Const(b) => *b,
        Expr::Var(c) => mask >> names.iter().position(|n| n == c).unwrap() & 1 == 1,
        Expr::Not(a) => !naive(a, names, mask),
        Expr::Bin(op, a, b) => {
            let (x, y) = (naive(a, names, mask), naive(b, names, mask));
            match op {
                BinOp::And => x & y,
                BinOp::Or => x | y,
                BinOp::Implies => !x | y,
                BinOp::Iff => x == y,
                BinOp::Diff => x & !y,
                BinOp::SymDiff => x ^ y,
            }
        }
    }
}

fn asg(names: &[char], mask: u32) -> Vec<(char, bool)> {
    names
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, mask >> i & 1 == 1))
        .collect()
}

#[test]
fn print_parse_roundtrip_both_modes() {
    let mut r = Lcg(1);
    for mode in [Mode::Logic, Mode::Set] {
        for _ in 0..2000 {
            let e = random_expr(&mut r, mode, 5);
            let text = to_text(&e, mode);
            assert_eq!(parse(&text, mode).as_ref(), Ok(&e), "{text}");
            // The TeX never contains unicode operators and is never empty.
            assert!(!to_tex(&e, mode).is_empty());
        }
    }
}

#[test]
fn eval_agrees_with_naive() {
    let mut r = Lcg(2);
    for _ in 0..1000 {
        let e = random_expr(&mut r, Mode::Logic, 4);
        for mask in 0..16 {
            assert_eq!(
                eval(&e, &asg(&LOGIC_VARS, mask)),
                naive(&e, &LOGIC_VARS, mask)
            );
        }
    }
}

#[test]
fn equivalent_and_classify_agree_with_naive() {
    let mut r = Lcg(3);
    for _ in 0..1000 {
        let a = random_expr(&mut r, Mode::Logic, 4);
        let b = random_expr(&mut r, Mode::Logic, 4);
        let names = LOGIC_VARS;
        let same_naive = (0..16).all(|m| naive(&a, &names, m) == naive(&b, &names, m));
        match equivalent(&a, &b) {
            Equivalence::Same => assert!(same_naive, "{a:?} {b:?}"),
            Equivalence::Differ {
                assignment,
                left,
                right,
            } => {
                assert!(!same_naive);
                assert_eq!(eval(&a, &assignment), left);
                assert_eq!(eval(&b, &assignment), right);
                assert_ne!(left, right);
            }
            Equivalence::TooManyVars { .. } => panic!("at most 4 variables"),
        }
        let vs = vars(&a);
        let n = vs.len();
        let vals: Vec<bool> = (0..1u32 << n).map(|m| naive(&a, &vs, m)).collect();
        match classify(&a) {
            Class::Tautology => assert!(vals.iter().all(|v| *v)),
            Class::Contradiction => assert!(vals.iter().all(|v| !*v)),
            Class::Neither { true_at, false_at } => {
                assert!(vals.iter().any(|v| *v) && vals.iter().any(|v| !*v));
                assert!(eval(&a, &true_at));
                assert!(!eval(&a, &false_at));
            }
            Class::TooManyVars { .. } => panic!("at most 4 variables"),
        }
    }
}

/// Ex 1.5.1.3: X ≡ Y exactly when X ⇔ Y is a tautology.
#[test]
fn equivalence_iff_biconditional_is_tautology() {
    let mut r = Lcg(4);
    let mut same = 0;
    for _ in 0..500 {
        let a = random_expr(&mut r, Mode::Logic, 3);
        let b = random_expr(&mut r, Mode::Logic, 3);
        let eq = equivalent(&a, &b) == Equivalence::Same;
        same += usize::from(eq);
        assert_eq!(eq, classify(&Expr::iff(a, b)) == Class::Tautology);
    }
    assert!(same > 0, "the sample should contain some equivalent pairs");
}

#[test]
fn truth_table_agrees_with_naive() {
    let mut r = Lcg(5);
    for order in [RowOrder::Standard, RowOrder::Notes] {
        for _ in 0..300 {
            let e = random_expr(&mut r, Mode::Logic, 4);
            let t = truth_table(&e, order).unwrap();
            assert_eq!(t.rows.len(), 1 << t.vars.len());
            for row in &t.rows {
                let mask = t.vars.iter().enumerate().fold(0u32, |m, (i, v)| {
                    m | (u32::from(row.assignment.iter().find(|(c, _)| c == v).unwrap().1) << i)
                });
                assert_eq!(*row.values.last().unwrap(), naive(&e, &t.vars, mask));
                for (c, v) in t.columns.iter().zip(&row.values) {
                    assert_eq!(naive(&c.expr, &t.vars, mask), *v);
                }
            }
        }
    }
}

fn fuzz_string(r: &mut Lcg) -> String {
    const PIECES: [&str; 40] = [
        "P", "Q", "A", "B", "T", "F", "U", "(", ")", "[", "]", "{", "}", "∼", "~", "!", "¬", "∧",
        "&", "/\\", "∨", "|", "\\/", "⇒", "=>", "->", "⇔", "<=>", "∩", "∪", "−", "-", "Δ", "∅",
        "^U", "'", "⊆", "=", " ", "and",
    ];
    let len = r.below(60);
    let mut s = String::new();
    for _ in 0..len {
        match r.below(10) {
            0 => {
                // arbitrary scalar value, including multi-byte characters
                let c = char::from_u32((r.next() % 0x2FFFF) as u32).unwrap_or('?');
                s.push(c);
            }
            1 => {
                // arbitrary bytes, decoded lossily
                let bytes: Vec<u8> = (0..r.below(6)).map(|_| r.next() as u8).collect();
                s.push_str(&String::from_utf8_lossy(&bytes));
            }
            _ => s.push_str(PIECES[r.below(PIECES.len())]),
        }
    }
    s
}

#[test]
fn fuzz_never_panics_and_results_are_consistent() {
    let mut r = Lcg(6);
    let mut oks = 0;
    for i in 0..20_000 {
        let s = fuzz_string(&mut r);
        let n = s.chars().count();
        for mode in [Mode::Logic, Mode::Set] {
            match parse(&s, mode) {
                Ok(e) => {
                    oks += 1;
                    let back = parse(&to_text(&e, mode), mode);
                    assert_eq!(back.as_ref(), Ok(&e), "{s:?}");
                }
                Err(err) => {
                    assert!(
                        err.span.start <= err.span.end && err.span.end <= n,
                        "{s:?} {err:?}"
                    );
                    assert!(!err.message.is_empty());
                }
            }
        }
        if i % 4 == 0 {
            if let Err(err) = parse_set_relation(&s) {
                assert!(err.span.start <= err.span.end && err.span.end <= n, "{s:?}");
            }
        }
    }
    assert!(
        oks > 100,
        "fuzz alphabet should produce some valid inputs ({oks})"
    );
}

#[test]
fn degenerate_inputs() {
    for s in [
        "",
        " ",
        "\n",
        "\0",
        "∼",
        "(",
        ")",
        "[",
        "]",
        "⇒",
        "^",
        "'",
        "{",
        "}",
        "\u{10FFFF}",
    ] {
        for m in [Mode::Logic, Mode::Set] {
            assert!(parse(s, m).is_err(), "{s:?}");
        }
    }
    assert!(parse("∅∅", Mode::Set).is_err());
    assert!(parse("P\u{0301}", Mode::Logic).is_err());
    let huge = "P".repeat(1_000_000);
    assert!(parse(&huge, Mode::Logic).is_err());
    let nested = "(".repeat(100_000) + &")".repeat(100_000);
    assert!(parse(&nested, Mode::Set).is_err());
    // at the length limit, a long valid chain parses
    let chain = vec!["P"; 150].join("∧");
    assert!(chain.chars().count() <= 300);
    assert!(parse(&chain, Mode::Logic).is_ok());
}
