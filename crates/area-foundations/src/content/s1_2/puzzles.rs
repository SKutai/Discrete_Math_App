//! "Arrange the proof steps" puzzles of Notes §1.2.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::Cite;

use super::SECTION;

/// The puzzles of this section, in lesson order.
pub fn puzzles() -> Vec<Puzzle> {
    vec![
        divisibility_transitive(),
        prime_above_two_is_odd(),
        odd_squared_is_odd(),
    ]
}

pub(super) fn divisibility_transitive() -> Puzzle {
    Puzzle {
        id: "divisibility-transitive",
        title: "Divisibility is transitive",
        claim: r"Let $a$, $b$, $c$ be integers. If $a \mid b$ and $b \mid c$, then $a \mid c$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.2.0.3", 16)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Assume $a \mid b$ and $b \mid c$.",
                after: &[],
            },
            Step {
                id: "unfold",
                text: r"By the definition of divisibility there are integers $k$ and $\ell$ with $b = ak$ and $c = b\ell$.",
                after: &["assume"],
            },
            Step {
                id: "goal",
                text: r"The goal $a \mid c$ asks for an integer $m$ with $c = am$.",
                after: &["assume"],
            },
            Step {
                id: "substitute",
                text: r"Substitute $b = ak$ into $c = b\ell$: $c = (ak)\ell$.",
                after: &["unfold"],
            },
            Step {
                id: "regroup",
                text: r"Regroup the product: $c = a(k\ell)$.",
                after: &["substitute"],
            },
            Step {
                id: "integer",
                text: r"The product $k\ell$ is an integer, since $k$ and $\ell$ are integers (Notes Proposition 4.1.0.6).",
                after: &["unfold"],
            },
            Step {
                id: "conclude",
                text: r"With $m := k\ell$ we have $c = am$, so $a \mid c$.",
                after: &["regroup", "integer", "goal"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "sum-witness",
                text: r"Take $m := k + \ell$.",
                why: r"the algebra produces the product $k\ell$, not the sum: $a(k + \ell)$ is generally different from $c = a(k\ell)$.",
            },
            Distractor {
                id: "reuse-witness",
                text: r"Take $m := \ell$.",
                why: r"$\ell$ is the witness for $b \mid c$, so $c = b\ell$; the divisor now is $a$, and $c = a\ell$ would need $b = a$ or $\ell = 0$, so $\ell$ is not a witness in general.",
            },
            Distractor {
                id: "add-equations",
                text: r"Add the equations: $c = ak + b\ell$.",
                why: r"the two equations are $b = ak$ and $c = b\ell$; adding them does not give a formula for $c$, and $c$ is not the sum of $ak$ and $b\ell$.",
            },
        ],
    }
}

pub(super) fn prime_above_two_is_odd() -> Puzzle {
    Puzzle {
        id: "prime-above-two-is-odd",
        title: "A prime above 2 is odd",
        claim: r"If $p$ is prime and $p > 2$, then $p$ is odd.",
        cite: Some(Cite::item(SECTION, "Proposition 1.2.0.4", 16)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $p$ be a prime with $p > 2$.",
                after: &[],
            },
            Step {
                id: "reduce",
                text: r"Every integer is even or odd (Notes Proposition 4.1.0.5), so it suffices to show that $p$ is not even.",
                after: &["assume"],
            },
            Step {
                id: "suppose",
                text: r"Suppose, for contradiction, that $p = 2k$ for some integer $k$.",
                after: &["reduce"],
            },
            Step {
                id: "divisor",
                text: r"Then $k > 0$ and $k \mid p$, so by primality $k = 1$ or $k = p$.",
                after: &["suppose"],
            },
            Step {
                id: "case-one",
                text: r"If $k = 1$, then $p = 2$, contradicting $p > 2$.",
                after: &["divisor"],
            },
            Step {
                id: "case-p",
                text: r"If $k = p$, then $p = 2p$, so $p = 0$, contradicting $p > 1$.",
                after: &["divisor"],
            },
            Step {
                id: "conclude",
                text: r"Both cases are impossible, so $p$ is not even, and hence $p$ is odd.",
                after: &["case-one", "case-p"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "case-two",
                text: r"If $k = 2$, then $p = 4$, which is not prime.",
                why: r"primality does not make $k = 2$ a case: it says the positive divisor $k$ is $1$ or $p$, and nothing forces $k$ to be $2$.",
            },
            Distractor {
                id: "assume-odd",
                text: r"Suppose, for contradiction, that $p$ is odd, and derive an impossibility.",
                why: r"this route proves oddness by refuting “even”; assuming “odd” is assuming the conclusion, and no contradiction would follow.",
            },
            Distractor {
                id: "two-is-prime",
                text: r"Since $2$ is prime, $p = 2$, so $p$ is even.",
                why: r"the fact that $2$ is prime says nothing about $p$; it would also contradict the hypothesis $p > 2$.",
            },
        ],
    }
}

pub(super) fn odd_squared_is_odd() -> Puzzle {
    Puzzle {
        id: "odd-squared-is-odd",
        title: "Odd squared is odd",
        claim: r"Let $a$ be an integer. If $a$ is odd, then $a^2$ is odd.",
        cite: Some(Cite::item(SECTION, "Proposition 1.2.0.5", 17)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $a$ be an odd integer.",
                after: &[],
            },
            Step {
                id: "unfold",
                text: r"By the definition of odd, $a = 2k + 1$ for some integer $k$.",
                after: &["assume"],
            },
            Step {
                id: "goal",
                text: r"The goal is an integer $\ell$ with $a^2 = 2\ell + 1$.",
                after: &["assume"],
            },
            Step {
                id: "expand",
                text: r"Expand: $a^2 = (2k + 1)^2 = 4k^2 + 4k + 1$.",
                after: &["unfold"],
            },
            Step {
                id: "factor",
                text: r"Factor out $2$: $a^2 = 2(2k^2 + 2k) + 1$.",
                after: &["expand"],
            },
            Step {
                id: "integer",
                text: r"The number $2k^2 + 2k$ is an integer, since $k$ is an integer (Notes Corollary 4.1.0.7).",
                after: &["unfold"],
            },
            Step {
                id: "conclude",
                text: r"With $\ell := 2k^2 + 2k$ we have $a^2 = 2\ell + 1$, so $a^2$ is odd.",
                after: &["factor", "integer", "goal"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "drop-cross-term",
                text: r"Expand: $(2k + 1)^2 = 4k^2 + 1$.",
                why: r"the cross term is lost: $(2k + 1)^2 = 4k^2 + 4k + 1$, since $2 \cdot 2k \cdot 1 = 4k$.",
            },
            Distractor {
                id: "wrong-witness",
                text: r"Take $\ell := 2k + 1$.",
                why: r"then $2\ell + 1 = 4k + 3$, which is not $a^2$; the witness must be the number multiplied by $2$ in the factored form, namely $2k^2 + 2k$.",
            },
            Distractor {
                id: "even-form",
                text: r"By the definition of odd, $a = 2k$ for some integer $k$.",
                why: r"$2k$ is the form of an even number; an odd number is $2k + 1$.",
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_puzzle_solves_in_order_and_rejects_each_distractor() {
        for p in puzzles() {
            let order: Vec<&str> = p.steps.iter().map(|s| s.id).collect();
            assert!(p.check(&order).solved, "{} intended order", p.id);
            assert!(!p.distractors.is_empty(), "{}", p.id);
            for d in &p.distractors {
                let mut with = order.clone();
                with.push(d.id);
                assert!(!p.check(&with).solved, "{} accepted {}", p.id, d.id);
                assert!(!p.check(&[d.id]).solved);
                let mut replaced = order.clone();
                replaced.pop();
                replaced.push(d.id);
                assert!(!p.check(&replaced).solved, "{} swap {}", p.id, d.id);
            }
        }
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let t = divisibility_transitive();
        assert!(
            t.check(&[
                "assume",
                "goal",
                "unfold",
                "integer",
                "substitute",
                "regroup",
                "conclude"
            ])
            .solved
        );
        assert!(!t.check(&["assume", "regroup", "substitute"]).solved);
        let c = prime_above_two_is_odd();
        assert!(
            c.check(&["assume", "reduce", "suppose", "divisor", "case-p", "case-one", "conclude"])
                .solved
        );
        assert!(!c.check(&["assume", "suppose"]).solved);
        let o = odd_squared_is_odd();
        assert!(
            o.check(&["assume", "unfold", "integer", "expand", "factor", "goal", "conclude"])
                .solved
        );
        assert!(!o.check(&["assume", "unfold", "factor", "expand"]).solved);
    }

    #[test]
    fn puzzle_ids_are_the_ones_the_lesson_embeds() {
        let ids: Vec<&str> = puzzles().iter().map(|p| p.id).collect();
        assert_eq!(
            ids,
            [
                "divisibility-transitive",
                "prime-above-two-is-odd",
                "odd-squared-is-odd"
            ]
        );
    }
}
