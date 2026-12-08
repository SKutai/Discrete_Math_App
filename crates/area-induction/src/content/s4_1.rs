//! Notes §4.1 The well-ordering principle and weak induction (pp. 80-96),
//! without §4.1.1 (Unit A of the induction plan).
//!
//! Conventions (from the notes): 0 is a natural number; `N^{>=a}` is the set
//! of natural numbers `>= a`; `b | a` is written only for `b != 0` (so every
//! nonzero integer divides 0); set difference is `A - B`. Silent corrections
//! of the notes' slips (plan section 0): Theorem 4.1.0.1 is proved for
//! `S ⊆ N^{>=a}`; Proposition 4.1.0.9 uses the denominator `n^2 - 8n + 8`.
//! All prose is ours.

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::stepper::{claim_info, ClaimId};

pub const SECTION: &str = "4.1";
pub const LAB_STEPPER: &str = "induction-stepper";
pub const LAB_LEAST_ELEMENT: &str = "least-element";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 4,
        chapter_title: "Induction",
        title: "The well-ordering principle and weak induction",
        pages: (80, 96),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_STEPPER,
                title: "Induction stepper",
                description: r"Pick a claim $P(n)$ and a starting value $a$. The stepper shows the exact values of both sides, whether the base case holds, a row of dominoes (each case is knocked over by the one before it) and, if the claim fails, the least failure $m$: the place where $P(m-1)$ is true but $P(m)$ is not.",
            },
            LabInfo {
                id: LAB_LEAST_ELEMENT,
                title: "Least element finder",
                description: r"Pick a described subset $S$ of $\mathbb{N}$ and its numbers. The lab finds the least element, shows why $S$ is nonempty and why nothing smaller belongs to it, and handles the empty set. Two contrast sets, the integers below $t$ and the fractions $\frac{1}{n}$, show a chain of ever smaller elements: no least element, because they are not subsets of $\mathbb{N}$.",
            },
        ],
        puzzles: vec![pa1(), pa2(), pa3(), pa4()],
        practice: vec![
            PracticeGen {
                id: "base-value",
                title: "Base case value",
                generate: gen_base_value,
            },
            PracticeGen {
                id: "where-start",
                title: "Where does it start?",
                generate: gen_where_start,
            },
            PracticeGen {
                id: "hypothesis-choice",
                title: "The correct induction hypothesis",
                generate: gen_hypothesis,
            },
            PracticeGen {
                id: "divisibility-witness",
                title: "Divisibility witness",
                generate: gen_witness,
            },
            PracticeGen {
                id: "next-term",
                title: "The term added in the step",
                generate: gen_next_term,
            },
            PracticeGen {
                id: "flaw-marbles",
                title: "Spot the flaw: marbles",
                generate: gen_flaw_marbles,
            },
            PracticeGen {
                id: "flaw-base-case",
                title: "Spot the flaw: n squared plus n",
                generate: gen_flaw_base,
            },
            PracticeGen {
                id: "flaw-power",
                title: "Spot the flaw: powers of two",
                generate: gen_flaw_power,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::heading("One case feeds the next"),
        Block::paragraph(
            r"How would you add $1 + 2 + \cdots + 50$ without grinding through 49 additions? Write $T(n) = 1 + 2 + \cdots + n$. Each total is built from the one before it: $T(n) = T(n-1) + n$. If we guess that $T(n) = \frac{n(n+1)}{2}$, then $T(50) = \frac{50 \cdot 51}{2} = 1275$. But a guess checked on a few values is not a proof: we want the formula for every $n \ge 1$, which is infinitely many statements. The way out is the pattern we just saw: if the statement for one value can be pushed to the next value, and it is true at the start, it should be true everywhere. This section makes that idea rigorous, starting from an axiom about $\mathbb{N}$.",
        )
        .cite(Cite::section(SECTION, 80)),
        Block::definition(
            "Well-ordering principle (axiom)",
            r"Every nonempty subset of $\mathbb{N}$ has a least element: if $\emptyset \ne S \subseteq \mathbb{N}$, there is an $m \in S$ with $m \le s$ for every $s \in S$. We take this as an axiom, that is, we assume it without proof. Recall that $0 \in \mathbb{N}$ in these notes, so for example the least element of $\{n \in \mathbb{N} : n^2 > 50\}$ is $8$, and the least element of $\{n \in \mathbb{N} : 7 \mid n\}$ is $0$.",
        )
        .cite(Cite::section(SECTION, 81)),
        Block::remark(
            r#"What makes it work. All three words matter. Nonempty: $\emptyset$ has no least element. Subset of $\mathbb{N}$: in $\mathbb{Z}$ the set $\{n \in \mathbb{Z} : n < 3\}$ is nonempty but has no least element, since with $n$ it also contains $n - 1$; among the positive rationals, $\{\frac{1}{n} : n \in \mathbb{N},\ n \ge 1\}$ has none either, since $\frac{1}{n+1} < \frac{1}{n}$. A tempting argument, "pick an element; if it is not least, pick a smaller one; this must stop", is not a proof: the words "this must stop" are exactly what needs justifying, and well-ordering is the principle that supplies it."#,
        )
        .cite(Cite::section(SECTION, 81)),
        Block::lab(LAB_LEAST_ELEMENT),
        Block::result(
            ResultKind::Theorem,
            Some("Principle of weak induction"),
            r"Let $a \in \mathbb{N}$ and let $P(n)$ be a statement defined for every integer $n \ge a$. Suppose (i) $P(a)$ is true, and (ii) for every integer $k \ge a$: if $P(k)$ is true, then $P(k+1)$ is true. Then $P(n)$ is true for every integer $n \ge a$.",
            Some(
                r"Let $S = \{n \in \mathbb{N}^{\ge a} : P(n) \text{ is true}\}$; we must show $S = \mathbb{N}^{\ge a}$. Suppose not. Then the set of failures $F = \mathbb{N}^{\ge a} - S$ is a nonempty subset of $\mathbb{N}$, so by well-ordering it has a least element $m$, and $m \ge a$. By (i), $a \in S$, so $m \ne a$; hence $m \ge a + 1$ and $m - 1 \ge a$. Since $m - 1 < m$ and $m$ is the least failure, $m - 1 \notin F$, so $P(m-1)$ is true. Applying (ii) with $k = m - 1$ gives $P(m)$, so $m \in S$, contradicting $m \in F$. Therefore $S = \mathbb{N}^{\ge a}$.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 4.1.0.1", 82)),
        Block::puzzle("weak-induction-proof"),
        Block::heading("How to write an induction proof"),
        Block::remark(
            r#"Every proof in this unit follows the same six moves. (1) Announce the induction: on which variable, starting where. (2) Base case: check $P(a)$ directly, at the start the claim states (not earlier, not later). (3) Hypothesis: "Assume that for some $k \ge a$, $P(k)$ holds." We switch from $n$ to $k$ to stress that this is one particular value, not all of them; assuming "for every $k$" would assume the theorem. (4) Goal: write out $P(k+1)$ in full before doing any algebra. (5) Step: derive $P(k+1)$, using the hypothesis at a clearly marked place, which we mark (IH). (6) Conclusion: by induction, $P(n)$ holds for every $n \ge a$."#,
        )
        .cite(Cite::section(SECTION, 83)),
        Block::practice("hypothesis-choice"),
        Block::result(
            ResultKind::Proposition,
            Some("The sum 1 + 2 + … + n"),
            r"For every integer $n \ge 1$, $1 + 2 + \cdots + n = \frac{n(n+1)}{2}$.",
            Some(
                r"We use induction on $n$, starting at $n = 1$. Base case: the left side is $1$ and the right side is $\frac{1 \cdot 2}{2} = 1$. Hypothesis: assume that for some $k \ge 1$, $1 + 2 + \cdots + k = \frac{k(k+1)}{2}$. Goal: $1 + 2 + \cdots + k + (k+1) = \frac{(k+1)(k+2)}{2}$. Step: the first $k$ terms are replaced using (IH):
$$\begin{aligned} 1 + 2 + \cdots + k + (k+1) &= \frac{k(k+1)}{2} + (k+1) \quad \textbf{(IH)} \\ &= \frac{k(k+1)}{2} + \frac{2(k+1)}{2} \\ &= \frac{(k+1)(k+2)}{2}. \end{aligned}$$
This is $P(k+1)$. By induction the formula holds for every $n \ge 1$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.2", 82)),
        Block::puzzle("sum-first-n"),
        Block::practice("base-value"),
        Block::practice("next-term"),
        Block::lab(LAB_STEPPER),
        Block::result(
            ResultKind::Proposition,
            Some("Sum of cubes, from n = 3"),
            r"For every integer $n \ge 3$, $1^3 + 2^3 + \cdots + n^3 = \frac{n^2(n+1)^2}{4}$.",
            Some(
                r"Induction on $n$, starting at $n = 3$, because that is where the claim starts. Base case: $1 + 8 + 27 = 36$ and $\frac{9 \cdot 16}{4} = 36$. Hypothesis: for some $k \ge 3$, $1^3 + \cdots + k^3 = \frac{k^2(k+1)^2}{4}$. Goal: $1^3 + \cdots + (k+1)^3 = \frac{(k+1)^2(k+2)^2}{4}$. Step:
$$\begin{aligned} 1^3 + \cdots + k^3 + (k+1)^3 &= \frac{k^2(k+1)^2}{4} + (k+1)^3 \quad \textbf{(IH)} \\ &= (k+1)^2 \cdot \frac{k^2 + 4k + 4}{4} = \frac{(k+1)^2(k+2)^2}{4}. \end{aligned}$$
By induction the formula holds for every $n \ge 3$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.3", 84)),
        Block::remark(
            r"Respect the stated start. The same formula is also true for $n = 1$ ($1 = \frac{1 \cdot 4}{4}$) and $n = 2$ ($9 = \frac{4 \cdot 9}{4}$). That does not change the proof: a claim stated for $n \ge 3$ gets its base case at $3$. Proving more than asked is fine, but then you are proving a different statement and should say so.",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.3", 84)),
        Block::result(
            ResultKind::Proposition,
            Some("A telescoping sum"),
            r"For every integer $n \ge 1$, $\sum_{i=1}^{n} \frac{1}{i(i+1)} = 1 - \frac{1}{n+1}$.",
            Some(
                r"Induction on $n$, starting at $1$. Base case: $\frac{1}{1 \cdot 2} = \frac{1}{2} = 1 - \frac{1}{2}$. Hypothesis: for some $k \ge 1$, $\sum_{i=1}^{k} \frac{1}{i(i+1)} = 1 - \frac{1}{k+1}$. Goal: $\sum_{i=1}^{k+1} \frac{1}{i(i+1)} = 1 - \frac{1}{k+2}$. Step: split off the last term and use the hypothesis on the rest:
$$\begin{aligned} \sum_{i=1}^{k+1} \frac{1}{i(i+1)} &= 1 - \frac{1}{k+1} + \frac{1}{(k+1)(k+2)} \quad \textbf{(IH)} \\ &= 1 - \frac{(k+2) - 1}{(k+1)(k+2)} = 1 - \frac{k+1}{(k+1)(k+2)} = 1 - \frac{1}{k+2}. \end{aligned}$$
By induction the identity holds for every $n \ge 1$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.4", 84)),
        Block::result(
            ResultKind::Proposition,
            Some("Every integer is even or odd"),
            r"Every integer is even or odd.",
            Some(
                r"First we show it for every $n \in \mathbb{N}$ by induction, starting at $0$. Base case: $0 = 2 \cdot 0$ is even. Hypothesis: for some $k \ge 0$, $k$ is even or odd. Goal: $k + 1$ is even or odd. Step, by cases on (IH): if $k = 2j$ with $j \in \mathbb{Z}$, then $k + 1 = 2j + 1$ is odd; if $k = 2j + 1$, then $k + 1 = 2(j + 1)$ is even. So every natural number is even or odd. Now let $m$ be a negative integer. Then $-m \in \mathbb{N}$, so $-m$ is even or odd. If $-m = 2j$, then $m = 2(-j)$ is even; if $-m = 2j + 1$, then $m = -2j - 1 = 2(-j - 1) + 1$ is odd.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.5", 85)),
        Block::paragraph(
            r"Here induction covers $\mathbb{N}$ only (the theorem needs a start $a \in \mathbb{N}$), and the negative integers are reached by reflecting $m \mapsto -m$.",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.5", 85)),
        Block::result(
            ResultKind::Proposition,
            Some("Sums and products of integers"),
            r"For every $n \ge 2$, a sum of $n$ integers is an integer, and a product of $n$ integers is an integer.",
            Some(
                r"Sums. Here we induct on $n$, the number of terms, starting at $2$. Base case: a sum of two integers is an integer; this is Axiom 1.1.0.2 (p. 5). Hypothesis: for some $k \ge 2$, every sum of $k$ integers is an integer. Goal: every sum of $k + 1$ integers is an integer. Step: let $a_1, \ldots, a_{k+1} \in \mathbb{Z}$ and put $b = a_1 + \cdots + a_k$; $b$ is an integer by (IH). Then $a_1 + \cdots + a_{k+1} = b + a_{k+1}$ is a sum of two integers, hence an integer by the base case.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.6", 85)),
        Block::paragraph(
            r"The product half is the same argument with $\cdot$ in place of $+$; its base case, that a product of two integers is an integer, is justified in the notes by viewing multiplication as repeated addition. (A sum or product of one integer is just that integer.)",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.6", 85)),
        Block::result(
            ResultKind::Corollary,
            None,
            r"Any finite sum of finite products of integers is an integer.",
            Some(
                r"Each product is an integer by the product half of Proposition 4.1.0.6, and then the sum of these integers is an integer by the sum half.",
            ),
        )
        .cite(Cite::item(SECTION, "Corollary 4.1.0.7", 86)),
        Block::result(
            ResultKind::Proposition,
            Some("Scale, then loosen: a power inequality"),
            r"For every integer $n \ge 1$, $2^n \le 2^{n+1} - 2^{n-1} - 1$.",
            Some(
                r"Induction on $n$, starting at $1$. Base case: $2^1 = 2$ and $2^2 - 2^0 - 1 = 4 - 1 - 1 = 2$, so $2 \le 2$. Hypothesis: for some $k \ge 1$, $2^k \le 2^{k+1} - 2^{k-1} - 1$. Goal: $2^{k+1} \le 2^{k+2} - 2^{k} - 1$. Step: multiply both sides of (IH) by $2 > 0$, then replace $-2$ by the larger number $-1$:
$$2^{k+1} \le 2^{k+2} - 2^{k} - 2 \quad \textbf{(IH)} \qquad\text{and}\qquad 2^{k+2} - 2^{k} - 2 < 2^{k+2} - 2^{k} - 1.$$
Together these give the goal. By induction the inequality holds for every $n \ge 1$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.8", 86)),
        Block::remark(
            r"Check: the right side minus the left side is $2^{n-1} - 1$, which is $0$ at $n = 1$ and positive afterwards, so the base case is the only case of equality. Multiplying an inequality by $2$ doubles the constant too, which is why the loosening step is needed.",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.8", 86)),
        Block::result(
            ResultKind::Proposition,
            Some("A forced start: a rational inequality"),
            r"For every integer $n \ge 7$, $\frac{2n - 18}{n^2 - 8n + 8} < 1$. Write $f(n) = \frac{2n-18}{n^2-8n+8}$.",
            Some(
                r"Induction on $n$, starting at $7$. First, $n^2 - 8n + 8 = (n-4)^2 - 8 \ge 9 - 8 > 0$ for every $n \ge 7$, so all denominators below are positive. Base case: $f(7) = \frac{-4}{1} = -4 < 1$. Hypothesis: for some $k \ge 7$, $f(k) < 1$. Goal: $\frac{2(k+1) - 18}{(k+1)^2 - 8(k+1) + 8} < 1$. Step: multiplying (IH) by the positive number $k^2 - 8k + 8$ gives $2k - 18 < k^2 - 8k + 8$. Since $k \ge 7 > \frac{9}{2}$, we have $-8k + 8 < -6k - 1$, so $k^2 - 8k + 8 < k^2 - 6k - 1$. Chaining and adding $2$:
$$2(k+1) - 18 = 2k - 16 < k^2 - 6k + 1 = (k+1)^2 - 8(k+1) + 8.$$
Dividing by the positive number $(k+1)^2 - 8(k+1) + 8$ gives the goal. By induction the claim holds for every $n \ge 7$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.9", 87)),
        Block::example(
            Some("Where the start really matters"),
            r"Exact values of $f$:
$$\begin{aligned} &f(1) = -16, \quad f(2) = \frac{7}{2}, \quad f(3) = \frac{12}{7}, \quad f(4) = \frac{5}{4}, \\ &f(5) = \frac{8}{7}, \quad f(6) = \frac{3}{2}, \quad f(7) = -4, \quad f(8) = -\frac{1}{4}. \end{aligned}$$
So the claim holds at $n = 1$, fails for $n = 2, \ldots, 6$, and holds again from $7$: where the induction starts really matters. (Our reading: the denominator is $n^2 - 8n + 8$, the one every value in the notes uses.)",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.9", 87)),
        Block::remark(
            r"Scratch work (not a proof). Starting from the goal $f(k+1) < 1$ and simplifying, one arrives at $2k - 18 < k^2 - 6k - 1$. Comparing with the hypothesis $2k - 18 < k^2 - 8k + 8$, it suffices that $k^2 - 8k + 8 < k^2 - 6k - 1$, i.e. $k > \frac{9}{2}$. Reasoning backwards from what we want is fine for finding a plan; the proof must then run forwards. The algebra in the step needs $k > \frac{9}{2}$; started at $n = 1$, the chain would have to pass $P(1) \Rightarrow P(2)$, which is false.",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.9", 87)),
        Block::puzzle("forced-start"),
        Block::practice("where-start"),
        Block::lab(LAB_STEPPER),
        Block::result(
            ResultKind::Proposition,
            Some("A divisibility claim: 6 divides 7^n − 1"),
            r"For every $n \in \mathbb{N}$, $6 \mid 7^n - 1$.",
            Some(
                r"Induction on $n$, starting at $0$. Base case: $7^0 - 1 = 0 = 6 \cdot 0$, and $6 \mid 0$ because $6 \ne 0$ (every nonzero integer divides $0$). Hypothesis: for some $k \ge 0$, $6 \mid 7^k - 1$. Goal: $6 \mid 7^{k+1} - 1$. Step: by (IH) and the definition of divisibility there is $m \in \mathbb{Z}$ with $7^k - 1 = 6m$. Multiply by $7$ and add $6$:
$$\begin{aligned} 7^{k+1} - 7 &= 42m \\ 7^{k+1} - 1 &= 42m + 6 = 6(7m + 1). \end{aligned}$$
Since $7m + 1 \in \mathbb{Z}$, $6 \mid 7^{k+1} - 1$. By induction, $6 \mid 7^n - 1$ for every $n \in \mathbb{N}$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.10", 89)),
        Block::remark(
            r"The proof also produces the quotients: if $7^k - 1 = 6 m_k$ then $m_{k+1} = 7 m_k + 1$, starting from $m_0 = 0$ ($m_1 = 1$, $m_2 = 8$, $m_3 = 57$).",
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.10", 89)),
        Block::puzzle("divisibility-seven"),
        Block::practice("divisibility-witness"),
        Block::result(
            ResultKind::Proposition,
            Some("A set identity for n sets"),
            r"For every integer $n \ge 2$ and all sets $A, A_1, \ldots, A_n$: $$A - (A_1 \cup \cdots \cup A_n) = (A - A_1) \cap \cdots \cap (A - A_n).$$",
            Some(
                r"Induction on $n$, the number of sets, starting at $2$. Base case: $A - (A_1 \cup A_2) = (A - A_1) \cap (A - A_2)$ is the two-set law (Notes §2.2, Exercise 2.2.1.18 (p. 62)). Hypothesis: for some $k \ge 2$, the identity holds for any $k$ sets $A_1, \ldots, A_k$. Goal: it holds for any $k + 1$ sets. Step: put $B = A_1 \cup \cdots \cup A_k$, so $A_1 \cup \cdots \cup A_{k+1} = B \cup A_{k+1}$. Then
$$\begin{aligned} A - (B \cup A_{k+1}) &= (A - B) \cap (A - A_{k+1}) \quad \text{(two-set law)} \\ &= (A - A_1) \cap \cdots \cap (A - A_k) \cap (A - A_{k+1}) \quad \textbf{(IH)}. \end{aligned}$$
By induction the identity holds for every $n \ge 2$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.0.11", 90)),
        Block::heading("Choosing the predicate"),
        Block::example(
            None,
            r#"Sometimes the variable you induct on is hidden: it is the number of terms, factors or sets, and the statement $P(k)$ must quantify over everything else. Example (ours): if each of the integers $a_1, \ldots, a_n$ is a multiple of $5$, so is $a_1 + \cdots + a_n$. The right predicate is
$$Q(k) \equiv \big[\text{for all } a_1, \ldots, a_k \in \mathbb{Z}: \text{ if } 5 \mid a_i \text{ for every } i, \text{ then } 5 \mid a_1 + \cdots + a_k\big],$$
for $k \ge 1$. In the step, $a_1 + \cdots + a_k = 5x$ by (IH) and $a_{k+1} = 5y$, so the total is $5(x + y)$. The "for all $a_1, \ldots, a_k$" sits inside $Q(k)$, so the hypothesis may be applied to the first $k$ of any $k + 1$ given integers. For a prime $p$ the notes write $P(k) \equiv [\text{if } p \mid a_1 \cdots a_k \text{ then } p \mid a_i \text{ for some } 1 \le i \le k]$ for $k \ge 2$, with the $a_i$ arbitrary integers (Notes §4.1, p. 91; the exercise itself is Exercise 4.1.2.24 (p. 95)). Writing "for all $a_1, \ldots, a_k$" explicitly, as in $Q(k)$ above, is the safe form."#,
        )
        .cite(Cite::section(SECTION, 91)),
        Block::heading("Three ways an induction goes wrong"),
        Block::pitfall(
            r#"(1) No base case. A correct step with no true starting case proves nothing: the step for "$n^2 + n$ is odd" is valid, yet $0^2 + 0 = 0$ is even, and in fact every value is even. (2) Hypothesis for all $k$. Assuming $P(k)$ for every $k \ge a$ assumes the whole theorem. The hypothesis is about some $k$, one value at a time. (3) A step that works only from some $k$ on. Condition (ii) must hold for every $k \ge a$. If the argument quietly needs $k \ge 2$ (or $k > \frac{9}{2}$), the chain breaks at the first $k$ where it fails, and everything after that is unproved. The classic "all of them look the same" argument splits $k + 1$ objects into two overlapping groups of $k$; for $k = 1$ the groups do not overlap (compare Notes §4.1, Exercise 4.1.2.30 (pp. 95–96))."#,
        )
        .cite(Cite::section(SECTION, 83)),
        Block::practice("flaw-marbles"),
        Block::practice("flaw-base-case"),
        Block::practice("flaw-power"),
    ]
}

// ---------------------------------------------------------------------------
// Puzzles
// ---------------------------------------------------------------------------

fn pa1() -> Puzzle {
    Puzzle {
        id: "sum-first-n",
        title: "Induction proof of 1 + 2 + … + n",
        claim: r"For every integer $n \ge 1$, $1 + 2 + \cdots + n = \frac{n(n+1)}{2}$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.1.0.2", 82)),
        steps: vec![
            Step {
                id: "s1",
                text: r"We use induction on $n$, starting at $n = 1$.",
                after: &[],
            },
            Step {
                id: "s2",
                text: r"Base case: for $n = 1$ both sides equal $1$, since $\frac{1 \cdot 2}{2} = 1$.",
                after: &["s1"],
            },
            Step {
                id: "s3",
                text: r"Hypothesis: assume that for some $k \ge 1$, $1 + 2 + \cdots + k = \frac{k(k+1)}{2}$.",
                after: &["s1"],
            },
            Step {
                id: "s4",
                text: r"Goal: show that $1 + 2 + \cdots + k + (k+1) = \frac{(k+1)(k+2)}{2}$.",
                after: &["s3"],
            },
            Step {
                id: "s5",
                text: r"By the hypothesis, the left side of the goal equals $\frac{k(k+1)}{2} + (k+1)$ (IH).",
                after: &["s3", "s4"],
            },
            Step {
                id: "s6",
                text: r"Factoring out $k + 1$ gives $(k+1)\left(\frac{k}{2} + 1\right) = \frac{(k+1)(k+2)}{2}$.",
                after: &["s5"],
            },
            Step {
                id: "s7",
                text: r"Hence the formula holds for every $n \ge 1$ by induction.",
                after: &["s2", "s6"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "d1",
                text: r"Assume that for every $k \ge 1$, $1 + 2 + \cdots + k = \frac{k(k+1)}{2}$.",
                why: r"The hypothesis is about one $k$; assuming it for every $k$ assumes the very statement we are proving.",
            },
            Distractor {
                id: "d2",
                text: r"Start from $\frac{(k+1)(k+2)}{2}$ and simplify until it matches the hypothesis.",
                why: r"The step must run forwards from the hypothesis to $P(k+1)$; starting from what we want to show is only scratch work.",
            },
        ],
    }
}

fn pa2() -> Puzzle {
    Puzzle {
        id: "divisibility-seven",
        title: "Induction proof of 6 | 7^n − 1",
        claim: r"For every $n \in \mathbb{N}$, $6 \mid 7^n - 1$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.1.0.10", 89)),
        steps: vec![
            Step {
                id: "s1",
                text: r"We use induction on $n \in \mathbb{N}$, starting at $n = 0$.",
                after: &[],
            },
            Step {
                id: "s2",
                text: r"Base case: $7^0 - 1 = 0 = 6 \cdot 0$, so $6 \mid 0$.",
                after: &["s1"],
            },
            Step {
                id: "s3",
                text: r"Hypothesis: assume that $6 \mid 7^k - 1$ for some $k \ge 0$.",
                after: &["s1"],
            },
            Step {
                id: "s4",
                text: r"Then $7^k - 1 = 6m$ for some $m \in \mathbb{Z}$ (IH).",
                after: &["s3"],
            },
            Step {
                id: "s5",
                text: r"Multiplying by $7$ gives $7^{k+1} - 7 = 42m$.",
                after: &["s4"],
            },
            Step {
                id: "s6",
                text: r"Adding $6$ gives $7^{k+1} - 1 = 6(7m + 1)$, and $7m + 1 \in \mathbb{Z}$.",
                after: &["s5"],
            },
            Step {
                id: "s7",
                text: r"Hence $6 \mid 7^n - 1$ for every $n \in \mathbb{N}$ by induction.",
                after: &["s2", "s6"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "d1",
                text: r"The base case fails, because no integer divides $0$.",
                why: r"Every nonzero integer divides $0$ ($0 = 6 \cdot 0$), so the base case is fine.",
            },
            Distractor {
                id: "d2",
                text: r"Since $7^{k+1} - 1 = 7(7^k - 1)$, it is a multiple of $6$.",
                why: r"The identity is false: $7(7^k - 1) = 7^{k+1} - 7$, which is why the proof adds $6$.",
            },
        ],
    }
}

fn pa3() -> Puzzle {
    Puzzle {
        id: "weak-induction-proof",
        title: "Why weak induction is valid",
        claim: r"If $a \in \mathbb{N}$, $P(a)$ holds, and $P(k) \Rightarrow P(k+1)$ for every $k \ge a$, then $P(n)$ holds for every $n \ge a$.",
        cite: Some(Cite::item(SECTION, "Theorem 4.1.0.1", 82)),
        steps: vec![
            Step {
                id: "s1",
                text: r"Let $S = \{n \in \mathbb{N}^{\ge a} : P(n)\}$; we must show $S = \mathbb{N}^{\ge a}$.",
                after: &[],
            },
            Step {
                id: "s2",
                text: r"Suppose not; then the set of failures $\mathbb{N}^{\ge a} - S$ is a nonempty subset of $\mathbb{N}$.",
                after: &["s1"],
            },
            Step {
                id: "s3",
                text: r"By well-ordering, it has a least element $m$, and $m \ge a$.",
                after: &["s2"],
            },
            Step {
                id: "s4",
                text: r"Since $P(a)$ holds, $m \ne a$, so $m - 1 \ge a$.",
                after: &["s3"],
            },
            Step {
                id: "s5",
                text: r"As $m - 1 < m$ and $m$ is the least failure, $P(m-1)$ holds.",
                after: &["s4"],
            },
            Step {
                id: "s6",
                text: r"The second hypothesis with $k = m - 1$ gives $P(m)$, contradicting that $m$ is a failure.",
                after: &["s5"],
            },
            Step {
                id: "s7",
                text: r"Therefore $S = \mathbb{N}^{\ge a}$, i.e. $P(n)$ holds for every $n \ge a$.",
                after: &["s6"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "d1",
                text: r"Let $m$ be the largest failure.",
                why: r"Well-ordering gives a least element; a set of failures need not have a largest one.",
            },
            Distractor {
                id: "d2",
                text: r"Since $m$ is the least failure, $P(m+1)$ holds.",
                why: r"Minimality of $m$ says something only about numbers below $m$, so it is $P(m-1)$ we learn; the step then pushes it to $P(m)$.",
            },
        ],
    }
}

fn pa4() -> Puzzle {
    Puzzle {
        id: "forced-start",
        title: "Induction proof of a rational inequality",
        claim: r"For every integer $n \ge 7$, $\frac{2n-18}{n^2-8n+8} < 1$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.1.0.9", 87)),
        steps: vec![
            Step {
                id: "s1",
                text: r"Base case $n = 7$: $\frac{14 - 18}{49 - 56 + 8} = -4 < 1$.",
                after: &[],
            },
            Step {
                id: "s2",
                text: r"Hypothesis: assume that for some $k \ge 7$, $\frac{2k-18}{k^2-8k+8} < 1$.",
                after: &[],
            },
            Step {
                id: "s3",
                text: r"Since $n^2 - 8n + 8 = (n-4)^2 - 8 > 0$ for $n \ge 7$, both $k^2 - 8k + 8$ and $(k+1)^2 - 8(k+1) + 8$ are positive.",
                after: &["s2"],
            },
            Step {
                id: "s4",
                text: r"Multiplying the hypothesis by the positive $k^2 - 8k + 8$ gives $2k - 18 < k^2 - 8k + 8$ (IH).",
                after: &["s2", "s3"],
            },
            Step {
                id: "s5",
                text: r"Since $k > \frac{9}{2}$, also $k^2 - 8k + 8 < k^2 - 6k - 1$, so together $2k - 18 < k^2 - 6k - 1$.",
                after: &["s4"],
            },
            Step {
                id: "s6",
                text: r"Adding $2$ gives $2(k+1) - 18 < k^2 - 6k + 1 = (k+1)^2 - 8(k+1) + 8$.",
                after: &["s5"],
            },
            Step {
                id: "s7",
                text: r"Dividing by the positive $(k+1)^2 - 8(k+1) + 8$ gives the claim for $k + 1$, so it holds for every $n \ge 7$.",
                after: &["s1", "s6"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "d1",
                text: r"Base case $n = 1$: $f(1) = -16 < 1$, so the induction may start at $1$.",
                why: r"The claim is false for $n = 2, \ldots, 6$, so a start at $1$ cannot work; the step needs $k > \frac{9}{2}$.",
            },
            Distractor {
                id: "d2",
                text: r"Multiply both sides of the hypothesis by $k^2 - 8k + 8$; no sign check is needed.",
                why: r"Multiplying an inequality by a number keeps its direction only if the number is positive, which the positivity step establishes.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice generators
// ---------------------------------------------------------------------------

/// `c i + e` in TeX with variable `var`: `i`, `2i`, `i + 4`, `3i - 2`.
fn linear_tex(c: i64, e: i64, var: &str) -> String {
    let head = if c == 1 {
        var.to_string()
    } else {
        format!("{c}{var}")
    };
    match e {
        0 => head,
        e if e > 0 => format!("{head} + {e}"),
        e => format!("{head} - {}", -e),
    }
}

/// `x` for `x >= 0`, `(x)` otherwise (for use inside a sum or product).
fn paren(x: i64) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// The bracket `c(n+1) + 2e` of the closed form, written with the letter `n`.
fn closed_form_inner(c: i64, e: i64) -> String {
    match (c, e) {
        (1, 0) => "n + 1".to_string(),
        (_, 0) => format!("{c}(n+1)"),
        (1, e) if e > 0 => format!("n + 1 + {}", 2 * e),
        (1, e) => format!("n + 1 - {}", -2 * e),
        (_, e) if e > 0 => format!("{c}(n+1) + {}", 2 * e),
        (_, e) => format!("{c}(n+1) - {}", -2 * e),
    }
}

/// The closed form `n(c(n+1) + 2e)/2` for `sum_{i=1}^n (c i + e)` in TeX.
fn closed_form_tex(c: i64, e: i64) -> String {
    format!(r"\frac{{n({})}}{{2}}", closed_form_inner(c, e))
}

/// `(c, e, n0)` for `base-value`. Four pairs `(c, e)` give sums that are
/// exercises in the notes (Notes §4.1.2, Exercises 4.1.2.4, 4.1.2.6, 4.1.2.10
/// and 4.1.2.12 (pp. 93–94)); they are replaced by a neighbour.
fn base_value_params(seed: u64) -> (i64, i64, i64) {
    let mut rng = Rng::new(seed);
    let c = rng.range(1, 5);
    let e = rng.range(-3, 5);
    let n0 = rng.range(1, 8);
    let e = match (c, e) {
        (2, -1) => -3,
        (2, 0) => 4,
        (2, 1) => 5,
        (3, -2) => -3,
        _ => e,
    };
    (c, e, n0)
}

fn gen_base_value(seed: u64) -> Question {
    let (c, e, n0) = base_value_params(seed);
    let terms: Vec<i64> = (1..=n0).map(|i| c * i + e).collect();
    let v: i64 = terms.iter().sum();
    // The prompt's own right side with n replaced by n0.
    let inner_at_n0 = closed_form_inner(c, e).replace('n', &n0.to_string());
    let value_by_formula = n0 * (c * (n0 + 1) + 2 * e) / 2;
    let left = terms
        .iter()
        .map(|t| paren(*t))
        .collect::<Vec<_>>()
        .join(" + ");
    Question {
        prompt: format!(
            r"We want to prove $\sum_{{i=1}}^{{n}} ({}) = {}$ for every $n \ge {n0}$ by induction. What common value do both sides take in the base case $n = {n0}$?",
            linear_tex(c, e, "i"),
            closed_form_tex(c, e),
        ),
        kind: QuestionKind::Numeric { answer: v },
        explanation: format!(
            r"Left side: ${left} = {v}$. Right side: $\frac{{{n0}({inner_at_n0})}}{{2}} = {value_by_formula}$. Both sides agree, so the base case holds.",
        ),
    }
}

/// Least `n0 in N` with `c^n (c - 1) > e` (hence `c^n + e < c^{n+1}` for all `n >= n0`).
fn least_start(c: i64, e: i64) -> i64 {
    let mut n = 0;
    let mut p: i64 = 1;
    while p.saturating_mul(c - 1) <= e && n < 60 {
        p = p.saturating_mul(c);
        n += 1;
    }
    n
}

fn gen_where_start(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let mut c = rng.range(2, 6);
    let mut e = rng.range(1, 200);
    if (c, e) == (5, 5) {
        // That instance appears as an exercise in the notes; use a neighbour.
        c = 4;
        e = 5;
    }
    let n0 = least_start(c, e);
    let pow = |k: i64| c.pow(u32::try_from(k).unwrap_or(0));
    let explanation = if n0 == 0 {
        format!(
            r"${c}^n + {e} < {c}^{{n+1}}$ is the same as ${e} < {c}^{{n+1}} - {c}^n = {c}^n({c}-1)$. At $n = 0$: ${c}^0({c}-1) = {} > {e}$, and ${c}^n({c}-1)$ only grows, so the inequality holds for every $n \ge 0$. The least natural number is $0$.",
            c - 1
        )
    } else {
        format!(
            r"${c}^n + {e} < {c}^{{n+1}}$ is the same as ${e} < {c}^{{n+1}} - {c}^n = {c}^n({c}-1)$. At $n = {}$: ${c}^{{{}}}({c}-1) = {} \le {e}$, so the inequality fails there. At $n = {n0}$: ${c}^{{{n0}}}({c}-1) = {} > {e}$, and ${c}^n({c}-1)$ only grows, so it holds for every $n \ge {n0}$.",
            n0 - 1,
            n0 - 1,
            pow(n0 - 1) * (c - 1),
            pow(n0) * (c - 1),
        )
    };
    Question {
        prompt: format!(
            r"Find the least $n_0 \in \mathbb{{N}}$ such that ${c}^n + {e} < {c}^{{n+1}}$ holds for every integer $n \ge n_0$."
        ),
        kind: QuestionKind::Numeric { answer: n0 },
        explanation,
    }
}

/// The nine stepper claims as TeX with the placeholder `N` for the variable.
fn claim_template(id: ClaimId) -> &'static str {
    match id {
        ClaimId::SumFirstN => r"1 + 2 + \cdots + N = \frac{N(N+1)}{2}",
        ClaimId::SumCubes => r"1^3 + 2^3 + \cdots + N^3 = \frac{N^2(N+1)^2}{4}",
        ClaimId::Telescoping => r"\sum_{i=1}^{N} \frac{1}{i(i+1)} = 1 - \frac{1}{N+1}",
        ClaimId::PowerIneq => r"2^{N} \le 2^{N+1} - 2^{N-1} - 1",
        ClaimId::RationalIneq => r"\frac{2 \cdot N - 18}{N^2 - 8 \cdot N + 8} < 1",
        ClaimId::SevenPow => r"6 \mid 7^{N} - 1",
        ClaimId::FourPow => r"4^{N} + 7 < 4^{N+1}",
        ClaimId::FourIMinusOne => r"3 + 7 + \cdots + (4 \cdot N - 1) = N(2 \cdot N + 1)",
        ClaimId::TwoPowGtSquare => r"2^{N} > N^2",
    }
}

fn gen_hypothesis(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let id = ClaimId::ALL[rng.index(ClaimId::ALL.len())];
    let a = claim_info(id).stated_start;
    let t = claim_template(id);
    let p_n = t.replace('N', "n");
    let p_k = t.replace('N', "k");
    let p_k1 = t.replace('N', "(k+1)");
    let p_a = t.replace('N', &a.to_string());
    let mut options = vec![
        format!(r"Assume that for some $k \ge {a}$, ${p_k}$."),
        format!(r"Assume that for every $k \ge {a}$, ${p_k}$."),
        format!(r"Assume that for some $k \ge {a}$, ${p_k1}$."),
        format!(r"Assume ${p_a}$."),
    ];
    let right = options[0].clone();
    rng.shuffle(&mut options);
    let correct = options.iter().position(|o| *o == right).unwrap_or(0);
    Question {
        prompt: format!(
            r"We prove $P(n)$: ${p_n}$ for every $n \ge {a}$ by induction. Which sentence is the correct induction hypothesis?"
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation: r"The hypothesis is about one value $k$, taken to be any value with $k \ge a$. Assuming it for every $k$ assumes the whole theorem. Assuming $P(k+1)$ assumes the goal of the step. Assuming only $P(a)$ is just the base case: with it, the step reaches $P(a+1)$ and stops.".to_string(),
    }
}

fn gen_witness(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let a = rng.range(3, 9);
    let n = rng.range(0, 8);
    // c_0 = 0 and c_{k+1} = a c_k + 1: the quotients the induction step builds.
    let mut cs = vec![0i64];
    for _ in 0..n {
        let last = cs.last().copied().unwrap_or(0);
        cs.push(a * last + 1);
    }
    let c = cs.last().copied().unwrap_or(0);
    let list = cs.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
    Question {
        prompt: format!(
            r"Since $({a}-1) \mid {a}^{n} - 1$, there is an integer $c$ with ${a}^{n} - 1 = ({a}-1) \cdot c$. Find $c$."
        ),
        kind: QuestionKind::Numeric { answer: c },
        explanation: format!(
            r"The induction step turns a witness for $k$ into one for $k + 1$: if ${a}^k - 1 = ({a}-1)c_k$, then ${a}^{{k+1}} - 1 = {a}({a}^k - 1) + ({a} - 1) = ({a}-1)({a}\,c_k + 1)$. So $c_0 = 0$ and $c_{{k+1}} = {a}\,c_k + 1$, so the sequence runs ${list}$ and term number {n} is $c_{{{n}}} = {c}$. Check: $({a}-1) \cdot {c} = {a}^{n} - 1$."
        ),
    }
}

/// The six `(f, g)` pairs of `next-term`: `sum_{i=1}^n f(i) = g(n)`.
struct SumClaim {
    f_tex: &'static str,
    g_tex: &'static str,
    f: fn(i64) -> i64,
    g: fn(i64) -> i64,
}

const SUM_CLAIMS: [SumClaim; 6] = [
    SumClaim {
        f_tex: "i",
        g_tex: r"\frac{n(n+1)}{2}",
        f: |i| i,
        g: |n| n * (n + 1) / 2,
    },
    SumClaim {
        f_tex: "i^2",
        g_tex: r"\frac{n(n+1)(2n+1)}{6}",
        f: |i| i * i,
        g: |n| n * (n + 1) * (2 * n + 1) / 6,
    },
    SumClaim {
        f_tex: "i^3",
        g_tex: r"\frac{n^2(n+1)^2}{4}",
        f: |i| i * i * i,
        g: |n| n * n * (n + 1) * (n + 1) / 4,
    },
    SumClaim {
        f_tex: "2i + 3",
        g_tex: "n(n + 4)",
        f: |i| 2 * i + 3,
        g: |n| n * (n + 4),
    },
    SumClaim {
        f_tex: "4i + 1",
        g_tex: "n(2n + 3)",
        f: |i| 4 * i + 1,
        g: |n| n * (2 * n + 3),
    },
    SumClaim {
        f_tex: "3^i",
        g_tex: r"\frac{3^{n+1} - 3}{2}",
        f: |i| 3i64.pow(u32::try_from(i).unwrap_or(0)),
        g: |n| (3i64.pow(u32::try_from(n + 1).unwrap_or(0)) - 3) / 2,
    },
];

fn gen_next_term(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let claim = &SUM_CLAIMS[rng.index(SUM_CLAIMS.len())];
    let k = rng.range(1, 10);
    let next = (claim.f)(k + 1);
    let (gk, gk1) = ((claim.g)(k), (claim.g)(k + 1));
    Question {
        prompt: format!(
            r"Let $f(i) = {}$ and $g(n) = {}$. In the induction step for $\sum_{{i=1}}^{{n}} f(i) = g(n)$ ($n \ge 1$), going from $k$ to $k + 1$ adds one term to the left side. At $k = {k}$, what is $\sum_{{i=1}}^{{{}}} f(i) - \sum_{{i=1}}^{{{k}}} f(i)$?",
            claim.f_tex,
            claim.g_tex,
            k + 1,
        ),
        kind: QuestionKind::Numeric { answer: next },
        explanation: format!(
            r"The two sums share the terms with $i \le {k}$; only $i = {}$ is new, so the difference is $f({}) = {next}$. In the proof this is the term added to the hypothesis: $g({k}) + f({}) = {gk} + {next} = {gk1} = g({})$, where $g(n)$ is the right-hand side.",
            k + 1,
            k + 1,
            k + 1,
            k + 1,
        ),
    }
}

/// A spot-the-flaw question: the numbered steps are the answer options.
fn flaw_question(claim: &str, steps: &[&str], broken: usize, explanation: &str) -> Question {
    let options = steps
        .iter()
        .enumerate()
        .map(|(i, s)| format!("Step {}: {s}", i + 1))
        .collect();
    Question {
        prompt: format!(
            "The following induction argument is meant to prove: {claim} It contains one broken step. Which one?"
        ),
        kind: QuestionKind::MultipleChoice {
            options,
            correct: broken,
        },
        explanation: explanation.to_string(),
    }
}

fn gen_flaw_marbles(seed: u64) -> Question {
    let things = ["marbles", "coins", "buttons", "pebbles"];
    let noun = things[(seed % things.len() as u64) as usize];
    let single = &noun[..noun.len() - 1];
    let mut q = flaw_question(
        r"for every $n \ge 1$, in any collection of $n$ marbles, all marbles have the same colour.",
        &[
            r"We use induction on $n$, the number of marbles, starting at $n = 1$.",
            r"Base case: a single marble has just one colour.",
            r"Hypothesis: assume that for some $k \ge 1$, any $k$ marbles all have the same colour.",
            r"Take any $k + 1$ marbles and number them $1, 2, \ldots, k + 1$.",
            r"Marbles $1, \ldots, k$ are $k$ marbles, so they share one colour; marbles $2, \ldots, k + 1$ are also $k$ marbles, so they share one colour (IH).",
            r"The two groups have a marble in common, so the two colours are the same.",
            r"Hence all $k + 1$ marbles have the same colour, and by induction the claim holds for every $n \ge 1$.",
        ],
        5,
        r"Step 6 is broken. For $k = 1$ the groups are $\{1\}$ and $\{2\}$, which share no marble, so nothing links their colours. The step $P(1) \Rightarrow P(2)$ fails, and $P(2)$ is false (one red and one blue marble). The step does work for $k \ge 2$, but the chain never gets past $1$.",
    );
    let capitalised = format!("{}{}", noun[..1].to_uppercase(), &noun[1..]);
    let swap = |t: &str| {
        t.replace("Marbles", &capitalised)
            .replace("marbles", noun)
            .replace("marble", single)
    };
    q.prompt = swap(&q.prompt);
    q.explanation = swap(&q.explanation);
    if let QuestionKind::MultipleChoice { options, .. } = &mut q.kind {
        for o in options.iter_mut() {
            *o = swap(o);
        }
    }
    q
}

/// The odd coefficient `a` of the bogus claim "n^2 + a n is odd" (seed 0 gives `a = 1`).
fn flaw_base_coeff(seed: u64) -> i64 {
    1 + 2 * (seed % 4) as i64
}

fn gen_flaw_base(seed: u64) -> Question {
    let a = flaw_base_coeff(seed);
    let c = (a + 1) / 2;
    let lin = |v: &str| {
        if a == 1 {
            v.to_string()
        } else {
            format!("{a}{v}")
        }
    };
    let shifted = if a == 1 {
        "(k+1)".to_string()
    } else {
        format!("{a}(k+1)")
    };
    let claim = format!(
        r"for every $n \in \mathbb{{N}}$, $n^2 + {}$ is odd.",
        lin("n")
    );
    let steps = [
        r"We use induction on $n$, starting at $n = 0$.".to_string(),
        "Base case: clear.".to_string(),
        format!(
            r"Hypothesis: assume that for some $k \ge 0$, $k^2 + {}$ is odd.",
            lin("k")
        ),
        format!(r"Goal: $(k+1)^2 + {shifted}$ is odd."),
        format!(
            r"Expanding, $(k+1)^2 + {shifted} = (k^2 + {}) + 2(k + {c})$.",
            lin("k")
        ),
        "This is an odd number plus an even number, hence odd (IH).".to_string(),
        r"By induction, $n^2 + ".to_string()
            + &lin("n")
            + r"$ is odd for every $n \in \mathbb{N}$.",
    ];
    let zero = if a == 1 {
        r"0^2 + 0".to_string()
    } else {
        format!(r"0^2 + {a} \cdot 0")
    };
    let tail = if a == 1 {
        r"In fact $n^2 + n = n(n+1)$ is always even.".to_string()
    } else {
        format!(
            r"In fact $n^2 + {a}n = n(n+{a})$ is always even, because $n$ and $n + {a}$ have opposite parity."
        )
    };
    let explanation = format!(
        r"Step 2 is broken. At $n = 0$, ${zero} = 0 = 2 \cdot 0$ is even, so the base case is false. Steps 3 to 6 are a valid step, which shows that a correct step proves nothing without a true base case. {tail}"
    );
    let refs: Vec<&str> = steps.iter().map(String::as_str).collect();
    flaw_question(&claim, &refs, 1, &explanation)
}

#[allow(dead_code)] // `threshold` and `true_from` document the explanation and are checked by tests
/// One variant of the bogus "2^n > n^e" proof.
struct PowerFlaw {
    e: u32,
    /// TeX for `(k+1)^e - k^e`.
    diff: &'static str,
    /// Least `k` for which `k^e > (k+1)^e - k^e`.
    threshold: u64,
    /// Least `n` from which `2^n > n^e` holds for every larger `n`.
    true_from: u64,
    explanation: &'static str,
}

const POWER_FLAWS: [PowerFlaw; 3] = [
    PowerFlaw {
        e: 2,
        diff: "2k + 1",
        threshold: 3,
        true_from: 5,
        explanation: r"Step 6 is broken. $k^2 > 2k + 1$ is false for $k = 1$ ($1 > 3$) and $k = 2$ ($4 > 5$); it holds only for $k \ge 3$. So the step $P(1) \Rightarrow P(2)$ is unproved, and indeed $P(2)$ ($4 > 4$), $P(3)$ ($8 > 9$) and $P(4)$ ($16 > 16$) are false. The same argument with base case $n = 5$ ($32 > 25$) is a correct proof that $2^n > n^2$ for every $n \ge 5$.",
    },
    PowerFlaw {
        e: 3,
        diff: "3k^2 + 3k + 1",
        threshold: 4,
        true_from: 10,
        explanation: r"Step 6 is broken. $k^3 > 3k^2 + 3k + 1$ is false for $k = 1$ ($1 > 7$), $k = 2$ ($8 > 19$) and $k = 3$ ($27 > 37$); it holds only for $k \ge 4$. So the step $P(1) \Rightarrow P(2)$ is unproved, and indeed $P(2)$ ($4 > 8$) and $P(3)$ ($8 > 27$) are false. The same argument with base case $n = 10$ ($1024 > 1000$) is a correct proof that $2^n > n^3$ for every $n \ge 10$.",
    },
    PowerFlaw {
        e: 4,
        diff: "4k^3 + 6k^2 + 4k + 1",
        threshold: 6,
        true_from: 17,
        explanation: r"Step 6 is broken. $k^4 > 4k^3 + 6k^2 + 4k + 1$ is false for $k = 1, 2, 3, 4, 5$ (for example $625 > 671$ fails at $k = 5$); it holds only for $k \ge 6$. So the step $P(1) \Rightarrow P(2)$ is unproved, and indeed $P(2)$ ($4 > 16$) and $P(3)$ ($8 > 81$) are false. The same argument with base case $n = 17$ ($131072 > 83521$) is a correct proof that $2^n > n^4$ for every $n \ge 17$.",
    },
];

fn power_flaw(seed: u64) -> &'static PowerFlaw {
    &POWER_FLAWS[(seed % POWER_FLAWS.len() as u64) as usize]
}

fn gen_flaw_power(seed: u64) -> Question {
    let v = power_flaw(seed);
    let e = v.e;
    let diff = v.diff;
    let claim = format!(r"for every $n \ge 1$, $2^n > n^{e}$.");
    let steps = [
        r"We use induction on $n$, starting at $n = 1$.".to_string(),
        format!(r"Base case: $2^1 = 2 > 1 = 1^{e}$."),
        format!(r"Hypothesis: assume that for some $k \ge 1$, $2^k > k^{e}$."),
        format!(r"Goal: $2^{{k+1}} > (k+1)^{e}$."),
        format!(r"$2^{{k+1}} = 2 \cdot 2^k > 2k^{e}$ (IH)."),
        format!(
            r"Since $k^{e} > {diff}$, we get $2k^{e} = k^{e} + k^{e} > k^{e} + {diff} = (k+1)^{e}$."
        ),
        format!(
            r"So $2^{{k+1}} > (k+1)^{e}$, and by induction the claim holds for every $n \ge 1$."
        ),
    ];
    let refs: Vec<&str> = steps.iter().map(String::as_str).collect();
    flaw_question(&claim, &refs, 5, v.explanation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn flaw_base_variants_are_sound() {
        for seed in 0..50u64 {
            let a = flaw_base_coeff(seed);
            let c = (a + 1) / 2;
            assert!(a % 2 == 1 && a > 0);
            for n in 0..200i64 {
                assert_eq!((n * n + a * n) % 2, 0, "a={a} n={n}: always even");
            }
            for k in 0..200i64 {
                let lhs = (k + 1) * (k + 1) + a * (k + 1);
                assert_eq!(lhs, (k * k + a * k) + 2 * (k + c), "a={a} k={k}");
            }
            let q = gen_flaw_base(seed);
            assert!(matches!(
                q.kind,
                QuestionKind::MultipleChoice { correct: 1, .. }
            ));
            assert!(q.explanation.starts_with("Step 2 is broken."));
        }
        let q0 = gen_flaw_base(0);
        assert!(q0.prompt.contains("$n^2 + n$ is odd"));
        assert!(q0
            .explanation
            .contains("In fact $n^2 + n = n(n+1)$ is always even."));
        let distinct: BTreeSet<String> = (0..50).map(|s| gen_flaw_base(s).prompt).collect();
        assert!(distinct.len() >= 3);
    }

    #[test]
    fn flaw_power_variants_are_sound() {
        for seed in 0..50u64 {
            let v = power_flaw(seed);
            let e = v.e;
            // Base case holds.
            assert!(2u128.pow(1) > 1);
            // The quoted difference is right, and the threshold is exact.
            let step_ok = |k: u128| k.pow(e) > (k + 1).pow(e) - k.pow(e);
            for k in 1..v.threshold as u128 {
                assert!(!step_ok(k), "e={e} k={k}");
            }
            for k in v.threshold as u128..300 {
                assert!(step_ok(k), "e={e} k={k}");
            }
            // The claim is false at n = 2 and true exactly from `true_from` on.
            assert!(2u128.pow(2) <= 2u128.pow(e));
            assert!(2u128.pow(v.true_from as u32 - 1) <= (v.true_from as u128 - 1).pow(e));
            for n in v.true_from as u128..100 {
                assert!(2u128.pow(n as u32) > n.pow(e), "e={e} n={n}");
            }
            let q = gen_flaw_power(seed);
            assert!(matches!(
                q.kind,
                QuestionKind::MultipleChoice { correct: 5, .. }
            ));
            assert!(q.prompt.contains(&format!("n^{e}")));
            assert!(q.explanation.contains(&format!("n \\ge {}", v.true_from)));
        }
        let q0 = gen_flaw_power(0);
        assert!(q0.prompt.contains("$2^n > n^2$"));
        let distinct: BTreeSet<String> = (0..50).map(|s| gen_flaw_power(s).prompt).collect();
        assert_eq!(distinct.len(), 3);
    }

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
        assert_eq!(s.pages, (80, 96));
    }

    #[test]
    fn every_embed_is_in_the_lesson_and_cited() {
        let s = section();
        use dm_kit::BlockKind;
        for p in &s.puzzles {
            assert!(
                s.lesson
                    .iter()
                    .any(|b| matches!(b.kind, BlockKind::Puzzle(id) if id == p.id)),
                "{}",
                p.id
            );
        }
        for g in &s.practice {
            assert!(
                s.lesson
                    .iter()
                    .any(|b| matches!(b.kind, BlockKind::Practice(id) if id == g.id)),
                "{}",
                g.id
            );
        }
        for b in &s.lesson {
            if matches!(
                b.kind,
                BlockKind::Definition { .. } | BlockKind::Result { .. }
            ) {
                assert!(b.cite.is_some());
            }
        }
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let p = pa1();
        assert!(p.check(&["s1", "s3", "s4", "s5", "s6", "s2", "s7"]).solved);
        assert!(!p.check(&["s1", "s2", "s3", "s5", "s4", "s6", "s7"]).solved);
        assert!(
            !p.check(&["s1", "s2", "s3", "s4", "s5", "s6", "s7", "d1"])
                .solved
        );
        let q = pa2();
        assert!(q.check(&["s1", "s3", "s4", "s5", "s6", "s2", "s7"]).solved);
        assert!(!q.check(&["s1", "s2", "d2"]).solved);
        let r = pa4();
        assert!(r.check(&["s2", "s3", "s4", "s5", "s6", "s1", "s7"]).solved);
        assert!(r.check(&["s1", "s2", "s3", "s4", "s5", "s6", "s7"]).solved);
        assert!(!r.check(&["s1", "s2", "s4", "s3", "s5", "s6", "s7"]).solved);
        assert!(pa3().check(&pa3().intended_order()).solved);
    }

    #[test]
    fn generators_are_consistent() {
        for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
            for g in section().practice {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
                    let distinct: BTreeSet<_> = options.iter().collect();
                    assert_eq!(distinct.len(), options.len(), "{} {seed}", g.id);
                    assert!(*correct < options.len());
                }
            }
        }
    }

    #[test]
    fn base_value_matches_formula() {
        for seed in 0..300 {
            let (c, e, n0) = base_value_params(seed);
            assert!(![(2, -1), (2, 0), (2, 1), (3, -2)].contains(&(c, e)));
            let v: i64 = (1..=n0).map(|i| c * i + e).sum();
            assert_eq!(v, n0 * (c * (n0 + 1) + 2 * e) / 2);
            assert_eq!((n0 * (c * (n0 + 1) + 2 * e)) % 2, 0);
            let QuestionKind::Numeric { answer } = gen_base_value(seed).kind else {
                panic!("numeric expected");
            };
            assert_eq!(answer, v);
        }
    }

    #[test]
    fn least_start_matches_brute_force() {
        for c in 2..=6i64 {
            for e in 1..=200i64 {
                let n0 = least_start(c, e);
                let holds = |n: u32| c.pow(n) + e < c.pow(n + 1);
                assert!((n0..=n0 + 10).all(|n| holds(n as u32)), "c={c} e={e}");
                if n0 > 0 {
                    assert!(!holds(n0 as u32 - 1), "c={c} e={e}");
                }
            }
        }
        // c = 6, e = 4: already true at 0; c = 2, e = 200: the largest start.
        assert_eq!(least_start(6, 4), 0);
        assert_eq!(least_start(2, 200), 8);
        assert_eq!(least_start(5, 5), 1);
    }

    #[test]
    fn witness_is_exact() {
        for seed in 0..300u64 {
            let mut rng = Rng::new(seed.wrapping_add(2000));
            let a = rng.range(3, 9);
            let n = rng.range(0, 8);
            let QuestionKind::Numeric { answer } = gen_witness(seed).kind else {
                panic!("numeric expected");
            };
            assert_eq!((a - 1) * answer, a.pow(n as u32) - 1);
        }
    }

    #[test]
    fn sum_claims_are_identities() {
        for claim in &SUM_CLAIMS {
            for n in 1..=12 {
                let s: i64 = (1..=n).map(claim.f).sum();
                assert_eq!(s, (claim.g)(n), "{} n={n}", claim.f_tex);
                assert_eq!((claim.g)(n) + (claim.f)(n + 1), (claim.g)(n + 1));
            }
        }
    }

    #[test]
    fn hypothesis_question_uses_stepper_starts() {
        // Every claim of the stepper library gets a template.
        for id in ClaimId::ALL {
            assert!(claim_template(id).contains('N'));
        }
        assert_eq!(claim_info(ClaimId::SumCubes).stated_start, 3);
    }

    #[test]
    fn flaw_answers_point_at_the_broken_steps() {
        for (q, step) in [
            (gen_flaw_marbles(0), 6),
            (gen_flaw_base(0), 2),
            (gen_flaw_power(0), 6),
        ] {
            let QuestionKind::MultipleChoice { options, correct } = q.kind else {
                panic!("multiple choice expected");
            };
            assert_eq!(options.len(), 7);
            assert!(options[correct].starts_with(&format!("Step {step}:")));
        }
    }
}
