//! Independent review of Notes §1.3 content (d1): brute-force checks of the
//! generators and coverage / structure checks of the lesson.

use area_foundations::content::s1_3;
use dm_kit::practice::{Answer, QuestionKind};
use dm_kit::BlockKind;

/// All (signed) integers in `s`, in order.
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

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

fn gen(id: &str, seed: u64) -> dm_kit::practice::Question {
    let g = s1_3::practice::generators()
        .into_iter()
        .find(|g| g.id == id)
        .unwrap();
    (g.generate)(seed)
}

#[test]
fn remainder_and_quotient_remainder_match_brute_force() {
    for seed in 0..200 {
        let q = gen("remainder", seed);
        let v = ints(&q.prompt);
        let (m, n) = (v[0], v[1]);
        assert!(n > 0);
        let r = (0..n).find(|r| (m - r) % n == 0).unwrap();
        assert_eq!(q.kind, QuestionKind::Numeric { answer: r }, "seed {seed}");

        let q = gen("quotient-remainder", seed);
        let v = ints(&q.prompt);
        let (m, n) = (v[v.len() - 2], v[v.len() - 1]);
        assert!(n > 0);
        match q.kind {
            QuestionKind::ListAnswer { answer } => {
                assert_eq!(answer.len(), 2);
                assert!(0 <= answer[1] && answer[1] < n && m == n * answer[0] + answer[1]);
            }
            _ => panic!(),
        }
    }
}

#[test]
fn valid_pair_has_exactly_one_right_option() {
    for seed in 0..200 {
        let q = gen("valid-pair", seed);
        let v = ints(&q.prompt);
        let (m, n) = (v[v.len() - 2], v[v.len() - 1]);
        let QuestionKind::MultipleChoice { options, correct } = q.kind else {
            panic!()
        };
        let good: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                let w = ints(o);
                let (qq, r) = (w[0], w[1]);
                m == n * qq + r && 0 <= r && r < n
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(good, vec![correct], "seed {seed}");
    }
}

#[test]
fn gcd_bezout_has_exactly_one_right_option() {
    for seed in 0..200 {
        let q = gen("gcd-bezout", seed);
        let v = ints(&q.prompt);
        let (m, n) = (v[0], v[1]);
        assert!(m.abs() >= 6 && n.abs() >= 6 && m.abs() <= 99 && n.abs() <= 99);
        let d0 = gcd(m, n);
        let QuestionKind::MultipleChoice { options, correct } = q.kind else {
            panic!()
        };
        let good: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                let w = ints(o);
                w[0] == d0 && w[1] * m + w[2] * n == w[0]
            })
            .map(|(i, _)| i)
            .collect();
        assert_eq!(good, vec![correct], "seed {seed}");
    }
}

#[test]
fn solvable_one_matches_brute_force() {
    let mut seen = [false; 2];
    for seed in 0..200 {
        let q = gen("solvable-one", seed);
        let v = ints(&q.prompt);
        let (p, qq) = (v[0], v[1]);
        let exists = (-60..=60).any(|m| (-60..=60).any(|n| p * m + qq * n == 1));
        assert_eq!(
            q.kind,
            QuestionKind::TrueFalse { answer: exists },
            "seed {seed}"
        );
        seen[exists as usize] = true;
    }
    assert!(seen[0] && seen[1]);
}

#[test]
fn possible_remainders_are_zero_to_n_minus_one() {
    for seed in 0..200 {
        let q = gen("possible-remainders", seed);
        let n = ints(&q.prompt)[0];
        let QuestionKind::SetAnswer { ref answer } = q.kind else {
            panic!()
        };
        assert_eq!(*answer, (0..n).collect());
        assert!(q.grade(&Answer::Set(answer.clone())).correct);
    }
}

#[test]
fn lesson_cites_every_numbered_item_of_the_section() {
    let cites: Vec<String> = s1_3::lesson::lesson()
        .iter()
        .filter_map(|b| b.cite.as_ref().map(|c| c.render()))
        .collect();
    for item in [
        "Theorem 1.3.0.1",
        "Corollary 1.3.0.2",
        "Example 1.3.0.3",
        "Proposition 1.3.0.4",
        "Proposition 1.3.0.5",
        "Proposition 1.3.0.6",
        "Exercise 1.3.1.1",
        "Exercise 1.3.1.2",
    ] {
        assert!(cites.iter().any(|c| c.contains(item)), "missing {item}");
    }
}

#[test]
#[ignore = "finding: the paragraph about Exercise 1.3.1.2 says 'the generator below' but the practice block that follows is valid-pair, not solvable-one"]
fn exercise_1_3_1_2_is_followed_by_its_own_generator() {
    let l = s1_3::lesson::lesson();
    let last = l.last().unwrap();
    assert_eq!(last.kind, BlockKind::Practice("solvable-one"));
}

#[test]
#[ignore = "finding: generators quotient-remainder, gcd-bezout and solvable-one are not embedded in the lesson"]
fn every_generator_is_embedded_in_the_lesson() {
    let l = s1_3::lesson::lesson();
    for g in s1_3::practice::generators() {
        assert!(
            l.iter().any(|b| b.kind == BlockKind::Practice(g.id)),
            "{} not embedded",
            g.id
        );
    }
}
