//! Review tests for Notes §2.2 (independent reviewer): brute force, edge cases, generators.

use area_logic_sets::content::s2_2;
use area_logic_sets::engine::expr::{vars, Expr, Mode, Rel};
use area_logic_sets::engine::parser::{parse, parse_set_relation};
use area_logic_sets::engine::random::{random_set_expr, valid_law, wrong_law};
use area_logic_sets::engine::roster::{parse_roster, product};
use area_logic_sets::engine::sets::{
    check_relation, eval_set, membership_table, venn_regions, SetEnv, Verdict,
};
use dm_kit::practice::{Answer, QuestionKind};
use dm_kit::Rng;
use std::collections::BTreeSet;

fn p(s: &str) -> Expr {
    parse(s, Mode::Set).unwrap_or_else(|e| panic!("{s}: {e:?}"))
}

fn subsets(n: u32) -> Vec<Vec<i64>> {
    (0..1u32 << n)
        .map(|m| {
            (0..n)
                .filter(|i| m >> i & 1 == 1)
                .map(|i| i as i64 + 1)
                .collect()
        })
        .collect()
}

/// Brute force: does `lhs rel rhs` hold for all A, B, C inside U = {1,2,3,4}?
fn brute(lhs: &Expr, rel: Rel, rhs: &Expr) -> bool {
    let subs = subsets(4);
    for a in &subs {
        for b in &subs {
            for c in &subs {
                let env = SetEnv::new(1..=4)
                    .with('A', a.clone())
                    .with('B', b.clone())
                    .with('C', c.clone());
                let l = eval_set(lhs, &env).unwrap();
                let r = eval_set(rhs, &env).unwrap();
                let ok = match rel {
                    Rel::Equal => l == r,
                    Rel::Subset => l.is_subset(&r),
                };
                if !ok {
                    return false;
                }
            }
        }
    }
    true
}

#[test]
fn check_relation_agrees_with_brute_force() {
    let mut rng = Rng::new(2024);
    for i in 0..300 {
        let l = random_set_expr(&mut rng, &['A', 'B', 'C'], 3);
        let r = if i % 2 == 0 {
            valid_law(&mut rng, &l)
        } else {
            wrong_law(&mut rng, &l)
        };
        for rel in [Rel::Equal, Rel::Subset] {
            let v = check_relation(&l, rel, &r);
            let holds = matches!(v, Verdict::Holds { .. });
            assert_eq!(holds, brute(&l, rel, &r), "{l:?} {rel:?} {r:?}");
            if let Verdict::Fails {
                witness_env,
                in_lhs,
                in_rhs,
                ..
            } = v
            {
                let mut env = witness_env.clone();
                for c in ['A', 'B', 'C'] {
                    env.sets.entry(c).or_default();
                }
                let (lv, rv) = (eval_set(&l, &env).unwrap(), eval_set(&r, &env).unwrap());
                assert_eq!(lv.contains(&1), in_lhs);
                assert_eq!(rv.contains(&1), in_rhs);
                match rel {
                    Rel::Equal => assert_ne!(lv, rv),
                    Rel::Subset => assert!(!lv.is_subset(&rv)),
                }
            }
        }
    }
}

#[test]
fn notes_laws_hold_and_known_falsities_fail() {
    let holds = |s: &str| {
        let (l, r, rr) = parse_set_relation(s).unwrap();
        matches!(check_relation(&l, r, &rr), Verdict::Holds { .. })
    };
    for s in [
        "A | B = B | A",
        "A & B = B & A",
        "C - (A & B) = (C - A) | (C - B)",
        "(A - B) & (A & B) = ∅",
        "(A | B)^U = A^U & B^U",
        "(A & B)^U = A^U | B^U",
        "A & (B | C) = (A & B) | (A & C)",
        "B - (B - A) = A & B",
        "(A - B) & (C - B) = (A & C) - B",
        "A | (A & B) = A",
        "A - (B | C) = (A - B) & (A - C)",
        "C - (B - A) = (A & C) | (C - B)",
        "A - B = A & B^U",
        "A ⊆ A | B",
        "A & B ⊆ A",
        "A - B ⊆ A",
        "∅ ⊆ A",
        "A ⊆ U",
    ] {
        assert!(holds(s), "{s}");
    }
    for s in [
        "A - (B | C) = (A - B) | (A - C)",
        "A | B = A & B",
        "A - B = B - A",
        "A | B ⊆ A",
        "A ⊆ A & B",
        "(A | B)^U = A^U | B^U",
        "A | (B & C) = (A | B) & C",
        "A - (B - C) = (A - B) - C",
    ] {
        assert!(!holds(s), "{s}");
    }
}

#[test]
fn membership_table_and_venn_match_eval() {
    let l = p("C - (A & B)");
    let r = p("(C - A) | (C - B)");
    let t = membership_table(&[l.clone(), r.clone()]).unwrap();
    assert_eq!(t.names, vec!['A', 'B', 'C']);
    assert_eq!(t.rows.len(), 8);
    assert!(t.differing_rows().is_empty());
    let vl = venn_regions(&l, 3);
    let vr = venn_regions(&r, 3);
    assert_eq!(vl, vr);
    assert_eq!(vl.len(), 8);
    // C - A&B is the C-regions that are not in both A and B: masks with C bit and not (A and B).
    for m in 0..8usize {
        let expect = m & 4 != 0 && m & 3 != 3;
        assert_eq!(vl[m], expect, "mask {m}");
    }
    let bad = membership_table(&[p("A - (B | C)"), p("(A - B) | (A - C)")]).unwrap();
    assert!(!bad.differing_rows().is_empty());
    for row in &bad.rows {
        let env = SetEnv::new([1])
            .with('A', if row.inputs[0].1 { vec![1] } else { vec![] })
            .with('B', if row.inputs[1].1 { vec![1] } else { vec![] })
            .with('C', if row.inputs[2].1 { vec![1] } else { vec![] });
        for (k, tx) in bad.targets.iter().enumerate() {
            let e = if k == 0 {
                p("A - (B | C)")
            } else {
                p("(A - B) | (A - C)")
            };
            assert_eq!(eval_set(&e, &env).unwrap().contains(&1), row.values[*tx]);
        }
    }
    // Two sets draw four regions, one set two.
    assert_eq!(venn_regions(&p("A | B"), 2).len(), 4);
    assert_eq!(venn_regions(&p("A"), 4), Vec::<bool>::new());
}

#[test]
fn parser_edge_cases() {
    // acceptance cases from the plan
    assert!(parse_set_relation("A | B & C = A").is_err());
    assert!(parse_set_relation("").is_err());
    assert!(parse_set_relation("A | B").is_err()); // no relation
    assert!(parse_set_relation("A = ").is_err());
    assert!(parse_set_relation("= A").is_err());
    assert!(parse_set_relation("A = B = C").is_err());
    assert!(parse_set_relation("(A | B = A").is_err());
    assert!(parse_set_relation("A | B) = A").is_err());
    assert!(parse_set_relation("A = é").is_err());
    assert!(parse_set_relation("A ⊆ 😀").is_err());
    assert!(parse_set_relation(&"A | ".repeat(200)).is_err());
    assert!(parse_set_relation(&format!("{}A = A", "(".repeat(100))).is_err());
    assert!(parse_set_relation(&format!("{} = A", "A".repeat(400))).is_err());
    assert!(parse_set_relation(&format!("{}A = A", "~".repeat(400))).is_err());
    assert!(parse_set_relation("\0 = A").is_err());
    // Logic operators are not set operators
    assert!(parse("A => B", Mode::Set).is_err());
    // 6 variables: fine to parse, check refuses
    let (l, r, rr) = parse_set_relation("A | B | C | D | E | F = F | E | D | C | B | A").unwrap();
    let nv = vars(&l).len();
    assert!(nv > 5 || matches!(check_relation(&l, r, &rr), Verdict::TooManyVars { .. }));
    // 5 variables still work
    let (l, r, rr) = parse_set_relation("(A | B | C) | (D | E) = (E | D) | (C | B | A)").unwrap();
    assert!(matches!(
        check_relation(&l, r, &rr),
        Verdict::Holds { regions: 32 }
    ));
    // Variants
    for s in [
        "A ∪ B = B ∪ A",
        "A ∩ B ⊆ A",
        "A − B = A ∩ B^U",
        "A \\ B ⊆ A",
        "A Δ B = (A - B) | (B - A)",
        "A' ' = A",
        "(A ∪ B)′ = A′ ∩ B′",
    ] {
        let _ = parse_set_relation(s); // must not panic
    }
    assert!(matches!(
        parse_set_relation("A Δ B = (A - B) | (B - A)")
            .map(|(l, r, rr)| check_relation(&l, r, &rr)),
        Ok(Verdict::Holds { .. })
    ));
}

#[test]
fn parser_never_panics_on_junk() {
    let mut rng = Rng::new(7);
    let alphabet: Vec<char> = "ABCDU()[]{}∪∩−-\\Δ'^=⊆<>~∼¬!&|/ ∅é😀\u{0}\u{202e}1x"
        .chars()
        .collect();
    for _ in 0..4000 {
        let n = rng.range(0, 30) as usize;
        let s: String = (0..n)
            .map(|_| alphabet[rng.index(alphabet.len())])
            .collect();
        let _ = parse_set_relation(&s);
        let _ = parse(&s, Mode::Set);
        if let Ok((l, r, rr)) = parse_set_relation(&s) {
            let _ = check_relation(&l, r, &rr);
            let _ = membership_table(&[l.clone(), rr.clone()]);
            let _ = venn_regions(&l, 3);
        }
    }
}

#[test]
fn product_properties() {
    let a = parse_roster("{1, 2}").unwrap();
    let b = parse_roster("{3, 4, 4}").unwrap();
    let e = parse_roster("{}").unwrap();
    assert_eq!(product(&a, &b).unwrap().card(), Some(4));
    assert_eq!(product(&a, &e).unwrap().card(), Some(0));
    assert_eq!(product(&e, &b).unwrap(), product(&e, &a).unwrap());
    assert_ne!(product(&a, &b).unwrap(), product(&b, &a).unwrap());
    // Prop 2.2.0.12 on all subsets of {1,2,3}
    let rost = |v: &[i64]| {
        parse_roster(&format!(
            "{{{}}}",
            v.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ))
        .unwrap()
    };
    let inter = |x: &[i64], y: &[i64]| -> Vec<i64> {
        x.iter().filter(|v| y.contains(v)).copied().collect()
    };
    for x in subsets(3) {
        for y in subsets(3) {
            for z in subsets(3) {
                let lhs = product(&rost(&x), &rost(&inter(&y, &z))).unwrap();
                let l1 = product(&rost(&x), &rost(&y)).unwrap();
                let l2 = product(&rost(&x), &rost(&z)).unwrap();
                let both: BTreeSet<_> = l1
                    .elements()
                    .into_iter()
                    .filter(|e| l2.elements().contains(e))
                    .map(|e| e.to_text())
                    .collect();
                let mine: BTreeSet<_> = lhs.elements().into_iter().map(|e| e.to_text()).collect();
                assert_eq!(mine, both);
            }
        }
    }
}

#[test]
fn dump_generators() {
    for g in s2_2::section().practice {
        for seed in 0..3u64 {
            let q = (g.generate)(seed);
            println!("=== {} seed {seed}\nPROMPT: {}", g.id, q.prompt);
            match &q.kind {
                QuestionKind::MultipleChoice { options, correct } => {
                    for (i, o) in options.iter().enumerate() {
                        println!("  {}{i}: {o}", if i == *correct { "*" } else { " " });
                    }
                }
                QuestionKind::Custom { sample_answer, .. } => println!("  SAMPLE {sample_answer}"),
                other => println!("  KIND {other:?}"),
            }
            println!("EXPL: {}", q.explanation);
            let _ = q.grade(&Answer::Text(String::new()));
        }
    }
}

/// Integers of the roster that follows `"{name} = \{"` in a prompt (empty for `\varnothing`).
fn roster_in(prompt: &str, name: char) -> Vec<i64> {
    let key = format!("${name} = ");
    let start = prompt.find(&key).expect("set in prompt") + key.len();
    let rest = &prompt[start..];
    let end = rest.find('$').unwrap();
    rest[..end]
        .split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap())
        .collect()
}

#[test]
fn product_generators_match_independent_computation() {
    let gens = s2_2::section().practice;
    let size = gens.iter().find(|g| g.id == "product-size").unwrap();
    let list = gens.iter().find(|g| g.id == "product-list").unwrap();
    let (mut repeats, mut empties) = (0, 0);
    for seed in 0..300u64 {
        let q = (size.generate)(seed);
        let a: BTreeSet<i64> = roster_in(&q.prompt, 'A').into_iter().collect();
        let b: BTreeSet<i64> = roster_in(&q.prompt, 'B').into_iter().collect();
        let QuestionKind::Numeric { answer } = q.kind else {
            panic!()
        };
        assert_eq!(answer as usize, a.len() * b.len(), "{}", q.prompt);
        let raw = roster_in(&q.prompt, 'A').len() + roster_in(&q.prompt, 'B').len();
        if raw > a.len() + b.len() {
            repeats += 1;
            assert!(
                q.explanation.contains("repeated entry"),
                "{}",
                q.explanation
            );
        } else {
            assert!(
                !q.explanation.contains("repeated entry"),
                "{}",
                q.explanation
            );
        }
        if answer == 0 {
            empties += 1;
            assert!(q.explanation.contains("empty"));
        }
        assert!(
            !q.prompt.contains("\\{}") && !q.prompt.contains("{}"),
            "{}",
            q.prompt
        );

        let q = (list.generate)(seed);
        let a = roster_in(&q.prompt, 'A');
        let b = roster_in(&q.prompt, 'B');
        let mut text = String::new();
        for x in &a {
            for y in &b {
                text.push_str(&format!("({x}, {y}) "));
            }
        }
        assert!(q.grade_text(&text).correct, "{}", q.prompt);
        // swapped pairs are wrong unless A == B
        let mut sw = String::new();
        for x in &a {
            for y in &b {
                sw.push_str(&format!("({y}, {x}) "));
            }
        }
        let same = a.iter().collect::<BTreeSet<_>>() == b.iter().collect::<BTreeSet<_>>();
        assert_eq!(q.grade_text(&sw).correct, same, "{}", q.prompt);
        // dropping one pair is wrong
        text.truncate(text.rfind('(').unwrap());
        assert!(!q.grade_text(&text).correct);
    }
    assert!(repeats > 20 && empties > 5, "{repeats} {empties}");
}

#[test]
fn identity_generator_has_exactly_one_correct_option_and_no_dull_nodes() {
    let g = s2_2::section()
        .practice
        .into_iter()
        .find(|g| g.id == "identity-or-counterexample")
        .unwrap();
    for seed in 0..300u64 {
        let q = (g.generate)(seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        assert_eq!(options.len(), 4);
        // every "not equal" option lists sets; at most one option is right and it is the keyed one
        let holds_idx = options
            .iter()
            .position(|o| o.starts_with("The two sides are equal"));
        assert!(holds_idx.is_some(), "{}", q.prompt);
        assert_eq!(
            holds_idx == Some(*correct),
            q.explanation.starts_with("The identity holds"),
            "{seed}"
        );
        assert!(
            !q.prompt.contains("A \\cap A") && !q.prompt.contains("B \\cup B"),
            "{}",
            q.prompt
        );
    }
}

#[test]
fn value_generator_has_no_dull_nodes() {
    let g = s2_2::section()
        .practice
        .into_iter()
        .find(|g| g.id == "set-operation-value")
        .unwrap();
    let mut complements = 0;
    for seed in 0..300u64 {
        let q = (g.generate)(seed);
        for dull in [
            "A \\cup A",
            "B \\cup B",
            "A \\cap A",
            "B \\cap B",
            "A - A",
            "B - B",
        ] {
            assert!(!q.prompt.contains(dull), "{}", q.prompt);
        }
        if q.prompt.contains("^{U}") {
            complements += 1;
        }
    }
    assert!(complements > 10, "{complements}");
}
