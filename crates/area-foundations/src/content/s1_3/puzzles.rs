//! "Arrange the proof steps" puzzles of Notes §1.3.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::Cite;

use super::SECTION;

/// The puzzles of this section, in lesson order.
pub fn puzzles() -> Vec<Puzzle> {
    vec![gcd_prime_test(), euclid_lemma(), coprime_product()]
}

pub(super) fn gcd_prime_test() -> Puzzle {
    Puzzle {
        id: "gcd-prime-test",
        title: "A prime and an integer: divides or coprime",
        claim: r"If $p$ is prime and $n$ is an integer, then $p \mid n$ or $\gcd(p, n) = 1$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.3.0.4", 24)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $p$ be prime and $n$ an integer. If $p \mid n$ we are done, so suppose $p \nmid n$ and show $\gcd(p, n) = 1$.",
                after: &[],
            },
            Step {
                id: "nonzero",
                text: r"Since $p \mid 0$, the assumption $p \nmid n$ forces $n \ne 0$, so $g := \gcd(p, n)$ is available (for negative $n$ read it as $\gcd(p, |n|)$).",
                after: &["assume"],
            },
            Step {
                id: "prime-divisors",
                text: r"As $p$ is prime, its only positive divisors are $1$ and $p$.",
                after: &["assume"],
            },
            Step {
                id: "gcd-facts",
                text: r"By the definition of the gcd, $g > 0$, $g \mid p$ and $g \mid n$.",
                after: &["nonzero"],
            },
            Step {
                id: "two-options",
                text: r"So $g$ is a positive divisor of $p$: $g = 1$ or $g = p$.",
                after: &["prime-divisors", "gcd-facts"],
            },
            Step {
                id: "exclude",
                text: r"If $g = p$, then $g \mid n$ says $p \mid n$, contradicting $p \nmid n$.",
                after: &["two-options", "assume"],
            },
            Step {
                id: "conclude",
                text: r"Hence $g = 1$, that is, $\gcd(p, n) = 1$.",
                after: &["exclude"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "always-p",
                text: r"Since $g \mid p$, we get $g = p$.",
                why: r"a divisor of a prime may also be $1$; $g \mid p$ only leaves the two options $1$ and $p$.",
            },
            Distractor {
                id: "smaller",
                text: r"Since $p \nmid n$, we get $n < p$.",
                why: r"not dividing says nothing about size: $5 \nmid 12$ although $12 > 5$.",
            },
            Distractor {
                id: "divisors-of-n",
                text: r"As $p$ is prime, the only positive divisors of $n$ are $1$ and $n$.",
                why: r"primality of $p$ says nothing about the divisors of $n$; for $p = 3$, $n = 10$ the divisors of $n$ include $2$ and $5$.",
            },
        ],
    }
}

pub(super) fn euclid_lemma() -> Puzzle {
    Puzzle {
        id: "euclid-lemma",
        title: "Euclid's lemma",
        claim: r"If $p$ is prime, $m, n$ are integers and $p \mid mn$, then $p \mid m$ or $p \mid n$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.3.0.5", 24)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $p$ be prime and $m, n$ integers with $p \mid mn$; write $mn = pk$ for an integer $k$.",
                after: &[],
            },
            Step {
                id: "case",
                text: r"Split on $p \mid m$: if it holds the claim is true; otherwise $p \nmid m$ and it remains to show $p \mid n$.",
                after: &["assume"],
            },
            Step {
                id: "gcd",
                text: r"By Proposition 1.3.0.4, $\gcd(p, m) = 1$.",
                after: &["case"],
            },
            Step {
                id: "bezout",
                text: r"Here $m \neq 0$, since $p \mid 0$ but $p \nmid m$; so Corollary 1.3.0.2 applies to the non-zero integers $p, m$: there are integers $s, t$ with $1 = sp + tm$.",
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
                text: r"$p \mid tmn$: from $mn = pk$ (the $k$ of the first step) we get $tmn = p \cdot (tk)$.",
                after: &["assume", "bezout"],
            },
            Step {
                id: "conclude",
                text: r"$p$ divides both summands, so it divides their sum $n$ (Exercise 1.2.2.5, p. 21).",
                after: &["multiply", "first-term", "second-term"],
            },
            Step {
                id: "either-case",
                text: r"So in either case $p \mid m$ or $p \mid n$.",
                after: &["conclude"],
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

pub(super) fn coprime_product() -> Puzzle {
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
                text: r"No common prime factor means $\gcd(m, n) = 1$ (a recalled fact), so Corollary 1.3.0.2 gives integers $s, t$ with $1 = sm + tn$.",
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
            "either-case",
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
    fn gcd_prime_test_orders_and_distractors() {
        let g = gcd_prime_test();
        let alt = [
            "assume",
            "prime-divisors",
            "nonzero",
            "gcd-facts",
            "two-options",
            "exclude",
            "conclude",
        ];
        assert!(g.check(&alt).solved);
        let mut shuffled = alt;
        shuffled.swap(0, 6);
        assert!(!g.check(&shuffled).solved);
    }

    #[test]
    fn every_puzzle_solves_in_order_and_rejects_each_distractor() {
        for p in puzzles() {
            let order: Vec<&str> = p.steps.iter().map(|s| s.id).collect();
            assert!(p.check(&order).solved, "{} intended order", p.id);
            for d in &p.distractors {
                let mut with = order.clone();
                with.push(d.id);
                assert!(!p.check(&with).solved, "{} accepted {}", p.id, d.id);
                assert!(!p.check(&[d.id]).solved);
            }
        }
    }
}
