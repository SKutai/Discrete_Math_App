//! Lesson blocks of Notes §1.1.

use dm_kit::{Block, Cite, ResultKind};

use super::SECTION;
use crate::content::labs::{def_checker, div_grid};

/// The lesson, in order. Embed labs with `crate::content::labs::embed(ID)`
/// (it yields nothing while the lab is not ready).
pub fn lesson() -> Vec<Block> {
    let mut b = Vec::new();
    b.extend(opening());
    b.extend(numbers_and_order());
    b.extend(divisors_and_primes());
    b.extend(parity_and_gcd());
    b.extend(abs_and_claims());
    b.extend(crate::content::labs::embed(def_checker::ID));
    b.extend(crate::content::labs::embed(div_grid::ID));
    b.push(Block::heading("Practice"));
    for id in [
        "divides",
        "prime-composite",
        "parity-witness",
        "order-def",
        "gcd-def",
    ] {
        b.push(Block::practice(id));
    }
    b
}

fn opening() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"Every proof in this course starts from definitions: a definition says exactly what a word such as “even” or “prime” means, and a proof can only use a word through its definition. This section collects the first definitions we need and teaches the habit that makes proofs possible: for any claim, write down what its hypothesis means and what its conclusion means, using the definitions.",
        )
        .cite(Cite::section(SECTION, 4)),
        Block::heading("Two kinds of equals sign"),
        Block::paragraph(
            r"The sign $=$ states a fact that follows from earlier facts, such as $2 + 2 = 4$. The sign $:=$ introduces a new name or symbol: writing $c := 2m + 1$ does not claim anything, it says “from now on $c$ stands for $2m + 1$”. Definitions and the choice of a witness in a proof both use $:=$.",
        )
        .cite(Cite::section(SECTION, 5)),
    ]
}

fn numbers_and_order() -> Vec<Block> {
    vec![
        Block::heading("Integers, natural numbers and order"),
        Block::definition(
            "Integers",
            r"The set of integers is $\mathbb{Z} := \{\dots, -3, -2, -1, 0, 1, 2, 3, \dots\}$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.1", 5)),
        Block::result(
            ResultKind::Proposition,
            Some("Sum of integers (an axiom)"),
            r"Axiom: the sum of two integers is an integer.",
            None,
        )
        .cite(Cite::item(SECTION, "Axiom 1.1.0.2", 5)),
        Block::remark(
            r"The notes assume only this about arithmetic closure for now. That a product of integers is an integer is used later and is cited from Chapter 4 (Proposition 4.1.0.6) when it is needed.",
        )
        .cite(Cite::section(SECTION, 5)),
        Block::definition(
            "Natural numbers",
            r"The set of natural numbers is $\mathbb{N} := \{0, 1, 2, 3, 4, \dots\}$. In these notes $0 \in \mathbb{N}$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.3", 5)),
        Block::remark(
            r"Books disagree on whether $0$ is a natural number. Neither choice is wrong, since a definition is a convention; what matters is to know which one the text you are reading uses. This course, like its notes, counts $0$ as natural.",
        )
        .cite(Cite::section(SECTION, 6)),
        Block::definition(
            "Order on the integers",
            r"Let $a$ and $b$ be integers. We write $a \ge b$ when $a - b \in \mathbb{N}$. We write $a > b$ when $a \ge b$ and $a - b \ne 0$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.4", 6)),
        Block::paragraph(
            r"In words: $a \ge b$ means the difference $a - b$ is one of $0, 1, 2, \dots$, and $a > b$ means it is one of $1, 2, 3, \dots$. The symbols $\le$ and $<$ are the same relations read the other way round. This definition is for integers; for real numbers we use the familiar order without unfolding it.",
        )
        .cite(Cite::section(SECTION, 6)),
        Block::example(
            Some("Checking the definition on small cases (our numbers)"),
            r"$9 - 2 = 7 \in \mathbb{N}$, so $9 \ge 2$. Next, $3 - 8 = -5 \notin \mathbb{N}$, so $3 \ge 8$ is false. Finally $4 - 4 = 0 \in \mathbb{N}$ because $0$ is natural, so $4 \ge 4$; but the difference is $0$, so $4 > 4$ is false.",
        ),
        Block::remark(
            r"A definition is never proved; it is checked against simple examples, to see that it says what we meant. If a check came out strange, the definition would be badly chosen. Try the three checks above on a pair of your own before moving on.",
        )
        .cite(Cite::section(SECTION, 6)),
        Block::puzzle("three-exceeds-minus-two"),
    ]
}

fn divisors_and_primes() -> Vec<Block> {
    vec![
        Block::heading("Divisors, primes and composites"),
        Block::definition(
            "Multiple, divisor, divides",
            r"Let $a$ and $b$ be integers. If $a = b \cdot n$ for some integer $n$, then $a$ is a multiple of $b$ and $b$ is a divisor of $a$. When in addition $b \ne 0$, we write $b \mid a$ and say “$b$ divides $a$”.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.5", 7)),
        Block::example(
            Some("Divisibility with signs and zero (our numbers)"),
            r"$12 = (-3) \cdot (-4)$, so $-3 \mid 12$: negative integers can be divisors. $0 = 5 \cdot 0$, so $5 \mid 0$: every non-zero integer divides $0$. And $5 \nmid 12$, because the multiples of $5$ around $12$ are $10 = 5 \cdot 2$ and $15 = 5 \cdot 3$, so no integer $n$ gives $5n = 12$.",
        ),
        Block::pitfall(
            r"The notation $0 \mid a$ is never used: a divisor written with $\mid$ must be non-zero, so “does $0$ divide $a$?” has no answer in the notes' convention (it is undefined, not false). Also, $b \mid a$ is a statement that is true or false; it is not the fraction $a/b$.",
        )
        .cite(Cite::section(SECTION, 7)),
        Block::definition(
            "Prime",
            r"An integer $p$ with $p > 1$ is prime if for every integer $a > 0$ with $a \mid p$ we have $a = 1$ or $a = p$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.6", 7)),
        Block::remark(
            r"This definition has a hypothesis built into it: to show that some $p > 1$ is prime, you may take an arbitrary positive divisor $a$ of $p$ (nobody hands you a specific one) and your job is to show that $a$ is $1$ or $p$. We return to this idea when we unfold claims below.",
        )
        .cite(Cite::section(SECTION, 7)),
        Block::pitfall(
            r"The condition $p > 1$ matters. Without it, $1$ would qualify, since its only positive divisor is $1$, which equals $p$. The definition excludes $1$, and also $0$ and all negative integers, so $2$ is the smallest prime.",
        )
        .cite(Cite::section(SECTION, 7)),
        Block::definition(
            "Composite",
            r"An integer $n$ with $n > 1$ that is not prime is called composite.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.7", 7)),
        Block::remark(
            r"So $0$, $1$ and the negative integers are neither prime nor composite. For example $9 > 1$, and $3 \mid 9$ with $3 \ne 1, 9$, so $9$ is composite, while $1$ is in neither list.",
        )
        .cite(Cite::section(SECTION, 7)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $n$ is composite, then $n = a \cdot b$ for some integers $a$ and $b$ with $1 < a < n$ and $1 < b < n$.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.1.0.8", 8)),
        Block::remark(
            r"The notes do not prove this proposition here; it is Exercise 1.2.2.24 (p. 23), where the converse is part of the task. We use it in the direction “a product of two smaller numbers shows an integer is composite”, as in the puzzle below.",
        )
        .cite(Cite::item(SECTION, "Proposition 1.1.0.8", 8)),
        Block::puzzle("ninety-one-composite"),
    ]
}

fn parity_and_gcd() -> Vec<Block> {
    vec![
        Block::heading("Even, odd and the symbol ∃"),
        Block::definition(
            "Even",
            r"An integer $n$ is even if $n = 2k$ for some integer $k$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.9", 8)),
        Block::definition(
            "Odd",
            r"An integer $n$ is odd if $n = 2k + 1$ for some integer $k$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.10", 8)),
        Block::example(
            Some("Parity of small integers (our numbers)"),
            r"$0 = 2 \cdot 0$ is even. $-7 = 2 \cdot (-4) + 1$ is odd, so odd integers include negative ones. $14 = 2 \cdot 7$ is even.",
        ),
        Block::remark(
            r"Why is “odd” not defined as “not even”? Because the form $2k + 1$ is something a proof can compute with. The two facts we expect, that every integer is even or odd and that none is both, are proved later: Proposition 4.1.0.5 and Proposition 2.2.0.14. Until then we use the definitions as stated.",
        )
        .cite(Cite::section(SECTION, 8)),
        Block::paragraph(
            r"Both definitions say “for some integer $k$”. The symbol $\exists$ abbreviates “there exists”. For instance, $\exists\, k \in \mathbb{Z}$ with $12 = 3k$ is true, witnessed by $k = 4$. To prove a claim of this form you exhibit (or construct) a witness and check it; to use such a claim in a proof you give a name to the witness it promises. We will meet the companion symbol $\exists!$, “there exists exactly one”, in the next remark.",
        )
        .our_addition(),
        Block::heading("Greatest common divisor"),
        Block::definition(
            "Greatest common divisor",
            r"Let $m$ and $n$ be positive integers. Their greatest common divisor $\gcd(m, n)$ is the positive integer $d$ such that $d \mid m$, $d \mid n$, and every integer $k > 0$ with $k \mid m$ and $k \mid n$ satisfies $k \le d$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.11", 9)),
        Block::remark(
            r"The definition uses only “divides” and “$\le$”, and, like “prime”, it contains a clause about every common divisor $k$: to use or to prove it, one fixes an arbitrary positive common divisor. Written with the new symbol, the notes promise that there exists exactly one such $d$ ($\exists!\, d$), and that $d$ can be written as an integer combination of $m$ and $n$. The proof of that promise comes with Corollary 1.3.0.2 in Section 1.3, and the notes defer the full justification to Chapter 4.",
        )
        .cite(Cite::item(SECTION, "Remark 1.1.0.12", 9)),
        Block::example(
            Some("A gcd from the definition (our numbers)"),
            r"For $m = 30$ and $n = 45$ the positive common divisors are $1, 3, 5, 15$. The largest is $15$, so $\gcd(30, 45) = 15$.",
        ),
        Block::pitfall(
            r"The definition covers positive $m$ and $n$ only. Negative arguments and zero are not covered here; Section 1.3 extends it to non-zero integers.",
        )
        .cite(Cite::section(SECTION, 9)),
    ]
}

fn abs_and_claims() -> Vec<Block> {
    vec![
        Block::heading("Absolute value"),
        Block::definition(
            "Absolute value",
            r"For a real number $x$, $$|x| := \begin{cases} x & \text{if } x \ge 0, \\ -x & \text{if } x < 0. \end{cases}$$",
        )
        .cite(Cite::item(SECTION, "Definition 1.1.0.13", 9)),
        Block::remark(
            r"A definition given by cases is called piecewise: to use it you first decide which case applies. For instance $|5| = 5$, $|-5| = 5$ and $|0| = 0$. Note that $-x$ is not always negative: when $x < 0$ it is positive, which is why $|x|$ is never negative.",
        )
        .cite(Cite::section(SECTION, 10)),
        Block::heading("Hypothesis and conclusion"),
        Block::paragraph(
            r"A statement is a sentence that is either true or false. Most claims we prove have the shape “if $X$, then $Y$”, where $X$ and $Y$ are statements. Then $X$ is the hypothesis (what we are allowed to assume) and $Y$ is the conclusion (what we must show). The habit that unlocks almost every proof: before doing anything else, write out what the hypothesis means and what the conclusion means, by unfolding the definitions involved.",
        )
        .cite(Cite::section(SECTION, 10)),
        Block::remark(
            r"Definitions are written with “if”, as in “$n$ is even if $n = 2k$ for some integer $k$”, but they are read as “if and only if”: an integer is even exactly when such a $k$ exists. This is the standard convention.",
        )
        .our_addition(),
        Block::example(
            Some("Unfolding a claim (our claim; compare Notes §1.1, Example 1.1.0.14 (pp. 10-12))"),
            r"Claim: if $n$ is odd, then $7n + 1$ is even. The hypothesis is “$n$ is odd”; unfolded, $n = 2k + 1$ for some integer $k$. The conclusion is “$7n + 1$ is even”; unfolded, $7n + 1 = 2\ell$ for some integer $\ell$ that we have to produce. Seeing this, the proof almost writes itself: $7n + 1 = 7(2k + 1) + 1 = 14k + 8 = 2(7k + 4)$, so $\ell := 7k + 4$ works.",
        )
        .cite(Cite::item(SECTION, "Example 1.1.0.14", 10)),
        Block::puzzle("unfold-before-proving"),
        Block::example(
            Some("Parsing a false claim (our claim)"),
            r"Claim: if $p$ is prime, then $p + 2$ is prime. We can parse it even though it is false (take $p = 7$: $9 = 3 \cdot 3$). Hypothesis: “$p$ is prime”, which unfolds to $p > 1$ together with the built-in fact that every positive divisor of $p$ is $1$ or $p$. Conclusion: “$p + 2$ is prime”, which unfolds to $p + 2 > 1$ and the statement that every positive divisor $a$ of $p + 2$ is $1$ or $p + 2$. Parsing a claim is a separate skill from proving it, and it tells you what a proof or a counterexample would have to deliver.",
        )
        .cite(Cite::item(SECTION, "Example 1.1.0.14", 11)),
        Block::example(
            Some("Where the built-in hypothesis sits (our claim)"),
            r"Claim: if $n$ is an integer with $1 < n < 25$ and $n$ is divisible by neither $2$ nor $3$, then $n$ is prime. Here “prime” is the conclusion, so its built-in hypothesis becomes part of what we do: we take an arbitrary integer $a > 0$ with $a \mid n$ and must show $a = 1$ or $a = n$. Compare the case of a hypothesis “$p$ is prime”: there the same sentence is something we are given and may use, not something we must prove.",
        )
        .cite(Cite::item(SECTION, "Example 1.1.0.14", 11)),
        Block::example(
            Some("When not to unfold (our claim)"),
            r"Claim: if $x > y > 0$ are real numbers, then $\frac{1}{x} < \frac{1}{y}$. Here we should not unfold $>$ using Definition 1.1.0.4, which is about integers only, nor unfold a fraction into anything. The order of the real numbers and their arithmetic are used as familiar facts. Good judgement about which words to unfold and which to take as known comes with practice.",
        )
        .cite(Cite::item(SECTION, "Example 1.1.0.14", 12)),
    ]
}
