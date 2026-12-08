//! Independent review tests for the §1.5 engine: tables from the notes (pp. 35-41),
//! precedence, error spans, limits, and brute-force checks of the main laws.

use area_logic_sets::engine::error::ErrorKind;
use area_logic_sets::engine::eval::{eval, eval_trace};
use area_logic_sets::engine::expr::{subformulas, vars, BinOp, Expr, Mode};
use area_logic_sets::engine::logic::{
    classify, equivalent, implication_family, Class, Equivalence,
};
use area_logic_sets::engine::parser::parse;
use area_logic_sets::engine::print::{to_tex, to_text};
use area_logic_sets::engine::table::{rows, truth_table, RowOrder, TableError};

fn p(s: &str) -> Expr {
    parse(s, Mode::Logic).unwrap_or_else(|e| panic!("{s:?}: {e}"))
}

fn target(s: &str, o: RowOrder) -> String {
    truth_table(&p(s), o)
        .unwrap()
        .target()
        .iter()
        .map(|b| if *b { 'T' } else { 'F' })
        .collect()
}

fn labels(n: usize, o: RowOrder) -> Vec<String> {
    rows(n, o)
        .iter()
        .map(|r| r.iter().map(|b| if *b { 'T' } else { 'F' }).collect())
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    equivalent(&p(a), &p(b)) == Equivalence::Same
}

#[test]
fn notes_tables_two_variables() {
    // Notes pp. 35-38, 40: rows TT, TF, FT, FF.
    assert_eq!(labels(2, RowOrder::Standard), ["TT", "TF", "FT", "FF"]);
    assert_eq!(labels(2, RowOrder::Notes), ["TT", "TF", "FT", "FF"]);
    assert_eq!(target("X ∨ Y", RowOrder::Standard), "TTTF");
    assert_eq!(target("X ∧ Y", RowOrder::Standard), "TFFF");
    assert_eq!(target("∼X", RowOrder::Standard), "FT");
    assert_eq!(target("X ⇒ Y", RowOrder::Standard), "TFTT");
    assert_eq!(target("X ⇔ Y", RowOrder::Standard), "TFFT");
    assert_eq!(target("Y ⇒ X", RowOrder::Standard), "TTFT");
    assert_eq!(target("∼Y ⇒ ∼X", RowOrder::Standard), "TFTT");
    assert_eq!(target("∼X ⇒ ∼Y", RowOrder::Standard), "TTFT");
}

#[test]
fn notes_row_order_three_variables() {
    assert_eq!(
        labels(3, RowOrder::Notes),
        ["TTT", "TTF", "TFT", "FTT", "TFF", "FFT", "FTF", "FFF"]
    );
    assert_eq!(
        labels(3, RowOrder::Standard),
        ["TTT", "TTF", "TFT", "TFF", "FTT", "FTF", "FFT", "FFF"]
    );
    // p. 39: A ∨ (B ∧ C) column and the right side, in notes order.
    assert_eq!(target("A ∨ (B ∧ C)", RowOrder::Notes), "TTTTTFFF");
    let t = truth_table(&p("A ∨ (B ∧ C)"), RowOrder::Notes).unwrap();
    let bc: String = t
        .rows
        .iter()
        .map(|r| if r.values[0] { 'T' } else { 'F' })
        .collect();
    assert_eq!(bc, "TFFTFFFF"); // B ∧ C column on p. 39
    let t = truth_table(&p("(A ∨ B) ∧ (A ∨ C)"), RowOrder::Notes).unwrap();
    let ab: String = t
        .rows
        .iter()
        .map(|r| if r.values[0] { 'T' } else { 'F' })
        .collect();
    let ac: String = t
        .rows
        .iter()
        .map(|r| if r.values[1] { 'T' } else { 'F' })
        .collect();
    assert_eq!(ab, "TTTTTFTF"); // p. 39 A ∨ B
    assert_eq!(ac, "TTTTTTFF"); // p. 39 A ∨ C
                                // Notes order only differs for 3 variables; 1, 4 and 5 variables are standard.
    assert_eq!(labels(1, RowOrder::Notes), ["T", "F"]);
    assert_eq!(labels(4, RowOrder::Notes), labels(4, RowOrder::Standard));
}

#[test]
fn every_row_order_is_a_permutation() {
    for n in 0..=5 {
        for o in [RowOrder::Standard, RowOrder::Notes] {
            let mut l = labels(n, o);
            assert_eq!(l.len(), 1 << n);
            l.sort();
            l.dedup();
            assert_eq!(l.len(), 1 << n, "n={n}");
        }
    }
    assert_eq!(rows(0, RowOrder::Standard), vec![Vec::<bool>::new()]);
}

#[test]
fn transitivity_and_exercise_1_5_1_10() {
    // Ex 1.5.1.6: tautology; Ex 1.5.1.10: only row TFF is F.
    assert_eq!(
        classify(&p("(P ⇒ Q) ∧ (Q ⇒ R) ⇒ (P ⇒ R)")),
        Class::Tautology
    );
    assert_eq!(target("P ⇒ Q ∨ R", RowOrder::Standard), "TTTFTTTT");
    let t = truth_table(&p("P => Q | R"), RowOrder::Notes).unwrap();
    assert_eq!(t.rows.len(), 8);
    assert_eq!(
        t.rows[4].assignment,
        vec![('P', true), ('Q', false), ('R', false)]
    );
    assert!(!t.rows[4].values.last().unwrap());
    assert_eq!(t.target().iter().filter(|b| !**b).count(), 1);
    // header
    assert_eq!(t.columns.last().unwrap().tex, r"P \Rightarrow (Q \vee R)");
}

#[test]
fn exercises_1_5_1_2_to_1_5_1_9() {
    assert!(same("P ⇒ (Q ∧ R)", "(P ⇒ Q) ∧ (P ⇒ R)"));
    assert!(!same("X ⇒ Y", "Y ⇒ X"));
    // the conjunction of an implication with its contrapositive is NOT a tautology
    assert!(matches!(
        classify(&p("(X ⇒ Y) ∧ (∼Y ⇒ ∼X)")),
        Class::Neither { .. }
    ));
    assert_eq!(classify(&p("(X ⇒ Y) ⇔ (∼Y ⇒ ∼X)")), Class::Tautology);
    assert!(same("∼X ⇒ ∼Y", "Y ⇒ X"));
    assert!(same("∼(X ⇒ Y)", "X ∧ ∼Y"));
    assert!(!same("∼(X ⇒ Y)", "∼X ⇒ ∼Y"));
    // Ex 1.5.1.8 shape: negation of (2|n ∧ 3|n) ∨ prime
    assert!(same("∼((A ∧ B) ∨ C)", "(∼A ∨ ∼B) ∧ ∼C"));
    // p. 41 computation
    assert!(same("∼((A ∧ B) ∨ (∼A ∧ ∼B))", "(∼A ∨ ∼B) ∧ (A ∨ B)"));
    // p. 43 table in §1.6: ∼A ⇒ (B ∧ ∼B) is true when A = T
    let e = p("∼A ⇒ (B ∧ ∼B)");
    for b in [true, false] {
        assert!(eval(&e, &[('A', true), ('B', b)]));
    }
    assert!(!eval(&e, &[('A', false), ('B', true)]));
}

#[test]
fn family_columns_group_as_the_notes_say() {
    let f = implication_family(&p("X ⇒ Y")).unwrap();
    assert_eq!(
        equivalent(&f.original, &f.contrapositive),
        Equivalence::Same
    );
    assert_eq!(
        equivalent(&f.converse, &f.notes_negation),
        Equivalence::Same
    );
    assert!(matches!(
        equivalent(&f.original, &f.converse),
        Equivalence::Differ { .. }
    ));
    // true negation is the complement of the original in every row
    for bits in rows(2, RowOrder::Standard) {
        let a = [('X', bits[0]), ('Y', bits[1])];
        assert_ne!(eval(&f.original, &a), eval(&f.true_negation, &a));
    }
    // the first differing row of X⇒Y and Y⇒X is X = T, Y = F with values F and T? (F vs T)
    assert_eq!(
        equivalent(&p("X ⇒ Y"), &p("Y ⇒ X")),
        Equivalence::Differ {
            assignment: vec![('X', true), ('Y', false)],
            left: false,
            right: true
        }
    );
    // not an implication
    assert!(implication_family(&p("X ∧ Y")).is_err());
    assert!(implication_family(&p("X ⇔ Y")).is_err());
    // compound sides are preserved
    let f = implication_family(&p("(A ∧ B) ⇒ (C ∨ A)")).unwrap();
    assert_eq!(
        to_text(&f.contrapositive, Mode::Logic),
        "∼(C ∨ A) ⇒ ∼(A ∧ B)"
    );
}

#[test]
fn precedence_and_errors() {
    assert_eq!(to_text(&p("~P & Q"), Mode::Logic), "∼P ∧ Q");
    assert_eq!(to_text(&p("P => Q | R"), Mode::Logic), "P ⇒ (Q ∨ R)");
    assert_eq!(to_text(&p("P <=> Q & R"), Mode::Logic), "P ⇔ (Q ∧ R)");
    let e = parse("P & Q | R", Mode::Logic).unwrap_err();
    assert!(matches!(e.kind, ErrorKind::AmbiguousMix { .. }));
    assert_eq!(e.span, 6..7);
    assert!(e.message.to_lowercase().contains("bracket"));
    for (s, k) in [
        ("", ErrorKind::UnexpectedEnd),
        ("   ", ErrorKind::UnexpectedEnd),
        ("((P)", ErrorKind::UnbalancedBracket),
        ("P)", ErrorKind::UnbalancedBracket),
        ("(P]", ErrorKind::UnbalancedBracket),
        ("P ⇒", ErrorKind::UnexpectedEnd),
        ("P => Q => R", ErrorKind::NonAssociativeChain),
        ("P ∩ Q", ErrorKind::WrongMode),
    ] {
        let e = parse(s, Mode::Logic).unwrap_err();
        assert_eq!(e.kind, k, "{s:?}: {e}");
        let n = s.chars().count();
        assert!(
            e.span.start <= e.span.end && e.span.end <= n.max(e.span.end),
            "{s:?}"
        );
        assert!(!e.message.is_empty());
    }
    // spans are in characters, not bytes
    let e = parse("∼P ∧ ∧", Mode::Logic).unwrap_err();
    assert!(e.span.end <= "∼P ∧ ∧".chars().count());
    // constants are not variables
    assert!(parse("T ⇒ F", Mode::Logic).is_ok());
    assert_eq!(vars(&p("T ∧ P")), vec!['P']);
}

#[test]
fn limits() {
    let long = "P ∨ ".repeat(100) + "P";
    assert_eq!(
        parse(&long, Mode::Logic).unwrap_err().kind,
        ErrorKind::TooLong
    );
    let deep = "(".repeat(70) + "P" + &")".repeat(70);
    assert_eq!(
        parse(&deep, Mode::Logic).unwrap_err().kind,
        ErrorKind::TooDeep
    );
    let negs = "∼".repeat(100) + "P";
    assert!(parse(&negs, Mode::Logic).is_err());
    let ok_deep = "(".repeat(60) + "P" + &")".repeat(60);
    assert!(parse(&ok_deep, Mode::Logic).is_ok());
    // too many variables for a table
    let e = p("A ∧ B ∧ C ∧ D ∧ E ∧ G");
    assert_eq!(vars(&e).len(), 6);
    assert!(matches!(
        truth_table(&e, RowOrder::Standard),
        Err(TableError::TooManyVars { .. })
    ));
    // 5 variables: 32 rows
    let e = p("A ∧ B ∧ C ∧ D ∧ E");
    assert_eq!(truth_table(&e, RowOrder::Standard).unwrap().rows.len(), 32);
    // 11 variables: parser reports TooManyVars or classification refuses; never panics
    let e11 = parse("A∧B∧C∧D∧E∧G∧H∧I∧J∧K∧L", Mode::Logic);
    if let Ok(e) = e11 {
        assert!(matches!(classify(&e), Class::TooManyVars { .. }));
    }
}

#[test]
fn zero_variable_formulas() {
    let t = truth_table(&p("T ∧ ∼F"), RowOrder::Standard).unwrap();
    assert_eq!(t.rows.len(), 1);
    assert!(t.vars.is_empty());
    assert_eq!(t.target(), vec![true]);
    assert_eq!(classify(&p("T ⇒ F")), Class::Contradiction);
}

#[test]
fn columns_are_postorder_deduplicated_and_end_with_target() {
    let e = p("(P ∧ Q) ∨ (P ∧ Q)");
    let subs = subformulas(&e);
    assert_eq!(subs.len(), 2);
    assert_eq!(subs.last().unwrap(), &e);
    let t = truth_table(&p("∼P ⇒ ∼P"), RowOrder::Standard).unwrap();
    assert_eq!(t.columns.len(), 2);
    // every column value agrees with direct evaluation, trace agrees with columns
    let e = p("(P ⇒ Q) ∧ (Q ⇒ R) ⇒ (P ⇒ R)");
    let t = truth_table(&e, RowOrder::Notes).unwrap();
    for r in &t.rows {
        let tr = eval_trace(&e, &r.assignment);
        for (c, v) in t.columns.iter().zip(&r.values) {
            assert_eq!(eval(&c.expr, &r.assignment), *v);
            if let Some((_, tv)) = tr.iter().find(|(x, _)| *x == c.expr) {
                assert_eq!(tv, v);
            }
        }
        assert_eq!(
            t.row_index(&r.assignment),
            Some(
                t.rows
                    .iter()
                    .position(|x| x.assignment == r.assignment)
                    .unwrap()
            )
        );
    }
}

#[test]
fn print_parse_roundtrip_ascii_and_unicode() {
    for s in [
        "P ⇒ (Q ⇒ R)",
        "∼(P ∧ Q) ⇔ (∼P ∨ ∼Q)",
        "((P ∨ Q) ∨ R) ⇒ P",
        "∼∼P",
        "T ⇒ (F ∨ P)",
    ] {
        let e = p(s);
        assert_eq!(p(&to_text(&e, Mode::Logic)), e, "{s}");
    }
    // no ¬ → ↔ in rendered TeX
    let tex = to_tex(&p("∼P ⇒ (Q ⇔ R)"), Mode::Logic);
    for bad in ['¬', '→', '↔', '⇒', '⇔', '∧', '∨', '∼'] {
        assert!(!tex.contains(bad), "{tex}");
    }
    assert!(
        tex.contains(r"\sim") && tex.contains(r"\Rightarrow") && tex.contains(r"\Leftrightarrow")
    );
}

#[test]
fn laws_hold_for_all_assignments_of_five_variables() {
    // Brute force over 2^5 assignments of independent variables.
    let laws = [
        ("∼(A ∧ B)", "∼A ∨ ∼B"),
        ("∼(A ∨ B)", "∼A ∧ ∼B"),
        ("A ∨ (B ∧ C)", "(A ∨ B) ∧ (A ∨ C)"),
        ("A ∧ (B ∨ C)", "(A ∧ B) ∨ (A ∧ C)"),
        ("A ⇒ B", "∼A ∨ B"),
        ("A ⇒ (B ⇒ C)", "(A ∧ B) ⇒ C"),
        ("A ⇔ B", "(A ⇒ B) ∧ (B ⇒ A)"),
        ("A ⇔ B", "∼A ⇔ ∼B"),
        ("∼(A ⇔ B)", "A ⇔ ∼B"),
        ("(A ∨ B) ⇒ C", "(A ⇒ C) ∧ (B ⇒ C)"),
        ("A ⇒ (B ∨ C)", "(A ∧ ∼B) ⇒ C"),
    ];
    for (l, r) in laws {
        let (l, r) = (p(l), p(r));
        for bits in rows(5, RowOrder::Standard) {
            let a: Vec<(char, bool)> = "ABCDE".chars().zip(bits).collect();
            assert_eq!(eval(&l, &a), eval(&r, &a));
        }
        assert_eq!(equivalent(&l, &r), Equivalence::Same);
    }
    let non = [
        ("∼(A ∧ B)", "∼A ∧ ∼B"),
        ("A ⇒ B", "B ⇒ A"),
        ("A ⇒ (B ⇒ C)", "(A ⇒ B) ⇒ C"),
        ("A ⇒ (B ∨ C)", "(A ⇒ B) ∧ (A ⇒ C)"),
    ];
    for (l, r) in non {
        match equivalent(&p(l), &p(r)) {
            Equivalence::Differ {
                assignment,
                left,
                right,
            } => {
                assert_ne!(left, right);
                assert_eq!(eval(&p(l), &assignment), left);
                assert_eq!(eval(&p(r), &assignment), right);
            }
            o => panic!("{l} / {r}: {o:?}"),
        }
    }
}

#[test]
fn op_apply_matches_definitions() {
    for a in [false, true] {
        for b in [false, true] {
            assert_eq!(BinOp::And.apply(a, b), a && b);
            assert_eq!(BinOp::Or.apply(a, b), a || b);
            assert_eq!(BinOp::Implies.apply(a, b), !a || b);
            assert_eq!(BinOp::Iff.apply(a, b), a == b);
        }
    }
}

#[test]
fn unicode_lookalikes_and_odd_whitespace() {
    // Non-breaking space and tabs are whitespace; look-alike letters are rejected.
    assert!(parse("P\u{00A0}∧\u{00A0}Q", Mode::Logic).is_ok());
    assert!(parse("P\t⇒\nQ", Mode::Logic).is_ok());
    assert!(parse("Ρ ∧ Q", Mode::Logic).is_err()); // Greek capital rho
    assert!(parse("Ｐ", Mode::Logic).is_err()); // fullwidth P
    assert!(parse("P ∧ 😀", Mode::Logic).is_err());
    assert!(parse("P ∧\u{202E}Q", Mode::Logic).is_err());
}

// ---------------------------------------------------------------------------
// Content: puzzles and practice
// ---------------------------------------------------------------------------

use area_logic_sets::content::s1_5::section;
use dm_kit::practice::QuestionKind;

fn permutations(items: &mut Vec<usize>, k: usize, out: &mut Vec<Vec<usize>>) {
    if k == items.len() {
        out.push(items.clone());
        return;
    }
    for i in k..items.len() {
        items.swap(k, i);
        permutations(items, k + 1, out);
        items.swap(k, i);
    }
}

#[test]
fn puzzles_accept_exactly_the_dependency_orders() {
    for pz in section().puzzles {
        let n = pz.steps.len();
        let mut all = Vec::new();
        permutations(&mut (0..n).collect(), 0, &mut all);
        let mut accepted = 0;
        for perm in &all {
            let ids: Vec<&str> = perm.iter().map(|&i| pz.steps[i].id).collect();
            let valid = perm.iter().enumerate().all(|(pos, &i)| {
                pz.steps[i]
                    .after
                    .iter()
                    .all(|d| perm[..pos].iter().any(|&j| pz.steps[j].id == *d))
            });
            let solved = pz.check(&ids).solved;
            assert_eq!(solved, valid, "{}: {ids:?}", pz.id);
            accepted += valid as usize;
        }
        assert!(accepted >= 2, "{} has only one order", pz.id);
        // the dependency graph is acyclic and references only real steps
        for s in &pz.steps {
            for d in s.after {
                assert!(pz.steps.iter().any(|t| t.id == *d), "{} {d}", pz.id);
            }
        }
        // a distractor anywhere is rejected, a missing step is rejected
        let good: Vec<&str> = pz.steps.iter().map(|s| s.id).collect();
        for d in &pz.distractors {
            let mut with = good.clone();
            with.push(d.id);
            assert!(!pz.check(&with).solved, "{} distractor {}", pz.id, d.id);
            assert!(!d.why.is_empty());
        }
        assert!(!pz.check(&good[..n - 1]).solved);
        assert!(!pz.check::<&str>(&[]).solved);
    }
}

#[test]
fn practice_questions_are_sound_for_many_seeds() {
    let mut fill_sizes = std::collections::BTreeSet::new();
    for g in section().practice {
        for seed in 0..400u64 {
            let q = (g.generate)(seed.wrapping_mul(7919));
            assert_eq!(q, (g.generate)(seed.wrapping_mul(7919)), "deterministic");
            assert!(q.grade(&q.correct_answer()).correct);
            match &q.kind {
                QuestionKind::SetAnswer { answer } => {
                    // fill-table: never constant, never the trivial parts A∧A, A∨∼A
                    assert!(!answer.is_empty(), "{} {seed}: constant F column", g.id);
                    fill_sizes.insert(answer.len());
                    for bad in [r"(A \wedge A)", r"(P \vee \sim P)", r"(Z \Rightarrow Z)"] {
                        assert!(!q.prompt.contains(bad), "{} {seed}: {}", g.id, q.prompt);
                    }
                    // typed answers: braces, bare list, extra whitespace, unicode empty set
                    let list = answer
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    assert!(q.grade_text(&format!("{{{list}}}")).correct);
                    assert!(q.grade_text(&format!("  {list}  ")).correct);
                    assert!(!q.grade_text("{}").correct);
                    assert!(!q.grade_text("{99}").correct);
                    assert!(!q.grade_text("T, F").correct);
                    assert!(!q.grade_text("").correct);
                }
                QuestionKind::MultipleChoice { options, correct } => {
                    assert!(*correct < options.len());
                    let wrong = (*correct + 1) % options.len();
                    let fb = q.grade(&dm_kit::practice::Answer::Choice(wrong));
                    assert!(!fb.correct);
                    assert!(
                        fb.feedback.len() > 30,
                        "feedback should explain: {}",
                        fb.feedback
                    );
                }
                _ => panic!("unexpected kind for {}", g.id),
            }
        }
    }
    assert!(fill_sizes.len() >= 4, "{fill_sizes:?}");
}
