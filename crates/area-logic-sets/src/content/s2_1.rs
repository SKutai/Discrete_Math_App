//! Notes §2.1 Sets and Notation (pp. 47-54).
//!
//! Conventions (from the notes): `ℕ = {0, 1, 2, …}` contains 0; set-builder notation uses a
//! colon, `\{x \in X : P(x)\}`, because the bar is reserved for divisibility; only `⊆` is used
//! for inclusion; a set is determined by its elements, so repeats and order do not matter and
//! `a ≠ {a}`. All prose and examples are ours; the lists and counts shown in the lesson and
//! every practice answer are computed with the engine (`roster`, `builder`).

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::builder::{list, Atom, CmpOp, Pred, Window};
use crate::engine::roster::{parse_roster, power_set, SetVal};

pub const SECTION: &str = "2.1";

/// Lab id of the set-builder playground and subset checker.
pub const LAB_SET_BUILDER: &str = "set-builder-playground";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 2,
        chapter_title: "Set Theory",
        title: "Sets and Notation",
        pages: (47, 54),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_SET_BUILDER,
            title: "Set-builder playground and subset checker",
            description: "Choose a window of integers, describe two sets with conditions such as $4 \\mid x$ or $x^2 = 1$ combined by $\\wedge$, $\\vee$, $\\sim$, and see each set listed on that window. The checker then decides whether $A \\subseteq B$ there and shows a witness when it fails.",
        }],
        puzzles: vec![multiples_of_four(), sandwich_equal(), power_set_count()],
        practice: vec![
            PracticeGen {
                id: "set-builder-roster",
                title: "List a set-builder set",
                generate: gen_set_builder_roster,
            },
            PracticeGen {
                id: "roster-size",
                title: "How many elements?",
                generate: gen_roster_size,
            },
            PracticeGen {
                id: "element-or-subset",
                title: "Element or subset?",
                generate: gen_element_or_subset,
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Helpers on the engine
// ---------------------------------------------------------------------------

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Parse a roster known at compile time; the empty set if it is somehow malformed.
fn sv(text: &str) -> SetVal {
    parse_roster(text).unwrap_or_else(|_| SetVal::empty())
}

/// `\{1, 2, 3\}` for a list of integers (empty list gives `\varnothing`).
fn ints_tex(xs: &[i64]) -> String {
    if xs.is_empty() {
        return r"\varnothing".to_string();
    }
    let inner: Vec<String> = xs.iter().map(|x| x.to_string()).collect();
    format!(r"\{{{}\}}", inner.join(", "))
}

/// `\{0, 5, 10, \dots\}`-style display of the first values of an infinite set, from the engine.
fn listed_prefix_tex(w: &Window, p: &Pred) -> String {
    let xs = list(w, p).unwrap_or_default();
    let inner: Vec<String> = xs.iter().map(|x| x.to_string()).collect();
    format!(r"\{{{}, \dots\}}", inner.join(", "))
}

// ---------------------------------------------------------------------------
// Lesson
// ---------------------------------------------------------------------------

fn lesson() -> Vec<Block> {
    // Example 2.1.0.1 analogue, computed on windows.
    let sq9 = Pred::atom(Atom::SqCmp(CmpOp::Eq, 9));
    let sq9_list = ints_tex(&list(&Window::Z { lo: -20, hi: 20 }, &sq9).unwrap_or_default());
    let five = Pred::atom(Atom::Divides(5));
    let five_list = listed_prefix_tex(&Window::N { hi: 20 }, &five);
    let listing_example = leak(format!(
        r"(a) Over the integers, $x^2 = 9$ has the two solutions $3$ and $-3$, so $\{{x \in \mathbb{{Z}} : x^2 = 9\}} = {sq9_list}$. (b) Over the natural numbers, the multiples of $5$ are $0 = 5 \cdot 0$, then $5, 10, 15, 20$ and so on, so $\{{x \in \mathbb{{N}} : 5 \mid x\}} = {five_list}$. The number $0$ is in this set because $0 \in \mathbb{{N}}$ and $5 \mid 0$."
    ));

    // Example 2.1.0.2 analogue (our own sets): repeats, nesting, the empty set as an element.
    let big = sv("{m, {m, n}, m, {m}, ∅}");
    let small_l = sv("{1, 2, 3}");
    let small_m = sv("{2, 3}");
    let collapse_example = leak(format!(
        r"Let $L = {}$, $M = {}$ and $K = \{{m, \{{m, n\}}, m, \{{m\}}, \varnothing\}}$. Every element of $M$ is an element of $L$. In $K$ the letter $m$ is listed twice, but listing a thing again adds nothing, so $K = {}$. The letter $m$ and the set $\{{m\}}$ are different objects (an element and a set containing it), so $m \neq \{{m\}}$, and the two both count. Also $\{{m, n\}}$ is a single element of $K$ although it has two members of its own, and $\varnothing$ is a single element too. Hence $|L| = {}$, $|M| = {}$ and $|K| = {}$.",
        small_l.to_tex(),
        small_m.to_tex(),
        big.to_tex(),
        small_l.card().unwrap_or(0),
        small_m.card().unwrap_or(0),
        big.card().unwrap_or(0)
    ));

    // Power set example.
    let abc = sv("{a, b, c}");
    let abc_power = power_set(&abc).unwrap_or_else(|_| SetVal::empty());
    let power_example = leak(format!(
        r"For $X = {}$ the subsets are the empty set, the three one-element sets, the three two-element sets and $X$ itself, so $\mathcal{{P}}(X) = {}$. It has ${}$ elements, and $2^3 = 8$.",
        abc.to_tex(),
        abc_power.to_tex(),
        abc_power.card().unwrap_or(0)
    ));
    let power_of_empty = power_set(&SetVal::empty()).unwrap_or_else(|_| SetVal::empty());
    let empty_power_example = leak(format!(
        r"The empty set has exactly one subset, itself, so $\mathcal{{P}}(\varnothing) = {}$ and $|\mathcal{{P}}(\varnothing)| = {} = 2^0$. Notice that $\mathcal{{P}}(\varnothing)$ is not empty: it contains one element.",
        power_of_empty.to_tex(),
        power_of_empty.card().unwrap_or(0)
    ));

    vec![
        Block::paragraph(
            r"To tell someone about a collection of things you need two pieces of information: where the things may come from (the universe) and what property they must have. Suppose I want to describe the lamps in a house that are currently switched on. The universe is all lamps in the house, the property is “is on”; together they pin down the collection exactly. Mathematics communicates collections in just this way, and the language for it is set theory.",
        )
        .cite(Cite::section(SECTION, 47)),
        Block::heading("Sets and set-builder notation"),
        Block::paragraph(
            r"A set is nothing more than the answer to the question “which things belong to it?”: two sets with the same members are the same set, and there is no extra structure such as an order or a number of repetitions. Let $X$ be a set and $P(x)$ a predicate about elements of $X$. The set of all elements of $X$ that satisfy $P$ is written in set-builder notation as",
        )
        .cite(Cite::section(SECTION, 48)),
        Block::display_math(r"S := \{x \in X : P(x)\}"),
        Block::paragraph(
            r"The colon stands for “such that”: aloud, $S$ is made of those $x$ of $X$ for which $P(x)$ holds. The point of the notation is to describe a set briefly. We write a colon and not a vertical bar, because the bar already has a meaning in this course: $4 \mid x$ says that $4$ divides $x$.",
        )
        .cite(Cite::section(SECTION, 48)),
        Block::remark(
            r"The definition of $S$ uses the set $X$, which in turn needs a description from some earlier set, and so on. The way out, as in the notes, is to take one set as given from the start; for this course that set is usually $\mathbb{Z}$. We also keep the convention that $\mathbb{N} = \{0, 1, 2, \dots\}$ starts at $0$.",
        )
        .cite(Cite::section(SECTION, 48)),
        Block::example(
            Some("Listing the elements of a set-builder set"),
            listing_example,
        )
        .cite(Cite::item(SECTION, "Example 2.1.0.1", 48)),
        Block::heading("Repeats, nesting and cardinality"),
        Block::example(Some("Repeats collapse, and sets can be elements"), collapse_example)
            .cite(Cite::item(SECTION, "Example 2.1.0.2", 48)),
        Block::definition(
            "Cardinality",
            r"The number of elements of a set $X$ is its cardinality, written $|X|$. Applying the bars to a set produces a number, so $X$ is a set but $|X|$ is a number.",
        )
        .cite(Cite::section(SECTION, 49)),
        Block::paragraph(
            r"Get into the habit of naming the type of every expression you meet before you work with it. Much of the confusion about sets disappears once $m$, $\{m\}$ and $|\{m\}|$ are recognised as an element, a set and a number.",
        )
        .cite(Cite::section(SECTION, 49)),
        Block::heading("Subsets"),
        Block::definition(
            "Subset (Definition 2.1.0.3)",
            r"Let $A$ and $X$ be sets. If every $a \in A$ also satisfies $a \in X$, then $A$ is a subset of $X$, and we write $A \subseteq X$.",
        )
        .cite(Cite::item(SECTION, "Definition 2.1.0.3", 49)),
        Block::paragraph(
            r"This definition has a built-in hypothesis, like the definition of divisibility in §1.1. To prove $A \subseteq X$ you are allowed to start with “let $a \in A$” and you only have to show $a \in X$. Conversely, $A \not\subseteq X$ means that some element of $A$ is missing from $X$; such an element is a witness.",
        )
        .cite(Cite::section(SECTION, 49)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A := \{n \in \mathbb{N} : n^4 < 1000\}$ and $X := \{n \in \mathbb{N} : n^2 < 1000\}$. Then $A \subseteq X$.",
            Some(
                r"Let $a \in A$. Then $a \in \mathbb{N}$ and $a^4 < 1000$, and we must show $a^2 < 1000$. Both sides of $a^4 < 1000$ are nonnegative, so taking square roots keeps the inequality: $a^2 = \sqrt{a^4} < \sqrt{1000}$. Since $100^2 = 10000 > 1000$ we have $\sqrt{1000} < 100$, and $100 < 1000$. So $a^2 < 1000$, which together with $a \in \mathbb{N}$ says $a \in X$. As $a$ was an arbitrary element of $A$, $A \subseteq X$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.1.0.4", 49)),
        Block::remark(
            r"Before proving an inclusion, get a feel for the two sets. Here $5^4 = 625 < 1000$ but $6^4 = 1296$, so $A = \{0, 1, 2, 3, 4, 5\}$, while $31^2 = 961 < 1000$ and $32^2 = 1024$, so $X = \{0, 1, \dots, 31\}$. The inclusion is plausible, and the proof explains why it holds for every element and not only on this list.",
        ),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A = \{x \in \mathbb{Z} : 4 \mid x\}$ and $B = \{x \in \mathbb{Z} : 2 \mid x\}$. Then $A \subseteq B$.",
            Some(
                r"Let $a \in A$. Then $4 \mid a$, so $a = 4k$ for some integer $k$. Since $a = 4k = 2(2k)$ and $2k$ is an integer, $2 \mid a$. Hence $a \in B$, and so $A \subseteq B$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.1.0.5", 50)),
        Block::paragraph(
            r"The reverse inclusion fails: $6 \in B$ because $2 \mid 6$, but $4 \nmid 6$, so $6 \notin A$. This single element is a witness that $B \not\subseteq A$.",
        )
        .cite(Cite::section(SECTION, 50)),
        Block::lab(LAB_SET_BUILDER),
        Block::puzzle("multiples-of-four"),
        Block::heading("The empty set"),
        Block::definition(
            "Empty set",
            r"The set with no elements is the empty set, written $\varnothing := \{\}$.",
        )
        .cite(Cite::section(SECTION, 50)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $X$ be a set. Then $X \subseteq X$ and $\varnothing \subseteq X$.",
            Some(
                r"If $x \in X$, then $x \in X$, so $X \subseteq X$. For $\varnothing \subseteq X$ we would have to take an element of $\varnothing$ and show it lies in $X$; there is no element of $\varnothing$ to take, so the requirement is satisfied vacuously. Hence $\varnothing \subseteq X$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.1.0.6", 50)),
        Block::example(
            Some("The empty set and the set containing it"),
            empty_power_example,
        ),
        Block::heading("Equality of sets"),
        Block::definition(
            "Equal sets (Definition 2.1.0.7)",
            r"Two sets $A$ and $B$ are equal, written $A = B$, if $A \subseteq B$ and $B \subseteq A$.",
        )
        .cite(Cite::item(SECTION, "Definition 2.1.0.7", 50)),
        Block::remark(
            r"Whenever you must show that two sets are equal, you use Definition 2.1.0.7: prove two inclusions. Each one starts with “let $a$ be an element of the left set; we show it is an element of the right set”. This mirrors the definition of equality of integers through $a \ge b$ and $b \ge a$ that appeared in Exercise 1.1.1.2.",
        )
        .cite(Cite::item(SECTION, "Remark 2.1.0.8", 50)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A$, $B$, $C$ be sets with $A \subseteq B$, $B \subseteq C$ and $C \subseteq A$. Then $A = C$.",
            Some(
                r"By Definition 2.1.0.7 we must show $A \subseteq C$ and $C \subseteq A$. Let $a \in A$. Since $A \subseteq B$, $a \in B$. Since $B \subseteq C$, $a \in C$. So $A \subseteq C$. The inclusion $C \subseteq A$ is a hypothesis. Hence $A = C$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.1.0.9", 51)),
        Block::puzzle("sandwich-equal"),
        Block::heading("The power set"),
        Block::definition(
            "Power set (Definition 2.1.0.10)",
            r"For a set $X$, the power set of $X$ is the set of all subsets of $X$: $\mathcal{P}(X) := \{A : A \subseteq X\}$.",
        )
        .cite(Cite::item(SECTION, "Definition 2.1.0.10", 51)),
        Block::example(Some("A power set with three generators"), power_example),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $|X| = n$, then $|\mathcal{P}(X)| = 2^n$.",
            Some(
                r"Write $X = \{x_1, x_2, \dots, x_n\}$. To build a subset of $X$ we decide, for each $x_i$, whether to include it or to leave it out. That is two options for each of the $n$ elements, and the decisions do not influence each other, so there are $2 \cdot 2 \cdots 2 = 2^n$ ways to decide. Different lists of decisions give different subsets and every subset comes from such a list, so $2^n$ is the number of subsets.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.1.0.11", 51)),
        Block::remark(
            r"This is a combinatorial proof: we count by choosing, for each element, to include it or exclude it. The sentence “different lists give different subsets, and every subset arises” is not spelled out in the notes; it is what makes the count of lists equal to the count of subsets, so we state it. The empty set is the list in which every element is excluded.",
        )
        .our_addition(),
        Block::puzzle("power-set-count"),
        Block::heading("Two pitfalls"),
        Block::pitfall(
            r"Membership and inclusion are different relations. For $T = \{a, \{a, b\}\}$ we have $a \in T$, and $\{a\} \subseteq T$ (its only element is in $T$), but $\{a\} \notin T$. Also $\{a, b\} \in T$, but $\{a, b\} \not\subseteq T$, because $b \notin T$. Ask: is the left side one of the listed elements ($\in$), or are all of its elements listed ($\subseteq$)?",
        ),
        Block::pitfall(
            r"The set $\varnothing$ is not the same as the set $\{\varnothing\}$. The first has no elements, $|\varnothing| = 0$; the second has exactly one element, namely $\varnothing$, so $|\{\varnothing\}| = 1$. Consequently $\varnothing \in \{\varnothing\}$ and $\varnothing \subseteq \{\varnothing\}$ are both true, while $\varnothing \in \varnothing$ is false.",
        ),
        Block::paragraph(
            r"Try the three practice generators: listing a set-builder set, counting elements of a roster with repeats and nesting, and sorting statements into true and false.",
        ),
        Block::practice("set-builder-roster"),
        Block::practice("roster-size"),
        Block::practice("element-or-subset"),
    ]
}

// ---------------------------------------------------------------------------
// Puzzles
// ---------------------------------------------------------------------------

fn multiples_of_four() -> Puzzle {
    Puzzle {
        id: "multiples-of-four",
        title: "Multiples of 4 are even",
        claim: r"For $A = \{x \in \mathbb{Z} : 4 \mid x\}$ and $B = \{x \in \mathbb{Z} : 2 \mid x\}$ we have $A \subseteq B$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.1.0.5", 50)),
        steps: vec![
            Step {
                id: "take",
                text: r"Let $a$ be an element of $A$. We must show that $a \in B$.",
                after: &[],
            },
            Step {
                id: "unfold",
                text: r"Since $a \in A$ we have $4 \mid a$, so $a = 4k$ for some integer $k$.",
                after: &["take"],
            },
            Step {
                id: "regroup",
                text: r"Regroup the factors: $a = 4k = 2(2k)$.",
                after: &["unfold"],
            },
            Step {
                id: "integer",
                text: r"The number $2k$ is an integer, because $k$ is an integer.",
                after: &["unfold"],
            },
            Step {
                id: "divides",
                text: r"So $a$ is $2$ times an integer, that is, $2 \mid a$.",
                after: &["regroup", "integer"],
            },
            Step {
                id: "member",
                text: r"The element $a$ therefore has the defining property of $B$, so $a \in B$.",
                after: &["divides"],
            },
            Step {
                id: "conclude",
                text: r"Since $a$ was an arbitrary element of $A$, we get $A \subseteq B$.",
                after: &["member"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "converse",
                text: r"Write $a = 2k$ for an integer $k$; then $a = 4 \cdot \frac{k}{2}$, so $4 \mid a$.",
                why: r"this starts from $a \in B$ and tries to reach $A$; it argues the reverse inclusion, which is false (take $a = 6$), and $\frac{k}{2}$ need not be an integer.",
            },
            Distractor {
                id: "equal",
                text: r"Both sets consist of integers, so $A = B$.",
                why: r"having the same kind of elements does not make sets equal; $6 \in B$ but $6 \notin A$, so only $A \subseteq B$ holds.",
            },
            Distractor {
                id: "test-values",
                text: r"Check $a = 4$, $a = 8$ and $a = 12$: each is even, so $A \subseteq B$.",
                why: r"examples build intuition but a proof must treat an arbitrary element; three values say nothing about the others.",
            },
        ],
    }
}

fn sandwich_equal() -> Puzzle {
    Puzzle {
        id: "sandwich-equal",
        title: "A chain of inclusions that closes up",
        claim: r"If $A \subseteq B$, $B \subseteq C$ and $C \subseteq A$, then $A = C$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.1.0.9", 51)),
        steps: vec![
            Step {
                id: "goal",
                text: r"By Definition 2.1.0.7 we must prove two inclusions: $A \subseteq C$ and $C \subseteq A$.",
                after: &[],
            },
            Step {
                id: "take",
                text: r"For $A \subseteq C$, let $a \in A$; we must show $a \in C$.",
                after: &["goal"],
            },
            Step {
                id: "in-b",
                text: r"Since $A \subseteq B$ and $a \in A$, we get $a \in B$.",
                after: &["take"],
            },
            Step {
                id: "in-c",
                text: r"Since $B \subseteq C$ and $a \in B$, we get $a \in C$.",
                after: &["in-b"],
            },
            Step {
                id: "first-incl",
                text: r"As $a$ was arbitrary in $A$, this proves $A \subseteq C$.",
                after: &["in-c"],
            },
            Step {
                id: "second-incl",
                text: r"The inclusion $C \subseteq A$ is one of the hypotheses.",
                after: &["goal"],
            },
            Step {
                id: "conclude",
                text: r"Both inclusions hold, so $A = C$ by Definition 2.1.0.7.",
                after: &["first-incl", "second-incl"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "b-in-a",
                text: r"Also $B \subseteq A$ is given, so $A = B$ as well.",
                why: r"the hypotheses give $A \subseteq B$, $B \subseteq C$ and $C \subseteq A$; nothing says $B \subseteq A$ (it does follow by chaining $B \subseteq C$ with $C \subseteq A$, but it is not one of the hypotheses and the proof does not need it).",
            },
            Distractor {
                id: "reverse",
                text: r"Since $A \subseteq C$, it follows that $C \subseteq A$.",
                why: r"an inclusion does not turn around by itself; $\{1\} \subseteq \{1, 2\}$ but $\{1, 2\} \not\subseteq \{1\}$. Here $C \subseteq A$ is given as a hypothesis, not derived.",
            },
            Distractor {
                id: "start-in-c",
                text: r"Let $c \in C$. Then $c \in B$, because $C \subseteq B$.",
                why: r"the hypothesis is $B \subseteq C$, not $C \subseteq B$; an element of $C$ need not lie in $B$.",
            },
        ],
    }
}

fn power_set_count() -> Puzzle {
    Puzzle {
        id: "power-set-count",
        title: "Counting the subsets of an n-element set",
        claim: r"If $|X| = n$, then $|\mathcal{P}(X)| = 2^n$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.1.0.11", 51)),
        steps: vec![
            Step {
                id: "list",
                text: r"Write the elements of $X$ as $x_1, x_2, \dots, x_n$.",
                after: &[],
            },
            Step {
                id: "decide",
                text: r"A subset $A \subseteq X$ is described by deciding, for each $i$, whether $x_i \in A$ or $x_i \notin A$.",
                after: &["list"],
            },
            Step {
                id: "two",
                text: r"For each single element there are exactly $2$ possible decisions: in or out.",
                after: &["decide"],
            },
            Step {
                id: "independent",
                text: r"The decision for one element does not restrict the decisions for the others.",
                after: &["decide"],
            },
            Step {
                id: "bijection",
                text: r"Different lists of decisions give different subsets, and every subset arises from exactly one list, so subsets and lists correspond one to one.",
                after: &["decide"],
            },
            Step {
                id: "multiply",
                text: r"The number of lists of $n$ independent two-way decisions is $2 \cdot 2 \cdots 2 = 2^n$.",
                after: &["two", "independent"],
            },
            Step {
                id: "conclude",
                text: r"By the correspondence, $|\mathcal{P}(X)| = 2^n$.",
                after: &["multiply", "bijection"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "n-plus-two",
                text: r"Each element has $n + 2$ possible decisions, giving $(n+2)^n$ subsets.",
                why: r"an element is either in the subset or not: that is $2$ decisions, whatever $n$ is.",
            },
            Distractor {
                id: "add",
                text: r"The decisions are added: $2 + 2 + \dots + 2 = 2n$ subsets.",
                why: r"independent choices multiply; for $n = 3$ the sum would give $6$, but $\{a, b, c\}$ has $8$ subsets.",
            },
            Distractor {
                id: "proper",
                text: r"The subset $X$ itself and $\varnothing$ must be left out of the count.",
                why: r"both are subsets of $X$ (Proposition 2.1.0.6 and $X \subseteq X$), and the power set contains every subset, so nothing is left out.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice
// ---------------------------------------------------------------------------

fn fallback_question() -> Question {
    Question {
        prompt: r"How many elements does the set $\{1, 1, 2\}$ have?".to_string(),
        kind: QuestionKind::Numeric { answer: 2 },
        explanation:
            r"The repeated $1$ counts once, so the set is $\{1, 2\}$ and has $2$ elements."
                .to_string(),
    }
}

/// One generated set-builder set: the TeX of the set, the window, the predicate pieces.
struct BuilderSet {
    set_tex: String,
    window: Window,
    atoms: Vec<Atom>,
    universe_note: &'static str,
}

fn build_set(rng: &mut Rng) -> Option<BuilderSet> {
    match rng.index(5) {
        0 => {
            let d = rng.range(2, 9);
            let c = rng.range(12, 30);
            let atoms = vec![Atom::Divides(d), Atom::Cmp(CmpOp::Le, c)];
            Some(BuilderSet {
                set_tex: format!(
                    r"\{{x \in \mathbb{{N}} : {} \text{{ and }} {}\}}",
                    atoms[0].to_tex(),
                    atoms[1].to_tex()
                ),
                window: Window::N { hi: c },
                atoms,
                universe_note: "N",
            })
        }
        1 => {
            let op = if rng.coin() { CmpOp::Lt } else { CmpOp::Le };
            let c = rng.range(5, 60);
            let extra = match rng.index(4) {
                0 => Atom::Even,
                1 => Atom::Odd,
                2 => Atom::Divides(2),
                _ => Atom::Divides(3),
            };
            let atoms = vec![Atom::SqCmp(op, c), extra];
            Some(BuilderSet {
                set_tex: format!(
                    r"\{{x \in \mathbb{{Z}} : {} \text{{ and }} {}\}}",
                    atoms[0].to_tex(),
                    atoms[1].to_tex()
                ),
                window: Window::Z { lo: -10, hi: 10 },
                atoms,
                universe_note: "Z",
            })
        }
        2 => {
            let k = rng.range(2, 9);
            let atoms = vec![Atom::SqCmp(CmpOp::Eq, k * k)];
            Some(BuilderSet {
                set_tex: format!(r"\{{x \in \mathbb{{Z}} : {}\}}", atoms[0].to_tex()),
                window: Window::Z { lo: -12, hi: 12 },
                atoms,
                universe_note: "Z",
            })
        }
        3 => {
            let c = rng.range(15, 40);
            let atoms = vec![Atom::Prime, Atom::Cmp(CmpOp::Le, c)];
            Some(BuilderSet {
                set_tex: format!(
                    r"\{{x \in \mathbb{{N}} : {} \text{{ and }} {}\}}",
                    atoms[0].to_tex(),
                    atoms[1].to_tex()
                ),
                window: Window::N { hi: c },
                atoms,
                universe_note: "N",
            })
        }
        _ => {
            let a = rng.range(1, 6);
            let b = rng.range(1, 6);
            let atoms = vec![Atom::Cmp(CmpOp::Gt, -a), Atom::Cmp(CmpOp::Le, b)];
            Some(BuilderSet {
                set_tex: format!(
                    r"\{{x \in \mathbb{{Z}} : {} \text{{ and }} {}\}}",
                    atoms[0].to_tex(),
                    atoms[1].to_tex()
                ),
                window: Window::Z { lo: -10, hi: 10 },
                atoms,
                universe_note: "Z",
            })
        }
    }
}

fn gen_set_builder_roster(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2100));
    for _ in 0..50 {
        let Some(bs) = build_set(&mut rng) else {
            continue;
        };
        let letters = ['A', 'B'];
        let pairs: Vec<(char, Atom)> = bs
            .atoms
            .iter()
            .copied()
            .zip(letters)
            .map(|(a, l)| (l, a))
            .collect();
        let text = if bs.atoms.len() == 1 { "A" } else { "A ∧ B" };
        let Ok(pred) = Pred::from_text(text, pairs.iter().copied()) else {
            continue;
        };
        let Ok(elems) = list(&bs.window, &pred) else {
            continue;
        };
        if elems.is_empty() || elems.len() > 14 {
            continue;
        }
        // Each condition alone, listed on the same window.
        let mut parts = Vec::new();
        for a in &bs.atoms {
            let one = Pred::atom(*a);
            let xs = list(&bs.window, &one).unwrap_or_default();
            parts.push(format!("${}$ holds for ${}$", a.to_tex(), ints_tex(&xs)));
        }
        let zero_note = if bs.universe_note == "N" && elems.contains(&0) {
            r" Remember that $0 \in \mathbb{N}$, and $0$ is divisible by every nonzero integer."
        } else {
            ""
        };
        let scope = bs.window.describe();
        let explanation = if bs.atoms.len() == 1 {
            format!(
                "Test each integer of the window {scope} against the condition. Within the window, {}. So the set is ${}$.",
                parts.join("; "),
                ints_tex(&elems)
            )
        } else {
            format!(
                "Go through the integers of the window {scope} and keep those satisfying both conditions. Within the window, {}. An element must be in both lists, so the set is ${}$.{zero_note}",
                parts.join("; "),
                ints_tex(&elems)
            )
        };
        return Question {
            prompt: format!(
                r"List the elements of ${}$ between braces, in any order.",
                bs.set_tex
            ),
            kind: QuestionKind::SetAnswer {
                answer: elems.iter().copied().collect::<BTreeSet<i64>>(),
            },
            explanation,
        };
    }
    fallback_question()
}

/// Items for the roster-size generator: (text for the parser, TeX as written).
const ROSTER_ITEMS: [(&str, &str); 11] = [
    ("a", "a"),
    ("b", "b"),
    ("c", "c"),
    ("1", "1"),
    ("2", "2"),
    ("{a}", r"\{a\}"),
    ("{a, b}", r"\{a, b\}"),
    ("{b, a}", r"\{b, a\}"),
    ("∅", r"\varnothing"),
    ("{∅}", r"\{\varnothing\}"),
    ("{1, 2}", r"\{1, 2\}"),
];

fn gen_roster_size(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2200));
    let len = rng.range(4, 7) as usize;
    let mut chosen: Vec<usize> = Vec::new();
    for _ in 0..len {
        chosen.push(rng.index(ROSTER_ITEMS.len()));
    }
    let text = format!(
        "{{{}}}",
        chosen
            .iter()
            .map(|i| ROSTER_ITEMS[*i].0)
            .collect::<Vec<_>>()
            .join(", ")
    );
    let Ok(set) = parse_roster(&text) else {
        return fallback_question();
    };
    let Some(card) = set.card() else {
        return fallback_question();
    };
    let written_tex = format!(
        r"\{{{}\}}",
        chosen
            .iter()
            .map(|i| ROSTER_ITEMS[*i].1)
            .collect::<Vec<_>>()
            .join(", ")
    );
    let kinds_written = chosen.len();
    Question {
        prompt: format!(r"Let $S = {written_tex}$. What is $|S|$?"),
        kind: QuestionKind::Numeric {
            answer: card as i64,
        },
        explanation: format!(
            r"A set is determined by its elements, so a thing written twice counts once, and two different ways of writing the same set (such as $\{{a, b\}}$ and $\{{b, a\}}$) are the same element. Without repeats $S = {}$. A set that is an element, like $\{{a\}}$, counts as one element however many members it has. So $|S| = {card}$ (the list has {kinds_written} entries).",
            set.to_tex()
        ),
    }
}

/// One candidate statement: left side, relation (true = `∈`, false = `⊆`).
#[derive(Clone)]
struct Claim {
    lhs: SetVal,
    member: bool,
}

impl Claim {
    fn holds(&self, s: &SetVal) -> bool {
        if self.member {
            s.contains(&self.lhs)
        } else {
            self.lhs.is_subset(s)
        }
    }

    fn tex(&self) -> String {
        format!(
            "{} {} S",
            self.lhs.to_tex(),
            if self.member { r"\in" } else { r"\subseteq" }
        )
    }

    fn reason(&self, s: &SetVal) -> String {
        let t = self.tex();
        let lhs = self.lhs.to_tex();
        let holds = self.holds(s);
        let elems: Vec<String> = s.elements().iter().map(|e| e.to_tex()).collect();
        let elems = format!("${}$", elems.join(", "));
        if self.member {
            if holds {
                format!(r"${t}$ is true: ${lhs}$ is one of the elements of $S$ ({elems}).")
            } else {
                format!(r"${t}$ is false: ${lhs}$ is not one of the elements of $S$ ({elems}).")
            }
        } else if self.lhs.card() == Some(0) {
            format!(
                r"${t}$ is true: $\varnothing$ has no elements, so every element of it is in $S$ (vacuously)."
            )
        } else if holds {
            format!(r"${t}$ is true: every element of ${lhs}$ is an element of $S$.")
        } else {
            let witness = self
                .lhs
                .elements()
                .into_iter()
                .find(|e| !s.contains(e))
                .map(|e| e.to_tex())
                .unwrap_or_default();
            format!(r"${t}$ is false: ${witness}$ is an element of ${lhs}$ but not of $S$.")
        }
    }
}

const SUPER_SETS: [&str; 7] = [
    "{1, {1}, ∅}",
    "{a, {a, b}}",
    "{∅, {∅}}",
    "{a, b, {a, b}}",
    "{{a}, {b}, ∅}",
    "{1, 2, {1}}",
    "{{∅}, {1}}",
];

fn claim_pool(s: &SetVal) -> Vec<Claim> {
    let mut pool: Vec<Claim> = Vec::new();
    let mut add = |lhs: SetVal, member: bool| {
        let is_set = lhs.card().is_some();
        if !member && !is_set {
            return;
        }
        if !pool.iter().any(|c| c.lhs == lhs && c.member == member) {
            pool.push(Claim { lhs, member });
        }
    };
    let elems: Vec<SetVal> = s.elements().into_iter().cloned().collect();
    for e in &elems {
        add(e.clone(), true);
        add(e.clone(), false);
        add(SetVal::set([e.clone()]), true);
        add(SetVal::set([e.clone()]), false);
    }
    if elems.len() >= 2 {
        add(SetVal::set([elems[0].clone(), elems[1].clone()]), false);
        add(SetVal::set([elems[0].clone(), elems[1].clone()]), true);
    }
    add(SetVal::empty(), true);
    add(SetVal::empty(), false);
    add(SetVal::set([SetVal::empty()]), true);
    add(SetVal::set([SetVal::empty()]), false);
    add(s.clone(), false);
    add(s.clone(), true);
    pool
}

fn gen_element_or_subset(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2300));
    let text = SUPER_SETS[rng.index(SUPER_SETS.len())];
    let Ok(s) = parse_roster(text) else {
        return fallback_question();
    };
    let pool = claim_pool(&s);
    if pool.len() < 5 {
        return fallback_question();
    }
    let mut picked: Vec<Claim> = Vec::new();
    for attempt in 0..60 {
        let mut p = pool.clone();
        rng.shuffle(&mut p);
        p.truncate(5);
        let truths = p.iter().filter(|c| c.holds(&s)).count();
        if (1..=3).contains(&truths) || attempt == 59 {
            picked = p;
            break;
        }
    }
    let options: Vec<String> = picked.iter().map(|c| format!("${}$", c.tex())).collect();
    let correct: BTreeSet<usize> = picked
        .iter()
        .enumerate()
        .filter(|(_, c)| c.holds(&s))
        .map(|(i, _)| i)
        .collect();
    let reasons: Vec<String> = picked.iter().map(|c| c.reason(&s)).collect();
    Question {
        prompt: format!(r"Let $S = {}$. Tick every true statement.", s.to_tex()),
        kind: QuestionKind::SelectMany { options, correct },
        explanation: format!(
            r"The test for $\in$ is whether the left side is one of the listed elements of $S$; the test for $\subseteq$ is whether every element of the left side is an element of $S$. {}",
            reasons.join(" ")
        ),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stated_facts_hold() {
        // Proposition 2.1.0.4: A = {0..5}, X = {0..31}.
        let a: Vec<i64> = (0..=40).filter(|n: &i64| n.pow(4) < 1000).collect();
        let x: Vec<i64> = (0..=40).filter(|n: &i64| n.pow(2) < 1000).collect();
        assert_eq!(a, (0..=5).collect::<Vec<_>>());
        assert_eq!(x, (0..=31).collect::<Vec<_>>());
        assert!(100i64 * 100 > 1000);
        // Proposition 2.1.0.5 and the witness 6.
        let w = Window::Z { lo: -50, hi: 50 };
        let four = Pred::atom(Atom::Divides(4));
        let two = Pred::atom(Atom::Divides(2));
        assert_eq!(
            crate::engine::builder::subset_witness(&w, &four, &two),
            Ok(None)
        );
        assert!(crate::engine::builder::subset_witness(&w, &two, &four)
            .unwrap()
            .is_some());
        assert!(two.holds(6) && !four.holds(6));
        // Pitfalls.
        let t = sv("{a, {a, b}}");
        assert!(t.contains(&SetVal::Sym('a')));
        assert!(sv("{a}").is_subset(&t));
        assert!(!t.contains(&sv("{a}")));
        assert!(t.contains(&sv("{a, b}")));
        assert!(!sv("{a, b}").is_subset(&t));
        let e = SetVal::empty();
        let ee = SetVal::set([SetVal::empty()]);
        assert_eq!((e.card(), ee.card()), (Some(0), Some(1)));
        assert!(ee.contains(&e) && e.is_subset(&ee) && !e.contains(&e));
        // Example 2.1.0.2 analogue and the power set example.
        assert_eq!(sv("{m, {m, n}, m, {m}, ∅}").card(), Some(4));
        assert_ne!(SetVal::Sym('m'), sv("{m}"));
        assert_eq!(power_set(&sv("{a, b, c}")).unwrap().card(), Some(8));
        assert_eq!(power_set(&e).unwrap().card(), Some(1));
    }

    #[test]
    fn lesson_renders_computed_values() {
        let tex: Vec<String> = lesson().iter().map(|b| format!("{b:?}")).collect();
        let all = tex.join("\n");
        assert!(all.contains(r"\\{-3, 3\\}"), "x^2 = 9 list");
        assert!(all.contains(r"\\{0, 5, 10, 15, 20, \\dots\\}"));
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let m = multiples_of_four();
        assert!(
            m.check(&["take", "unfold", "integer", "regroup", "divides", "member", "conclude"])
                .solved
        );
        assert!(!m.check(&["take", "converse"]).solved);
        assert!(!m.check(&["unfold", "take"]).solved);
        let s = sandwich_equal();
        assert!(
            s.check(&[
                "goal",
                "second-incl",
                "take",
                "in-b",
                "in-c",
                "first-incl",
                "conclude"
            ])
            .solved
        );
        assert!(!s.check(&["goal", "reverse"]).solved);
        let p = power_set_count();
        assert!(
            p.check(&[
                "list",
                "decide",
                "bijection",
                "independent",
                "two",
                "multiply",
                "conclude"
            ])
            .solved
        );
        assert!(!p.check(&["list", "decide", "n-plus-two"]).solved);
        for pz in [m, s, p] {
            assert!((5..=9).contains(&pz.steps.len()));
            assert!(pz.distractors.len() >= 2);
        }
    }

    #[test]
    fn generators_are_consistent() {
        let fallback = fallback_question().prompt;
        for g in section().practice {
            let mut answers = BTreeSet::new();
            for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                assert_ne!(q.prompt, fallback, "{} {seed} used the fallback", g.id);
                for t in q.texts() {
                    assert_eq!(t.matches('$').count() % 2, 0, "{} {seed}: {t}", g.id);
                }
                match &q.kind {
                    QuestionKind::SetAnswer { answer } => {
                        assert!(!answer.is_empty(), "{} {seed}", g.id);
                        // Exact grading: a wrong set and the same set typed in another order.
                        let mut wrong = answer.clone();
                        wrong.insert(1000);
                        assert!(!q.grade(&dm_kit::practice::Answer::Set(wrong)).correct);
                        let typed = format!(
                            "{{{}}}",
                            answer
                                .iter()
                                .rev()
                                .map(|x| x.to_string())
                                .collect::<Vec<_>>()
                                .join(" , ")
                        );
                        assert!(q.grade_text(&typed).correct, "{} {seed} {typed}", g.id);
                        answers.insert(format!("{answer:?}"));
                    }
                    QuestionKind::Numeric { answer } => {
                        assert!(*answer >= 1, "{} {seed}", g.id);
                        assert!(q.grade_text(&answer.to_string()).correct);
                        assert!(!q.grade_text(&(answer + 1).to_string()).correct);
                        answers.insert(answer.to_string());
                    }
                    QuestionKind::SelectMany { options, correct } => {
                        assert_eq!(options.len(), 5);
                        let distinct: BTreeSet<_> = options.iter().collect();
                        assert_eq!(distinct.len(), 5, "{} {seed}", g.id);
                        assert!(!correct.is_empty() && correct.len() < 5, "{} {seed}", g.id);
                        answers.insert(format!("{correct:?}"));
                    }
                    other => panic!("unexpected kind {other:?}"),
                }
                assert!(!q.explanation.is_empty());
            }
            assert!(answers.len() >= 3, "{}: {answers:?}", g.id);
        }
    }

    #[test]
    fn roster_size_explains_collapse() {
        // Seed-independent check on one hand-made case against the generator's own rules.
        let s = parse_roster("{a, {b, a}, {a, b}, ∅, {∅}, a}").unwrap();
        assert_eq!(s.card(), Some(4));
    }

    #[test]
    fn section_is_valid() {
        assert!(
            section().problems().is_empty(),
            "{:?}",
            section().problems()
        );
    }
}
