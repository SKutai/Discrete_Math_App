//! Notes §4.2 Strong induction (pp. 96-104).
//!
//! Conventions (from the notes): 0 is a natural number; `N^{>=a}` is the set
//! of integers `n >= a`; a prime is an integer `p > 1` whose only positive
//! divisors are `1` and `p`; `b | a` is written only for `b != 0`.
//! Silent corrections (plan section 0): the recurrence of Proposition 4.2.0.3
//! is used for `k >= 3` and its strong hypothesis ranges over `1 <= j <= k`;
//! the strong hypothesis of Proposition 4.2.0.5 ranges over `12 <= j <= k`
//! with `k >= 16`; in Theorem 4.2.0.2 "(a) implies (b)" is Theorem 4.1.0.1 and
//! the auxiliary set is `T` inside `N^{>=a}` with hypothesis "`k` in `T`";
//! uniqueness in the Fundamental Theorem of Arithmetic is "up to the order of
//! the factors"; Exercise 4.2.1.9 uses nonnegative exponents; Corollary
//! 4.2.0.7 appears only in a Caution block (it is false as printed). All
//! prose is ours. Spot-the-flaw items are multiple-choice practice generators
//! ("which step is broken?").

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::common::gcd_u128;
use crate::engine::stamps::{largest_impossible, represent};

pub const SECTION: &str = "4.2";
pub const LAB_STAMPS: &str = "stamps";
pub const LAB_FACTOR_TREE: &str = "factor-tree";
pub const LAB_RECURRENCE: &str = "recurrence-closed-form";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 4,
        chapter_title: "Induction",
        title: "Strong induction",
        pages: (96, 104),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_STAMPS,
                title: "Stamp lab",
                description: r"Pick two coprime stamp values $0 < c < d$. The lab finds the largest amount $F$ that cannot be paid as $ca + db$ with $a, b \ge 0$ (for $c \ge 2$ it equals $cd - c - d$; for $c = 1$ every amount can be paid), marks the base block $F + 1, \ldots, F + d$, and for any amount $n$ beyond the block shows the one earlier case $n - d$ that the strong step uses.",
            },
            LabInfo {
                id: LAB_FACTOR_TREE,
                title: "Factor tree",
                description: r"Enter an integer $n$ with $2 \le n \le 10^9$ and split it yourself: pick a composite leaf $v$ and a divisor $a$ with $1 < a < v$, so that $v = a \cdot b$ with $2 \le a, b < v$. Every split is one use of the strong hypothesis (both factors are smaller than $v$). Whatever splits you choose, the leaves end up as the same multiset of primes.",
            },
            LabInfo {
                id: LAB_RECURRENCE,
                title: "Recurrence versus closed form",
                description: r"Pick a recurrence $a_n = p\,a_{n-1} + q\,a_{n-2}$ with its two starting values and a claimed closed form (two from Notes §4.2, three variants of its exercises, and one claim that is wrong on purpose). The lab computes the terms exactly from the recurrence and from the formula, marks the first index where they differ, and for any index shows which earlier terms the strong step uses: the hypothesis at $k$ and $k - 1$ to reach $k + 1$.",
            },
        ],
        puzzles: vec![pc1(), pc2(), pc3(), pc4()],
        practice: vec![
            PracticeGen {
                id: "nth-term",
                title: "The N-th term of a recurrence",
                generate: gen_nth_term,
            },
            PracticeGen {
                id: "base-case-count",
                title: "How many base cases?",
                generate: gen_base_cases,
            },
            PracticeGen {
                id: "stamps",
                title: "Stamps",
                generate: gen_stamps,
            },
            PracticeGen {
                id: "binary-powers",
                title: "Distinct powers of 2",
                generate: gen_binary,
            },
            PracticeGen {
                id: "prime-divisors",
                title: "Prime divisors",
                generate: gen_prime_divisors,
            },
            PracticeGen {
                id: "strong-hypothesis",
                title: "The correct strong hypothesis",
                generate: gen_strong_hypothesis,
            },
            PracticeGen {
                id: "flaw-stamps-start",
                title: "Spot the flaw: a start that is too early",
                generate: gen_flaw_stamps,
            },
            PracticeGen {
                id: "flaw-one-base",
                title: "Spot the flaw: a missing base case",
                generate: gen_flaw_base,
            },
            PracticeGen {
                id: "flaw-prime-split",
                title: "Spot the flaw: a split outside the hypothesis",
                generate: gen_flaw_split,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::heading("4.2 Strong induction"),
        Block::paragraph(
            r"Can every positive integer be written as a sum of distinct powers of $2$ (each power used at most once, and $2^0 = 1$ allowed)? Try $n = 45$. The largest power of $2$ not above $45$ is $32 = 2^5$, and $45 = 32 + 13$. Next $13 = 8 + 5$ and $5 = 4 + 1$, so $45 = 2^5 + 2^3 + 2^2 + 2^0$. For $n = 200$ we get $200 = 128 + 72$ and $72 = 64 + 8$, so $200 = 2^7 + 2^6 + 2^3$. Each time we remove the biggest power and are left with a smaller number, but that remainder ($13$, $72$) is not $n - 1$. Weak induction says “from $P(n)$ get $P(n+1)$”; here the proof for $n$ needs the claim for some earlier $r < n$ that we cannot predict. The tool for this is strong induction: assume the claim for all smaller values at once. (A general proof of the binary case is an exercise in the notes.)",
        )
        .cite(Cite::section(SECTION, 96)),
        Block::practice("binary-powers"),
        Block::result(
            ResultKind::Theorem,
            Some("Principle of strong induction"),
            r"Let $a, b \in \mathbb{N}$ with $b \ge a$, and let $P(n)$ be a statement defined for every integer $n \ge a$. Suppose (i) $P(a), P(a+1), \ldots, P(b)$ are all true (the base block), and (ii) for every integer $k \ge b$: if $P(j)$ is true for every $j$ with $a \le j \le k$, then $P(k+1)$ is true. Then $P(n)$ is true for every integer $n \ge a$.",
            Some(
                r"It is proved below, as part of Theorem 4.2.0.2: strong induction follows from weak induction.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 4.2.0.1", 97)),
        Block::remark(
            r"With $b = a$ and a hypothesis that only mentions $P(k)$ this is weak induction again. The new freedom is twofold: the step may use any of $P(a), \ldots, P(k)$, and the base block may contain several cases.",
        )
        .cite(Cite::section(SECTION, 97)),
        Block::remark(
            r"Weak versus strong: what may be assumed. Take $a = b = 1$ and imagine proving $P(k+1)$. Under weak induction the available facts are $P(1)$ (the base case) and $P(k)$; the cases $P(2), \ldots, P(k-1)$ are not available. Under strong induction all of $P(1), P(2), \ldots, P(k)$ may be used. In both cases $P(k+1)$ is what must be derived. Note the quantifier: the strong hypothesis is “for every $j$ with $a \le j \le k$”, so it speaks about the values up to one particular $k$, never about $k + 1$ or beyond.",
        )
        .cite(Cite::section(SECTION, 98)),
        Block::practice("strong-hypothesis"),
        Block::result(
            ResultKind::Theorem,
            Some("Well-ordering, weak and strong induction are equivalent"),
            r"The following are equivalent: (a) the well-ordering principle; (b) the principle of weak induction (Theorem 4.1.0.1); (c) the principle of strong induction (Theorem 4.2.0.1).",
            Some(
                r"(a) $\Rightarrow$ (b) is Theorem 4.1.0.1. We prove (b) $\Rightarrow$ (c). Assume weak induction. Let $a, b \in \mathbb{N}$ with $b \ge a$, let $P(n)$ be defined for $n \ge a$, and assume (i) and (ii) of Theorem 4.2.0.1. Define $$T = \{\, n \in \mathbb{N}^{\ge a} : P(a), P(a+1), \ldots, P(n) \text{ are all true} \,\}.$$ We show $T = \mathbb{N}^{\ge a}$ by weak induction on the statement “$n \in T$”, starting at $a$. Base case: $P(a)$ is true by (i), so $a \in T$. Hypothesis: for some $k \ge a$, $k \in T$, that is, $P(a), \ldots, P(k)$ are all true (IH). Goal: $k + 1 \in T$, that is, $P(k+1)$ is also true. Step, two cases. If $k < b$, then $k + 1 \le b$, so $P(k+1)$ holds by (i). If $k \ge b$, then by (IH) the statements $P(a), \ldots, P(k)$ hold, so (ii) gives $P(k+1)$. In both cases $P(a), \ldots, P(k+1)$ are true, so $k + 1 \in T$. By weak induction $T = \mathbb{N}^{\ge a}$, and in particular $P(n)$ holds for every $n \ge a$. (Our reading: the weak hypothesis has to be “$k \in T$”, not just “$P(k)$”, and $T$ is restricted to $n \ge a$ so that the list $P(a), \ldots, P(n)$ is never empty.) The implication (c) $\Rightarrow$ (a) is an exercise (4.2.1.7) and is only sketched here: if a nonempty $S \subseteq \mathbb{N}$ had no least element, strong induction would show that no natural number lies in $S$. Indeed $0 \notin S$ (it would be least), and if none of $0, \ldots, k$ is in $S$ then $k + 1 \notin S$, since otherwise it would be the least element of $S$. So $S$ would be empty, a contradiction.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 4.2.0.2", 98)),
        Block::puzzle("weak-implies-strong"),
        Block::result(
            ResultKind::Proposition,
            Some("A recurrence with two base cases"),
            r"Let $g_1 = 3$, $g_2 = 5$ and $g_k = 3g_{k-1} - 2g_{k-2}$ for every $k \ge 3$. Then $g_n = 2^n + 1$ for every $n \ge 1$.",
            Some(
                r"Strong induction on $n$, starting at $n = 1$. Base cases: $g_1 = 3 = 2^1 + 1$ and $g_2 = 5 = 2^2 + 1$. There are two of them because the recurrence looks back two places. Hypothesis: for some $k \ge 2$, $g_j = 2^j + 1$ for every $j$ with $1 \le j \le k$. Goal: $g_{k+1} = 2^{k+1} + 1$. Step: since $k + 1 \ge 3$ the recurrence applies, and the indices $k$ and $k - 1$ both lie in $[1, k]$, so the hypothesis can be used at both: $$\begin{aligned} g_{k+1} &= 3g_k - 2g_{k-1} \\ &= 3(2^k + 1) - 2(2^{k-1} + 1) \quad \text{(IH)} \\ &= 3 \cdot 2^k + 3 - 2^k - 2 = 2 \cdot 2^k + 1 = 2^{k+1} + 1. \end{aligned}$$ By strong induction $g_n = 2^n + 1$ for every $n \ge 1$. (Our reading: the recurrence is used only from $k \ge 3$ and the range of the hypothesis starts at $1$. At $k = 2$ the recurrence would refer to $g_0$, which is not defined; $g_2 = 5$ is given directly, not computed.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.2.0.3", 99)),
        Block::puzzle("recurrence-two-bases"),
        Block::practice("nth-term"),
        Block::practice("base-case-count"),
        Block::result(
            ResultKind::Proposition,
            Some("A second recurrence"),
            r"Let $a_1 = 1$, $a_2 = 8$ and $a_n = a_{n-1} + 2a_{n-2}$ for every $n \ge 3$. Then $a_n = 3 \cdot 2^{n-1} + 2(-1)^n$ for every $n \ge 1$.",
            Some(
                r"Strong induction on $n$, starting at $1$. Base cases: $a_1 = 1 = 3 \cdot 2^0 + 2(-1)^1$ and $a_2 = 8 = 3 \cdot 2^1 + 2(-1)^2$. Hypothesis: for some $k \ge 2$, $a_j = 3 \cdot 2^{j-1} + 2(-1)^j$ for every $j$ with $1 \le j \le k$. Goal: $a_{k+1} = 3 \cdot 2^k + 2(-1)^{k+1}$. Step: $k + 1 \ge 3$, so $a_{k+1} = a_k + 2a_{k-1}$, and $k, k - 1 \in [1, k]$: $$\begin{aligned} a_{k+1} &= \big(3 \cdot 2^{k-1} + 2(-1)^k\big) + 2\big(3 \cdot 2^{k-2} + 2(-1)^{k-1}\big) \quad \text{(IH)} \\ &= 3 \cdot 2^{k-1} + 3 \cdot 2^{k-1} + 2(-1)^k + 4(-1)^{k-1} \\ &= 3 \cdot 2^k + 2(-1)^{k-1}\big(-1 + 2\big) = 3 \cdot 2^k + 2(-1)^{k+1}. \end{aligned}$$ Here $2(-1)^k = -2(-1)^{k-1}$ was used to combine the sign terms. By strong induction the formula holds for every $n \ge 1$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.2.0.4", 100)),
        Block::example(
            Some("A check"),
            r"The recurrence gives $a_3 = a_2 + 2a_1 = 8 + 2 = 10$, and the formula gives $3 \cdot 2^2 + 2(-1)^3 = 12 - 2 = 10$.",
        ),
        Block::lab(LAB_RECURRENCE),
        Block::result(
            ResultKind::Proposition,
            Some("Four-cent and five-cent stamps"),
            r"Every integer $n \ge 12$ can be written as $n = 4a + 5b$ with integers $a, b \ge 0$.",
            Some(
                r"Strong induction on $n$, starting at $12$. Base cases (five of them, for reasons seen in the step): $$12 = 4 \cdot 3 + 5 \cdot 0,\quad 13 = 4 \cdot 2 + 5 \cdot 1,\quad 14 = 4 \cdot 1 + 5 \cdot 2,\quad 15 = 4 \cdot 0 + 5 \cdot 3,\quad 16 = 4 \cdot 4 + 5 \cdot 0.$$ Hypothesis: for some $k \ge 16$, every $j$ with $12 \le j \le k$ can be written as $j = 4a_j + 5b_j$ with $a_j, b_j \ge 0$. Goal: $k + 1 = 4a + 5b$ for some integers $a, b \ge 0$. Step: write $k + 1 = (k - 4) + 5$. Because $k \ge 16$ we have $12 \le k - 4 \le k$, so the hypothesis applies to $j = k - 4$ (IH): $$k + 1 = (k - 4) + 5 = 4a_{k-4} + 5b_{k-4} + 5 = 4a_{k-4} + 5(b_{k-4} + 1).$$ Both coefficients are nonnegative integers. By strong induction the claim holds for every $n \ge 12$. (Our reading: the notes write the range of the hypothesis as $16 \le j \le k$, but the hypothesis is applied at $k - 4$, which equals $12$ when $k = 16$, so the range has to start at $12$.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.2.0.5", 100)),
        Block::remark(
            r"Why five base cases, and why start at $12$. The step reaches back $5$ places (from $k + 1$ to $k - 4$), so it can only reach $k + 1 \ge 17$ from values that are already at least $12$; the five values $12, \ldots, 16$ must be checked by hand. And $11$ cannot be written as $4a + 5b$ (the choices $b = 0, 1, 2$ leave $11, 6, 1$, none a multiple of $4$), so no start below $12$ can work for every later $n$. Rule of thumb: the number of base cases equals how far back the step looks.",
        )
        .cite(Cite::section(SECTION, 100)),
        Block::puzzle("stamps-four-five"),
        Block::practice("stamps"),
        Block::lab(LAB_STAMPS),
        Block::result(
            ResultKind::Lemma,
            Some("Euclid's lemma (used as a tool)"),
            r"If $p$ is a prime and $p \mid a_1 a_2 \cdots a_n$ with $n \ge 2$, then $p \mid a_i$ for some $i$. In particular, if $q$ is a prime and $p \mid q^{\beta}$, then $p \mid q$, hence $p = q$ (the only divisor of $q$ above $1$ is $q$).",
            None,
        )
        .cite(Cite::item("4.1.2", "Exercise 4.1.2.24", 95)),
        Block::result(
            ResultKind::Theorem,
            Some("Fundamental Theorem of Arithmetic"),
            r"Every integer $n > 1$ is either a prime or a product of primes, and this factorisation is unique up to the order of the factors: if $n = p_1^{\alpha_1} \cdots p_s^{\alpha_s} = q_1^{\beta_1} \cdots q_r^{\beta_r}$ with distinct primes $p_1, \ldots, p_s$, distinct primes $q_1, \ldots, q_r$ and all exponents $\ge 1$, then $r = s$ and, after renumbering, $q_i = p_i$ and $\beta_i = \alpha_i$ for each $i$.",
            Some(
                r"Existence. Strong induction on $n$, starting at $2$. Base case: $2$ is prime. Hypothesis: for some $k \ge 2$, every $j$ with $2 \le j \le k$ is prime or a product of primes. Goal: $k + 1$ is prime or a product of primes. Step: if $k + 1$ is prime we are done. Otherwise it has a divisor strictly between $1$ and $k + 1$, so $k + 1 = a \cdot b$ with $2 \le a, b \le k$. Both factors lie in the range of the hypothesis, so each is prime or a product of primes (IH); multiplying, $k + 1 = a \cdot b$ is a product of primes. Uniqueness (strong induction on $n \ge 2$, in the same style). Base case: if $2 = p_1^{\alpha_1} \cdots p_s^{\alpha_s}$, each $p_i$ divides $2$, so $p_i = 2$; thus $s = 1$ and $2^{\alpha_1} = 2$ forces $\alpha_1 = 1$, so $2$ has only the factorisation $2^1$. Hypothesis: for some $k \ge 2$, every $m$ with $2 \le m \le k$ has a factorisation that is unique up to order. Goal: the same for $n = k + 1$. Take two factorisations of $n$ as in the statement. Since $p_1 \mid n = q_1^{\beta_1} \cdots q_r^{\beta_r}$, Euclid's lemma gives $p_1 \mid q_j^{\beta_j}$ for some $j$, hence $p_1 \mid q_j$ and $p_1 = q_j$; renumber so that $j = 1$. Suppose $\alpha_1 > \beta_1$. Cancelling $p_1^{\beta_1}$ from both sides gives $p_1^{\alpha_1 - \beta_1} p_2^{\alpha_2} \cdots p_s^{\alpha_s} = q_2^{\beta_2} \cdots q_r^{\beta_r}$. The left side is divisible by $p_1$, so the right side is not $1$, and by Euclid's lemma $p_1 = q_i$ for some $i \ge 2$, which contradicts that the $q$'s are distinct. The case $\alpha_1 < \beta_1$ is symmetric, so $\alpha_1 = \beta_1$. Cancelling $p_1^{\alpha_1}$ leaves $m = n / p_1^{\alpha_1} < n$ with two factorisations that do not involve $p_1$. If $m = 1$ both products are empty (a product of one or more primes exceeds $1$), so $r = s = 1$. Otherwise $2 \le m < n$ and the hypothesis (IH) says the two factorisations agree up to order, hence so do those of $n$. (Our reading: the notes finish by “continuing the process”; we make it a strong induction on $n$. “Unique” means up to the order of the factors, since $12 = 2^2 \cdot 3 = 3 \cdot 2^2$.)",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 4.2.0.6", 101)),
        Block::lab(LAB_FACTOR_TREE),
        Block::puzzle("fta-existence"),
        Block::practice("prime-divisors"),
        Block::pitfall(
            r"Caution: Corollary 4.2.0.7 of the notes is false as printed. It claims that for every prime $p$ there are primes $q_1, \ldots, q_j$ (the printed “$j \le 0$” has to mean $j \ge 0$) with $p = p!/(q_1! \cdots q_j!)$. Since $p! = p \cdot (p-1)!$, this says exactly that $(p-1)!$ is a product of factorials of primes. For small primes this holds: $1! = 1$ is the empty product, $2! = 2!$, $4! = 3! \cdot 2! \cdot 2!$, $6! = 5! \cdot 3!$, $10! = 7! \cdot 5! \cdot 3!$ and $12! = 11! \cdot 3! \cdot 2!$. But it fails for $p = 17$. We have $16! = 2^{15} \cdot 3^6 \cdot 5^3 \cdot 7^2 \cdot 11 \cdot 13$. Only $q!$ with $13 \le q \le 16$ contains the prime $13$, so a factor $13!$ is forced, and $13! = 2^{10} \cdot 3^5 \cdot 5^2 \cdot 7 \cdot 11 \cdot 13$ uses up the $11$ and the $13$. What remains is $16!/13! = 2^5 \cdot 3 \cdot 5 \cdot 7$. A prime factorial that contains the factor $7$ is $7!$, $11!$ or $13!$; the last two contain $11$, which is gone, so $7! = 2^4 \cdot 3^2 \cdot 5 \cdot 7$ is forced, but it needs $3^2$ and only $3^1$ remains. Contradiction: $16!$ is not a product of prime factorials. The flaw in the printed proof is that it needs the integers in a range to be products of prime factorials, while the hypothesis only provides each prime as a quotient of factorials. The true statement, with quotients allowed, is Exercise 4.2.1.8: every positive integer is $\frac{p_1! \cdots p_k!}{q_1! \cdots q_j!}$ for primes $p_i, q_i$ with $k \ge 1$ and $j \ge 0$. We do not prove it here.",
        )
        .cite(Cite::item(SECTION, "Corollary 4.2.0.7", 102)),
        Block::pitfall(
            r"Three checks for a strong induction. (1) Count the base cases from the look-back: if the step for $k + 1$ uses the value at $k + 1 - L$ (the farthest index it reaches), the first $L$ values cannot come from the step and must be checked directly. The recurrence $g_k = 3g_{k-1} - 2g_{k-2}$ has $L = 2$; the stamp step $k + 1 = (k - 4) + 5$ has $L = 5$. (2) Check that every index you apply the hypothesis to is in range: write down the range of the hypothesis (for the stamps, $12 \le j \le k$) and verify from the assumed bound on $k$ that $k - 4$ lies in it (“since $k \ge 16$, $k - 4 \ge 12$”). (3) Never use a recurrence where it is undefined: $g_k = 3g_{k-1} - 2g_{k-2}$ is stated for $k \ge 3$, and using it at $k = 2$ would refer to $g_0$, which is not defined. Try to find the broken step in each of the following arguments.",
        )
        .cite(Cite::section(SECTION, 100)),
        Block::practice("flaw-stamps-start"),
        Block::practice("flaw-one-base"),
        Block::practice("flaw-prime-split"),
    ]
}

fn step(id: &'static str, text: &'static str, after: &'static [&'static str]) -> Step {
    Step { id, text, after }
}

fn distractor(id: &'static str, text: &'static str, why: &'static str) -> Distractor {
    Distractor { id, text, why }
}

fn pc1() -> Puzzle {
    Puzzle {
        id: "stamps-four-five",
        title: "Every n from 12 on is a sum of 4s and 5s",
        claim: r"Every integer $n \ge 12$ can be written as $4a + 5b$ with integers $a, b \ge 0$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.2.0.5", 100)),
        steps: vec![
            step(
                "s1",
                r"We use strong induction on $n$, starting at $n = 12$.",
                &[],
            ),
            step(
                "s2",
                r"Base cases: $12 = 4 \cdot 3 + 5 \cdot 0$, $13 = 4 \cdot 2 + 5 \cdot 1$, $14 = 4 \cdot 1 + 5 \cdot 2$, $15 = 4 \cdot 0 + 5 \cdot 3$, $16 = 4 \cdot 4 + 5 \cdot 0$.",
                &["s1"],
            ),
            step(
                "s3",
                r"Hypothesis: assume that for some $k \ge 16$, every $j$ with $12 \le j \le k$ equals $4a_j + 5b_j$ for some integers $a_j, b_j \ge 0$.",
                &["s1"],
            ),
            step("s4", r"Write $k + 1 = (k - 4) + 5$.", &["s3"]),
            step(
                "s5",
                r"Since $k \ge 16$, we have $12 \le k - 4 \le k$, so $k - 4 = 4a + 5b$ with $a, b \ge 0$ by the hypothesis (IH).",
                &["s3", "s4"],
            ),
            step(
                "s6",
                r"Then $k + 1 = 4a + 5(b + 1)$ with $a, b + 1 \ge 0$.",
                &["s5"],
            ),
            step(
                "s7",
                r"Hence every $n \ge 12$ is of the form $4a + 5b$, by strong induction.",
                &["s2", "s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Base case: $n = 12$ only.",
                r"The step reaches back five places, so $13, \ldots, 16$ would stay unproved: for them $k - 4 < 12$ and the hypothesis says nothing.",
            ),
            distractor(
                "d2",
                r"By the hypothesis $k = 4a + 5b$, so $k + 1 = 4a + 5b + 1$.",
                r"The extra $1$ cannot be absorbed into $4a + 5b$. The step uses the value $k - 4$, not $k$, and adds a stamp worth $5$.",
            ),
        ],
    }
}

fn pc2() -> Puzzle {
    Puzzle {
        id: "fta-existence",
        title: "Every integer from 2 on is a product of primes",
        claim: r"Every integer $n \ge 2$ is a prime or a product of primes.",
        cite: Some(Cite::item(SECTION, "Theorem 4.2.0.6", 101)),
        steps: vec![
            step(
                "s1",
                r"We use strong induction on $n$, starting at $n = 2$.",
                &[],
            ),
            step("s2", r"Base case: $2$ is prime.", &["s1"]),
            step(
                "s3",
                r"Hypothesis: assume that for some $k \ge 2$, every $j$ with $2 \le j \le k$ is prime or a product of primes.",
                &["s1"],
            ),
            step("s4", r"If $k + 1$ is prime, we are done.", &["s3"]),
            step(
                "s5",
                r"Otherwise $k + 1 = a \cdot b$ with $2 \le a, b \le k$.",
                &["s4"],
            ),
            step(
                "s6",
                r"By the hypothesis, each of $a$ and $b$ is prime or a product of primes (IH).",
                &["s3", "s5"],
            ),
            step(
                "s7",
                r"So $k + 1 = a \cdot b$ is a product of primes, and the claim holds for every $n \ge 2$ by strong induction.",
                &["s2", "s4", "s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"By the hypothesis $k$ is a product of primes, so $k + 1$ is too.",
                r"Knowing something about $k$ says nothing about $k + 1$: the factors of $k + 1$ are unrelated to those of $k$.",
            ),
            distractor(
                "d2",
                r"Otherwise $k + 1 = a \cdot b$ with $1 \le a, b \le k + 1$.",
                r"A factor $1$ or $k + 1$ makes no progress, and the hypothesis only covers $2 \le j \le k$. A composite number does have a split with both factors in that range.",
            ),
        ],
    }
}

fn pc3() -> Puzzle {
    Puzzle {
        id: "recurrence-two-bases",
        title: "A recurrence with two base cases",
        claim: r"If $g_1 = 3$, $g_2 = 5$ and $g_k = 3g_{k-1} - 2g_{k-2}$ for $k \ge 3$, then $g_n = 2^n + 1$ for every $n \ge 1$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.2.0.3", 99)),
        steps: vec![
            step(
                "s1",
                r"We use strong induction on $n$, starting at $n = 1$.",
                &[],
            ),
            step(
                "s2",
                r"Base cases: $g_1 = 3 = 2^1 + 1$ and $g_2 = 5 = 2^2 + 1$.",
                &["s1"],
            ),
            step(
                "s3",
                r"Hypothesis: assume that for some $k \ge 2$, $g_j = 2^j + 1$ for every $j$ with $1 \le j \le k$.",
                &["s1"],
            ),
            step(
                "s4",
                r"Since $k + 1 \ge 3$, the recurrence gives $g_{k+1} = 3g_k - 2g_{k-1}$.",
                &["s3"],
            ),
            step(
                "s5",
                r"Both $k$ and $k - 1$ lie in $[1, k]$, so $g_{k+1} = 3(2^k + 1) - 2(2^{k-1} + 1)$ (IH).",
                &["s4"],
            ),
            step(
                "s6",
                r"This equals $3 \cdot 2^k + 3 - 2^k - 2 = 2^{k+1} + 1$.",
                &["s5"],
            ),
            step(
                "s7",
                r"Hence $g_n = 2^n + 1$ for every $n \ge 1$, by strong induction.",
                &["s2", "s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Base case: $g_1 = 3 = 2^1 + 1$ only.",
                r"The recurrence looks back two places, so two base cases are needed; $g_2$ is not given by the recurrence.",
            ),
            distractor(
                "d2",
                r"Since $k + 1 \ge 2$, the recurrence gives $g_{k+1} = 3g_k - 2g_{k-1}$.",
                r"The recurrence is only defined from index $3$ on. At index $2$ it would refer to $g_0$, which is not defined. The step is fine here only because $k \ge 2$ gives $k + 1 \ge 3$, and that is the reason to give.",
            ),
        ],
    }
}

fn pc4() -> Puzzle {
    Puzzle {
        id: "weak-implies-strong",
        title: "Weak induction implies strong induction",
        claim: r"Weak induction implies strong induction: (b) $\Rightarrow$ (c) of Theorem 4.2.0.2.",
        cite: Some(Cite::item(SECTION, "Theorem 4.2.0.2", 98)),
        steps: vec![
            step(
                "s1",
                r"Assume weak induction, and assume (i) $P(a), \ldots, P(b)$ are true and (ii) for every $k \ge b$, if $P(a), \ldots, P(k)$ are true then $P(k+1)$ is true.",
                &[],
            ),
            step(
                "s2",
                r"Let $T = \{n \in \mathbb{N}^{\ge a} : P(a), P(a+1), \ldots, P(n) \text{ are all true}\}$; we show $T = \mathbb{N}^{\ge a}$ by weak induction.",
                &["s1"],
            ),
            step(
                "s3",
                r"Base case: $P(a)$ is true by (i), so $a \in T$.",
                &["s2"],
            ),
            step(
                "s4",
                r"Weak hypothesis: assume that for some $k \ge a$, $k \in T$, that is, $P(a), \ldots, P(k)$ are all true (IH).",
                &["s2"],
            ),
            step(
                "s5",
                r"If $k < b$, then $k + 1 \le b$, so $P(k+1)$ is true by (i).",
                &["s4"],
            ),
            step(
                "s6",
                r"If $k \ge b$, then (ii) applied to $P(a), \ldots, P(k)$ gives $P(k+1)$.",
                &["s4"],
            ),
            step(
                "s7",
                r"In both cases $P(a), \ldots, P(k+1)$ are true, so $k + 1 \in T$; by weak induction $T = \mathbb{N}^{\ge a}$, hence $P(n)$ holds for every $n \ge a$.",
                &["s3", "s5", "s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Weak hypothesis: assume that for some $k \ge a$, $P(k)$ is true.",
                r"Weak induction has to be applied to the statement “$n \in T$”, which packs all of $P(a), \ldots, P(n)$ together. Assuming only $P(k)$ is too little for (ii).",
            ),
            distractor(
                "d2",
                r"If $k \ge b$, then $P(k+1)$ follows from (ii) because $P(k)$ is true.",
                r"Hypothesis (ii) asks for every $P(j)$ with $a \le j \le k$, not only $P(k)$.",
            ),
        ],
    }
}

fn par(x: i128) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// TeX for `sum c_i * sym_i`, zero coefficients omitted; `0` if all vanish.
fn lin_comb(terms: &[(i64, String)]) -> String {
    let mut out = String::new();
    for (c, sym) in terms.iter().filter(|(c, _)| *c != 0) {
        let mag = c.abs();
        let body = if mag == 1 {
            sym.clone()
        } else {
            format!("{mag}{sym}")
        };
        if out.is_empty() {
            if *c < 0 {
                out.push('-');
            }
        } else if *c < 0 {
            out.push_str(" - ");
        } else {
            out.push_str(" + ");
        }
        out.push_str(&body);
    }
    if out.is_empty() {
        out.push('0');
    }
    out
}

fn back_sym(i: usize) -> String {
    format!("a_{{n-{i}}}")
}

fn gen_nth_term(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let a0 = rng.range(-5, 5);
    let a1 = rng.range(-5, 5);
    let p = rng.range(-3, 3);
    let q = rng.range(-3, 3);
    let big_n = usize::try_from(rng.range(4, 10)).unwrap_or(4);
    let mut a: Vec<i128> = vec![i128::from(a0), i128::from(a1)];
    let mut lines = Vec::new();
    for n in 2..=big_n {
        let x = a[n - 1];
        let y = a[n - 2];
        let v = i128::from(p) * x + i128::from(q) * y;
        let mut parts = Vec::new();
        if p != 0 {
            parts.push(format!(r"{} \cdot {}", par(i128::from(p)), par(x)));
        }
        if q != 0 {
            parts.push(format!(r"{} \cdot {}", par(i128::from(q)), par(y)));
        }
        let shown = if parts.is_empty() {
            "0".to_string()
        } else {
            parts.join(" + ")
        };
        lines.push(format!("$a_{{{n}}} = {shown} = {v}$"));
        a.push(v);
    }
    let answer = a[big_n];
    let rec = lin_comb(&[(p, back_sym(1)), (q, back_sym(2))]);
    Question {
        prompt: format!(
            r"Let $a_0 = {a0}$, $a_1 = {a1}$ and $a_n = {rec}$ for every $n \ge 2$. Find $a_{{{big_n}}}$."
        ),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(answer).unwrap_or(0),
        },
        explanation: format!(
            "Compute the terms one after the other: {}. {}",
            lines.join("; "),
            match (p, q) {
                (0, 0) => "Here every term from $a_2$ on is $0$.",
                (_, 0) => "Here the recurrence uses only $a_{n-1}$, but it starts at $n = 2$, so $a_1$ is given rather than computed from $a_0$.",
                (0, _) => "Each term uses the term two places before it, which is why a proof about such a sequence needs two base cases and a hypothesis reaching back to $k - 1$.",
                _ => "Each term uses the two before it, which is why a proof about such a sequence needs two base cases and a hypothesis covering both $k$ and $k - 1$.",
            }
        ),
    }
}

fn gen_base_cases(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let l = usize::try_from(rng.range(1, 4)).unwrap_or(1);
    let mut coefs: Vec<i64> = (0..l).map(|_| rng.range(-4, 4)).collect();
    if let Some(last) = coefs.last_mut() {
        *last = rng.nonzero(-4, 4);
    }
    let terms: Vec<(i64, String)> = coefs
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, back_sym(i + 1)))
        .collect();
    let rec = lin_comb(&terms);
    Question {
        prompt: format!(
            r"A sequence satisfies $a_n = {rec}$ for all $n \ge {l}$, and we want a strong-induction proof of a formula for $a_n$. How many initial values $a_0, a_1, \ldots$ must be checked as base cases?"
        ),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(l).unwrap_or(1),
        },
        explanation: if l == 1 {
            r"To get $a_{k+1}$ the recurrence reaches back to $a_k$, one place. The first value $a_0$ has no term one place earlier to be built from, so it must be checked by hand. Here $L = 1$.".to_string()
        } else {
            format!(
                r"To get $a_{{k+1}}$ the recurrence reaches back to $a_{{k+1-{l}}}$, the farthest term with a nonzero coefficient. The first ${l}$ values $a_0, \ldots, a_{{{}}}$ have no terms ${l}$ places earlier to be built from, so they must be checked by hand. Here $L = {l}$.",
                l - 1
            )
        },
    }
}

/// Coprime pairs `3 <= c < d <= 9`.
fn stamp_pairs() -> Vec<(u64, u64)> {
    let mut v = Vec::new();
    for c in 3u64..=9 {
        for d in (c + 1)..=9 {
            if gcd_u128(u128::from(c), u128::from(d)) == 1 {
                v.push((c, d));
            }
        }
    }
    v
}

fn gen_stamps(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let pairs = stamp_pairs();
    let (c, d) = pairs.get(rng.index(pairs.len())).copied().unwrap_or((4, 5));
    if rng.coin() {
        let n = u64::try_from(rng.range(1, 60)).unwrap_or(1);
        let rep = represent(n, c, d).unwrap_or(None);
        let explanation = match rep {
            Some((a, b)) => format!(
                r"Yes: ${n} = {c} \cdot {a} + {d} \cdot {b}$, found by trying $b = 0, 1, \ldots$ until ${n} - {d}b$ is a multiple of ${c}$."
            ),
            None => {
                let vals: Vec<String> = (0..=n / d).map(|b| (n - d * b).to_string()).collect();
                format!(
                    r"No: the values of ${n} - {d}b$ for $b = 0, 1, \ldots$ are ${}$, and none is a multiple of ${c}$, so ${c}a = {n} - {d}b$ has no solution with $a, b \ge 0$.",
                    vals.join(", ")
                )
            }
        };
        Question {
            prompt: format!(
                r"True or false: ${n}$ can be written as ${c}a + {d}b$ with integers $a, b \ge 0$."
            ),
            kind: QuestionKind::TrueFalse {
                answer: rep.is_some(),
            },
            explanation,
        }
    } else {
        let f = largest_impossible(c, d).ok().flatten().unwrap_or(0);
        Question {
            prompt: format!(
                r"What is the largest integer that cannot be written as ${c}a + {d}b$ with integers $a, b \ge 0$?"
            ),
            kind: QuestionKind::Numeric {
                answer: i64::try_from(f).unwrap_or(0),
            },
            explanation: format!(
                r"Scanning $n = 0, 1, 2, \ldots$ the last amount that cannot be paid is $F = cd - c - d = {c} \cdot {d} - {c} - {d} = {f}$. After it come $d = {d}$ consecutive payable amounts ${}, \ldots, {}$, and from then on every $n$ is $(n - {d}) + {d}$ with $n - {d}$ payable (for $c = 4$, $d = 5$ this is $11$ and the run $12, \ldots, 16$ of Proposition 4.2.0.5).",
                f + 1,
                f + d
            ),
        }
    }
}

fn gen_binary(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let n = u64::try_from(rng.range(1, 1000)).unwrap_or(1);
    let mut rest = n;
    let mut chain = Vec::new();
    let mut exps = BTreeSet::new();
    while rest > 0 {
        let m = 63 - rest.leading_zeros();
        let p = 1u64 << m;
        let r = rest - p;
        chain.push(format!("${rest} = 2^{{{m}}} + {r}$"));
        exps.insert(i64::from(m));
        rest = r;
    }
    let sum: Vec<String> = exps.iter().rev().map(|m| format!("2^{{{m}}}")).collect();
    Question {
        prompt: format!(
            r"Write ${n}$ as a sum of distinct powers of $2$ (the power $2^0 = 1$ is allowed) and type the set of exponents used, for example $\{{1, 4\}}$ for $2^1 + 2^4$."
        ),
        kind: QuestionKind::SetAnswer {
            answer: exps.clone(),
        },
        explanation: format!(
            "Take the largest power of $2$ not above the number and repeat on the remainder: {}. So ${n} = {}$. The remainder after removing $2^m$ is smaller than $2^m$, so the powers found for it are all below $2^m$ and stay distinct.",
            chain.join("; "),
            sum.join(" + ")
        ),
    }
}

fn gen_prime_divisors(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let n = u64::try_from(rng.range(2, 5000)).unwrap_or(2);
    let mut rest = n;
    let mut fac: Vec<(u64, u32)> = Vec::new();
    let mut p = 2u64;
    while p * p <= rest {
        let mut e = 0;
        while rest % p == 0 {
            rest /= p;
            e += 1;
        }
        if e > 0 {
            fac.push((p, e));
        }
        p += 1;
    }
    if rest > 1 {
        fac.push((rest, 1));
    }
    let shown: Vec<String> = fac
        .iter()
        .map(|(p, e)| {
            if *e == 1 {
                p.to_string()
            } else {
                format!("{p}^{{{e}}}")
            }
        })
        .collect();
    let set: BTreeSet<i64> = fac
        .iter()
        .map(|(p, _)| i64::try_from(*p).unwrap_or(0))
        .collect();
    let list: Vec<String> = fac.iter().map(|(p, _)| p.to_string()).collect();
    Question {
        prompt: format!(r"Factor ${n}$ into primes. Which primes divide ${n}$? Type the set."),
        kind: QuestionKind::SetAnswer { answer: set },
        explanation: format!(
            r"Splitting repeatedly gives ${n} = {}$, so the set of prime divisors is $\{{{}\}}$. By the Fundamental Theorem of Arithmetic, any splitting order gives the same primes.",
            shown.join(r" \cdot "),
            list.join(", ")
        ),
    }
}

fn gen_strong_hypothesis(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(5000));
    let pairs = stamp_pairs();
    let (c, d) = pairs.get(rng.index(pairs.len())).copied().unwrap_or((4, 5));
    let f = largest_impossible(c, d).ok().flatten().unwrap_or(0);
    let s = f + u64::try_from(rng.range(1, 4)).unwrap_or(1);
    let top = s + d - 1;
    let form = format!(r"${c}a_j + {d}b_j$ with $a_j, b_j \ge 0$");
    let mut options = vec![
        format!("every integer $j$ with ${s} \\le j \\le k$ is {form}"),
        r"both $k - 1$ and $k$ are of this form".to_string(),
        format!("every integer $j$ with ${top} \\le j \\le k$ is {form}"),
        r"$k$ is of this form".to_string(),
    ];
    let correct_text = options[0].clone();
    rng.shuffle(&mut options);
    let correct = options.iter().position(|o| *o == correct_text).unwrap_or(0);
    let options = options
        .into_iter()
        .map(|o| format!("Assume that for some $k \\ge {top}$, {o}."))
        .collect();
    Question {
        prompt: format!(
            r"We prove “every integer $n \ge {s}$ is ${c}a + {d}b$ with integers $a, b \ge 0$” by strong induction, with the base cases ${s}, \ldots, {top}$ checked. Which is the correct strong inductive hypothesis?"
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation: format!(
            r"The step writes $k + 1 = (k + 1 - {d}) + {d}$, so it applies the hypothesis to the index $k + 1 - {d}$, which can be as small as ${s}$ (when $k = {top}$). The hypothesis must therefore cover every $j$ from the start ${s}$ up to $k$. The options that only mention $k$, or only $k - 1$ and $k$, miss the index $k + 1 - {d} \le k - 3$, and the one starting at ${top}$ leaves out the indices from ${s}$ to ${}$.",
            top - 1
        ),
    }
}

fn flaw_question(claim: &str, steps: &[&str], broken: usize, explanation: &str) -> Question {
    let options = steps
        .iter()
        .enumerate()
        .map(|(i, s)| format!("Step {}: {s}", i + 1))
        .collect();
    Question {
        prompt: format!(
            "The following argument is meant to prove: {claim} It contains a broken step. Which is the first step that does not hold up?"
        ),
        kind: QuestionKind::MultipleChoice {
            options,
            correct: broken,
        },
        explanation: explanation.to_string(),
    }
}

fn gen_flaw_stamps(_seed: u64) -> Question {
    flaw_question(
        r"every integer $n \ge 4$ can be written as $4a + 5b$ with integers $a, b \ge 0$.",
        &[
            r"We use strong induction on $n$, starting at $n = 4$.",
            r"Base case: $4 = 4 \cdot 1 + 5 \cdot 0$.",
            r"Hypothesis: assume that for some $k \ge 4$, every $j$ with $4 \le j \le k$ is of the form $4a + 5b$ with $a, b \ge 0$.",
            r"Write $k + 1 = (k - 4) + 5$.",
            r"By the hypothesis, $k - 4 = 4a + 5b$ with $a, b \ge 0$.",
            r"Then $k + 1 = 4a + 5(b + 1)$, so the claim holds for every $n \ge 4$.",
        ],
        4,
        r"Step 5 is broken. The hypothesis only covers $4 \le j \le k$, but for $k = 4, \ldots, 7$ the index $k - 4$ is $0, \ldots, 3$, below the start. For instance the step for $k + 1 = 6$ (so $k = 5$) applies the hypothesis to $k - 4 = 1$, which is not covered, and $6$ is not of the form $4a + 5b$ (the choices $b = 0, 1$ leave $6, 1$). One base case cannot support a step that looks back five places.",
    )
}

fn gen_flaw_base(_seed: u64) -> Question {
    flaw_question(
        r"let $u_0 = 1$, $u_1 = 4$ and $u_n = 3u_{n-1} - 2u_{n-2}$ for $n \ge 2$; then $u_n = 2^{n+1} - 1$ for every $n \ge 0$.",
        &[
            r"We use strong induction on $n$, starting at $n = 0$.",
            r"Base case: $u_0 = 1 = 2^1 - 1$, and this single case is enough.",
            r"Hypothesis: assume that for some $k \ge 0$, $u_j = 2^{j+1} - 1$ for every $j$ with $0 \le j \le k$.",
            r"Goal: $u_{k+1} = 2^{k+2} - 1$.",
            r"By the recurrence, $u_{k+1} = 3u_k - 2u_{k-1}$, and by the hypothesis this equals $3(2^{k+1} - 1) - 2(2^k - 1)$.",
            r"Simplifying, $3 \cdot 2^{k+1} - 3 - 2^{k+1} + 2 = 2^{k+2} - 1$.",
            r"By strong induction $u_n = 2^{n+1} - 1$ for every $n \ge 0$.",
        ],
        1,
        r"Step 2 is broken. The recurrence looks back two places, so two base cases are needed, and the missing one fails: $u_1 = 4$ but $2^2 - 1 = 3$ (indeed $u_2 = 3 \cdot 4 - 2 \cdot 1 = 10 \ne 7$). The later steps inherit the gap: step 5 is unjustified at $k = 0$, where it would need $u_{-1}$.",
    )
}

fn gen_flaw_split(_seed: u64) -> Question {
    flaw_question(
        r"every integer $n \ge 2$ is a product of primes.",
        &[
            r"We use strong induction on $n$, starting at $n = 2$.",
            r"Base case: $2$ is a product of primes (itself, a one-factor product).",
            r"Hypothesis: assume that for some $k \ge 2$, every $j$ with $2 \le j \le k$ is a product of primes.",
            r"Goal: $k + 1$ is a product of primes.",
            r"Write $k + 1 = (k + 1) \cdot 1$.",
            r"Each factor is a product of primes by the hypothesis, so $k + 1$ is a product of primes.",
            r"By strong induction the claim holds for every $n \ge 2$.",
        ],
        5,
        r"Step 6 is broken. Step 5 is a true equation, but it is useless: neither factor lies in the range $2 \le j \le k$ of the hypothesis: $k + 1$ is the very number to be treated, and $1$ is below the start, so the hypothesis says nothing about either. The fix is to split $k + 1$ as $a \cdot b$ with $2 \le a, b \le k$ when $k + 1$ is not prime, which is where being composite is used.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::stamps::base_block;
    use dm_kit::BlockKind;

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
        assert_eq!(s.pages, (96, 104));
        assert_eq!(s.routes().len(), 4);
    }

    #[test]
    fn every_embed_is_in_the_lesson_and_results_are_cited() {
        let s = section();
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
        let p = pc1();
        assert!(p.check(&["s1", "s3", "s4", "s5", "s6", "s2", "s7"]).solved);
        assert!(!p.check(&["s1", "s2", "s3", "s5", "s4", "s6", "s7"]).solved);
        assert!(
            !p.check(&["s1", "s2", "s3", "s4", "s5", "s6", "s7", "d1"])
                .solved
        );
        let q = pc2();
        assert!(q.check(&["s1", "s3", "s2", "s4", "s5", "s6", "s7"]).solved);
        assert!(!q.check(&["s1", "s2", "s3", "s6", "s5", "s4", "s7"]).solved);
        assert!(!q.check(&["s1", "s2", "d2", "s4", "s5", "s6", "s7"]).solved);
        let r = pc3();
        assert!(r.check(&["s1", "s3", "s4", "s5", "s6", "s2", "s7"]).solved);
        assert!(!r.check(&["s1", "s2", "s3", "s5", "s4", "s6", "s7"]).solved);
        let t = pc4();
        assert!(t.check(&["s1", "s2", "s4", "s6", "s5", "s3", "s7"]).solved);
        assert!(!t.check(&["s1", "s2", "s3", "s4", "s5", "s7", "s6"]).solved);
        assert!(
            !t.check(&["s1", "s2", "s3", "s4", "d1", "s5", "s6", "s7"])
                .solved
        );
    }

    #[test]
    fn generators_are_consistent() {
        for seed in (0..300).chain([u64::MAX, u64::MAX - 1]) {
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

    fn numeric(q: &Question) -> i64 {
        match q.kind {
            QuestionKind::Numeric { answer } => answer,
            _ => panic!("not numeric"),
        }
    }

    #[test]
    fn nth_term_matches_direct_recurrence() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let (a0, a1) = (rng.range(-5, 5), rng.range(-5, 5));
            let (p, q) = (rng.range(-3, 3), rng.range(-3, 3));
            let n = rng.range(4, 10);
            let (mut x, mut y) = (a0, a1);
            for _ in 1..n {
                (x, y) = (y, p * y + q * x);
            }
            assert_eq!(numeric(&gen_nth_term(seed)), y, "seed {seed}");
        }
    }

    #[test]
    fn base_case_count_is_the_look_back() {
        for seed in 0..200 {
            let q = gen_base_cases(seed);
            let l = numeric(&q);
            assert!((1..=4).contains(&l));
            assert!(q.prompt.contains(&format!(r"n \ge {l}$")));
        }
    }

    #[test]
    fn stamp_answers_are_right() {
        let (mut yes, mut no, mut frob) = (0, 0, 0);
        for seed in 0..300 {
            let q = gen_stamps(seed);
            match q.kind {
                QuestionKind::TrueFalse { answer } => {
                    if answer {
                        yes += 1;
                    } else {
                        no += 1;
                    }
                }
                QuestionKind::Numeric { answer } => {
                    frob += 1;
                    assert!(answer >= 5);
                }
                _ => panic!(),
            }
        }
        assert!(yes > 20 && no > 20 && frob > 50, "{yes} {no} {frob}");
        assert_eq!(base_block(4, 5), Ok(12..=16));
    }

    #[test]
    fn binary_and_prime_sets_are_right() {
        for seed in 0..300 {
            if let QuestionKind::SetAnswer { answer } = gen_binary(seed).kind {
                let n: i64 = answer.iter().map(|e| 1i64 << e).sum();
                assert!((1..=1000).contains(&n));
                assert_eq!(n.count_ones() as usize, answer.len());
            } else {
                panic!();
            }
            if let QuestionKind::SetAnswer { answer } = gen_prime_divisors(seed).kind {
                assert!(!answer.is_empty());
                for p in &answer {
                    assert!(*p >= 2 && (2..*p).all(|d| p % d != 0), "{p}");
                }
            } else {
                panic!();
            }
        }
        // n = 45: exponents {0, 2, 3, 5}
        assert_eq!(
            (0..64).filter(|e| 45u64 >> e & 1 == 1).collect::<Vec<_>>(),
            vec![0, 2, 3, 5]
        );
    }

    #[test]
    fn strong_hypothesis_has_one_correct_option() {
        for seed in 0..100 {
            let q = gen_strong_hypothesis(seed);
            if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
                assert_eq!(options.len(), 4);
                assert!(options[*correct].contains(r"\le j \le k$ is"));
            } else {
                panic!();
            }
        }
    }

    #[test]
    fn flaw_answers_point_at_the_broken_step() {
        for (q, step) in [
            (gen_flaw_stamps(0), 4),
            (gen_flaw_base(0), 1),
            (gen_flaw_split(0), 5),
        ] {
            assert!(matches!(
                q.kind,
                QuestionKind::MultipleChoice { correct, .. } if correct == step
            ));
        }
    }
}
