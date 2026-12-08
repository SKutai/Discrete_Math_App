//! Notes §1.3 Division Algorithm (pp. 23-26): the reference section.
//!
//! Conventions (from the notes): the theorem is stated for integers `m` and
//! `n > 0` with `0 <= r < n` and `m = n·q + r`; `b | a` is only written for
//! `b != 0` (Definition 1.1.0.5); 0 is a natural number. All prose is ours.

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::division::divide;

pub const SECTION: &str = "1.3";
pub const LAB_DIVISION: &str = "division-explorer";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Division Algorithm",
        pages: (23, 26),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_DIVISION,
            title: "Division explorer",
            description: r"Pick integers $m$ and $n$ and watch $m$ land between two consecutive multiples of $n$: the lower one is $n \cdot q$ and the gap is the remainder $r$.",
        }],
        puzzles: vec![euclid_lemma(), coprime_product()],
        practice: vec![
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
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"Dividing one integer by another rarely comes out evenly. The Division Algorithm says what we can always do instead: write the dividend as a multiple of the divisor plus a small leftover. Many later proofs about divisibility, greatest common divisors and primes rest on it. The notes state it here and postpone its proof to Chapter 4, where the well-ordering principle is available.",
        )
        .cite(Cite::section(SECTION, 23)),
        Block::heading("The theorem"),
        Block::result(
            ResultKind::Theorem,
            Some("Division Algorithm"),
            r"Let $m$ and $n$ be integers with $n > 0$. Then there are integers $q$ and $r$ with $0 \le r < n$ such that $m = n \cdot q + r$.",
            None,
        )
        .cite(Cite::item(SECTION, "Theorem 1.3.0.1", 23)),
        Block::paragraph(
            r"We call $q$ the quotient and $r$ the remainder. Only the divisor is restricted: the dividend $m$ may be zero or negative, and then the quotient $q$ may be negative too. The remainder, however, is never negative.",
        ),
        Block::example(
            Some("Negative dividends"),
            r"For $m = -7$ and $n = 3$ we get $q = -3$ and $r = 2$, because $-7 = 3 \cdot (-3) + 2$ and $0 \le 2 < 3$. The pair $q = -2$, $r = -1$ also satisfies the equation, but its remainder is negative, so it is not the pair the theorem describes.",
        ),
        Block::pitfall(
            r"Many programming languages and calculators compute $-7 \,\%\, 3$ as $-1$: they round the quotient toward zero. That is not the remainder of the Division Algorithm, which must satisfy $0 \le r < n$.",
        ),
        Block::remark(
            r"The theorem only claims that suitable $q$ and $r$ exist; despite the name, its statement contains no procedure for finding them. (They are in fact unique, which the notes leave as Exercise 1.4.1.2.) Picture the multiples of $n$ as evenly spaced marks on the number line: $m$ lies on a mark or strictly between two neighbouring marks, $n \cdot q$ is the mark at or just left of $m$, and $r$ is the distance from that mark to $m$.",
        )
        .cite(Cite::section(SECTION, 24)),
        Block::lab(LAB_DIVISION),
        Block::practice("remainder"),
        Block::heading("Greatest common divisors"),
        Block::definition(
            "Divisor (recall)",
            r"For integers $a$ and $b$: if $a = b \cdot k$ for some integer $k$, then $a$ is a multiple of $b$ and $b$ is a divisor of $a$. When moreover $b \ne 0$ we write $b \mid a$, read “$b$ divides $a$”. So $b \mid a$ is only ever written with a non-zero $b$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.5", 7)),
        Block::definition(
            "Greatest common divisor (recall)",
            r"For positive integers $m$ and $n$, $\gcd(m, n)$ is the positive integer $d$ with $d \mid m$ and $d \mid n$ such that every positive $k$ with $k \mid m$ and $k \mid n$ satisfies $k \le d$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.11", 9)),
        Block::result(
            ResultKind::Corollary,
            None,
            r"Let $m$ and $n$ be non-zero integers. Then there is exactly one integer $d$ that is the greatest common divisor of $m$ and $n$. Moreover there are integers $s$ and $t$ with $d = s \cdot m + t \cdot n$.",
            None,
        )
        .cite(Cite::item(SECTION, "Corollary 1.3.0.2", 24)),
        Block::example(
            None,
            r"Take $m = 75$ and $n = 30$. The positive common divisors are $1, 3, 5, 15$, so $\gcd(75, 30) = 15$. One choice of coefficients is $s = 1$, $t = -2$: $$15 = 1 \cdot 75 + (-2) \cdot 30.$$ The coefficients are not unique: $s = 3$, $t = -7$ works as well, since $225 - 210 = 15$. Only $d$ is unique.",
        )
        .cite(Cite::item(SECTION, "Example 1.3.0.3", 24)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $p > 1$ be an integer. Then $p$ is prime if and only if for every integer $n$, either $p \mid n$ or $\gcd(p, n) = 1$.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.4", 24)),
        Block::remark(
            r"The notes leave the proof of this proposition as Exercise 1.3.1.1. Note that $n$ ranges over all integers: for $n = 0$ the first alternative holds, because $p \mid 0$.",
        )
        .cite(Cite::item(SECTION, "Exercise 1.3.1.1", 25)),
        Block::heading("Primes dividing products"),
        Block::result(
            ResultKind::Proposition,
            Some("Euclid's lemma"),
            r"Let $m$ and $n$ be integers and let $p$ be a prime. If $p \mid mn$, then $p \mid m$ or $p \mid n$.",
            Some(
                r"Suppose $p \mid mn$. If $p \mid m$ we are done, so assume $p \nmid m$; it remains to show $p \mid n$. By Proposition 1.3.0.4, $\gcd(p, m) = 1$, so Corollary 1.3.0.2 provides integers $s, t$ with $1 = sp + tm$. Multiplying by $n$ gives $n = spn + tmn$. The first summand is a multiple of $p$, and so is the second, since $mn$ is. A common divisor of two integers divides their sum, hence $p \mid n$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.5", 24)),
        Block::remark(
            r"The proof uses a standard move for conclusions of the form “$A$ or $B$”: if $A$ holds there is nothing to do, so we may assume $A$ fails and must then prove $B$. The extra assumption ($p \nmid m$ above) is exactly what makes the argument work.",
        )
        .cite(Cite::section(SECTION, 25)),
        Block::puzzle("euclid-lemma"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $m$ and $n$ be integers with no common prime factor. If $m \mid k$ and $n \mid k$, then $m \cdot n \mid k$.",
            Some(
                r"Write $k = mq$ and $k = nr$ with integers $q, r$. Having no common prime factor means $\gcd(m, n) = 1$, so Corollary 1.3.0.2 gives integers $s, t$ with $1 = sm + tn$. Multiply by $k$ and substitute a different expression for $k$ into each term: $$k = ksm + ktn = (nr)sm + (mq)tn = mn(rs + qt).$$ With $\ell := rs + qt$, which is an integer, $k = mn\ell$, so $mn \mid k$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.6", 25)),
        Block::pitfall(
            r"The hypothesis matters: $4 \mid 12$ and $6 \mid 12$, but $24 \nmid 12$. Here $4$ and $6$ share the prime factor $2$. Also, the letters $q$ and $r$ in this proof are just names for multipliers, not a quotient and remainder.",
        ),
        Block::puzzle("coprime-product"),
        Block::heading("Practice"),
        Block::practice("valid-pair"),
    ]
}

fn euclid_lemma() -> Puzzle {
    Puzzle {
        id: "euclid-lemma",
        title: "Euclid's lemma",
        claim: r"If $p$ is prime, $m, n$ are integers and $p \mid mn$, then $p \mid m$ or $p \mid n$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.3.0.5", 24)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $p$ be prime and $m, n$ integers with $p \mid mn$.",
                after: &[],
            },
            Step {
                id: "case",
                text: r"If $p \mid m$ we are done; so suppose $p \nmid m$ and show $p \mid n$.",
                after: &["assume"],
            },
            Step {
                id: "gcd",
                text: r"By Proposition 1.3.0.4, $\gcd(p, m) = 1$.",
                after: &["case"],
            },
            Step {
                id: "bezout",
                text: r"By Corollary 1.3.0.2 there are integers $s, t$ with $1 = sp + tm$.",
                after: &["gcd"],
            },
            Step {
                id: "multiply",
                text: r"Multiplying by $n$: $n = spn + tmn$.",
                after: &["bezout"],
            },
            Step {
                id: "first-term",
                text: r"$p \mid spn$, since $spn = p \cdot (sn)$.",
                after: &["bezout"],
            },
            Step {
                id: "second-term",
                text: r"$p \mid tmn$: from $mn = pk$ we get $tmn = p \cdot (tk)$.",
                after: &["assume", "bezout"],
            },
            Step {
                id: "conclude",
                text: r"$p$ divides both summands, so it divides their sum $n$.",
                after: &["multiply", "first-term", "second-term"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "not-product",
                text: r"Since $p \nmid m$, also $p \nmid mn$.",
                why: r"this contradicts the hypothesis instead of using it, and it is false in general: $3 \nmid 2$ but $3 \mid 2 \cdot 3$.",
            },
            Distractor {
                id: "p-is-one",
                text: r"Since $\gcd(p, m) = 1$, we get $p = 1$.",
                why: r"$\gcd(p, m) = 1$ only says that $1$ is the largest positive common divisor; a prime is greater than $1$.",
            },
            Distractor {
                id: "times-m",
                text: r"Multiplying $1 = sp + tm$ by $m$ gives $m = spm + tm^2$, so $p \mid m$.",
                why: r"nothing shows $p \mid tm^2$, and we are in the case $p \nmid m$; the useful multiplier is $n$.",
            },
        ],
    }
}

fn coprime_product() -> Puzzle {
    Puzzle {
        id: "coprime-product",
        title: "Coprime divisors multiply",
        claim: r"If $m, n$ have no common prime factor, $m \mid k$ and $n \mid k$, then $mn \mid k$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.3.0.6", 25)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Suppose $m \mid k$ and $n \mid k$, where $m, n$ have no common prime factor.",
                after: &[],
            },
            Step {
                id: "unfold",
                text: r"Write $k = mq$ and $k = nr$ with integers $q, r$.",
                after: &["assume"],
            },
            Step {
                id: "bezout",
                text: r"As $\gcd(m, n) = 1$, Corollary 1.3.0.2 gives integers $s, t$ with $1 = sm + tn$.",
                after: &["assume"],
            },
            Step {
                id: "times-k",
                text: r"Multiply by $k$: $k = ksm + ktn$.",
                after: &["bezout"],
            },
            Step {
                id: "substitute",
                text: r"Use $k = nr$ in the first term and $k = mq$ in the second: $k = nrsm + mqtn$.",
                after: &["unfold", "times-k"],
            },
            Step {
                id: "factor",
                text: r"Factor out $mn$: $k = mn(rs + qt)$.",
                after: &["substitute"],
            },
            Step {
                id: "conclude",
                text: r"With the integer $\ell := rs + qt$ we have $k = mn\ell$, so $mn \mid k$.",
                after: &["factor"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "same-sub",
                text: r"Use $k = mq$ in both terms: $k = mqsm + mqtn$.",
                why: r"this only gives back $k = mq(sm + tn) = mq$; the factor $mn$ never appears.",
            },
            Distractor {
                id: "ell-one",
                text: r"Take $\ell := sm + tn$.",
                why: r"$sm + tn = 1$, so this would claim $k = mn$.",
            },
            Distractor {
                id: "square",
                text: r"Since $m \mid k$ and $n \mid k$, $mn \mid k^2$, which proves the claim.",
                why: r"$mn \mid k^2$ is true but is not the claim, and the hypothesis on prime factors is never used: $m = n = k = 2$ shows it is needed.",
            },
        ],
    }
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
    let (q, r) = divide(m, n).unwrap_or((0, 0));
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
    let (q, r) = divide(m, n).unwrap_or((0, 0));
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
    let (q, r) = divide(m, n).unwrap_or((0, 0));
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
    fn puzzles_accept_alternative_orders() {
        let p = euclid_lemma();
        let alt = [
            "assume",
            "case",
            "gcd",
            "bezout",
            "second-term",
            "first-term",
            "multiply",
            "conclude",
        ];
        assert!(p.check(&alt).solved);
        let c = coprime_product();
        let alt = [
            "assume",
            "bezout",
            "times-k",
            "unfold",
            "substitute",
            "factor",
            "conclude",
        ];
        assert!(c.check(&alt).solved);
        assert!(!c.check(&["assume", "same-sub"]).solved);
    }

    #[test]
    fn generators_are_consistent() {
        for seed in 0..200 {
            for g in section().practice {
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
    fn section_is_valid() {
        assert!(
            section().problems().is_empty(),
            "{:?}",
            section().problems()
        );
    }
}
