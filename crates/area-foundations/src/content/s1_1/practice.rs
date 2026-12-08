//! Practice generators of Notes §1.1.
//!
//! Exact answers and feedback come from `engine::defs`. Conventions follow
//! the notes: `0 | a` is undefined, `0` is even, `0` and `1` are neither
//! prime nor composite, `a > b` means `a - b` is in the naturals and nonzero.

use std::collections::BTreeSet;

use dm_kit::practice::{parse_int, Grade, Question, QuestionKind};
use dm_kit::{PracticeGen, Rng};

use crate::engine::defs::{self, Divides, NeitherReason, Parity, Primality};

/// The generators of this section, in lesson order.
pub fn generators() -> Vec<PracticeGen> {
    vec![
        PracticeGen {
            id: "divides",
            title: "Does b divide a?",
            generate: gen_divides,
        },
        PracticeGen {
            id: "prime-composite",
            title: "Prime, composite or neither",
            generate: gen_prime_composite,
        },
        PracticeGen {
            id: "parity-witness",
            title: "Even or odd, with a witness",
            generate: gen_parity_witness,
        },
        PracticeGen {
            id: "order-def",
            title: "Order from the definition",
            generate: gen_order,
        },
        PracticeGen {
            id: "gcd-def",
            title: "gcd from the definition",
            generate: gen_gcd,
        },
    ]
}

/// Parenthesise a negative number for use inside a product.
fn par(x: impl std::fmt::Display + Copy) -> String {
    let s = x.to_string();
    if s.starts_with('-') {
        format!("({s})")
    } else {
        s
    }
}

// ---------------------------------------------------------------- G-1.1-1

fn gen_divides(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let b = if rng.index(10) == 0 {
        0
    } else {
        rng.nonzero(-12, 12)
    };
    let a = if b != 0 && rng.coin() {
        let lim = 60 / b.abs();
        b * rng.range(-lim, lim)
    } else {
        rng.range(-60, 60)
    };
    let explanation = match defs::divides(b, a) {
        Divides::Undefined => String::from(
            "The definition of $b \\mid a$ requires $b \\neq 0$, and here $b = 0$, so the statement is not defined (neither true nor false)."
        ),
        Divides::Yes { n } => format!(
            "${a} = {} \\cdot {}$ with the integer ${n}$, so ${b} \\mid {a}$.",
            par(b),
            par(n)
        ),
        Divides::No { below, above } => format!(
            "The multiples of ${b}$ closest to ${a}$ are ${below}$ and ${above}$, and ${below} < {a} < {above}$, so no integer $n$ gives ${a} = {} \\cdot n$.",
            par(b)
        ),
    };
    let correct = match defs::divides(b, a) {
        Divides::Yes { .. } => 0,
        Divides::No { .. } => 1,
        Divides::Undefined => 2,
    };
    Question {
        prompt: format!(
            "Use the definition of divisibility. Which statement is right about ${b} \\mid {a}$?"
        ),
        kind: QuestionKind::MultipleChoice {
            options: vec![
                "True: it holds".to_string(),
                "False: it does not hold".to_string(),
                "Not defined".to_string(),
            ],
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G-1.1-2

fn gen_prime_composite(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let n = match rng.index(10) {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => rng.range(-5, -1),
        4 | 5 => {
            // an odd composite
            let mut x = rng.range(9, 149) | 1;
            while !matches!(defs::classify(x), Primality::Composite { .. }) {
                x += 2;
            }
            x
        }
        _ => rng.range(-5, 150),
    };
    let (correct, explanation) = match defs::classify(n) {
        Primality::Prime => (
            0,
            format!("The positive divisors of ${n}$ are only $1$ and ${n}$, and ${n} > 1$, so it is prime."),
        ),
        Primality::Composite { a, b } => (
            1,
            format!("${n} = {a} \\cdot {b}$ with $1 < {a}$ and ${b} < {n}$, so ${n} > 1$ has a divisor other than $1$ and itself: it is composite."),
        ),
        Primality::Neither { reason } => (
            2,
            match reason {
                NeitherReason::Negative => {
                    format!("${n}$ is not greater than $1$, and both definitions need that, so it is neither.")
                }
                NeitherReason::Zero => {
                    "$0$ is not greater than $1$, and both definitions need that, so it is neither.".to_string()
                }
                NeitherReason::One => {
                    "$1$ is not greater than $1$, and both definitions need that, so it is neither.".to_string()
                }
            },
        ),
        Primality::TooLarge => (2, String::new()),
    };
    Question {
        prompt: format!("Classify ${n}$ using the definitions of prime and composite."),
        kind: QuestionKind::MultipleChoice {
            options: vec![
                "Prime".to_string(),
                "Composite".to_string(),
                "Neither prime nor composite".to_string(),
            ],
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G-1.1-3

/// Parse "even, k" / "odd, k" (separators: comma, semicolon, space).
fn parse_parity(text: &str) -> Result<(bool, i64), String> {
    let toks: Vec<&str> = text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect();
    let (word, num) = match toks.as_slice() {
        [w, k] => (*w, *k),
        _ => return Err("Type the word even or odd, then the integer k, e.g. odd, -4.".into()),
    };
    let odd = match word.to_lowercase().as_str() {
        "even" => false,
        "odd" => true,
        _ => return Err("The first part must be the word even or odd.".into()),
    };
    Ok((odd, parse_int(num)?))
}

fn gen_parity_witness(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let n = rng.range(-99, 99);
    let (odd, k, explanation) = match defs::parity(n) {
        Parity::Even { k } => (
            false,
            k,
            format!(
                "${n} = 2 \\cdot {}$, so ${n}$ is even with $k = {k}$.",
                par(k)
            ),
        ),
        Parity::Odd { k, .. } => (
            true,
            k,
            format!(
                "${n} = 2 \\cdot {} + 1$, so ${n}$ is odd with $k = {k}$.",
                par(k)
            ),
        ),
    };
    let word = if odd { "odd" } else { "even" };
    let kk = i64::try_from(k).unwrap_or(0);
    let expl = explanation.clone();
    let mut q = Question::custom(
        format!(
            "Is ${n}$ even or odd? Give the integer $k$ with ${n} = 2k$ (even) or ${n} = 2k + 1$ (odd). Type the word, then $k$, e.g. odd, 3."
        ),
        format!("{word}, {kk}"),
        explanation,
        move |text| match parse_parity(text) {
            Err(e) => Grade {
                correct: false,
                feedback: e,
            },
            Ok((o, v)) => {
                if o == odd && v == kk {
                    Grade {
                        correct: true,
                        feedback: format!("Correct. {expl}"),
                    }
                } else {
                    Grade {
                        correct: false,
                        feedback: format!("Not quite. The answer is {word}, ${kk}$. {expl}"),
                    }
                }
            }
        },
    );
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("The word even or odd, then k, e.g. odd, 3");
    }
    q
}

// ---------------------------------------------------------------- G-1.1-4

fn tf(x: bool) -> &'static str {
    if x {
        "true"
    } else {
        "false"
    }
}

fn gen_order(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let a = rng.range(-20, 20);
    let b = if rng.index(5) == 0 {
        a
    } else {
        rng.range(-20, 20)
    };
    let ab = defs::order(a, b);
    let ba = defs::order(b, a);
    let flags = [ab.ge, ab.gt, ba.ge, ba.gt];
    let correct: BTreeSet<usize> = (0..4).filter(|&i| flags[i]).collect();
    let explanation = format!(
        "Here $a - b = {}$ and $b - a = {}$. A difference gives $\\ge$ when it is in $\\mathbb{{N}}$ (zero counts) and $>$ when it is in $\\mathbb{{N}}$ and not $0$. So $a \\ge b$ is {}, $a > b$ is {}, $b \\ge a$ is {}, $b > a$ is {}.",
        ab.diff, ba.diff, tf(ab.ge), tf(ab.gt), tf(ba.ge), tf(ba.gt)
    );
    Question {
        prompt: format!(
            "For $a = {a}$ and $b = {b}$, tick every statement that is true by the definitions of $\\ge$ and $>$."
        ),
        kind: QuestionKind::SelectMany {
            options: vec![
                r"$a \ge b$".to_string(),
                r"$a > b$".to_string(),
                r"$b \ge a$".to_string(),
                r"$b > a$".to_string(),
            ],
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G-1.1-5

fn gen_gcd(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let m = rng.range(2, 60);
    let n = rng.range(2, 60);
    let (d, common) = defs::gcd_by_def(m, n).map_or((1, vec![1]), |c| (c.d, c.common));
    let list = common
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    Question {
        prompt: format!(
            "Using the definition of the greatest common divisor, find $\\gcd({m}, {n})$."
        ),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(d).unwrap_or(1),
        },
        explanation: format!(
            "The positive common divisors of ${m}$ and ${n}$ are ${list}$, and the greatest is ${d}$."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::practice::Answer;

    fn wrong_answer(q: &Question) -> Answer {
        match &q.kind {
            QuestionKind::MultipleChoice { options, correct } => {
                Answer::Choice((correct + 1) % options.len())
            }
            QuestionKind::Numeric { answer } => Answer::Int(answer + 1),
            QuestionKind::TrueFalse { answer } => Answer::Bool(!answer),
            QuestionKind::SelectMany { correct, .. } => {
                let mut c = correct.clone();
                if !c.remove(&0) {
                    c.insert(0);
                }
                Answer::Choices(c)
            }
            QuestionKind::Custom { .. } => Answer::Text("nonsense".into()),
            _ => Answer::Int(0),
        }
    }

    #[test]
    fn generators_are_consistent() {
        let gens = generators();
        assert_eq!(gens.len(), 5);
        for g in &gens {
            for seed in (0..200).chain([u64::MAX]) {
                let q = (g.generate)(seed);
                let ctx = format!("{} seed {seed}", g.id);
                assert!(q.grade(&q.correct_answer()).correct, "{ctx}: reference");
                assert!(
                    !q.grade(&wrong_answer(&q)).correct,
                    "{ctx}: wrong grades wrong"
                );
                for t in q.texts() {
                    assert!(!t.trim().is_empty(), "{ctx}: empty text");
                }
                assert!(!q.explanation.is_empty(), "{ctx}: explanation");
                if let QuestionKind::MultipleChoice { options, .. }
                | QuestionKind::SelectMany { options, .. } = &q.kind
                {
                    let set: BTreeSet<_> = options.iter().collect();
                    assert_eq!(set.len(), options.len(), "{ctx}: options distinct");
                }
            }
        }
    }

    #[test]
    fn parity_grader_accepts_variants_and_rejects_others() {
        let q = gen_parity_witness(0);
        let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
            panic!("custom")
        };
        let (odd, k) = parse_parity(sample_answer).unwrap();
        let word = if odd { "ODD" } else { "Even" };
        assert!(q.grade_text(&format!("{word} {k}")).correct);
        assert!(q.grade_text(&format!("{word}; +{k}")).correct || k < 0);
        let other = if odd { "even" } else { "odd" };
        assert!(!q.grade_text(&format!("{other}, {k}")).correct);
        assert!(!q.grade_text(&format!("{word}, {}", k + 1)).correct);
        assert!(!q.grade_text("").correct);
    }

    #[test]
    fn divides_covers_all_three_outcomes() {
        let mut seen = [false; 3];
        for seed in 0..200 {
            if let QuestionKind::MultipleChoice { correct, .. } = gen_divides(seed).kind {
                seen[correct] = true;
            }
        }
        assert_eq!(seen, [true; 3]);
    }

    #[test]
    fn prime_composite_covers_all_outcomes() {
        let mut seen = [false; 3];
        for seed in 0..200 {
            if let QuestionKind::MultipleChoice { correct, .. } = gen_prime_composite(seed).kind {
                seen[correct] = true;
            }
        }
        assert_eq!(seen, [true; 3]);
    }
}
