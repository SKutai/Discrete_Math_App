//! Practice generators of Notes §1.3.

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::{PracticeGen, Rng};

use crate::engine::division::divide;

/// The generators of this section, in lesson order.
pub fn generators() -> Vec<PracticeGen> {
    vec![
        PracticeGen {
            id: "remainder",
            title: "Find the remainder",
            generate: gen_remainder,
        },
        PracticeGen {
            id: "quotient-remainder",
            title: "Quotient and remainder",
            generate: gen_quotient_remainder,
        },
        PracticeGen {
            id: "valid-pair",
            title: "Which pair is right?",
            generate: gen_valid_pair,
        },
        PracticeGen {
            id: "possible-remainders",
            title: "All possible remainders",
            generate: gen_possible_remainders,
        },
    ]
}

/// A dividend and positive divisor for practice: `m` in `-60..=60`, `n` in `2..=12`.
fn pick_mn(seed: u64) -> (i64, i64) {
    let mut rng = Rng::new(seed);
    let n = rng.range(2, 12);
    let mut m = rng.range(-60, 60);
    // Mostly avoid exact multiples so the remainder is interesting.
    if m.rem_euclid(n) == 0 && rng.coin() {
        m += 1;
    }
    (m, n)
}

fn identity(m: i64, n: i64, q: i64, r: i64) -> String {
    let qs = if q < 0 {
        format!("({q})")
    } else {
        q.to_string()
    };
    format!(r"${m} = {n} \cdot {qs} + {r}$ and $0 \le {r} < {n}$")
}

fn gen_remainder(seed: u64) -> Question {
    let (m, n) = pick_mn(seed);
    let (q, r) = divide(m, n).map_or((0, 0), |d| (d.q, d.r));
    Question {
        prompt: format!(
            r"Apply the Division Algorithm to $m = {m}$ and $n = {n}$. What is the remainder $r$?"
        ),
        kind: QuestionKind::Numeric { answer: r },
        explanation: format!("{}.", identity(m, n, q, r)),
    }
}

fn gen_quotient_remainder(seed: u64) -> Question {
    let (m, n) = pick_mn(seed.wrapping_add(1000));
    let (q, r) = divide(m, n).map_or((0, 0), |d| (d.q, d.r));
    Question {
        prompt: format!(
            r"Find $q$ and $r$ with $m = n \cdot q + r$ and $0 \le r < n$ for $m = {m}$, $n = {n}$. Type them in the order $q, r$."
        ),
        kind: QuestionKind::ListAnswer { answer: vec![q, r] },
        explanation: format!("{}.", identity(m, n, q, r)),
    }
}

fn gen_valid_pair(seed: u64) -> Question {
    let (m, n) = pick_mn(seed.wrapping_add(2000));
    let (q, r) = divide(m, n).map_or((0, 0), |d| (d.q, d.r));
    let mut rng = Rng::new(seed);
    // The right pair, two pairs that satisfy the identity but break the
    // remainder condition, and one that breaks the identity.
    let mut pairs = vec![(q, r), (q + 1, r - n), (q - 1, r + n), (q, r + 1)];
    rng.shuffle(&mut pairs);
    let correct = pairs.iter().position(|p| *p == (q, r)).unwrap_or(0);
    Question {
        prompt: format!(
            r"Which pair $(q, r)$ is the one the Division Algorithm gives for $m = {m}$ and $n = {n}$?"
        ),
        kind: QuestionKind::MultipleChoice {
            options: pairs
                .iter()
                .map(|(a, b)| format!(r"$q = {a},\ r = {b}$"))
                .collect(),
            correct,
        },
        explanation: format!(
            "{}. The other pairs either break the equation or have a remainder outside $0 \\le r < {n}$.",
            identity(m, n, q, r)
        ),
    }
}

fn gen_possible_remainders(seed: u64) -> Question {
    let n = Rng::new(seed).range(1, 9);
    let answer: BTreeSet<i64> = (0..n).collect();
    Question {
        prompt: format!(
            r"Which remainders can occur when integers are divided by $n = {n}$? Type the set of all of them."
        ),
        kind: QuestionKind::SetAnswer { answer },
        explanation: format!(
            r"The condition $0 \le r < {n}$ allows exactly the integers from $0$ to ${}$, and each occurs (take $m = r$).",
            n - 1
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generators_are_consistent() {
        for seed in 0..200 {
            for g in generators() {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
            }
            if let QuestionKind::MultipleChoice { options, .. } = gen_valid_pair(seed).kind {
                let distinct: BTreeSet<_> = options.iter().collect();
                assert_eq!(distinct.len(), 4);
            }
        }
        assert_eq!(gen_possible_remainders(0).texts().len(), 3);
    }
}
