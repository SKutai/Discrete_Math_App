//! Notes §3.1 Relations (pp. 63-67).
//!
//! Conventions (from the notes): a relation between `A` and `B` is any subset of `A x B`; `(a, b) in R`
//! is written `aRb`; exactly four properties (reflexive, symmetric, transitive, antisymmetric) for
//! `R` on `A`; partial order = reflexive + antisymmetric + transitive; `0` is a natural number;
//! `b | a` is written only for `b != 0`. All prose is ours; the 3^k relation replaces the notes' 2^k one.

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, Rng, SectionBundle};

use crate::engine::{
    check, check_all, equivalence_closure, is_witness, reflexive_closure, symmetric_closure,
    transitive_closure, BiRelation, Property, Relation, Verdict, Witness, PROPERTIES,
};

pub const SECTION: &str = "3.1";
pub const LAB_RELATION_EDITOR: &str = "relation-editor";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 3,
        chapter_title: "Equivalence Relations",
        title: "Relations",
        pages: (63, 67),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_RELATION_EDITOR,
            title: "Relation editor",
            description: r"Switch pairs on and off in a grid for a relation $R$ on $\{1, \dots, n\}$ (row $a$, column $b$ is on exactly when $aRb$) and see which of the four properties hold, with a witness for each one that fails. A digraph view draws the same relation as arrows between dots, and a “Repair it” panel shows the smallest relation containing $R$ that has a chosen property (extra, not in the notes). When $R$ is an equivalence relation, its classes $[x]$ are listed (Notes §3.2); otherwise the first failing property is shown with its witness.",
        }],
        puzzles: vec![pow3_transitive(), pow3_antisymmetric()],
        practice: vec![
            PracticeGen {
                id: "property-checklist",
                title: "Which properties hold?",
                generate: gen_checklist,
            },
            PracticeGen {
                id: "counterexample",
                title: "Find a counterexample",
                generate: gen_counterexample,
            },
            PracticeGen {
                id: "read-notation",
                title: "Read the notation",
                generate: gen_read_notation,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"Chapter 3 is about sorting objects into groups by a rule of your choosing. The tool for stating such a rule is a relation: a precise way of saying which objects are connected to which. This section sets up the language, namely what a relation is, how it is written, and four properties that a relation on a single set may or may not have. Later sections use these properties to define equivalence relations.",
        )
        .cite(Cite::section(SECTION, 63)),
        Block::heading("What is a relation?"),
        Block::definition(
            "Relation",
            r"A relation between sets $A$ and $B$ is any subset $R \subseteq A \times B$. When $A = B$ we also say that $R$ is a relation on $A$, and we may write $(A, R)$ for it; then $R \subseteq A \times A$.",
        )
        .cite(Cite::section(SECTION, 63)),
        Block::paragraph(
            r"Nothing else is required: every subset of $A \times B$ counts, including the empty set and $A \times B$ itself. Functions are a particular type of relation too, but they are treated separately, in Chapter 5.",
        )
        .cite(Cite::section(SECTION, 63)),
        Block::example(
            Some("A relation between two different sets"),
            r"Let $A := \{2, 4, 6\}$ and $B := \{u, v\}$. Then $A \times B = \{(2, u), (2, v), (4, u), (4, v), (6, u), (6, v)\}$ has six elements, so it has $2^6 = 64$ subsets, and each of them is a relation between $A$ and $B$. Two of them are $R_1 := \{(2, v), (4, u), (4, v)\}$ and $R_2 := \{(2, u), (4, u), (6, u)\}$. The pair $(4, u)$ lies in $R_1$, so we write $4 \mathrel{R_1} u$; the pair $(2, u)$ does not, so $2 \not\mathrel{R_1} u$. In the same way $4 \mathrel{R_1} v$, $6 \not\mathrel{R_1} v$, $2 \mathrel{R_2} u$, $6 \mathrel{R_2} u$ and $2 \not\mathrel{R_2} v$. This example is of the same kind as Example 3.1.0.1 of the notes.",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.1", 63)),
        Block::heading("Writing relations"),
        Block::remark(
            r"Two points about notation. (a) For a relation $R$ between $A$ and $B$, the statements $(a, b) \in R$ and $aRb$ say exactly the same thing. The form $aRb$ is just a shorthand; a slash through the symbol, as in $a \not\mathrel{R} b$, means $(a, b) \notin R$. (b) A sentence such as “define $R$ by $aRb \iff$ (some condition)” is a definition. It fixes the test that decides whether a given pair is related, and no proof is called for.",
        )
        .cite(Cite::item(SECTION, "Remark 3.1.0.2", 64)),
        Block::example(
            Some("A rule on the real numbers"),
            r"Define a relation $R \subseteq \mathbb{R} \times \mathbb{R}$ by $aRb \iff a + 1 < b$. Then $3 \mathrel{R} 5$, $0 \mathrel{R} \tfrac{3}{2}$ and $\pi \mathrel{R} 5$ (because $\pi + 1 < 4.2 < 5$), while $\tfrac{3}{2} \not\mathrel{R} 0$ and $2 \not\mathrel{R} 3$ (because $2 + 1 = 3$ is not less than $3$). Compare Example 3.1.0.3 of the notes, which uses the plain order $a < b$.",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.3", 64)),
        Block::example(
            Some("A rule on pairs of integers"),
            r"Define a relation $R$ on $\mathbb{Z} \times \mathbb{Z}$ by $(a, b) \mathrel{R} (c, d) \iff a + d = b + c$. Then $(5, 2) \mathrel{R} (7, 4)$ because $5 + 4 = 9 = 2 + 7$, and $(-4, 5) \mathrel{R} (0, 9)$ because $(-4) + 9 = 5 = 5 + 0$, and $(1, 1) \mathrel{R} (6, 6)$ because $1 + 6 = 7 = 1 + 6$. On the other hand $(1, 2) \not\mathrel{R} (3, 3)$ because $1 + 3 = 4$ but $2 + 3 = 5$. Here the objects being related are themselves pairs. This is a rule of the same kind as the one in Example 3.1.0.4 of the notes.",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.4", 64)),
        Block::heading("Four properties"),
        Block::definition(
            "Reflexive, symmetric, transitive, antisymmetric",
            r"Let $A$ be a set and $R \subseteq A \times A$ a relation. (a) $R$ is reflexive if $aRa$ for all $a \in A$. (b) $R$ is symmetric if for all $a, b \in A$, $aRb$ implies $bRa$. (c) $R$ is transitive if for all $a, b, c \in A$, ($aRb$ and $bRc$) implies $aRc$. (d) $R$ is antisymmetric if for all $a, b \in A$, ($aRb$ and $bRa$) implies $a = b$.",
        )
        .cite(Cite::item(SECTION, "Definition 3.1.0.5", 65)),
        Block::paragraph(
            r"These four are defined only for a relation on one set $A$, not for a relation between two different sets. Each failure has a recognisable shape, a witness: a reflexive failure is one element $a$ with $a \not\mathrel{R} a$; a symmetric failure is a pair with $aRb$ but $b \not\mathrel{R} a$; a transitive failure is a chain $aRb$, $bRc$ with $a \not\mathrel{R} c$ (the elements need not be distinct, so $(a, b, a)$ is allowed); an antisymmetric failure is two different elements $a \ne b$ with both $aRb$ and $bRa$.",
        )
        .cite(Cite::item(SECTION, "Definition 3.1.0.5", 65)),
        Block::paragraph(
            r"Properties (b), (c) and (d) have the form “whenever this happens, then that”. If “this” never happens, the statement is true for lack of cases to check; we say it holds vacuously. The empty relation on a nonempty set is symmetric, transitive and antisymmetric for exactly this reason, but it is not reflexive, because reflexivity demands something for every element.",
        ),
        Block::paragraph(
            r"The relation editor below lets you switch pairs on and off and watch the four verdicts change. Its grid follows one convention throughout: the row is the first coordinate, so the cell in row $a$ and column $b$ is on exactly when $aRb$.",
        ),
        Block::lab(LAB_RELATION_EDITOR),
        Block::heading("Proving and disproving"),
        Block::paragraph(
            r"The notes follow one working rule, and so do the labs and practice questions of this app: if a relation has a property, we prove it for all elements; if it lacks a property, we give one specific counterexample. A single witness settles a failure.",
        )
        .cite(Cite::section(SECTION, 66)),
        Block::example(
            Some("The order ≥ on the real numbers"),
            r"Consider $(\mathbb{R}, \ge)$. It is reflexive because $x \ge x$ for every $x$. It is not symmetric: $5 \ge -2$, but $-2 \ge 5$ is false. It is antisymmetric: if $x \ge y$ and $y \ge x$ then $x = y$. It is transitive: if $x \ge y$ and $y \ge z$ then $x \ge z$. (Both facts follow directly from the definition of $\ge$ on the real numbers, as in the Chapter 1 exercises.)",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.6", 66)),
        Block::definition(
            "Partial order",
            r"A relation that is reflexive, antisymmetric and transitive is called a partial order. So $\ge$ on $\mathbb{R}$ is a partial order.",
        )
        .cite(Cite::section(SECTION, 66)),
        Block::heading("A relation on the natural numbers"),
        Block::remark(
            r"In these notes the natural numbers start at zero: $\mathbb{N} = \{0, 1, 2, \dots\}$. This matters below, because $0$ needs its own case in one proof.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.3", 5)),
        Block::example(
            Some("Multiplying by a power of 3"),
            r"Define a relation $\sim$ on $\mathbb{N}$ by $a \sim b \iff b = 3^k \cdot a$ for some integer $k \ge 0$. (This is a variation on Example 3.1.0.7 of the notes, which uses powers of $2$.) Reflexive: $a = 3^0 \cdot a$, so $a \sim a$. Not symmetric: $3 = 3^1 \cdot 1$ gives $1 \sim 3$, but $3 \not\sim 1$, since $3^k \cdot 3 \ge 3 > 1$ for every $k \ge 0$. Transitive: if $a \sim b$ and $b \sim c$, then $b = 3^k \cdot a$ and $c = 3^{\ell} \cdot b$ with integers $k, \ell \ge 0$, so $c = 3^{\ell} \cdot (3^k \cdot a) = 3^{k + \ell} \cdot a$ with $k + \ell \ge 0$, that is $a \sim c$. Antisymmetric: suppose $a \sim b$ and $b \sim a$, say $b = 3^k \cdot a$ and $a = 3^{\ell} \cdot b$ with $k, \ell \ge 0$. If $a = 0$, then $b = 3^k \cdot 0 = 0 = a$. If $a \ne 0$, then $a = 3^{k + \ell} \cdot a$, and dividing by $a$ gives $3^{k + \ell} = 1$; since $k + \ell \ge 0$ this forces $k + \ell = 0$, so $k = \ell = 0$ and $b = a$. The case $a = 0$ is separate because we may not divide by $0$. So $\sim$ is a partial order on $\mathbb{N}$.",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.7", 66)),
        Block::paragraph(
            r"Now rebuild the two longest arguments yourself. In each puzzle, put the steps in an order where every step uses only what came before it, and leave out the steps that do not belong.",
        ),
        Block::puzzle("pow3-transitive"),
        Block::puzzle("pow3-antisymmetric"),
        Block::heading("A cycle"),
        Block::example(
            Some("Three elements in a circle"),
            r"Let $X = \{x, y, z\}$ and let $\sim$ be the relation on $X$ with $x \sim y$, $y \sim z$ and $z \sim x$, and no other related pairs. It is not reflexive, since $x \not\sim x$. It is not symmetric: $x \sim y$ but $y \not\sim x$. It is not transitive: $x \sim y$ and $y \sim z$, but $x \not\sim z$. It is antisymmetric, vacuously: no two elements are related in both directions, and no element is related to itself, so the condition “$a \sim b$ and $b \sim a$ implies $a = b$” never has anything to check. The notes discuss the same three-element cycle in Example 3.1.0.8 (with the elements called $R$, $P$, $S$) and list antisymmetric among the properties it lacks; by Definition 3.1.0.5 the relation is antisymmetric, so this app reports it that way.",
        )
        .cite(Cite::item(SECTION, "Example 3.1.0.8", 66)),
        Block::heading("Common mistakes"),
        Block::pitfall(
            r"Antisymmetric does not mean “not symmetric”. Any subset of the diagonal $\{(a, a) : a \in A\}$, the empty relation included, is both symmetric and antisymmetric. On $\{1, 2, 3\}$ the relation $\{(1, 2), (2, 1), (2, 3)\}$ is neither: $(2, 3)$ has no mirror image, and $1 \ne 2$ are related both ways.",
        ),
        Block::pitfall(
            r"Reflexivity depends on the set $A$, not only on the listed pairs. The relation $\{(1, 1), (2, 2)\}$ is reflexive on $A = \{1, 2\}$ but not on $A = \{1, 2, 3\}$, where $3 \not\mathrel{R} 3$. Always know the set.",
        ),
        Block::pitfall(
            r"Take “$a$ divides $b$” on $\mathbb{N}$. Since $a \mid b$ is only written for $a \ne 0$, the statement $0 \mid 0$ is not defined, so $0$ is not related to itself and the relation is not reflexive, even though $a \mid a$ holds for every $a \ne 0$.",
        )
        .cite(Cite::item("1.1", "Definition 1.1.0.5", 7)),
        Block::heading("Practice"),
        Block::practice("property-checklist"),
        Block::practice("counterexample"),
        Block::practice("read-notation"),
    ]
}

// ---------------------------------------------------------------- puzzles

fn pow3_transitive() -> Puzzle {
    Puzzle {
        id: "pow3-transitive",
        title: "The power-of-3 relation is transitive",
        claim: r"Let $\sim$ be the relation on $\mathbb{N}$ with $a \sim b \iff b = 3^k \cdot a$ for some integer $k \ge 0$. Then $\sim$ is transitive.",
        cite: Some(Cite::item(SECTION, "Example 3.1.0.7", 66)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $a, b, c \in \mathbb{N}$ with $a \sim b$ and $b \sim c$.",
                after: &[],
            },
            Step {
                id: "unpack",
                text: r"By the definition of $\sim$ there are integers $k, \ell \ge 0$ with $b = 3^k \cdot a$ and $c = 3^{\ell} \cdot b$.",
                after: &["assume"],
            },
            Step {
                id: "substitute",
                text: r"Substituting the first equation into the second gives $c = 3^{\ell} \cdot (3^k \cdot a) = 3^{k + \ell} \cdot a$.",
                after: &["unpack"],
            },
            Step {
                id: "exponent",
                text: r"The number $k + \ell$ is an integer, and $k + \ell \ge 0$ because $k \ge 0$ and $\ell \ge 0$.",
                after: &["unpack"],
            },
            Step {
                id: "conclude",
                text: r"So $c = 3^{k + \ell} \cdot a$ with an integer $k + \ell \ge 0$, which means $a \sim c$.",
                after: &["substitute", "exponent"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "reversed",
                text: r"By the definition of $\sim$ there are integers $k, \ell \ge 0$ with $a = 3^k \cdot b$ and $b = 3^{\ell} \cdot c$.",
                why: r"The direction is reversed. $a \sim b$ says that $b$ is $a$ times a power of $3$, that is $b = 3^k \cdot a$. The step describes $b \sim a$ and $c \sim b$ instead.",
            },
            Distractor {
                id: "wrong-way",
                text: r"Hence $c \sim a$.",
                why: r"Transitivity asks for $a \sim c$, not $c \sim a$. The relation is not symmetric ($1 \sim 3$ but $3 \not\sim 1$), so $c \sim a$ does not follow in general.",
            },
        ],
    }
}

fn pow3_antisymmetric() -> Puzzle {
    Puzzle {
        id: "pow3-antisymmetric",
        title: "The power-of-3 relation is antisymmetric",
        claim: r"Let $\sim$ be the relation on $\mathbb{N}$ with $a \sim b \iff b = 3^k \cdot a$ for some integer $k \ge 0$. Then $\sim$ is antisymmetric. (Remember $0 \in \mathbb{N}$: treat the case $a = 0$ first, then the case $a \ne 0$.)",
        cite: Some(Cite::item(SECTION, "Example 3.1.0.7", 66)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $a, b \in \mathbb{N}$ with $a \sim b$ and $b \sim a$. We must show $a = b$.",
                after: &[],
            },
            Step {
                id: "unpack",
                text: r"By the definition of $\sim$ there are integers $k, \ell \ge 0$ with $b = 3^k \cdot a$ and $a = 3^{\ell} \cdot b$.",
                after: &["assume"],
            },
            Step {
                id: "zero-case",
                text: r"Case $a = 0$: then $b = 3^k \cdot 0 = 0 = a$.",
                after: &["unpack"],
            },
            Step {
                id: "nonzero-case",
                text: r"Case $a \ne 0$: substituting gives $a = 3^{\ell} \cdot (3^k \cdot a) = 3^{k + \ell} \cdot a$, and dividing by $a \ne 0$ gives $3^{k + \ell} = 1$.",
                after: &["zero-case"],
            },
            Step {
                id: "exponent-zero",
                text: r"A power $3^m$ with an integer $m \ge 0$ equals $1$ only for $m = 0$. So $k + \ell = 0$, and since $k, \ell \ge 0$ this forces $k = \ell = 0$.",
                after: &["nonzero-case"],
            },
            Step {
                id: "back-substitute",
                text: r"Hence $b = 3^0 \cdot a = a$.",
                after: &["exponent-zero"],
            },
            Step {
                id: "conclude",
                text: r"In both cases $a = b$, so $\sim$ is antisymmetric.",
                after: &["back-substitute"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "divide-always",
                text: r"Divide $a = 3^{k + \ell} \cdot a$ by $a$; this is allowed for every $a \in \mathbb{N}$, so no case split is needed.",
                why: r"Division by $0$ is not allowed, and $0 \in \mathbb{N}$. For $a = 0$ the equation $a = 3^{k + \ell} \cdot a$ says $0 = 0$ and tells us nothing about $k + \ell$, which is why $a = 0$ needs its own case.",
            },
            Distractor {
                id: "no-nonzero",
                text: r"The case $a \ne 0$ cannot happen, because $a \sim b$ forces $a = 0$.",
                why: r"False: $1 \sim 3$ because $3 = 3^1 \cdot 1$, and $a = 1 \ne 0$. The case $a \ne 0$ really occurs (for example $a = b = 1$), so it must be handled.",
            },
        ],
    }
}

// ---------------------------------------------------------------- helpers

/// A `Relation` from indices that are in range by construction (`n <= 5`, every index `< n`).
fn build(n: usize, pairs: &[(usize, usize)]) -> Relation {
    Relation::from_pairs(n, pairs).expect("generator indices are below n, and n is at most 5")
}

/// `\{x, y, z\}` or `\varnothing`.
fn set_tex(items: &[String]) -> String {
    if items.is_empty() {
        r"\varnothing".to_string()
    } else {
        let mut s = String::from(r"\{");
        s.push_str(&items.join(", "));
        s.push_str(r"\}");
        s
    }
}

/// `\{1, ..., n\}`.
fn numbers_tex(n: usize) -> String {
    let items: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
    set_tex(&items)
}

fn relation_tex(r: &Relation) -> String {
    let items: Vec<String> = r
        .pairs()
        .iter()
        .map(|&(a, b)| format!("({}, {})", a + 1, b + 1))
        .collect();
    set_tex(&items)
}

fn random_pairs(rng: &mut Rng, n: usize, density: i64) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for a in 0..n {
        for b in 0..n {
            if rng.range(0, 99) < density {
                v.push((a, b));
            }
        }
    }
    v
}

fn property_name(p: Property) -> &'static str {
    match p {
        Property::Reflexive => "reflexive",
        Property::Symmetric => "symmetric",
        Property::Transitive => "transitive",
        Property::Antisymmetric => "antisymmetric",
    }
}

fn capitalised(p: Property) -> &'static str {
    match p {
        Property::Reflexive => "Reflexive",
        Property::Symmetric => "Symmetric",
        Property::Transitive => "Transitive",
        Property::Antisymmetric => "Antisymmetric",
    }
}

/// Why a witness is a counterexample (elements shown 1-based).
fn witness_sentence(w: &Witness) -> String {
    match *w {
        Witness::MissingLoop { a } => {
            let x = a + 1;
            format!(r"$({x}, {x}) \notin R$, so {x} is not related to itself")
        }
        Witness::OneWay { a, b } => {
            let (x, y) = (a + 1, b + 1);
            format!(r"$({x}, {y}) \in R$ but $({y}, {x}) \notin R$")
        }
        Witness::BrokenChain { a, b, c } => {
            let (x, y, z) = (a + 1, b + 1, c + 1);
            format!(r"$({x}, {y}) \in R$ and $({y}, {z}) \in R$, but $({x}, {z}) \notin R$")
        }
        Witness::TwoWay { a, b } => {
            let (x, y) = (a + 1, b + 1);
            format!(r"$({x}, {y}) \in R$ and $({y}, {x}) \in R$ although ${x} \ne {y}$")
        }
    }
}

fn verdict_sentence(p: Property, v: &Verdict) -> String {
    let name = capitalised(p);
    match v {
        Verdict::Holds { vacuous: false } => format!("{name}: yes."),
        Verdict::Holds { vacuous: true } => {
            let reason = match p {
                Property::Reflexive => "there are no elements to check",
                Property::Symmetric => "$R$ has no pairs at all",
                Property::Transitive => "there is no chain $aRb$, $bRc$ to check",
                Property::Antisymmetric => {
                    "no two elements, not even an element with itself, are related both ways"
                }
            };
            format!("{name}: yes, vacuously, because {reason}.")
        }
        Verdict::Fails(w) => format!("{name}: no, {}.", witness_sentence(w)),
    }
}

// ---------------------------------------------------------------- G1.1

fn gen_checklist(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let n = usize::try_from(rng.range(2, 4)).unwrap_or(3);
    let density = rng.range(20, 80);
    let mut r = build(n, &random_pairs(&mut rng, n, density));
    if rng.coin() {
        r = match rng.index(4) {
            0 => reflexive_closure(&r),
            1 => symmetric_closure(&r),
            2 => transitive_closure(&r),
            _ => equivalence_closure(&r),
        };
    }
    let verdicts = check_all(&r);
    let correct: BTreeSet<usize> = verdicts
        .iter()
        .enumerate()
        .filter(|(_, (_, v))| matches!(v, Verdict::Holds { .. }))
        .map(|(i, _)| i)
        .collect();
    let details = verdicts
        .iter()
        .map(|(p, v)| verdict_sentence(*p, v))
        .collect::<Vec<_>>()
        .join(" ");
    let explanation = if correct.is_empty() {
        format!("$R$ has none of the four properties, so no box should be ticked. {details}")
    } else {
        details
    };
    Question {
        prompt: format!(
            r"Let $A = {}$ and let $R$ be the relation on $A$ given by $R = {}$. Tick every property that $R$ has (it may have none of them, or all four).",
            numbers_tex(n),
            relation_tex(&r)
        ),
        kind: QuestionKind::SelectMany {
            options: PROPERTIES
                .iter()
                .map(|p| property_name(*p).to_string())
                .collect(),
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G1.2

/// All candidate witnesses of the shape belonging to `p`, over `0..n`.
fn candidates(p: Property, n: usize) -> Vec<Witness> {
    let mut v = Vec::new();
    for a in 0..n {
        match p {
            Property::Reflexive => v.push(Witness::MissingLoop { a }),
            Property::Symmetric => {
                for b in 0..n {
                    v.push(Witness::OneWay { a, b });
                }
            }
            Property::Antisymmetric => {
                for b in 0..n {
                    v.push(Witness::TwoWay { a, b });
                }
            }
            Property::Transitive => {
                for b in 0..n {
                    for c in 0..n {
                        v.push(Witness::BrokenChain { a, b, c });
                    }
                }
            }
        }
    }
    v
}

/// Candidates split into (real witnesses, non-witnesses) by the engine's `is_witness`.
fn split_candidates(r: &Relation, p: Property) -> (Vec<Witness>, Vec<Witness>) {
    candidates(p, r.n())
        .into_iter()
        .partition(|w| is_witness(r, w))
}

/// A relation that fails `p` with at least 3 non-witness candidates (used if sampling fails).
fn fallback(p: Property) -> Relation {
    match p {
        Property::Reflexive => build(4, &[(0, 0), (1, 1), (2, 2)]),
        Property::Symmetric => build(3, &[(0, 1)]),
        Property::Transitive => build(3, &[(0, 1), (1, 2)]),
        Property::Antisymmetric => build(3, &[(0, 1), (1, 0)]),
    }
}

fn witness_option(w: &Witness) -> String {
    match *w {
        Witness::MissingLoop { a } => format!("$a = {}$", a + 1),
        Witness::OneWay { a, b } | Witness::TwoWay { a, b } => {
            format!("$(a, b) = ({}, {})$", a + 1, b + 1)
        }
        Witness::BrokenChain { a, b, c } => {
            format!("$(a, b, c) = ({}, {}, {})$", a + 1, b + 1, c + 1)
        }
    }
}

/// Why a candidate is or is not a counterexample.
fn describe(r: &Relation, w: &Witness) -> String {
    let yes = "this is a counterexample";
    match *w {
        Witness::MissingLoop { a } => {
            let x = a + 1;
            if r.contains(a, a) {
                format!(r"$({x}, {x}) \in R$, so {x} is related to itself: not a counterexample")
            } else {
                format!(r"$({x}, {x}) \notin R$, so {yes}")
            }
        }
        Witness::OneWay { a, b } => {
            let (x, y) = (a + 1, b + 1);
            if a == b {
                format!(
                    "a pair $({x}, {x})$ is its own mirror image, so it can never break symmetry"
                )
            } else if !r.contains(a, b) {
                format!(
                    r"$({x}, {y}) \notin R$, so there is nothing to mirror: not a counterexample"
                )
            } else if r.contains(b, a) {
                format!(r"both $({x}, {y})$ and $({y}, {x})$ are in $R$: not a counterexample")
            } else {
                format!(r"$({x}, {y}) \in R$ but $({y}, {x}) \notin R$, so {yes}")
            }
        }
        Witness::BrokenChain { a, b, c } => {
            let (x, y, z) = (a + 1, b + 1, c + 1);
            if !r.contains(a, b) {
                format!(r"$({x}, {y}) \notin R$, so no chain starts here: not a counterexample")
            } else if !r.contains(b, c) {
                format!(r"$({y}, {z}) \notin R$, so the chain breaks off: not a counterexample")
            } else if r.contains(a, c) {
                format!(r"$({x}, {z}) \in R$, so the chain closes up: not a counterexample")
            } else {
                format!(
                    r"$({x}, {y}) \in R$, $({y}, {z}) \in R$ and $({x}, {z}) \notin R$, so {yes}"
                )
            }
        }
        Witness::TwoWay { a, b } => {
            let (x, y) = (a + 1, b + 1);
            if a == b {
                "the two elements must be different: not a counterexample".to_string()
            } else if !r.contains(a, b) {
                format!(r"$({x}, {y}) \notin R$: not a counterexample")
            } else if !r.contains(b, a) {
                format!(
                    r"$({y}, {x}) \notin R$, so the pair is only related one way: not a counterexample"
                )
            } else {
                format!(r"$({x}, {y}) \in R$ and $({y}, {x}) \in R$ with ${x} \ne {y}$, so {yes}")
            }
        }
    }
}

fn counterexample_tail(p: Property) -> &'static str {
    match p {
        Property::Reflexive => {
            r"$R$ is not reflexive. Which choice is a counterexample, that is, an element $a$ with $(a, a) \notin R$?"
        }
        Property::Symmetric => {
            r"$R$ is not symmetric. Which choice is a counterexample, that is, a pair $(a, b)$ with $(a, b) \in R$ but $(b, a) \notin R$?"
        }
        Property::Transitive => {
            r"$R$ is not transitive. Which choice is a counterexample, that is, a triple $(a, b, c)$ with $(a, b) \in R$ and $(b, c) \in R$ but $(a, c) \notin R$?"
        }
        Property::Antisymmetric => {
            r"$R$ is not antisymmetric. Which choice is a counterexample, that is, a pair $(a, b)$ with $a \ne b$, $(a, b) \in R$ and $(b, a) \in R$?"
        }
    }
}

/// The relation, the property it fails, the four options (exactly one is a witness) and the
/// index of the witness. Exactly-one is guaranteed by construction and re-checked in the tests.
fn counterexample_parts(seed: u64) -> (Relation, Property, Vec<Witness>, usize) {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let p = PROPERTIES
        .get(rng.index(PROPERTIES.len()))
        .copied()
        .unwrap_or(Property::Transitive);
    let mut found = None;
    for _ in 0..300 {
        let n = usize::try_from(rng.range(3, 5)).unwrap_or(4);
        let density = rng.range(25, 75);
        let r = build(n, &random_pairs(&mut rng, n, density));
        let (ws, nws) = split_candidates(&r, p);
        if !ws.is_empty() && nws.len() >= 3 {
            found = Some((r, ws, nws));
            break;
        }
    }
    let (r, ws, mut nws) = found.unwrap_or_else(|| {
        let r = fallback(p);
        let (ws, nws) = split_candidates(&r, p);
        (r, ws, nws)
    });
    rng.shuffle(&mut nws);
    let mut options: Vec<Witness> = nws.into_iter().take(3).collect();
    if let Some(w) = rng.pick(&ws).copied() {
        options.push(w);
    }
    rng.shuffle(&mut options);
    let correct = options.iter().position(|w| is_witness(&r, w)).unwrap_or(0);
    (r, p, options, correct)
}

fn gen_counterexample(seed: u64) -> Question {
    let (r, p, options, correct) = counterexample_parts(seed);
    let explanation = format!(
        "Check each choice against $R$. {}",
        options
            .iter()
            .map(|w| format!("{}: {}.", witness_option(w), describe(&r, w)))
            .collect::<Vec<_>>()
            .join(" ")
    );
    debug_assert!(matches!(check(&r, p), Verdict::Fails(_)));
    Question {
        prompt: format!(
            r"Let $A = {}$ and let $R$ be the relation on $A$ given by $R = {}$. {} Exactly one of the four choices works.",
            numbers_tex(r.n()),
            relation_tex(&r),
            counterexample_tail(p)
        ),
        kind: QuestionKind::MultipleChoice {
            options: options.iter().map(witness_option).collect(),
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G1.3

const B_NAMES: [&str; 4] = ["u", "v", "w", "z"];

fn b_name(y: usize) -> &'static str {
    B_NAMES.get(y).copied().unwrap_or("u")
}

fn statement_tex(x: usize, y: usize, related_form: bool) -> String {
    let rel = if related_form {
        r"\mathrel{R}"
    } else {
        r"\not\mathrel{R}"
    };
    format!("${} {} {}$", x + 1, rel, b_name(y))
}

fn gen_read_notation(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let na = usize::try_from(rng.range(2, 4)).unwrap_or(3);
    let nb = usize::try_from(rng.range(2, 4)).unwrap_or(3);
    let density = rng.range(30, 60);
    let mut pairs = Vec::new();
    for x in 0..na {
        for y in 0..nb {
            if rng.range(0, 99) < density {
                pairs.push((x, y));
            }
        }
    }
    let bi = BiRelation::from_pairs(na, nb, &pairs)
        .expect("indices are below na and nb, which are at most 4");
    let mut cells = Vec::new();
    for x in 0..na {
        for y in 0..nb {
            cells.push((x, y));
        }
    }
    rng.shuffle(&mut cells);
    cells.truncate(4);
    // (x, y, statement is written "x R y" rather than "x not-R y")
    let mut stmts: Vec<(usize, usize, bool)> =
        cells.iter().map(|&(x, y)| (x, y, rng.coin())).collect();
    let truth = |s: &(usize, usize, bool)| bi.contains(s.0, s.1) == s.2;
    if stmts.iter().all(truth) || stmts.iter().all(|s| !truth(s)) {
        if let Some(s) = stmts.first_mut() {
            s.2 = !s.2;
        }
    }
    let correct: BTreeSet<usize> = stmts
        .iter()
        .enumerate()
        .filter(|(_, s)| truth(s))
        .map(|(i, _)| i)
        .collect();
    let a_items: Vec<String> = (1..=na).map(|i| i.to_string()).collect();
    let b_items: Vec<String> = (0..nb).map(|y| b_name(y).to_string()).collect();
    let r_items: Vec<String> = bi
        .pairs()
        .iter()
        .map(|&(x, y)| format!("({}, {})", x + 1, b_name(y)))
        .collect();
    let explanation = stmts
        .iter()
        .map(|s| {
            let related = bi.contains(s.0, s.1);
            format!(
                r"{}: $({}, {}) {} R$, so this statement is {}.",
                statement_tex(s.0, s.1, s.2),
                s.0 + 1,
                b_name(s.1),
                if related { r"\in" } else { r"\notin" },
                if truth(s) { "true" } else { "false" }
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    Question {
        prompt: format!(
            r"Let $A = {}$ and $B = {}$, and let $R \subseteq A \times B$ be the relation $R = {}$. Tick every statement that is true. (A slash through $R$ means “not related”.)",
            set_tex(&a_items),
            set_tex(&b_items),
            set_tex(&r_items)
        ),
        kind: QuestionKind::SelectMany {
            options: stmts.iter().map(|s| statement_tex(s.0, s.1, s.2)).collect(),
            correct,
        },
        explanation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzles_accept_alternative_orders() {
        let t = pow3_transitive();
        assert!(
            t.check(&["assume", "unpack", "exponent", "substitute", "conclude"])
                .solved
        );
        assert!(!t.check(&["assume", "conclude"]).solved);
        assert!(
            !t.check(&[
                "assume",
                "unpack",
                "substitute",
                "exponent",
                "wrong-way",
                "conclude"
            ])
            .solved
        );
        let a = pow3_antisymmetric();
        assert!(
            a.check(&[
                "assume",
                "unpack",
                "zero-case",
                "nonzero-case",
                "exponent-zero",
                "back-substitute",
                "conclude"
            ])
            .solved
        );
        assert!(
            !a.check(&["assume", "unpack", "nonzero-case", "zero-case"])
                .solved
        );
        assert!(!a.check(&["assume", "divide-always"]).solved);
    }

    #[test]
    fn generators_are_consistent() {
        let seeds = (0..200u64).chain([u64::MAX, u64::MAX - 1]);
        for seed in seeds {
            for g in section().practice {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                assert!(!q.explanation.is_empty());
            }
            // G1.1 matches the engine
            let q = gen_checklist(seed);
            if let QuestionKind::SelectMany { options, correct } = &q.kind {
                assert_eq!(options.len(), 4);
                assert!(correct.len() <= 4);
            } else {
                panic!("checklist must be SelectMany");
            }
            // G1.2: four distinct options, exactly one engine-valid witness
            let (r, p, options, correct) = counterexample_parts(seed);
            assert_eq!(options.len(), 4, "seed {seed}");
            let distinct: BTreeSet<String> = options.iter().map(witness_option).collect();
            assert_eq!(distinct.len(), 4, "seed {seed}");
            let valid: Vec<usize> = (0..4).filter(|&i| is_witness(&r, &options[i])).collect();
            assert_eq!(valid, vec![correct], "seed {seed}");
            assert!(matches!(check(&r, p), Verdict::Fails(_)));
            // G1.3: four distinct statements, a mixture of true and false
            if let QuestionKind::SelectMany { options, correct } = &gen_read_notation(seed).kind {
                let distinct: BTreeSet<&String> = options.iter().collect();
                assert_eq!(distinct.len(), 4);
                assert!(!correct.is_empty() && correct.len() < 4);
            } else {
                panic!("read-notation must be SelectMany");
            }
        }
    }

    #[test]
    fn checklist_answer_equals_engine() {
        for seed in 0..200u64 {
            let q = gen_checklist(seed);
            // Rebuild the same relation and compare with check_all.
            let mut rng = Rng::new(seed);
            let n = usize::try_from(rng.range(2, 4)).unwrap_or(3);
            let density = rng.range(20, 80);
            let mut r = build(n, &random_pairs(&mut rng, n, density));
            if rng.coin() {
                r = match rng.index(4) {
                    0 => reflexive_closure(&r),
                    1 => symmetric_closure(&r),
                    2 => transitive_closure(&r),
                    _ => equivalence_closure(&r),
                };
            }
            let expected: BTreeSet<usize> = check_all(&r)
                .iter()
                .enumerate()
                .filter(|(_, (_, v))| matches!(v, Verdict::Holds { .. }))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(q.correct_answer(), dm_kit::Answer::Choices(expected));
        }
    }

    #[test]
    fn fallbacks_are_valid() {
        for p in PROPERTIES {
            let r = fallback(p);
            let (ws, nws) = split_candidates(&r, p);
            assert!(!ws.is_empty() && nws.len() >= 3);
        }
    }

    #[test]
    fn lesson_cites_every_definition_and_example() {
        use dm_kit::BlockKind;
        for b in lesson() {
            match b.kind {
                BlockKind::Definition { .. } | BlockKind::Example { .. } | BlockKind::Remark(_) => {
                    assert!(b.cite.is_some(), "{:?}", b.kind)
                }
                _ => {}
            }
        }
    }

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
    }
}
