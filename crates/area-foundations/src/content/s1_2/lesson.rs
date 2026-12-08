//! Lesson blocks of Notes §1.2.

use dm_kit::{Block, Cite, ResultKind};

use super::SECTION;
use crate::content::labs::abs_triangle;

/// The lesson, in order. Embed labs with `crate::content::labs::embed(ID)`
/// (it yields nothing while the lab is not ready).
pub fn lesson() -> Vec<Block> {
    let mut b = Vec::new();
    b.extend(opening());
    b.extend(method());
    b.extend(first_propositions());
    b.extend(divisibility_and_primes());
    b.extend(squares_and_roots());
    b.extend(iff_proposition());
    b.extend(absolute_value());
    b.extend(pitfalls());
    b.extend(crate::content::labs::embed(abs_triangle::ID));
    b.push(Block::heading("Practice"));
    for id in [
        "transitivity-witness",
        "parity-witness-proof",
        "which-sign-case",
        "triangle-numbers",
    ] {
        b.push(Block::practice(id));
    }
    b
}

fn opening() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"A proof is a chain of reasons that leaves no doubt that a claim is true. Mathematicians sort the claims they prove by their role. A proposition is an ordinary true statement. A theorem is a main result of a section. A lemma is a helper, proved on the way to something bigger. A corollary is a result that follows quickly from one just proved. The labels carry no logic, only emphasis: the proof techniques are the same for all four.",
        )
        .cite(Cite::section(SECTION, 13)),
    ]
}

fn method() -> Vec<Block> {
    vec![
        Block::heading("A layout for proofs"),
        Block::paragraph(
            r"Most claims in this chapter have the form “if (hypothesis) then (conclusion)”. A proof of such a claim can be written in six steps. First, assume the hypothesis. Second, unfold it: replace the words by their definitions. Third, state the goal, which is the conclusion. Fourth, unfold the goal as well, so that you can see exactly what must be produced. Fifth, the body: a chain of correct steps (algebra, earlier results, definitions) that starts from the unfolded hypothesis and ends at the unfolded goal. Sixth, conclude, saying why the goal has been reached.",
        )
        .cite(Cite::section(SECTION, 14)),
        Block::remark(
            r"The end of a proof is often marked with a small box $\square$ (the Halmos box), or with the letters QED, short for the Latin phrase meaning “which was to be shown”. Both only say: the proof is over.",
        )
        .cite(Cite::section(SECTION, 15)),
    ]
}

fn first_propositions() -> Vec<Block> {
    vec![
        Block::heading("Direct proofs with witnesses"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $n$ is an even integer, then $n + 2$ is even.",
            Some(
                r"Step 1, assume the hypothesis: let $n$ be an even integer. Step 2, unfold it: by the definition of even there is an integer $k$ with $n = 2k$. Step 3, the goal: $n + 2$ is even. Step 4, unfold the goal: we must find an integer $\ell$ with $n + 2 = 2\ell$. Step 5, the body: $n + 2 = 2k + 2 = 2(k + 1)$, and $k + 1$ is an integer because a sum of integers is an integer. Step 6, conclude: with $\ell := k + 1$ we have $n + 2 = 2\ell$, so $n + 2$ is even. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.1", 14)),
        Block::paragraph(
            r"The pattern to notice: a hypothesis of the form “$n$ is even” hands us a number $k$ to work with, and a conclusion of the form “$n + 2$ is even” obliges us to build a number $\ell$. The proof is the recipe that turns $k$ into $\ell$.",
        )
        .cite(Cite::section(SECTION, 14)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Every nonzero integer divides itself.",
            Some(
                r"First rewrite the claim in if-then form: if $a$ is an integer and $a \ne 0$, then $a \mid a$. Let $a$ be a nonzero integer. By the definition of divisibility, $a \mid a$ means that $a \ne 0$ (which we assumed) and that $a = a \cdot c$ for some integer $c$. Take $c := 1$: indeed $a = a \cdot 1$. Hence $a \mid a$. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.2", 15)),
        Block::remark(
            r"Rewriting a claim in if-then form is the first thing to do when its hypothesis is hidden in the wording. Here the hypothesis $a \ne 0$ is built into the notation $a \mid a$. A companion fact is that every nonzero $a$ divides $0$, with witness $0$ since $0 = a \cdot 0$ (compare the exercises of Notes §1.2, Exercise 1.2.2.2, p. 21).",
        )
        .cite(Cite::section(SECTION, 15)),
    ]
}

fn divisibility_and_primes() -> Vec<Block> {
    vec![
        Block::heading("Divisibility is transitive"),
        Block::paragraph(
            r"The phrase “there is an integer $k$ such that …” is so common that it has a symbol. The symbol $\exists$ is read “there exists” and is called the existential quantifier: $\exists k \in \mathbb{Z}$ with $b = ak$ says that some integer $k$ satisfies $b = ak$. The next proof introduces two such integers, one from each hypothesis.",
        )
        .cite(Cite::section(SECTION, 16)),
        Block::result(
            ResultKind::Proposition,
            Some("Transitivity of divisibility"),
            r"Let $a$, $b$, $c$ be integers. If $a \mid b$ and $b \mid c$, then $a \mid c$.",
            Some(
                r"Assume $a \mid b$ and $b \mid c$. The notation already tells us $a \ne 0$ and $b \ne 0$. Unfolding, there are integers $k$ and $\ell$ with $b = ak$ and $c = b\ell$. The goal $a \mid c$ means that we must find an integer $m$ with $c = am$. Substitute: $c = b\ell = (ak)\ell = a(k\ell)$. The product $k\ell$ of two integers is an integer (Notes Proposition 4.1.0.6, proved later in the notes). So with $m := k\ell$ we have $c = am$, and $a \mid c$. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.3", 16)),
        Block::puzzle("divisibility-transitive"),
        Block::heading("Contradiction and cases"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $p$ is a prime and $p > 2$, then $p$ is odd.",
            Some(
                r"Let $p$ be prime with $p > 2$. Every integer is even or odd (Notes Proposition 4.1.0.5), so it is enough to show that $p$ is not even. Suppose, for contradiction, that $p$ is even: $p = 2k$ for an integer $k$. Since $p > 0$ we have $k > 0$, and $p = k \cdot 2$ shows $k \mid p$. So $k$ is a positive divisor of the prime $p$, and therefore $k = 1$ or $k = p$. Case $k = 1$: then $p = 2$, contradicting $p > 2$. Case $k = p$: then $p = 2p$, hence $p = 0$ (see the hidden assumptions below), contradicting $p > 1$. Both cases are impossible, so $p$ is not even, and therefore $p$ is odd. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.4", 16)),
        Block::paragraph(
            r"Two techniques appear here, both named. Proof by contradiction: to prove a claim, assume its opposite and derive something impossible; here the opposite of “$p$ is odd” is “$p$ is even” (it returns in Notes §1.6). Proof by cases: when the facts only say “this or that”, treat each possibility separately and check that every one leads to the goal.",
        )
        .cite(Cite::section(SECTION, 17)),
        Block::remark(
            r"The proof leans on facts that were never stated at this point, and a careful reader should list them. (a) Every integer is even or odd (Notes Proposition 4.1.0.5). (b) No integer is both even and odd (Notes Proposition 2.2.0.14); this is why “not even” can be turned into “odd” and back. (c) If $p = 2p$ for an integer $p$, then $p = 0$ (Notes Exercise 1.2.2.1: subtract $p$ from both sides). Also used silently: $k > 0$ because $2k = p > 0$. We cite (a) and (b) from later chapters and do not prove them here.",
        )
        .cite(Cite::section(SECTION, 17)),
        Block::puzzle("prime-above-two-is-odd"),
    ]
}

fn squares_and_roots() -> Vec<Block> {
    vec![
        Block::heading("Squares and roots"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $a$ is an odd integer, then $a^2$ is odd.",
            Some(
                r"Let $a$ be odd, so $a = 2k + 1$ for an integer $k$. We must find an integer $\ell$ with $a^2 = 2\ell + 1$. Compute $a^2 = (2k + 1)^2 = 4k^2 + 4k + 1 = 2(2k^2 + 2k) + 1$. The number $2k^2 + 2k$ is an integer, because sums and products of integers are integers (Notes Corollary 4.1.0.7). With $\ell := 2k^2 + 2k$ we get $a^2 = 2\ell + 1$, so $a^2$ is odd. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.5", 17)),
        Block::puzzle("odd-squared-is-odd"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $a$ and $b$ be real numbers with $0 < a < b$. Then $\sqrt{a} < \sqrt{b}$.",
            Some(
                r"Because $a > 0$, the roots $\sqrt{a}$ and $\sqrt{b}$ are positive, so $\sqrt{b} + \sqrt{a} > 0$. Factor the difference of squares: $b - a = (\sqrt{b} - \sqrt{a})(\sqrt{b} + \sqrt{a})$. The left side is positive by hypothesis. Dividing by the positive number $\sqrt{b} + \sqrt{a}$ gives $\sqrt{b} - \sqrt{a} = \dfrac{b - a}{\sqrt{b} + \sqrt{a}} > 0$, that is, $\sqrt{a} < \sqrt{b}$. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.6", 18)),
        Block::pitfall(
            r"“Take the square root of both sides of $a < b$” is not a proof of $\sqrt{a} < \sqrt{b}$. It uses exactly the fact that has to be shown, namely that taking roots keeps the order. The proof above earns it from the factorisation instead.",
        )
        .cite(Cite::section(SECTION, 18)),
    ]
}

fn iff_proposition() -> Vec<Block> {
    vec![
        Block::heading("If and only if"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"An integer $n$ is odd if and only if $n = 2\ell - 1$ for some integer $\ell$.",
            Some(
                r"An “if and only if” claim is two implications, and each needs its own proof. ($\Rightarrow$) Assume $n$ is odd, so $n = 2k + 1$ for an integer $k$. We need $\ell$ with $n = 2\ell - 1$. Since $n = 2k + 2 - 1 = 2(k + 1) - 1$, the choice $\ell := k + 1$ works. ($\Leftarrow$) Assume $n = 2\ell - 1$ for an integer $\ell$. We need $k$ with $n = 2k + 1$. Since $n = 2\ell - 2 + 1 = 2(\ell - 1) + 1$, the choice $k := \ell - 1$ works. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.0.7", 18)),
        Block::remark(
            r"The direction “$P \Rightarrow Q$” is called the forward direction, and “$Q \Rightarrow P$” the backward direction. Proving only one of them proves only half of the claim.",
        )
        .cite(Cite::section(SECTION, 18)),
    ]
}

fn absolute_value() -> Vec<Block> {
    vec![
        Block::heading("Absolute value"),
        Block::paragraph(
            r"Recall that $|x| = x$ when $x \ge 0$ and $|x| = -x$ when $x < 0$ (Notes §1.1, Definition 1.1.0.13, p. 9), so $|0| = 0$ and $|x| \ge 0$ always. Every proof about $|x|$ splits into the two branches of this definition, which is a proof by cases.",
        )
        .cite(Cite::section(SECTION, 19)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $x$ and $y$ be real numbers. Then $|xy| = |x|\,|y|$.",
            Some(
                r"Split by the signs of $x$ and $y$. Case 1, $x \ge 0$ and $y \ge 0$: then $xy \ge 0$, so $|xy| = xy = |x|\,|y|$. Case 2, $x < 0$ and $y < 0$: then $xy > 0$, so $|xy| = xy$, while $|x|\,|y| = (-x)(-y) = xy$. Case 3, one is non-negative and the other negative. Without loss of generality (see below) say $x \ge 0$ and $y < 0$. Then $|x|\,|y| = x \cdot (-y) = -xy$. For $|xy|$: if $x > 0$ then $xy < 0$, so $|xy| = -xy$; if $x = 0$ then $xy = 0$ and $|xy| = 0 = -xy$. Either way $|xy| = -xy = |x|\,|y|$. The three cases cover all sign patterns, so the claim holds. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.2.1.1", 19)),
        Block::paragraph(
            r"“Without loss of generality” is a shortcut for a case that is identical to another after renaming. The statement $|xy| = |x|\,|y|$ does not change when $x$ and $y$ trade places, so the case $x < 0 \le y$ is the case $x \ge 0 > y$ with the names swapped, and need not be written out again. Use the phrase only when the swap really leaves the whole claim unchanged.",
        )
        .cite(Cite::section(SECTION, 20)),
        Block::result(
            ResultKind::Lemma,
            None,
            r"Let $x$ be a real number. Then $x^2 = |x|^2$.",
            Some(
                r"If $x \ge 0$, then $|x| = x$, so $|x|^2 = x^2$. If $x < 0$, then $|x| = -x$, so $|x|^2 = (-x)^2 = x^2$. In both cases $|x|^2 = x^2$. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Lemma 1.2.1.2", 20)),
        Block::remark(
            r"The notes leave this proof to an exercise (Exercise 1.2.2.17); the two-case argument above is our own version.",
        )
        .cite(Cite::section(SECTION, 20)),
        Block::result(
            ResultKind::Theorem,
            Some("Triangle Inequality"),
            r"Let $x$ and $y$ be real numbers. Then $|x + y| \le |x| + |y|$.",
            Some(
                r"First, $t \le |t|$ for every real $t$ (if $t \ge 0$ they are equal; if $t < 0$ then $t < 0 \le -t = |t|$). With $t = xy$ and Proposition 1.2.1.1, $xy \le |xy| = |x|\,|y|$. Now use Lemma 1.2.1.2 for $x + y$, $x$ and $y$: $$|x + y|^2 = (x + y)^2 = x^2 + 2xy + y^2 \le |x|^2 + 2|x|\,|y| + |y|^2 = (|x| + |y|)^2.$$ Put $A := |x + y|^2$ and $B := (|x| + |y|)^2$, so $0 \le A \le B$. Taking roots keeps the order: if $A < B$ and $A > 0$ this is Proposition 1.2.0.6, if $A = 0$ then $\sqrt{A} = 0 \le \sqrt{B}$, and if $A = B$ the roots agree (the proposition itself is strict, so these two easy cases are handled separately). Finally $\sqrt{t^2} = t$ for $t \ge 0$, and both $|x + y|$ and $|x| + |y|$ are non-negative, so $\sqrt{A} = |x + y|$ and $\sqrt{B} = |x| + |y|$. Hence $|x + y| \le |x| + |y|$. $\square$",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 1.2.1.3", 20)),
        Block::example(
            Some("A strict case (our numbers)"),
            r"For $x = 4$ and $y = -7$: $|x + y| = |-3| = 3$, while $|x| + |y| = 4 + 7 = 11$. The inequality holds, and strictly. For $x = 4$ and $y = 7$ both sides equal $11$.",
        ),
    ]
}

fn pitfalls() -> Vec<Block> {
    vec![
        Block::heading("Traps"),
        Block::pitfall(
            r"When does $|x + y| = |x| + |y|$ hold? Exactly when $xy \ge 0$, that is, when $x$ and $y$ do not have opposite signs. (Squaring both sides turns the question into $xy = |xy|$, which is true exactly when $xy \ge 0$.) The theorem only promises “$\le$”; do not read equality into it.",
        )
        .our_addition(),
        Block::pitfall(
            r"The inequality $|x| < a$ has no solution at all when $a \le 0$, because $|x| \ge 0$. Only for $a > 0$ is it equivalent to $-a < x < a$. Check the sign of $a$ before rewriting.",
        )
        .our_addition(),
        Block::pitfall(
            r"A power such as $0^b$ with $b$ a negative integer would mean dividing by $0$, so it is undefined. This matters if you define $a^b$ for all $a \in \mathbb{N}$ and $b \in \mathbb{Z}$: since $0 \in \mathbb{N}$ in these notes, the case $a = 0$ needs its own treatment.",
        )
        .our_addition(),
    ]
}
