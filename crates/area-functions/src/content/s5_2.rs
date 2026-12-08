//! Notes §5.2 Composition (pp. 111-115).
//!
//! Conventions (plan table A): `g ∘ f` applies `f` first and needs the codomain of `f`
//! to be the domain of `g` (C7); identity (C8); function equality as the notes state it,
//! with the codomain caveat flagged (C9); pre-image versus inverse (C10); image of a
//! subset is our definition (C11). All prose is ours.

use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, SectionBundle};

use super::s5_2_practice::{gen_affine, gen_compose, gen_inverse, gen_must, gen_preimage};

pub const SECTION: &str = "5.2";
pub const LAB_COMPOSE: &str = "fn-compose";
pub const LAB_PREIMAGE: &str = "fn-preimage";
pub const PZ_SURJ: &str = "pz-5.2-surj";
pub const PZ_INJ: &str = "pz-5.2-inj";
pub const PZ_ONTO: &str = "pz-5.2-onto";
pub const PZ_PREUNION: &str = "pz-5.2-preunion";
pub const PR_COMPOSE: &str = "pr-5.2-compose";
pub const PR_PREIMAGE: &str = "pr-5.2-preimage";
pub const PR_AFFINE: &str = "pr-5.2-affine";
pub const PR_MUST: &str = "pr-5.2-must";
pub const PR_INVERSE: &str = "pr-5.2-inverse";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 5,
        chapter_title: "Functions",
        title: "Composition",
        pages: (111, 115),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_COMPOSE,
                title: "Composition chaser",
                description: r"Build $f \colon A \to B$ and $g \colon B \to C$, see $g \circ f$, follow one element through both arrows, and test the results of this section on your own maps.",
            },
            LabInfo {
                id: LAB_PREIMAGE,
                title: "Images and pre-images of sets",
                description: r"Tick subsets $S \subseteq A$ and $T \subseteq B$ of a finite function $f$ and see $f(S)$ and $f^{-1}(T)$ highlighted; then look for a case where $f(U \cap V)$ is smaller than $f(U) \cap f(V)$.",
            },
        ],
        puzzles: vec![surj(), inj(), onto(), preunion()],
        practice: vec![
            PracticeGen {
                id: PR_COMPOSE,
                title: "Compose two finite functions",
                generate: gen_compose,
            },
            PracticeGen {
                id: PR_PREIMAGE,
                title: "Compute a pre-image",
                generate: gen_preimage,
            },
            PracticeGen {
                id: PR_AFFINE,
                title: "Compose two affine maps",
                generate: gen_affine,
            },
            PracticeGen {
                id: PR_MUST,
                title: "What must follow from a composite?",
                generate: gen_must,
            },
            PracticeGen {
                id: PR_INVERSE,
                title: "Invert a bijection",
                generate: gen_inverse,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        // Block 1
        Block::heading("Doing one function after another"),
        Block::definition(
            "Composition",
            r"Let $f \colon A \to B$ and $g \colon B \to C$. The composition $g \circ f \colon A \to C$ is the function given by $(g \circ f)(a) := g(f(a))$ for every $a \in A$. Read it right to left: $f$ acts first, then $g$. For this to make sense the codomain of $f$ must be exactly the domain of $g$. The notes often drop one pair of parentheses and write $g \circ f(a)$ for $(g \circ f)(a)$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.2.0.1", 111)),
        // Block 2
        Block::example(
            Some("Composing two formula maps (our example)"),
            r"Let $f \colon \mathbb Z \to \mathbb Z$, $f(n) = n^2 - 2$, and $g \colon \mathbb Z \to \mathbb R$, $g(m) = \dfrac{1}{m^2 + 1}$. The codomain of $f$ is the domain of $g$, so $g \circ f \colon \mathbb Z \to \mathbb R$ exists, and by substitution $(g \circ f)(n) = g(n^2 - 2) = \dfrac{1}{(n^2 - 2)^2 + 1}$. For instance $(g \circ f)(2) = g(2) = \tfrac15$. The composite has the domain of $f$ and the codomain of $g$.",
        )
        .cite(Cite::item(SECTION, "kind of Example 5.2.0.2", 111)),
        // Block 3
        Block::remark(
            r"Our addition. Order matters. If $f \colon \{1, 2\} \to \{a, b, c\}$ and $g \colon \{a, b, c\} \to \{x, y\}$, then $g \circ f$ exists, but $f \circ g$ does not: the codomain $\{x, y\}$ of $g$ is not the domain $\{1, 2\}$ of $f$. Even when both composites exist they can differ: for $f(n) = n + 1$ and $g(n) = 2n$ on $\mathbb Z$ we get $(g \circ f)(n) = 2n + 2$ but $(f \circ g)(n) = 2n + 1$, and at $n = 0$ the values $2$ and $1$ disagree.",
        )
        .our_addition(),
        // Block 4
        Block::definition(
            "Identity function",
            r"For a set $A$, the identity function $\mathrm{id}_A \colon A \to A$ is defined by $\mathrm{id}_A(a) := a$ for all $a \in A$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.2.0.3", 111)),
        // Block 5
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ be injective. Then $f^{-1}(f(a)) = \mathrm{id}_A(a) = a$ for every $a \in A$, and $f(f^{-1}(b)) = \mathrm{id}_B(b) = b$ for every $b \in \operatorname{Im} f$. In words: $f^{-1} \circ f = \mathrm{id}_A$, and $f \circ f^{-1}$ is the identity on $\operatorname{Im} f$, which is the domain of $f^{-1}$.",
            Some(
                r"Let $a \in A$ and put $x := f(a)$. Then $(a, x) \in f$, so $(x, a) \in f^{-1}$ by the definition of the inverse, that is $f^{-1}(x) = a$. Hence $f^{-1}(f(a)) = a$. For the second claim let $b \in \operatorname{Im} f$ and pick $a \in A$ with $f(a) = b$. Then $(b, a) \in f^{-1}$, so $f^{-1}(b) = a$, and therefore $f(f^{-1}(b)) = f(a) = b$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.2.0.4", 111)),
        // Block 6
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ and $g \colon B \to C$ both be surjective (onto). Then $g \circ f$ is surjective.",
            Some(
                r"Let $c \in C$. Since $g$ is onto, there is $b \in B$ with $g(b) = c$. Since $f$ is onto, there is $a \in A$ with $f(a) = b$. Then $(g \circ f)(a) = g(f(a)) = g(b) = c$. The order is forced: we start from the element $c$ at the far end and pull it back through $g$ first, then through $f$. You can reassemble this proof in the first puzzle below.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.2.0.5", 111)),
        // Block 7
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ and $g \colon B \to C$. If $g \circ f$ is a bijection, then $f$ is injective (1-1) and $g$ is surjective (onto).",
            Some(
                r"Injectivity of $f$: let $a, b \in A$ with $f(a) = f(b)$. Applying $g$ to both sides gives $g(f(a)) = g(f(b))$, that is $(g \circ f)(a) = (g \circ f)(b)$. Because $g \circ f$ is injective, $a = b$. Surjectivity of $g$ (also Exercise 5.2.1.6): let $c \in C$. Because $g \circ f$ is surjective there is $a \in A$ with $g(f(a)) = c$. Then $b := f(a)$ lies in $B$ and $g(b) = c$. The notes prove only the first half and leave the second to an exercise; since later arguments use it, we include it here.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.2.0.6", 111)),
        Block::remark(
            r"Look at what each half actually used. To conclude that $f$ is injective we needed only that $g \circ f$ is injective; to conclude that $g$ is surjective we needed only that $g \circ f$ is surjective. Be careful with the converse directions: $g \circ f$ bijective does not make $f$ onto or $g$ one-to-one. Take $A = C = \{1\}$, $B = \{1, 2\}$, $f(1) = 1$ and $g(1) = g(2) = 1$: then $g \circ f$ is a bijection, yet $f$ misses $2$ and $g$ sends two inputs to $1$. The puzzles below rebuild both halves. Also, from the definitions, a composite of two injections is injective (Exercise 5.2.1.9); we state it without proof here and the lab lets you test it.",
        )
        .our_addition(),
        Block::puzzle(PZ_SURJ),
        Block::puzzle(PZ_INJ),
        Block::puzzle(PZ_ONTO),
        // Block 8
        Block::example(
            Some("Simplifying can change the domain (our example)"),
            r"Let $p \colon \mathbb R \to \mathbb R$, $p(x) = x^3$, and $q \colon \mathbb R - \{0\} \to \mathbb R$, $q(x) = \dfrac1x$. The pointwise product $(p \cdot q)(x) := p(x)\, q(x)$ is defined exactly where both factors are, namely on $\mathbb R - \{0\}$ (the intersection of the two domains). For every $x \ne 0$ we have $x^3 \cdot \tfrac1x = x^2$, but $p \cdot q$ is not the function $x \mapsto x^2$ on $\mathbb R$: the product is undefined at $0$ and the squaring function is defined there. “Cancelling” $x$ quietly enlarged the domain.",
        )
        .cite(Cite::item(SECTION, "kind of Example 5.2.0.7", 112)),
        // Block 9
        Block::definition(
            "Equality of functions",
            r"Two functions $f$ and $g$ are equal, $f = g$, when they have the same domain, $D(f) = D(g)$, and $f(x) = g(x)$ for every $x \in D(f)$.",
        )
        .cite(Cite::item(SECTION, "Definition 5.2.0.8", 112)),
        Block::remark(
            r"Flagged remark. As worded, this criterion does not mention the codomain, although earlier (Notes §5.1, p. 106) the codomain was part of what specifies a function. So, by the notes' wording, $n \mapsto n$ from $\mathbb Z$ to $\mathbb Z$ and $n \mapsto n$ from $\mathbb Z$ to $\mathbb R$ are equal. In the labs of this app a function is the triple (domain, codomain, set of pairs) and we compare all three, so these two count as different there. Whenever you compare functions, check the domains first, then the values.",
        )
        .our_addition(),
        // Block 10
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ and $g \colon B \to C$ be bijections. Then $g \circ f$ is a bijection and $(g \circ f)^{-1} = f^{-1} \circ g^{-1}$, a function from $C$ to $A$.",
            Some(
                r"A composite of bijections is a bijection (Proposition 5.2.0.5 and Exercise 5.2.1.9), so $(g \circ f)^{-1} \colon C \to A$ exists; and $g^{-1} \colon C \to B$ and $f^{-1} \colon B \to A$ compose to $f^{-1} \circ g^{-1} \colon C \to A$. The domains agree. Now let $x \in C$ and $a := (g \circ f)^{-1}(x)$. Then $(g \circ f)(a) = x$, i.e. $g(f(a)) = x$, i.e. $(f(a), x) \in g$, so $g^{-1}(x) = f(a)$. This says $(a, g^{-1}(x)) \in f$, hence $f^{-1}(g^{-1}(x)) = a = (g \circ f)^{-1}(x)$. The order reverses because the last step done must be the first one undone. (The notes state this with $g \colon B \to A$, the special case $C = A$; the argument never uses $C = A$, so we state it for a general $C$.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.2.0.9", 112)),
        // Block 11
        Block::definition(
            "Pre-image (inverse image)",
            r"Let $f \colon X \to Y$ and $T \subseteq Y$. The pre-image of $T$ is the set $f^{-1}(T) := \{ x \in X : f(x) \in T \}$. It exists for every function $f$, injective or not, and it is always a subset of the domain $X$.",
        )
        .cite(Cite::section(SECTION, 113)),
        Block::definition(
            "Image of a subset (our definition)",
            r"For $f \colon X \to Y$ and $S \subseteq X$ put $f(S) := \{ f(s) : s \in S \}$, a subset of $Y$. In particular $f(X) = \operatorname{Im} f$. The notes use this notation (for instance on p. 113) without stating it, so we state it.",
        )
        .our_addition(),
        // Block 12
        Block::example(
            Some("Pre-images in a small finite map (our example)"),
            r"Let $X = \{1, 2, 3, 4\}$, $Y = \{a, b, c, d\}$ and $f(1) = f(2) = b$, $f(3) = c$, $f(4) = d$. Then $\operatorname{Im} f = \{b, c, d\}$. We get $f^{-1}(\{b\}) = \{1, 2\}$; $f^{-1}(\{b, c, d\}) = \{1, 2, 3, 4\} = X$, because every input lands in the image; and $f^{-1}(\{a\}) = \varnothing$, because $a$ is never hit. Also $f^{-1}(\{a, c\}) = \{3\}$: the unhit value $a$ contributes nothing. (The printed example of the notes has two wrong pre-images; these are computed directly from the definition.)",
        )
        .cite(Cite::item(SECTION, "kind of Example 5.2.0.10", 113)),
        // Block 13
        Block::remark(
            r"The symbol $f^{-1}$ is used for two different things. The inverse $f^{-1}$ is a function; it exists only when $f$ is injective, and it takes elements as input. The pre-image $f^{-1}(T)$ exists for every $f$ and takes a set $T$ as input. In this app, whenever the argument is a set we mean the pre-image, and we say “inverse” for the function. In particular $f^{-1}(\{4\})$ for $f(x) = x^2$ makes sense even though $f$ has no inverse.",
        )
        .cite(Cite::item(SECTION, "Note 5.2.0.11", 113)),
        // Block 14
        Block::example(
            Some("Pre-images under squaring (our example)"),
            r"Let $f \colon \mathbb R \to \mathbb R$, $f(x) = x^2$. Then $f^{-1}(\{9\}) = \{-3, 3\}$ and $f^{-1}([1, 4]) = [-2, -1] \cup [1, 2]$: indeed $x^2 \in [1, 4]$ exactly when $1 \le \lvert x \rvert \le 2$. Also $f^{-1}((-\infty, 0)) = \varnothing$, since squares are never negative. (The notes treat other numbers in the same way; we use our own.)",
        )
        .cite(Cite::item(SECTION, "kind of Example 5.2.0.12", 113)),
        // Block 15
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $f \colon A \to B$ and $G, H \subseteq B$. Then $f^{-1}(G \cup H) = f^{-1}(G) \cup f^{-1}(H)$.",
            Some(
                r"Unfold the definition and follow membership. $f^{-1}(G \cup H) = \{ x \in A : f(x) \in G \cup H \} = \{ x \in A : f(x) \in G \ \text{or} \ f(x) \in H \}$. A set of elements satisfying one condition or another is the union of the two sets: this equals $\{ x \in A : f(x) \in G \} \cup \{ x \in A : f(x) \in H \}$, which is $f^{-1}(G) \cup f^{-1}(H)$ by definition. (Corrected from the printed statement, where the first term on the right lost its argument $G$.)",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 5.2.0.13", 113)),
        Block::puzzle(PZ_PREUNION),
        Block::lab(LAB_PREIMAGE),
        // Block 16
        Block::remark(
            r"Our addition. Pre-images behave equally well with intersections, $f^{-1}(G \cap H) = f^{-1}(G) \cap f^{-1}(H)$ (the same unfolding works; the notes leave it as Exercise 5.2.1.4). Images are less well behaved: always $f(U_1 \cap U_2) \subseteq f(U_1) \cap f(U_2)$, but equality can fail. For the constant map $f \colon \{1, 2\} \to \{a\}$ we have $f(\{1\} \cap \{2\}) = f(\varnothing) = \varnothing$, while $f(\{1\}) \cap f(\{2\}) = \{a\}$.",
        )
        .our_addition(),
        // Embeds
        Block::heading("Try it yourself"),
        Block::lab(LAB_COMPOSE),
        Block::practice(PR_COMPOSE),
        Block::practice(PR_PREIMAGE),
        Block::practice(PR_AFFINE),
    ]
}

fn surj() -> Puzzle {
    Puzzle {
        id: PZ_SURJ,
        title: "Surjections compose",
        claim: r"If $f \colon A \to B$ and $g \colon B \to C$ are surjective, then $g \circ f$ is surjective.",
        cite: Some(Cite::item(SECTION, "Proposition 5.2.0.5", 111)),
        steps: vec![
            Step {
                id: "take-c",
                text: r"Let $c \in C$ be arbitrary.",
                after: &[],
            },
            Step {
                id: "pull-g",
                text: r"Since $g$ is onto, choose $b \in B$ with $g(b) = c$.",
                after: &["take-c"],
            },
            Step {
                id: "pull-f",
                text: r"Since $f$ is onto, choose $a \in A$ with $f(a) = b$.",
                after: &["pull-g"],
            },
            Step {
                id: "unfold",
                text: r"By the definition of composition, $(g \circ f)(a) = g(f(a))$.",
                after: &["pull-f"],
            },
            Step {
                id: "compute",
                text: r"Then $g(f(a)) = g(b) = c$.",
                after: &["pull-f"],
            },
            Step {
                id: "done",
                text: r"As $c$ was arbitrary, $g \circ f$ is onto.",
                after: &["compute", "unfold"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "skip-g",
                text: r"Since $f$ is onto, choose $a \in A$ with $f(a) = c$.",
                why: r"$c$ lies in $C$, but the codomain of $f$ is $B$; $f$ says nothing about hitting $c$. First pull $c$ back through $g$ to get an element of $B$.",
            },
            Distractor {
                id: "start-a",
                text: r"Let $a \in A$; then $g(f(a)) \in C$, so $g \circ f$ is onto.",
                why: r"this only shows that $g \circ f$ produces values in $C$. Surjectivity asks that every $c \in C$ is produced, so the proof must start from an arbitrary $c$.",
            },
            Distractor {
                id: "choose-a-first",
                text: r"Choose $a \in A$ first, then use that $g$ is onto to adjust the value $g(f(a))$.",
                why: r"the value $g(f(a))$ is fixed once $a$ is chosen; it cannot be adjusted. The element $c$ to be hit comes first, and $a$ is found from it.",
            },
        ],
    }
}

fn inj() -> Puzzle {
    Puzzle {
        id: PZ_INJ,
        title: "If a composite is 1-1, the first map is 1-1",
        claim: r"Let $f \colon A \to B$ and $g \colon B \to C$. If $g \circ f$ is injective, then $f$ is injective.",
        cite: Some(Cite::item(SECTION, "Proposition 5.2.0.6", 111)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $a, b \in A$ with $f(a) = f(b)$.",
                after: &[],
            },
            Step {
                id: "apply-g",
                text: r"Since $g$ is a function, $g(f(a)) = g(f(b))$.",
                after: &["assume"],
            },
            Step {
                id: "as-composite",
                text: r"That is, $(g \circ f)(a) = (g \circ f)(b)$.",
                after: &["apply-g"],
            },
            Step {
                id: "use-inj",
                text: r"Because $g \circ f$ is injective, $a = b$.",
                after: &["as-composite"],
            },
            Step {
                id: "done",
                text: r"Hence $f$ is injective.",
                after: &["use-inj"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "g-inj",
                text: r"Since $g$ is injective, $f(a) = f(b)$ gives $a = b$.",
                why: r"nothing says $g$ is injective, and injectivity of $g$ would concern equal outputs of $g$, not $f$. The hypothesis is about $g \circ f$.",
            },
            Distractor {
                id: "inverse",
                text: r"Apply $f^{-1}$ to both sides of $f(a) = f(b)$.",
                why: r"$f^{-1}$ exists only when $f$ is injective, which is exactly what is being proved.",
            },
            Distractor {
                id: "g-too",
                text: r"So $g$ is injective too.",
                why: r"this does not follow: in the example $A = \{1\}$, $B = \{1, 2\}$, $C = \{1\}$ the composite is injective but $g(1) = g(2)$.",
            },
        ],
    }
}

fn onto() -> Puzzle {
    Puzzle {
        id: PZ_ONTO,
        title: "If a composite is onto, the outer function is onto",
        claim: r"Let $f \colon A \to B$ and $g \colon B \to C$. If $g \circ f$ is surjective, then $g$ is surjective. (This gives the second half of Proposition 5.2.0.6, where $g \circ f$ is even a bijection; also Exercise 5.2.1.6.)",
        cite: Some(Cite::item(SECTION, "Proposition 5.2.0.6", 111)),
        steps: vec![
            Step {
                id: "take-c",
                text: r"Assume $g \circ f \colon A \to C$ is surjective, and let $c \in C$ be arbitrary.",
                after: &[],
            },
            Step {
                id: "pick-a",
                text: r"Since $g \circ f$ is onto, choose $a \in A$ with $(g \circ f)(a) = c$.",
                after: &["take-c"],
            },
            Step {
                id: "set-b",
                text: r"Put $b := f(a)$. Because $f \colon A \to B$, we have $b \in B$.",
                after: &["pick-a"],
            },
            Step {
                id: "compute",
                text: r"Then $g(b) = g(f(a)) = (g \circ f)(a) = c$.",
                after: &["set-b"],
            },
            Step {
                id: "done",
                text: r"Since $c \in C$ was arbitrary, $g$ is surjective.",
                after: &["compute"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "f-onto",
                text: r"Since $f$ is onto, choose $a \in A$ with $f(a) = c$.",
                why: r"$f$ is not assumed onto, and $c$ lies in $C$ while $f$ has values in $B$, so $f(a) = c$ does not even make sense in general.",
            },
            Distractor {
                id: "g-injective",
                text: r"Because $g \circ f$ is a bijection, $g$ is injective as well.",
                why: r"the hypothesis is only surjectivity, and even for a bijection $g \circ f$ the function $g$ need not be injective: take $A = C = \{1\}$, $B = \{1, 2\}$, $f(1) = 1$, $g(1) = g(2) = 1$.",
            },
            Distractor {
                id: "membership",
                text: r"Let $b \in B$. Then $g(b) \in C$, so $g$ is onto.",
                why: r"$g(b) \in C$ holds for every function $g \colon B \to C$. Surjective means every given $c \in C$ equals some $g(b)$; the proof must start from $c$ and produce $b$.",
            },
        ],
    }
}

fn preunion() -> Puzzle {
    Puzzle {
        id: PZ_PREUNION,
        title: "The pre-image of a union",
        claim: r"Let $f \colon A \to B$ and $G, H \subseteq B$. Then $f^{-1}(G \cup H) = f^{-1}(G) \cup f^{-1}(H)$.",
        cite: Some(Cite::item(SECTION, "Proposition 5.2.0.13", 113)),
        steps: vec![
            Step {
                id: "unfold",
                text: r"By the definition of the pre-image, $f^{-1}(G \cup H) = \{ x \in A : f(x) \in G \cup H \}$.",
                after: &[],
            },
            Step {
                id: "or",
                text: r"Now $f(x) \in G \cup H$ exactly when $f(x) \in G$ or $f(x) \in H$, so the set equals $\{ x \in A : f(x) \in G \ \text{or} \ f(x) \in H \}$.",
                after: &["unfold"],
            },
            Step {
                id: "split",
                text: r"An $x$ satisfies one condition or the other exactly when it lies in one of the two sets, so this is $\{ x \in A : f(x) \in G \} \cup \{ x \in A : f(x) \in H \}$.",
                after: &["or"],
            },
            Step {
                id: "fold",
                text: r"By the definition of the pre-image again, these two sets are $f^{-1}(G)$ and $f^{-1}(H)$; hence $f^{-1}(G \cup H) = f^{-1}(G) \cup f^{-1}(H)$.",
                after: &["split"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "domain-codomain",
                text: r"$f(x) \in G \cup H$ means that $x \in G \cup H$.",
                why: r"$x$ lives in the domain $A$ and $G, H$ are subsets of the codomain $B$; the condition is on the value $f(x)$, not on $x$.",
            },
            Distractor {
                id: "apply-inverse",
                text: r"Apply the inverse function $f^{-1}$ to every element of $G \cup H$ and collect the results.",
                why: r"the inverse function exists only for injective $f$ (Note 5.2.0.11). The pre-image of a set is defined for every $f$, by the condition $f(x) \in G \cup H$.",
            },
            Distractor {
                id: "needs-injective",
                text: r"Since $f$ is injective, we may split $G \cup H$ and treat $G$ and $H$ separately.",
                why: r"no injectivity is assumed or needed: the proposition holds for every function $f$, as the definition of the pre-image shows.",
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
    fn surj_puzzle_accepts_exactly_the_valid_orders() {
        // Valid: take c, then pull back through g, then through f (each needs the previous
        // element); then "unfold" and "compute" in either order (compute only needs g(b) = c and
        // f(a) = b); "done" last.
        let s = surj();
        let steps = s.intended_order();
        let accepted: Vec<Vec<&str>> = perms(&steps)
            .into_iter()
            .filter(|o| s.check(o).solved)
            .collect();
        let expected = vec![
            vec!["take-c", "pull-g", "pull-f", "unfold", "compute", "done"],
            vec!["take-c", "pull-g", "pull-f", "compute", "unfold", "done"],
        ];
        let mut got = accepted.clone();
        got.sort();
        let mut want = expected;
        want.sort();
        assert_eq!(got, want);
    }

    #[test]
    fn puzzles_accept_the_chain_and_reject_distractors() {
        let s = surj();
        assert!(
            s.check(&["take-c", "pull-g", "pull-f", "unfold", "compute", "done"])
                .solved
        );
        assert!(!s.check(&["take-c", "skip-g"]).solved);
        assert!(!s.check(&["pull-f", "take-c"]).solved);
        let i = inj();
        assert!(
            i.check(&["assume", "apply-g", "as-composite", "use-inj", "done"])
                .solved
        );
        assert!(!i.check(&["assume", "inverse"]).solved);
        assert!(!i.check(&["use-inj"]).solved);
    }

    #[test]
    fn onto_and_preunion_reject_distractors_and_bad_orders() {
        let o = onto();
        assert!(
            o.check(&["take-c", "pick-a", "set-b", "compute", "done"])
                .solved
        );
        assert!(
            !o.check(&["take-c", "f-onto", "set-b", "compute", "done"])
                .solved
        );
        assert!(
            !o.check(&["take-c", "set-b", "pick-a", "compute", "done"])
                .solved
        );
        assert!(!o.check(&["take-c", "pick-a", "set-b", "compute"]).solved);
        let p = preunion();
        assert!(p.check(&["unfold", "or", "split", "fold"]).solved);
        assert!(!p.check(&["unfold", "split", "or", "fold"]).solved);
        assert!(
            !p.check(&["unfold", "or", "apply-inverse", "split", "fold"])
                .solved
        );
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
        assert_eq!(s.id, "5.2");
        assert_eq!(s.title, "Composition");
        assert_eq!(s.pages, (111, 115));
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
            "fn-compose",
            "pz-5.2-surj",
            "pz-5.2-inj",
            "pz-5.2-onto",
            "pz-5.2-preunion",
            "pr-5.2-compose",
            "pr-5.2-preimage",
            "pr-5.2-affine",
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
            "Notes §5.2, Definition 5.2.0.1 (p. 111)",
            "Notes §5.2, kind of Example 5.2.0.2 (p. 111)",
            "Notes §5.2, Definition 5.2.0.3 (p. 111)",
            "Notes §5.2, Proposition 5.2.0.4 (p. 111)",
            "Notes §5.2, Proposition 5.2.0.5 (p. 111)",
            "Notes §5.2, Proposition 5.2.0.6 (p. 111)",
            "Notes §5.2, kind of Example 5.2.0.7 (p. 112)",
            "Notes §5.2, Definition 5.2.0.8 (p. 112)",
            "Notes §5.2, Proposition 5.2.0.9 (p. 112)",
            "Notes §5.2, kind of Example 5.2.0.10 (p. 113)",
            "Notes §5.2, Note 5.2.0.11 (p. 113)",
            "Notes §5.2, kind of Example 5.2.0.12 (p. 113)",
            "Notes §5.2, Proposition 5.2.0.13 (p. 113)",
        ] {
            assert!(cites.iter().any(|c| c == want), "missing {want}");
        }
    }

    /// The examples of the lesson, recomputed with the engine.
    #[test]
    fn example_5_2_0_10_pre_images_are_right() {
        use crate::engine::finite_map::FnTable;
        use crate::engine::preimage::preimage;
        // X = {1,2,3,4} -> indices 0..3; Y = {a,b,c,d} -> 0..3; f = (b, b, c, d)
        let f = FnTable::new(4, vec![1, 1, 2, 3]).unwrap();
        assert_eq!(preimage(&f, 0b0010), 0b0011); // {b} -> {1,2}
        assert_eq!(preimage(&f, 0b1110), 0b1111); // {b,c,d} -> X
        assert_eq!(preimage(&f, 0b0001), 0); // {a} -> empty
        assert_eq!(preimage(&f, 0b0101), 0b0100); // {a,c} -> {3}
    }

    #[test]
    fn counterexample_after_prop_5_2_0_6_is_right() {
        use crate::engine::compose::compose;
        use crate::engine::finite_map::{classify, FnTable};
        let f = FnTable::new(2, vec![0]).unwrap();
        let g = FnTable::new(1, vec![0, 0]).unwrap();
        let gf = compose(&f, &g).unwrap();
        assert!(classify(&gf).bijective);
        assert!(!classify(&f).missed.is_empty());
        assert!(classify(&g).collision.is_some());
    }
}
