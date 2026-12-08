//! Notes §5.3 Sizes of Infinity (pp. 115-121).
//!
//! Conventions (from the notes): `card(A) = card(B)` is shorthand for "a bijection `A -> B`
//! exists"; `card(A) <= card(B)` means an injection exists; `<` additionally needs "no
//! surjection"; countable means an injection into N exists (so finite sets are countable);
//! hotel rooms start at 1, `alpha` starts at n = 0, the array `a_ij` starts at (1, 1).
//! Everything marked "(our choice)" or "(our addition)" goes beyond the notes. All prose is ours.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, SectionBundle};

use super::s5_3_practice::{gen_alpha, gen_cantor_b, gen_diagonal, gen_zigzag};

pub const SECTION: &str = "5.3";
pub const LAB_DIAGONAL: &str = "fn-diagonal";
pub const LAB_ZIGZAG: &str = "fn-zigzag";
pub const LAB_HOTEL: &str = "fn-hotel";
pub const LAB_CANTOR: &str = "fn-cantor";
pub const PZ_CANTOR: &str = "pz-5.3-cantor";
pub const PZ_ALPHA: &str = "pz-5.3-alpha";
pub const PZ_DIAGONAL: &str = "pz-5.3-diagonal";
pub const PZ_POWER: &str = "pz-5.3-power";
pub const PZ_DISJOINT: &str = "pz-5.3-disjoint";
pub const PZ_SUBSET: &str = "pz-5.3-subset";
pub const PR_ALPHA: &str = "pr-5.3-alpha";
pub const PR_ZIGZAG: &str = "pr-5.3-zigzag";
pub const PR_DIAGONAL: &str = "pr-5.3-diagonal";
pub const PR_CANTOR_B: &str = "pr-5.3-cantorB";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 5,
        chapter_title: "Functions",
        title: "Sizes of Infinity",
        pages: (115, 121),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_HOTEL,
                title: "Hilbert's hotel",
                description: r"Rooms $1, 2, 3, \dots$ are all full. Let one new guest or infinitely many arrive, see which rooms are free, and convert between $n$ and $\alpha(n)$ for the bijection $\alpha \colon \mathbb N \to \mathbb Z$.",
            },
            LabInfo {
                id: LAB_ZIGZAG,
                title: "Zigzag walk",
                description: r"Walk the array $a_{ij}$ along its diagonals, convert between a cell and its place on the path, and switch to $\mathbb Q$ to see the first fractions listed with repeats skipped.",
            },
            LabInfo {
                id: LAB_CANTOR,
                title: "Cantor's theorem by hand",
                description: r"Take $A = \{1, 2, 3\}$ and choose each $f(a) \subseteq A$ with checkboxes. The lab builds $B = \{x \in A : x \notin f(x)\}$ and shows, for every $a$, why $f(a) \neq B$.",
            },
            LabInfo {
                id: LAB_DIAGONAL,
                title: "Diagonal game",
                description: r"Type any finite list of decimals in $[0,1]$. The lab builds a number $y$ that differs from the $n$-th number in its $n$-th digit, so $y$ is on none of your lines, and shows the digit-by-digit check.",
            },
        ],
        puzzles: vec![cantor(), alpha(), diagonal(), power(), disjoint(), subset()],
        practice: vec![
            PracticeGen {
                id: PR_ALPHA,
                title: "Counting the integers",
                generate: gen_alpha,
            },
            PracticeGen {
                id: PR_ZIGZAG,
                title: "Walking the zigzag",
                generate: gen_zigzag,
            },
            PracticeGen {
                id: PR_DIAGONAL,
                title: "Build a missing number",
                generate: gen_diagonal,
            },
            PracticeGen {
                id: PR_CANTOR_B,
                title: "The diagonal set of a map into the power set",
                generate: gen_cantor_b,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        // Block 1: Hilbert's hotel
        Block::heading("Hilbert's hotel"),
        Block::paragraph(
            r"Picture a hotel whose rooms are numbered $1, 2, 3, \dots$ without end, and suppose every room is occupied. A hotel with only finitely many rooms, all full, cannot take one more guest. The infinite hotel can: ask the guest in room $n$ to move to room $n + 1$, for every $n \ge 1$. Nobody loses a room, no two guests share one, and room $1$ is free for the newcomer. The story is credited to Hilbert; the notes cite Gamow for the first written account.",
        )
        .cite(Cite::section(SECTION, 115)),
        Block::paragraph(
            r"Now let infinitely many new guests arrive. Ask the guest in room $n$ to move to room $2n$. Again everybody keeps a room of their own, and the rooms that are now empty are exactly the odd-numbered ones, of which there are infinitely many.",
        )
        .cite(Cite::section(SECTION, 116)),
        Block::remark(
            r"The notes do not say which newcomer gets which odd room. Our choice: number the newcomers $k = 1, 2, 3, \dots$ and give newcomer $k$ room $2k - 1$. Then newcomer $1$ gets room $1$, newcomer $2$ gets room $3$, and every odd room is used exactly once.",
        )
        .our_addition(),
        Block::lab(LAB_HOTEL),
        // Block 2: same cardinality
        Block::definition(
            "Same cardinality",
            r"Sets $A$ and $B$ (finite or not) are said to be of equal size, officially to have the same cardinality, when some function $f \colon A \to B$ is a bijection. In that case we write $\operatorname{card}(A) = \operatorname{card}(B)$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.3.0.1", 116)),
        Block::remark(
            r"The equation sign is shorthand for the sentence “there exists a bijection $A \to B$”. The expression $\operatorname{card}(A)$ on its own is not defined as an object in these notes, so there is nothing like $\aleph_0$ here, and we keep $\lvert A \rvert$ for finite sets only. The notation is justified because “having the same cardinality” is an equivalence relation on sets; the notes leave that check to Exercise 5.3.1.2.",
        )
        .cite(Cite::section(SECTION, 116)),
        // Block 3: phi
        Block::example(
            Some("Dropping zero"),
            r"Let $\phi \colon \mathbb N - \{0\} \to \mathbb N$, $\phi(n) = n - 1$. It is a bijection (its inverse is $m \mapsto m + 1$, the hotel's shift read backwards), so $\operatorname{card}(\mathbb N - \{0\}) = \operatorname{card}(\mathbb N)$. Recall that $0 \in \mathbb N$ in these notes.",
        )
        .cite(Cite::item(SECTION, "Example 5.3.0.2", 116)),
        // Block 4: alpha
        Block::example(
            Some("The integers can be counted"),
            r"Let $\alpha \colon \mathbb N \to \mathbb Z$, $\alpha(n) = (-1)^n \lceil n/2 \rceil$. Here $n$ starts at $0$. The first values are $\alpha(0) = 0$, $\alpha(1) = -1$, $\alpha(2) = 1$, $\alpha(3) = -2$, $\alpha(4) = 2$, $\alpha(5) = -3$, $\alpha(6) = 3$: the integers come out in the order $0, -1, 1, -2, 2, -3, 3, \dots$, with odd inputs going to negative values. The function $\alpha$ is a bijection, so $\operatorname{card}(\mathbb N) = \operatorname{card}(\mathbb Z)$. Since equal cardinality is an equivalence relation, the previous example gives also $\operatorname{card}(\mathbb Z) = \operatorname{card}(\mathbb N - \{0\})$.",
        )
        .cite(Cite::item(SECTION, "Example 5.3.0.3", 116)),
        Block::remark(
            r"Our addition: the inverse of $\alpha$ is $\alpha^{-1}(z) = 2z$ for $z \ge 0$ and $\alpha^{-1}(z) = -2z - 1$ for $z < 0$. The puzzle below proves that $\alpha$ really is a bijection.",
        )
        .our_addition(),
        Block::puzzle(PZ_ALPHA),
        // Block 5: <= and <
        Block::definition(
            "Comparing cardinalities",
            r"If there is an injection $f \colon A \to B$, we write $\operatorname{card}(A) \le \operatorname{card}(B)$. If $\operatorname{card}(A) \le \operatorname{card}(B)$ and there is no surjection $g \colon A \to B$, we write $\operatorname{card}(A) < \operatorname{card}(B)$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.3.0.4", 117)),
        Block::remark(
            r"As with $=$, these symbols abbreviate statements about functions. Notice how strictness is defined: no surjection may exist. Many textbooks ask instead that no bijection exist; we follow the notes, and this is exactly the form that Cantor's theorem below delivers.",
        )
        .cite(Cite::section(SECTION, 117)),
        // Block 6: Schroeder-Bernstein
        Block::result(
            ResultKind::Theorem,
            Some("Schröder–Bernstein"),
            r"Let $A$ and $B$ be sets. If there are injections $f \colon A \to B$ and $g \colon B \to A$, then there is a bijection $\phi \colon A \to B$, that is, $\operatorname{card}(A) = \operatorname{card}(B)$.",
            None,
        )
        .cite(Cite::item(SECTION, "Theorem 5.3.0.5", 117)),
        Block::remark(
            r"The notes state this theorem without proof, and so do we: the proof is beyond these notes. It is what makes the symbol $\le$ behave sensibly, since $\le$ in both directions forces $=$.",
        )
        .cite(Cite::section(SECTION, 117)),
        // Block 7: countable
        Block::definition(
            "Countable",
            r"A set $A$ is countable if $\operatorname{card}(A) \le \operatorname{card}(\mathbb N)$, that is, if there is an injection $A \to \mathbb N$.",
        )
        .cite(Cite::section(SECTION, 117)),
        Block::remark(
            r"By this definition every finite set, and $\varnothing$, is countable: number its elements. The notes do not define “finite”, “infinite” or “countably infinite”. When we want to say that a set is countable and not finite we say that it has the same cardinality as $\mathbb N$ (our wording).",
        )
        .our_addition(),
        // Block 8: lemma
        Block::result(
            ResultKind::Lemma,
            None,
            r"Let $A_1, A_2, A_3, \dots$ be countable sets. Then $\bigcup_{i=1}^{\infty} A_i$ is countable.",
            Some(
                r"Step 1: make the sets disjoint. Put $A'_1 = A_1$ and $A'_n = A_n - (A_1 \cup \dots \cup A_{n-1})$ for $n \ge 2$. Each $A'_n \subseteq A_n$, so $\bigcup A'_i \subseteq \bigcup A_i$. Conversely, let $x \in \bigcup A_i$ and let $k$ be the least index with $x \in A_k$. Then $x$ lies in none of $A_1, \dots, A_{k-1}$, so $x \in A'_k$. Hence the two unions are equal. The sets $A'_i$ are pairwise disjoint (for $i < j$ the set $A'_j$ avoids $A_i \supseteq A'_i$), and each is countable, as a subset of the countable set $A_i$ (Exercise 5.3.1.3). Step 2: arrange the elements in an array. Because $A'_i$ is countable, there is an injection $g_i \colon A'_i \to \mathbb N$. Write $a_{ij}$ for the element $x$ of $A'_i$ with $g_i(x) = j - 1$, if there is one; row $i$ then lists $A'_i$ without repetition, with gaps wherever no element exists (the notes simply write $A_i = \{a_{i1}, a_{i2}, \dots\}$; gaps are harmless). Step 3: walk through the array. Number the cells $(i, j)$ along the zigzag path $(1,1), (1,2), (2,1), (3,1), (2,2), (1,3), (1,4), \dots$, which assigns $a_{11} \mapsto 1$, $a_{12} \mapsto 2$, $a_{21} \mapsto 3$, $a_{31} \mapsto 4$, $a_{22} \mapsto 5$, $a_{13} \mapsto 6$, and so on. The path visits the cells with $i + j = 2$, then those with $i + j = 3$, and so on, so every cell receives a number. Each element of $\bigcup A_i$ sits in exactly one cell (the sets are disjoint, each row has no repeats), and different cells get different numbers, so this map $\bigcup A_i \to \mathbb N$ is injective. Therefore $\operatorname{card}(\bigcup A_i) \le \operatorname{card}(\mathbb N)$.",
            ),
        )
        .cite(Cite::item(SECTION, "Lemma 5.3.0.6", 117)),
        Block::puzzle(PZ_DISJOINT),
        Block::puzzle(PZ_SUBSET),
        Block::remark(
            r"Our addition: a closed form for the zigzag. For the cell $(i, j)$ put $s = i + j$. Then the number assigned to the cell is given below. For example $(2, 3)$ has $s = 5$, which is odd, so its number is $\frac{3 \cdot 4}{2} + 2 = 8$. Cells with $s$ odd are walked with $i$ increasing, cells with $s$ even with $j$ increasing.",
        )
        .our_addition(),
        Block::display_math(
            r"\frac{(s-2)(s-1)}{2} + \begin{cases} i & \text{if } s \text{ is odd,} \\ j & \text{if } s \text{ is even.} \end{cases}",
        ),
        Block::lab(LAB_ZIGZAG),
        // Block 9: Q countable
        Block::result(
            ResultKind::Proposition,
            None,
            r"$\mathbb Q$ is countable.",
            Some(
                r"For each $m \ge 1$ let $A_m$ be the fractions with denominator $m$, listed as $\frac{0}{m}, \frac{1}{m}, \frac{-1}{m}, \frac{2}{m}, \frac{-2}{m}, \dots, \frac{n}{m}, \frac{-n}{m}, \dots$. Each $A_m$ is countable, because numbering its entries $1, 2, 3, \dots$ in this order gives an injection into $\mathbb N$. Every rational number can be written $p/q$ with integers $p$ and $q \ge 1$, and then it lies in $A_q$, so $\bigcup_{m \ge 1} A_m = \mathbb Q$. By Lemma 5.3.0.6 the union is countable, so $\mathbb Q$ is countable.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.3.0.7", 119)),
        Block::remark(
            r"Our choice, for an explicit listing: the row order here puts the positive fraction before the negative one ($0, 1, -1, 2, -2, \dots$), the opposite of the order of $\alpha$. The rows overlap ($0$ is in every row, and $\frac11 = \frac22$); the first step of the Lemma's proof removes such repeats. To list $\mathbb Q$ concretely we run the zigzag over the array with row $m$ and column $j$, and skip every value already seen. This produces $0, 1, \frac12, -1, 2, -\frac12, \frac13, \frac14, -\frac13, -2, 3, \frac23, -\frac14, \frac15, \dots$",
        )
        .our_addition(),
        // Block 10: uncountable
        Block::definition(
            "Uncountable",
            r"A set that is not countable is called uncountable.",
        )
        .cite(Cite::item(SECTION, "Definition 5.3.0.8", 120)),
        // Block 11: R uncountable
        Block::result(
            ResultKind::Theorem,
            None,
            r"$\mathbb R$ is uncountable.",
            Some(
                r"Suppose $\mathbb R$ were countable. Its subset $[0,1]$ would be countable too (Exercise 5.3.1.3). That set has infinitely many elements, so we could list all of its elements, without repetition, as $x_1, x_2, x_3, \dots$ (our wording of the step from “injection into $\mathbb N$” to “list”: order the elements by their numbers). Write each as a base 10 decimal, $x_n = 0.d_{n1} d_{n2} d_{n3} \dots$, fixing one expansion for each (the number $1$ is written $0.999\dots$). Now build $y = 0.y_1 y_2 y_3 \dots$ by choosing, for every $n$, a digit $y_n$ that is neither $0$ nor $9$ and is different from the diagonal digit $d_{nn}$ (the printed notes mention only the digits of the first number here; the $n$-th digit of $x_n$ is what is meant). Then $y \in [0,1]$. A number can have two decimal expansions only if one of them ends in all $0$s and the other in all $9$s; the digits of $y$ are never $0$ or $9$, so $y$ has exactly one expansion, and that expansion differs from the chosen expansion of $x_n$ in place $n$. Hence $y \ne x_n$ for every $n$, so $y$ is not on the list, contradicting that the list contains all of $[0,1]$. Therefore $[0,1]$ is uncountable, and so is $\mathbb R$.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 5.3.0.9", 120)),
        Block::example(
            Some("Choosing the digits of y"),
            r"Any rule that avoids $0$, $9$ and the diagonal digit works. Our choice: $y_n = 5$, except $y_n = 4$ when the diagonal digit is $5$. For the list $0.1234\dots$, $0.5555\dots$, $0.9090\dots$, $0.0000\dots$ the diagonal digits are $1, 5, 9, 0$, so $y = 0.5455\dots$ As a check, $y$ differs from the second number in place $2$ ($4$ against $5$).",
        )
        .our_addition(),
        Block::remark(
            r"Why ban $0$ and $9$? Because $0.1000\dots = 0.0999\dots$: two different digit strings can name the same real number, and then “differs in place $n$” would not prove “is a different number”. With digits only from $1$ to $8$ the number $y$ has a single expansion, and the check is sound.",
        )
        .our_addition(),
        Block::puzzle(PZ_DIAGONAL),
        Block::lab(LAB_DIAGONAL),
        // Block 13: power set recall
        Block::definition(
            "Power set (recalled)",
            r"For a set $X$, the power set is $\mathcal P(X) := \{A : A \subseteq X\}$, the set of all subsets of $X$.",
        )
        .cite(Cite::item("2.1", "Definition 2.1.0.10", 51)),
        Block::paragraph(
            r"For a finite set with $\lvert X \rvert = n$ we have $\lvert \mathcal P(X) \rvert = 2^n$: each element is either in a subset or not.",
        )
        .cite(Cite::item("2.1", "Proposition 2.1.0.11", 51)),
        // Block 14: P(A ∩ B)
        Block::result(
            ResultKind::Proposition,
            None,
            r"For all sets $A$ and $B$, $\mathcal P(A \cap B) = \mathcal P(A) \cap \mathcal P(B)$.",
            Some(
                r"($\subseteq$) Let $X \in \mathcal P(A \cap B)$, that is, $X \subseteq A \cap B$. Every element of $X$ is then in $A$ and in $B$, so $X \subseteq A$ and $X \subseteq B$. Thus $X \in \mathcal P(A)$ and $X \in \mathcal P(B)$. ($\supseteq$) The notes write out only the first inclusion; here is the second. Let $X \in \mathcal P(A) \cap \mathcal P(B)$, so $X \subseteq A$ and $X \subseteq B$. For any $x \in X$ we get $x \in A$ and $x \in B$, hence $x \in A \cap B$. So $X \subseteq A \cap B$, that is, $X \in \mathcal P(A \cap B)$. Both inclusions hold, so the sets are equal.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.3.0.10", 120)),
        Block::puzzle(PZ_POWER),
        // Block 15: finite case, question
        Block::paragraph(
            r"Can a set have the same cardinality as its power set? For a finite set with $n$ elements the answer is no, since $2^n > n$ (this inequality is our remark; the notes do not state it). Cantor's theorem shows that the power set is strictly bigger for every set, finite or infinite.",
        )
        .cite(Cite::section(SECTION, 120)),
        // Block 16: Cantor
        Block::result(
            ResultKind::Theorem,
            Some("Cantor's theorem"),
            r"Let $A$ be a set and $f \colon A \to \mathcal P(A)$ any function. Then $f$ is not surjective. Consequently $\operatorname{card}(A) < \operatorname{card}(\mathcal P(A))$.",
            Some(
                r"Define $B := \{x \in A : x \notin f(x)\}$. Since $B \subseteq A$, we have $B \in \mathcal P(A)$. We claim no $a \in A$ has $f(a) = B$. Suppose $f(a) = B$ for some $a \in A$. If $a \in B$, then by the definition of $B$ we get $a \notin f(a) = B$, a contradiction. If $a \notin B$, then $a$ fails the condition defining $B$, so $a \in f(a) = B$, a contradiction again. Either way we are stuck, so $B$ is not a value of $f$ and $f$ is not surjective. For the second sentence we also need $\operatorname{card}(A) \le \operatorname{card}(\mathcal P(A))$. The map $h \colon A \to \mathcal P(A)$, $h(x) = \{x\}$, is an injection: if $\{x\} = \{y\}$ then $x \in \{y\}$, so $x = y$ (this is also Exercise 5.3.1.1). With no surjection from $A$ to $\mathcal P(A)$ at all, Definition 5.3.0.4 gives the strict inequality.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 5.3.0.11", 121)),
        Block::remark(
            r"The notes start this proof by assuming $A$ is infinite, but the argument never uses it, so we state the theorem for every set. For $A = \varnothing$ it says that the empty function into $\mathcal P(\varnothing) = \{\varnothing\}$ misses the element $\varnothing$.",
        )
        .cite(Cite::section(SECTION, 121)),
        Block::lab(LAB_CANTOR),
        Block::puzzle(PZ_CANTOR),
        // Block 17: no largest infinity
        Block::remark(
            r"Applying Cantor's theorem again and again gives $\operatorname{card}(\mathbb R) < \operatorname{card}(\mathcal P(\mathbb R)) < \operatorname{card}(\mathcal P(\mathcal P(\mathbb R))) < \cdots$. There is no largest size of infinity.",
        )
        .cite(Cite::section(SECTION, 121)),
        Block::heading("Try it yourself"),
        Block::practice(PR_ALPHA),
        Block::practice(PR_ZIGZAG),
        Block::practice(PR_DIAGONAL),
    ]
}

fn cantor() -> Puzzle {
    Puzzle {
        id: PZ_CANTOR,
        title: "Cantor's diagonal set is missed",
        claim: r"For every set $A$, no function $f \colon A \to \mathcal P(A)$ is surjective.",
        cite: Some(Cite::item(SECTION, "Theorem 5.3.0.11", 121)),
        steps: vec![
            Step {
                id: "setup",
                text: r"Let $A$ be any set and $f \colon A \to \mathcal P(A)$ any function.",
                after: &[],
            },
            Step {
                id: "define",
                text: r"Define $B := \{x \in A : x \notin f(x)\}$.",
                after: &["setup"],
            },
            Step {
                id: "in-power",
                text: r"Since $B \subseteq A$, we have $B \in \mathcal P(A)$, so $B$ is a possible value of $f$.",
                after: &["define"],
            },
            Step {
                id: "suppose",
                text: r"Suppose, for contradiction, that $f(a) = B$ for some $a \in A$.",
                after: &["define"],
            },
            Step {
                id: "case-in",
                text: r"Case $a \in B$: by the definition of $B$ we get $a \notin f(a) = B$, contradicting $a \in B$.",
                after: &["suppose"],
            },
            Step {
                id: "case-out",
                text: r"Case $a \notin B$: then $a$ fails the condition defining $B$, so $a \in f(a) = B$, contradicting $a \notin B$.",
                after: &["suppose"],
            },
            Step {
                id: "conclude",
                text: r"Both cases are impossible, so no $a$ has $f(a) = B$. Thus $B \in \mathcal P(A)$ is not a value of $f$, and $f$ is not surjective.",
                after: &["case-in", "case-out", "in-power"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "wrong-b",
                text: r"Define $B := \{x \in A : x \in f(x)\}$.",
                why: r"This set can be a value of $f$: take $A = \{1\}$ and $f(1) = \{1\}$; then $B = \{1\} = f(1)$. The diagonal set must collect the elements that are not in their own image.",
            },
            Distractor {
                id: "bigger",
                text: r"Since $A$ is infinite, $\mathcal P(A)$ has more elements than $A$, so $f$ cannot be onto.",
                why: r"This assumes what is to be proved. For infinite sets “has more elements” is exactly what Definition 5.3.0.4 and the theorem are about; the proof must exhibit a missed element.",
            },
            Distractor {
                id: "not-injective",
                text: r"Hence $f$ is not injective.",
                why: r"The theorem is about surjectivity. An injection $x \mapsto \{x\}$ from $A$ to $\mathcal P(A)$ exists, so $f$ may well be injective.",
            },
        ],
    }
}

fn alpha() -> Puzzle {
    Puzzle {
        id: PZ_ALPHA,
        title: "The integers can be counted",
        claim: r"The function $\alpha \colon \mathbb N \to \mathbb Z$, $\alpha(n) = (-1)^n \lceil n/2 \rceil$, is a bijection.",
        cite: Some(Cite::item(SECTION, "Example 5.3.0.3", 116)),
        steps: vec![
            Step {
                id: "values",
                text: r"Compute: $\alpha(0) = 0$, $\alpha(2k) = k$ and $\alpha(2k - 1) = -k$ for $k \ge 1$. So even inputs give values $\ge 0$ and odd inputs give values $< 0$.",
                after: &[],
            },
            Step {
                id: "inj-assume",
                text: r"Injective: let $m, n \in \mathbb N$ with $\alpha(m) = \alpha(n)$.",
                after: &["values"],
            },
            Step {
                id: "inj-parity",
                text: r"The common value is either $\ge 0$ or $< 0$, so $m$ and $n$ are both even or both odd.",
                after: &["inj-assume"],
            },
            Step {
                id: "inj-done",
                text: r"If both are even, $m/2 = n/2$; if both are odd, $-(m+1)/2 = -(n+1)/2$. Either way $m = n$.",
                after: &["inj-parity"],
            },
            Step {
                id: "surj-assume",
                text: r"Surjective: let $z \in \mathbb Z$ be arbitrary.",
                after: &["values"],
            },
            Step {
                id: "surj-nonneg",
                text: r"If $z \ge 0$, take $p = 2z \in \mathbb N$. Then $\alpha(p) = z$.",
                after: &["surj-assume"],
            },
            Step {
                id: "surj-neg",
                text: r"If $z < 0$, take $p = -2z - 1 \in \mathbb N$; it is odd, equal to $2k - 1$ with $k = -z \ge 1$. Then $\alpha(p) = -k = z$.",
                after: &["surj-assume"],
            },
            Step {
                id: "conclude",
                text: r"So $\alpha$ is injective and surjective, hence a bijection, and $\operatorname{card}(\mathbb N) = \operatorname{card}(\mathbb Z)$.",
                after: &["inj-done", "surj-nonneg", "surj-neg"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "converse",
                text: r"Assume $m = n$. Then $\alpha(m) = \alpha(n)$, so $\alpha$ is injective.",
                why: r"This is the wrong direction. Every function sends equal inputs to equal outputs; injectivity means equal outputs force equal inputs.",
            },
            Distractor {
                id: "wrong-preimage",
                text: r"If $z < 0$, take $p = -2z$.",
                why: r"Then $p$ is even and $\alpha(p) = -z > 0$, which is not $z$. A negative value $z$ needs an odd input, namely $-2z - 1$.",
            },
            Distractor {
                id: "inclusion",
                text: r"Since $\mathbb N \subseteq \mathbb Z$, the inclusion map is a bijection from $\mathbb N$ to $\mathbb Z$.",
                why: r"The inclusion is injective but not surjective: $-1$ is never hit. (It is also not the map $\alpha$.)",
            },
        ],
    }
}

fn diagonal() -> Puzzle {
    Puzzle {
        id: PZ_DIAGONAL,
        title: "The reals cannot be listed",
        claim: r"$\mathbb R$ is uncountable.",
        cite: Some(Cite::item(SECTION, "Theorem 5.3.0.9", 120)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Suppose, for contradiction, that $\mathbb R$ is countable.",
                after: &[],
            },
            Step {
                id: "subset",
                text: r"Then its subset $[0,1]$ is countable too, since a subset of a countable set is countable (also Exercise 5.3.1.3).",
                after: &["assume"],
            },
            Step {
                id: "list",
                text: r"As $[0,1]$ is infinite, list all its elements as $x_1, x_2, x_3, \dots$ and fix a decimal expansion $x_n = 0.d_{n1} d_{n2} d_{n3} \dots$ of each.",
                after: &["subset"],
            },
            Step {
                id: "fact",
                text: r"Recall: a real number has two decimal expansions only if one of them ends in all $0$s and the other in all $9$s.",
                after: &[],
            },
            Step {
                id: "choose",
                text: r"For each $n$ choose a digit $y_n \in \{1, \dots, 8\}$ with $y_n \ne d_{nn}$.",
                after: &["list"],
            },
            Step {
                id: "build",
                text: r"Let $y = 0.y_1 y_2 y_3 \dots$; then $y \in [0,1]$.",
                after: &["choose"],
            },
            Step {
                id: "differ",
                text: r"The digits of $y$ are never $0$ or $9$, so $y$ has only one expansion, and it differs from the expansion of $x_n$ at place $n$. Hence $y \ne x_n$ for every $n$.",
                after: &["build", "fact"],
            },
            Step {
                id: "conclude",
                text: r"So $y \in [0,1]$ is not on the list, contradicting that the list contains all of $[0,1]$. Hence $[0,1]$, and therefore $\mathbb R$, is uncountable.",
                after: &["differ"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "plus-one",
                text: r"For each $n$ choose $y_n = d_{nn} + 1$.",
                why: r"If $d_{nn} = 9$ this is not a digit, and the rule can produce $0$s or $9$s, which allow two expansions of the same number; then differing in place $n$ would not prove $y \ne x_n$.",
            },
            Distractor {
                id: "first-number",
                text: r"For each $n$ choose $y_n \ne d_{1n}$, a digit different from the $n$-th digit of the first number.",
                why: r"This compares with the first number only. To separate $y$ from $x_n$ we must differ from $x_n$ itself, at place $n$; the diagonal digit is $d_{nn}$.",
            },
            Distractor {
                id: "dense",
                text: r"Since $\mathbb Q$ is countable and dense in $\mathbb R$, the set $\mathbb R$ is countable as well.",
                why: r"Density does not transfer countability: the argument would prove the false statement we are refuting.",
            },
        ],
    }
}

fn power() -> Puzzle {
    Puzzle {
        id: PZ_POWER,
        title: "The power set of an intersection",
        claim: r"For all sets $A$ and $B$, $\mathcal P(A \cap B) = \mathcal P(A) \cap \mathcal P(B)$.",
        cite: Some(Cite::item(SECTION, "Proposition 5.3.0.10", 120)),
        steps: vec![
            Step {
                id: "plan",
                text: r"Two sets are equal when each is a subset of the other, so we prove both inclusions.",
                after: &[],
            },
            Step {
                id: "sub-take",
                text: r"($\subseteq$) Let $X \in \mathcal P(A \cap B)$, that is, $X \subseteq A \cap B$.",
                after: &["plan"],
            },
            Step {
                id: "sub-both",
                text: r"Since $A \cap B \subseteq A$ and $A \cap B \subseteq B$, we get $X \subseteq A$ and $X \subseteq B$.",
                after: &["sub-take"],
            },
            Step {
                id: "sub-done",
                text: r"So $X \in \mathcal P(A)$ and $X \in \mathcal P(B)$, that is, $X \in \mathcal P(A) \cap \mathcal P(B)$.",
                after: &["sub-both"],
            },
            Step {
                id: "sup-take",
                text: r"($\supseteq$) Let $Y \in \mathcal P(A) \cap \mathcal P(B)$, so $Y \subseteq A$ and $Y \subseteq B$.",
                after: &["plan"],
            },
            Step {
                id: "sup-elem",
                text: r"Let $x \in Y$. Then $x \in A$ and $x \in B$, so $x \in A \cap B$.",
                after: &["sup-take"],
            },
            Step {
                id: "sup-done",
                text: r"Hence $Y \subseteq A \cap B$, that is, $Y \in \mathcal P(A \cap B)$.",
                after: &["sup-elem"],
            },
            Step {
                id: "conclude",
                text: r"Both inclusions hold, so $\mathcal P(A \cap B) = \mathcal P(A) \cap \mathcal P(B)$.",
                after: &["sub-done", "sup-done"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "element-for-subset",
                text: r"Let $x \in A \cap B$. Then $x \in \mathcal P(A \cap B)$.",
                why: r"the elements of $\mathcal P(A \cap B)$ are subsets of $A \cap B$, not elements of it. For $A = B = \{1\}$ we have $1 \in A \cap B$ but $1 \notin \mathcal P(A \cap B) = \{\varnothing, \{1\}\}$.",
            },
            Distractor {
                id: "union-version",
                text: r"The same argument shows $\mathcal P(A \cup B) = \mathcal P(A) \cup \mathcal P(B)$.",
                why: r"that statement is false: for $A = \{1\}$ and $B = \{2\}$ the set $\{1, 2\}$ is in $\mathcal P(A \cup B)$ but in neither $\mathcal P(A)$ nor $\mathcal P(B)$. The step $X \subseteq A$ and $X \subseteq B$ has no analogue for a union.",
            },
            Distractor {
                id: "type-error",
                text: r"So $\{Y\} \subseteq A \cap B$.",
                why: r"$\{Y\}$ is a set whose only element is the set $Y$; its element $Y$ need not lie in $A \cap B$. The correct conclusion is $Y \subseteq A \cap B$.",
            },
        ],
    }
}

fn disjoint() -> Puzzle {
    Puzzle {
        id: PZ_DISJOINT,
        title: "Making the sets disjoint keeps the union",
        claim: r"Let $A_1, A_2, \dots$ be sets, $A'_1 := A_1$ and $A'_n := A_n - (A_1 \cup \dots \cup A_{n-1})$ for $n \ge 2$. Then $\bigcup_{i \ge 1} A_i = \bigcup_{i \ge 1} A'_i$.",
        cite: Some(Cite::item(SECTION, "Lemma 5.3.0.6", 117)),
        steps: vec![
            Step {
                id: "plan",
                text: r"We prove both inclusions.",
                after: &[],
            },
            Step {
                id: "easy",
                text: r"($\supseteq$) For every $i$ we have $A'_i \subseteq A_i$, so $\bigcup A'_i \subseteq \bigcup A_i$.",
                after: &["plan"],
            },
            Step {
                id: "take-x",
                text: r"($\subseteq$) Let $x \in \bigcup A_i$.",
                after: &["plan"],
            },
            Step {
                id: "least",
                text: r"The indices $i$ with $x \in A_i$ form a nonempty set of positive integers, so there is a least one, $k$.",
                after: &["take-x"],
            },
            Step {
                id: "props",
                text: r"Then $x \in A_k$, and $x \notin A_i$ for every $i < k$, that is, $x \notin A_1 \cup \dots \cup A_{k-1}$.",
                after: &["least"],
            },
            Step {
                id: "in-prime",
                text: r"Hence $x \in A_k - (A_1 \cup \dots \cup A_{k-1}) = A'_k$ (for $k = 1$ this reads $x \in A_1 = A'_1$).",
                after: &["props"],
            },
            Step {
                id: "in-union",
                text: r"So $x \in \bigcup A'_i$, which shows $\bigcup A_i \subseteq \bigcup A'_i$.",
                after: &["in-prime"],
            },
            Step {
                id: "conclude",
                text: r"Both inclusions hold, so the two unions are equal.",
                after: &["easy", "in-union"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "largest",
                text: r"Let $k$ be the largest index with $x \in A_k$.",
                why: r"such a largest index need not exist (if $x$ lies in infinitely many $A_i$ there is none), and even if it does, nothing says $x$ avoids $A_1, \dots, A_{k-1}$, which is what membership in $A'_k$ needs. Well-ordering gives a least index.",
            },
            Distractor {
                id: "assume-disjoint",
                text: r"Since the $A_i$ are pairwise disjoint, $A'_i = A_i$ for every $i$.",
                why: r"the sets $A_i$ are not assumed disjoint: making them disjoint is the purpose of the construction. For $A_1 = A_2 = \{0\}$ we get $A'_2 = \varnothing \ne A_2$.",
            },
            Distractor {
                id: "every-index",
                text: r"Then $x \in A'_i$ for every $i$.",
                why: r"wrong quantifier: $x$ lies in $A'_k$ for the one least index $k$ and in no other $A'_i$ (for $i > k$ it is removed because it is in $A_k$).",
            },
        ],
    }
}

fn subset() -> Puzzle {
    Puzzle {
        id: PZ_SUBSET,
        title: "A subset of a countable set is countable",
        claim: r"Let $A$ be countable and $S \subseteq A$. Then $S$ is countable. (Also Exercise 5.3.1.3; the proof of Theorem 5.3.0.9 uses it.)",
        cite: Some(Cite::item(SECTION, "Exercise 5.3.1.3", 121)),
        steps: vec![
            Step {
                id: "take",
                text: r"Let $A$ be countable and let $S \subseteq A$.",
                after: &[],
            },
            Step {
                id: "inj",
                text: r"Countable means there is an injection $f \colon A \to \mathbb N$; fix one.",
                after: &["take"],
            },
            Step {
                id: "define",
                text: r"Define $g \colon S \to \mathbb N$ by $g(s) := f(s)$ (the restriction of $f$ to $S$).",
                after: &["inj"],
            },
            Step {
                id: "is-function",
                text: r"This makes sense, because every $s \in S$ lies in $A$, so $f(s)$ is defined; and $g$ is a function because $f$ is.",
                after: &["define"],
            },
            Step {
                id: "inj-assume",
                text: r"Let $s, t \in S$ with $g(s) = g(t)$.",
                after: &["is-function"],
            },
            Step {
                id: "inj-done",
                text: r"Then $f(s) = f(t)$, so $s = t$ because $f$ is injective. Hence $g$ is injective.",
                after: &["inj-assume"],
            },
            Step {
                id: "conclude",
                text: r"So $\operatorname{card}(S) \le \operatorname{card}(\mathbb N)$, that is, $S$ is countable.",
                after: &["is-function", "inj-done"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "surjection",
                text: r"Since $S \subseteq A$, there is a surjection $A \to S$, so $S$ is countable.",
                why: r"for $S = \varnothing \ne A$ there is no surjection $A \to S$ at all, and even when one exists this skips the argument: countability is defined through an injection into $\mathbb N$, which the proof must build.",
            },
            Distractor {
                id: "finite",
                text: r"The set $S$ is finite, so it is countable.",
                why: r"$S$ need not be finite: the even numbers form an infinite subset of the countable set $\mathbb N$. The proof must work for every subset.",
            },
            Distractor {
                id: "converse",
                text: r"If $s = t$ then $g(s) = g(t)$, so $g$ is injective.",
                why: r"this is the converse of injectivity and is true for every function. Injectivity means $g(s) = g(t)$ implies $s = t$.",
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All permutations of `items` (small inputs only).
    fn perms(items: &[&'static str]) -> Vec<Vec<&'static str>> {
        if items.len() <= 1 {
            return vec![items.to_vec()];
        }
        let mut out = Vec::new();
        for i in 0..items.len() {
            let mut rest = items.to_vec();
            let x = rest.remove(i);
            for mut p in perms(&rest) {
                p.insert(0, x);
                out.push(p);
            }
        }
        out
    }

    #[test]
    fn cantor_puzzle_accepts_exactly_the_valid_orders() {
        // setup, define first; "B in P(A)" may come anywhere after define and before the
        // conclusion; the supposition precedes both cases; the conclusion is last.
        let c = cantor();
        let steps = c.intended_order();
        let pos = |o: &[&str], id: &str| o.iter().position(|x| *x == id).unwrap();
        let valid = |o: &[&str]| {
            pos(o, "setup") == 0
                && pos(o, "define") == 1
                && pos(o, "suppose") < pos(o, "case-in")
                && pos(o, "suppose") < pos(o, "case-out")
                && pos(o, "conclude") == 6
        };
        let all = perms(&steps);
        let mut n = 0;
        for o in &all {
            assert_eq!(c.check(o).solved, valid(o), "{o:?}");
            n += usize::from(valid(o));
        }
        assert_eq!(n, 8);
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let c = cantor();
        assert!(
            c.check(&["setup", "define", "in-power", "suppose", "case-out", "case-in", "conclude"])
                .solved
        );
        assert!(!c.check(&["setup", "wrong-b"]).solved);
        assert!(!c.check(&["conclude", "setup"]).solved);
        let a = alpha();
        assert!(
            a.check(&[
                "values",
                "surj-assume",
                "surj-neg",
                "surj-nonneg",
                "inj-assume",
                "inj-parity",
                "inj-done",
                "conclude"
            ])
            .solved
        );
        assert!(!a.check(&["values", "converse"]).solved);
        let d = diagonal();
        assert!(
            d.check(&["fact", "assume", "subset", "list", "choose", "build", "differ", "conclude"])
                .solved
        );
        assert!(
            d.check(&["assume", "subset", "list", "choose", "build", "fact", "differ", "conclude"])
                .solved
        );
        assert!(!d.check(&["assume", "plus-one"]).solved);
    }

    #[test]
    fn power_disjoint_subset_accept_every_valid_order() {
        // The two inclusions of the power-set proof use different letters (X and Y), so any
        // interleaving is a valid proof; the easy inclusion of the disjoint proof binds nothing.
        let p = power();
        let sub_first = [
            "plan", "sub-take", "sub-both", "sub-done", "sup-take", "sup-elem", "sup-done",
            "conclude",
        ];
        let sup_first = [
            "plan", "sup-take", "sup-elem", "sup-done", "sub-take", "sub-both", "sub-done",
            "conclude",
        ];
        assert!(p.check(&sub_first).solved);
        assert!(p.check(&sup_first).solved);
        assert_eq!(crate::content::accepted_orders(&p).len(), 20);
        assert!(!p.check(&["plan", "sub-take", "type-error"]).solved);
        assert!(!p.check(&["sub-take", "plan"]).solved);
        let d = disjoint();
        assert!(
            d.check(&[
                "plan", "easy", "take-x", "least", "props", "in-prime", "in-union", "conclude"
            ])
            .solved
        );
        assert!(
            d.check(&[
                "plan", "take-x", "least", "props", "in-prime", "in-union", "easy", "conclude"
            ])
            .solved
        );
        assert_eq!(crate::content::accepted_orders(&d).len(), 6);
        assert!(!d.check(&["plan", "take-x", "largest"]).solved);
        assert!(!d.check(&["plan", "take-x", "props", "least"]).solved);
        let s = subset();
        assert_eq!(
            crate::content::accepted_orders(&s),
            vec![vec![
                "take",
                "inj",
                "define",
                "is-function",
                "inj-assume",
                "inj-done",
                "conclude"
            ]]
        );
        assert!(!s.check(&["take", "inj", "converse"]).solved);
        assert!(!s.check(&["take", "define", "inj"]).solved);
    }

    #[test]
    fn section_is_valid() {
        assert!(
            section().problems().is_empty(),
            "{:?}",
            section().problems()
        );
    }

    #[test]
    fn ids_are_unique_and_embeds_present() {
        let s = section();
        assert_eq!(s.id, "5.3");
        assert_eq!(s.title, "Sizes of Infinity");
        let embedded: Vec<String> = s
            .lesson
            .iter()
            .filter_map(|b| match b.kind {
                dm_kit::BlockKind::Lab(i)
                | dm_kit::BlockKind::Puzzle(i)
                | dm_kit::BlockKind::Practice(i) => Some(i.to_string()),
                _ => None,
            })
            .collect();
        for id in [
            "fn-hotel",
            "fn-cantor",
            "fn-diagonal",
            "pz-5.3-cantor",
            "pz-5.3-alpha",
            "pz-5.3-diagonal",
            "pz-5.3-power",
            "pz-5.3-disjoint",
            "pz-5.3-subset",
            "pr-5.3-alpha",
            "pr-5.3-zigzag",
            "pr-5.3-diagonal",
        ] {
            assert!(embedded.iter().any(|e| e == id), "{id} not embedded");
        }
        let mut seen = std::collections::BTreeSet::new();
        for id in s
            .labs
            .iter()
            .map(|l| l.id)
            .chain(s.puzzles.iter().map(|p| p.id))
            .chain(s.practice.iter().map(|g| g.id))
        {
            assert!(seen.insert(id), "duplicate id {id}");
        }
    }

    #[test]
    fn lesson_covers_every_numbered_result() {
        let cites: Vec<String> = section()
            .lesson
            .iter()
            .filter_map(|b| b.cite.map(|c| c.render()))
            .collect();
        for want in [
            "Notes §5.3, Definition 5.3.0.1 (p. 116)",
            "Notes §5.3, Example 5.3.0.2 (p. 116)",
            "Notes §5.3, Example 5.3.0.3 (p. 116)",
            "Notes §5.3, Definition 5.3.0.4 (p. 117)",
            "Notes §5.3, Theorem 5.3.0.5 (p. 117)",
            "Notes §5.3, Lemma 5.3.0.6 (p. 117)",
            "Notes §5.3, Proposition 5.3.0.7 (p. 119)",
            "Notes §5.3, Definition 5.3.0.8 (p. 120)",
            "Notes §5.3, Theorem 5.3.0.9 (p. 120)",
            "Notes §5.3, Proposition 5.3.0.10 (p. 120)",
            "Notes §5.3, Theorem 5.3.0.11 (p. 121)",
            "Notes §5.3 (p. 117)",
        ] {
            assert!(cites.iter().any(|c| c == want), "missing {want}");
        }
    }

    #[test]
    fn every_content_block_is_cited_or_ours() {
        for b in section().lesson {
            use dm_kit::BlockKind::*;
            let needs = matches!(
                b.kind,
                Definition { .. } | Result { .. } | Example { .. } | Paragraph(_)
            );
            if needs {
                assert!(b.cite.is_some() || b.ours, "uncited block: {:?}", b.kind);
            }
        }
    }
}
