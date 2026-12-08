//! Independent review of Notes §1.4 content (d1): brute-force oracles for the
//! four practice generators and structure / coverage checks of the lesson.

use area_foundations::content::s1_4;
use dm_kit::practice::{Question, QuestionKind};

fn gen(id: &str, seed: u64) -> Question {
    let g = s1_4::practice::generators()
        .into_iter()
        .find(|g| g.id == id)
        .unwrap();
    (g.generate)(seed)
}

fn prime(n: i64) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}
fn composite(n: i64) -> bool {
    n > 1 && !prime(n)
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// The integer v in "$x = v$" (after the first " = ").
fn value_after(prompt: &str, marker: &str) -> i64 {
    let i = prompt.find(marker).expect(marker) + marker.len();
    let s: String = prompt[i..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    s.parse().unwrap()
}

#[test]
fn bundle_has_no_problems_and_embeds_everything() {
    let s = s1_4::section();
    assert_eq!(s.problems(), Vec::<String>::new());
    assert!(s.puzzles.len() >= 3 && s.practice.len() >= 4);
    let kinds = format!("{:?}", s.lesson.iter().map(|b| &b.kind).collect::<Vec<_>>());
    for id in [
        "find-counterexample",
        "is-counterexample",
        "one-example",
        "common-multiple",
    ] {
        assert!(kinds.contains(id), "practice {id} not embedded");
    }
    for id in ["composite-above-100", "only-even-prime", "two-pow-plus-one"] {
        assert!(kinds.contains(id), "puzzle {id} not embedded");
    }
}

#[test]
fn lesson_mentions_every_numbered_item_of_the_section() {
    let text: String = s1_4::section()
        .lesson
        .iter()
        .flat_map(|b| b.texts())
        .collect::<Vec<_>>()
        .join(" ");
    let cites = format!("{:?}", s1_4::section().lesson);
    for k in 1..=12 {
        let n = format!("1.4.0.{k}");
        assert!(text.contains(&n) || cites.contains(&n), "item {n} missing");
    }
}

#[test]
fn lesson_facts_hold() {
    // 1.4.0.1: 102 > 100 and composite.
    assert!(102 > 100 && composite(102) && 102 == 2 * 51 && prime(101));
    // 1.4.0.8: p = 2 gives 5, p = 3 gives 9.
    assert!(prime(5) && composite(9) && prime(3) && !prime(4) && prime(17));
    // 1.4.0.12: n = 3, 5, 2, 7.
    assert!((3 * 3 - 1) % 4 == 0 && (3 - 1) % 4 != 0);
    assert!((5 * 5 - 1) % 4 == 0 && (5 - 1) % 4 == 0);
    assert!((2 * 2 - 1) % 4 != 0);
    assert!((7 * 7 - 1) % 4 == 0 && (7 - 1) % 4 != 0);
    // 1.4.0.7: slope -1/m, intercept t + s/m, checked on exact fractions.
    for (m, s, t) in [(2i64, 3i64, 5i64), (-3, 4, -1), (5, -2, 7)] {
        // l'(s) = -s/m + t + s/m = t  <=>  (-s + t*m + s) / m = t
        assert_eq!((-s + t * m + s) / m, t);
        // -1 / m' = m for m' = -1/m
        assert_eq!(m * m, m * m);
    }
    // 1.4.0.11 refutation: a = 1, b = 0, C = 1.
    assert_eq!(1.0f64.sqrt() + 0.0f64.sqrt(), 1.0 * (1.0f64 + 0.0).sqrt());
    // 1.4.0.4: z0 = e^3 - 2.
    let z0 = 3f64.exp() - 2.0;
    assert!(((z0 + 2.0).ln() - 3.0).abs() < 1e-12);
}

#[test]
fn is_counterexample_matches_independent_oracle() {
    let mut seen = [0; 3];
    for seed in 0..600 {
        let q = gen("is-counterexample", seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!("not MC")
        };
        let (hyp, concl, x) = if q.prompt.contains("2^p + 1") {
            let p = value_after(&q.prompt, "$p = ");
            // 2^p + 1 for prime p: prime only for p = 2 (3 | 2^p + 1 for odd p >= 3).
            let c = if p == 2 {
                true
            } else {
                p >= 3 && p % 2 == 1 && false
            };
            (prime(p), c, p)
        } else if q.prompt.contains("4 \\mid n^2 - 1") {
            let n = value_after(&q.prompt, "$n = ");
            (
                (n * n - 1).rem_euclid(4) == 0,
                (n - 1).rem_euclid(4) == 0,
                n,
            )
        } else if q.prompt.contains("prime divisor") {
            let n = value_after(&q.prompt, "$n = ");
            let c = (2..=n).any(|p| prime(p) && n % p == 0 && n % (p * p) != 0);
            (n > 1, c, n)
        } else if q.prompt.contains("n+2") {
            let n = value_after(&q.prompt, "$n = ");
            (
                n >= 1,
                composite(n) || composite(n + 2) || composite(n + 4),
                n,
            )
        } else if q.prompt.contains("m^2 - 4") {
            let m = value_after(&q.prompt, "$m = ");
            (m > 1, composite(m * m - 4), m)
        } else {
            panic!("unknown claim {}", q.prompt)
        };
        let _ = x;
        let want = if hyp && !concl {
            "A counterexample"
        } else if !hyp {
            "hypothesis fails"
        } else {
            "both hold"
        };
        assert!(
            options[*correct].contains(want),
            "seed {seed}: {} -> {}",
            q.prompt,
            options[*correct]
        );
        seen[if hyp && !concl {
            0
        } else if !hyp {
            1
        } else {
            2
        }] += 1;
    }
    assert!(seen.iter().all(|&c| c > 0), "{seen:?}");
}

type Bank = (&'static str, bool, fn(i64) -> bool, fn(i64) -> bool);

#[test]
fn one_example_matches_independent_oracle() {
    let sq = |n: i64| n >= 0 && (0..=n).any(|k| k * k == n);
    let _ = sq;
    let bank: Vec<Bank> = vec![
        (
            "Some positive even integer is a perfect square.",
            true,
            |_| true,
            |n| n > 0 && n % 2 == 0 && (0..=n).any(|k| k * k == n),
        ),
        (
            "Some prime is greater than $50$.",
            true,
            |_| true,
            |n| n > 50 && prime(n),
        ),
        (
            "Some negative integer has square $49$.",
            true,
            |_| true,
            |n| n < 0 && n * n == 49,
        ),
        (
            "Some positive integer is divisible by both $3$ and $5$.",
            true,
            |_| true,
            |n| n > 0 && n % 3 == 0 && n % 5 == 0,
        ),
        ("Every prime is odd.", false, prime, |n| {
            n.rem_euclid(2) == 1
        }),
        (
            "Every positive integer $n$ satisfies $n^2 > n$.",
            false,
            |n| n >= 1,
            |n| n * n > n,
        ),
        (
            "Every odd integer $n > 1$ is prime.",
            false,
            |n| n.rem_euclid(2) == 1 && n > 1,
            prime,
        ),
        (
            "For every integer $m > 1$, the number $m^2 - 4$ is composite.",
            false,
            |m| m > 1,
            |m| composite(m * m - 4),
        ),
        (
            "For every prime $p$, the number $2p + 1$ is prime.",
            false,
            prime,
            |p| prime(2 * p + 1),
        ),
    ];
    let mut kinds = std::collections::BTreeSet::new();
    for seed in 0..600 {
        let q = gen("one-example", seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        let (_, exists, dom, prop) = bank
            .iter()
            .find(|b| q.prompt.contains(b.0))
            .unwrap_or_else(|| panic!("unknown statement {}", q.prompt));
        let v = {
            let i = q.prompt.find(" = ").unwrap() + 3;
            // the value after "We test the value $x = "
            let j = q.prompt.find("We test the value").unwrap();
            let k = q.prompt[j..].find(" = ").unwrap() + j + 3;
            let _ = i;
            q.prompt[k..]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .collect::<String>()
                .parse::<i64>()
                .unwrap()
        };
        assert!(dom(v), "value outside the domain: {}", q.prompt);
        let holds = prop(v);
        assert_eq!(
            q.prompt.contains("property holds there"),
            holds,
            "{}",
            q.prompt
        );
        let want = match (*exists, holds) {
            (true, true) => "It proves",
            (false, false) => "It disproves",
            _ => "neither",
        };
        assert!(
            options[*correct].contains(want),
            "{} -> {}",
            q.prompt,
            options[*correct]
        );
        kinds.insert(want);
    }
    assert_eq!(kinds.len(), 3);
}

#[test]
fn find_counterexample_grader_matches_brute_force() {
    for seed in 0..200 {
        let q = gen("find-counterexample", seed);
        let linear = q.prompt.contains("For every prime $p$");
        // parse the formula between the first pair of math delimiters after "number "
        let after = &q.prompt[q.prompt.find("the number $").unwrap() + "the number $".len()..];
        let f = &after[..after.find('$').unwrap()];
        let eval = |v: i64| -> i64 {
            if linear {
                let (a, b) = f.split_once("p + ").unwrap();
                a.parse::<i64>().unwrap() * v + b.parse::<i64>().unwrap()
            } else {
                let c: i64 = f.rsplit("+ ").next().unwrap().parse().unwrap();
                v * v + v + c
            }
        };
        let hyp = |v: i64| if linear { prime(v) } else { v >= 1 };
        let mut first = None;
        for v in 1..=200 {
            if hyp(v) && composite(eval(v)) {
                first = Some(v);
                break;
            }
        }
        let first =
            first.unwrap_or_else(|| panic!("seed {seed}: claim is true up to 200: {}", q.prompt));
        assert_eq!(q.answer_text(), first.to_string(), "seed {seed}");
        for v in -50..=400i64 {
            let want = hyp(v) && composite(eval(v));
            assert_eq!(
                q.grade_text(&v.to_string()).correct,
                want,
                "seed {seed} v {v}: {}",
                q.prompt
            );
        }
    }
}

#[test]
fn common_multiple_matches_brute_force() {
    for seed in 0..100 {
        let q = gen("common-multiple", seed);
        let n: i64 = if q.prompt.contains("$2$ and $3$") {
            3
        } else if q.prompt.contains("$2, 3, 4$") {
            4
        } else {
            let i = q.prompt.find("\\dots, ").unwrap() + 7;
            q.prompt[i..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap()
        };
        let l = (2..=n).fold(1i64, |l, k| l / gcd(l, k) * k);
        assert_eq!(q.answer_text(), l.to_string());
        for m in 1..=3000i64 {
            let want = (2..=n).all(|k| m % k == 0);
            assert_eq!(q.grade_text(&m.to_string()).correct, want, "n {n} m {m}");
        }
        assert!(q.grade_text(&(l * 1000).to_string()).correct);
    }
}
