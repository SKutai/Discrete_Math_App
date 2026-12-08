//! Notes §2.2 Set operations (pp. 54-62).
//!
//! Conventions (from the notes): `∪ ∩ −` are defined through `∨ ∧ ∧∼` on membership statements,
//! difference is written `A - B`, the complement of `A ⊆ X` in `X` is `A^X` (it needs a universe),
//! equality of sets is proved by "subset inclusion both ways", `ℕ` contains 0, and only `⊆` is
//! used for inclusion. The notes' negation symbol is `∼`. All prose and examples are ours; lists
//! and values shown in the lesson and every practice answer are computed with the engine
//! (`sets`, `roster`, `random`). The De Morgan law used on the way is the correct one,
//! `∼[P ∧ Q] ≡ ∼P ∨ ∼Q`.

use std::collections::BTreeSet;

use dm_kit::practice::{set_tex, Grade, Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::expr::{subformulas, vars, Expr, Mode, Rel};
use crate::engine::parser::parse;
use crate::engine::print::to_tex;
use crate::engine::random::{random_set_expr, valid_law, wrong_law};
use crate::engine::roster::{parse_roster, product, SetVal};
use crate::engine::sets::{check_relation, eval_set, SetEnv, Verdict};

pub const SECTION: &str = "2.2";
pub const LAB_VENN: &str = "venn-membership-checker";
pub const LAB_CARTESIAN: &str = "cartesian-family-explorer";
pub const LAB_REFUTER: &str = "claim-refuter";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 2,
        chapter_title: "Set Theory",
        title: "Set operations",
        pages: (54, 62),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_VENN,
                title: "Venn and membership-table identity checker",
                description: r"Type a statement such as $C - (A \cap B) = (C - A) \cup (C - B)$ or $A \subseteq B \cup C$ about the sets $A$, $B$, $C$. The lab shades both sides on a Venn diagram, fills in the membership table row by row, and either confirms the statement for all sets or hands you a concrete counterexample.",
            },
            LabInfo {
                id: LAB_CARTESIAN,
                title: "Cartesian grid and indexed family explorer",
                description: r"Toggle the elements of $A$, $B$, $C \subseteq \{1, \dots, 6\}$ and watch $A \times B$ appear as cells of a grid, compare $A \times (B \cap C)$ with $(A \times B) \cap (A \times C)$, and see how $A \times B$ differs from $B \times A$. A second pane takes a family such as $M_k = k\mathbb{N}$ and a point $x$ and names an index that puts $x$ in the union, or one that keeps it out of the intersection.",
            },
            LabInfo {
                id: LAB_REFUTER,
                title: "Claim refuter",
                description: r#"Type or pick a claim of the form "if $H$ then $K$", where $H$ and $K$ are statements such as $A \cup C = B \cup C$ or $A \subseteq B$ about $A$, $B$, $C$. The lab tries all $512$ choices of $A, B, C \subseteq \{1, 2, 3\}$ and shows the first one that makes $H$ true and $K$ false, with both statements evaluated, or reports that none exists in this universe."#,
            },
        ],
        puzzles: vec![
            difference_of_intersection(),
            difference_meets_intersection(),
            product_over_intersection(),
            even_meets_odd(),
        ],
        practice: vec![
            PracticeGen {
                id: "set-operation-value",
                title: "Evaluate a set expression",
                generate: gen_set_operation_value,
            },
            PracticeGen {
                id: "identity-or-counterexample",
                title: "Identity or counterexample?",
                generate: gen_identity,
            },
            PracticeGen {
                id: "product-list",
                title: "List a Cartesian product",
                generate: gen_product_list,
            },
            PracticeGen {
                id: "product-size",
                title: "Size of a Cartesian product",
                generate: gen_product_size,
            },
            PracticeGen {
                id: "indexed-family-membership",
                title: "Membership in an indexed union or intersection",
                generate: gen_indexed_membership,
            },
            PracticeGen {
                id: "refute-set-implication",
                title: "Refute a set implication",
                generate: gen_refute_implication,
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

/// Parse a Set-mode expression known at compile time (`∅` if malformed).
fn ex(text: &str) -> Expr {
    parse(text, Mode::Set).unwrap_or(Expr::Const(false))
}

/// Value of a Set-mode expression in `env` (empty on any error).
fn ev(text: &str, env: &SetEnv) -> BTreeSet<i64> {
    eval_set(&ex(text), env).unwrap_or_default()
}

fn val_tex(s: &BTreeSet<i64>) -> String {
    set_tex(s)
}

// ---------------------------------------------------------------------------
// Lesson
// ---------------------------------------------------------------------------

fn lesson() -> Vec<Block> {
    // Definition 2.2.0.1 example: A = {2,4,6,8}, B = {3,6,9}.
    let env = SetEnv::new(1..=10)
        .with('A', [2, 4, 6, 8])
        .with('B', [3, 6, 9]);
    let ops_example = leak(
        r"Take $A = @A@$ and $B = @B@$. The elements that lie in $A$ or in $B$ (or both) form the union, so $A \cup B = @U@$. Only $6$ lies in both, so $A \cap B = @I@$. The difference $A - B$ keeps the elements of $A$ that are not in $B$, namely $A - B = @D@$, while $B - A = @E@$. In particular $A - B \neq B - A$: difference, unlike union and intersection, is not symmetric."
            .replace("@A@", &val_tex(&env.sets[&'A']))
            .replace("@B@", &val_tex(&env.sets[&'B']))
            .replace("@U@", &val_tex(&ev("A | B", &env)))
            .replace("@I@", &val_tex(&ev("A & B", &env)))
            .replace("@D@", &val_tex(&ev("A - B", &env)))
            .replace("@E@", &val_tex(&ev("B - A", &env))),
    );

    // Complement example: X = {1..10}, A = multiples of 3 in X.
    let envx = SetEnv::new(1..=10).with('A', [3, 6, 9]);
    let complement_example = leak(
        r"Let $X = \{1, 2, \dots, 10\}$ and $A = @A@$, a subset of $X$. Then $A^X = \{x \in X : x \notin A\} = @C@$. The same set is $X - A$. If we changed the universe to $Y = \{1, 2, \dots, 20\}$ we would get a different complement, $A^Y$, which also contains $11, \dots, 20$: the complement depends on the universe, not just on $A$."
            .replace("@A@", &val_tex(&envx.sets[&'A']))
            .replace("@C@", &val_tex(&ev("A'", &envx))),
    );

    // De Morgan example with U = {1..10}, A = {2,4,6,8}, B = {3,6,9}.
    let envu = SetEnv::new(1..=10)
        .with('A', [2, 4, 6, 8])
        .with('B', [3, 6, 9]);
    let demorgan_example = leak(
        r"Let $U = \{1, 2, \dots, 10\}$, $A = @A@$ and $B = @B@$. Then $A \cup B = @AB@$, so $(A \cup B)^U = @L@$. On the other side $A^U = @AU@$ and $B^U = @BU@$, and $A^U \cap B^U = @R@$, the same set."
            .replace("@A@", &val_tex(&envu.sets[&'A']))
            .replace("@B@", &val_tex(&envu.sets[&'B']))
            .replace("@AB@", &val_tex(&ev("A | B", &envu)))
            .replace("@L@", &val_tex(&ev("(A | B)'", &envu)))
            .replace("@AU@", &val_tex(&ev("A'", &envu)))
            .replace("@BU@", &val_tex(&ev("B'", &envu)))
            .replace("@R@", &val_tex(&ev("A' & B'", &envu))),
    );

    // Cartesian product example.
    let pa = sv("{1, 2}");
    let pb = sv("{x, y, z}");
    let ab = product(&pa, &pb).unwrap_or_else(|_| SetVal::empty());
    let ba = product(&pb, &pa).unwrap_or_else(|_| SetVal::empty());
    let product_example = leak(
        r"For $A = @A@$ and $B = @B@$ the product consists of every pair with first entry from $A$ and second entry from $B$: $A \times B = @AB@$. It has $@N@ = 2 \cdot 3$ elements. Reversing the factors gives $B \times A = @BA@$, which has the same number of elements but is a different set: for example $(x, 1) \in B \times A$, while $(x, 1) \notin A \times B$ because $x \notin A$."
            .replace("@A@", &pa.to_tex())
            .replace("@B@", &pb.to_tex())
            .replace("@AB@", &ab.to_tex())
            .replace("@BA@", &ba.to_tex())
            .replace("@N@", &ab.card().unwrap_or(0).to_string()),
    );

    // Pitfall: cancelling C.
    let envc = SetEnv::new(1..=3)
        .with('A', [1])
        .with('B', [])
        .with('C', [1]);
    let cancel_pitfall = leak(
        r"Cancelling a common set from a union is not allowed. Take $A = @A@$, $B = @B@$ and $C = @C@$. Then $A \cup C = @AC@$ and $B \cup C = @BC@$, so $A \cup C \subseteq B \cup C$ holds (the two sets are even equal), yet $A \subseteq B$ is false, because $1 \in A$ and $1 \notin B$. The element that spoils the inference is hidden inside $C$."
            .replace("@A@", &val_tex(&envc.sets[&'A']))
            .replace("@B@", &val_tex(&envc.sets[&'B']))
            .replace("@C@", &val_tex(&envc.sets[&'C']))
            .replace("@AC@", &val_tex(&ev("A | C", &envc)))
            .replace("@BC@", &val_tex(&ev("B | C", &envc))),
    );

    // Symmetric difference example.
    let envs = SetEnv::new(1..=5).with('A', [1, 2, 3]).with('B', [3, 4]);
    let symdiff_example = leak(
        r"For $A = @A@$ and $B = @B@$ we get $A - B = @D1@$ and $B - A = @D2@$, so $A \,\Delta\, B = @S@$: exactly the elements that belong to one of the two sets but not to both."
            .replace("@A@", &val_tex(&envs.sets[&'A']))
            .replace("@B@", &val_tex(&envs.sets[&'B']))
            .replace("@D1@", &val_tex(&ev("A - B", &envs)))
            .replace("@D2@", &val_tex(&ev("B - A", &envs)))
            .replace("@S@", &val_tex(&ev("(A - B) | (B - A)", &envs))),
    );

    vec![
        Block::paragraph(
            r"A set is a collection, and collections can be combined. Two clubs can merge their membership lists, you can look for the people who belong to both, or for the members of one club who are not in the other. This section turns those everyday operations into definitions, and then proves facts about them. The method is always the same: describe membership of the new set by a statement made with $\wedge$, $\vee$ and $\sim$, and let the laws of logic from §1.5 do the work.",
        )
        .cite(Cite::section(SECTION, 54)),
        Block::heading("Union, intersection and difference"),
        Block::definition(
            "Union, intersection, set difference",
            r"Let $A$ and $B$ be sets. Their union, their intersection and the difference of $A$ and $B$ are $$A \cup B := \{x : (x \in A) \vee (x \in B)\},$$ $$A \cap B := \{x : (x \in A) \wedge (x \in B)\},$$ $$A - B := \{x : (x \in A) \wedge (x \notin B)\}.$$",
        )
        .cite(Cite::item(SECTION, "Definition 2.2.0.1", 54)),
        Block::remark(
            r"Notice that each operation is the set-level twin of a connective: $\cup$ is $\vee$, $\cap$ is $\wedge$, and $A - B$ is $\wedge$ with the second statement negated. We bracket the membership statements, such as $(x \in A)$, to make the structure visible; we shall also bracket an expression like $C - (A \cap B)$ fully, because $C - A \cap B$ would be ambiguous.",
        )
        .cite(Cite::section(SECTION, 54)),
        Block::example(Some("The three operations on two small sets"), ops_example),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A$ and $B$ be sets. Then $A \cup B = B \cup A$ and $A \cap B = B \cap A$.",
            Some(
                r"Unfold the definition and use that $\vee$ does not care about the order of its two statements: $$A \cup B = \{x : (x \in A) \vee (x \in B)\} = \{x : (x \in B) \vee (x \in A)\} = B \cup A.$$ Exactly the same three steps with $\wedge$ in place of $\vee$ give $A \cap B = \{x : (x \in A) \wedge (x \in B)\} = \{x : (x \in B) \wedge (x \in A)\} = B \cap A$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.2", 54)),
        Block::heading("Proving that two sets are equal"),
        Block::paragraph(
            r"Recall from §2.1 that $X = Y$ means $X \subseteq Y$ and $Y \subseteq X$. Turning this into a strategy gives what the notes call subset inclusion both ways: to show $X = Y$, take an arbitrary $x \in X$ and show $x \in Y$, then take an arbitrary $y \in Y$ and show $y \in X$. Each half is a chain of statements about one element, ending with the membership we want.",
        )
        .cite(Cite::section(SECTION, 55)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A$, $B$, $C$ be sets. Then $C - (A \cap B) = (C - A) \cup (C - B)$.",
            Some(
                r"We prove two inclusions. For $\subseteq$, let $x \in C - (A \cap B)$. By definition of difference, $(x \in C) \wedge (x \notin A \cap B)$. The statement $x \notin A \cap B$ says that it is not the case that both $x \in A$ and $x \in B$; by De Morgan's law this means $(x \notin A) \vee (x \notin B)$. So $(x \in C) \wedge [(x \notin A) \vee (x \notin B)]$. Distributing $\wedge$ over $\vee$ gives $[(x \in C) \wedge (x \notin A)] \vee [(x \in C) \wedge (x \notin B)]$, that is, $(x \in C - A) \vee (x \in C - B)$. Hence $x \in (C - A) \cup (C - B)$. For $\supseteq$, let $x \in (C - A) \cup (C - B)$ and read the same chain backwards: $x \in C - A$ or $x \in C - B$ means $[(x \in C) \wedge (x \notin A)] \vee [(x \in C) \wedge (x \notin B)]$, which factors as $(x \in C) \wedge [(x \notin A) \vee (x \notin B)]$, which is $(x \in C) \wedge (x \notin A \cap B)$, so $x \in C - (A \cap B)$. Both inclusions hold, so the sets are equal.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.3", 55)),
        Block::puzzle("difference-of-intersection"),
        Block::remark(
            r"Every step of the chain above can be reversed, which is why the second half was a replay of the first. When that happens we may write $\Leftrightarrow$ between the lines and prove both inclusions in one pass. Check each line in both directions before you do this: a single one-way step ruins it.",
        )
        .cite(Cite::section(SECTION, 56)),
        Block::heading("The bridge to logic"),
        Block::paragraph(
            r"The step from $x \notin A \cap B$ to $(x \notin A) \vee (x \notin B)$ is a fact about statements, not about sets, so we check it in logic. Put $P(x) \equiv [x \in A]$ and $Q(x) \equiv [x \in B]$. Then $x \notin A \cap B$ is the statement $\sim [P(x) \wedge Q(x)]$, and the statement we want is $\sim P(x) \vee \sim Q(x)$. De Morgan's laws from §1.5 say",
        )
        .cite(Cite::section(SECTION, 56)),
        Block::display_math(
            r"\sim [P \wedge Q] \equiv \sim P \vee \sim Q \qquad \text{and} \qquad \sim [P \vee Q] \equiv \sim P \wedge \sim Q.",
        ),
        Block::pitfall(
            r"Do not mix up the two laws. Negating an “and” gives an “or”: if $x \in A$ but $x \notin B$, then $x \notin A \cap B$ is true, while $(x \notin A) \wedge (x \notin B)$ is false. The version with $\wedge$ is the law for negating a union: $x \notin A \cup B$ means $(x \notin A) \wedge (x \notin B)$.",
        )
        .cite(Cite::section(SECTION, 56)),
        Block::heading("Indexed unions and intersections"),
        Block::definition(
            "Indexed union and intersection",
            r"Let $\{A_\alpha\}_{\alpha \in \Lambda}$ be a collection of sets, one for each index $\alpha \in \Lambda$. Define $$\bigcup_{\alpha \in \Lambda} A_\alpha := \{x : x \in A_\alpha \text{ for some } \alpha \in \Lambda\}, \qquad \bigcap_{\alpha \in \Lambda} A_\alpha := \{x : x \in A_\alpha \text{ for all } \alpha \in \Lambda\}.$$",
        )
        .cite(Cite::item(SECTION, "Definition 2.2.0.4", 56)),
        Block::paragraph(
            r"So an element is in the big union as soon as one member of the family contains it, and in the big intersection only when every member contains it. For two indices these are the ordinary $A_1 \cup A_2$ and $A_1 \cap A_2$.",
        )
        .cite(Cite::section(SECTION, 56)),
        Block::example(
            Some("A union over all integers at least 2 (a variant)"),
            r"For every integer $d \geq 2$ let $D_d := \{d \cdot n : n \in \mathbb{N}\}$, the multiples of $d$ in $\mathbb{N}$. We claim $$\bigcup_{d \geq 2} D_d = \mathbb{N} - \{1\}.$$ For $\subseteq$: an element $m$ of the union lies in some $D_d$, so $m = d \cdot n$ with $d \geq 2$ and $n \in \mathbb{N}$. Then $m \in \mathbb{N}$, and $m \neq 1$, because $n = 0$ gives $m = 0$ and $n \geq 1$ gives $m \geq d \geq 2$. For $\supseteq$: $0 = d \cdot 0$ lies in $D_2$, and every $m \geq 2$ lies in $D_m$ because $m = m \cdot 1$. The number $1$ is missing from every $D_d$ for the reason just given.",
        )
        .cite(Cite::item(SECTION, "Example 2.2.0.5", 57)),
        Block::example(
            Some("Nested intervals shrinking to a point (a variant)"),
            r"For $n \in \mathbb{N} - \{0\}$ let $J_n := [-\tfrac{1}{n}, \tfrac{1}{n}]$. Each interval lies inside the previous one, $J_{n+1} \subseteq J_n$, and $J_1 = [-1, 1]$, so $$\bigcup_{n \in \mathbb{N} - \{0\}} J_n = [-1, 1].$$ For the intersection we claim $\bigcap_{n} J_n = \{0\}$. First, $0 \in J_n$ for every $n$. Conversely suppose $x \neq 0$ lies in every $J_n$. Choose an integer $k$ with $k > 1/|x|$, which exists because the integers are unbounded. Then $1/k < |x|$, so $x \notin J_k$, a contradiction. Hence no nonzero number is in the intersection.",
        )
        .cite(Cite::item(SECTION, "Example 2.2.0.6", 57)),
        Block::heading("Complements and De Morgan's laws for sets"),
        Block::definition(
            "Complement",
            r"Let $X$ be a set and $A \subseteq X$. The complement of $A$ in $X$ is $$A^X := \{x \in X : x \notin A\}.$$",
        )
        .cite(Cite::item(SECTION, "Definition 2.2.0.7", 57)),
        Block::example(Some("A complement depends on its universe"), complement_example),
        Block::result(
            ResultKind::Proposition,
            Some("De Morgan's law"),
            r"Let $\{A_\alpha\}_{\alpha \in \Lambda}$ be an arbitrary collection of subsets of a set $U$. Then $$\Big(\bigcup_{\alpha \in \Lambda} A_\alpha\Big)^U = \bigcap_{\alpha \in \Lambda} A_\alpha^U.$$",
            Some(
                r"Every line below is equivalent to the next, so the two sets have the same elements. $$\begin{aligned} x \in \Big(\bigcup_{\alpha \in \Lambda} A_\alpha\Big)^U &\Leftrightarrow x \in U - \bigcup_{\alpha \in \Lambda} A_\alpha \\ &\Leftrightarrow (x \in U) \wedge (x \notin A_\alpha \text{ for all } \alpha \in \Lambda) \\ &\Leftrightarrow (x \in U - A_\alpha) \text{ for all } \alpha \in \Lambda \\ &\Leftrightarrow (x \in A_\alpha^U) \text{ for all } \alpha \in \Lambda \\ &\Leftrightarrow x \in \bigcap_{\alpha \in \Lambda} A_\alpha^U. \end{aligned}$$ The second line uses that $x$ is outside a union exactly when it is outside every member of the family.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.8", 57)),
        Block::remark(
            r"The proof moves the statement $x \in U$ inside the phrase “for all $\alpha \in \Lambda$”. That step needs at least one index, so we use the law for a family with $\Lambda \neq \varnothing$. With no indices the union is $\varnothing$ and its complement is $U$, but Definition 2.2.0.4 would let every object into an intersection over no sets, not only the elements of $U$; one then reads that intersection as $U$ by convention.",
        )
        .our_addition(),
        Block::result(
            ResultKind::Corollary,
            None,
            r"Let $A, B \subseteq U$. Then $(A \cup B)^U = A^U \cap B^U$.",
            None,
        )
        .cite(Cite::item(SECTION, "Corollary 2.2.0.9", 58)),
        Block::example(Some("Checking the two-set law on numbers"), demorgan_example),
        Block::remark(
            r"The partner law $(A \cap B)^U = A^U \cup B^U$ for $A, B \subseteq U$ is also true. It comes from $\sim [P \wedge Q] \equiv \sim P \vee \sim Q$ in the same way that Corollary 2.2.0.9 comes from the law for negating a union.",
        )
        .our_addition(),
        Block::heading("Cartesian products"),
        Block::definition(
            "Cartesian product",
            r"Let $A$ and $B$ be sets. Their Cartesian product is the set of ordered pairs $$A \times B := \{(a, b) : (a \in A) \wedge (b \in B)\}.$$",
        )
        .cite(Cite::item(SECTION, "Definition 2.2.0.10", 58)),
        Block::example(Some("Pairs from two sets (a variant)"), product_example)
            .cite(Cite::item(SECTION, "Example 2.2.0.11", 58)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A$, $B$, $C$ be sets. Then $A \times (B \cap C) = (A \times B) \cap (A \times C)$.",
            Some(
                r"Every element of either side is an ordered pair, so let $x = (a, z)$ be an arbitrary pair. The following lines are all equivalent. $$\begin{aligned} (a, z) \in A \times (B \cap C) &\Leftrightarrow (a \in A) \wedge (z \in B \cap C) \\ &\Leftrightarrow (a \in A) \wedge (z \in B) \wedge (z \in C) \\ &\Leftrightarrow [(a \in A) \wedge (z \in B)] \wedge [(a \in A) \wedge (z \in C)] \\ &\Leftrightarrow \big((a, z) \in A \times B\big) \wedge \big((a, z) \in A \times C\big) \\ &\Leftrightarrow (a, z) \in (A \times B) \cap (A \times C). \end{aligned}$$ The third line only repeats the statement $a \in A$, which changes nothing. Since every line is equivalent to the next, the two sets are equal.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.12", 58)),
        Block::heading("Disjoint sets and contradiction"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $A$ and $B$ be sets. Then $(A - B) \cap (A \cap B) = \varnothing$.",
            Some(
                r"Suppose, to get a contradiction, that some $x$ lies in $(A - B) \cap (A \cap B)$. Being in the intersection, $x \in A - B$ and $x \in A \cap B$. The first says $(x \in A) \wedge (x \notin B)$, the second says $(x \in A) \wedge (x \in B)$. So $x \in B$ and $x \notin B$ both hold, which is impossible. Hence no such $x$ exists, and the set has no elements: it is $\varnothing$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.13", 59)),
        Block::puzzle("difference-meets-intersection"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $E$ be the set of even integers and $O$ the set of odd integers. Then $E \cap O = \varnothing$.",
            Some(
                r"Assume, for a contradiction, that there is an integer $n \in E \cap O$. As $n \in E$, we have $n = 2k$ for some integer $k$. As $n \in O$, we can write $n = 2\ell - 1$ for some integer $\ell$. Then $2\ell - 1 = 2k$, so $\ell - \tfrac{1}{2} = k$. But $\ell - \tfrac{1}{2}$ lies strictly between the consecutive integers $\ell - 1$ and $\ell$, so it is not an integer, while $k$ is. This contradiction shows $E \cap O = \varnothing$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 2.2.0.14", 60)),
        Block::remark(
            r"Here an odd integer is written $2\ell - 1$ with $\ell \in \mathbb{Z}$, while Definition 1.1.0.10 writes it as $2k + 1$. Both describe the same integers: given $n = 2k + 1$ put $\ell = k + 1$, and given $n = 2\ell - 1$ put $k = \ell - 1$.",
        )
        .cite(Cite::section(SECTION, 60)),
        Block::heading("Symmetric difference and common pitfalls"),
        Block::definition(
            "Symmetric difference",
            r"For sets $A$ and $B$ the symmetric difference is $A \,\Delta\, B := (A - B) \cup (B - A)$.",
        )
        .cite(Cite::item(SECTION, "Exercise 2.2.1.14", 61)),
        Block::example(None, symdiff_example),
        Block::pitfall(cancel_pitfall),
        Block::pitfall(
            r"The order of the factors in a Cartesian product matters. Both $A \times B$ and $B \times A$ consist of ordered pairs, but a pair $(a, b)$ is only equal to $(b, a)$ when $a = b$. So in general $A \times B \neq B \times A$, as the example with $\{1, 2\}$ and $\{x, y, z\}$ shows.",
        )
        .cite(Cite::section(SECTION, 58)),
        Block::pitfall(
            r"The complement $A^X$ is only defined when $A \subseteq X$, and the answer depends on $X$. Before you write a complement, say which universe you are working in.",
        )
        .cite(Cite::item(SECTION, "Definition 2.2.0.7", 57)),
        Block::heading("Try it yourself"),
        Block::lab(LAB_VENN),
        Block::lab(LAB_CARTESIAN),
        Block::lab(LAB_REFUTER),
        Block::practice("set-operation-value"),
        Block::practice("identity-or-counterexample"),
        Block::practice("product-list"),
        Block::practice("product-size"),
        Block::practice("indexed-family-membership"),
        Block::practice("refute-set-implication"),
    ]
}

// ---------------------------------------------------------------------------
// Puzzles
// ---------------------------------------------------------------------------

fn difference_of_intersection() -> Puzzle {
    Puzzle {
        id: "difference-of-intersection",
        title: "Difference of an intersection",
        claim: r"For all sets $A, B, C$ we have $C - (A \cap B) = (C - A) \cup (C - B)$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.2.0.3", 55)),
        steps: vec![
            Step {
                id: "plan",
                text: r"To show that the two sets are equal we prove that each one is a subset of the other.",
                after: &[],
            },
            Step {
                id: "take-left",
                text: r"For one inclusion, $C - (A \cap B) \subseteq (C - A) \cup (C - B)$, take $x \in C - (A \cap B)$; this means $(x \in C) \wedge (x \notin A \cap B)$.",
                after: &["plan"],
            },
            Step {
                id: "de-morgan",
                text: r"Not being in $A \cap B$ means not being in both sets, so by De Morgan's law $(x \notin A) \vee (x \notin B)$.",
                after: &["take-left"],
            },
            Step {
                id: "distribute",
                text: r"Distribute: $(x \in C) \wedge [(x \notin A) \vee (x \notin B)]$ becomes $[(x \in C) \wedge (x \notin A)] \vee [(x \in C) \wedge (x \notin B)]$.",
                after: &["de-morgan"],
            },
            Step {
                id: "left-done",
                text: r"The two disjuncts say $x \in C - A$ or $x \in C - B$, so $x \in (C - A) \cup (C - B)$. This proves $C - (A \cap B) \subseteq (C - A) \cup (C - B)$.",
                after: &["distribute"],
            },
            Step {
                id: "take-right",
                text: r"For the other inclusion, $(C - A) \cup (C - B) \subseteq C - (A \cap B)$, take $x \in (C - A) \cup (C - B)$, so $x \in C - A$ or $x \in C - B$.",
                after: &["plan"],
            },
            Step {
                id: "reverse",
                text: r"Factor out $x \in C$ and apply De Morgan's law backwards: in both cases $(x \in C) \wedge (x \notin A \cap B)$, so $x \in C - (A \cap B)$. This proves $(C - A) \cup (C - B) \subseteq C - (A \cap B)$.",
                after: &["take-right"],
            },
            Step {
                id: "conclude",
                text: r"Both inclusions hold, so the two sets are equal.",
                after: &["left-done", "reverse"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "wrong-de-morgan",
                text: r"Not being in $A \cap B$ means $(x \notin A) \wedge (x \notin B)$.",
                why: r"this is the law for a union. For an intersection the negation is an “or”: an $x$ in $A$ but not in $B$ is outside $A \cap B$ without being outside $A$.",
            },
            Distractor {
                id: "one-way",
                text: r"One inclusion already gives equality, so the other inclusion can be skipped.",
                why: r"an inclusion in one direction only gives $\subseteq$; equality of sets needs both directions (or a chain in which every line reverses).",
            },
            Distractor {
                id: "drop-c",
                text: r"Since $x \notin A$ or $x \notin B$, we may forget the condition $x \in C$.",
                why: r"the condition $x \in C$ is part of both differences; without it the elements of $A$ or $B$ outside $C$ would sneak in.",
            },
        ],
    }
}

fn difference_meets_intersection() -> Puzzle {
    Puzzle {
        id: "difference-meets-intersection",
        title: "A difference misses the intersection",
        claim: r"For all sets $A, B$ we have $(A - B) \cap (A \cap B) = \varnothing$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.2.0.13", 59)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Assume, for a contradiction, that some element $x$ lies in $(A - B) \cap (A \cap B)$.",
                after: &[],
            },
            Step {
                id: "from-difference",
                text: r"Because $x \in A - B$, we know $x \in A$ and $x \notin B$.",
                after: &["assume"],
            },
            Step {
                id: "from-intersection",
                text: r"Because $x \in A \cap B$, we know $x \in A$ and $x \in B$.",
                after: &["assume"],
            },
            Step {
                id: "clash",
                text: r"Then $x \in B$ and $x \notin B$ at the same time, which is impossible.",
                after: &["from-difference", "from-intersection"],
            },
            Step {
                id: "conclude",
                text: r"So the assumption was false: no element lies in the set, which therefore equals $\varnothing$.",
                after: &["clash"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "a-and-not-a",
                text: r"Then $x \in A$ and $x \notin A$ at the same time, which is impossible.",
                why: r"nothing above says $x \notin A$: both facts about $A$ are the same, $x \in A$. The clash is about $B$.",
            },
            Distractor {
                id: "example",
                text: r"Take $A = \{1, 2\}$ and $B = \{2, 3\}$: then $A - B = \{1\}$ and $A \cap B = \{2\}$ are disjoint, so the claim holds.",
                why: r"one example does not prove a statement about all sets $A$ and $B$.",
            },
            Distractor {
                id: "swap-roles",
                text: r"Because $x \in A - B$, we know $x \in B$ and $x \notin A$.",
                why: r"this reads the difference backwards: $A - B$ consists of the elements of $A$ that are not in $B$.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice
// ---------------------------------------------------------------------------

fn fallback_question() -> Question {
    Question {
        prompt: r"Let $A = \{1, 2, 5\}$ and $B = \{5, 6\}$. Find $A \cup B$.".to_string(),
        kind: QuestionKind::SetAnswer {
            answer: [1, 2, 5, 6].into_iter().collect(),
        },
        explanation: r"The union contains everything that is in $A$ or in $B$: $\{1, 2, 5, 6\}$."
            .to_string(),
    }
}

/// A random subset of `lo..=hi` with between `min` and `max` elements.
fn random_subset(rng: &mut Rng, lo: i64, hi: i64, min: usize, max: usize) -> BTreeSet<i64> {
    let mut all: Vec<i64> = (lo..=hi).collect();
    rng.shuffle(&mut all);
    let span = (max - min + 1) as i64;
    let n = min + rng.range(0, span - 1) as usize;
    all.into_iter().take(n).collect()
}

fn gen_set_operation_value(seed: u64) -> Question {
    for attempt in 0..60u64 {
        let mut rng = Rng::new(seed.wrapping_mul(7919).wrapping_add(attempt));
        let e = random_set_expr(&mut rng, &['A', 'B'], 2);
        let parts = subformulas(&e);
        if parts.len() < 2 || vars(&e).len() < 2 || is_silly(&e) {
            continue;
        }
        let a = random_subset(&mut rng, 1, 10, 3, 6);
        let b = random_subset(&mut rng, 1, 10, 3, 6);
        let env = SetEnv::new(1..=10)
            .with('A', a.iter().copied())
            .with('B', b.iter().copied());
        let value = match eval_set(&e, &env) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if value.is_empty() {
            continue;
        }
        let tex = to_tex(&e, Mode::Set);
        let has_delta = tex.contains("Delta");
        let has_complement = tex.contains("^{U}");
        let mut notes = String::new();
        if has_complement {
            notes.push_str(r" The complement $X^U$ is taken in $U$.");
        }
        if has_delta {
            notes.push_str(
                r" Here $X \,\Delta\, Y$ means $(X - Y) \cup (Y - X)$, the elements in exactly one of the two sets.",
            );
        }
        let prompt = format!(
            "Let $U = \\{{1, 2, \\dots, 10\\}}$, $A = {}$ and $B = {}$. Find ${}$.{} Type the result as a set, for example {{1, 2}}.",
            val_tex(&a),
            val_tex(&b),
            tex,
            notes
        );
        let mut lines = Vec::new();
        for p in &parts {
            if let Ok(v) = eval_set(p, &env) {
                lines.push(format!("${} = {}$", to_tex(p, Mode::Set), val_tex(&v)));
            }
        }
        let explanation = format!(
            "Work from the inside out: {}. So the answer is ${}$.",
            lines.join("; "),
            val_tex(&value)
        );
        return Question {
            prompt,
            kind: QuestionKind::SetAnswer { answer: value },
            explanation,
        };
    }
    fallback_question()
}

// ----- identity or counterexample -----

/// Curated true identities (from the laws of §2.2 and the exercises' themes) and plausible false ones.
const TRUE_PAIRS: &[(&str, &str)] = &[
    ("C - (A & B)", "(C - A) | (C - B)"),
    ("(A | B) - C", "(A - C) | (B - C)"),
    ("A & (A | B)", "A"),
    ("(A - B) | (A & B)", "A"),
    ("(A | B)'", "A' & B'"),
    ("(A & B)'", "A' | B'"),
    ("A - (B - C)", "(A - B) | (A & C)"),
    ("A | (B & C)", "(A | B) & (A | C)"),
    ("A - B", "A - (A & B)"),
    ("(A - B) & (A & B)", "∅"),
    ("A' - B'", "B - A"),
    ("(A - B) & (B - A)", "∅"),
];

const FALSE_PAIRS: &[(&str, &str)] = &[
    ("A - (B | C)", "(A - B) | (A - C)"),
    ("C - (A & B)", "(C - A) & (C - B)"),
    ("(A | B)'", "A' | B'"),
    ("(A & B)'", "A' & B'"),
    ("A - (B - C)", "(A - B) - C"),
    ("A & (B | C)", "(A & B) | C"),
    ("A | (B & C)", "(A | B) & C"),
    ("(A - B) | B", "A"),
    ("A - B", "B - A"),
    ("(A | B) - C", "A | (B - C)"),
    ("A | (A & B)", "A & B"),
    ("B - (B - A)", "A"),
];

/// An expression with a pointless node (`X ∪ X`, a double complement), too dull for a question.
fn is_silly(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Var(_) => false,
        Expr::Not(x) => matches!(**x, Expr::Not(_)) || is_silly(x),
        Expr::Bin(_, x, y) => x == y || is_silly(x) || is_silly(y),
    }
}

fn random_env(rng: &mut Rng, names: &[char]) -> SetEnv {
    let mut env = SetEnv::new(1..=3);
    for &n in names {
        let elems: Vec<i64> = (1..=3).filter(|_| rng.coin()).collect();
        env = env.with(n, elems);
    }
    env
}

fn env_tex(env: &SetEnv, names: &[char]) -> String {
    names
        .iter()
        .map(|n| {
            let s = env.sets.get(n).cloned().unwrap_or_default();
            format!("${} = {}$", n, val_tex(&s))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn sides_agree(lhs: &Expr, rhs: &Expr, env: &SetEnv) -> Option<bool> {
    let l = eval_set(lhs, env).ok()?;
    let r = eval_set(rhs, env).ok()?;
    Some(l == r)
}

fn pick_pair(rng: &mut Rng) -> Option<(Expr, Expr)> {
    let want_true = rng.coin();
    if rng.coin() {
        let table = if want_true { TRUE_PAIRS } else { FALSE_PAIRS };
        let (l, r) = *rng.pick(table)?;
        let (l, r) = (parse(l, Mode::Set).ok()?, parse(r, Mode::Set).ok()?);
        // Randomly rename the letters so the same identity does not always look the same.
        let mut letters = ['A', 'B', 'C'];
        rng.shuffle(&mut letters);
        Some((rename(&l, &letters), rename(&r, &letters)))
    } else {
        let lhs = random_set_expr(rng, &['A', 'B', 'C'], 2);
        let rhs = if want_true {
            valid_law(rng, &lhs)
        } else {
            wrong_law(rng, &lhs)
        };
        if lhs == rhs || is_silly(&lhs) || is_silly(&rhs) {
            return None;
        }
        Some((lhs, rhs))
    }
}

/// Rename `A, B, C` to the given letters.
fn rename(e: &Expr, letters: &[char; 3]) -> Expr {
    match e {
        Expr::Const(b) => Expr::Const(*b),
        Expr::Var(c) => Expr::Var(match c {
            'A' => letters[0],
            'B' => letters[1],
            'C' => letters[2],
            other => *other,
        }),
        Expr::Not(x) => Expr::not(rename(x, letters)),
        Expr::Bin(op, x, y) => Expr::bin(*op, rename(x, letters), rename(y, letters)),
    }
}

fn gen_identity(seed: u64) -> Question {
    'attempt: for attempt in 0..80u64 {
        let mut rng = Rng::new(seed.wrapping_mul(104_729).wrapping_add(attempt));
        let Some((lhs, rhs)) = pick_pair(&mut rng) else {
            continue;
        };
        let mut names: Vec<char> = vars(&lhs);
        for v in vars(&rhs) {
            if !names.contains(&v) {
                names.push(v);
            }
        }
        names.sort();
        if names.len() < 2 {
            continue;
        }
        let verdict = check_relation(&lhs, Rel::Equal, &rhs);
        // (text, is_correct)
        let mut options: Vec<(String, bool)> = Vec::new();
        let mut envs: Vec<SetEnv> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let holds_text = "The two sides are equal for every choice of the sets.".to_string();
        match &verdict {
            Verdict::Holds { .. } => {
                options.push((holds_text.clone(), true));
            }
            Verdict::Fails { region, .. } => {
                // A real counterexample: element 1 lies in exactly the sets of the failing region.
                let mut found = None;
                for _ in 0..60 {
                    let mut env = SetEnv::new(1..=3);
                    for &n in &names {
                        let mut elems: Vec<i64> = (2..=3).filter(|_| rng.coin()).collect();
                        if region.contains(&n) {
                            elems.push(1);
                        }
                        env = env.with(n, elems);
                    }
                    if sides_agree(&lhs, &rhs, &env) == Some(false) {
                        found = Some(env);
                        break;
                    }
                }
                let Some(env) = found else {
                    continue 'attempt;
                };
                let text = format!("They are not equal in general: {}.", env_tex(&env, &names));
                seen.insert(text.clone());
                options.push((text, true));
                envs.push(env);
                options.push((holds_text.clone(), false));
            }
            Verdict::TooManyVars { .. } => continue,
        }
        // Decoys: environments where the two sides really are equal.
        let mut tries = 0;
        while options.len() < 4 && tries < 400 {
            tries += 1;
            let env = random_env(&mut rng, &names);
            if sides_agree(&lhs, &rhs, &env) != Some(true) {
                continue;
            }
            let text = format!("They are not equal in general: {}.", env_tex(&env, &names));
            if !seen.insert(text.clone()) {
                continue;
            }
            options.push((text, false));
            envs.push(env);
        }
        if options.len() < 4 {
            continue;
        }
        // Remember the environment of each option text for the explanation, then shuffle.
        let mut tagged: Vec<(String, bool, Option<SetEnv>)> = Vec::new();
        let mut env_iter = envs.into_iter();
        for (text, ok) in options {
            let env = if text.starts_with("They are not equal in general") {
                env_iter.next()
            } else {
                None
            };
            tagged.push((text, ok, env));
        }
        rng.shuffle(&mut tagged);
        let correct = tagged.iter().position(|t| t.1).unwrap_or(0);
        let lt = to_tex(&lhs, Mode::Set);
        let rt = to_tex(&rhs, Mode::Set);
        let mut lines = Vec::new();
        for (_, _, env) in &tagged {
            if let Some(env) = env {
                if let (Ok(l), Ok(r)) = (eval_set(&lhs, env), eval_set(&rhs, env)) {
                    lines.push(format!(
                        "with {} the left side is ${}$ and the right side is ${}$ ({})",
                        env_tex(env, &names),
                        val_tex(&l),
                        val_tex(&r),
                        if l == r { "equal" } else { "different" }
                    ));
                }
            }
        }
        let why = match &verdict {
            Verdict::Holds { regions } => format!(
                "The identity holds: comparing the two sides on all {regions} regions (rows of the membership table) shows they always agree, so no counterexample exists. Checking the suggested sets confirms it: {}.",
                lines.join("; ")
            ),
            _ => format!(
                "The identity fails: {}.",
                lines.join("; ")
            ),
        };
        return Question {
            prompt: format!(
                "Consider the claim ${lt} = {rt}$ for all sets {}. In the choices the universe is $U = \\{{1, 2, 3\\}}$ and complements are taken in $U$. Which choice is correct?",
                names
                    .iter()
                    .map(|n| format!("${n}$"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            kind: QuestionKind::MultipleChoice {
                options: tagged.iter().map(|t| t.0.clone()).collect(),
                correct,
            },
            explanation: why,
        };
    }
    fallback_identity()
}

fn fallback_identity() -> Question {
    Question {
        prompt: r"Consider the claim $A \cup B = A \cap B$ for all sets $A, B$. Which choice is correct?"
            .to_string(),
        kind: QuestionKind::MultipleChoice {
            options: vec![
                r"The two sides are equal for every choice of the sets.".to_string(),
                r"They are not equal in general: $A = \{1\}$, $B = \varnothing$.".to_string(),
                r"They are equal whenever $A$ is nonempty.".to_string(),
            ],
            correct: 1,
        },
        explanation: r"For $A = \{1\}$ and $B = \varnothing$ we get $A \cup B = \{1\}$ but $A \cap B = \varnothing$."
            .to_string(),
    }
}

// ----- Cartesian products -----

/// The pairs of a product set as `(i64, i64)`, in sorted order.
fn pairs_of(p: &SetVal) -> Vec<(i64, i64)> {
    p.elements()
        .into_iter()
        .filter_map(|e| match e {
            SetVal::Pair(a, b) => match (&**a, &**b) {
                (SetVal::Int(x), SetVal::Int(y)) => Some((*x, *y)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn pairs_tex(ps: &BTreeSet<(i64, i64)>) -> String {
    let inner: Vec<String> = ps.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    format!(r"\{{{}\}}", inner.join(", "))
}

fn pairs_plain(ps: &BTreeSet<(i64, i64)>) -> String {
    let inner: Vec<String> = ps.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    format!("{{{}}}", inner.join(", "))
}

/// All integers (optional sign, also the Unicode minus) appearing in `text`, in order.
fn integers_in(text: &str) -> Vec<i64> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let signed = (c == '-' || c == '−') && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit());
        if c.is_ascii_digit() || signed {
            let neg = signed;
            let mut j = if signed { i + 1 } else { i };
            let mut v: i64 = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                v = v
                    .saturating_mul(10)
                    .saturating_add(chars[j] as i64 - '0' as i64);
                j += 1;
            }
            out.push(if neg { -v } else { v });
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Reads `text` as a roster of ordered pairs `(x, y)`: only balanced pairs of two integers,
/// separated by commas and optionally wrapped in one pair of braces. `None` when anything else
/// (a number outside a pair, a pair with three entries, unbalanced parentheses) appears.
fn pairs_in(text: &str) -> Option<Vec<(i64, i64)>> {
    let t = text.trim();
    let t = t
        .strip_prefix('{')
        .map_or(t, |r| r.strip_suffix('}').unwrap_or(r));
    let mut out = Vec::new();
    let mut rest = t.trim();
    while !rest.is_empty() {
        let inner = rest.strip_prefix('(')?;
        let close = inner.find(')')?;
        let body = &inner[..close];
        if body.contains('(') {
            return None;
        }
        let (x, y) = body.split_once(',')?;
        let (xs, ys) = (integers_in(x), integers_in(y));
        // each side is exactly one integer and nothing else
        let plain = |side: &str| {
            let u = side.trim().replace('−', "-");
            u.parse::<i64>().is_ok()
        };
        if xs.len() != 1 || ys.len() != 1 || !plain(x) || !plain(y) {
            return None;
        }
        out.push((xs[0], ys[0]));
        rest = inner[close + 1..].trim_start();
        if let Some(r) = rest.strip_prefix(',') {
            rest = r.trim_start();
            if rest.is_empty() {
                return None;
            }
        } else if !rest.is_empty() {
            return None;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn gen_product_list(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_mul(2_654_435_761).wrapping_add(11));
    let a = random_subset(&mut rng, 1, 6, 2, 3);
    let b = random_subset(&mut rng, 1, 6, 2, 3);
    let to_val = |s: &BTreeSet<i64>| SetVal::set(s.iter().map(|x| SetVal::Int(*x)));
    let (av, bv) = (to_val(&a), to_val(&b));
    let prod = match product(&av, &bv) {
        Ok(p) => p,
        Err(_) => return fallback_product_list(),
    };
    let answer: BTreeSet<(i64, i64)> = pairs_of(&prod).into_iter().collect();
    let prompt = format!(
        "Let $A = {}$ and $B = {}$. List all elements of $A \\times B$. Type the ordered pairs, for example {{(1, 2), (1, 3)}}.",
        av.to_tex(),
        bv.to_tex()
    );
    let explanation = format!(
        "Pair every element of $A$ with every element of $B$, first entry from $A$: $A \\times B = {}$. That is ${} \\cdot {} = {}$ pairs.",
        pairs_tex(&answer),
        a.len(),
        b.len(),
        answer.len()
    );
    product_list_question(prompt, answer, explanation)
}

fn product_list_question(
    prompt: String,
    answer: BTreeSet<(i64, i64)>,
    explanation: String,
) -> Question {
    let sample = pairs_plain(&answer);
    let expl = explanation.clone();
    let ans = answer;
    let mut q = Question::custom(prompt, sample, explanation, move |text: &str| {
        let Some(pairs) = pairs_in(text) else {
            return Grade {
                correct: false,
                feedback: format!(
                    "Not quite: $A \\times B$ consists of ordered pairs, each written $(a, b)$ with its own parentheses, for example {{(1, 2), (1, 3)}}. {expl}"
                ),
            };
        };
        let given: BTreeSet<(i64, i64)> = pairs.into_iter().collect();
        if given == ans {
            return Grade {
                correct: true,
                feedback: format!("Correct. {expl}"),
            };
        }
        let missing: BTreeSet<(i64, i64)> = ans.difference(&given).copied().collect();
        let extra: BTreeSet<(i64, i64)> = given.difference(&ans).copied().collect();
        let mut why = String::new();
        if !missing.is_empty() {
            why.push_str(&format!(" Missing: ${}$.", pairs_tex(&missing)));
        }
        if !extra.is_empty() {
            why.push_str(&format!(
                " Not in $A \\times B$ (check which entry comes from which set): ${}$.",
                pairs_tex(&extra)
            ));
        }
        Grade {
            correct: false,
            feedback: format!("Not quite.{why} {expl}"),
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Ordered pairs, e.g. {(1, 2), (1, 3)}; order does not matter");
    }
    q
}

fn fallback_product_list() -> Question {
    let ans: BTreeSet<(i64, i64)> = [(1, 3), (1, 4), (2, 3), (2, 4)].into_iter().collect();
    product_list_question(
        r"Let $A = \{1, 2\}$ and $B = \{3, 4\}$. List all elements of $A \times B$.".to_string(),
        ans,
        r"Pair each element of $A$ with each element of $B$: four pairs.".to_string(),
    )
}

fn gen_product_size(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_mul(40_503).wrapping_add(5));
    // Rosters with repeats; sometimes an empty factor.
    let roster = |rng: &mut Rng, allow_empty: bool| -> (String, usize) {
        if allow_empty && rng.index(6) == 0 {
            return ("{}".to_string(), 0);
        }
        let n = rng.range(2, 4) as usize;
        let mut pool: Vec<i64> = (1..=9).collect();
        rng.shuffle(&mut pool);
        let mut items: Vec<i64> = pool.into_iter().take(n).collect();
        let extra = rng.index(3);
        for _ in 0..extra {
            let k = rng.index(items.len());
            let x = items[k];
            items.push(x);
        }
        rng.shuffle(&mut items);
        let text = format!(
            "{{{}}}",
            items
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
        (text, n)
    };
    let (ta, _) = roster(&mut rng, false);
    let (tb, _) = roster(&mut rng, true);
    let av = sv(&ta);
    let bv = sv(&tb);
    let prod = match product(&av, &bv) {
        Ok(p) => p,
        Err(_) => return fallback_question(),
    };
    let size = prod.card().unwrap_or(0) as i64;
    let (ca, cb) = (av.card().unwrap_or(0), bv.card().unwrap_or(0));
    let flip = rng.coin();
    let (first, second, fa, fb) = if flip {
        (&bv, &av, cb, ca)
    } else {
        (&av, &bv, ca, cb)
    };
    let shown = |t: &str| {
        if t == "{}" {
            r"\varnothing".to_string()
        } else {
            t.replace('{', r"\{").replace('}', r"\}")
        }
    };
    let listed = |t: &str| {
        if t == "{}" {
            0
        } else {
            t.matches(',').count() + 1
        }
    };
    let has_repeat = listed(&ta) > ca || listed(&tb) > cb;
    let prompt = format!(
        "Let $A = {}$ and $B = {}$. How many elements does ${}$ have?",
        shown(&ta),
        shown(&tb),
        if flip { r"B \times A" } else { r"A \times B" }
    );
    let repeat_note = if has_repeat {
        "A set lists each element once, so a repeated entry in a roster counts once. "
    } else {
        ""
    };
    let explanation = if size == 0 {
        format!(
            "{repeat_note}One factor is empty, so no pair can be formed and the product is empty: ${fa} \\cdot {fb} = 0$ pairs."
        )
    } else {
        format!(
            "{repeat_note}The first factor is ${}$ with {fa} element(s) and the second is ${}$ with {fb} element(s). Each pair uses one element from each factor, so there are ${fa} \\cdot {fb} = {size}$ pairs.",
            first.to_tex(),
            second.to_tex(),
        )
    };
    Question {
        prompt,
        kind: QuestionKind::Numeric { answer: size },
        explanation,
    }
}

// ---------------------------------------------------------------------------
// Puzzles 3 and 4 (P1)
// ---------------------------------------------------------------------------

fn product_over_intersection() -> Puzzle {
    Puzzle {
        id: "product-over-intersection",
        title: "A product over an intersection",
        claim: r"For all sets $A, B, C$ we have $A \times (B \cap C) = (A \times B) \cap (A \times C)$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.2.0.12", 58)),
        steps: vec![
            Step {
                id: "plan",
                text: r"Every step below will be an equivalence, so one chain of equivalences shows that the two sets have exactly the same elements.",
                after: &[],
            },
            Step {
                id: "write-pair",
                text: r"An element of $A \times (B \cap C)$ is an ordered pair, so write it as $(a, z)$ with $a \in A$ and $z \in B \cap C$.",
                after: &[],
            },
            Step {
                id: "split",
                text: r"Being in $B \cap C$ means being in both sets, so the condition becomes $(a \in A) \wedge (z \in B) \wedge (z \in C)$.",
                after: &["write-pair"],
            },
            Step {
                id: "repeat",
                text: r"Use $P \equiv P \wedge P$ for the statement $a \in A$ and regroup: $[(a \in A) \wedge (z \in B)] \wedge [(a \in A) \wedge (z \in C)]$.",
                after: &["split"],
            },
            Step {
                id: "recognise",
                text: r"The first bracket says $(a, z) \in A \times B$ and the second says $(a, z) \in A \times C$.",
                after: &["repeat"],
            },
            Step {
                id: "combine",
                text: r"Both statements hold together exactly when $(a, z) \in (A \times B) \cap (A \times C)$.",
                after: &["recognise"],
            },
            Step {
                id: "conclude",
                text: r"Each line was equivalent to the one before, so the chain also runs backwards: the two sets have the same elements and are equal.",
                after: &["combine", "plan"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "swap-factors",
                text: r"An element of $A \times (B \cap C)$ is a pair $(a, z)$ with $a \in B \cap C$ and $z \in A$.",
                why: r"the first entry of a pair in $A \times (B \cap C)$ comes from the first factor $A$ and the second entry from $B \cap C$.",
            },
            Distractor {
                id: "union",
                text: r"The two statements hold together exactly when $(a, z) \in (A \times B) \cup (A \times C)$.",
                why: r"“together” (the connective $\wedge$) corresponds to $\cap$; $\cup$ would only ask for one of the two statements.",
            },
            Distractor {
                id: "one-example",
                text: r"For $A = \{1\}$, $B = \{1, 2\}$, $C = \{2, 3\}$ both sides equal $\{(1, 2)\}$, which finishes the proof.",
                why: r"an example does not prove a statement about all sets $A, B, C$; the argument must work for an arbitrary pair.",
            },
        ],
    }
}

fn even_meets_odd() -> Puzzle {
    Puzzle {
        id: "even-meets-odd",
        title: "No integer is both even and odd",
        claim: r"If $E$ is the set of even integers and $O$ the set of odd integers, then $E \cap O = \varnothing$.",
        cite: Some(Cite::item(SECTION, "Proposition 2.2.0.14", 60)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Assume, for a contradiction, that $E \cap O \neq \varnothing$, so some integer $n$ lies in both sets.",
                after: &[],
            },
            Step {
                id: "even",
                text: r"Since $n \in E$, we have $n = 2k$ for some $k \in \mathbb{Z}$.",
                after: &["assume"],
            },
            Step {
                id: "odd",
                text: r"Since $n \in O$, we have $n = 2\ell - 1$ for some $\ell \in \mathbb{Z}$. (This is the same kind of number as $2m + 1$: put $m = \ell - 1$.)",
                after: &["assume"],
            },
            Step {
                id: "equate",
                text: r"Both expressions equal $n$, so $2\ell - 1 = 2k$.",
                after: &["even", "odd"],
            },
            Step {
                id: "solve",
                text: r"Divide by $2$ and rearrange: $\ell - \tfrac{1}{2} = k$.",
                after: &["equate"],
            },
            Step {
                id: "clash",
                text: r"But $\ell$ is an integer, so $\ell - \tfrac{1}{2}$ lies halfway between two integers and is not one; hence $k \notin \mathbb{Z}$, contradicting $k \in \mathbb{Z}$.",
                after: &["solve"],
            },
            Step {
                id: "conclude",
                text: r"The assumption was false: no integer is in both sets, so $E \cap O = \varnothing$.",
                after: &["clash"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "still-integer",
                text: r"Since $\ell$ is an integer, $k = \ell - \tfrac{1}{2}$ is an integer too, and the argument goes on.",
                why: r"subtracting $\tfrac{1}{2}$ from an integer never gives an integer, and that is exactly where the contradiction comes from.",
            },
            Distractor {
                id: "one-number",
                text: r"The number $6$ is even and not odd, so $E \cap O = \varnothing$.",
                why: r"one even number that is not odd proves nothing about all integers; the claim is that no integer at all is in both sets.",
            },
            Distractor {
                id: "same-integer",
                text: r"Since $n = 2k$ and $n = 2\ell - 1$, we may take $k = \ell$.",
                why: r"nothing makes $k$ and $\ell$ equal: they come from two separate descriptions of $n$, so setting them equal is an unjustified assumption.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice G4: indexed families
// ---------------------------------------------------------------------------

fn gen_indexed_membership(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_mul(1_103_515_245).wrapping_add(97));
    let primes_pool = rng.coin();
    let pool: Vec<i64> = if primes_pool {
        vec![2, 3, 5, 7, 11, 13]
    } else {
        (2..=9).collect()
    };
    let mut shuffled = pool.clone();
    rng.shuffle(&mut shuffled);
    let take = 2 + rng.index(2); // 2 or 3 indices
    let mut ks: Vec<i64> = shuffled.into_iter().take(take).collect();
    ks.sort_unstable();
    let lcm = ks.iter().fold(1i64, |acc, &k| {
        let g = gcd_i(acc, k);
        acc / g * k
    });
    let union = rng.coin();
    let x = if union {
        if rng.index(10) < 3 {
            // a point that lies in no M_k (if one can be found)
            (10..=60)
                .filter(|v| ks.iter().all(|k| v % k != 0))
                .nth(rng.index(20))
                .unwrap_or(13)
        } else {
            let k = ks[rng.index(ks.len())];
            k * (1 + rng.range(0, 7))
        }
    } else if lcm <= 40 && rng.coin() {
        lcm * (1 + rng.range(0, (60 / lcm).max(1) - 1))
    } else {
        let k = ks[rng.index(ks.len())];
        k * (1 + rng.range(0, 7))
    };
    let member = |k: i64| x >= 0 && x % k == 0;
    let list = ks.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
    let index_set = if primes_pool {
        format!(r"each prime $k \in \{{{list}\}}$")
    } else {
        format!(r"each $k \in \{{{list}\}}$")
    };
    let (prompt, answer, explanation) = if union {
        let w = ks.iter().copied().find(|&k| member(k)).unwrap_or(0);
        let prompt = format!(
            "For {index_set} let $M_k = \\{{k \\cdot n : n \\in \\mathbb{{N}}\\}}$ (here $0 \\in \\mathbb{{N}}$). Is ${x} \\in \\bigcup_k M_k$? Enter the smallest index $k$ in the list with ${x} \\in M_k$, or $0$ if there is no such index."
        );
        let expl = if w == 0 {
            let checks = ks
                .iter()
                .map(|k| format!("${k} \\nmid {x}$"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("${x} \\in M_k$ means $k$ divides ${x}$. Here {checks}, so no member contains ${x}$ and ${x} \\notin \\bigcup_k M_k$; the answer is $0$.")
        } else {
            format!("${x} \\in M_k$ means $k$ divides ${x}$. The smallest listed $k$ that does is ${w}$, because ${x} = {w} \\cdot {}$. One member containing ${x}$ is enough, so ${x} \\in \\bigcup_k M_k$.", x / w)
        };
        (prompt, w, expl)
    } else {
        let w = ks.iter().copied().find(|&k| !member(k)).unwrap_or(0);
        let prompt = format!(
            "For {index_set} let $M_k = \\{{k \\cdot n : n \\in \\mathbb{{N}}\\}}$ (here $0 \\in \\mathbb{{N}}$). Is ${x} \\in \\bigcap_k M_k$? Enter the smallest index $k$ in the list with ${x} \\notin M_k$, or $0$ if ${x}$ is in every $M_k$."
        );
        let list = ks.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
        let expl = if w == 0 {
            format!("Every listed $k$ divides ${x}$, so ${x}$ is in every $M_k$ and therefore in $\\bigcap_k M_k$ (the intersection is $\\operatorname{{lcm}}({list})\\,\\mathbb{{N}} = {lcm}\\mathbb{{N}}$); there is no excluding index, so the answer is $0$.")
        } else {
            format!("An element of $\\bigcap_k M_k$ must be in all the sets. The smallest listed $k$ with ${w} \\nmid {x}$ is ${w}$, so ${x} \\notin M_{{{w}}}$ and ${x} \\notin \\bigcap_k M_k$.")
        };
        (prompt, w, expl)
    };
    Question {
        prompt,
        kind: QuestionKind::Numeric { answer },
        explanation,
    }
}

fn gcd_i(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd_i(b, a % b)
    }
}

// ---------------------------------------------------------------------------
// Practice G5: refute a set implication
// ---------------------------------------------------------------------------

/// Implications "if hyp then con" that are false for some sets A, B, C (own examples).
const FALSE_IMPLICATIONS: &[(&str, &str)] = &[
    ("A & C = B & C", "A = B"),
    ("A - B = A - C", "B = C"),
    ("A <= B | C", "A <= B"),
    ("A & B <= C", "A <= C"),
    ("A | B = A | C", "B = C"),
    ("A & B = A & C", "B = C"),
    ("A - B <= C", "A <= C"),
    ("A & B = ∅", "A = ∅"),
    ("A - B = C - B", "A = C"),
    ("A | B = C", "A = C"),
];

const REFUTE_UNIVERSE: [i64; 3] = [1, 2, 3];

/// Both sides' values, whether the relation holds, and the parsed relation.
type RelEval = (BTreeSet<i64>, BTreeSet<i64>, bool, Rel, Expr, Expr);

/// Both sides of a relation text on `env`, and whether the relation holds.
fn relation_on(text: &str, env: &SetEnv) -> Option<RelEval> {
    let (l, rel, r) = crate::engine::parser::parse_set_relation(text).ok()?;
    let lv = eval_set(&l, env).ok()?;
    let rv = eval_set(&r, env).ok()?;
    let holds = match rel {
        Rel::Equal => lv == rv,
        Rel::Subset => lv.is_subset(&rv),
    };
    Some((lv, rv, holds, rel, l, r))
}

fn rel_tex(text: &str) -> String {
    match crate::engine::parser::parse_set_relation(text) {
        Ok((l, rel, r)) => format!(
            "{} {} {}",
            to_tex(&l, Mode::Set),
            if rel == Rel::Equal { "=" } else { r"\subseteq" },
            to_tex(&r, Mode::Set)
        ),
        Err(_) => text.to_string(),
    }
}

fn refute_env(a: &BTreeSet<i64>, b: &BTreeSet<i64>, c: &BTreeSet<i64>) -> SetEnv {
    SetEnv::new(REFUTE_UNIVERSE)
        .with('A', a.iter().copied())
        .with('B', b.iter().copied())
        .with('C', c.iter().copied())
}

/// All triples `(A, B, C)` of subsets of `{1, 2, 3}` with hypothesis true and conclusion false.
fn counterexamples(hyp: &str, con: &str) -> Vec<[BTreeSet<i64>; 3]> {
    let subsets: Vec<BTreeSet<i64>> = (0u32..8)
        .map(|m| {
            REFUTE_UNIVERSE
                .iter()
                .enumerate()
                .filter(|(i, _)| m >> i & 1 == 1)
                .map(|(_, v)| *v)
                .collect()
        })
        .collect();
    let mut out = Vec::new();
    for a in &subsets {
        for b in &subsets {
            for c in &subsets {
                let env = refute_env(a, b, c);
                let h = relation_on(hyp, &env).map(|t| t.2);
                let k = relation_on(con, &env).map(|t| t.2);
                if h == Some(true) && k == Some(false) {
                    out.push([a.clone(), b.clone(), c.clone()]);
                }
            }
        }
    }
    out
}

/// The sets typed in `text` in order: `{1, 2}`, `{}` or `∅`.
fn read_sets(text: &str) -> Result<Vec<BTreeSet<i64>>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sets = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '∅' => {
                sets.push(BTreeSet::new());
                i += 1;
            }
            '{' => {
                let Some(len) = chars[i..].iter().position(|&c| c == '}') else {
                    return Err("a set is missing its closing brace }".to_string());
                };
                let inner: String = chars[i + 1..i + len].iter().collect();
                if inner.chars().any(|c| {
                    !(c.is_ascii_digit() || matches!(c, ',' | '-' | '−' | '+') || c.is_whitespace())
                }) {
                    return Err(format!(
                        "“{{{}}}” has something other than whole numbers in it",
                        dm_kit::richtext::escape(&inner)
                    ));
                }
                sets.push(integers_in(&inner).into_iter().collect());
                i += len + 1;
            }
            _ => i += 1,
        }
    }
    Ok(sets)
}

fn sets_plain(a: &BTreeSet<i64>, b: &BTreeSet<i64>, c: &BTreeSet<i64>) -> String {
    let f = |s: &BTreeSet<i64>| {
        if s.is_empty() {
            "{}".to_string()
        } else {
            format!(
                "{{{}}}",
                s.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
            )
        }
    };
    format!("A = {}, B = {}, C = {}", f(a), f(b), f(c))
}

fn refute_question(hyp: &'static str, con: &'static str, sample: [BTreeSet<i64>; 3]) -> Question {
    let (ht, ct) = (rel_tex(hyp), rel_tex(con));
    let prompt = format!(
        "The statement “if ${ht}$, then ${ct}$” is not true for all sets. Give sets $A, B, C \\subseteq \\{{1, 2, 3\\}}$ (in this order) that make the hypothesis true and the conclusion false."
    );
    let sample_text = sets_plain(&sample[0], &sample[1], &sample[2]);
    let (sa, sb, sc) = (
        set_tex(&sample[0]),
        set_tex(&sample[1]),
        set_tex(&sample[2]),
    );
    let senv = refute_env(&sample[0], &sample[1], &sample[2]);
    let sample_values = match (relation_on(hyp, &senv), relation_on(con, &senv)) {
        (Some(h), Some(k)) => format!(
            " For example $A = {sa}$, $B = {sb}$, $C = {sc}$: the hypothesis holds (${} = {}$ and ${} = {}$, so the hypothesis ${ht}$ holds) while the conclusion fails (${}$ and ${}$ do not).",
            to_tex(&h.4, Mode::Set),
            set_tex(&h.0),
            to_tex(&h.5, Mode::Set),
            set_tex(&h.1),
            to_tex(&k.4, Mode::Set),
            to_tex(&k.5, Mode::Set),
        ),
        _ => String::new(),
    };
    let explanation = format!(
        "A counterexample to “if $P$ then $Q$” needs $P$ true and $Q$ false at the same time. Check the hypothesis first, then make sure the conclusion breaks.{sample_values}"
    );
    let expl = explanation.clone();
    let mut q = Question::custom(prompt, sample_text, explanation, move |text: &str| {
        let sets = match read_sets(text) {
            Ok(s) => s,
            Err(e) => {
                return Grade {
                    correct: false,
                    feedback: format!(
                        "Not quite: I could not read the sets ({e}). Type three sets in the order A, B, C, for example {{1}}, {{1, 2}}, {{}}."
                    ),
                }
            }
        };
        if sets.len() != 3 {
            return Grade {
                correct: false,
                feedback: format!(
                    "Not quite: I found {} set(s); type exactly three, for A, B and C in this order, for example {{1}}, {{1, 2}}, {{}}.",
                    sets.len()
                ),
            };
        }
        if let Some(bad) = sets.iter().flatten().find(|v| !REFUTE_UNIVERSE.contains(v)) {
            return Grade {
                correct: false,
                feedback: format!("Not quite: ${bad}$ is not in $\\{{1, 2, 3\\}}$, and all three sets must be subsets of it."),
            };
        }
        let env = refute_env(&sets[0], &sets[1], &sets[2]);
        let (Some(h), Some(k)) = (relation_on(hyp, &env), relation_on(con, &env)) else {
            return Grade {
                correct: false,
                feedback: "Not quite: the sets could not be checked.".to_string(),
            };
        };
        let side = |r: &RelEval| {
            format!(
                "${}$ is ${}$ and ${}$ is ${}$",
                to_tex(&r.4, Mode::Set),
                set_tex(&r.0),
                to_tex(&r.5, Mode::Set),
                set_tex(&r.1)
            )
        };
        if !h.2 {
            return Grade {
                correct: false,
                feedback: format!(
                    "Not quite: with these sets the hypothesis ${ht}$ is false ({}), but a counterexample needs the hypothesis to be true. {expl}",
                    side(&h)
                ),
            };
        }
        if k.2 {
            return Grade {
                correct: false,
                feedback: format!(
                    "Not quite: the hypothesis holds ({}), but the conclusion ${ct}$ holds as well ({}), so these sets do not refute the statement. {expl}",
                    side(&h),
                    side(&k)
                ),
            };
        }
        Grade {
            correct: true,
            feedback: format!(
                "Correct: the hypothesis holds ({}) while the conclusion fails ({}).",
                side(&h),
                side(&k)
            ),
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Three sets in the order A, B, C, e.g. {1}, {1, 2}, {}");
    }
    q
}

fn gen_refute_implication(seed: u64) -> Question {
    let mut rng = Rng::new(
        seed.wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(31),
    );
    let (hyp, con) = FALSE_IMPLICATIONS[rng.index(FALSE_IMPLICATIONS.len())];
    let all = counterexamples(hyp, con);
    match all.get(rng.index(all.len().max(1))) {
        Some(s) => refute_question(hyp, con, s.clone()),
        None => fallback_refute(),
    }
}

fn fallback_refute() -> Question {
    refute_question(
        "A & C = B & C",
        "A = B",
        [[1].into_iter().collect(), BTreeSet::new(), BTreeSet::new()],
    )
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::parse_set_relation;
    use dm_kit::practice::Answer;

    fn rel(text: &str) -> Verdict {
        let (l, r, rr) = parse_set_relation(text).expect("parses");
        check_relation(&l, r, &rr)
    }

    #[test]
    fn stated_facts_hold() {
        for (l, r) in TRUE_PAIRS {
            assert!(
                matches!(
                    check_relation(&ex(l), Rel::Equal, &ex(r)),
                    Verdict::Holds { .. }
                ),
                "{l} = {r}"
            );
        }
        for (l, r) in FALSE_PAIRS {
            assert!(
                matches!(
                    check_relation(&ex(l), Rel::Equal, &ex(r)),
                    Verdict::Fails { .. }
                ),
                "{l} = {r}"
            );
        }
        // Propositions of the section.
        assert!(matches!(
            rel("C - (A & B) = (C - A) | (C - B)"),
            Verdict::Holds { .. }
        ));
        assert!(matches!(
            rel("A & (B | C) = (A & B) | (A & C)"),
            Verdict::Holds { .. }
        ));
        assert!(matches!(rel("A | B = B | A"), Verdict::Holds { .. }));
        assert!(matches!(
            rel("(A - B) & (A & B) = ∅"),
            Verdict::Holds { .. }
        ));
        // The cancellation pitfall.
        let env = SetEnv::new(1..=3)
            .with('A', [1])
            .with('B', [])
            .with('C', [1]);
        assert_eq!(ev("A | C", &env), ev("B | C", &env));
        assert!(!ev("A", &env).is_subset(&ev("B", &env)));
        // A x B differs from B x A.
        let ab = product(&sv("{1, 2}"), &sv("{x, y, z}")).unwrap();
        let ba = product(&sv("{x, y, z}"), &sv("{1, 2}")).unwrap();
        assert_ne!(ab, ba);
        assert_eq!((ab.card(), ba.card()), (Some(6), Some(6)));
    }

    #[test]
    fn product_list_grader_wants_ordered_pairs() {
        let q = fallback_product_list();
        for ok in [
            "{(1, 3), (1, 4), (2, 3), (2, 4)}",
            "(2,4), (1,3), (2,3), (1,4)",
            "{(2, 4), (2, 3), (1, 4), (1, 3), (1, 3)}",
        ] {
            assert!(q.grade_text(ok).correct, "{ok}");
        }
        for bad in [
            "{1, 3, 1, 4, 2, 3, 2, 4}",
            "(1,3,1,4),(2,3,2,4)",
            "1 3 1 4 2 3 2 4",
            "{(1, 3), (1, 4), 2, 3, (2, 4)}",
            "{(1, 3), (1, 4), (2, 3), (2, 4}",
            "{(1, 3), (1, 4), (2, 3), (2, 4),}",
            "",
        ] {
            let g = q.grade_text(bad);
            assert!(!g.correct, "{bad}");
        }
        let g = q.grade_text("{1, 3, 1, 4, 2, 3, 2, 4}");
        assert!(g.feedback.contains("ordered pairs"), "{}", g.feedback);
        // negative entries and a wrong pair set are still told apart
        assert_eq!(pairs_in("{(−2, 3), (-4, 5)}"), Some(vec![(-2, 3), (-4, 5)]));
        assert_eq!(pairs_in("(5,2,5,5)"), None);
        assert!(!q.grade_text("{(3, 1)}").correct);
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let p = difference_of_intersection();
        assert!(
            p.check(&[
                "plan",
                "take-right",
                "take-left",
                "de-morgan",
                "reverse",
                "distribute",
                "left-done",
                "conclude"
            ])
            .solved
        );
        // The two inclusions may be proved in either order.
        assert!(
            p.check(&[
                "plan",
                "take-right",
                "reverse",
                "take-left",
                "de-morgan",
                "distribute",
                "left-done",
                "conclude"
            ])
            .solved
        );
        assert!(!p.check(&["plan", "take-left", "wrong-de-morgan"]).solved);
        assert!(!p.check(&["take-left", "plan"]).solved);
        let q = difference_meets_intersection();
        assert!(
            q.check(&[
                "assume",
                "from-intersection",
                "from-difference",
                "clash",
                "conclude"
            ])
            .solved
        );
        assert!(!q.check(&["assume", "a-and-not-a"]).solved);
        for pz in [p, q] {
            assert!((5..=9).contains(&pz.steps.len()));
            assert!(pz.distractors.len() >= 2);
        }
    }

    #[test]
    fn generators_are_consistent() {
        let fallbacks = [
            fallback_question().prompt,
            fallback_identity().prompt,
            fallback_product_list().prompt,
        ];
        for g in section().practice {
            let mut answers = BTreeSet::new();
            for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                assert!(!fallbacks.contains(&q.prompt), "{} {seed} fell back", g.id);
                for t in q.texts() {
                    assert_eq!(t.matches('$').count() % 2, 0, "{} {seed}: {t}", g.id);
                }
                assert!(!q.explanation.is_empty());
                match &q.kind {
                    QuestionKind::SetAnswer { answer } => {
                        assert!(!answer.is_empty());
                        let mut wrong = answer.clone();
                        wrong.insert(1000);
                        assert!(!q.grade(&Answer::Set(wrong)).correct);
                        let typed = format!(
                            "{{{}}}",
                            answer
                                .iter()
                                .rev()
                                .map(|x| x.to_string())
                                .collect::<Vec<_>>()
                                .join(" , ")
                        );
                        assert!(q.grade_text(&typed).correct, "{} {seed}", g.id);
                        answers.insert(format!("{answer:?}"));
                    }
                    QuestionKind::Numeric { answer } => {
                        assert!(q.grade_text(&answer.to_string()).correct);
                        assert!(!q.grade_text(&(answer + 1).to_string()).correct);
                        answers.insert(answer.to_string());
                    }
                    QuestionKind::MultipleChoice { options, correct } => {
                        assert_eq!(options.len(), 4, "{} {seed}", g.id);
                        let distinct: BTreeSet<_> = options.iter().collect();
                        assert_eq!(distinct.len(), 4, "{} {seed}", g.id);
                        for i in 0..options.len() {
                            assert_eq!(q.grade(&Answer::Choice(i)).correct, i == *correct);
                        }
                        answers.insert(q.explanation.clone());
                    }
                    QuestionKind::Custom { sample_answer, .. } => {
                        assert!(q.grade_text(sample_answer).correct, "{} {seed}", g.id);
                        let g1 = q.grade_text("{(0, 0)}");
                        assert!(!g1.correct && g1.feedback.starts_with("Not quite"));
                        assert!(!q.grade_text("").correct);
                        assert!(!q.grade_text("(1, 2, 3)").correct);
                        answers.insert(sample_answer.clone());
                    }
                    other => panic!("unexpected kind {other:?}"),
                }
            }
            assert!(answers.len() >= 6, "{}: only {}", g.id, answers.len());
        }
    }

    #[test]
    fn identity_generator_gives_both_verdicts() {
        let (mut holds, mut fails) = (0, 0);
        for seed in 0..200 {
            let q = gen_identity(seed);
            if q.explanation.starts_with("The identity holds") {
                holds += 1;
            } else {
                assert!(q.explanation.starts_with("The identity fails"));
                fails += 1;
            }
        }
        assert!(holds >= 40 && fails >= 40, "{holds} {fails}");
    }

    #[test]
    fn product_list_grading_is_exact() {
        let q = product_list_question(
            "p".to_string(),
            [(1, 3), (1, 4), (2, 3), (2, 4)].into_iter().collect(),
            "e".to_string(),
        );
        assert!(
            q.grade_text("{(2,4), (1,3), (1, 4), (2, 3), (1,3)}")
                .correct
        );
        // a flat list of numbers is not a set of ordered pairs
        assert!(!q.grade_text("1 3 1 4 2 3 2 4").correct);
        let g = q.grade_text("{(1, 3), (1, 4), (2, 3), (4, 2)}");
        assert!(!g.correct);
        assert!(g.feedback.contains("(2, 4)") && g.feedback.contains("(4, 2)"));
        assert!(!q.grade_text("{(1, 3), (1, 4), (2, 3)}").correct);
        assert_eq!(integers_in("(−2, 3) -4"), vec![-2, 3, -4]);
    }

    #[test]
    fn p1_puzzles_solve_and_reject_decoys() {
        let p = product_over_intersection();
        assert_eq!(p.steps.len(), 7);
        assert!(
            p.check(&[
                "plan",
                "write-pair",
                "split",
                "repeat",
                "recognise",
                "combine",
                "conclude"
            ])
            .solved
        );
        assert!(
            p.check(&[
                "write-pair",
                "split",
                "repeat",
                "recognise",
                "combine",
                "plan",
                "conclude"
            ])
            .solved
        );
        assert!(!p.check(&["plan", "write-pair", "swap-factors"]).solved);
        assert!(
            !p.check(&[
                "plan",
                "write-pair",
                "split",
                "repeat",
                "recognise",
                "union"
            ])
            .solved
        );
        let q = even_meets_odd();
        assert_eq!(q.steps.len(), 7);
        assert!(
            q.check(&["assume", "odd", "even", "equate", "solve", "clash", "conclude"])
                .solved
        );
        assert!(
            !q.check(&["assume", "even", "odd", "equate", "solve", "still-integer"])
                .solved
        );
        assert!(!q.check(&["assume", "even", "odd", "solve"]).solved);
        for pz in [p, q] {
            assert!(pz.distractors.len() >= 2);
        }
    }

    #[test]
    fn refutation_bank_is_all_refutable_and_graded_by_evaluation() {
        for (h, c) in FALSE_IMPLICATIONS {
            assert!(!counterexamples(h, c).is_empty(), "{h} => {c}");
        }
        let q = fallback_refute();
        // A = {1}, B = {}, C = {}: A & C = {} = B & C, but A != B
        assert!(q.grade_text("{1}, {}, {}").correct);
        assert!(q.grade_text("A = {1}, B = ∅, C = ∅").correct);
        // hypothesis false: A & C = {1} but B & C = {}
        let g = q.grade_text("{1}, {}, {1}");
        assert!(!g.correct && g.feedback.contains("hypothesis"));
        // conclusion true: A = B
        let g = q.grade_text("{1}, {1}, {1}");
        assert!(!g.correct && g.feedback.contains("conclusion"));
        for junk in [
            "",
            "{1}, {2}",
            "{1}, {2}, {3}, {1}",
            "{1, 5}, {}, {}",
            "{x}, {}, {}",
            "{1, {}, {}",
            "}}}{{{",
        ] {
            let g = q.grade_text(junk);
            assert!(
                !g.correct && g.feedback.starts_with("Not quite"),
                "{junk:?}"
            );
        }
    }

    #[test]
    fn indexed_generator_answers_match_the_engine() {
        use crate::engine::indexed::{contains, Kind};
        let (mut zero, mut nonzero) = (0, 0);
        for seed in 0..300 {
            let q = gen_indexed_membership(seed);
            let QuestionKind::Numeric { answer } = q.kind else {
                panic!()
            };
            // recompute from the prompt: the first braces hold the indices, the point follows "Is $"
            let open = q.prompt.find(r"\{").unwrap() + 2;
            let close = q.prompt.find(r"\}").unwrap();
            let ks = integers_in(&q.prompt[open..close]);
            let tail = &q.prompt[q.prompt.find("Is $").unwrap() + 4..];
            let x = integers_in(tail)[0];
            let union = q.prompt.contains(r"\bigcup");
            let want = if union {
                ks.iter()
                    .copied()
                    .find(|&k| contains(Kind::Multiples, 1, k, x))
            } else {
                ks.iter()
                    .copied()
                    .find(|&k| !contains(Kind::Multiples, 1, k, x))
            }
            .unwrap_or(0);
            assert_eq!(answer, want, "{}", q.prompt);
            if want == 0 {
                zero += 1;
            } else {
                nonzero += 1;
            }
        }
        assert!(zero >= 10 && nonzero >= 100, "{zero} {nonzero}");
    }

    #[test]
    fn section_is_valid() {
        assert!(
            section().problems().is_empty(),
            "{:?}",
            section().problems()
        );
        // every TeX of the lesson is balanced
    }
}
