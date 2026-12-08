//! Independent review of Notes §1.2 content (d1): brute-force checks of the
//! generators, structure checks of the lesson, and ignored tests for findings.

use area_foundations::content::s1_2;
use dm_kit::practice::QuestionKind;
use dm_kit::BlockKind;

/// All (signed) integers in `s`, in order.
fn ints(s: &str) -> Vec<i64> {
    let cs: Vec<char> = s.chars().collect();
    let (mut v, mut i) = (Vec::new(), 0);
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
    let g = s1_2::practice::generators()
        .into_iter()
        .find(|g| g.id == id)
        .unwrap();
    (g.generate)(seed)
}

#[test]
fn triangle_numbers_match_direct_arithmetic() {
    for seed in 0..300 {
        let q = gen("triangle-numbers", seed);
        let head = q.prompt.split("Type").next().unwrap();
        let v = ints(head);
        let (x, y) = (v[0], v[1]);
        let (l, r) = ((x + y).abs(), x.abs() + y.abs());
        let code = i64::from(l == r);
        assert_eq!(
            q.kind,
            QuestionKind::ListAnswer {
                answer: vec![l, r, code]
            },
            "seed {seed} x={x} y={y}"
        );
        // equality iff xy >= 0
        assert_eq!(l == r, x * y >= 0);
    }
}

#[test]
fn sign_case_matches_the_three_cases() {
    for seed in 0..300 {
        let q = gen("which-sign-case", seed);
        let tail = q.prompt.split("Which case").nth(1).unwrap();
        let v = ints(tail);
        let (x, y) = (v[0], v[1]);
        let expect = if x >= 0 && y >= 0 {
            0
        } else if x < 0 && y < 0 {
            1
        } else {
            2
        };
        match q.kind {
            QuestionKind::MultipleChoice { correct, .. } => {
                assert_eq!(correct, expect, "seed {seed} x={x} y={y}")
            }
            _ => panic!(),
        }
    }
}

#[test]
fn transitivity_witness_is_exact() {
    for seed in 0..300 {
        let q = gen("transitivity-witness", seed);
        let tail = q.prompt.split("where").nth(1).unwrap();
        let v = ints(tail);
        let (a, k, l, b, c) = (v[0], v[1], v[2], v[3], v[4]);
        assert!(a != 0 && k != 0);
        assert_eq!(b, a * k);
        assert_eq!(c, b * l);
        match q.kind {
            QuestionKind::Numeric { answer } => {
                assert_eq!(c, a * answer, "seed {seed}");
                assert_eq!(answer, k * l);
            }
            _ => panic!(),
        }
    }
}

/// Parse "ax + b" / "n" / "n - 3" from the generated claim.
fn parse_expr(prompt: &str) -> (i64, i64) {
    let after = prompt.split("then $").nth(1).unwrap();
    let expr = after.split('$').next().unwrap();
    let (lead, rest) = expr.split_once('n').unwrap();
    let a = if lead.is_empty() {
        1
    } else {
        lead.parse().unwrap()
    };
    let rest = rest.replace(' ', "");
    let b = if rest.is_empty() {
        0
    } else {
        rest.parse().unwrap()
    };
    (a, b)
}

#[test]
fn parity_witness_is_exact_and_claim_is_true() {
    for seed in 0..400 {
        let q = gen("parity-witness-proof", seed);
        let (a, b) = parse_expr(&q.prompt);
        assert!((1..=9).contains(&a) && (-9..=9).contains(&b));
        assert!((a, b) != (3, 5), "notes' exercise as a stem");
        let n_odd = q.prompt.contains("if $n$ is odd");
        let r_odd = q.prompt.contains("is odd. In the proof");
        let target_odd = q.prompt.contains(r"= 2\ell + 1$");
        assert_eq!(r_odd, target_odd);
        let QuestionKind::ListAnswer { answer } = &q.kind else {
            panic!()
        };
        let (c, d) = (answer[0], answer[1]);
        for k in -8..=8 {
            let n = 2 * k + i64::from(n_odd);
            let val = a * n + b;
            assert_eq!(val, 2 * (c * k + d) + i64::from(r_odd), "seed {seed}");
            assert_eq!(val.rem_euclid(2) == 1, r_odd);
        }
    }
}

#[test]
fn lesson_embeds_every_puzzle() {
    let lesson = s1_2::lesson::lesson();
    for p in s1_2::puzzles::puzzles() {
        assert!(
            lesson
                .iter()
                .any(|b| matches!(b.kind, BlockKind::Puzzle(id) if id == p.id)),
            "{}",
            p.id
        );
    }
}

#[test]
fn every_numbered_item_of_the_section_is_cited() {
    let cites: Vec<String> = s1_2::lesson::lesson()
        .iter()
        .filter_map(|b| b.cite.as_ref().map(|c| c.render()))
        .collect();
    for item in [
        "Proposition 1.2.0.1",
        "Proposition 1.2.0.2",
        "Proposition 1.2.0.3",
        "Proposition 1.2.0.4",
        "Proposition 1.2.0.5",
        "Proposition 1.2.0.6",
        "Proposition 1.2.0.7",
        "Proposition 1.2.1.1",
        "Lemma 1.2.1.2",
        "Theorem 1.2.1.3",
    ] {
        assert!(cites.iter().any(|c| c.contains(item)), "{item}");
    }
}

#[test]
fn start_pages_of_cited_items_match_the_pdf() {
    let expect = [
        ("Proposition 1.2.0.1", 14),
        ("Proposition 1.2.0.2", 15),
        ("Proposition 1.2.0.3", 16),
        ("Proposition 1.2.0.4", 16),
        ("Proposition 1.2.0.5", 17),
        ("Proposition 1.2.0.6", 18),
        ("Proposition 1.2.0.7", 18),
        ("Proposition 1.2.1.1", 19),
        ("Lemma 1.2.1.2", 20),
        ("Theorem 1.2.1.3", 20),
    ];
    for b in s1_2::lesson::lesson() {
        if let Some(c) = &b.cite {
            for (item, page) in expect {
                if c.item.as_deref() == Some(item) {
                    assert_eq!(c.page, page, "{item}");
                }
            }
        }
    }
}

#[test]
#[ignore = "finding: lesson never embeds a Practice block (plan 2, §1.2 item 13 says embed lab, practice); the four generators are unreachable from the lesson"]
fn lesson_embeds_every_generator() {
    let lesson = s1_2::lesson::lesson();
    for g in s1_2::practice::generators() {
        assert!(
            lesson
                .iter()
                .any(|b| matches!(b.kind, BlockKind::Practice(id) if id == g.id)),
            "{}",
            g.id
        );
    }
}

#[test]
#[ignore = "finding: hidden-assumption (c) is written 'n = 2n' (letter n reused); the notes and Exercise 1.2.2.1's use for Prop 1.2.0.4 is p = 2p"]
fn hidden_assumption_c_uses_p() {
    let all: String = s1_2::lesson::lesson()
        .iter()
        .flat_map(|b| b.texts())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!all.contains("$n = 2n$"));
}

#[test]
#[ignore = "finding: the six-step layout is printed on p. 14 (p. 13 only introduces it); cite p. 14"]
fn six_step_method_cites_page_14() {
    let lesson = s1_2::lesson::lesson();
    let b = lesson
        .iter()
        .find(|b| b.texts().iter().any(|t| t.contains("six steps")))
        .unwrap();
    assert_eq!(b.cite.as_ref().unwrap().page, 14);
}
