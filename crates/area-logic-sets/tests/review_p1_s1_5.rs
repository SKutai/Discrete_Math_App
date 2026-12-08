//! Independent review tests for the §1.5 P1 items: `engine::family` (compare, family_table),
//! practice G4 (implication family) and G5 (sentence kind), puzzle 3 (Ex 1.5.1.11, p. 43).
//! Expected values are computed here by hand-written code, not by the engine's own helpers.

use std::collections::BTreeSet;

use area_logic_sets::content::s1_5::section;
use area_logic_sets::engine::expr::{vars, BinOp, Expr, Mode};
use area_logic_sets::engine::family::{compare, family_table, CompareError, FamilyError, Role};
use area_logic_sets::engine::parser::parse;
use area_logic_sets::engine::print::to_tex;
use dm_kit::practice::{Question, QuestionKind};
use dm_kit::rng::Rng;

fn p(s: &str) -> Expr {
    parse(s, Mode::Logic).unwrap_or_else(|e| panic!("{s:?}: {e}"))
}

/// Own evaluator (does not use `engine::eval`).
fn ev(e: &Expr, a: &[(char, bool)]) -> bool {
    match e {
        Expr::Const(b) => *b,
        Expr::Var(c) => a.iter().find(|(v, _)| v == c).map(|x| x.1).unwrap(),
        Expr::Not(x) => !ev(x, a),
        Expr::Bin(op, x, y) => {
            let (x, y) = (ev(x, a), ev(y, a));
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

/// All assignments over `vs` in standard order (TT…, TF…, …, FF…).
fn all_rows(vs: &[char]) -> Vec<Vec<(char, bool)>> {
    let n = vs.len();
    (0..1usize << n)
        .map(|k| {
            vs.iter()
                .enumerate()
                .map(|(i, &v)| (v, (k >> (n - 1 - i)) & 1 == 0))
                .collect()
        })
        .collect()
}

fn union(a: &Expr, b: &Expr) -> Vec<char> {
    let s: BTreeSet<char> = vars(a).into_iter().chain(vars(b)).collect();
    s.into_iter().collect()
}

fn same_table(a: &Expr, b: &Expr) -> bool {
    all_rows(&union(a, b)).iter().all(|r| ev(a, r) == ev(b, r))
}

fn gen(id: &str, seed: u64) -> Question {
    let g = section()
        .practice
        .into_iter()
        .find(|g| g.id == id)
        .unwrap_or_else(|| panic!("generator {id}"));
    (g.generate)(seed)
}

/// `$...$` TeX of a logic formula back to ASCII input.
fn untex(s: &str) -> String {
    s.trim()
        .trim_matches('$')
        .replace(r"\Leftrightarrow", "<=>")
        .replace(r"\Rightarrow", "=>")
        .replace(r"\wedge", "&")
        .replace(r"\vee", "|")
        .replace(r"\sim", "~")
}

// ---------------------------------------------------------------------------
// engine::family::compare
// ---------------------------------------------------------------------------

#[test]
fn compare_rows_are_standard_order_and_values_are_right() {
    for (a, b) in [
        ("X => Y", "Y => X"),
        ("X => Y", "~Y => ~X"),
        ("P", "Q"),
        ("T", "F"),
        ("A | (B & C)", "(A | B) & (A | C)"),
        ("~(P & Q)", "~P & ~Q"),
        ("A & B & C & D & E", "E & D & C & B & A"),
        ("(P => Q) & (Q => R) => (P => R)", "T"),
    ] {
        let (l, r) = (p(a), p(b));
        let c = compare(&l, &r).unwrap();
        let vs = union(&l, &r);
        assert_eq!(c.vars, vs, "{a} / {b}");
        let expect = all_rows(&vs);
        assert_eq!(c.rows.len(), expect.len());
        for (row, asg) in c.rows.iter().zip(&expect) {
            assert_eq!(&row.assignment, asg);
            assert_eq!(row.left, ev(&l, asg));
            assert_eq!(row.right, ev(&r, asg));
        }
        assert_eq!(c.same(), same_table(&l, &r), "{a} / {b}");
    }
}

#[test]
fn compare_first_difference_by_hand() {
    // P vs Q: rows TT, TF, FT, FF; first difference P = T, Q = F with T vs F.
    let c = compare(&p("P"), &p("Q")).unwrap();
    let d = c.differing();
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].assignment, vec![('P', true), ('Q', false)]);
    assert!(d[0].left && !d[0].right);
    // wrong De Morgan ~(P & Q) vs ~P & ~Q: differ at TF and FT, agree at TT and FF
    let c = compare(&p("~(P & Q)"), &p("~P & ~Q")).unwrap();
    let flags: Vec<bool> = c.rows.iter().map(|r| r.differs()).collect();
    assert_eq!(flags, vec![false, true, true, false]);
}

#[test]
fn compare_limits_and_self() {
    let six = p("A & B & C & D & E & G");
    assert_eq!(
        compare(&six, &p("A")),
        Err(CompareError::TooManyVars { found: 6, max: 5 })
    );
    // 5 variables split across the two sides is fine
    let c = compare(&p("A & B & C"), &p("D | E")).unwrap();
    assert_eq!(c.rows.len(), 32);
    let mut rng = Rng::new(2024);
    let vs = ['A', 'B', 'C', 'D', 'E'];
    for _ in 0..200 {
        let a = area_logic_sets::engine::random::random_formula(&mut rng, &vs, 4);
        let c = compare(&a, &a).unwrap();
        assert!(c.same());
        let c = compare(&a, &Expr::not(a.clone())).unwrap();
        assert!(c.rows.iter().all(|r| r.differs()));
    }
}

// ---------------------------------------------------------------------------
// engine::family::family_table
// ---------------------------------------------------------------------------

fn col(t: &area_logic_sets::engine::family::FamilyTable, j: usize) -> String {
    t.rows
        .iter()
        .map(|r| if r.values[j] { 'T' } else { 'F' })
        .collect()
}

#[test]
fn family_of_x_implies_y_matches_notes_tables() {
    // Notes p. 36 (X ⇒ Y), p. 40 (Y ⇒ X and ∼Y ⇒ ∼X), rows TT, TF, FT, FF.
    let t = family_table(&p("X => Y")).unwrap();
    assert_eq!(col(&t, 0), "TFTT");
    assert_eq!(col(&t, 1), "TTFT");
    assert_eq!(col(&t, 2), "TFTT");
    assert_eq!(col(&t, 3), "TTFT");
    assert_eq!(col(&t, 4), "FTFF");
    assert_eq!(t.classes, [0, 1, 0, 1, 4]);
    assert_eq!(
        Role::ALL.map(|r| r.key()),
        [
            "original",
            "converse",
            "contrapositive",
            "notes-negation",
            "true-negation"
        ]
    );
    // the formulas, as the notes write them on p. 39
    assert_eq!(
        to_tex(t.expr(1), Mode::Logic),
        to_tex(&p("Y => X"), Mode::Logic)
    );
    assert_eq!(
        to_tex(t.expr(2), Mode::Logic),
        to_tex(&p("~Y => ~X"), Mode::Logic)
    );
    assert_eq!(
        to_tex(t.expr(3), Mode::Logic),
        to_tex(&p("~X => ~Y"), Mode::Logic)
    );
    assert_eq!(
        to_tex(t.expr(4), Mode::Logic),
        to_tex(&p("X & ~Y"), Mode::Logic)
    );
}

#[test]
fn family_classes_by_hand_on_odd_inputs() {
    // constants only: T ⇒ F. original F, converse T, contrapositive F, notes' negation T,
    // true negation T: so the true negation shares the converse's colour here.
    let t = family_table(&p("T => F")).unwrap();
    assert_eq!(t.rows.len(), 1);
    assert_eq!(t.rows[0].values, [false, true, false, true, true]);
    assert_eq!(t.classes, [0, 1, 0, 1, 1]);
    // X ⇒ X
    let t = family_table(&p("X => X")).unwrap();
    assert_eq!(t.classes, [0, 0, 0, 0, 4]);
    // a negated antecedent: ∼X ⇒ Y; contrapositive ∼Y ⇒ ∼∼X
    let t = family_table(&p("~X => Y")).unwrap();
    assert_eq!(t.classes, [0, 1, 0, 1, 4]);
    // nested implications, both bracketings
    for s in [
        "(X => Y) => Z",
        "X => (Y => Z)",
        "(P & Q) => R",
        "P => Q | R",
    ] {
        let e = p(s);
        let t = family_table(&e).unwrap();
        let vs = vars(&e);
        let Expr::Bin(BinOp::Implies, x, y) = &e else {
            panic!()
        };
        let (x, y) = ((**x).clone(), (**y).clone());
        let own = [
            e.clone(),
            Expr::implies(y.clone(), x.clone()),
            Expr::implies(Expr::not(y.clone()), Expr::not(x.clone())),
            Expr::implies(Expr::not(x.clone()), Expr::not(y.clone())),
            Expr::and(x, Expr::not(y)),
        ];
        for (k, asg) in all_rows(&vs).iter().enumerate() {
            assert_eq!(&t.rows[k].assignment, asg, "{s}");
            for j in 0..5 {
                assert_eq!(t.rows[k].values[j], ev(&own[j], asg), "{s} col {j}");
            }
        }
        for i in 0..5 {
            for j in 0..5 {
                assert_eq!(t.equal(i, j), same_table(&own[i], &own[j]), "{s} {i} {j}");
            }
            // class = first equal column
            let first = (0..5).find(|&k| same_table(&own[k], &own[i])).unwrap();
            assert_eq!(t.classes[i], first, "{s}");
        }
    }
}

#[test]
fn family_errors() {
    for s in ["X & Y", "X", "T", "~(X => Y)", "X <=> Y", "(X => Y) & Z"] {
        assert_eq!(
            family_table(&p(s)),
            Err(FamilyError::NotAnImplication),
            "{s}"
        );
    }
    assert!(family_table(&p("A & B & C => D | E")).is_ok());
    assert!(matches!(
        family_table(&p("A & B & C => D | E | G")),
        Err(FamilyError::TooManyVars { found: 6, max: 5 })
    ));
    assert!(matches!(
        family_table(&p("A & B & C & D & E & G => H & I & J & K")),
        Err(FamilyError::TooManyVars { found: 10, .. })
    ));
    // the parser refuses an 11th variable before the family sees it
    assert!(parse("A & B & C & D & E & G => H & I & J & K & L", Mode::Logic).is_err());
    // deep but legal nesting: no panic
    let deep = format!("{}X => Y{}", "(".repeat(60), ")".repeat(60));
    if let Ok(e) = parse(&deep, Mode::Logic) {
        let _ = family_table(&e);
    }
    let mut chain = String::from("X");
    for _ in 0..30 {
        chain = format!("({chain}) => X");
    }
    let t = family_table(&p(&chain)).unwrap();
    assert_eq!(t.rows.len(), 2);
}

#[test]
fn family_random_against_own_evaluator() {
    let mut rng = Rng::new(99);
    let vs = ['P', 'Q', 'R', 'S'];
    for _ in 0..300 {
        let x = area_logic_sets::engine::random::random_formula(&mut rng, &vs, 3);
        let y = area_logic_sets::engine::random::random_formula(&mut rng, &vs, 3);
        let e = Expr::implies(x.clone(), y.clone());
        let t = family_table(&e).unwrap();
        for r in &t.rows {
            let (a, b) = (ev(&x, &r.assignment), ev(&y, &r.assignment));
            assert_eq!(r.values, [!a || b, !b || a, b || !a, a || !b, a && !b]);
        }
    }
}

// ---------------------------------------------------------------------------
// Practice G4: implication family
// ---------------------------------------------------------------------------

enum Want {
    Converse,
    Contrapositive,
    NotesNegation,
    TrueNegation,
}

fn g4_parts(q: &Question) -> (Expr, Want, Vec<Expr>, usize) {
    let start = q.prompt.find("is $").unwrap() + 3;
    let end = q.prompt[start + 1..].find('$').unwrap() + start + 2;
    let original = p(&untex(&q.prompt[start..end]));
    let want = if q.prompt.contains("the converse") {
        Want::Converse
    } else if q.prompt.contains("the contrapositive") {
        Want::Contrapositive
    } else if q.prompt.contains("“negation”") {
        Want::NotesNegation
    } else if q.prompt.contains("logical negation") {
        Want::TrueNegation
    } else {
        panic!("{}", q.prompt)
    };
    let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
        panic!()
    };
    let opts = options.iter().map(|o| p(&untex(o))).collect();
    (original, want, opts, *correct)
}

#[test]
fn g4_three_seeds_by_hand() {
    // Worked by hand from the generated text (seeds 0, 1, 2).
    // seed 0: (X ∨ Y) ⇒ (Z ∧ W), contrapositive = ∼(Z ∧ W) ⇒ ∼(X ∨ Y)
    let (o, _, opts, c) = g4_parts(&gen("implication-family", 0));
    assert_eq!(o, p("(X | Y) => (Z & W)"));
    assert_eq!(opts[c], p("~(Z & W) => ~(X | Y)"));
    // seed 1: (A ∨ B) ⇒ D, notes' "negation" = ∼(A ∨ B) ⇒ ∼D
    let (o, _, opts, c) = g4_parts(&gen("implication-family", 1));
    assert_eq!(o, p("(A | B) => D"));
    assert_eq!(opts[c], p("~(A | B) => ~D"));
    // seed 2: (P ∨ Q) ⇒ S, contrapositive = ∼S ⇒ ∼(P ∨ Q)
    let (o, _, opts, c) = g4_parts(&gen("implication-family", 2));
    assert_eq!(o, p("(P | Q) => S"));
    assert_eq!(opts[c], p("~S => ~(P | Q)"));
}

#[test]
fn g4_every_seed_has_one_right_option_by_structure_and_table() {
    for seed in (0..500).chain([u64::MAX, u64::MAX - 1]) {
        let q = gen("implication-family", seed);
        let (o, want, opts, c) = g4_parts(&q);
        let Expr::Bin(BinOp::Implies, x, y) = &o else {
            panic!("seed {seed}: not an implication")
        };
        let (x, y) = ((**x).clone(), (**y).clone());
        let expect = match want {
            Want::Converse => Expr::implies(y, x),
            Want::Contrapositive => Expr::implies(Expr::not(y), Expr::not(x)),
            Want::NotesNegation => Expr::implies(Expr::not(x), Expr::not(y)),
            Want::TrueNegation => Expr::and(x, Expr::not(y)),
        };
        assert_eq!(opts.len(), 4, "seed {seed}");
        assert_eq!(opts[c], expect, "seed {seed}");
        for (i, e) in opts.iter().enumerate() {
            if i != c {
                assert!(!same_table(e, &expect), "seed {seed}: option {i}");
            }
        }
        let distinct: BTreeSet<String> = opts.iter().map(|e| to_tex(e, Mode::Logic)).collect();
        assert_eq!(distinct.len(), 4, "seed {seed}");
        assert!(q.grade(&q.correct_answer()).correct);
    }
}

/// Review finding: the prompt reads "Here X ⇒ Y is <formula>" while the formula itself may use
/// the letters X and Y (letter set X, Y, Z, W), e.g. seed 0: "Here X ⇒ Y is (X ∨ Y) ⇒ (Z ∧ W)",
/// and the explanation then says "∼Y ⇒ ∼X" with Y meaning Z ∧ W. Fails until fixed.
#[test]
#[ignore = "review finding P1-1.5 G4: schema letters X, Y clash with the formula's own X, Y"]
fn g4_schema_letters_do_not_clash_with_formula_letters() {
    for seed in 0..500 {
        let q = gen("implication-family", seed);
        let (o, ..) = g4_parts(&q);
        let vs = vars(&o);
        assert!(
            !vs.contains(&'X') && !vs.contains(&'Y'),
            "seed {seed}: {}",
            q.prompt
        );
    }
}

// ---------------------------------------------------------------------------
// Practice G5: sentence kinds, labelled by hand
// ---------------------------------------------------------------------------

#[test]
fn g5_every_sentence_labelled_by_hand() {
    // (start of sentence, our own label)
    let hand: [(&str, &str); 32] = [
        ("The number $91$ is divisible", "A statement"), // 91 = 7·13, true
        ("Every multiple of $6$", "A statement"),
        ("The number $51$ is prime", "A statement"), // false: 51 = 3·17
        ("The sum of two odd integers", "A statement"), // false
        ("$0$ is a natural number", "A statement"),  // true, 0 ∈ ℕ in the notes
        ("$7 + 8 = 15$", "A statement"),
        ("The square of every integer", "A statement"),
        ("There are exactly four primes", "A statement"), // 2, 3, 5, 7
        ("$x^2 = 49$", "A predicate"),
        ("$n$ is divisible by $5$", "A predicate"),
        ("$y + 4 > 10$", "A predicate"),
        ("$m$ is a prime number", "A predicate"),
        ("$k$ lies between", "A predicate"),
        ("Is $51$ a prime", "A question"),
        ("How many even numbers", "A question"),
        ("Which integers divide", "A question"),
        ("Does $7$ divide", "A question"),
        ("Factor $84$", "A command"),
        ("Show that the sum", "A command"),
        ("List the divisors", "A command"),
        ("Draw the truth table", "A command"),
        ("Truth tables are the most elegant", "An opinion"),
        ("The number $7$ is luckier", "An opinion"),
        ("Proofs by contradiction are more", "An opinion"),
        ("Seven is a beautiful", "An opinion"),
        ("Prime the over", "Nonsense"),
        ("Blorp", "Nonsense"),
        ("If seventeen then", "Nonsense"),
        ("Therefore of both", "Nonsense"),
        ("Every integer is even or odd", "A statement"),
        ("$z$ is an even integer", "A predicate"),
        ("Mathematics is more fun", "An opinion"),
    ];
    let mut seen = BTreeSet::new();
    for seed in 0..32u64 {
        let q = gen("sentence-kind", seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        assert_eq!(options.len(), 6);
        let body = q.prompt.split('“').nth(1).unwrap();
        let (k, (_, label)) = hand
            .iter()
            .enumerate()
            .find(|(_, (start, _))| body.starts_with(start))
            .unwrap_or_else(|| panic!("unknown sentence {body}"));
        assert_eq!(&options[*correct], label, "{body}");
        seen.insert(k);
    }
    assert_eq!(seen.len(), 32);
    // seeds 0, 1, 2 by hand
    for (seed, label) in [(0, "A statement"), (1, "A statement"), (2, "A question")] {
        let q = gen("sentence-kind", seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        assert_eq!(options[*correct], label);
    }
}

// ---------------------------------------------------------------------------
// Puzzle 3: Exercise 1.5.1.11 via the contrapositive
// ---------------------------------------------------------------------------

fn permutations(items: &[&'static str]) -> Vec<Vec<&'static str>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let x = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, x);
            out.push(p);
        }
    }
    out
}

#[test]
fn puzzle3_accepts_exactly_the_logically_valid_orders() {
    let z = section()
        .puzzles
        .into_iter()
        .find(|z| z.id == "square-even-contrapositive")
        .unwrap();
    let cite = z.cite.as_ref().unwrap();
    assert_eq!(
        (cite.section, cite.item, cite.page),
        ("1.5", Some("Exercise 1.5.1.11"), 43)
    );
    let ids: Vec<&'static str> = z.steps.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), 7);
    // our own dependency relation: the goal first; the contrapositive switch and the
    // even/odd dichotomy before "suppose a not even"; then square, not-even, conclude
    let pos = |o: &[&str], s: &str| o.iter().position(|x| *x == s).unwrap();
    let valid = |o: &[&str]| {
        let at = |s| pos(o, s);
        at("goal") == 0
            && at("contra") < at("suppose")
            && at("dichotomy") < at("suppose")
            && at("suppose") < at("square")
            && at("square") < at("not-even")
            && at("not-even") < at("conclude")
    };
    let mut solved = 0;
    for o in permutations(&ids) {
        let ok = z.check(&o).solved;
        assert_eq!(ok, valid(&o), "{o:?}");
        solved += ok as usize;
        if ok {
            // a distractor anywhere breaks it
            for d in &z.distractors {
                for k in 0..=o.len() {
                    let mut w: Vec<&str> = o.clone();
                    w.insert(k, d.id);
                    assert!(!z.check(&w).solved, "{w:?}");
                }
            }
            // dropping any step breaks it
            for k in 0..o.len() {
                let mut w = o.clone();
                w.remove(k);
                assert!(!z.check(&w).solved);
            }
        }
    }
    assert_eq!(solved, 2);
    let d: Vec<&str> = z.distractors.iter().map(|d| d.id).collect();
    assert_eq!(d, vec!["converse", "swap-negation"]);
}

#[test]
fn puzzle3_steps_say_what_the_maths_needs() {
    let z = section()
        .puzzles
        .into_iter()
        .find(|z| z.id == "square-even-contrapositive")
        .unwrap();
    let text = |id: &str| z.text_of(id).unwrap();
    // the contrapositive of "a² even ⇒ a even" swaps AND negates
    assert!(text("contra").contains(r"“$a$ is not even” $\Rightarrow$ “$a^2$ is not even”"));
    // the converse decoy proves a even ⇒ a² even
    assert!(text("converse").contains("$a = 2k$"));
    // the odd-square fact is Proposition 1.2.0.5 (notes p. 17-18: a odd ⇒ a² odd)
    assert!(text("square").contains("Proposition 1.2.0.5"));
    // the swap-negation decoy is ∼X ⇒ ∼Y with X = "a² even": keeps the order
    assert!(text("swap-negation").contains("“$a^2$ not even $\\Rightarrow$ $a$ not even”"));
}
