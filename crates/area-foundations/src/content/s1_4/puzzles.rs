//! "Arrange the proof steps" puzzles of Notes §1.4.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::Cite;

use super::SECTION;

/// The puzzles of this section, in lesson order.
pub fn puzzles() -> Vec<Puzzle> {
    vec![composite_above_100(), only_even_prime(), two_pow_plus_one()]
}

pub(super) fn composite_above_100() -> Puzzle {
    Puzzle {
        id: "composite-above-100",
        title: "A composite number above 100",
        claim: r"Some integer greater than $100$ is composite.",
        cite: Some(Cite::item(SECTION, "Proposition 1.4.0.1", 26)),
        steps: vec![
            Step {
                id: "candidate",
                text: r"Propose the candidate $n := 102$; it remains to check that it works.",
                after: &[],
            },
            Step {
                id: "above",
                text: r"$102 > 100$, and in particular $102 > 1$.",
                after: &["candidate"],
            },
            Step {
                id: "divisor",
                text: r"$102 = 2 \cdot 51$, so $2$ is a positive divisor of $102$ that is neither $1$ nor $102$.",
                after: &["candidate"],
            },
            Step {
                id: "not-prime",
                text: r"A prime has only $1$ and itself as positive divisors, so $102$ is not prime.",
                after: &["divisor"],
            },
            Step {
                id: "composite",
                text: r"Since $102 > 1$ and $102$ is not prime, $102$ is composite.",
                after: &["above", "not-prime"],
            },
            Step {
                id: "conclude",
                text: r"So an integer greater than $100$ is composite.",
                after: &["above", "composite"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "arbitrary",
                text: r"Let $n > 100$ be arbitrary.",
                why: r"an arbitrary $n$ is the start of a proof about every $n$ above $100$, and that claim is false (101 is prime). An existence proof names one specific candidate.",
            },
            Distractor {
                id: "take-101",
                text: r"Take $n := 101$.",
                why: r"$101$ is prime, so this candidate fails the check; the claim needs a composite number.",
            },
            Distractor {
                id: "reversed",
                text: r"Show that $102$ is composite, and only then decide that $n := 102$.",
                why: r"the candidate must be named first and then checked; deciding afterwards presents a search as if it were a proof.",
            },
        ],
    }
}

pub(super) fn only_even_prime() -> Puzzle {
    Puzzle {
        id: "only-even-prime",
        title: "The only even prime",
        claim: r"There is exactly one positive integer that is both prime and even.",
        cite: Some(Cite::item(SECTION, "Proposition 1.4.0.3", 28)),
        steps: vec![
            Step {
                id: "exist-even",
                text: r"Existence: $2 = 2 \cdot 1$, so $2$ is even.",
                after: &[],
            },
            Step {
                id: "exist-prime",
                text: r"$2 > 1$, and a positive divisor of $2$ is at most $2$ (a fact used, not proved in the notes), so the positive divisors of $2$ are only $1$ and $2$: $2$ is prime.",
                after: &[],
            },
            Step {
                id: "uniq-setup",
                text: r"Uniqueness: let $p$ be a positive even prime and suppose, for contradiction, that $p \ne 2$.",
                after: &["exist-even", "exist-prime"],
            },
            Step {
                id: "greater-two",
                text: r"A prime satisfies $p > 1$; together with $p \ne 2$ this gives $p > 2$.",
                after: &["uniq-setup"],
            },
            Step {
                id: "odd",
                text: r"By Proposition 1.2.0.4, a prime greater than $2$ is odd, so $p$ is odd.",
                after: &["greater-two"],
            },
            Step {
                id: "contradiction",
                text: r"But $p$ is even, and no integer is both even and odd (Proposition 2.2.0.14): a contradiction.",
                after: &["uniq-setup", "odd"],
            },
            Step {
                id: "conclude",
                text: r"Hence $p = 2$: the even prime exists and is unique.",
                after: &["contradiction"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "every-prime-odd",
                text: r"Every prime is odd, so there is no even prime.",
                why: r"false: $2$ is prime and even. Proposition 1.2.0.4 only covers primes greater than $2$.",
            },
            Distractor {
                id: "four",
                text: r"$4$ is even and not prime, so $2$ is the only even prime.",
                why: r"one even non-prime does not rule out other even primes; uniqueness needs an argument for an arbitrary even prime $p \ne 2$.",
            },
            Distractor {
                id: "assume-odd",
                text: r"Suppose $p$ is odd and derive a contradiction.",
                why: r"$p$ is given as even, so assuming it odd contradicts the hypothesis at once and proves nothing; the contradiction must come from assuming $p \ne 2$.",
            },
        ],
    }
}

pub(super) fn two_pow_plus_one() -> Puzzle {
    Puzzle {
        id: "two-pow-plus-one",
        title: "Disproving a claim about 2^p + 1",
        claim: r"The claim “if $p$ is prime, then $2^p + 1$ is prime” is false.",
        cite: Some(Cite::item(SECTION, "Prove or disprove 1.4.0.8", 31)),
        steps: vec![
            Step {
                id: "try-two",
                text: r"Test small cases. For $p = 2$: $2^2 + 1 = 5$ is prime, so $p = 2$ is not a counterexample.",
                after: &[],
            },
            Step {
                id: "try-three",
                text: r"Try $p = 3$.",
                after: &["try-two"],
            },
            Step {
                id: "hypothesis",
                text: r"$3$ is prime, so the hypothesis holds for $p = 3$.",
                after: &["try-three"],
            },
            Step {
                id: "compute",
                text: r"$2^3 + 1 = 9 = 3 \cdot 3$.",
                after: &["try-three"],
            },
            Step {
                id: "not-prime",
                text: r"$3$ is a positive divisor of $9$ that is neither $1$ nor $9$, so $9$ is not prime.",
                after: &["compute"],
            },
            Step {
                id: "conclude",
                text: r"So $p = 3$ satisfies the hypothesis and violates the conclusion: it is a counterexample and the claim is false.",
                after: &["hypothesis", "not-prime"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "p2-proves",
                text: r"Since $p = 2$ works, the claim is proved.",
                why: r"one example never proves a “for all” claim; the claim is a statement about every prime.",
            },
            Distractor {
                id: "p4",
                text: r"$p = 4$ is a counterexample, since $2^4 + 1 = 17$.",
                why: r"the arithmetic is right, but $17$ is prime, and $4$ is not prime, so the hypothesis fails: this is no counterexample.",
            },
            Distractor {
                id: "wrong-sum",
                text: r"$2^3 + 1 = 7$, which is prime.",
                why: r"$2^3 = 8$, so $2^3 + 1 = 9$, not $7$.",
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzles_accept_alternative_orders() {
        let a = composite_above_100();
        assert!(
            a.check(&[
                "candidate",
                "divisor",
                "above",
                "not-prime",
                "composite",
                "conclude"
            ])
            .solved
        );
        assert!(!a.check(&["above", "candidate"]).solved);
        let c = only_even_prime();
        assert!(
            c.check(&[
                "exist-prime",
                "exist-even",
                "uniq-setup",
                "greater-two",
                "odd",
                "contradiction",
                "conclude",
            ])
            .solved
        );
        assert!(!c.check(&["exist-even", "uniq-setup"]).solved);
        let t = two_pow_plus_one();
        assert!(
            t.check(&[
                "try-two",
                "try-three",
                "compute",
                "not-prime",
                "hypothesis",
                "conclude",
            ])
            .solved
        );
        assert!(!t.check(&["try-three", "try-two"]).solved);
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
