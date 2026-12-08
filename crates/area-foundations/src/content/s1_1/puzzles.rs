//! "Arrange the proof steps" puzzles of Notes §1.1.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::Cite;

use super::SECTION;

/// The puzzles of this section, in lesson order.
pub fn puzzles() -> Vec<Puzzle> {
    vec![
        order_by_definition(),
        ninety_one_composite(),
        unfold_before_proving(),
    ]
}

/// 3 > -2 straight from Definition 1.1.0.4.
pub(super) fn order_by_definition() -> Puzzle {
    Puzzle {
        id: "three-exceeds-minus-two",
        title: "3 > −2 from the definition",
        claim: r"$3 > -2$, using the definition of $>$ on the integers.",
        cite: Some(Cite::item(SECTION, "Definition 1.1.0.4", 6)),
        steps: vec![
            Step {
                id: "difference",
                text: r"Compute the difference: $3 - (-2) = 5$.",
                after: &[],
            },
            Step {
                id: "natural",
                text: r"Since $5 \in \mathbb{N}$, the definition gives $3 \ge -2$.",
                after: &["difference"],
            },
            Step {
                id: "nonzero",
                text: r"The difference is not zero: $5 \ne 0$.",
                after: &["difference"],
            },
            Step {
                id: "conclude",
                text: r"Both requirements, $3 \ge -2$ and $3 - (-2) \ne 0$, hold, so $3 > -2$.",
                after: &["natural", "nonzero"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "wrong-direction",
                text: r"Compute $-2 - 3 = -5 \notin \mathbb{N}$, so $3 > -2$.",
                why: r"the definition of $a \ge b$ looks at $a - b$, and here $a = 3$; computing $b - a$ tests $-2 \ge 3$, a different statement. That test failing does not refute $3 > -2$, and it cannot prove it either.",
            },
            Distractor {
                id: "circular",
                text: r"Since $5 > 0$, we get $3 > -2$.",
                why: r"this uses the very relation $>$ we are defining; the definition asks for $5 \in \mathbb{N}$ and $5 \ne 0$.",
            },
            Distractor {
                id: "needs-zero",
                text: r"Check that $3 - (-2) = 0$.",
                why: r"for $a > b$ the difference must be non-zero; a zero difference would give $a = b$.",
            },
        ],
    }
}

pub(super) fn ninety_one_composite() -> Puzzle {
    Puzzle {
        id: "ninety-one-composite",
        title: "91 is composite",
        claim: r"The integer $91$ is composite.",
        cite: Some(Cite::item(SECTION, "Definition 1.1.0.7", 7)),
        steps: vec![
            Step {
                id: "bigger-than-one",
                text: r"We have $91 > 1$, so $91$ is a candidate for being prime or composite.",
                after: &[],
            },
            Step {
                id: "factor",
                text: r"Since $91 = 7 \cdot 13$, we get $7 \mid 91$.",
                after: &[],
            },
            Step {
                id: "positive-proper",
                text: r"The divisor $7$ is positive, and it is neither $1$ nor $91$.",
                after: &["factor"],
            },
            Step {
                id: "prime-fails",
                text: r"So the condition in the definition of prime fails for $91$: a positive divisor exists that is neither $1$ nor $91$.",
                after: &["positive-proper"],
            },
            Step {
                id: "not-prime",
                text: r"Hence $91$ is not prime.",
                after: &["prime-fails"],
            },
            Step {
                id: "composite",
                text: r"Being greater than $1$ and not prime, $91$ is composite.",
                after: &["bigger-than-one", "not-prime"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "odd-so-prime",
                text: r"Since $91$ is odd, $91$ is prime.",
                why: r"being odd does not make an integer prime ($9$ is odd and $9 = 3 \cdot 3$); primality is decided by the positive divisors.",
            },
            Distractor {
                id: "negative-divisor",
                text: r"Since $-7 \mid 91$, $91$ is not prime.",
                why: r"the definition of prime only looks at divisors $a > 0$; $-7$ is a true divisor but not a positive one, so it cannot break the condition.",
            },
            Distractor {
                id: "not-even",
                text: r"Since $2 \nmid 91$, $91$ is not composite.",
                why: r"a composite number need not be even; one positive divisor other than $1$ and $91$ is enough, and $7$ is one.",
            },
        ],
    }
}

pub(super) fn unfold_before_proving() -> Puzzle {
    Puzzle {
        id: "unfold-before-proving",
        title: "Unfold before proving",
        claim: r"If $n$ is odd, then $7n + 1$ is even. (Set up the proof: hypothesis, conclusion, and what a proof must construct.)",
        cite: Some(Cite::item(SECTION, "Example 1.1.0.14", 10)),
        steps: vec![
            Step {
                id: "hypothesis",
                text: r"The hypothesis is “$n$ is odd”.",
                after: &[],
            },
            Step {
                id: "unfold-hypothesis",
                text: r"By the definition of odd, this means $n = 2k + 1$ for some integer $k$.",
                after: &["hypothesis"],
            },
            Step {
                id: "conclusion",
                text: r"The conclusion is “$7n + 1$ is even”.",
                after: &[],
            },
            Step {
                id: "unfold-conclusion",
                text: r"By the definition of even, this means $7n + 1 = 2\ell$ for some integer $\ell$ that we must find.",
                after: &["conclusion"],
            },
            Step {
                id: "plan",
                text: r"So a proof has to build $\ell$ out of $k$; here $7n + 1 = 14k + 8$, which suggests $\ell := 7k + 4$.",
                after: &["unfold-hypothesis", "unfold-conclusion"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "even-hypothesis",
                text: r"The hypothesis means $n = 2k$ for some integer $k$.",
                why: r"that is the definition of even; the hypothesis says $n$ is odd, so $n = 2k + 1$.",
            },
            Distractor {
                id: "assume-conclusion",
                text: r"We may assume $7n + 1 = 2\ell$ for some integer $\ell$.",
                why: r"the conclusion is what we have to prove, not something we may assume; assuming it is circular.",
            },
            Distractor {
                id: "swapped",
                text: r"The hypothesis is “$7n + 1$ is even”.",
                why: r"hypothesis and conclusion are swapped: the claim starts from $n$ being odd.",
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
        let c = ninety_one_composite();
        let alt = [
            "factor",
            "positive-proper",
            "bigger-than-one",
            "prime-fails",
            "not-prime",
            "composite",
        ];
        assert!(c.check(&alt).solved);
        let late = [
            "factor",
            "positive-proper",
            "prime-fails",
            "not-prime",
            "bigger-than-one",
            "composite",
        ];
        assert!(c.check(&late).solved);
        let first = [
            "bigger-than-one",
            "factor",
            "positive-proper",
            "prime-fails",
            "not-prime",
            "composite",
        ];
        assert!(c.check(&first).solved);
        let wrong = [
            "factor",
            "positive-proper",
            "prime-fails",
            "not-prime",
            "composite",
            "bigger-than-one",
        ];
        assert!(!c.check(&wrong).solved);
        let o = order_by_definition();
        assert!(
            o.check(&["difference", "nonzero", "natural", "conclude"])
                .solved
        );
        let u = unfold_before_proving();
        let alt = [
            "conclusion",
            "unfold-conclusion",
            "hypothesis",
            "unfold-hypothesis",
            "plan",
        ];
        assert!(u.check(&alt).solved);
        assert!(!u.check(&["plan", "hypothesis"]).solved);
    }

    #[test]
    fn puzzle_ids_are_the_ones_the_lesson_embeds() {
        let ids: Vec<&str> = puzzles().iter().map(|p| p.id).collect();
        assert_eq!(
            ids,
            [
                "three-exceeds-minus-two",
                "ninety-one-composite",
                "unfold-before-proving"
            ]
        );
    }
}
