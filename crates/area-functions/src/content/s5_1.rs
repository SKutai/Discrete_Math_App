//! Notes §5.1 Function Basics (pp. 105-110).
//!
//! Conventions (from the notes): a function is a total, well-defined relation
//! (Definition 5.1.0.1); domain and codomain are part of the data; `Im f = R(f)`;
//! 0 is a natural number. All prose is ours.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, SectionBundle};

use super::s5_1_practice::{gen_classify, gen_collision, gen_image, gen_isfn};

pub const SECTION: &str = "5.1";
pub const LAB_ARROW: &str = "fn-arrow";
pub const PZ_CUBIC: &str = "pz-5.1-cubic";
pub const PZ_INVERSE: &str = "pz-5.1-inverse";
pub const PZ_SHIFT: &str = "pz-5.1-shift";
pub const PZ_HALVING: &str = "pz-5.1-halving";
pub const PR_ISFN: &str = "pr-5.1-isfn";
pub const PR_CLASSIFY: &str = "pr-5.1-classify";
// TODO(K0): custom grader. Part 2 of pr-5.1-classify ("any valid witness") is a
// separate multiple-choice generator for now; fold it back into PR_CLASSIFY later.
pub const PR_COLLISION: &str = "pr-5.1-collision";
pub const PR_IMAGE: &str = "pr-5.1-image";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 5,
        chapter_title: "Functions",
        title: "Function Basics",
        pages: (105, 110),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_ARROW,
            title: "Arrow-diagram lab",
            description: r"Type a domain $A$, a codomain $B$ and a set of arrows. The lab decides whether it is a function, and if so whether it is injective, surjective or bijective, always showing the witness.",
        }],
        puzzles: vec![cubic(), inverse(), shift(), halving()],
        practice: vec![
            PracticeGen {
                id: PR_ISFN,
                title: "Is it a function?",
                generate: gen_isfn,
            },
            PracticeGen {
                id: PR_CLASSIFY,
                title: "Injective, surjective, bijective?",
                generate: gen_classify,
            },
            PracticeGen {
                id: PR_COLLISION,
                title: "Find two inputs with the same output",
                generate: gen_collision,
            },
            PracticeGen {
                id: PR_IMAGE,
                title: "Compute the image",
                generate: gen_image,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        // Block 1
        Block::heading("Functions are special relations"),
        Block::paragraph(
            r"A relation from $A$ to $B$ is any subset $R \subseteq A \times B$, where $A \times B$ is the set of all ordered pairs $(a, b)$ with $a \in A$ and $b \in B$. A function is a relation that behaves well: reading each pair $(a, b)$ as an arrow from $a$ to $b$, every element of $A$ must send out exactly one arrow. We make that precise next.",
        )
        .cite(Cite::section(SECTION, 105)),
        // Block 2
        Block::definition(
            "Function",
            r"Let $f \subseteq A \times B$ be a relation. Then $f$ is a function from the domain $A$ to the codomain $B$, written $f \colon A \to B$, if both of the following hold. (a) Totality: for every $a \in A$ there is some $b \in B$ with $(a, b) \in f$. (b) Well-definedness: whenever $(a, b) \in f$ and $(a, c) \in f$, we have $b = c$. When $(a, b) \in f$ we write $f(a) = b$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.1.0.1", 105)),
        // Block 3
        Block::example(
            Some("Two relations that are not functions (our example)"),
            r"Let $A = \{1, 2, 3, 4\}$ and $B = \{x, y, z\}$. The relation $R = \{(1, x), (2, y), (2, z), (3, z), (4, x)\}$ fails well-definedness: the input $2$ has two arrows, to $y$ and to $z$. The relation $S = \{(1, x), (2, y), (4, z)\}$ fails totality: the input $3$ has no arrow at all. By contrast $\{(1, x), (2, x), (3, z), (4, y)\}$ is a function. You can try all three in the arrow-diagram lab at the end of this lesson.",
        )
        .cite(Cite::item(SECTION, "kind of Example 5.1.0.2", 105)),
        // Block 4
        Block::example(
            Some("Squaring is a function"),
            r"Let $f = \{(x, x^2) : x \in \mathbb R\} \subseteq \mathbb R \times \mathbb R$. Totality: given $a \in \mathbb R$, the number $b := a^2$ is real and $(a, a^2) \in f$. Well-definedness: if $(a, b) \in f$ and $(a, c) \in f$, then by the description of $f$ we have $b = a^2$ and $c = a^2$, so $b = c$. Hence $f$ is a function. Both parts are needed in every such verification: first produce an output for an arbitrary input, then show two outputs for the same input must coincide.",
        )
        .cite(Cite::item(SECTION, "Example 5.1.0.3", 105)),
        // Block 5
        Block::remark(
            r"The set of pairs is rarely written out. Instead we give a rule together with the domain and the codomain: $f \colon \mathbb R \to \mathbb R$, $x \mapsto x^2$, or $f(x) := x^2$ (the symbol $:=$ means “is defined to be”). The rule alone does not determine the function; the domain $D(f)$ and the codomain $C(f)$ must be stated too, and here $D(f) = C(f) = \mathbb R$.",
        )
        .cite(Cite::section(SECTION, 106)),
        // Block 6
        Block::example(
            Some("“Square root” depends on its codomain"),
            r"Take the pairs $(x, y)$ with $x \in \mathbb R^{\ge 0}$, $y \in \mathbb R$ and $y^2 = x$, as a relation from $\mathbb R^{\ge 0}$ to $\mathbb R$. It is not a function: both $(9, 3)$ and $(9, -3)$ belong to it and $3 \ne -3$. Shrinking the codomain to $\mathbb R^{\ge 0}$ keeps only the pairs with $y \ge 0$, and now every input has exactly one output, $\sqrt{x}$. The same formula is a function or not depending on the codomain. (The printed notes write the first relation with $\sqrt{x}$ standing for both roots; we state the intended relation explicitly.)",
        )
        .cite(Cite::item(SECTION, "Example 5.1.0.4", 106)),
        // Block 7
        Block::definition(
            "Image (range)",
            r"For $f \colon A \to B$, the image of $f$ is the set $\operatorname{Im} f = \{ b \in B : \text{there is } a \in A \text{ with } f(a) = b \}$. It is also called the range and written $R(f)$. Always $\operatorname{Im} f \subseteq B$; the codomain may be larger than the image.",
        )
        .cite(Cite::item(SECTION, "Definition 5.1.0.5", 106)),
        // Block 8
        Block::example(
            Some("An image smaller than the codomain"),
            r"Let $f \colon \mathbb Z \to \mathbb Z$, $f(n) = 3n + 1$. Then $D(f) = C(f) = \mathbb Z$, but $\operatorname{Im} f = \{ m \in \mathbb Z : m \equiv 1 \mod 3 \} = \{\dots, -5, -2, 1, 4, 7, \dots\}$, so $\operatorname{Im} f \ne \mathbb Z$. For instance $0 \notin \operatorname{Im} f$: $3n + 1 = 0$ forces $n = -\tfrac13$, which is not an integer. (The printed example names a non-hit element by a stray letter; $0$ or $2$ is meant.)",
        )
        .cite(Cite::item(SECTION, "Example 5.1.0.6", 106)),
        // Block 9
        Block::definition(
            "Injective, surjective, bijective",
            r"A function $f \colon A \to B$ is injective (also called 1-1 or one-to-one) if $f(a) = f(b)$ implies $a = b$: different inputs never share an output. It is surjective (also called onto) if for every $b \in B$ there is $a \in A$ with $f(a) = b$; equivalently $\operatorname{Im} f = B$. A function that is both injective and surjective is a bijection, also called a 1-1 correspondence.",
        )
        .cite(Cite::item(SECTION, "Definition 5.1.0.7", 106)),
        // Block 10
        Block::remark(
            r"Each property has two names, so keep the pairs straight: injective is 1-1, surjective is onto. The definitions also hand you your starting point in a proof. To show $f$ is injective, you get to assume $f(a) = f(b)$ and must derive $a = b$. To show $f$ is surjective, you get to assume an arbitrary $b$ in the codomain and must exhibit some $a$ in the domain with $f(a) = b$.",
        )
        .cite(Cite::section(SECTION, 107)),
        // Block 11
        Block::example(
            Some("A bijection on the reals"),
            r"Let $f \colon \mathbb R \to \mathbb R$, $f(x) = x^3 - 2$. Injective: assume $f(a) = f(b)$, that is $a^3 - 2 = b^3 - 2$. Then $a^3 = b^3$, and so $a = b$, because cubing is injective on $\mathbb R$ (indeed $0 = a^3 - b^3 = (a - b)(a^2 + ab + b^2)$ and the second factor equals $(a + \tfrac b2)^2 + \tfrac34 b^2$, which vanishes only for $a = b = 0$). Surjective: let $y \in \mathbb R$ and put $x := \sqrt[3]{y + 2}$, a real number. Then $f(x) = (y + 2) - 2 = y$. So $f$ is a bijection. How did we know to choose $x$? Scratch work: solve $x^3 - 2 = y$ for $x$. That solving assumes a suitable $x$ exists, which is exactly what is to be proved, so it belongs on the scratch paper; the written proof defines $x$ first and then verifies $f(x) = y$.",
        )
        .cite(Cite::item(SECTION, "Example 5.1.0.8", 107)),
        // Block 12
        Block::pitfall(
            r"Do not begin a surjectivity proof with “suppose $f(x) = y$”. That presupposes the very preimage you must produce. Start with an arbitrary $y$ in the codomain, define a candidate $x$, check that $x$ lies in the domain, and end with the computation $f(x) = y$. Likewise, injectivity starts from $f(a) = f(b)$, never from $a = b$.",
        )
        .cite(Cite::section(SECTION, 107)),
        // Block 13
        Block::example(
            Some("Sine on the reals, and a restriction"),
            r"The function $\sin \colon \mathbb R \to \mathbb R$ is neither injective nor surjective. Not injective: $\sin 0 = 0 = \sin 2\pi$ while $0 \ne 2\pi$. Not surjective: $\sin x \le 1$ for every $x$, so $2$ is not in the image. Changing domain and codomain repairs it: $\sin \colon [-\tfrac\pi2, \tfrac\pi2] \to [-1, 1]$ is a bijection (this uses properties of sine from calculus that we do not prove here).",
        )
        .cite(Cite::item(SECTION, "Example 5.1.0.9", 108)),
        // Block 14
        Block::definition(
            "Inverse",
            r"Let $f \colon A \to B$ be injective. The inverse of $f$ is the relation $f^{-1} := \{ (b, a) : (a, b) \in f \}$, which reverses every arrow.",
        )
        .cite(Cite::item(SECTION, "Definition 5.1.0.10", 108)),
        // Block 15
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ be injective. Then $f^{-1}$ is a function with domain $R(f)$ and codomain $A$, that is, $f^{-1} \colon R(f) \to A$.",
            Some(
                r"Every pair of $f^{-1}$ has the form $(b, a)$ with $(a, b) \in f$, so the first coordinates are exactly the elements $b$ for which some $a$ has $f(a) = b$, namely $R(f)$; the second coordinates lie in $A$. Totality: let $b \in R(f)$. Then there is $a \in A$ with $f(a) = b$, so $(a, b) \in f$ and $(b, a) \in f^{-1}$. Well-definedness: assume $(b, a) \in f^{-1}$ and $(b, c) \in f^{-1}$. Then $(a, b) \in f$ and $(c, b) \in f$, that is $f(a) = b = f(c)$. Since $f$ is injective, $a = c$. (Corrected from the printed notes, which name $f$ instead of $f^{-1}$ in the well-definedness step.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.1.0.11", 108)),
        Block::remark(
            r"Injectivity is exactly what is needed for the inverse to be a function; surjectivity is not. If $f$ is injective but not onto, $f^{-1}$ is still a function, only defined on the smaller set $R(f)$. When $f$ is a bijection, $R(f) = B$ and so $f^{-1} \colon B \to A$. You can rebuild this proof from shuffled steps in the puzzles at the end of this lesson.",
        ),
        // Block 16
        Block::remark(
            r"Examples suggest that a bijection between two finite sets matches their elements one for one, so the two sets must have the same number of elements. Here $\lvert A \rvert$ denotes the number of elements of a finite set $A$ (Notes §2.1). The next two results make this precise.",
        )
        .cite(Cite::section(SECTION, 108)),
        // Block 17
        Block::result(
            ResultKind::Theorem,
            Some("Pigeonhole Principle"),
            r"Let $A$ and $B$ be finite sets and $f \colon A \to B$ a function. If $\lvert A \rvert > \lvert B \rvert$, then $f$ is not injective. If $\lvert B \rvert > \lvert A \rvert$, then $f$ is not surjective.",
            Some(
                r"Write $n = \lvert A \rvert$ and $m = \lvert B \rvert$. First part: let $n > m$ and suppose, for contradiction, that $f$ is injective. List the elements of $A$ as $a_1, \dots, a_n$. Injectivity says $f(a_i) \ne f(a_j)$ whenever $i \ne j$, so $f(a_1), \dots, f(a_n)$ are $n$ distinct elements of $B$. Then $B$ has at least $n > m$ elements, a contradiction. Second part: let $m > n$ and suppose $f$ is surjective. For every $b \in B$ choose an $a_b \in A$ with $f(a_b) = b$. If $a_b = a_{b'}$ then $b = f(a_b) = f(a_{b'}) = b'$, so $b \mapsto a_b$ gives $m$ distinct elements of $A$. Then $A$ has at least $m > n$ elements, a contradiction. (The notes only call the second part “similar”; we wrote it out. Corrected from the printed notes: the first part concludes “not 1-1”.)",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 5.1.0.12", 108)),
        Block::paragraph(
            r"The name comes from a picture: put more pigeons than holes, and some hole holds at least two pigeons. Pigeons are inputs, holes are outputs.",
        )
        .cite(Cite::section(SECTION, 109)),
        // Block 18
        Block::result(
            ResultKind::Corollary,
            None,
            r"Let $A$ and $B$ be finite sets. If $f \colon A \to B$ is a bijection, then $\lvert A \rvert = \lvert B \rvert$.",
            Some(
                r"A bijection is injective, so by the first part of Theorem 5.1.0.12 we cannot have $\lvert A \rvert > \lvert B \rvert$. A bijection is surjective, so by the second part we cannot have $\lvert B \rvert > \lvert A \rvert$. Hence $\lvert A \rvert = \lvert B \rvert$. (Also Exercise 5.1.1.9.)",
            ),
        )
        .cite(Cite::item(SECTION, "Corollary 5.1.0.13", 109)),
        // Block 19
        Block::remark(
            r"This is a consequence of the definition, not a statement of the notes. Take $A = \emptyset$: the only subset of $\emptyset \times B = \emptyset$ is $\emptyset$, and both conditions of Definition 5.1.0.1 hold vacuously, so the empty relation is the one and only function $\emptyset \to B$, for every $B$. If instead $A \ne \emptyset$ and $B = \emptyset$, there is no function $A \to B$: the only relation is $\emptyset$ and it violates totality at every element of $A$. The arrow-diagram lab lets you try the empty domain.",
        )
        .our_addition(),
        // Block 20: embeds
        Block::heading("Try it yourself"),
        Block::lab(LAB_ARROW),
        Block::puzzle(PZ_INVERSE),
        Block::puzzle(PZ_CUBIC),
        Block::puzzle(PZ_SHIFT),
        Block::puzzle(PZ_HALVING),
        Block::practice(PR_ISFN),
        Block::practice(PR_CLASSIFY),
        Block::practice(PR_COLLISION),
        Block::practice(PR_IMAGE),
    ]
}

fn cubic() -> Puzzle {
    Puzzle {
        id: PZ_CUBIC,
        title: "A cubic is a bijection",
        claim: r"The function $h \colon \mathbb R \to \mathbb R$, $h(x) = x^3 + 5$, is a bijection.",
        cite: Some(Cite::item(SECTION, "Definition 5.1.0.7", 106)),
        steps: vec![
            Step {
                id: "inj-assume",
                text: r"To show $h$ is injective, let $a, b \in \mathbb R$ with $h(a) = h(b)$.",
                after: &[],
            },
            Step {
                id: "inj-cubes",
                text: r"Then $a^3 + 5 = b^3 + 5$, so $a^3 = b^3$.",
                after: &["inj-assume"],
            },
            Step {
                id: "inj-done",
                text: r"Cubing is 1-1 on $\mathbb R$, so $a = b$; hence $h$ is injective.",
                after: &["inj-cubes"],
            },
            Step {
                id: "surj-assume",
                text: r"To show $h$ is surjective, let $y \in \mathbb R$ be arbitrary.",
                after: &[],
            },
            Step {
                id: "surj-define",
                text: r"Put $x := \sqrt[3]{y - 5}$, which is a real number.",
                after: &["surj-assume"],
            },
            Step {
                id: "surj-check",
                text: r"Then $h(x) = \left(\sqrt[3]{y - 5}\right)^3 + 5 = y$; hence $h$ is surjective.",
                after: &["surj-define"],
            },
            Step {
                id: "bijective",
                text: r"Being injective and surjective, $h$ is a bijection.",
                after: &["inj-done", "surj-check"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "wrong-start",
                text: r"Assume $a = b$; then $h(a) = h(b)$, so $h$ is injective.",
                why: r"this proves the converse implication, which holds for every function; injectivity means $h(a) = h(b)$ implies $a = b$.",
            },
            Distractor {
                id: "assume-preimage",
                text: r"Suppose $h(x) = y$; solving gives $x = \sqrt[3]{y - 5}$, so a preimage exists.",
                why: r"this starts from the existence of a preimage, which is what must be shown. Solving is scratch work; the proof defines $x$ and then verifies $h(x) = y$.",
            },
            Distractor {
                id: "plus-minus",
                text: r"From $a^3 = b^3$ we only get $a = \pm b$, so $h$ need not be injective.",
                why: r"that is the rule for squares. For cubes on $\mathbb R$, $a^3 = b^3$ forces exactly $a = b$ (the case $a = -b \ne 0$ is impossible because $(-1)^3 \ne 1^3$), so $h$ is injective.",
            },
        ],
    }
}

fn inverse() -> Puzzle {
    Puzzle {
        id: PZ_INVERSE,
        title: "The inverse of an injection is a function",
        claim: r"If $f \colon A \to B$ is injective, then $f^{-1} \colon R(f) \to A$ is a function.",
        cite: Some(Cite::item(SECTION, "Proposition 5.1.0.11", 108)),
        steps: vec![
            Step {
                id: "recall",
                text: r"By definition $f^{-1} = \{ (b, a) : (a, b) \in f \}$; its first coordinates are the elements $b$ with $f(a) = b$ for some $a$, that is, the elements of $R(f)$.",
                after: &[],
            },
            Step {
                id: "tot-assume",
                text: r"Totality: let $b \in R(f)$. By definition of the range there is $a \in A$ with $f(a) = b$.",
                after: &["recall"],
            },
            Step {
                id: "tot-done",
                text: r"Then $(a, b) \in f$, so $(b, a) \in f^{-1}$.",
                after: &["tot-assume"],
            },
            Step {
                id: "wd-assume",
                text: r"Well-definedness: suppose $(y, a_1) \in f^{-1}$ and $(y, a_2) \in f^{-1}$.",
                after: &["recall"],
            },
            Step {
                id: "wd-unfold",
                text: r"Then $(a_1, y) \in f$ and $(a_2, y) \in f$, that is, $f(a_1) = y = f(a_2)$.",
                after: &["wd-assume"],
            },
            Step {
                id: "wd-inj",
                text: r"Since $f$ is injective, $a_1 = a_2$.",
                after: &["wd-unfold"],
            },
            Step {
                id: "conclude",
                text: r"Hence $f^{-1} \colon R(f) \to A$ is a function.",
                after: &["tot-done", "wd-inj"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "tot-all-b",
                text: r"Totality: let $b \in B$. Then some $a \in A$ has $f(a) = b$.",
                why: r"that holds only for $b \in R(f)$; it would need $f$ to be onto, and the domain of $f^{-1}$ is $R(f)$, not $B$.",
            },
            Distractor {
                id: "wd-reuse",
                text: r"Well-definedness: if $(a, b) \in f$ and $(a, c) \in f$, then $b = c$; hence $f^{-1}$ is well-defined.",
                why: r"this only restates the well-definedness condition of $f$, which says nothing about $f^{-1}$; for $f^{-1}$ the two pairs share their first coordinate $b$ in $B$.",
            },
            Distractor {
                id: "onto",
                text: r"Since $f$ is onto, $f^{-1}$ is defined on all of $B$.",
                why: r"nothing says $f$ is onto: the hypothesis is only that $f$ is injective, and then the domain of $f^{-1}$ is $R(f)$.",
            },
        ],
    }
}

fn shift() -> Puzzle {
    Puzzle {
        id: PZ_SHIFT,
        title: "Shifting by three is 1-1 but not onto",
        claim: r"Let $t \colon \mathbb N \to \mathbb N$, $t(n) = n + 3$. Then $t$ is injective but not surjective. (Here $0 \in \mathbb N$, as in Notes §1.1, Definition 1.1.0.3.)",
        cite: Some(Cite::item(SECTION, "Definition 5.1.0.7", 106)),
        steps: vec![
            Step {
                id: "inj-assume",
                text: r"Injective: let $a, b \in \mathbb N$ with $t(a) = t(b)$.",
                after: &[],
            },
            Step {
                id: "inj-done",
                text: r"Then $a + 3 = b + 3$, so $a = b$; hence $t$ is injective.",
                after: &["inj-assume"],
            },
            Step {
                id: "zero-target",
                text: r"Not surjective: $0 \in \mathbb N$, so $0$ is an element of the codomain that we must test.",
                after: &[],
            },
            Step {
                id: "no-preimage",
                text: r"Suppose $t(n) = 0$ for some $n \in \mathbb N$. Then $n + 3 = 0$, so $n = -3$, which is not in $\mathbb N$.",
                after: &["zero-target"],
            },
            Step {
                id: "not-onto",
                text: r"So no input is sent to $0$; that is, $0 \notin \operatorname{Im} t$ and $t$ is not surjective.",
                after: &["no-preimage"],
            },
            Step {
                id: "conclude",
                text: r"Hence $t$ is injective and not surjective.",
                after: &["inj-done", "not-onto"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "one-value",
                text: r"Since $t(0) = 3 \ne 0$, the number $0$ is not hit, so $t$ is not onto.",
                why: r"one output tells nothing about the other inputs. To show that $0$ is missed, every $n \in \mathbb N$ has to be ruled out, which is what solving $n + 3 = 0$ does.",
            },
            Distractor {
                id: "infinite-onto",
                text: r"Because $\mathbb N$ is infinite, an injective map $\mathbb N \to \mathbb N$ must be onto.",
                why: r"that principle holds for finite sets only (it is a counting fact, and counting arguments such as the Pigeonhole Principle, Theorem 5.1.0.12, need finite sets). This very map $t$ is injective and not onto.",
            },
            Distractor {
                id: "four-missed",
                text: r"The number $4$ is not hit, because $t(n) = 4$ has no solution in $\mathbb N$.",
                why: r"false: $t(1) = 1 + 3 = 4$. The missed values are exactly $0$, $1$ and $2$.",
            },
        ],
    }
}

fn halving() -> Puzzle {
    Puzzle {
        id: PZ_HALVING,
        title: "Rounding half up is onto but not 1-1",
        claim: r"Let $q \colon \mathbb Z \to \mathbb Z$ be given by $q(x) = \dfrac{x}{2}$ for even $x$ and $q(x) = \dfrac{x + 1}{2}$ for odd $x$ (so $q(x) = \lceil x/2 \rceil$). Then $q$ is surjective but not injective.",
        cite: Some(Cite::item(SECTION, "Definition 5.1.0.7", 106)),
        steps: vec![
            Step {
                id: "wd",
                text: r"Both formulas give integers (for even $x$ the number $x/2$, for odd $x$ the number $(x+1)/2$), so $q$ is a function $\mathbb Z \to \mathbb Z$.",
                after: &[],
            },
            Step {
                id: "surj-assume",
                text: r"Surjective: let $y \in \mathbb Z$ be arbitrary.",
                after: &["wd"],
            },
            Step {
                id: "surj-pick",
                text: r"Put $x := 2y$, which is an even integer.",
                after: &["surj-assume"],
            },
            Step {
                id: "surj-check",
                text: r"Since $x$ is even, $q(x) = 2y / 2 = y$; hence $q$ is surjective.",
                after: &["surj-pick"],
            },
            Step {
                id: "noninj-pick",
                text: r"Not injective: we compare the inputs $1$ and $2$.",
                after: &["wd"],
            },
            Step {
                id: "val-one",
                text: r"Since $1$ is odd, $q(1) = (1 + 1)/2 = 1$.",
                after: &["noninj-pick"],
            },
            Step {
                id: "val-two",
                text: r"Since $2$ is even, $q(2) = 2/2 = 1$.",
                after: &["noninj-pick"],
            },
            Step {
                id: "noninj-done",
                text: r"Thus $1 \ne 2$ but $q(1) = q(2)$, so $q$ is not injective.",
                after: &["val-one", "val-two"],
            },
            Step {
                id: "conclude",
                text: r"Hence $q$ is surjective and not injective.",
                after: &["surj-check", "noninj-done"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "values-differ",
                text: r"Not injective, because $q(1) \ne q(2)$.",
                why: r"the values are equal ($q(1) = q(2) = 1$); a failure of injectivity needs two different inputs with the same output.",
            },
            Distractor {
                id: "integer-outputs",
                text: r"Surjective: every output of $q$ is an integer, so $q$ is onto $\mathbb Z$.",
                why: r"that only says $\operatorname{Im} q \subseteq \mathbb Z$, which holds for any function into $\mathbb Z$. Surjective means every $y \in \mathbb Z$ is hit; the proof must produce a preimage of $y$.",
            },
            Distractor {
                id: "halves-equal",
                text: r"Injective: if $x/2 = y/2$ then $x = y$, so $q$ is 1-1.",
                why: r"the formula $x/2$ applies only to even inputs. An odd and an even input can meet: $q(1) = q(2) = 1$.",
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzles_accept_alternative_orders() {
        let c = cubic();
        assert!(
            c.check(&[
                "surj-assume",
                "surj-define",
                "surj-check",
                "inj-assume",
                "inj-cubes",
                "inj-done",
                "bijective"
            ])
            .solved
        );
        assert!(!c.check(&["inj-assume", "wrong-start"]).solved);
        let i = inverse();
        assert!(
            i.check(&[
                "recall",
                "wd-assume",
                "wd-unfold",
                "wd-inj",
                "tot-assume",
                "tot-done",
                "conclude"
            ])
            .solved
        );
        // The halves use different letters, so even an interleaved order is a valid proof.
        assert!(
            i.check(&[
                "recall",
                "wd-assume",
                "tot-assume",
                "wd-unfold",
                "tot-done",
                "wd-inj",
                "conclude"
            ])
            .solved
        );
        assert!(!i.check(&["conclude", "recall"]).solved);
    }

    #[test]
    fn shift_and_halving_accept_both_block_orders() {
        // The two halves of each proof are independent, so either may come first.
        let t = shift();
        let inj_first = [
            "inj-assume",
            "inj-done",
            "zero-target",
            "no-preimage",
            "not-onto",
            "conclude",
        ];
        let onto_first = [
            "zero-target",
            "no-preimage",
            "not-onto",
            "inj-assume",
            "inj-done",
            "conclude",
        ];
        assert!(t.check(&inj_first).solved);
        assert!(t.check(&onto_first).solved);
        // Steps inside one half keep their order, and the conclusion comes last.
        assert!(
            !t.check(&[
                "no-preimage",
                "zero-target",
                "not-onto",
                "inj-assume",
                "inj-done",
                "conclude"
            ])
            .solved
        );
        assert!(!t.check(&["inj-assume", "inj-done", "conclude"]).solved);
        assert!(!t.check(&["inj-assume", "one-value"]).solved);
        assert!(!t.check(&["conclude", "inj-assume"]).solved);
        for d in ["one-value", "infinite-onto", "four-missed"] {
            let mut o = inj_first.to_vec();
            o.insert(1, d);
            assert!(!t.check(&o).solved, "distractor {d} accepted");
        }
        assert!(crate::content::accepted_orders(&t).len() >= 2);

        let q = halving();
        let surj_first = [
            "wd",
            "surj-assume",
            "surj-pick",
            "surj-check",
            "noninj-pick",
            "val-two",
            "val-one",
            "noninj-done",
            "conclude",
        ];
        let noninj_first = [
            "wd",
            "noninj-pick",
            "val-one",
            "val-two",
            "noninj-done",
            "surj-assume",
            "surj-pick",
            "surj-check",
            "conclude",
        ];
        assert!(q.check(&surj_first).solved);
        assert!(q.check(&noninj_first).solved);
        assert!(crate::content::accepted_orders(&q).len() >= 2);
        // Inside a half, the order still matters; "wd" still comes first.
        assert!(
            !q.check(&[
                "wd",
                "surj-assume",
                "surj-check",
                "surj-pick",
                "noninj-pick",
                "val-one",
                "val-two",
                "noninj-done",
                "conclude"
            ])
            .solved
        );
        assert!(!q.check(&["surj-pick", "wd"]).solved);
        for d in ["values-differ", "integer-outputs", "halves-equal"] {
            let mut o = surj_first.to_vec();
            o.insert(1, d);
            assert!(!q.check(&o).solved, "distractor {d} accepted");
        }
        assert!(!q.check(&["wd", "values-differ"]).solved);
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
        assert_eq!(s.id, "5.1");
        assert_eq!(s.title, "Function Basics");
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
            "fn-arrow",
            "pz-5.1-cubic",
            "pz-5.1-inverse",
            "pz-5.1-shift",
            "pz-5.1-halving",
            "pr-5.1-isfn",
            "pr-5.1-classify",
            "pr-5.1-image",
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
            "Notes §5.1, Definition 5.1.0.1 (p. 105)",
            "Notes §5.1, Definition 5.1.0.5 (p. 106)",
            "Notes §5.1, Definition 5.1.0.7 (p. 106)",
            "Notes §5.1, Definition 5.1.0.10 (p. 108)",
            "Notes §5.1, Proposition 5.1.0.11 (p. 108)",
            "Notes §5.1, Theorem 5.1.0.12 (p. 108)",
            "Notes §5.1, Corollary 5.1.0.13 (p. 109)",
        ] {
            assert!(cites.iter().any(|c| c == want), "missing {want}");
        }
    }
}
