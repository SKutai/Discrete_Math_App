//! Notes §3.2 Equivalence Relations (pp. 68-76).
//!
//! Conventions (from the notes): an equivalence relation is reflexive, symmetric and transitive
//! (Definition 3.2.0.1); `a ≡ b mod n` for an integer `n > 0` means `c·n = a − b` for some integer
//! `c` (Example 3.2.0.2; `n = 1` is legal, `n ≤ 0` is not); `[a]_∼ := {x ∈ S : x ∼ a}` with the
//! element on the left (Definition 3.2.0.4); `ℤ_n := {[a]_n : 0 ≤ a ≤ n − 1}` is a set of sets
//! (Definition 3.2.0.5); rationals are classes of pairs with `ad = bc`, and addition uses `bd`
//! (the notes print `b·b` once, a typo). All prose is ours; the examples use other numbers.
//! The "finite-classes" generator (G2.4) is deliberately not embedded in the §3.2 lesson: its explanation cites
//! Proposition 3.3.0.3 from §3.3; it appears on the practice page.

use dm_kit::lesson::ResultKind;
use dm_kit::practice::{parse_int, parse_int_list, Grade, Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, Rng, SectionBundle};

use crate::engine::{
    canonical_rep, class_in_window, classes, congruence_quotient, congruent,
    relation_from_partition, same_partition, Partition, Relation,
};

pub const SECTION: &str = "3.2";
pub const LAB_CONGRUENCE_EXPLORER: &str = "congruence-explorer";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 3,
        chapter_title: "Equivalence Relations",
        title: "Equivalence Relations",
        pages: (68, 76),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_CONGRUENCE_EXPLORER,
            title: "Congruence explorer",
            description: r"Choose a modulus $n > 0$ and a window of integers. Every integer is coloured by its class $[a]_n$, the set $\mathbb{Z}_n$ is listed with its representatives $0, \dots, n-1$, and picking two integers $a$ and $b$ tells you whether $a \equiv b \mod n$, with the integer $c$ satisfying $c \cdot n = a - b$ or the remainder that stops it.",
        }],
        puzzles: vec![congruence_is_equivalence(), classes_and_relation()],
        practice: vec![
            PracticeGen {
                id: "congruent",
                title: "Are they congruent?",
                generate: gen_congruent,
            },
            PracticeGen {
                id: "canonical-rep",
                title: "Canonical representative",
                generate: gen_canonical_rep,
            },
            PracticeGen {
                id: "class-members",
                title: "Members of a class",
                generate: gen_class_members,
            },
            PracticeGen {
                id: "finite-classes",
                title: "Classes of a finite equivalence relation",
                generate: gen_finite_classes,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"A relation that decides when two objects count as “the same for our purposes” has to behave sensibly: every object is the same as itself, sameness can be read in either direction, and two things that are each the same as a third are the same as each other. Those three demands are exactly reflexivity, symmetry and transitivity from the previous section, and a relation that meets all three earns a name. This section studies such relations, the groups they cut a set into, and how arithmetic on those groups has to be handled with care.",
        )
        .cite(Cite::section(SECTION, 68)),
        Block::heading("Equivalence relations"),
        Block::definition(
            "Equivalence relation",
            r"Call a relation $\sim$ on a set $S$ an equivalence relation when it has all three properties: it is reflexive, it is symmetric, and it is transitive.",
        )
        .cite(Cite::item(SECTION, "Definition 3.2.0.1", 68)),
        Block::paragraph(
            r"A quick example of our own: on $\mathbb{Z}$ define $x \sim y \iff |x| = |y|$ (same absolute value). It is reflexive because $|x| = |x|$; symmetric because $|x| = |y|$ gives $|y| = |x|$; transitive because $|x| = |y|$ and $|y| = |z|$ give $|x| = |z|$. So $\sim$ is an equivalence relation, and for instance $-6 \sim 6$ while $-6 \not\sim 7$. By contrast, $\le$ on $\mathbb{Z}$ is reflexive and transitive but not symmetric ($2 \le 3$, $3 \not\le 2$), so it is not an equivalence relation.",
        ),
        Block::heading("Congruence modulo n"),
        Block::definition(
            "Congruence modulo n",
            r"Let $n > 0$ be an integer. Integers $a$ and $b$ are congruent modulo $n$, written $a \equiv b \mod n$, if there is an integer $c$ with $c \cdot n = a - b$; in other words, if $n \mid (a - b)$. The modulus has to be positive: $n = 1$ is allowed (then every two integers are congruent), but $n = 0$ and negative moduli are not used.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.2", 68)),
        Block::result(
            ResultKind::Proposition,
            Some("Congruence is an equivalence relation (proved in Example 3.2.0.2)"),
            r"For every integer $n > 0$, congruence modulo $n$ (the relation $a \equiv b \mod n$) is an equivalence relation on $\mathbb{Z}$.",
            Some(
                r"Reflexive: for any $a$ we have $a - a = 0 = 0 \cdot n$, and $0$ is an integer, so $a \equiv a \mod n$. Symmetric: if $a \equiv b \mod n$ there is an integer $k$ with $kn = a - b$. Then $b - a = (-k)n$ and $-k$ is an integer, so $b \equiv a \mod n$. Transitive: if $a \equiv b \mod n$ and $b \equiv c \mod n$ there are integers $k, \ell$ with $kn = a - b$ and $\ell n = b - c$. Adding the two equations gives $$kn + \ell n = (a - b) + (b - c), \quad\text{that is,}\quad (k + \ell)\, n = a - c,$$ and $k + \ell$ is an integer, so $a \equiv c \mod n$.",
            ),
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.2", 68)),
        Block::example(
            Some("Congruences modulo 5"),
            r"Take $n = 5$. Then $23 \equiv 3 \mod 5$ because $4 \cdot 5 = 23 - 3$, and $-7 \equiv 3 \mod 5$ because $(-2) \cdot 5 = -7 - 3$. On the other hand $12 \not\equiv 4 \mod 5$, because $12 - 4 = 8$ is not a multiple of $5$. Chains of congruent integers run in both directions: $\dots \equiv -12 \equiv -7 \equiv -2 \equiv 3 \equiv 8 \equiv 13 \equiv \dots$. Listing the integers by their remainder gives five rows (remainders $0, 1, 2, 3, 4$), and a sixth row starting at $5$ would list exactly the same integers as the row starting at $0$, so only five distinct rows exist. The notes work the same way with $n = 12$.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.3", 69)),
        Block::paragraph(
            r"Here is the proof of the proposition as a puzzle. The order is fixed by the prompt: reflexive first, then symmetric, then transitive.",
        ),
        Block::puzzle("congruence-equivalence"),
        Block::heading("Equivalence classes"),
        Block::definition(
            "Equivalence class",
            r"Let $\sim$ be an equivalence relation on a set $S$ and let $a \in S$. The class of $a$ under $\sim$ is the set of everything related to $a$: $$[a]_\sim := \{x \in S : x \sim a\}.$$ If only one relation is in play, the subscript can be dropped and we write $[a]$.",
        )
        .cite(Cite::item(SECTION, "Definition 3.2.0.4", 70)),
        Block::remark(
            r"Mind the order inside the set: the element $x$ goes on the left and the representative $a$ on the right, as in $x \sim a$. For the relations of this section the two orders give the same set (by symmetry), but we write it the way the notes do.",
        )
        .cite(Cite::item(SECTION, "Definition 3.2.0.4", 70)),
        Block::example(
            Some("A class modulo 8"),
            r"Modulo $8$ we have $[3] = \{x \in \mathbb{Z} : x \equiv 3 \mod 8\} = \{\dots, -13, -5, 3, 11, 19, 27, \dots\}$. Since $19 - 3 = 2 \cdot 8$, we have $19 \equiv 3 \mod 8$, so $19 \in [3]$, and the class of $19$ is the same set: $[19] = [3]$. The same pattern is on display in the notes with $[3] = [15]$ modulo $12$.",
        )
        .cite(Cite::section(SECTION, 70)),
        Block::heading("The integers modulo n"),
        Block::definition(
            "Integers modulo n",
            r"Let $n > 0$ be an integer and write $[a]_n$ for the equivalence class of $a \in \mathbb{Z}$ modulo $n$. The integers modulo $n$ are $$\mathbb{Z}_n := \{[a]_n : 0 \le a \le n - 1\}.$$",
        )
        .cite(Cite::item(SECTION, "Definition 3.2.0.5", 70)),
        Block::paragraph(
            r"$\mathbb{Z}_n$ is a set of sets: each element $[a]_n$ is itself an infinite set of integers. Its canonical representatives are $0, 1, \dots, n - 1$; every integer $a$ has exactly one of them in its class. Existence comes from the Division Algorithm (Theorem 1.3.0.1): $a = nq + r$ with $0 \le r < n$, so $a - r = nq$ and $a \equiv r \mod n$. Uniqueness is a short extra check that the theorem itself does not state: if $0 \le r < r' < n$ were both congruent to $a$, then $r' - r$ would be a multiple of $n$ with $0 < r' - r < n$, which is impossible. For example $\mathbb{Z}_8 = \{[0]_8, [1]_8, \dots, [7]_8\}$, and $[-9]_8 = [7]_8$ because $-9 = 8 \cdot (-2) + 7$. For $n = 1$ the set $\mathbb{Z}_1$ has just one element, the class of $0$, which is all of $\mathbb{Z}$.",
        )
        .cite(Cite::item("1.3", "Theorem 1.3.0.1", 23)),
        Block::pitfall(
            r"In many programming languages $-9 \,\%\, 8$ is $-1$, which is not a canonical representative. The remainder in the Division Algorithm is never negative, so the representative of $[-9]_8$ is $7$, not $-1$. (The classes of $-1$ and $7$ are the same, but only $7$ lies between $0$ and $n - 1$.)",
        ),
        Block::lab(LAB_CONGRUENCE_EXPLORER),
        Block::heading("Two classes at once"),
        Block::example(
            Some("Intersecting classes"),
            r"Write out some elements: $[1]_4 = \{\dots, -11, -7, -3, 1, 5, 9, 13, \dots\}$ and $[1]_6 = \{\dots, -11, -5, 1, 7, 13, 19, \dots\}$. The integers lying in both lists are $\dots, -11, 1, 13, 25, \dots$: they are spaced $12$ apart, so the intersection looks like one class modulo $12$, not modulo $4 \cdot 6 = 24$. This is an observation from a list, not a proof. Intersections can also be empty: $[0]_4 \cap [1]_6 = \varnothing$, since the first class holds only even numbers and the second only odd ones. The notes explore $[1]_3 \cap [1]_7$ in the same spirit.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.6", 71)),
        Block::heading("Classes and the relation"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $R$ be an equivalence relation on a set $A$. Then $aRb$ if and only if $[a] = [b]$.",
            Some(
                r"($\Rightarrow$) Suppose $aRb$. To show $[a] \subseteq [b]$, let $c \in [a]$. By Definition 3.2.0.4, $cRa$. From $cRa$ and $aRb$, transitivity gives $cRb$, so $c \in [b]$. For $[b] \subseteq [a]$, let $c \in [b]$, so $cRb$. Symmetry turns $aRb$ into $bRa$, and then $cRb$, $bRa$ and transitivity give $cRa$, so $c \in [a]$. Both inclusions hold, so $[a] = [b]$. ($\Leftarrow$) Suppose $[a] = [b]$. By reflexivity $aRa$, so $a \in [a]$, and therefore $a \in [b]$. By Definition 3.2.0.4, $a \in [b]$ means $aRb$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 3.2.0.7", 71)),
        Block::paragraph(
            r"Notice where the three properties are used. Transitivity does the work in both inclusions, symmetry is needed once, to flip $aRb$ around, and reflexivity is needed once, to know that $a$ belongs to its own class. With $n = 8$ this says: $3 \equiv 19 \mod 8$ holds exactly because $[3] = [19]$ modulo $8$. Rebuild the argument yourself; the prompt fixes the order of the two inclusions.",
        ),
        Block::puzzle("class-equality"),
        Block::heading("Lines through the origin"),
        Block::example(
            Some("Scalar multiples in the plane"),
            r"Let $S = \mathbb{R}^2 - \{(0, 0)\}$ and define $\vec x \sim \vec y$ to mean that $\vec x = \lambda \vec y$ for some real $\lambda \ne 0$, where $\lambda \vec y = (\lambda y_1, \lambda y_2)$. Reflexive: $\vec x = 1 \cdot \vec x$. Symmetric: if $\vec x = \lambda \vec y$ with $\lambda \ne 0$, then $\vec y = \frac{1}{\lambda} \vec x$, and $\frac{1}{\lambda} \ne 0$. Transitive: if $\vec x = \lambda_1 \vec y$ and $\vec y = \lambda_2 \vec z$ then $\vec x = (\lambda_1 \lambda_2) \vec z$, and $\lambda_1 \lambda_2 \ne 0$. So $\sim$ is an equivalence relation. For instance $(2, 4) \sim (-1, -2)$ with $\lambda = -2$, while $(1, 0) \not\sim (0, 1)$. The class of a point is the line through the origin that contains it, with the origin itself taken out, so the set of classes can be pictured as the set of all lines through the origin. For $\mathbb{R}^n$ the notes call the set of classes $(n-1)$-real projective space, written $\mathbb{RP}^{n-1}$; the plane is the case $n = 2$.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.8", 72)),
        Block::heading("The rationals as classes"),
        Block::example(
            Some("Fractions as classes of pairs"),
            r"Let $S = \mathbb{Z} \times \mathbb{Z} - \{(n, 0) : n \in \mathbb{Z}\}$, the pairs whose second entry is nonzero, and define $(a, b) \sim (c, d) \iff a \cdot d = b \cdot c$. The classes of this relation are the rational numbers, and we write $\frac{a}{b} := [(a, b)]$. For example $(3, 4) \sim (-6, -8)$ because $3 \cdot (-8) = -24 = 4 \cdot (-6)$, and $(3, 4) \sim (9, 12)$ because $3 \cdot 12 = 36 = 4 \cdot 9$, so $\frac{3}{4} = \frac{-6}{-8} = \frac{9}{12}$ are three names for one class. Addition of classes is defined through representatives: $$\frac{a}{b} + \frac{c}{d} := \frac{ad + bc}{bd}.$$ (The denominator is $bd$; it is nonzero because $b \ne 0$ and $d \ne 0$. The continuation of this formula at the top of p. 73 of the notes prints $b \cdot b$, which is a misprint.) For instance $\frac{3}{4} + \frac{1}{6} = \frac{3 \cdot 6 + 4 \cdot 1}{4 \cdot 6} = \frac{22}{24}$, which is the same class as $\frac{11}{12}$ since $22 \cdot 12 = 264 = 24 \cdot 11$. The notes do not prove that $\sim$ is an equivalence relation on $S$; it is a good exercise.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.9", 72)),
        Block::heading("Well-defined operations"),
        Block::paragraph(
            r"An operation on classes is well-defined if its result does not depend on which representatives we use to compute it. Since every class has many representatives, this is something to check each time we define an operation by a formula on representatives.",
        )
        .cite(Cite::section(SECTION, 73)),
        Block::example(
            Some("An operation that is not well-defined"),
            r"Define $\frac{a}{b} \oplus \frac{c}{d} := \frac{a + c}{b + d}$ by adding numerators and adding denominators. Computing with the representatives $(1, 2)$ and $(1, 3)$ gives $\frac{1}{2} \oplus \frac{1}{3} = \frac{2}{5}$. But $\frac{1}{2} = \frac{2}{4}$, and using $(2, 4)$ instead gives $\frac{2}{4} \oplus \frac{1}{3} = \frac{3}{7}$. The two answers are different classes, because $2 \cdot 7 = 14$ while $5 \cdot 3 = 15$. The result depends on the representatives chosen, so $\oplus$ is not well-defined, and it is not a legitimate way to add fractions. The notes make the same point with $\frac{5}{2} \oplus \frac{2}{6}$.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.10", 73)),
        Block::result(
            ResultKind::Proposition,
            Some("Addition of rationals is well-defined"),
            r"If $\frac{a}{b} = \frac{a'}{b'}$ and $\frac{c}{d} = \frac{c'}{d'}$, then $\frac{a}{b} + \frac{c}{d} = \frac{a'}{b'} + \frac{c'}{d'}$.",
            Some(
                r"By the definition of the relation, the hypotheses say $ab' = a'b$ and $cd' = c'd$. The conclusion says $\frac{ad + bc}{bd} = \frac{a'd' + b'c'}{b'd'}$, which by the definition of the relation means $(ad + bc)\, b'd' = (a'd' + b'c')\, bd$. Expand the left side and substitute the two hypotheses: $$\begin{aligned}(ad + bc)\, b'd' &= (ab')\, d'd + bb'\, (cd') \\ &= (a'b)\, d'd + bb'\, (c'd) \\ &= (a'd' + b'c')\, bd.\end{aligned}$$ This is the required equality. (Note that we could not simply add the two hypotheses side by side: “$+$” on fractions is the operation being tested.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 3.2.0.11", 73)),
        Block::heading("Common mistakes"),
        Block::pitfall(
            r"The modulus must be positive. A question such as “is $5 \equiv 1 \mod 0$?” has no answer in these notes, because congruence is only defined for $n > 0$; the explorer reports an error rather than guessing.",
        )
        .cite(Cite::item(SECTION, "Example 3.2.0.2", 68)),
        Block::pitfall(
            r"Not every relation in sight is an equivalence relation. On $\mathbb{Z}$, the relation $a \mathrel{R} b \iff 4 \mid (a + b)$ is symmetric, but $1 \not\mathrel{R} 1$ since $4 \nmid 2$, so it is not reflexive. Check all three properties, and give a counterexample as soon as one fails.",
        ),
        Block::pitfall(
            r"Equal classes are not equal representatives. $\frac{1}{2}$ and $\frac{2}{4}$ are the same rational number, written with two different pairs; an operation defined by a formula on pairs must give the same class for both.",
        ),
        Block::heading("Practice"),
        Block::practice("congruent"),
        Block::practice("canonical-rep"),
        Block::practice("class-members"),
    ]
}

// ---------------------------------------------------------------- puzzles

fn congruence_is_equivalence() -> Puzzle {
    Puzzle {
        id: "congruence-equivalence",
        title: "Congruence modulo n is an equivalence relation",
        claim: r"Let $n > 0$ be an integer. Then congruence modulo $n$ (the relation $a \equiv b \mod n$) is an equivalence relation on $\mathbb{Z}$. (Prove the three properties in this order: reflexive, symmetric, transitive.)",
        cite: Some(Cite::item(SECTION, "Example 3.2.0.2", 68)),
        steps: vec![
            Step {
                id: "reflexive",
                text: r"Reflexive: for any $a \in \mathbb{Z}$ we have $a - a = 0 = 0 \cdot n$ with $0 \in \mathbb{Z}$, so $a \equiv a \mod n$.",
                after: &[],
            },
            Step {
                id: "sym-assume",
                text: r"Symmetric: assume $a \equiv b \mod n$. Then $a - b = kn$ for some integer $k$.",
                after: &["reflexive"],
            },
            Step {
                id: "sym-conclude",
                text: r"Then $b - a = -(a - b) = (-k)\, n$, and $-k$ is an integer, so $b \equiv a \mod n$.",
                after: &["sym-assume"],
            },
            Step {
                id: "trans-assume",
                text: r"Transitive: assume $a \equiv b \mod n$ and $b \equiv c \mod n$. Then $a - b = kn$ and $b - c = \ell n$ for some integers $k, \ell$.",
                after: &["sym-conclude"],
            },
            Step {
                id: "trans-add",
                text: r"Adding the two equations gives $a - c = (a - b) + (b - c) = kn + \ell n = (k + \ell)\, n$, and $k + \ell$ is an integer, so $a \equiv c \mod n$.",
                after: &["trans-assume"],
            },
            Step {
                id: "conclude",
                text: r"The relation is reflexive, symmetric and transitive, so it is an equivalence relation on $\mathbb{Z}$ (Definition 3.2.0.1).",
                after: &["trans-add"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "sign-lost",
                text: r"Then $b - a = kn$ with the same integer $k$, so $b \equiv a \mod n$.",
                why: r"The sign is lost. We know $a - b = kn$, so $b - a = -kn = (-k)\, n$. Writing $b - a = kn$ would claim $a - b = -kn$ too, which forces $kn = 0$.",
            },
            Distractor {
                id: "multiply",
                text: r"Multiplying the two equations gives $a - c = (k\ell)\, n$, so $a \equiv c \mod n$.",
                why: r"Multiplying gives $(a - b)(b - c) = k\ell\, n^2$, which is not $a - c$. To get $a - c$ the two left-hand differences must be added, so that $b$ cancels.",
            },
            Distractor {
                id: "always-divisible",
                text: r"Since $n > 0$, the quotient $(a - b)/n$ is an integer for all integers $a, b$.",
                why: r"Positivity of $n$ does not make $n$ divide $a - b$. For $a = 7$, $b = 2$, $n = 3$ the quotient is $5/3$, not an integer. Divisibility is the assumption $a \equiv b \mod n$, not a fact.",
            },
        ],
    }
}

fn classes_and_relation() -> Puzzle {
    Puzzle {
        id: "class-equality",
        title: "Related exactly when the classes are equal",
        claim: r"Let $R$ be an equivalence relation on a set $A$ and let $a, b \in A$. Then $aRb$ if and only if $[a] = [b]$. (Prove $\Rightarrow$ first, and there show $[a] \subseteq [b]$ before $[b] \subseteq [a]$; then prove $\Leftarrow$.)",
        cite: Some(Cite::item(SECTION, "Proposition 3.2.0.7", 71)),
        steps: vec![
            Step {
                id: "assume-rel",
                text: r"($\Rightarrow$) Assume $aRb$. We first show $[a] \subseteq [b]$.",
                after: &[],
            },
            Step {
                id: "c-in-a",
                text: r"Let $c \in [a]$. By Definition 3.2.0.4, $cRa$.",
                after: &["assume-rel"],
            },
            Step {
                id: "first-inclusion",
                text: r"From $cRa$ and $aRb$, transitivity gives $cRb$, so $c \in [b]$. Hence $[a] \subseteq [b]$.",
                after: &["c-in-a"],
            },
            Step {
                id: "c-in-b",
                text: r"Now let $c \in [b]$, so $cRb$. Since $R$ is symmetric, $aRb$ gives $bRa$.",
                after: &["first-inclusion"],
            },
            Step {
                id: "second-inclusion",
                text: r"From $cRb$ and $bRa$, transitivity gives $cRa$, so $c \in [a]$. Hence $[b] \subseteq [a]$.",
                after: &["c-in-b"],
            },
            Step {
                id: "equal",
                text: r"Both inclusions hold, so $[a] = [b]$ (Definition 2.1.0.7).",
                after: &["second-inclusion"],
            },
            Step {
                id: "assume-eq",
                text: r"($\Leftarrow$) Assume $[a] = [b]$. Since $R$ is reflexive, $aRa$, so $a \in [a] = [b]$.",
                after: &["equal"],
            },
            Step {
                id: "unfold",
                text: r"By Definition 3.2.0.4, $a \in [b]$ means $aRb$.",
                after: &["assume-eq"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "antisymmetry",
                text: r"By antisymmetry $a = b$, so trivially $[a] = [b]$.",
                why: r"An equivalence relation need not be antisymmetric. Modulo $5$ we have $3 \equiv 8$ with $3 \ne 8$. Related elements need not be equal; only their classes are.",
            },
            Distractor {
                id: "wrong-way-round",
                text: r"By Definition 3.2.0.4, $c \in [a]$ means $aRc$.",
                why: r"The definition is $[a] = \{x \in S : x \sim a\}$: the element comes first, so $c \in [a]$ means $cRa$. Writing $aRc$ here misreports the definition: $cRa$ is what the definition says, and $aRc$ would follow only after an extra appeal to symmetry.",
            },
            Distractor {
                id: "inclusion-symmetric",
                text: r"Since $R$ is symmetric, $[a] \subseteq [b]$ already gives $[b] \subseteq [a]$.",
                why: r"Symmetry of $R$ is about pairs of elements, not about sets. Inclusion between sets is not symmetric ($\{1\} \subseteq \{1, 2\}$ but not the other way), so the second inclusion needs its own argument.",
            },
        ],
    }
}

// ---------------------------------------------------------------- helpers

/// A TeX number, in parentheses when negative: `(-5)`, `3`.
fn paren(x: i128) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// `-3, 2, 7` as TeX with a trailing `\dots` when the list is cut after `max` items.
fn list_tex(items: &[i64], max: usize) -> String {
    let mut parts: Vec<String> = items.iter().take(max).map(i64::to_string).collect();
    if items.len() > max {
        parts.push(r"\dots".to_string());
    }
    parts.join(", ")
}

fn unreadable(hint: &str) -> Grade {
    Grade {
        correct: false,
        feedback: format!("Could not read your answer. {hint}"),
    }
}

// ---------------------------------------------------------------- G2.1

/// `(a, b, n)` for G2.1: roughly half the seeds are congruent by construction.
fn congruent_parts(seed: u64) -> (i64, i64, i64) {
    let mut rng = Rng::new(seed);
    let want_true = rng.coin();
    // A false instance needs n >= 2 (modulo 1 everything is congruent).
    // Seed 0 is the first question a student sees: keep it away from the degenerate n = 1.
    let lo = if seed == 0 { 2 } else { 1 };
    let n = if want_true {
        rng.range(lo, 30)
    } else {
        rng.range(2, 30)
    };
    let b = rng.range(-200, 200);
    if want_true {
        // Distinct a and b: a = b teaches nothing. The window is wider than n, so b - n or
        // b + n always lies in it and the class has another member.
        let members: Vec<i64> = class_in_window(b, n, -200, 200)
            .unwrap_or_default()
            .into_iter()
            .filter(|&m| m != b)
            .collect();
        let a = rng
            .pick(&members)
            .copied()
            .unwrap_or(if b + n <= 200 { b + n } else { b - n });
        (a, b, n)
    } else {
        for _ in 0..50 {
            let a = rng.range(-200, 200);
            if congruent(a, b, n) == Ok(false) {
                return (a, b, n);
            }
        }
        // Fallback: b + 1 is never congruent to b when n >= 2.
        let a = if b < 200 { b + 1 } else { b - 1 };
        (a, b, n)
    }
}

fn gen_congruent(seed: u64) -> Question {
    let (a, b, n) = congruent_parts(seed);
    // The engine decides; a bad modulus cannot occur (n >= 1) but is graded false if it did.
    let answer = congruent(a, b, n).unwrap_or(false);
    let diff = a as i128 - b as i128;
    let explanation = match congruence_quotient(a, b, n) {
        Ok(Some(c)) => format!(
            r"$a - b = {} - {} = {diff} = {} \cdot {}$, so $c = {c}$ works and $a \equiv b \mod {n}$.",
            paren(a as i128),
            paren(b as i128),
            paren(c),
            n
        ),
        _ => {
            let r = (diff).rem_euclid(n as i128);
            format!(
                r"$a - b = {} - {} = {diff}$, and dividing by {n} leaves the remainder {r} (with $0 \le {r} < {n}$), which is not $0$. So no integer $c$ has $c \cdot {n} = a - b$, and $a \not\equiv b \mod {n}$.",
                paren(a as i128),
                paren(b as i128)
            )
        }
    };
    Question {
        prompt: format!(
            r"Let $a = {a}$, $b = {b}$ and $n = {n}$. Is it true that $a \equiv b \mod {n}$, that is, is $a - b$ a multiple of ${n}$?"
        ),
        kind: QuestionKind::TrueFalse { answer },
        explanation,
    }
}

// ---------------------------------------------------------------- G2.2

fn canonical_parts(seed: u64) -> (i64, i64) {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let n = rng.range(1, 30);
    let a = if rng.range(0, 99) < 55 {
        rng.range(-500, -1)
    } else {
        rng.range(0, 500)
    };
    (a, n)
}

fn gen_canonical_rep(seed: u64) -> Question {
    let (a, n) = canonical_parts(seed);
    let r = canonical_rep(a, n).unwrap_or(0);
    let q = (a as i128 - r as i128) / n as i128;
    let explanation = format!(
        r"The Division Algorithm gives ${a} = {n} \cdot {} + {r}$ with $0 \le {r} < {n}$, so ${a} - {r} = {} \cdot {n}$ and $[{a}]_{{{n}}} = [{r}]_{{{n}}}$. The canonical representative is ${r}$.",
        paren(q),
        paren(q)
    );
    let ok_text = explanation.clone();
    let range = match n {
        1 => r"$\{0\}$".to_string(),
        2 => r"$\{0, 1\}$".to_string(),
        _ => format!(r"$\{{0, 1, \dots, {}\}}$", n - 1),
    };
    let prompt = format!(
        r"Find the representative of $[{a}]_{{{n}}}$ in $\mathbb{{Z}}_{{{n}}}$ that lies in {range}. Type that one integer.",
    );
    let mut q = Question::custom(prompt, r.to_string(), explanation, move |text| {
        let x = match parse_int(text) {
            Ok(x) => x,
            Err(_) => return unreadable("Type a single integer, for example 4."),
        };
        let in_range = (0..n).contains(&x);
        let same_class = congruent(a, x, n).unwrap_or(false);
        if in_range && same_class {
            return Grade {
                correct: true,
                feedback: format!("Correct. {ok_text}"),
            };
        }
        let why = if same_class {
            let hint = if x < 0 && x as i128 == a as i128 % n as i128 {
                " That is the value many programming languages print for $a \\,\\%\\, n$; it is not a representative."
            } else {
                ""
            };
            format!(
                "{x} is congruent to {a} modulo {n}, but representatives are the integers $0, 1, \\dots, {}$ and {x} is outside that range.{hint}",
                n - 1
            )
        } else if in_range {
            format!(
                "{x} lies in $0, \\dots, {}$, but ${a} - {} = {}$ is not a multiple of {n}, so {x} is not in the class of {a}.",
                n - 1,
                paren(x as i128),
                a as i128 - x as i128
            )
        } else {
            format!(
                "{x} is neither in the range $0, \\dots, {}$ nor congruent to {a} modulo {n}.",
                n - 1
            )
        };
        Grade {
            correct: false,
            feedback: format!("Not quite. {why} The answer is {r}. {ok_text}"),
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Type one integer between 0 and n - 1.");
    }
    q
}

// ---------------------------------------------------------------- G2.3

/// `(a, n, lo, hi)`: the window holds at least five members of the class of `a`.
fn members_parts(seed: u64) -> (i64, i64, i64, i64) {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let n = rng.range(2, 12);
    let a = rng.range(-100, 100);
    let lo = rng.range(-60, 40);
    let hi = lo + 5 * n + rng.range(0, 12);
    (a, n, lo, hi)
}

fn gen_class_members(seed: u64) -> Question {
    let (a, n, lo, hi) = members_parts(seed);
    let members = class_in_window(a, n, lo, hi).unwrap_or_default();
    let sample = members
        .iter()
        .take(3)
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let explanation = format!(
        r"The elements of $[{a}]_{{{n}}}$ are the integers $x$ with $x - {} = c \cdot {n}$, that is, ${a}$ plus or minus multiples of ${n}$. Between ${lo}$ and ${hi}$ they are ${}$ (together {} integers); any three different ones are correct.",
        paren(a as i128),
        list_tex(&members, 8),
        members.len()
    );
    let ok_text = explanation.clone();
    let prompt = format!(
        r"Name three different integers that belong to the class $[{a}]_{{{n}}}$ and lie between ${lo}$ and ${hi}$ (both ends allowed). Type exactly three integers, separated by commas, in any order."
    );
    let mut q = Question::custom(prompt, sample, explanation, move |text| {
        let xs = match parse_int_list(text) {
            Ok(xs) => xs,
            Err(_) => {
                return unreadable("Type three integers separated by commas, for example 4, 9, 14.")
            }
        };
        if xs.len() != 3 {
            return Grade {
                correct: false,
                feedback: format!(
                    "Not quite. You gave {} integer(s); exactly three are asked for. {ok_text}",
                    xs.len()
                ),
            };
        }
        let mut notes = Vec::new();
        for (i, &x) in xs.iter().enumerate() {
            if xs[..i].contains(&x) {
                notes.push(format!("{x} is listed more than once."));
            } else if x < lo || x > hi {
                notes.push(format!("{x} is not between {lo} and {hi}."));
            } else if !congruent(x, a, n).unwrap_or(false) {
                let r = (x as i128 - a as i128).rem_euclid(n as i128);
                notes.push(format!(
                    "{x} is not in the class: ${} - {}$ leaves the remainder {r} when divided by {n}.",
                    paren(x as i128),
                    paren(a as i128)
                ));
            }
        }
        if notes.is_empty() {
            Grade {
                correct: true,
                feedback: format!("Correct. {ok_text}"),
            }
        } else {
            Grade {
                correct: false,
                feedback: format!("Not quite. {} {ok_text}", notes.join(" ")),
            }
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Three integers separated by commas, e.g. 4, 9, 14.");
    }
    q
}

// ---------------------------------------------------------------- G2.4

/// Reads `{1, 4}, {2}, {3}` (optionally wrapped in one more pair of braces) as blocks of
/// 1-based integers. Anything else is unreadable.
fn parse_int_blocks(text: &str) -> Result<Vec<Vec<i64>>, String> {
    let bad = || "Write the classes in braces, for example {1, 4}, {2}, {3}.".to_string();
    let t = text.trim();
    let inner = match t.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        Some(s) if s.trim_start().starts_with('{') => s,
        _ => t,
    };
    let mut blocks = Vec::new();
    let mut current: Option<String> = None;
    for c in inner.chars() {
        match (c, current.as_mut()) {
            ('{', None) => current = Some(String::new()),
            ('{', Some(_)) | ('}', None) => return Err(bad()),
            ('}', Some(_)) => {
                let body = current.take().unwrap_or_default();
                let mut block = Vec::new();
                for tok in body
                    .split(|ch: char| ch == ',' || ch.is_whitespace())
                    .filter(|s| !s.is_empty())
                {
                    block.push(parse_int(tok).map_err(|_| bad())?);
                }
                blocks.push(block);
            }
            (ch, Some(s)) => s.push(ch),
            (ch, None) if ch == ',' || ch == ';' || ch.is_whitespace() => {}
            _ => return Err(bad()),
        }
    }
    if current.is_some() || blocks.is_empty() {
        return Err(bad());
    }
    Ok(blocks)
}

/// `\{1, 4\}` for a sorted 0-based block, shown 1-based.
fn block_tex1(b: &[usize]) -> String {
    let items: Vec<String> = b.iter().map(|x| (x + 1).to_string()).collect();
    format!(r"\{{{}\}}", items.join(", "))
}

fn blocks_tex1(blocks: &[Vec<usize>]) -> String {
    let items: Vec<String> = blocks.iter().map(|b| block_tex1(b)).collect();
    format!(r"\{{{}\}}", items.join(", "))
}

/// A finite equivalence relation on `{1, …, n}` (stored 0-based) and how it is presented:
/// `(n, relation, Some(m))` when it is "same remainder mod m" and `None` when it is an explicit
/// list of pairs built from a random partition.
fn finite_parts(seed: u64) -> (usize, Relation, Option<i64>) {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let n = usize::try_from(rng.range(5, 8)).unwrap_or(6);
    if rng.coin() {
        let m = rng.range(2, 4);
        let mut pairs = Vec::new();
        for a in 0..n {
            for b in 0..n {
                if congruent(a as i64 + 1, b as i64 + 1, m).unwrap_or(false) {
                    pairs.push((a, b));
                }
            }
        }
        let rel = Relation::from_pairs(n, &pairs).unwrap_or_else(|_| Relation::empty(0).unwrap());
        return (n, rel, Some(m));
    }
    let k = usize::try_from(rng.range(2, 4)).unwrap_or(2);
    let mut elems: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut elems);
    let mut blocks: Vec<Vec<usize>> = vec![Vec::new(); k];
    for (i, &e) in elems.iter().enumerate() {
        let b = if i < k { i } else { rng.index(k) };
        blocks[b].push(e);
    }
    for b in &mut blocks {
        b.sort_unstable();
    }
    let rel = crate::engine::check_partition(n, &blocks)
        .map(|p: Partition| relation_from_partition(n, &p))
        .unwrap_or_else(|_| Relation::empty(0).unwrap());
    (n, rel, None)
}

/// What is wrong with the student's blocks (1-based integers) for the classes `truth` of a
/// relation on `1..=n`, or `None` when they are the same set of sets.
fn finite_mismatch(n: usize, truth: &Partition, student: &[Vec<i64>]) -> Option<String> {
    let mut norm: Vec<Vec<usize>> = Vec::new();
    for b in student {
        let mut out = Vec::new();
        for &x in b {
            match x.checked_sub(1).and_then(|i| usize::try_from(i).ok()) {
                Some(i) if i < n => out.push(i),
                _ => {
                    return Some(format!(
                        "${x}$ is not an element of the set; the elements are $1, \\dots, {n}$."
                    ))
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        norm.push(out);
    }
    if same_partition(truth.blocks(), &norm) {
        return None;
    }
    norm.sort();
    norm.dedup();
    if norm.iter().any(Vec::is_empty) {
        return Some("You wrote an empty class; every class contains its own element.".to_string());
    }
    for x in 0..n {
        let holding = norm.iter().filter(|b| b.contains(&x)).count();
        if holding > 1 {
            return Some(format!(
                "${}$ appears in more than one of your classes; two classes are equal or have nothing in common (Notes §3.3, Proposition 3.3.0.3, p. 76).",
                x + 1
            ));
        }
        if holding == 0 {
            return Some(format!(
                "${}$ is missing: by reflexivity ${0} \\in [{0}]$, so every element lies in some class.",
                x + 1
            ));
        }
    }
    for x in 0..n {
        let mine = norm
            .iter()
            .find(|b| b.contains(&x))
            .cloned()
            .unwrap_or_default();
        if let Some(right) = truth.block_of(x) {
            if right != mine.as_slice() {
                return Some(format!(
                    "Check $[{0}]$: it consists of all $y$ with $y \\sim {0}$, which is ${1}$, but you wrote ${2}$.",
                    x + 1,
                    block_tex1(right),
                    block_tex1(&mine)
                ));
            }
        }
    }
    Some("These are not the classes of the relation.".to_string())
}

fn gen_finite_classes(seed: u64) -> Question {
    let (n, rel, modulus) = finite_parts(seed);
    // The expected answer is read off the relation by the engine (Definition 3.2.0.4).
    let truth = classes(&rel).expect("both constructions give an equivalence relation");
    let s_tex = format!(r"\{{1, \dots, {n}\}}");
    let described = match modulus {
        Some(m) => format!(r"$a \sim b$ exactly when $a \equiv b \mod {m}$"),
        None => {
            let mut pairs = rel.pairs();
            Rng::new(seed.wrapping_add(4100)).shuffle(&mut pairs);
            let list = pairs
                .iter()
                .map(|&(x, y)| format!("${} \\sim {}$", x + 1, y + 1))
                .collect::<Vec<_>>()
                .join(", ");
            format!("the related pairs (all of them) are {list}")
        }
    };
    let sample = truth
        .blocks()
        .iter()
        .map(|b| {
            format!(
                "{{{}}}",
                b.iter()
                    .map(|x| (x + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let listing = truth
        .blocks()
        .iter()
        .map(|b| format!("[{}] = {}", b[0] + 1, block_tex1(b)))
        .collect::<Vec<_>>()
        .join(",\\ ");
    let explanation = format!(
        r"The class $[x]$ is the set of all $y$ with $y \sim x$, and two classes are equal or disjoint (Notes §3.3, Proposition 3.3.0.3, p. 76). Reading them off, ${listing}$; as a set of sets this is ${}$. Each element lies in exactly one class.",
        blocks_tex1(truth.blocks())
    );
    let ok_text = explanation.clone();
    let prompt = format!(
        r"On the set $S = {s_tex}$ let $\sim$ be the equivalence relation for which {described}. List all the classes $[x]$ of $\sim$ as a set of sets: type each class in braces, for example {{1, 4}}, {{2}}, {{3}} (this shows the format, not the answer). The order of the classes and of the elements does not matter, and a class that has several names (when $x \sim y$ then $[x] = [y]$) is written once."
    );
    let mut q = Question::custom(prompt, sample, explanation, move |text| {
        let blocks = match parse_int_blocks(text) {
            Ok(b) => b,
            Err(hint) => return unreadable(&hint),
        };
        match finite_mismatch(n, &truth, &blocks) {
            None => Grade {
                correct: true,
                feedback: format!("Correct. {ok_text}"),
            },
            Some(why) => Grade {
                correct: false,
                feedback: format!("Not quite. {why} {ok_text}"),
            },
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Classes in braces, e.g. {1, 4}, {2}, {3}.");
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::{Answer, BlockKind};

    #[test]
    fn congruent_seed_zero_is_not_modulus_one() {
        let (_, _, n) = congruent_parts(0);
        assert!(n >= 2);
    }

    #[test]
    fn finite_classes_prompt_claims_match_the_relation() {
        for seed in 0..600u64 {
            let (n, rel, modulus) = finite_parts(seed);
            let prompt = gen_finite_classes(seed).prompt;
            assert!(!prompt.contains("[1] = [4]"), "seed {seed}");
            assert!(
                prompt.contains(&format!(r"\{{1, \dots, {n}\}}")),
                "seed {seed}"
            );
            match modulus {
                Some(m) => {
                    assert!(prompt.contains(&format!(r"\mod {m}$")), "seed {seed}");
                    for a in 0..n {
                        for b in 0..n {
                            let c = congruent(a as i64 + 1, b as i64 + 1, m).unwrap();
                            assert_eq!(rel.contains(a, b), c, "seed {seed}");
                        }
                    }
                }
                None => {
                    let text = prompt.split("are ").nth(1).unwrap();
                    let list = text.split(". List").next().unwrap();
                    let mut listed: Vec<(usize, usize)> = list
                        .split(", ")
                        .map(|t| {
                            let t = t.trim_matches('$');
                            let (x, y) = t.split_once(r" \sim ").unwrap();
                            (
                                x.parse::<usize>().unwrap() - 1,
                                y.trim_end_matches('$').parse::<usize>().unwrap() - 1,
                            )
                        })
                        .collect();
                    listed.sort_unstable();
                    let mut actual = rel.pairs();
                    actual.sort_unstable();
                    assert_eq!(listed, actual, "seed {seed}");
                }
            }
        }
    }

    #[test]
    fn puzzles_accept_intended_orders_and_reject_wrong_ones() {
        let p = congruence_is_equivalence();
        let order = [
            "reflexive",
            "sym-assume",
            "sym-conclude",
            "trans-assume",
            "trans-add",
            "conclude",
        ];
        assert!(p.check(&order).solved);
        // The three sub-proofs are chained: transitive before symmetric is refused.
        assert!(
            !p.check(&[
                "reflexive",
                "trans-assume",
                "trans-add",
                "sym-assume",
                "sym-conclude",
                "conclude"
            ])
            .solved
        );
        assert!(!p.check(&["reflexive", "sym-assume", "sign-lost"]).solved);
        assert!(
            !p.check(&[
                "reflexive",
                "sym-assume",
                "sym-conclude",
                "trans-assume",
                "multiply",
                "trans-add",
                "conclude"
            ])
            .solved
        );
        assert!(!p.check(&["always-divisible"]).solved);

        let q = classes_and_relation();
        let order = [
            "assume-rel",
            "c-in-a",
            "first-inclusion",
            "c-in-b",
            "second-inclusion",
            "equal",
            "assume-eq",
            "unfold",
        ];
        assert!(q.check(&order).solved);
        // [b] ⊆ [a] before [a] ⊆ [b], and the converse before the forward direction, are refused.
        assert!(
            !q.check(&[
                "assume-rel",
                "c-in-b",
                "second-inclusion",
                "c-in-a",
                "first-inclusion",
                "equal",
                "assume-eq",
                "unfold"
            ])
            .solved
        );
        assert!(
            !q.check(&[
                "assume-eq",
                "unfold",
                "assume-rel",
                "c-in-a",
                "first-inclusion",
                "c-in-b",
                "second-inclusion",
                "equal"
            ])
            .solved
        );
        for d in ["antisymmetry", "wrong-way-round", "inclusion-symmetric"] {
            let mut v: Vec<&str> = order.to_vec();
            v.insert(1, d);
            assert!(!q.check(&v).solved, "{d}");
        }
    }

    #[test]
    fn generators_are_consistent() {
        let seeds = (0..300u64).chain([u64::MAX, u64::MAX - 1]);
        for seed in seeds {
            for g in section().practice {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                assert!(!q.explanation.is_empty());
                assert!(!q.prompt.is_empty());
            }
        }
    }

    #[test]
    fn g21_is_graded_by_the_engine_and_roughly_balanced() {
        let mut yes = 0;
        for seed in (0..400u64).chain([u64::MAX]) {
            let (a, b, n) = congruent_parts(seed);
            assert!((-200..=200).contains(&a) && (-200..=200).contains(&b));
            assert!((1..=30).contains(&n));
            assert_ne!(a, b, "seed {seed}");
            let truth = (a as i128 - b as i128).rem_euclid(n as i128) == 0;
            assert_eq!(congruent(a, b, n), Ok(truth));
            let q = gen_congruent(seed);
            assert_eq!(q.correct_answer(), Answer::Bool(truth), "seed {seed}");
            assert!(q
                .grade(&Answer::Bool(!truth))
                .feedback
                .starts_with("Not quite"));
            if truth {
                yes += 1;
            }
        }
        assert!((140..=260).contains(&yes), "yes = {yes}");
    }

    #[test]
    fn g22_grades_exactly() {
        let mut negative = 0;
        for seed in (0..400u64).chain([u64::MAX]) {
            let (a, n) = canonical_parts(seed);
            if a < 0 {
                negative += 1;
            }
            let q = gen_canonical_rep(seed);
            let r = (a as i128).rem_euclid(n as i128);
            for x in -40i64..=70 {
                let expected = (0..n).contains(&x) && (a as i128 - x as i128) % (n as i128) == 0;
                let g = q.grade_text(&x.to_string());
                assert_eq!(g.correct, expected, "a={a} n={n} x={x}");
                assert_eq!(expected, x as i128 == r);
            }
            // Out-of-range but congruent answers are explained.
            let shifted = r as i64 - n;
            let g = q.grade_text(&shifted.to_string());
            assert!(
                !g.correct && g.feedback.contains("outside"),
                "{}",
                g.feedback
            );
            for junk in ["", "abc", "1e3", "3.5", "99999999999999999999999"] {
                let g = q.grade_text(junk);
                assert!(!g.correct && g.feedback.contains("Could not read"));
            }
        }
        assert!(negative * 100 >= 40 * 401, "negatives: {negative}");
    }

    #[test]
    fn g22_mentions_truncated_remainder() {
        // a = -7, n = 3: Rust's -7 % 3 = -1.
        let seed = (0..1000u64)
            .find(|&s| {
                let (a, n) = canonical_parts(s);
                a < 0 && a % n != 0
            })
            .expect("a seed with a negative remainder");
        let (a, n) = canonical_parts(seed);
        let g = gen_canonical_rep(seed).grade_text(&(a % n).to_string());
        assert!(!g.correct && g.feedback.contains("programming languages"));
    }

    #[test]
    fn g23_grades_exactly() {
        for seed in (0..300u64).chain([u64::MAX]) {
            let (a, n, lo, hi) = members_parts(seed);
            let members = class_in_window(a, n, lo, hi).unwrap();
            assert!(members.len() >= 5, "seed {seed}");
            let q = gen_class_members(seed);
            // Any three distinct members, in any order, are accepted.
            let t = format!("{}, {}, {}", members[2], members[0], members[1]);
            assert!(q.grade_text(&t).correct, "seed {seed} {t}");
            let t = format!(
                "{{{}, {}, {}}}",
                members[members.len() - 1],
                members[1],
                members[3]
            );
            assert!(q.grade_text(&t).correct, "seed {seed} {t}");
            // Wrong: duplicate, too few, too many, outside window, wrong class.
            let m0 = members[0];
            assert!(!q.grade_text(&format!("{m0}, {m0}, {}", members[1])).correct);
            assert!(!q.grade_text(&format!("{m0}, {}", members[1])).correct);
            assert!(
                !q.grade_text(&format!(
                    "{}, {}, {}, {}",
                    members[0], members[1], members[2], members[3]
                ))
                .correct
            );
            let outside = members[0] - n;
            assert!(
                !q.grade_text(&format!("{outside}, {}, {}", members[1], members[2]))
                    .correct
            );
            let off = members[0] + 1;
            let g = q.grade_text(&format!("{off}, {}, {}", members[1], members[2]));
            assert!(
                !g.correct && g.feedback.contains("remainder"),
                "{}",
                g.feedback
            );
            for junk in ["", "a, b, c", "1 2", "1.5, 2, 3"] {
                assert!(!q.grade_text(junk).correct, "{junk:?}");
            }
        }
    }

    #[test]
    fn lesson_cites_every_definition_result_and_example() {
        let mut cites = Vec::new();
        for b in lesson() {
            match &b.kind {
                BlockKind::Definition { .. }
                | BlockKind::Example { .. }
                | BlockKind::Remark(_)
                | BlockKind::Result { .. } => {
                    assert!(b.cite.is_some(), "{:?}", b.kind);
                }
                _ => {}
            }
            if let Some(c) = b.cite {
                if let Some(item) = c.item {
                    cites.push(item);
                }
            }
        }
        for item in [
            "Definition 3.2.0.1",
            "Example 3.2.0.2",
            "Example 3.2.0.3",
            "Definition 3.2.0.4",
            "Definition 3.2.0.5",
            "Example 3.2.0.6",
            "Proposition 3.2.0.7",
            "Example 3.2.0.8",
            "Example 3.2.0.9",
            "Example 3.2.0.10",
            "Proposition 3.2.0.11",
        ] {
            assert!(cites.contains(&item), "{item} is not cited");
        }
    }

    #[test]
    fn class_example_numbers_are_right() {
        // [3] = [19] mod 8; [-9]_8 = [7]_8; [1]_4 ∩ [1]_6 = [1]_12 on a window.
        assert_eq!(congruent(19, 3, 8), Ok(true));
        assert_eq!(canonical_rep(-9, 8), Ok(7));
        for x in -60i64..=60 {
            let both = congruent(x, 1, 4) == Ok(true) && congruent(x, 1, 6) == Ok(true);
            assert_eq!(both, congruent(x, 1, 12) == Ok(true), "x={x}");
            assert!(!(congruent(x, 0, 4) == Ok(true) && congruent(x, 1, 6) == Ok(true)));
        }
        assert_eq!(congruence_quotient(23, 3, 5), Ok(Some(4)));
        assert_eq!(congruence_quotient(-7, 3, 5), Ok(Some(-2)));
        assert_eq!(congruent(12, 4, 5), Ok(false));
        // Fractions: 3·(-8) = 4·(-6), 3·12 = 4·9, 22·12 = 24·11, 2·7 ≠ 5·3.
        assert_eq!(3 * -8, 4 * -6);
        assert_eq!(3 * 12, 4 * 9);
        assert_eq!(22 * 12, 24 * 11);
        assert_ne!(2 * 7, 5 * 3);
    }

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
    }

    #[test]
    fn g24_grades_set_of_sets_exactly() {
        let mut mods = 0;
        for seed in (0..300u64).chain([u64::MAX]) {
            let (n, rel, modulus) = finite_parts(seed);
            mods += usize::from(modulus.is_some());
            assert!(crate::engine::is_equivalence(&rel), "seed {seed}");
            let truth = classes(&rel).unwrap();
            let q = gen_finite_classes(seed);
            let text = |bs: &[Vec<usize>]| {
                bs.iter()
                    .map(|b| {
                        format!(
                            "{{{}}}",
                            b.iter()
                                .map(|x| (x + 1).to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            // Any order of classes and elements, wrapped or not, repeats of a class are fine.
            let mut rev: Vec<Vec<usize>> = truth.blocks().iter().rev().cloned().collect();
            for b in &mut rev {
                b.reverse();
            }
            assert!(q.grade_text(&text(&rev)).correct, "seed {seed}");
            assert!(
                q.grade_text(&format!("{{{}}}", text(&rev).replace("; ", ", ")))
                    .correct
            );
            let dup = format!(
                "{}; {{{}}}",
                text(&rev),
                rev[0]
                    .iter()
                    .map(|x| (x + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            );
            assert!(q.grade_text(&dup).correct, "seed {seed}");
            // Wrong: merge two classes, split a class, move an element, drop one, outside S.
            let blocks = truth.blocks().to_vec();
            if blocks.len() >= 2 {
                let mut merged = blocks.clone();
                let b1 = merged.remove(1);
                merged[0].extend(b1);
                assert!(!q.grade_text(&text(&merged)).correct, "merge {seed}");
                let mut moved = blocks.clone();
                if moved[0].len() >= 1 && moved[1].len() >= 1 {
                    let x = moved[0].remove(0);
                    moved[1].push(x);
                    moved.retain(|b| !b.is_empty());
                    let g = q.grade_text(&text(&moved));
                    assert!(!g.correct, "move {seed}");
                }
                let dropped = &blocks[1..];
                let g = q.grade_text(&text(dropped));
                assert!(
                    !g.correct && g.feedback.contains("missing"),
                    "{}",
                    g.feedback
                );
                let mut overlap = blocks.clone();
                overlap[1].push(blocks[0][0]);
                let g = q.grade_text(&text(&overlap));
                assert!(
                    !g.correct && g.feedback.contains("more than one"),
                    "{}",
                    g.feedback
                );
            }
            let singles: Vec<Vec<usize>> = (0..n).map(|x| vec![x]).collect();
            assert!(!q.grade_text(&text(&singles)).correct || blocks.len() == n);
            let g = q.grade_text(&format!("{}; {{{}}}", text(&blocks), n + 1));
            assert!(
                !g.correct && g.feedback.contains("not an element"),
                "{}",
                g.feedback
            );
            assert!(!q.grade_text(&format!("{}; {{0}}", text(&blocks))).correct);
            assert!(!q.grade_text(&format!("{}; {{}}", text(&blocks))).correct);
            for junk in [
                "", "{", "}", "{{1,2}", "1, 2", "{a}", "{1.5}", "{{}}", "{1,,}x",
            ] {
                let g = q.grade_text(junk);
                assert!(!g.correct, "{junk:?}");
            }
            assert!(q.grade_text("{1,").feedback.contains("Could not read"));
            // extreme integers are plain wrong answers, never a panic
            for big in ["{-9223372036854775808}", "{9223372036854775807}", "{−1}"] {
                let g = q.grade_text(big);
                assert!(!g.correct && g.feedback.contains("not an element"), "{big}");
            }
            // the format example in the prompt must not be the answer
            let example = [vec![0usize, 3], vec![1], vec![2]];
            assert!(!same_partition(truth.blocks(), &example), "seed {seed}");
        }
        assert!(mods > 50 && mods < 250, "both presentations occur: {mods}");
    }
}
