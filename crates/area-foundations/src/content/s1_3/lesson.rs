//! Lesson blocks of Notes §1.3.

use dm_kit::{Block, Cite, ResultKind};

use super::SECTION;
use crate::content::labs::div_explorer::ID as LAB_DIVISION;

pub fn lesson() -> Vec<Block> {
    let mut b = vec![
        Block::paragraph(
            r"Dividing one integer by another rarely comes out evenly. The Division Algorithm says what we can always do instead: write the dividend as a multiple of the divisor plus a small leftover. The notes state it here and prove it in Chapter 4.",
        )
        .cite(Cite::section(SECTION, 23)),
        Block::heading("The theorem"),
        Block::result(
            ResultKind::Theorem,
            Some("Division Algorithm"),
            r"Let $m$ and $n$ be integers with $n > 0$. Then there are integers $q$ and $r$ with $0 \le r < n$ such that $m = n \cdot q + r$.",
            None,
        )
        .cite(Cite::item(SECTION, "Theorem 1.3.0.1", 23)),
        Block::paragraph(
            r"We call $q$ the quotient and $r$ the remainder. Only the divisor is restricted: the dividend $m$ may be zero or negative, and then the quotient $q$ may be negative too. The remainder, however, is never negative.",
        )
        .cite(Cite::section(SECTION, 23)),
        Block::remark(
            r"The theorem only claims that suitable $q$ and $r$ exist; despite the name, its statement contains no procedure for finding them.",
        )
        .cite(Cite::section(SECTION, 24)),
        Block::remark(
            r"The remainder $r$ is in fact unique; the notes leave this as an exercise.",
        )
        .cite(Cite::item("1.4", "Exercise 1.4.1.2", 32)),
        Block::remark(
            r"Picture the multiples of $n$ as evenly spaced marks on the number line: $m$ lies on a mark or strictly between two neighbouring marks, $n \cdot q$ is the mark at or just left of $m$, and $r$ is the distance from that mark to $m$. (This picture is ours.)",
        ),
        Block::example(
            Some("Negative dividends (our example)"),
            r"For $m = -23$ and $n = 5$ we get $q = -5$ and $r = 2$, because $-23 = 5 \cdot (-5) + 2$ and $0 \le 2 < 5$. The pair $q = -4$, $r = -3$ also satisfies the equation, but its remainder is negative, so it is not the pair the theorem describes.",
        ),
        Block::example(
            Some("Two edge cases (our example)"),
            r"For $m = 0$ and any $n > 0$ we get $q = 0$ and $r = 0$, since $0 = n \cdot 0 + 0$. For $n = 1$ the condition $0 \le r < 1$ forces $r = 0$, so $q = m$: for instance $-23 = 1 \cdot (-23) + 0$. In general $r = 0$ exactly when $n \mid m$.",
        ),
        Block::pitfall(
            r"Many programming languages and calculators compute $-23 \,\%\, 5$ as $-3$: they round the quotient toward zero, which gives $-23 = 5 \cdot (-4) + (-3)$. That is not the remainder of the Division Algorithm, which must satisfy $0 \le r < n$; here $r = 2$.",
        ),
        Block::lab(LAB_DIVISION),
        Block::practice("remainder"),
        Block::practice("possible-remainders"),
        Block::practice("valid-pair"),
        Block::practice("quotient-remainder"),
        Block::heading("Greatest common divisors"),
        Block::definition(
            "Divisor (recall)",
            r"For integers $a$ and $b$: if $a = b \cdot k$ for some integer $k$, then $a$ is a multiple of $b$ and $b$ is a divisor of $a$. When moreover $b \ne 0$ we write $b \mid a$, read “$b$ divides $a$”. So $b \mid a$ is only ever written with a non-zero $b$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.5", 7)),
        Block::definition(
            "Greatest common divisor (recall)",
            r"For positive integers $m$ and $n$, $\gcd(m, n)$ is the positive integer $d$ with $d \mid m$ and $d \mid n$ such that every positive $k$ with $k \mid m$ and $k \mid n$ satisfies $k \le d$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.11", 9)),
        Block::result(
            ResultKind::Corollary,
            None,
            r"Let $m$ and $n$ be non-zero integers. Then there is exactly one integer $d$ that is the greatest common divisor of $m$ and $n$. Moreover there are integers $s$ and $t$ with $d = s \cdot m + t \cdot n$.",
            None,
        )
        .cite(Cite::item(SECTION, "Corollary 1.3.0.2", 24)),
        Block::remark(
            r"Two things to notice. First, this corollary fulfils the promise of Remark 1.1.0.12: there is exactly one such $d$, so “the” gcd is well defined. Second, Definition 1.1.0.11 is for positive arguments while the corollary allows any non-zero integers. For a negative argument we therefore read $\gcd(m, n)$ as $\gcd(|m|, |n|)$; this is the convention of the app. Zero arguments are not covered: the notes do not define $\gcd(0, n)$. The notes prove the corollary in Chapter 4 and claim existence of $s, t$ only, not uniqueness.",
        )
        .cite(Cite::item("1.1", "Remark 1.1.0.12", 9)),
        Block::example(
            Some("A gcd with coefficients (our numbers; compare Notes §1.3, Example 1.3.0.3 (p. 24))"),
            r"Take $m = 84$ and $n = 36$. The positive common divisors are $1, 2, 3, 4, 6, 12$, so $\gcd(84, 36) = 12$. One choice of coefficients is $s = 1$, $t = -2$: $$12 = 1 \cdot 84 + (-2) \cdot 36.$$ The coefficients are not unique: $s = 4$, $t = -9$ works as well, since $336 - 324 = 12$. Only $d$ is unique.",
        )
        .cite(Cite::item(SECTION, "Example 1.3.0.3", 24)),
    ];
    // The Bézout lab sits right after Example 1.3.0.3 (only once it is ready).
    b.extend(crate::content::labs::embed(
        crate::content::labs::bezout::ID,
    ));
    b.extend(vec![
        Block::practice("gcd-bezout"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $p > 1$ be an integer. Then $p$ is prime if and only if for every integer $n$, either $p \mid n$ or $\gcd(p, n) = 1$.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.4", 24)),
        Block::remark(
            r"The notes leave the proof of this proposition as Exercise 1.3.1.1; the puzzle below proves the direction “prime implies the alternative” in our own steps. For the converse, suppose $p > 1$ is not prime. Then $p$ has a divisor $a$ with $1 < a < p$, so $p \nmid a$ and $\gcd(p, a) = a \ne 1$: the condition fails for $n = a$. Note that $n$ ranges over all integers: for $n = 0$ the first alternative holds, because $p \mid 0$, so $\gcd(p, 0)$ is never needed. For a negative $n$ we read $\gcd(p, n)$ as $\gcd(p, |n|)$.",
        )
        .cite(Cite::item(SECTION, "Exercise 1.3.1.1", 25)),
        Block::puzzle("gcd-prime-test"),
        Block::heading("Primes dividing products"),
        Block::result(
            ResultKind::Proposition,
            Some("Euclid's lemma"),
            r"Let $m$ and $n$ be integers and let $p$ be a prime. If $p \mid mn$, then $p \mid m$ or $p \mid n$.",
            Some(
                r"Suppose $p \mid mn$. Split on whether $p \mid m$. If it does, the claim holds. Otherwise $p \nmid m$, and it remains to show $p \mid n$. In that case $m \ne 0$ (because $p \mid 0$), and by Proposition 1.3.0.4, $\gcd(p, m) = 1$, so Corollary 1.3.0.2 provides integers $s, t$ with $1 = sp + tm$. Multiplying by $n$ gives $n = spn + tmn$. The first summand is a multiple of $p$: $spn = p \cdot (sn)$, where $sn$ is an integer because integers are closed under products (Proposition 4.1.0.6). The second is too: from $mn = pk$ we get $tmn = p \cdot (tk)$. A common divisor of two integers divides their sum (Exercise 1.2.2.5, p. 21), hence $p \mid n$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.5", 24)),
        Block::pitfall(
            r"Euclid's lemma needs a prime. For the composite number $6$ we have $6 \mid 2 \cdot 3$, yet $6 \nmid 2$ and $6 \nmid 3$. The proof breaks at its first step: $\gcd(6, 2) = 2$, not $1$.",
        ),
        Block::remark(
            r"The proof uses a standard move for conclusions of the form “$A$ or $B$”: to prove a disjunction it suffices to show that whenever $A$ fails, $B$ holds. The extra assumption ($p \nmid m$ above) is exactly what makes the argument work.",
        )
        .cite(Cite::section(SECTION, 24)),
        Block::puzzle("euclid-lemma"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $m$ and $n$ be integers with no common prime factor. If $m \mid k$ and $n \mid k$, then $m \cdot n \mid k$.",
            Some(
                r"Write $k = mq$ and $k = nr$ with integers $q, r$. Having no common prime factor means $\gcd(m, n) = 1$ (a fact used, not proved in the notes), so Corollary 1.3.0.2 gives integers $s, t$ with $1 = sm + tn$. Multiply by $k$ and substitute a different expression for $k$ into each term: $$k = ksm + ktn = (nr)sm + (mq)tn = mn(rs + qt).$$ With $\ell := rs + qt$, which is an integer because integers are closed under sums and products (Corollary 4.1.0.7), $k = mn\ell$, so $mn \mid k$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.6", 25)),
        Block::remark(
            r"Two small points. The divisibility hypotheses $m \mid k$ and $n \mid k$ only make sense for non-zero $m$ and $n$, which is also what Corollary 1.3.0.2 needs. And the letters $q$ and $r$ in this proof are just names for multipliers, not a quotient and remainder.",
        ),
        Block::pitfall(
            r"The hypothesis matters: $4 \mid 12$ and $6 \mid 12$, but $24 \nmid 12$. Here $4$ and $6$ share the prime factor $2$.",
        ),
        Block::puzzle("coprime-product"),
        Block::heading("Two primes and the equation 1 = pm + qn"),
        Block::paragraph(
            r"The last exercise of the section asks, for two primes $p$ and $q$, whether integers $m$ and $n$ with $pm + qn = 1$ always exist, and why. We do not repeat the exercise here; try it with the generator below.",
        )
        .cite(Cite::item(SECTION, "Exercise 1.3.1.2", 26)),
        Block::remark(
            r"If $p = q$, then $pm + qn = p(m + n)$ is a multiple of $p$, so it is never $1$ (a prime is greater than $1$). If $p \ne q$, then $p \nmid q$, so $\gcd(p, q) = 1$ by Proposition 1.3.0.4, and Corollary 1.3.0.2 gives the integers. So the answer depends on whether the two primes are equal.",
        ),
        Block::practice("solvable-one"),
    ]);
    b
}
