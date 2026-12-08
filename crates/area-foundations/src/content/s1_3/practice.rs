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
            id: "gcd-bezout",
            title: "gcd and a Bézout certificate",
            generate: gen_gcd_bezout,
        },
        PracticeGen {
            id: "solvable-one",
            title: "Can 1 = pm + qn?",
            generate: gen_solvable_one,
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
    pick_mn_in(seed, 60)
}

/// Like [`pick_mn`] with `m` in `-bound..=bound`.
fn pick_mn_in(seed: u64, bound: i64) -> (i64, i64) {
    let mut rng = Rng::new(seed);
    let n = rng.range(2, 12);
    let mut m = rng.range(-bound, bound);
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
    let (m, n) = pick_mn_in(seed.wrapping_add(1000), 99);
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
            r"Which pair $(q, r)$ satisfies $m = n \cdot q + r$ and $0 \le r < n$ for $m = {m}$ and $n = {n}$?"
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

/// Parenthesise a negative number for use inside a product.
fn par(x: i64) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// `(g, s, t)` with `g = gcd(a, b) > 0` and `s*a + t*b = g`, for `a, b > 0`.
fn ext_gcd_pos(a: i64, b: i64) -> (i64, i64, i64) {
    let (mut r0, mut r1) = (a, b);
    let (mut s0, mut s1) = (1, 0);
    let (mut t0, mut t1) = (0, 1);
    while r1 != 0 {
        let k = r0 / r1;
        (r0, r1) = (r1, r0 - k * r1);
        (s0, s1) = (s1, s0 - k * s1);
        (t0, t1) = (t1, t0 - k * t1);
    }
    (r0, s0, t0)
}

fn signed_term(c: i64, x: &str) -> String {
    if c < 0 {
        format!(r"- {} \cdot {x}", -c)
    } else {
        format!(r"+ {c} \cdot {x}")
    }
}

fn gen_gcd_bezout(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    // Half of the time force a common factor of at least 2.
    let g = if rng.coin() { rng.range(2, 12) } else { 1 };
    let lo = (6 + g - 1) / g;
    let hi = 99 / g;
    let a = rng.range(lo, hi);
    let mut b = rng.range(lo, hi);
    if b == a {
        b = if b < hi { b + 1 } else { b - 1 };
    }
    let (mut m, mut n) = (a * g, b * g);
    if rng.index(4) == 0 {
        if rng.coin() {
            m = -m;
        } else {
            n = -n;
        }
    }
    let (d, s0, t0) = ext_gcd_pos(m.abs(), n.abs());
    let (s, t) = (s0 * m.signum(), t0 * n.signum());
    debug_assert_eq!(s * m + t * n, d);
    // The right triple; one with the identity true but d too large; two
    // where the identity fails.
    let mut triples = vec![
        (d, s, t),
        (2 * d, 2 * s, 2 * t),
        (d, s + 1, t),
        (d, s, t - 1),
    ];
    rng.shuffle(&mut triples);
    let correct = triples.iter().position(|x| *x == (d, s, t)).unwrap_or(0);
    let options = triples
        .iter()
        .map(|(x, y, z)| format!(r"$d = {x},\ s = {y},\ t = {z}$"))
        .collect();
    Question {
        prompt: format!(
            r"For $m = {m}$ and $n = {n}$, which triple has $d = \gcd(m, n)$ (read as $\gcd(|m|, |n|)$) and integers $s, t$ with $d = s \cdot m + t \cdot n$?"
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation: format!(
            r"$\gcd(|{m}|, |{n}|) = {d}$ and ${d} = {} \cdot {} {}$. Other pairs $(s, t)$ also work, since $s, t$ are not unique (Corollary 1.3.0.2); the triple with $d = {}$ satisfies the equation but $d$ is not the greatest common divisor, and the remaining two break the equation.",
            par(s),
            par(m),
            signed_term(t, &par(n)),
            2 * d
        ),
    }
}

const PRIMES: [i64; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];

fn gen_solvable_one(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let p = PRIMES[rng.index(PRIMES.len())];
    let q = if rng.index(10) < 3 {
        p
    } else {
        let mut q = PRIMES[rng.index(PRIMES.len())];
        if q == p {
            q = PRIMES[(PRIMES.iter().position(|x| *x == p).unwrap_or(0) + 1) % PRIMES.len()];
        }
        q
    };
    let explanation = if p == q {
        format!(
            r"No. ${p}$ divides ${p} \cdot m + {p} \cdot n = {p}(m + n)$ for all integers $m, n$, but ${p}$ does not divide $1$ (it is bigger than $1$)."
        )
    } else {
        let (_, s, t) = ext_gcd_pos(p, q);
        format!(
            r"Yes. Distinct primes have no common divisor except $1$, so $\gcd({p}, {q}) = 1$ and Corollary 1.3.0.2 gives integers $m, n$. For example $1 = {} \cdot {p} {}$.",
            par(s),
            signed_term(t, &q.to_string())
        )
    };
    let primes_note = if p == q {
        format!("(Let $p = q = {p}$, a prime.)")
    } else {
        format!("(Both ${p}$ and ${q}$ are prime.)")
    };
    Question {
        prompt: format!(
            r"Do integers $m, n$ exist with ${p} \cdot m + {q} \cdot n = 1$? {primes_note}"
        ),
        kind: QuestionKind::TrueFalse { answer: p != q },
        explanation,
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
        explanation: if n == 1 {
            r"The condition $0 \le r < 1$ allows only $r = 0$, and it occurs (take $m = 0$)."
                .to_string()
        } else {
            format!(
                r"The condition $0 \le r < {n}$ allows exactly the integers from $0$ to ${}$, and each occurs (take $m = r$).",
                n - 1
            )
        },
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

    #[test]
    fn phrasing_special_cases() {
        let mut saw_one = false;
        let mut saw_same = false;
        for seed in 0..400 {
            let r = gen_possible_remainders(seed);
            if r.prompt.contains("$n = 1$") {
                saw_one = true;
                assert!(r.explanation.contains("only $r = 0$"), "{seed}");
                assert!(!r.explanation.contains("from $0$ to $0$"));
            }
            let c = gen_solvable_one(seed);
            if c.prompt.contains("p = q") {
                saw_same = true;
                assert!(!c.prompt.contains("Both"), "{seed}");
            }
        }
        assert!(saw_one && saw_same);
    }

    #[test]
    fn new_generators_are_sound() {
        let (mut yes, mut no) = (0, 0);
        for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
            for g in generators() {
                let q = (g.generate)(seed);
                assert!(
                    !q.prompt.is_empty() && !q.explanation.is_empty(),
                    "{}",
                    g.id
                );
                assert!(q.texts().iter().all(|t| !t.is_empty()));
                let right = q.correct_answer();
                assert!(q.grade(&right).correct, "{} {seed}", g.id);
                let wrong = match &q.kind {
                    QuestionKind::MultipleChoice { options, correct } => {
                        let set: BTreeSet<_> = options.iter().collect();
                        assert_eq!(set.len(), options.len(), "{} {seed}", g.id);
                        Some(dm_kit::practice::Answer::Choice(
                            (correct + 1) % options.len(),
                        ))
                    }
                    QuestionKind::TrueFalse { answer } => {
                        if *answer {
                            yes += 1
                        } else {
                            no += 1
                        }
                        Some(dm_kit::practice::Answer::Bool(!answer))
                    }
                    _ => None,
                };
                if let Some(w) = wrong {
                    assert!(!q.grade(&w).correct, "{} {seed}", g.id);
                }
            }
        }
        assert!(yes > 0 && no > 0);
    }

    #[test]
    fn ext_gcd_is_correct() {
        for a in 1..60 {
            for b in 1..60 {
                let (d, s, t) = ext_gcd_pos(a, b);
                assert_eq!(s * a + t * b, d);
                assert!(a % d == 0 && b % d == 0 && d > 0);
            }
        }
    }

    #[test]
    fn range_and_sample() {
        let ms: Vec<i64> = (0..400).map(|s| pick_mn_in(s + 1000, 99).0).collect();
        assert!(ms.iter().any(|m| m.abs() > 60) && ms.iter().all(|m| m.abs() <= 99));
        assert_eq!(ext_gcd_pos(84, 36).0, 12);
    }
}
