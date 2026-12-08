//! Review tests for Notes §2.1 (independent reviewer): edge cases and brute-force checks.

use area_logic_sets::content::s2_1;
use area_logic_sets::engine::builder::{list, subset_witness, Atom, CmpOp, Pred, Window};
use area_logic_sets::engine::roster::{parse_roster, power_set, power_set_list, product, SetVal};
use dm_kit::practice::{Answer, QuestionKind};

fn z(lo: i64, hi: i64) -> Window {
    Window::Z { lo, hi }
}

#[test]
fn notes_examples_and_exercises() {
    // Example 2.1.0.1
    let p = Pred::atom(Atom::SqCmp(CmpOp::Eq, 1));
    assert_eq!(list(&z(-30, 30), &p).unwrap(), vec![-1, 1]);
    let p = Pred::atom(Atom::Divides(4));
    assert_eq!(
        list(&Window::N { hi: 16 }, &p).unwrap(),
        vec![0, 4, 8, 12, 16]
    );
    // Ex 2.1.1.3: multiples of 3 up to 10 in N; even primes in Z; roots of x^2 = 4.
    let and = Pred::from_text(
        "A & B",
        [('A', Atom::Divides(3)), ('B', Atom::Cmp(CmpOp::Le, 10))],
    )
    .unwrap();
    assert_eq!(list(&Window::N { hi: 50 }, &and).unwrap(), vec![0, 3, 6, 9]);
    let even_prime = Pred::from_text("A & B", [('A', Atom::Prime), ('B', Atom::Even)]).unwrap();
    assert_eq!(list(&z(-100, 100), &even_prime).unwrap(), vec![2]);
    let r = Pred::atom(Atom::SqCmp(CmpOp::Eq, 4));
    assert_eq!(list(&z(-100, 100), &r).unwrap(), vec![-2, 2]);
    // Ex 2.1.1.5 (a): {x in Z : 1 <= x^2 <= 2} has 2 elements.
    let a = Pred::from_text(
        "A & B",
        [
            ('A', Atom::SqCmp(CmpOp::Ge, 1)),
            ('B', Atom::SqCmp(CmpOp::Le, 2)),
        ],
    )
    .unwrap();
    assert_eq!(list(&z(-50, 50), &a).unwrap(), vec![-1, 1]);
    // Prop 2.1.0.4
    let a4 = Pred::atom(Atom::SqCmp(CmpOp::Lt, 1000));
    assert_eq!(list(&Window::N { hi: 40 }, &a4).unwrap().len(), 32);
}

#[test]
fn zero_conventions() {
    let w = Window::N { hi: 5 };
    // 0 is in N and k | 0 for every nonzero k; "0 | x" is not written (Notes §1.1, Def. 1.1.0.5).
    assert_eq!(list(&w, &Pred::atom(Atom::Divides(3))).unwrap(), vec![0, 3]);
    assert!(list(&w, &Pred::atom(Atom::Divides(0))).unwrap().is_empty());
    assert!(Atom::parse("0 | x").is_err());
    assert_eq!(
        list(&z(-4, 4), &Pred::atom(Atom::Divides(-2))).unwrap(),
        vec![-4, -2, 0, 2, 4]
    );
    // 0 and 1 are not prime; negatives are not prime.
    assert_eq!(
        list(&z(-5, 12), &Pred::atom(Atom::Prime)).unwrap(),
        vec![2, 3, 5, 7, 11]
    );
    // Odd negatives are odd.
    assert_eq!(
        list(&z(-3, 0), &Pred::atom(Atom::Odd)).unwrap(),
        vec![-3, -1]
    );
}

#[test]
fn window_edges() {
    assert!(Window::N { hi: -1 }.values().is_err());
    assert_eq!(Window::N { hi: 0 }.values().unwrap(), vec![0]);
    assert_eq!(z(7, 7).values().unwrap(), vec![7]);
    assert!(z(0, 2000).values().is_ok()); // 2001 values
    assert!(z(0, 2001).values().is_err());
    assert!(z(i64::MIN, i64::MAX).values().is_err());
    assert!(z(i64::MIN, i64::MIN).values().is_err());
    assert!(Window::N { hi: i64::MAX }.values().is_err());
    // Near the largest allowed bound nothing overflows.
    let w = z(1_000_000_000 - 100, 1_000_000_000);
    let big = Pred::atom(Atom::SqCmp(CmpOp::Gt, i64::MAX));
    assert!(list(&w, &big).unwrap().is_empty());
    let pr = Pred::atom(Atom::Prime);
    let _ = list(&w, &pr).unwrap();
}

#[test]
fn atom_parser_junk() {
    for s in [
        "",
        " ",
        "|",
        "|x",
        "x|",
        "4|",
        "4 | y",
        "x",
        "x <",
        "x^2",
        "x^3 < 1",
        "x^20 < 3",
        "x < 1 < 2",
        "x = 99999999999999999999",
        "x < --1",
        "4 | x | x",
        "😀",
        "∣",
        "x²",
        "−",
        "x<=",
        "x>=>",
        "4|x ",
        "1000000001 | x",
    ] {
        let _ = Atom::parse(s);
    }
    assert!(Atom::parse("x < 99999999999").is_err());
    assert!(Atom::parse("1000000001 | x").is_err());
    assert_eq!(Atom::parse("x ≤ −2").unwrap(), Atom::Cmp(CmpOp::Le, -2));
    assert_eq!(Atom::parse("X^2 >= 4").unwrap(), Atom::SqCmp(CmpOp::Ge, 4));
    assert_eq!(Atom::parse("  EVEN ").unwrap(), Atom::Even);
    assert_eq!(Atom::parse("4∣x").unwrap(), Atom::Divides(4));
    // Keep both TeX and text printable round trip for the plain forms.
    for a in [
        Atom::Divides(4),
        Atom::Cmp(CmpOp::Lt, -3),
        Atom::SqCmp(CmpOp::Le, 10),
    ] {
        assert!(!a.to_tex().is_empty() && !a.to_text().is_empty());
        assert_eq!(Atom::parse(&a.to_text()).unwrap(), a, "{}", a.to_text());
    }
}

/// Brute force: subset_witness agrees with a direct search and with inclusion of the lists.
#[test]
fn subset_witness_brute_force() {
    let atoms = [
        Atom::Divides(2),
        Atom::Divides(3),
        Atom::Divides(4),
        Atom::Even,
        Atom::Odd,
        Atom::Prime,
        Atom::Cmp(CmpOp::Lt, 5),
        Atom::SqCmp(CmpOp::Le, 9),
    ];
    for w in [z(-12, 12), Window::N { hi: 30 }, z(3, 3)] {
        for a in atoms {
            for b in atoms {
                let (pa, pb) = (Pred::atom(a), Pred::atom(b));
                let la = list(&w, &pa).unwrap();
                let lb = list(&w, &pb).unwrap();
                let first = la.iter().copied().find(|x| !lb.contains(x));
                assert_eq!(subset_witness(&w, &pa, &pb).unwrap(), first, "{a:?} {b:?}");
            }
        }
    }
}

#[test]
fn rosters_edge_cases() {
    let c = parse_roster("{a, a, {a}, {a, b}}").unwrap();
    assert_eq!(c.card(), Some(3));
    assert_ne!(SetVal::Sym('a'), parse_roster("{a}").unwrap());
    let e = parse_roster("{}").unwrap();
    let ee = parse_roster("{∅}").unwrap();
    assert_eq!(e.card(), Some(0));
    assert_eq!(ee.card(), Some(1));
    assert_ne!(e, ee);
    // Ex 2.1.1.5 (d)-(g)
    assert_eq!(parse_roster("{{1,2},{3,4,5}}").unwrap().card(), Some(2));
    assert_eq!(parse_roster("{3,2,3,4}").unwrap().card(), Some(3));
    assert_eq!(parse_roster("{3,{3},{3,{3}}}").unwrap().card(), Some(3));
    // Order and repeats of inner sets do not matter.
    assert_eq!(parse_roster("{{a,b},{b,a,a}}").unwrap().card(), Some(1));
    // Ex 2.1.1.9: subsets of {∅,{∅}} are ∅, {∅}, {{∅}}, {∅,{∅}}.
    let s = parse_roster("{∅, {∅}}").unwrap();
    let p = power_set(&s).unwrap();
    assert_eq!(p.card(), Some(4));
    for t in ["{}", "{∅}", "{{∅}}", "{∅,{∅}}"] {
        assert!(p.contains(&parse_roster(t).unwrap()), "{t}");
    }
    // |P(S)| = 2^n for n = 0..=10, all members are subsets, members distinct.
    for n in 0..=10usize {
        let items: Vec<SetVal> = (0..n).map(|i| SetVal::Int(i as i64)).collect();
        let s = SetVal::set(items);
        let pl = power_set_list(&s).unwrap();
        assert_eq!(pl.len(), 1 << n);
        let ps = power_set(&s).unwrap();
        assert_eq!(ps.card(), Some(1 << n));
        for (_, t) in &pl {
            assert!(t.is_subset(&s));
        }
    }
    assert!(power_set(&SetVal::set((0..11).map(SetVal::Int))).is_err());
    // P(A) subset of P(B) iff A subset of B on all pairs of subsets of {1,2,3}.
    let full: Vec<(Vec<bool>, SetVal)> =
        power_set_list(&SetVal::set((1..=3).map(SetVal::Int))).unwrap();
    for (_, a) in &full {
        for (_, b) in &full {
            let pa = power_set(a).unwrap();
            let pb = power_set(b).unwrap();
            assert_eq!(pa.is_subset(&pb), a.is_subset(b));
        }
    }
    // Empty set is a subset of everything and an element of {∅}.
    assert!(e.is_subset(&s) && e.is_subset(&e) && ee.contains(&e));
    // Product sizes incl. empty.
    let ab = product(
        &parse_roster("{1,2,3}").unwrap(),
        &parse_roster("{3,4}").unwrap(),
    )
    .unwrap();
    assert_eq!(ab.card(), Some(6));
    assert_eq!(product(&e, &s).unwrap().card(), Some(0));
}

#[test]
fn roster_parser_junk() {
    for s in [
        "",
        "{",
        "}",
        "{{}",
        "{a,}",
        "{,a}",
        "{a b}",
        "{1 2}",
        "{a,,b}",
        "😀",
        "{😀}",
        "{∅∅}",
        "{{{{{{{{{{}}}}}}}}}}",
        "{a}{b}",
        "a",
        "{ }",
        "{-1}",
        "{99999999999999999999}",
        "{1}}",
    ] {
        let _ = parse_roster(s);
    }
    let deep = format!("{}{}", "{".repeat(5000), "}".repeat(5000));
    assert!(parse_roster(&deep).is_err());
    assert!(parse_roster(&"{a,".repeat(400)).is_err());
    assert!(parse_roster(&format!("{{{}}}", "a, ".repeat(200))).is_err()); // over 300 characters
    assert!(parse_roster(&format!("{{{}a}}", "a, ".repeat(50))).is_ok());
}

fn solve_check(seed: u64) {
    for g in s2_1::section().practice {
        let q = (g.generate)(seed);
        // Determinism.
        assert_eq!(q.prompt, (g.generate)(seed).prompt);
        match &q.kind {
            QuestionKind::SetAnswer { answer } => {
                // Typed in different shapes and with repeats.
                let mut t: Vec<String> = answer.iter().map(|x| x.to_string()).collect();
                t.reverse();
                t.push(t[0].clone());
                assert!(q.grade_text(&format!("{{{}}}", t.join(","))).correct);
                assert!(q.grade_text(&format!("{{ {} }}", t.join(" , "))).correct);
                // Dropping an element is wrong.
                let mut s = answer.clone();
                let first = *s.iter().next().unwrap();
                s.remove(&first);
                assert!(!q.grade(&Answer::Set(s)).correct);
                // Garbage never panics.
                for junk in [
                    "",
                    "{",
                    "}}",
                    "{a}",
                    "{1,,2}",
                    "😀",
                    &"9".repeat(500),
                    "{-}",
                ] {
                    let _ = q.grade_text(junk);
                }
            }
            QuestionKind::Numeric { answer } => {
                assert!(q.grade_text(&format!(" {answer} ")).correct);
                assert!(!q.grade_text("").correct);
                assert!(!q.grade_text("two").correct);
                assert!(!q.grade_text(&"9".repeat(40)).correct);
            }
            QuestionKind::SelectMany { options, correct } => {
                assert!(q.grade(&Answer::Choices(correct.clone())).correct);
                let none = std::collections::BTreeSet::new();
                assert!(!q.grade(&Answer::Choices(none)).correct);
                assert_eq!(options.len(), 5);
            }
            QuestionKind::Custom { sample_answer, .. } => {
                // P1 generators (power set, subset witness): graded by closure.
                assert!(q.grade_text(sample_answer).correct);
                assert!(!q.grade_text("").correct);
                for junk in ["{", "}}", "😀", "{1,,2}", "$x$", &"9".repeat(500)] {
                    let _ = q.grade_text(junk);
                }
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn generators_many_seeds() {
    for seed in 0..300 {
        solve_check(seed);
    }
    solve_check(u64::MAX);
    solve_check(0);
}

/// Prints three seeds per generator for hand-solving (run with --nocapture and --ignored).
#[test]
#[ignore]
fn dump_generators() {
    for g in s2_1::section().practice {
        for seed in [1u64, 2, 3, 77] {
            let q = (g.generate)(seed);
            println!(
                "== {} seed {seed}\n{}\n{:?}\n{}\n",
                g.id, q.prompt, q.kind, q.explanation
            );
        }
    }
}

#[test]
fn puzzle_order_validity() {
    // Every puzzle: all linear extensions of the dependency relation (random sample) are accepted,
    // and any order violating a dependency is rejected.
    for pz in s2_1::section().puzzles {
        let n = pz.steps.len();
        let mut seed = 12345u64;
        for _ in 0..300 {
            // random topological order
            let mut done: Vec<&str> = Vec::new();
            while done.len() < n {
                let avail: Vec<&str> = pz
                    .steps
                    .iter()
                    .filter(|s| !done.contains(&s.id) && s.after.iter().all(|d| done.contains(d)))
                    .map(|s| s.id)
                    .collect();
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                done.push(avail[(seed >> 33) as usize % avail.len()]);
            }
            assert!(pz.check(&done).solved, "{} {:?}", pz.id, done);
        }
        // Reverse of a valid order must fail when any dependency exists.
        let ids: Vec<&str> = pz.steps.iter().map(|s| s.id).collect();
        let mut rev = ids.clone();
        rev.reverse();
        assert!(!pz.check(&rev).solved, "{} reversed accepted", pz.id);
        // A distractor never solves.
        for d in &pz.distractors {
            let mut with = ids.clone();
            with.push(d.id);
            assert!(!pz.check(&with).solved, "{} distractor {}", pz.id, d.id);
        }
        // Incomplete never solves.
        assert!(!pz.check(&ids[..n - 1]).solved);
    }
}
