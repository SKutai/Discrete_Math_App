//! Notes §4.1.1 Application: number theory (pp. 91-93).
//!
//! Conventions (from the notes): 0 is a natural number; `b | a` is written
//! only for `b != 0`; `a ≡ b (mod n)` means `n | (a - b)` with `n > 0`;
//! `gcd(m, n)` is the positive gcd of nonzero integers. Silent corrections
//! (plan section 0): Corollary 4.1.1.4 is proved with the set of *positive*
//! combinations (the notes' set contains 0) and with the missing steps
//! ("common divisor", "greatest", "unique"); Proposition 4.1.1.2 is stated for
//! `n >= 0`; the Division Algorithm here is existence only. All prose is ours.

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::divalg::div_alg;
use crate::engine::numtheory::{euclid_chain, ext_gcd};

pub const SECTION: &str = "4.1.1";
pub const LAB_DIVISION: &str = "division-by-well-ordering";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 4,
        chapter_title: "Induction",
        title: "Application: number theory",
        pages: (91, 93),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_DIVISION,
            title: "Division by well-ordering",
            description: r"Pick an integer $m$ and a positive integer $n$. The lab lists the smallest elements of $S = \{m - nx : x \in \mathbb{Z},\ m - nx \ge 0\}$ with the least one ringed, shows the witness $x = -|m|$ that $S$ is nonempty, and checks $m = nq + r$ and $0 \le r < n$.",
        }],
        puzzles: vec![pb1(), pb2(), pb3(), pb4()],
        practice: vec![
            PracticeGen {
                id: "bwo-remainder",
                title: "Find the remainder",
                generate: gen_remainder,
            },
            PracticeGen {
                id: "bwo-quotient",
                title: "Find the quotient",
                generate: gen_quotient,
            },
            PracticeGen {
                id: "gcd-value",
                title: "Compute a gcd",
                generate: gen_gcd,
            },
            PracticeGen {
                id: "bezout-pair",
                title: "Is it a Bézout pair?",
                generate: gen_bezout,
            },
            PracticeGen {
                id: "digit-test",
                title: "Digit tests for 3 and 11",
                generate: gen_digit_test,
            },
            PracticeGen {
                id: "flaw-gcd-set",
                title: "Spot the flaw: the set of combinations",
                generate: gen_flaw_gcd,
            },
            PracticeGen {
                id: "flaw-division-set",
                title: "Spot the flaw: the set of remainders",
                generate: gen_flaw_division,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::heading("4.1.1 Application: number theory"),
        Block::paragraph(
            r"Well-ordering and induction are the engine behind several basic facts about integers. This section proves a divisibility test, the Division Algorithm and the existence of the greatest common divisor, and only the first of these is an induction proof; the others minimise over a cleverly chosen subset of $\mathbb{N}$. First, three facts we take from earlier sections.",
        )
        .cite(Cite::section(SECTION, 91)),
        Block::definition(
            "Congruence and compatibility (recalled)",
            r"For an integer $n > 0$, $a \equiv b \mod n$ means $n \mid (a - b)$. In particular $a \equiv 0 \mod n$ means $n \mid a$. The relation is reflexive, symmetric and transitive: if $n \mid a - b$ and $n \mid b - c$ then $n \mid (a - b) + (b - c) = a - c$. It is also compatible with sums and products: if $a \equiv b$ and $c \equiv d \mod n$, then $a + c \equiv b + d$ and $ac \equiv bd \mod n$, because $(a + c) - (b + d) = (a - b) + (c - d)$ and $ac - bd = a(c - d) + d(a - b)$ are both multiples of $n$.",
        )
        .cite(Cite::item("3.2", "Example 3.2.0.2", 68)),
        Block::definition(
            "Greatest common divisor (recalled)",
            r"For positive integers $m, n$, $\gcd(m, n)$ is the positive integer $d$ such that $d \mid m$, $d \mid n$, and every positive $k$ with $k \mid m$ and $k \mid n$ satisfies $k \le d$. For nonzero $m, n$ we read $\gcd(m, n)$ as $\gcd(|m|, |n|)$ (our convention, as in Notes §4.1.1, Corollary 4.1.1.4 (p. 93)); it is not defined when $m = 0$ or $n = 0$. To show that some $d$ is the gcd, first show $d \mid m$ and $d \mid n$; then take an arbitrary positive common divisor $k$ and show $k \le d$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.11", 9)),
        Block::result(
            ResultKind::Lemma,
            Some("Powers of ten modulo 3"),
            r"For every integer $n \ge 0$, $10^n \equiv 1 \mod 3$.",
            Some(
                r"Induction on $n$, starting at $0$. Base case: $10^0 = 1 \equiv 1 \mod 3$. Hypothesis: assume that for some $k \ge 0$, $10^k \equiv 1 \mod 3$. Goal: $10^{k+1} \equiv 1 \mod 3$. Multiply both sides of the hypothesis by $10$ (compatibility with products): $$10^{k+1} \equiv 1 \cdot 10 = 10 \mod 3 \quad \text{(IH)}.$$ Since $3 \mid 10 - 1 = 9$, we have $10 \equiv 1 \mod 3$, so by transitivity $10^{k+1} \equiv 1 \mod 3$. By induction the lemma holds for every $n \ge 0$.",
            ),
        )
        .cite(Cite::item(SECTION, "Lemma 4.1.1.1", 91)),
        Block::puzzle("lemma-ten-power"),
        Block::result(
            ResultKind::Proposition,
            Some("The divisibility-by-3 test"),
            r"Let $n \ge 0$ be an integer with decimal digits $a_k, \ldots, a_0$, that is, $n = a_k 10^k + a_{k-1} 10^{k-1} + \cdots + a_1 \cdot 10 + a_0$ with each $a_i \in \{0, \ldots, 9\}$. Then $3 \mid n$ if and only if $3 \mid a_k + \cdots + a_1 + a_0$.",
            Some(
                r"No new induction is needed; it is hidden in the Lemma. By the Lemma, $10^i \equiv 1 \mod 3$ for every $i \ge 0$, so $a_i 10^i \equiv a_i \mod 3$, and adding these $k + 1$ congruences gives $n \equiv a_k + \cdots + a_0 \mod 3$. Therefore $3 \mid n$ exactly when $n \equiv 0 \mod 3$, exactly when $a_k + \cdots + a_0 \equiv 0 \mod 3$, exactly when $3$ divides the digit sum.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 4.1.1.2", 92)),
        Block::example(
            Some("Using the test"),
            r"The number $4731$ has digit sum $4 + 7 + 3 + 1 = 15$, a multiple of $3$, so $3 \mid 4731$; indeed $4731 = 3 \cdot 1577$. The number $4732$ has digit sum $16$, so $3 \nmid 4732$. For a negative integer apply the test to $|n|$, since $3 \mid n$ exactly when $3 \mid -n$.",
        ),
        Block::puzzle("digit-sum-test"),
        Block::result(
            ResultKind::Theorem,
            Some("Division Algorithm (existence)"),
            r"Let $m, n$ be integers with $n > 0$. Then there are integers $q, r$ with $0 \le r < n$ and $m = nq + r$.",
            Some(
                r"Among the numbers $m - nx \ge 0$ we take the smallest. Let $S = \{m - nx : x \in \mathbb{Z},\ m - nx \ge 0\}$, so $S \subseteq \mathbb{N}$. The set $S$ is nonempty: for $x = -|m|$ we get $m + n|m| \ge m + |m| \ge 0$, using $n \ge 1$. By well-ordering $S$ has a least element $r \ge 0$, and $r = m - nq$ for some integer $q$, that is, $m = nq + r$. Suppose $r \ge n$. Then $r - n = m - n(q + 1) \ge 0$, so $r - n \in S$; but $r - n < r$ because $n > 0$, contradicting that $r$ is least. Hence $0 \le r < n$.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 4.1.1.3", 92)),
        Block::remark(
            r"This is existence only; uniqueness of $q$ and $r$ is not claimed here. Example: for $m = -17$ and $n = 5$ the set is $S = \{3, 8, 13, \ldots\}$ (from $x = -4, -5, -6, \ldots$), its least element is $r = 3$ with $q = -4$, and indeed $-17 = 5 \cdot (-4) + 3$. The quotient is $-4$, not $-3$, because the remainder must be nonnegative.",
        )
        .cite(Cite::section(SECTION, 92)),
        Block::lab(LAB_DIVISION),
        Block::puzzle("division-by-wo"),
        Block::practice("bwo-remainder"),
        Block::practice("bwo-quotient"),
        Block::result(
            ResultKind::Corollary,
            Some("The gcd exists, is unique, and is a combination"),
            r"Let $m, n$ be nonzero integers. Then there is exactly one integer $d$ that is the greatest common divisor of $m$ and $n$, and there are integers $s, t$ with $d = sm + tn$.",
            Some(
                r"Let $S = \{xm + yn : x, y \in \mathbb{Z},\ xm + yn > 0\}$, a subset of $\mathbb{N}$. (We use positive values only: allowing $0$ would put $0$ itself in the set, taking $x = y = 0$.) First, $S \ne \varnothing$: $m \cdot m + n \cdot n = m^2 + n^2 > 0$ because $m \ne 0$. By well-ordering $S$ has a least element $d = sm + tn$, and $d > 0$. Next, $d \mid m$: by the Division Algorithm write $m = qd + r$ with $0 \le r < d$. Then $r = m - q(sm + tn) = (1 - qs)m + (-qt)n$ is again a combination, so if $r > 0$ then $r \in S$ and $r < d$, contradicting minimality. So $r = 0$ and $d \mid m$; the same argument gives $d \mid n$. Next, $d$ is greatest: let $k > 0$ divide both, say $m = ka$ and $n = kb$. Then $d = sm + tn = k(sa + tb)$, and since $d > 0$ the integer $sa + tb$ is at least $1$, so $k \le d$. Thus $d$ is a gcd. Finally, uniqueness: if $d'$ is also a gcd, then $d' \le d$ because $d'$ is a positive common divisor, and $d \le d'$ likewise, so $d = d'$.",
            ),
        )
        .cite(Cite::item(SECTION, "Corollary 4.1.1.4", 93)),
        Block::example(
            Some("A gcd as a smallest positive combination"),
            r"Take $m = 12$ and $n = -18$. The combinations $12 \cdot 1 + (-18) \cdot 1 = -6$ and $12 \cdot 2 + (-18) \cdot 2 = -12$ are not positive, so they are not in $S$; but $12 \cdot (-1) + (-18) \cdot (-1) = 6$ is, and the least positive value is $6 = \gcd(12, -18)$ with $s = t = -1$. The pair $(s, t)$ is not unique: $12 \cdot 2 + (-18) \cdot 1 = 6$ as well. And a combination such as $12 \cdot 1 + (-18) \cdot 0 = 12$ is a multiple of the gcd without being the gcd.",
        ),
        Block::puzzle("gcd-bezout"),
        Block::practice("gcd-value"),
        Block::practice("bezout-pair"),
        Block::practice("digit-test"),
        Block::pitfall(
            r"A proof that minimises over a set must make sure the set lives in $\mathbb{N}$ (or is bounded below by a fixed integer) and does not contain a useless element. Both errors below are easy to make; find the broken step.",
        ),
        Block::practice("flaw-gcd-set"),
        Block::practice("flaw-division-set"),
        Block::example(
            Some("The same pattern modulo 9 and in base 8"),
            r"The proof of the Lemma works for any modulus, and in any base, once you know what the base is congruent to. For every $k \ge 0$, $10^k \equiv 1 \mod 9$: the base case is $10^0 = 1$, and the step is $10^{k+1} \equiv 1 \cdot 10 \mod 9$ by (IH) with $10 \equiv 1 \mod 9$ because $9 \mid 9$. So $9 \mid n$ exactly when $9$ divides the digit sum. Your turn, in base $8$: show $8^k \equiv 1 \mod 7$ for every $k \ge 0$ (hint: what is $8$ congruent to modulo $7$?), and deduce that a number written in base $8$ is congruent modulo $7$ to the sum of its octal digits, so $7 \mid n$ exactly when $7$ divides that digit sum. Check: the number $3645$ in base $8$ is $3 \cdot 512 + 6 \cdot 64 + 4 \cdot 8 + 5 = 1957$, its digit sum is $3 + 6 + 4 + 5 = 18$, and $1957 \equiv 4 \equiv 18 \mod 7$ (indeed $1957 = 7 \cdot 279 + 4$ and $18 = 7 \cdot 2 + 4$). The notes' own exercises of this kind work in base $10$ with the modulus $11$.",
        )
        .cite(Cite::item("4.1.2", "Exercises 4.1.2.32–33", 96)),
    ]
}

fn step(id: &'static str, text: &'static str, after: &'static [&'static str]) -> Step {
    Step { id, text, after }
}

fn distractor(id: &'static str, text: &'static str, why: &'static str) -> Distractor {
    Distractor { id, text, why }
}

fn pb1() -> Puzzle {
    Puzzle {
        id: "lemma-ten-power",
        title: "Powers of ten are 1 modulo 3",
        claim: r"For every integer $n \ge 0$, $10^n \equiv 1 \mod 3$.",
        cite: Some(Cite::item(SECTION, "Lemma 4.1.1.1", 91)),
        steps: vec![
            step("s1", r"We use induction on $n$, starting at $n = 0$.", &[]),
            step("s2", r"Base case: $10^0 = 1 \equiv 1 \mod 3$.", &["s1"]),
            step(
                "s3",
                r"Hypothesis: assume that for some $k \ge 0$, $10^k \equiv 1 \mod 3$.",
                &["s1"],
            ),
            step(
                "s4",
                r"Multiplying this congruence by $10$ gives $10^{k+1} \equiv 10 \mod 3$ (IH).",
                &["s3"],
            ),
            step(
                "s5",
                r"Since $3 \mid 9 = 10 - 1$, we have $10 \equiv 1 \mod 3$, so $10^{k+1} \equiv 1 \mod 3$.",
                &["s4"],
            ),
            step(
                "s6",
                r"Hence $10^n \equiv 1 \mod 3$ for every $n \ge 0$ by induction.",
                &["s2", "s5"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Since $10 \equiv 0 \mod 3$, we get $10^{k+1} \equiv 0 \mod 3$.",
                r"$10 - 1 = 9$ is a multiple of $3$, but $10$ itself is not, so $10 \equiv 1$, not $0$.",
            ),
            distractor(
                "d2",
                r"Assume that for every $k \ge 0$, $10^k \equiv 1 \mod 3$.",
                r"The hypothesis is about one value $k$; assuming it for every $k$ assumes the very statement to be proved.",
            ),
        ],
    }
}

fn pb2() -> Puzzle {
    Puzzle {
        id: "division-by-wo",
        title: "Division Algorithm by well-ordering",
        claim: r"For integers $m$ and $n > 0$ there are integers $q, r$ with $0 \le r < n$ and $m = nq + r$.",
        cite: Some(Cite::item(SECTION, "Theorem 4.1.1.3", 92)),
        steps: vec![
            step(
                "s1",
                r"Let $S = \{m - nx : x \in \mathbb{Z},\ m - nx \ge 0\}$.",
                &[],
            ),
            step(
                "s2",
                r"Every element of $S$ is at least $0$, so $S \subseteq \mathbb{N}$.",
                &["s1"],
            ),
            step(
                "s3",
                r"Taking $x = -|m|$ gives $m + n|m| \ge m + |m| \ge 0$ (as $n \ge 1$), so $S \ne \varnothing$.",
                &["s1"],
            ),
            step(
                "s4",
                r"By well-ordering, $S$ has a least element $r = m - nq$; thus $m = nq + r$ and $r \ge 0$.",
                &["s2", "s3"],
            ),
            step("s5", r"Suppose for contradiction that $r \ge n$.", &["s4"]),
            step(
                "s6",
                r"Then $r - n = m - n(q + 1) \ge 0$, so $r - n \in S$.",
                &["s5"],
            ),
            step(
                "s7",
                r"But $r - n < r$ contradicts that $r$ is least, so $r < n$.",
                &["s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"$S$ is nonempty because $m \in S$.",
                r"$m = m - n \cdot 0$ lies in $S$ only when $m \ge 0$; for $m = -7$, $n = 3$ it does not.",
            ),
            distractor(
                "d2",
                r"$S$ is nonempty because it contains $0$.",
                r"$0 \in S$ only if $m = nx$ for some integer $x$, which fails in general (try $m = 7$, $n = 3$). The witness $x = -|m|$ works for every $m$.",
            ),
        ],
    }
}

fn pb3() -> Puzzle {
    Puzzle {
        id: "gcd-bezout",
        title: "The gcd is a smallest positive combination",
        claim: r"For nonzero integers $m, n$ there is a unique gcd $d$, and $d = sm + tn$ for some integers $s, t$.",
        cite: Some(Cite::item(SECTION, "Corollary 4.1.1.4", 93)),
        steps: vec![
            step(
                "s1",
                r"Let $S = \{xm + yn : x, y \in \mathbb{Z},\ xm + yn > 0\}$.",
                &[],
            ),
            step(
                "s2",
                r"Since $m^2 + n^2 = m \cdot m + n \cdot n > 0$, we have $S \ne \varnothing$.",
                &["s1"],
            ),
            step(
                "s3",
                r"By well-ordering, $S$ has a least element $d = sm + tn$.",
                &["s2"],
            ),
            step(
                "s4",
                r"Divide: $m = qd + r$ with $0 \le r < d$, so $r = (1 - qs)m + (-qt)n$.",
                &["s3"],
            ),
            step(
                "s5",
                r"If $r > 0$, then $r \in S$ and $r < d$, which is impossible; so $r = 0$ and $d \mid m$. Likewise $d \mid n$.",
                &["s4"],
            ),
            step(
                "s6",
                r"If $k > 0$ divides $m$ and $n$, then $k$ divides $sm + tn = d$, so $k \le d$.",
                &["s3"],
            ),
            step(
                "s7",
                r"So $d$ is a gcd, and since two gcds are each at most the other, it is unique.",
                &["s5", "s6"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Let $S = \{xm + yn : x, y \in \mathbb{Z},\ xm + yn \ge 0\}$ and take its least element $d$.",
                r"With $\ge 0$ the set contains $0$ (take $x = y = 0$), so its least element is $0$, which is not a gcd.",
            ),
            distractor(
                "d2",
                r"$d$ divides $m$ because $d \le |m|$.",
                r"Being smaller than $|m|$ says nothing about dividing it; $d \mid m$ comes from the remainder argument.",
            ),
        ],
    }
}

fn pb4() -> Puzzle {
    Puzzle {
        id: "digit-sum-test",
        title: "The digit-sum test for 3",
        claim: r"If $n = a_k 10^k + \cdots + a_1 \cdot 10 + a_0$ with decimal digits $a_i$ and $n \ge 0$, then $3 \mid n$ if and only if $3 \mid a_0 + a_1 + \cdots + a_k$.",
        cite: Some(Cite::item(SECTION, "Proposition 4.1.1.2", 92)),
        steps: vec![
            step("s1", r"$3 \mid n$ if and only if $n \equiv 0 \mod 3$.", &[]),
            step(
                "s2",
                r"Write $n = a_k 10^k + \cdots + a_1 \cdot 10 + a_0$.",
                &[],
            ),
            step(
                "s3",
                r"By the Lemma, $10^i \equiv 1 \mod 3$, so $a_i 10^i \equiv a_i \mod 3$ for each $i$.",
                &["s2"],
            ),
            step(
                "s4",
                r"Adding these congruences gives $n \equiv a_k + \cdots + a_0 \mod 3$.",
                &["s3"],
            ),
            step(
                "s5",
                r"So $n \equiv 0 \mod 3$ if and only if $3$ divides the digit sum.",
                &["s1", "s4"],
            ),
        ],
        distractors: vec![
            distractor(
                "d1",
                r"Each $10^i \equiv 0 \mod 3$, so $n \equiv 0$ always.",
                r"No power of $10$ is divisible by $3$; the Lemma says $10^i \equiv 1$.",
            ),
            distractor(
                "d2",
                r"Apply the Lemma to the digits: $a_i \equiv 1 \mod 3$ for every digit $a_i$.",
                r"The Lemma is about powers of ten, not digits; the digits are arbitrary. Replacing $10^i$ by $1$ leaves the digit sum.",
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

/// `m` in -200..=200 and `n` in 2..=13 from the seed.
fn pick_mn(seed: u64) -> (i128, i128) {
    let mut rng = Rng::new(seed);
    let m = i128::from(rng.range(-200, 200));
    let n = i128::from(rng.range(2, 13));
    (m, n)
}

fn division_explanation(m: i128, n: i128, q: i128, r: i128) -> String {
    let mut s = format!(
        r"Here $q = \lfloor {m}/{n} \rfloor = {q}$, so $r = {m} - {n} \cdot {} = {r}$. Check: ${n} \cdot {} + {r} = {m}$ and $0 \le {r} < {n}$.",
        par(q),
        par(q)
    );
    if m < 0 {
        s.push_str(" For negative $m$ the quotient rounds down (towards $-\\infty$), not towards $0$; otherwise the remainder would be negative.");
    }
    s
}

fn gen_remainder(seed: u64) -> Question {
    let (m, n) = pick_mn(seed);
    let (q, r) = div_alg(m, n).unwrap_or((0, 0));
    Question {
        prompt: format!(
            r"Write $m = nq + r$ with $0 \le r < n$, where $m = {m}$ and $n = {n}$. Find $r$."
        ),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(r).unwrap_or(0),
        },
        explanation: division_explanation(m, n, q, r),
    }
}

fn gen_quotient(seed: u64) -> Question {
    let (m, n) = pick_mn(seed.wrapping_add(1000));
    let (q, r) = div_alg(m, n).unwrap_or((0, 0));
    Question {
        prompt: format!(
            r"Write $m = nq + r$ with $0 \le r < n$, where $m = {m}$ and $n = {n}$. Find $q$."
        ),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(q).unwrap_or(0),
        },
        explanation: division_explanation(m, n, q, r),
    }
}

/// Nonzero `m = g u`, `n = g v` with `gcd(|u|, |v|) = 1`, `|m|, |n| <= 300`;
/// returns `(m, n)`.
fn pick_gcd_pair(rng: &mut Rng) -> (i128, i128) {
    let g = rng.range(1, 30);
    let bound = 300 / g;
    for _ in 0..200 {
        let u = rng.range(1, bound);
        let v = rng.range(1, bound);
        if let Ok((1, _, _)) = ext_gcd(i128::from(u), i128::from(v)) {
            let su = if rng.coin() { 1 } else { -1 };
            let sv = if rng.coin() { 1 } else { -1 };
            return (i128::from(g * u * su), i128::from(g * v * sv));
        }
    }
    (i128::from(g), -i128::from(g))
}

fn gen_gcd(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let (m, n) = pick_gcd_pair(&mut rng);
    let (d, s, t) = ext_gcd(m, n).unwrap_or((1, 0, 0));
    let chain = euclid_chain(m, n).unwrap_or_default();
    let steps: Vec<String> = chain
        .iter()
        .map(|c| format!("${} = {} \\cdot {} + {}$", c.a, c.b, c.q, c.r))
        .collect();
    Question {
        prompt: format!(r"Find $\gcd({m}, {n})$."),
        kind: QuestionKind::Numeric {
            answer: i64::try_from(d).unwrap_or(1),
        },
        explanation: format!(
            "Work with $|m|$ and $|n|$, since the gcd ignores signs. Euclid's algorithm gives {}; the divisor in the last line, which divides exactly, is ${d}$. Working backwards gives ${d} = {} \\cdot {} + {} \\cdot {}$.",
            steps.join(", "),
            par(s),
            par(m),
            par(t),
            par(n)
        ),
    }
}

fn gen_bezout(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let (m, n) = pick_gcd_pair(&mut rng);
    let (d, s0, t0) = ext_gcd(m, n).unwrap_or((1, 0, 0));
    let (s, t) = if rng.coin() {
        // A valid pair: shift along the general solution.
        let j = i128::from(rng.range(-3, 3));
        (s0 + j * (n / d), t0 - j * (m / d))
    } else {
        match rng.index(3) {
            0 => (s0 + if rng.coin() { 1 } else { -1 }, t0),
            1 => (s0, t0 + if rng.coin() { 1 } else { -1 }),
            _ => {
                let c = i128::from(rng.range(2, 3));
                (c * s0, c * t0)
            }
        }
    };
    let value = s * m + t * n;
    let holds = value == d;
    let explanation = if holds {
        format!(
            r"Compute ${} \cdot {} + {} \cdot {} = {value}$, and $\gcd({m}, {n}) = {d}$. They agree, so this is a Bézout pair (pairs are not unique: shifting $s$ by a multiple of $n/d$ and $t$ by the opposite multiple of $m/d$ gives another).",
            par(s),
            par(m),
            par(t),
            par(n)
        )
    } else {
        let extra = if value % d == 0 {
            " A combination can equal a multiple of the gcd without being the gcd."
        } else {
            ""
        };
        format!(
            r"Compute ${} \cdot {} + {} \cdot {} = {value}$, but $\gcd({m}, {n}) = {d}$. They differ, so this is not a Bézout pair.{extra}",
            par(s),
            par(m),
            par(t),
            par(n)
        )
    };
    Question {
        prompt: format!(
            r"Decide whether this is true or false: ${} \cdot {} + {} \cdot {}$ equals $\gcd({m}, {n})$.",
            par(s),
            par(m),
            par(t),
            par(n)
        ),
        kind: QuestionKind::TrueFalse { answer: holds },
        explanation,
    }
}

fn digits_of(mut n: u64) -> Vec<u64> {
    let mut v = Vec::new();
    if n == 0 {
        v.push(0);
    }
    while n > 0 {
        v.push(n % 10);
        n /= 10;
    }
    v.reverse();
    v
}

/// `(N, p)` with `N` having 5 to 12 digits; about half are multiples of `p`.
fn digit_test_instance(seed: u64) -> (u64, u64, bool) {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let p: u64 = if rng.coin() { 3 } else { 11 };
    let len = u32::try_from(rng.range(5, 12)).unwrap_or(5);
    let lo = 10u64.pow(len - 1);
    let hi = 10u64.pow(len) - 1;
    let base = lo.div_ceil(p) * p;
    let count = (hi - base) / p + 1;
    let idx = u64::try_from(rng.index(usize::try_from(count).unwrap_or(1))).unwrap_or(0);
    let multiple = base + p * idx;
    if rng.coin() {
        (multiple, p, true)
    } else {
        let off = u64::try_from(rng.range(1, i64::try_from(p).unwrap_or(3) - 1)).unwrap_or(1);
        let n = if multiple + off <= hi {
            multiple + off
        } else {
            multiple - off
        };
        (n, p, false)
    }
}

fn gen_digit_test(seed: u64) -> Question {
    let (n, p, divides) = digit_test_instance(seed);
    let digits = digits_of(n);
    let explanation = if p == 3 {
        let sum: u64 = digits.iter().sum();
        let terms: Vec<String> = digits.iter().map(u64::to_string).collect();
        let verdict = if sum.is_multiple_of(3) {
            format!(r"$3 \mid {sum}$")
        } else {
            format!(r"$3 \nmid {sum}$")
        };
        format!(
            r"The digit sum is ${} = {sum}$, and {verdict}, so by the digit-sum test $3 {} {n}$.",
            terms.join(" + "),
            if divides { r"\mid" } else { r"\nmid" }
        )
    } else {
        let mut alt: i64 = 0;
        let mut expr = String::new();
        for (i, d) in digits.iter().rev().enumerate() {
            let d = i64::try_from(*d).unwrap_or(0);
            if i == 0 {
                expr.push_str(&d.to_string());
                alt += d;
            } else if i % 2 == 1 {
                expr.push_str(&format!(" - {d}"));
                alt -= d;
            } else {
                expr.push_str(&format!(" + {d}"));
                alt += d;
            }
        }
        let verdict = if alt % 11 == 0 {
            format!(r"$11 \mid {alt}$")
        } else {
            format!(r"$11 \nmid {alt}$")
        };
        format!(
            r"Number the digits from the right: the alternating sum is ${expr} = {alt}$, and {verdict}, so by the test for $11$ (because $10^i \equiv (-1)^i \mod {{11}}$) we get $11 {} {n}$.",
            if divides { r"\mid" } else { r"\nmid" }
        )
    };
    Question {
        prompt: format!(r"Decide whether this is true or false: ${p} \mid {n}$."),
        kind: QuestionKind::TrueFalse { answer: divides },
        explanation,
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
            "The following argument is meant to prove: {claim} It contains one broken step. Which one?"
        ),
        kind: QuestionKind::MultipleChoice {
            options,
            correct: broken,
        },
        explanation: explanation.to_string(),
    }
}

fn gen_flaw_gcd(_seed: u64) -> Question {
    flaw_question(
        r"for nonzero integers $m, n$, the gcd of $m$ and $n$ is a combination $sm + tn$ with integers $s, t$.",
        &[
            r"Let $S = \{xm + yn : x, y \in \mathbb{Z},\ xm + yn \ge 0\}$.",
            r"$S \ne \varnothing$ because $m^2 + n^2 \in S$, and $S \subseteq \mathbb{N}$.",
            r"By well-ordering, $S$ has a least element $d = sm + tn$.",
            r"Dividing $m$ by $d$ gives $m = qd + r$ with $0 \le r < d$, and $r = (1 - qs)m + (-qt)n$ is a combination.",
            r"By minimality of $d$, $r = 0$, so $d \mid m$; likewise $d \mid n$, and every common divisor of $m$ and $n$ divides $d$. So $d$ is the gcd.",
        ],
        0,
        r"Step 1 is broken. The set contains $0$ (take $x = y = 0$), so its least element is $d = 0$, and $0$ is not the gcd; step 4 would even divide by $d = 0$. The fix is to use only positive combinations ($> 0$), so that $d > 0$ and “$r > 0$ would be a smaller element” is a real contradiction.",
    )
}

fn gen_flaw_division(_seed: u64) -> Question {
    flaw_question(
        r"for integers $m$ and $n > 0$ there are integers $q, r$ with $0 \le r < n$ and $m = nq + r$.",
        &[
            r"Fix $m$ and $n > 0$ and let $S = \{m - nx : x \in \mathbb{Z}\}$.",
            r"$S \ne \varnothing$ since $m = m - n \cdot 0 \in S$.",
            r"By well-ordering, $S$ has a least element $r = m - nq$, a natural number, so $r \ge 0$ and $m = nq + r$.",
            r"If $r \ge n$, then $r - n = m - n(q + 1) \in S$ is smaller than $r$, a contradiction; so $r < n$.",
            r"Hence $0 \le r < n$ and $m = nq + r$.",
        ],
        2,
        r"Step 3 is broken. $S$ is not a subset of $\mathbb{N}$: letting $x$ grow, $m - nx$ takes arbitrarily negative values, so $S$ has no least element and well-ordering does not apply. Step 3 is also where $r \ge 0$ slipped in; steps 4 and 5 only use what step 3 claimed. The correct proof keeps only the values $m - nx \ge 0$ (and then needs a witness such as $x = -|m|$ for nonemptiness, since $m \in S$ only when $m \ge 0$).",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::BlockKind;
    use std::collections::BTreeSet;

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
        assert_eq!(s.pages, (91, 93));
        assert_eq!(s.routes().len(), 4);
    }

    #[test]
    fn every_embed_is_in_the_lesson_and_cited() {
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
        let p = pb1();
        assert!(p.check(&["s1", "s3", "s4", "s5", "s2", "s6"]).solved);
        assert!(!p.check(&["s1", "s2", "s3", "s5", "s4", "s6"]).solved);
        assert!(!p.check(&["s1", "s2", "s3", "s4", "s5", "s6", "d1"]).solved);
        let q = pb2();
        assert!(q.check(&["s1", "s3", "s2", "s4", "s5", "s6", "s7"]).solved);
        assert!(!q.check(&["s1", "s2", "s4", "s3", "s5", "s6", "s7"]).solved);
        assert!(!q.check(&["s1", "s2", "d1", "s4", "s5", "s6", "s7"]).solved);
        let r = pb3();
        assert!(r.check(&["s1", "s2", "s3", "s6", "s4", "s5", "s7"]).solved);
        assert!(!r.check(&["s1", "s2", "s3", "s4", "s7", "s5", "s6"]).solved);
        let t = pb4();
        assert!(t.check(&["s2", "s3", "s4", "s1", "s5"]).solved);
        assert!(t.check(&["s1", "s2", "s3", "s4", "s5"]).solved);
        assert!(!t.check(&["s1", "s2", "s4", "s3", "s5"]).solved);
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

    #[test]
    fn division_answers_are_right() {
        for seed in 0..300 {
            let (m, n) = pick_mn(seed);
            let (q, r) = div_alg(m, n).unwrap();
            assert_eq!(m, n * q + r);
            assert!((0..n).contains(&r));
            assert!((2..=13).contains(&n));
        }
    }

    #[test]
    fn gcd_pairs_are_nonzero_and_bounded() {
        for seed in 0..500 {
            let mut rng = Rng::new(seed);
            let (m, n) = pick_gcd_pair(&mut rng);
            assert!(
                m != 0 && n != 0 && m.abs() <= 300 && n.abs() <= 300,
                "{m} {n}"
            );
            let (d, s, t) = ext_gcd(m, n).unwrap();
            assert_eq!(s * m + t * n, d);
        }
    }

    #[test]
    fn bezout_items_mix_yes_and_no() {
        let answers: Vec<bool> = (0..60)
            .map(|s| match gen_bezout(s).kind {
                QuestionKind::TrueFalse { answer } => answer,
                _ => unreachable!(),
            })
            .collect();
        let yes = answers.iter().filter(|a| **a).count();
        assert!(yes > 10 && yes < 50, "{yes}");
    }

    #[test]
    fn digit_tests_are_correct_and_balanced() {
        let mut yes = 0;
        for seed in 0..400 {
            let (n, p, divides) = digit_test_instance(seed);
            assert_eq!(n % p == 0, divides, "{n} {p}");
            assert!((10_000..1_000_000_000_000).contains(&n));
            // the tests themselves
            let digits = digits_of(n);
            let sum: i64 = digits.iter().map(|d| *d as i64).sum();
            let alt: i64 = digits
                .iter()
                .rev()
                .enumerate()
                .map(|(i, d)| if i % 2 == 0 { *d as i64 } else { -(*d as i64) })
                .sum();
            if p == 3 {
                assert_eq!(sum % 3 == 0, divides);
            } else {
                assert_eq!(alt % 11 == 0, divides);
            }
            if divides {
                yes += 1;
            }
        }
        assert!(yes > 100 && yes < 300, "{yes}");
    }

    #[test]
    fn flaw_answers_point_at_the_broken_step() {
        let q = gen_flaw_gcd(0);
        assert!(matches!(
            q.kind,
            QuestionKind::MultipleChoice { correct: 0, .. }
        ));
        let q = gen_flaw_division(0);
        assert!(matches!(
            q.kind,
            QuestionKind::MultipleChoice { correct: 2, .. }
        ));
    }
}
