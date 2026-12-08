//! Practice generators of Notes §5.3, graded exactly with `engine::{hotel, zigzag, diagonal}`.
//!
//! Every generator is a pure `fn(seed) -> Question`; the same seed gives the same item. Items
//! are new (never the notes' exercises). Indices as printed: `alpha` starts at `n = 0`, the
//! zigzag array and its positions start at 1.

use std::collections::BTreeSet;

use dm_kit::practice::{parse_int_set, Grade, Question, QuestionKind};
use dm_kit::Rng;

use crate::engine::cantor::{diagonal_set, explain};
use crate::engine::diagonal::diagonal_decimal;
use crate::engine::hotel::{alpha, alpha_inv};
use crate::engine::zigzag::{cell, position};

fn fallback() -> Question {
    // Unreachable: every generator builds in-bounds data. Kept so no generator can panic.
    Question {
        prompt: r"What is $\alpha(0)$ for $\alpha(n) = (-1)^n \lceil n/2 \rceil$?".to_string(),
        kind: QuestionKind::Numeric { answer: 0 },
        explanation: r"$\alpha(0) = (-1)^0 \lceil 0 \rceil = 0$.".to_string(),
    }
}

/// `pr-5.3-alpha`: compute `alpha(n)` for `n` in `0..=60`, or the `n` with `alpha(n) = z`, `z` in `-30..=30`.
pub fn gen_alpha(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    if rng.coin() {
        let n = rng.range(0, 60) as u64;
        let Some(a) = alpha(n) else {
            return fallback();
        };
        let why = if n % 2 == 0 {
            format!(
                r"$n = {n}$ is even, so the sign is $+$ and $\lceil {n}/2 \rceil = {a}$; hence $\alpha({n}) = {a}$."
            )
        } else {
            format!(
                r"$n = {n}$ is odd, so the sign is $-$ and $\lceil {n}/2 \rceil = {c}$; hence $\alpha({n}) = {a}$.",
                c = a.unsigned_abs()
            )
        };
        Question {
            prompt: format!(
                r"Let $\alpha \colon \mathbb N \to \mathbb Z$ be given by $\alpha(n) = (-1)^n \lceil n/2 \rceil$. What is $\alpha({n})$?"
            ),
            kind: QuestionKind::Numeric { answer: a },
            explanation: why,
        }
    } else {
        let z = rng.range(-30, 30);
        let Some(n) = alpha_inv(z) else {
            return fallback();
        };
        let why = if z >= 0 {
            format!(
                r"A value $z \ge 0$ comes from the even input $2z$: $n = 2 \cdot {z} = {n}$, and indeed $\alpha({n}) = {z}$."
            )
        } else {
            format!(
                r"A negative value $z$ comes from the odd input $-2z - 1$: $n = -2 \cdot ({z}) - 1 = {n}$, and indeed $\alpha({n}) = {z}$."
            )
        };
        Question {
            prompt: format!(
                r"Let $\alpha \colon \mathbb N \to \mathbb Z$ be given by $\alpha(n) = (-1)^n \lceil n/2 \rceil$. Which $n \in \mathbb N$ satisfies $\alpha(n) = {z}$?"
            ),
            kind: QuestionKind::Numeric { answer: n as i64 },
            explanation: why,
        }
    }
}

const ZIGZAG_INTRO: &str = r"The cells $(i, j)$ of an infinite array (row $i \ge 1$, column $j \ge 1$) are numbered along the zigzag path $(1,1), (1,2), (2,1), (3,1), (2,2), (1,3), (1,4), \dots$ with the numbers $1, 2, 3, \dots$ in that order (cells with $i + j$ odd are walked with $i$ increasing, cells with $i + j$ even with $j$ increasing).";

/// `pr-5.3-zigzag`: position of cell `(i, j)` with `i + j <= 12`, or the cell of a position `<= 66`.
pub fn gen_zigzag(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    if rng.coin() {
        let s = rng.range(2, 12);
        let i = rng.range(1, s - 1);
        let j = s - i;
        let Some(p) = position(i as u64, j as u64) else {
            return fallback();
        };
        let base = (s - 2) * (s - 1) / 2;
        let (which, par) = if s % 2 == 1 {
            ("i", "odd")
        } else {
            ("j", "even")
        };
        let add = if s % 2 == 1 { i } else { j };
        Question {
            prompt: format!("{ZIGZAG_INTRO} What number does the cell $({i}, {j})$ receive?"),
            kind: QuestionKind::Numeric { answer: p as i64 },
            explanation: format!(
                r"Here $s = i + j = {s}$ is {par}. The earlier anti-diagonals contain $\tfrac12 (s-2)(s-1) = {base}$ cells, and on this one the place is given by ${which} = {add}$, so the number is ${base} + {add} = {p}$."
            ),
        }
    } else {
        let p = rng.range(1, 66) as u64;
        let Some((i, j)) = cell(p) else {
            return fallback();
        };
        let s = i + j;
        let before = (s - 2) * (s - 1) / 2;
        let lead = match before {
            0 => "No cell comes before this anti-diagonal".to_string(),
            1 => "The first number fills the anti-diagonals with $i + j < {s}$"
                .replace("{s}", &s.to_string()),
            k => format!("The first {k} numbers fill the anti-diagonals with $i + j < {s}$"),
        };
        Question {
            prompt: format!(
                "{ZIGZAG_INTRO} Which cell receives the number ${p}$? Answer as $i, j$."
            ),
            kind: QuestionKind::ListAnswer {
                answer: vec![i as i64, j as i64],
            },
            explanation: format!(
                r"{lead}, so ${p}$ is number ${r}$ on the anti-diagonal $i + j = {s}$. That gives the cell $({i}, {j})$.",
                r = p - before
            ),
        }
    }
}

/// Digits of a row as text.
fn digits_text(ds: &[u8]) -> String {
    ds.iter().map(|d| char::from(b'0' + (*d).min(9))).collect()
}

/// Parse an answer: optional leading `0.`, optional trailing dots or ellipsis, spaces ignored.
/// `Err` carries a feedback message.
fn parse_digits(text: &str, k: usize) -> Result<Vec<u8>, String> {
    let mut t = text.trim();
    t = t.strip_prefix("0.").unwrap_or(t);
    t = t.trim_end_matches(['.', '\u{2026}']);
    let mut out = Vec::new();
    for c in t.chars().filter(|c| !c.is_whitespace()) {
        match c.to_digit(10) {
            Some(d) => out.push(d as u8),
            None => {
                return Err(format!(
                    "Type only digits, for example 5454 (a leading “0.” is fine); “{c}” is not a digit."
                ))
            }
        }
    }
    if out.len() != k {
        return Err(format!(
            "Give exactly the first ${k}$ digits of $y$; you typed ${}$ digits.",
            out.len()
        ));
    }
    Ok(out)
}

/// `pr-5.3-diagonal`: first `k` digits of a number missing from the list. Any valid answer is
/// accepted: `k` digits, each in 1..=8, digit `n` different from digit `n` of `x_n`.
pub fn gen_diagonal(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let k = rng.range(4, 8) as usize;
    let mut rows: Vec<Vec<u8>> = (0..k)
        .map(|_| (0..k).map(|_| rng.range(0, 9) as u8).collect())
        .collect();
    // Traps on the diagonal: some diagonal digits are 0, 9 or 5.
    for (n, row) in rows.iter_mut().enumerate() {
        if rng.index(3) == 0 {
            if let (Some(&t), Some(slot)) = (rng.pick(&[0u8, 9, 5]), row.get_mut(n)) {
                *slot = t;
            }
        }
    }
    let diag: Vec<u8> = rows
        .iter()
        .enumerate()
        .map(|(n, r)| r.get(n).copied().unwrap_or(0))
        .collect();
    let Ok(y) = diagonal_decimal(&rows) else {
        return fallback();
    };
    let list = rows
        .iter()
        .enumerate()
        .map(|(n, r)| format!(r"$x_{{{}}} = 0.{}\ldots$", n + 1, digits_text(r)))
        .collect::<Vec<_>>()
        .join(", ");
    let prompt = format!(
        r"Here are the first ${k}$ digits of ${k}$ real numbers in $[0,1]$: {list}. Give the first ${k}$ digits $y_1 y_2 \dots y_{k}$ of a number $y = 0.y_1 y_2 \dots$ that is on none of these lines, by choosing every digit $y_n$ different from $0$, from $9$ and from the $n$-th digit of $x_n$."
    );
    let sample = format!("0.{}", digits_text(&y));
    let diag_text = digits_text(&diag);
    let explanation = format!(
        r"The diagonal digits (the $n$-th digit of $x_n$) are ${diag_text}$. Any digit from $1$ to $8$ that differs from the diagonal digit in its place works; for example $y = {sample}\ldots$ (digit $5$, or $4$ where the diagonal digit is $5$)."
    );
    let grader_diag = diag.clone();
    let grade = move |text: &str| -> Grade {
        let ds = match parse_digits(text, k) {
            Ok(ds) => ds,
            Err(e) => {
                return Grade {
                    correct: false,
                    feedback: e,
                }
            }
        };
        for (n, (&y, &d)) in ds.iter().zip(grader_diag.iter()).enumerate() {
            let place = n + 1;
            if y == 0 || y == 9 {
                return Grade {
                    correct: false,
                    feedback: format!(
                        "Not quite: digit ${place}$ is ${y}$, but $y$ may use only the digits $1$ to $8$ (otherwise $y$ could have a second decimal expansion)."
                    ),
                };
            }
            if y == d {
                return Grade {
                    correct: false,
                    feedback: format!(
                        "Not quite: digit ${place}$ of $y$ is ${y}$, the same as the ${place}$-th digit of $x_{{{place}}}$, so $y$ might equal $x_{{{place}}}$. Choose a different digit."
                    ),
                };
            }
        }
        Grade {
            correct: true,
            feedback: format!(
                "Correct: your $y$ differs from every $x_n$ in digit $n$, so it is on none of the lines. The diagonal digits were ${}$.",
                digits_text(&grader_diag)
            ),
        }
    };
    Question {
        prompt,
        kind: QuestionKind::Custom {
            grader: dm_kit::practice::Grader::new(grade),
            sample_answer: sample,
            format_hint: Some(
                "Type the digits y1 y2 … yk, for example 5454 (a leading “0.” is allowed).",
            ),
        },
        explanation,
    }
}

// ------------------------------------------------------------- pr-5.3-cantorB

/// Elements `1..=n` of the subset with bitmask `m` (bit `x` is element `x + 1`).
fn mask_elems(m: u8, n: usize) -> BTreeSet<i64> {
    (0..n)
        .filter(|&x| m >> x & 1 == 1)
        .map(|x| x as i64 + 1)
        .collect()
}

fn elems_tex(s: &BTreeSet<i64>) -> String {
    if s.is_empty() {
        r"\emptyset".to_string()
    } else {
        format!(
            r"\{{{}\}}",
            s.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
        )
    }
}

fn parse_answer_set(text: &str) -> Result<BTreeSet<i64>, String> {
    let t = text.trim();
    if t == "\u{2205}"
        || t == r"\varnothing"
        || t == r"\emptyset"
        || t.eq_ignore_ascii_case("empty")
    {
        return Ok(BTreeSet::new());
    }
    if t.is_empty() {
        return Err("Type a set such as {1, 3}, or {} or \u{2205} for the empty set.".to_string());
    }
    parse_int_set(t)
}

/// `B_f = {x in A : x not in f(x)}` for a random `f: A -> P(A)` with `|A| <= 4`.
/// About one item in six has `B_f = {}` (every `x` lies in `f(x)`).
pub fn gen_cantor_b(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(53_000));
    let n = rng.range(1, 4) as usize;
    let full = (1u16 << n) as u8 - 1;
    let mut f: Vec<u8> = (0..n).map(|_| (rng.range(0, full as i64)) as u8).collect();
    if rng.index(6) == 0 {
        for (x, fx) in f.iter_mut().enumerate() {
            *fx |= 1 << x;
        }
    }
    let (Some(bm), rows) = (diagonal_set(&f), explain(&f)) else {
        return fallback();
    };
    let answer = mask_elems(bm, n);
    let a_set = elems_tex(&mask_elems(full, n));
    let table: Vec<String> = f
        .iter()
        .enumerate()
        .map(|(x, &m)| format!("f({}) = {}", x + 1, elems_tex(&mask_elems(m, n))))
        .collect();
    let prompt = format!(
        r"Let $A = {a_set}$ and let $f \colon A \to \mathcal P(A)$ be given by ${}$. Following the proof of Cantor's Theorem, let $B := \{{x \in A : x \notin f(x)\}}$. Type the set $B$, for example {{1, 3}}; type {{}} or ∅ for the empty set.",
        table.join(r",\ ")
    );
    let checks: Vec<String> = rows
        .iter()
        .map(|&(x, inside, _)| {
            let e = x + 1;
            if inside {
                format!("${e} \\in f({e})$, so ${e} \\notin B$")
            } else {
                format!("${e} \\notin f({e})$, so ${e} \\in B$")
            }
        })
        .collect();
    let why = format!(
        "Test each $x \\in A$ separately: {}. Hence $B = {}$. This $B$ differs from every value $f(x)$ in the element $x$, which is the idea of Notes \u{a7}5.3, Theorem 5.3.0.11 (p. 121). The notes' proof starts from an infinite set $A$, but the definition of $B$ and the argument work for any set, so we use small finite ones (our addition).",
        checks.join("; "),
        elems_tex(&answer)
    );
    let sample = if answer.is_empty() {
        "{}".to_string()
    } else {
        format!(
            "{{{}}}",
            answer
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let (sample_c, why_c, answer_c) = (sample.clone(), why.clone(), answer.clone());
    let mut q = Question::custom(
        prompt,
        sample,
        why,
        move |text: &str| match parse_answer_set(text) {
            Ok(set) => {
                let ok = set == answer_c;
                Grade {
                    correct: ok,
                    feedback: if ok {
                        format!("Correct. {why_c}")
                    } else {
                        format!("Not quite. The answer is {sample_c}. {why_c}")
                    },
                }
            }
            Err(e) => Grade {
                correct: false,
                feedback: e,
            },
        },
    );
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("a set of elements, e.g. {1, 3}; {} or \u{2205} for the empty set");
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::practice::Answer;

    fn wrong(q: &Question) -> Answer {
        match &q.kind {
            QuestionKind::Numeric { answer } => Answer::Int(answer + 1),
            QuestionKind::ListAnswer { answer } => {
                let mut l = answer.clone();
                l.push(1000);
                Answer::List(l)
            }
            QuestionKind::Custom { sample_answer, .. } => {
                // First digit 0 is never allowed.
                let digits: String = sample_answer
                    .trim_start_matches("0.")
                    .chars()
                    .skip(1)
                    .collect();
                Answer::Text(format!("0{digits}"))
            }
            _ => Answer::Int(i64::MIN),
        }
    }

    type Gen = fn(u64) -> Question;
    const GENS: [(&str, Gen); 4] = [
        ("cantorB", gen_cantor_b),
        ("alpha", gen_alpha),
        ("zigzag", gen_zigzag),
        ("diagonal", gen_diagonal),
    ];

    #[test]
    fn every_generator_grades_right_and_wrong() {
        for (name, g) in GENS {
            for seed in 0..300 {
                let q = g(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{name} {seed}");
                assert!(!q.grade(&wrong(&q)).correct, "{name} {seed} wrong accepted");
                assert_eq!(g(seed).prompt, q.prompt, "{name} {seed} not deterministic");
                for t in q.texts() {
                    assert_eq!(dm_kit::richtext::unterminated(&t), 0, "{name} {seed}: {t}");
                }
            }
        }
    }

    #[test]
    fn alpha_and_zigzag_answers_agree_with_the_engine() {
        for seed in 0..300 {
            let q = gen_alpha(seed);
            if let QuestionKind::Numeric { answer } = q.kind {
                // Either alpha(n) = answer (forward) or alpha(answer) = z (inverse).
                let forward = (0..=60u64).any(|n| {
                    alpha(n) == Some(answer)
                        && q.prompt.contains(&format!("What is $\\alpha({n})$"))
                });
                let inverse = u64::try_from(answer)
                    .ok()
                    .and_then(alpha)
                    .is_some_and(|z| q.prompt.contains(&format!("\\alpha(n) = {z}$")));
                assert!(forward || inverse, "alpha {seed}: {}", q.prompt);
            }
            let z = gen_zigzag(seed);
            match z.kind {
                QuestionKind::Numeric { answer } => {
                    // The prompt names the cell; recompute from the prompt text.
                    let p = z.prompt.rsplit("cell $(").next().unwrap_or("");
                    let nums: Vec<u64> = p
                        .split(|c: char| !c.is_ascii_digit())
                        .filter_map(|t| t.parse().ok())
                        .collect();
                    assert_eq!(
                        position(nums[0], nums[1]),
                        Some(answer as u64),
                        "zigzag {seed}"
                    );
                }
                QuestionKind::ListAnswer { answer } => {
                    let c = cell(
                        z.prompt
                            .split("number $")
                            .nth(1)
                            .and_then(|t| t.split('$').next())
                            .and_then(|t| t.parse().ok())
                            .unwrap_or(0),
                    );
                    assert_eq!(
                        c.map(|(i, j)| vec![i as i64, j as i64]),
                        Some(answer),
                        "zigzag {seed}"
                    );
                }
                _ => panic!("unexpected kind"),
            }
        }
    }

    #[test]
    fn diagonal_accepts_any_valid_answer() {
        for seed in 0..300 {
            let q = gen_diagonal(seed);
            // Every other valid choice: for each place use the smallest allowed digit
            // different from the diagonal digit. Recover the diagonal from the feedback.
            let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
                panic!("not custom");
            };
            let k = sample_answer.trim_start_matches("0.").len();
            // Build rows back from the prompt.
            let diag: Vec<u8> = (1..=k)
                .map(|n| {
                    let tag = format!("$x_{{{n}}} = 0.");
                    let row = q.prompt.split(&tag).nth(1).unwrap_or("");
                    row.as_bytes().get(n - 1).map(|b| b - b'0').unwrap_or(0)
                })
                .collect();
            let alt: String = diag
                .iter()
                .map(|&d| if d == 1 { '2' } else { '1' })
                .collect();
            assert!(q.grade_text(&alt).correct, "diag {seed} alt {alt}");
            assert!(q.grade_text(&format!("0.{alt}...")).correct);
            assert!(q.grade_text(&format!(" {} ", alt)).correct);
            // Wrong: copy the diagonal digit (when it is allowed) or use a banned digit.
            let copy: String = diag
                .iter()
                .enumerate()
                .map(|(n, &d)| if n == 0 { char::from(b'0' + d) } else { '1' })
                .collect();
            assert!(
                !q.grade_text(&copy).correct,
                "diag {seed}: copied diagonal digit accepted"
            );
            assert!(!q.grade_text(&alt[..k - 1]).correct, "too short accepted");
            assert!(!q.grade_text("").correct);
            assert!(!q.grade_text("abc").correct);
            let mut nine = alt.clone().into_bytes();
            nine[k - 1] = b'9';
            assert!(
                !q.grade_text(&String::from_utf8(nine).unwrap_or_default())
                    .correct
            );
        }
    }

    #[test]
    fn first_questions_are_stable() {
        // Browser tests rely on seed 0: just pin that it is a question of the expected kind.
        assert!(matches!(
            gen_alpha(0).kind,
            QuestionKind::Numeric { .. } | QuestionKind::ListAnswer { .. }
        ));
        assert!(matches!(gen_diagonal(0).kind, QuestionKind::Custom { .. }));
    }

    #[test]
    fn cantor_b_edge_cases_and_brute_force() {
        let (mut empty, mut size_one, mut nonempty) = (0, 0, 0);
        for seed in 0..300 {
            let q = gen_cantor_b(seed);
            let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
                panic!("custom expected");
            };
            let set = parse_answer_set(sample_answer).unwrap();
            // B never equals f(x) for any listed value: it differs at x.
            assert!(q.grade_text(sample_answer).correct);
            if set.is_empty() {
                empty += 1;
                assert!(q.grade_text("{}").correct);
                assert!(q.grade_text("\u{2205}").correct);
                assert!(!q.grade_text("{1}").correct);
            } else {
                nonempty += 1;
                assert!(!q.grade_text("{}").correct);
                let mut bigger = set.clone();
                bigger.insert(7);
                let t = format!(
                    "{{{}}}",
                    bigger
                        .iter()
                        .map(i64::to_string)
                        .collect::<Vec<_>>()
                        .join(",")
                );
                assert!(!q.grade_text(&t).correct);
            }
            if q.prompt.contains(r"A = \{1\}") {
                size_one += 1;
            }
            assert!(!q.grade_text("zzz").correct);
        }
        assert!(
            empty > 5 && nonempty > 100 && size_one > 10,
            "{empty} {nonempty} {size_one}"
        );
        // |A| = 1: f(1) = {} gives B = {1}; f(1) = {1} gives B = {}.
        assert_eq!(diagonal_set(&[0]), Some(1));
        assert_eq!(diagonal_set(&[1]), Some(0));
    }

    /// Reviewer check: re-solve `pr-5.3-cantorB` from the prompt with independent code.
    #[test]
    fn independent_resolve_cantor_b() {
        for seed in 0..200 {
            let q = gen_cantor_b(seed);
            let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
                panic!("custom expected");
            };
            let mut b = Vec::new();
            let mut count = 0;
            for part in q.prompt.split("f(").skip(1) {
                let Some((x, rest)) = part.split_once(") = ") else {
                    continue;
                };
                let Ok(x) = x.parse::<i64>() else { continue };
                count += 1;
                let fx: Vec<i64> = if rest.starts_with(r"\emptyset") {
                    Vec::new()
                } else {
                    let inner = rest.trim_start_matches(r"\{");
                    let inner = &inner[..inner.find(r"\}").expect("closing brace")];
                    inner
                        .split(',')
                        .map(|t| t.trim().parse().expect("int"))
                        .collect()
                };
                if !fx.contains(&x) {
                    b.push(x);
                }
            }
            assert!((1..=4).contains(&count), "{}", q.prompt);
            let mine = format!(
                "{{{}}}",
                b.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
            );
            assert_eq!(&mine, sample_answer, "seed {seed}");
        }
    }
}
