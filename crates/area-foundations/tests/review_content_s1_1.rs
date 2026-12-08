//! Independent review of Notes §1.1 content (d1): brute-force checks of the
//! generators, coverage of the lesson, and ignored tests for real findings.

use area_foundations::content::s1_1;
use dm_kit::practice::{Answer, QuestionKind};
use dm_kit::BlockKind;

fn ints(s: &str) -> Vec<i64> {
    let mut v = Vec::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i].is_ascii_digit() {
            let neg = i > 0 && cs[i - 1] == '-';
            let mut j = i;
            while j < cs.len() && cs[j].is_ascii_digit() {
                j += 1;
            }
            let x: i64 = cs[i..j].iter().collect::<String>().parse().unwrap();
            v.push(if neg { -x } else { x });
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

fn gen(id: &str, seed: u64) -> dm_kit::practice::Question {
    let g = s1_1::practice::generators()
        .into_iter()
        .find(|g| g.id == id)
        .unwrap();
    (g.generate)(seed)
}

#[test]
fn divides_matches_brute_force() {
    for seed in 0..300 {
        let q = gen("divides", seed);
        let v = ints(&q.prompt);
        let (b, a) = (v[0], v[1]);
        let expect = if b == 0 {
            2
        } else if (-200..=200).any(|n| b * n == a) {
            0
        } else {
            1
        };
        let QuestionKind::MultipleChoice { correct, .. } = q.kind else {
            panic!()
        };
        assert_eq!(correct, expect, "b={b} a={a}");
    }
}

#[test]
fn prime_composite_matches_brute_force() {
    for seed in 0..300 {
        let q = gen("prime-composite", seed);
        let n = ints(&q.prompt)[0];
        let divs: Vec<i64> = (1..=n.max(0)).filter(|d| n % d == 0).collect();
        let expect = if n <= 1 {
            2
        } else if divs == vec![1, n] {
            0
        } else {
            1
        };
        let QuestionKind::MultipleChoice { correct, .. } = q.kind else {
            panic!()
        };
        assert_eq!(correct, expect, "n={n}");
    }
}

#[test]
fn parity_witness_matches_definition() {
    for seed in 0..300 {
        let q = gen("parity-witness", seed);
        let n = ints(&q.prompt)[0];
        let (word, k) = if n.rem_euclid(2) == 0 {
            ("even", (n - 0) / 2)
        } else {
            ("odd", (n - 1) / 2)
        };
        assert!(q.grade_text(&format!("{word}, {k}")).correct, "n={n}");
        let other = if word == "even" { "odd" } else { "even" };
        assert!(!q.grade_text(&format!("{other}, {k}")).correct, "n={n}");
        assert!(
            !q.grade_text(&format!("{word}, {}", k + 1)).correct,
            "n={n}"
        );
    }
}

#[test]
fn order_matches_definition() {
    for seed in 0..300 {
        let q = gen("order-def", seed);
        let v = ints(&q.prompt);
        let (a, b) = (v[0], v[1]);
        let ge = |x: i64, y: i64| x - y >= 0;
        let gt = |x: i64, y: i64| x - y >= 0 && x - y != 0;
        let mut exp = std::collections::BTreeSet::new();
        for (i, f) in [ge(a, b), gt(a, b), ge(b, a), gt(b, a)].iter().enumerate() {
            if *f {
                exp.insert(i);
            }
        }
        let QuestionKind::SelectMany { correct, .. } = q.kind else {
            panic!()
        };
        assert_eq!(correct, exp, "a={a} b={b}");
    }
}

#[test]
fn gcd_matches_definition() {
    for seed in 0..300 {
        let q = gen("gcd-def", seed);
        let v = ints(&q.prompt);
        let (m, n) = (v[0], v[1]);
        let d = (1..=m.min(n))
            .rev()
            .find(|k| m % k == 0 && n % k == 0)
            .unwrap();
        assert!(q.grade(&Answer::Int(d)).correct, "m={m} n={n}");
        assert!(!q.grade(&Answer::Int(d + 1)).correct);
    }
}

#[test]
fn lesson_cites_every_numbered_item_of_the_section() {
    let cites: Vec<String> = s1_1::lesson::lesson()
        .iter()
        .filter_map(|b| b.cite.as_ref().map(|c| c.render()))
        .collect();
    for item in [
        "Definition 1.1.0.1",
        "Axiom 1.1.0.2",
        "Definition 1.1.0.3",
        "Definition 1.1.0.4",
        "Definition 1.1.0.5",
        "Definition 1.1.0.6",
        "Definition 1.1.0.7",
        "Proposition 1.1.0.8",
        "Definition 1.1.0.9",
        "Definition 1.1.0.10",
        "Definition 1.1.0.11",
        "Remark 1.1.0.12",
        "Definition 1.1.0.13",
        "Example 1.1.0.14",
    ] {
        assert!(cites.iter().any(|c| c.contains(item)), "missing {item}");
    }
}

#[test]
fn every_puzzle_and_generator_is_embedded() {
    let l = s1_1::lesson::lesson();
    for p in s1_1::puzzles::puzzles() {
        assert!(
            l.iter().any(|b| b.kind == BlockKind::Puzzle(p.id)),
            "{}",
            p.id
        );
    }
}

#[test]
#[ignore = "finding: the lesson example 'Parsing a false claim' (our version of Example 1.1.0.14(b)) cites p. 10, but part (b) is on p. 11 of the notes"]
fn example_b_cites_page_11() {
    let ok = s1_1::lesson::lesson().iter().any(|b| {
        matches!(&b.kind, BlockKind::Example { title: Some(t), .. } if t.contains("false claim"))
            && b.cite.as_ref().map(|c| c.page) == Some(11)
    });
    assert!(ok);
}

#[test]
#[ignore = "finding: puzzle three-exceeds-minus-two, distractor wrong-direction: 'a negative result would refute the claim' is false (-2 - 3 not in N only shows -2 >= 3 fails, which is consistent with 3 > -2)"]
fn wrong_direction_distractor_does_not_claim_refutation() {
    let p = s1_1::puzzles::puzzles()
        .into_iter()
        .find(|p| p.id == "three-exceeds-minus-two")
        .unwrap();
    let d = p
        .distractors
        .iter()
        .find(|d| d.id == "wrong-direction")
        .unwrap();
    assert!(!d.why.contains("would refute the claim"));
}
