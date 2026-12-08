//! "Arrange the proof steps" puzzles of Notes §1.3.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::Cite;

use super::SECTION;

/// The puzzles of this section, in lesson order.
pub fn puzzles() -> Vec<Puzzle> {
    vec![euclid_lemma(), coprime_product()]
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
}
