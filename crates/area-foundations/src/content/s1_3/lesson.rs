//! Lesson blocks of Notes §1.3.

use dm_kit::{Block, Cite, ResultKind};

use super::SECTION;
use crate::content::labs::div_explorer::ID as LAB_DIVISION;

pub fn lesson() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"Dividing one integer by another rarely comes out evenly. The Division Algorithm says what we can always do instead: write the dividend as a multiple of the divisor plus a small leftover. Many later proofs about divisibility, greatest common divisors and primes rest on it. The notes state it here and postpone its proof to Chapter 4, where the well-ordering principle is available.",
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
        ),
        Block::example(
            Some("Negative dividends"),
            r"For $m = -7$ and $n = 3$ we get $q = -3$ and $r = 2$, because $-7 = 3 \cdot (-3) + 2$ and $0 \le 2 < 3$. The pair $q = -2$, $r = -1$ also satisfies the equation, but its remainder is negative, so it is not the pair the theorem describes.",
        ),
        Block::pitfall(
            r"Many programming languages and calculators compute $-7 \,\%\, 3$ as $-1$: they round the quotient toward zero. That is not the remainder of the Division Algorithm, which must satisfy $0 \le r < n$.",
        ),
        Block::remark(
            r"The theorem only claims that suitable $q$ and $r$ exist; despite the name, its statement contains no procedure for finding them. (They are in fact unique, which the notes leave as Exercise 1.4.1.2.) Picture the multiples of $n$ as evenly spaced marks on the number line: $m$ lies on a mark or strictly between two neighbouring marks, $n \cdot q$ is the mark at or just left of $m$, and $r$ is the distance from that mark to $m$.",
        )
        .cite(Cite::section(SECTION, 24)),
        Block::lab(LAB_DIVISION),
        Block::practice("remainder"),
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
        Block::example(
            None,
            r"Take $m = 75$ and $n = 30$. The positive common divisors are $1, 3, 5, 15$, so $\gcd(75, 30) = 15$. One choice of coefficients is $s = 1$, $t = -2$: $$15 = 1 \cdot 75 + (-2) \cdot 30.$$ The coefficients are not unique: $s = 3$, $t = -7$ works as well, since $225 - 210 = 15$. Only $d$ is unique.",
        )
        .cite(Cite::item(SECTION, "Example 1.3.0.3", 24)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $p > 1$ be an integer. Then $p$ is prime if and only if for every integer $n$, either $p \mid n$ or $\gcd(p, n) = 1$.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.4", 24)),
        Block::remark(
            r"The notes leave the proof of this proposition as Exercise 1.3.1.1. Note that $n$ ranges over all integers: for $n = 0$ the first alternative holds, because $p \mid 0$.",
        )
        .cite(Cite::item(SECTION, "Exercise 1.3.1.1", 25)),
        Block::heading("Primes dividing products"),
        Block::result(
            ResultKind::Proposition,
            Some("Euclid's lemma"),
            r"Let $m$ and $n$ be integers and let $p$ be a prime. If $p \mid mn$, then $p \mid m$ or $p \mid n$.",
            Some(
                r"Suppose $p \mid mn$. If $p \mid m$ we are done, so assume $p \nmid m$; it remains to show $p \mid n$. By Proposition 1.3.0.4, $\gcd(p, m) = 1$, so Corollary 1.3.0.2 provides integers $s, t$ with $1 = sp + tm$. Multiplying by $n$ gives $n = spn + tmn$. The first summand is a multiple of $p$, and so is the second, since $mn$ is. A common divisor of two integers divides their sum, hence $p \mid n$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.5", 24)),
        Block::remark(
            r"The proof uses a standard move for conclusions of the form “$A$ or $B$”: if $A$ holds there is nothing to do, so we may assume $A$ fails and must then prove $B$. The extra assumption ($p \nmid m$ above) is exactly what makes the argument work.",
        )
        .cite(Cite::section(SECTION, 25)),
        Block::puzzle("euclid-lemma"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $m$ and $n$ be integers with no common prime factor. If $m \mid k$ and $n \mid k$, then $m \cdot n \mid k$.",
            Some(
                r"Write $k = mq$ and $k = nr$ with integers $q, r$. Having no common prime factor means $\gcd(m, n) = 1$, so Corollary 1.3.0.2 gives integers $s, t$ with $1 = sm + tn$. Multiply by $k$ and substitute a different expression for $k$ into each term: $$k = ksm + ktn = (nr)sm + (mq)tn = mn(rs + qt).$$ With $\ell := rs + qt$, which is an integer, $k = mn\ell$, so $mn \mid k$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.3.0.6", 25)),
        Block::pitfall(
            r"The hypothesis matters: $4 \mid 12$ and $6 \mid 12$, but $24 \nmid 12$. Here $4$ and $6$ share the prime factor $2$. Also, the letters $q$ and $r$ in this proof are just names for multipliers, not a quotient and remainder.",
        ),
        Block::puzzle("coprime-product"),
        Block::heading("Practice"),
        Block::practice("valid-pair"),
    ]
}
