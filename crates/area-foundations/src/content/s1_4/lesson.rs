//! Lesson blocks of Notes §1.4.

use dm_kit::{Block, Cite, ResultKind};

use super::SECTION;
use crate::content::labs::{cx_hunter, witness_check};

/// Ids of the practice generators this lesson embeds at its end, in order
/// (plan §2 "§1.4": G-1.4-1 .. G-1.4-4). A generator is embedded only once
/// `practice.rs` provides it under the same id, so the lesson never points at
/// something that does not exist yet.
pub const PRACTICE_IDS: [&str; 4] = [
    "find-counterexample",
    "is-counterexample",
    "one-example",
    "common-multiple",
];

pub fn lesson() -> Vec<Block> {
    let mut b = vec![
        Block::paragraph(
            r"Many statements in mathematics say that something exists: some integer, some real number, some line has a certain property. The cleanest way to prove such a statement is to name a candidate and then check that it has the property. The order matters: the candidate comes first, and the checking comes second. You may find the candidate by any means you like (guessing, scratch work, a computer), but the written proof starts from the candidate.",
        )
        .cite(Cite::section(SECTION, 26)),
        Block::heading("Existence by a named candidate"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Some integer greater than $100$ is composite.",
            Some(
                r"Take $n := 102$. Then $n > 100$. Also $102 = 2 \cdot 51$, so $2$ is a positive divisor of $102$ that is neither $1$ nor $102$; hence $102$ is not prime. Since $102 > 1$ and $102$ is not prime, it is composite.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.4.0.1", 26)),
        Block::remark(
            r"The proof printed in the notes uses a different candidate; any composite number above $100$ does the job. The one thing that does not work is to pick a candidate that fails, such as $101$, which is prime.",
        )
        .cite(Cite::section(SECTION, 26)),
        Block::puzzle("composite-above-100"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $a$ and $b$ be non-negative real numbers. Then there is a real number $C$ with $\sqrt{a} + \sqrt{b} = C\sqrt{a+b}$.",
            Some(
                r"Let $a, b \ge 0$. We distinguish two cases. If $a + b > 0$, then $\sqrt{a+b} > 0$, so we may define $$C := \frac{\sqrt{a} + \sqrt{b}}{\sqrt{a+b}}.$$ Then $C\sqrt{a+b} = \sqrt{a} + \sqrt{b}$ by the definition of $C$. If $a + b = 0$, then $a = b = 0$ because both are non-negative; define $C := 0$. Both sides of the equation are then $0$. In either case a suitable $C$ exists.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.4.0.2", 26)),
        Block::remark(
            r"The notes write the same number in another form, $C = \dfrac{\sqrt{a^2 + ab} + \sqrt{ab + b^2}}{a + b}$ for $a + b > 0$, and treat $a = b = 0$ separately as well. The case split is not optional: when $a = b = 0$ the denominator is $0$, although every real $C$ satisfies the equation.",
        )
        .cite(Cite::section(SECTION, 28)),
        Block::pitfall(
            r"Spot the flaw. A tempting write-up begins with the target equation $\sqrt{a} + \sqrt{b} = C\sqrt{a+b}$, divides both sides by $\sqrt{a+b}$ to get $C = \dfrac{\sqrt{a} + \sqrt{b}}{\sqrt{a+b}}$, and declares $C$ found. Two things are wrong. First, it starts by writing down what is to be proved, as if $C$ already existed. Second, it divides by $\sqrt{a+b}$, which is $0$ when $a = b = 0$. The final formula for $C$ is the same as in the correct proof; what the correct proof changes is the logical order (define $C$ first, then compute) and the extra case.",
        )
        .cite(Cite::section(SECTION, 27)),
        Block::remark(
            r"The division by zero in the second point is the case $a = b = 0$ discussed on the next page.",
        )
        .cite(Cite::section(SECTION, 28)),
        Block::heading("Uniqueness"),
        Block::paragraph(
            r"Sometimes we want more than existence: exactly one object with the property. The symbol $\exists!$ is read “there exists exactly one”. A proof has two parts. Existence: exhibit an object with the property. Uniqueness: take any two objects with the property and show that they are equal.",
        )
        .cite(Cite::section(SECTION, 28)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"There is exactly one positive integer that is both prime and even. (It is $2$.)",
            Some(
                r"Existence: $2 = 2 \cdot 1$ is even, $2 > 1$, and the only positive divisors of $2$ are $1$ and $2$ (a positive divisor of $2$ cannot exceed $2$: a fact used, not proved in the notes), so $2$ is prime. Uniqueness: let $p$ be a positive even prime and suppose $p \ne 2$. Since $p > 1$ and $p \ne 2$, we have $p > 2$, so $p$ is odd by Proposition 1.2.0.4. But no integer is both even and odd (Proposition 2.2.0.14), a contradiction. Hence $p = 2$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.4.0.3", 28)),
        Block::remark(
            r"The word “prime” has to stay in both halves of the claim. Positive even integers are plentiful; it is the even primes that are unique. Proposition 1.2.0.4 (a prime above $2$ is odd) supplies only the uniqueness half: that $2$ itself is an even prime must be checked separately.",
        )
        .cite(Cite::section(SECTION, 28)),
        Block::puzzle("only-even-prime"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"There is exactly one real number $z$ with $\log(z + 2) = 3$. (Here $\log$ is the natural logarithm, as in the notes.)",
            Some(
                r"Existence: let $z_0 := e^3 - 2$. Then $z_0 + 2 = e^3 > 0$, so the logarithm is defined, and $\log(z_0 + 2) = \log(e^3) = 3$. Uniqueness: let $z$ be any real number with $\log(z + 2) = 3$. Then $\log(z + 2) = 3 = \log(z_0 + 2)$. The logarithm is injective on the positive reals, so $z + 2 = z_0 + 2$, that is, $z = z_0$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.4.0.4", 29)),
        Block::remark(
            r"Notice that the proof never “solves for $z$”. It names the value $e^3 - 2$ and checks it. Writing down $\log(z+2) = 3$ and rearranging would assume that a solution $z$ exists, which is exactly what existence claims to establish. Rearranging is a way to find candidates; a proof must still show that the candidate works.",
        )
        .cite(Cite::item(SECTION, "Remark 1.4.0.5", 29)),
        Block::definition(
            "Perpendicular lines",
            r"Two lines $\ell(x) = mx + b$ and $\ell'(x) = m'x + b'$ are perpendicular, written $\ell \perp \ell'$, if $m' \ne 0$ and $m = -\dfrac{1}{m'}$. A line $\ell$ passes through the point $(s, t)$, written $(s, t) \in \ell$, if $\ell(s) = t$.",
        )
        .cite(Cite::item(SECTION, "Definition 1.4.0.6", 30)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $\ell(x) = mx + b$ be a line with $m \ne 0$ and let $(s, t)$ be a point with $(s, t) \notin \ell$. Then there is exactly one line $\ell'$ that passes through $(s, t)$ and satisfies $\ell \perp \ell'$.",
            Some(
                r"Existence: define $\ell'(x) := -\dfrac{1}{m}x + \left(t + \dfrac{s}{m}\right)$. Then $\ell'(s) = -\dfrac{s}{m} + t + \dfrac{s}{m} = t$, so $(s, t) \in \ell'$. Its slope is $m' = -\dfrac{1}{m} \ne 0$, and $-\dfrac{1}{m'} = m$, so $\ell \perp \ell'$. Uniqueness: let $\ell''(x) = m''x + b''$ also pass through $(s, t)$ with $\ell \perp \ell''$. Perpendicularity gives $m = -\dfrac{1}{m''}$, so $m'' = -\dfrac{1}{m}$. From $\ell''(s) = t$ we get $t = -\dfrac{s}{m} + b''$, so $b'' = t + \dfrac{s}{m}$. Slope and intercept of $\ell''$ agree with those of $\ell'$, hence $\ell'' = \ell'$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.4.0.7", 30)),
        Block::remark(
            r"We state the hypothesis $m \ne 0$ because the construction divides by $m$: a horizontal line has no perpendicular partner in the notes' framework, where lines are graphs $y = mx + b$ and vertical lines do not occur. The assumption $(s, t) \notin \ell$ is harmless but the proof never uses it. (The notes omit the hypothesis $m \ne 0$.)",
        )
        .our_addition(),
        Block::heading("Disproving by counterexample"),
        Block::paragraph(
            r"Not every claim you meet is true. For a claim of the form “if $H$, then $K$” (prove or disprove), first test small cases. If you find an object that satisfies $H$ but not $K$, the claim is false; otherwise try to prove it.",
        )
        .cite(Cite::item(SECTION, "Prove or disprove 1.4.0.8", 31)),
        Block::definition(
            "Counterexample",
            r"A counterexample to a claim “if $H$, then $K$” is a specific object that satisfies the hypothesis $H$ and does not satisfy the conclusion $K$.",
        )
        .cite(Cite::item(SECTION, "Prove or disprove 1.4.0.8", 31)),
        Block::example(
            Some("Prove or disprove: if p is prime, then 2^p + 1 is prime"),
            r"The claim is false. For $p = 2$ we get $2^2 + 1 = 5$, which is prime, so $p = 2$ is not a counterexample (and does not prove the claim). For $p = 3$, which is prime, we get $2^3 + 1 = 9 = 3 \cdot 3$, and $9$ is not prime. So $p = 3$ satisfies the hypothesis and violates the conclusion.",
        )
        .cite(Cite::item(SECTION, "Prove or disprove 1.4.0.8", 31)),
        Block::puzzle("two-pow-plus-one"),
        Block::remark(
            r"Existence claims and counterexample claims turn into each other. Proposition 1.4.0.1 says some integer above $100$ is composite; its negation says that no integer above $100$ is composite, and our witness $102$ shows that this negation is false. In the other direction, a counterexample proves an “exists” statement: the counterexample $p = 3$ above proves that there exists a prime $p$ with $2^p + 1$ not prime.",
        )
        .cite(Cite::item(SECTION, "Remark 1.4.0.9", 31)),
        Block::example(
            Some("Two refutations by an existence proof"),
            r"The claim “no integer above $100$ is composite” (Notes §1.4, Prove or disprove 1.4.0.10, p. 31) is false, because the proof of Proposition 1.4.0.1 produces a composite one. Likewise, the claim that for all non-negative reals $a, b$ no real $C$ satisfies $\sqrt{a} + \sqrt{b} = C\sqrt{a+b}$ (Notes §1.4, Prove or disprove 1.4.0.11, p. 32) is false: Proposition 1.4.0.2 gives such a $C$, for instance $a = 1$, $b = 0$, $C = 1$. This second claim is stronger than the plain negation of Proposition 1.4.0.2, which would say only that for some $a, b$ no $C$ exists; but the refutation works for both.",
        )
        .cite(Cite::section(SECTION, 31)),
        Block::example(
            Some("Prove or disprove: if 4 divides n² − 1, then 4 divides n − 1 (our counterexample)"),
            r"This is false for integers $n$. Take $n = 3$: $n^2 - 1 = 8 = 4 \cdot 2$, so the hypothesis holds, but $n - 1 = 2$ is not a multiple of $4$. (The notes use $n = 7$.) Not every example works: $n = 5$ gives $24$ and $4$, both divisible by $4$, so it satisfies the conclusion and is no counterexample; $n = 2$ gives $n^2 - 1 = 3$, which breaks the hypothesis.",
        )
        .cite(Cite::item(SECTION, "Prove or disprove 1.4.0.12", 32)),
        Block::heading("Common mistakes"),
        Block::pitfall(
            r"One example proves an “exists” claim and refutes a “for all” claim. It never proves a “for all” claim: $2^2 + 1$ is prime, yet “for all primes $p$, $2^p + 1$ is prime” is false.",
        ),
        Block::pitfall(
            r"A counterexample must satisfy the hypothesis. A value for which the hypothesis fails (such as $p = 4$ in the $2^p + 1$ claim, since $4$ is not prime) tells you nothing about the claim.",
        ),
        Block::pitfall(
            r"“I searched up to a large bound and found no counterexample” is evidence, not a proof. Only an argument that covers every case proves a “for all” claim.",
        ),
        Block::heading("Exercises"),
        Block::paragraph(
            r"The exercises of this section (1.4.1.1 to 1.4.1.13) mix existence, uniqueness and prove-or-disprove tasks. For a false statement the notes ask you to repair it by changing the hypothesis or the conclusion so that it becomes true. We do not restate them; the lab and the practice questions below use our own claims of the same kinds.",
        )
        .cite(Cite::section(SECTION, 32)),
        Block::remark(
            r"Exercise 1.4.1.2 asks you to prove that the remainder $r$ in the Division Algorithm (Notes §1.3, Theorem 1.3.0.1) is unique.",
        )
        .cite(Cite::item(SECTION, "Exercise 1.4.1.2", 32)),
        Block::remark(
            r"Once $r$ is known to be unique, the quotient $q$ is determined as well: if $m = nq + r = nq' + r$ with $n > 0$, then $n(q - q') = 0$, so $q = q'$.",
        )
        .our_addition(),
        Block::heading("Practice"),
    ];
    b.extend(crate::content::labs::embed(cx_hunter::ID));
    b.extend(crate::content::labs::embed(witness_check::ID));
    let have: Vec<&str> = super::practice::generators().iter().map(|g| g.id).collect();
    for id in PRACTICE_IDS {
        if have.contains(&id) {
            b.push(Block::practice(id));
        }
    }
    b
}
