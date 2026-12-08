//! Notes §3.3 Partitions (pp. 76-79).
//!
//! Conventions (from the notes): `Λ` is a collection of sets, pairwise disjoint when distinct
//! members never meet; a partition of `S` is a pairwise disjoint collection of subsets of `S` whose
//! union is `S` (Definition 3.3.0.2, p. 76). The notes are silent on the empty set as a block;
//! we call blocks nonempty ("standard, implicit in the notes") and the checker names an empty
//! block with its own message (decision C15). `Λ` is a set, so a block listed twice counts once
//! (C16). All prose is ours; the examples use other sets, and the proof of Proposition 3.3.0.4
//! (left as Exercise 3.3.1.1 in the notes) is our own.

use std::collections::BTreeSet;

use dm_kit::lesson::ResultKind;
use dm_kit::practice::{parse_int, Grade, Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, Rng, SectionBundle};

use crate::engine::{
    check_partition, classes, relation_from_partition, same_partition, zn_add, zn_mul, Partition,
    PartitionViolation,
};

pub const SECTION: &str = "3.3";
pub const LAB_RELATION_PARTITION: &str = "relation-partition";
pub const LAB_PARTITION_CHECKER: &str = "partition-checker";
pub const LAB_ZN_TABLES: &str = "zn-tables";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 3,
        chapter_title: "Equivalence Relations",
        title: "Partitions",
        pages: (76, 79),
        lesson: lesson(),
        labs: vec![
            LabInfo {
                id: LAB_RELATION_PARTITION,
                title: "Relation and partition",
                description: r"Edit a relation on a small set and see whether it is an equivalence relation: if so, its classes appear as coloured blocks, and if not, the failing property is shown with a witness. In the other direction, move elements between blocks and watch the induced relation and its number of pairs $\sum_{A \in \Lambda} |A|^2$.",
            },
            LabInfo {
                id: LAB_PARTITION_CHECKER,
                title: "Partition checker",
                description: r"Choose a set $S$ and type a collection $\Lambda$ of blocks. The checker tests the three conditions of the definition of a partition and names every violation: an empty block, a block that is not a subset of $S$ (with the element that sticks out), two blocks that overlap (with a shared element), and elements of $S$ that no block contains.",
            },
            LabInfo {
                id: LAB_ZN_TABLES,
                title: "Addition and multiplication tables",
                description: r"The addition and multiplication tables of $\mathbb{Z}_n$ for $n \le 12$, with representatives $0, \dots, n-1$. In the multiplication table the nonzero classes whose product is $[0]$ (zero divisors, an extra, not in the notes) are highlighted. Click a cell to see its computation.",
            },
        ],
        puzzles: vec![
            classes_partition(),
            partition_equivalence(),
            zn_addition_well_defined(),
        ],
        practice: vec![
            PracticeGen {
                id: "induced-partition",
                title: "The partition a relation induces",
                generate: gen_induced_partition,
            },
            PracticeGen {
                id: "induced-relation",
                title: "The relation a partition induces",
                generate: gen_induced_relation,
            },
            PracticeGen {
                id: "is-partition",
                title: "Is it a partition?",
                generate: gen_is_partition,
            },
            PracticeGen {
                id: "zn-arithmetic",
                title: "Arithmetic modulo n",
                generate: gen_zn_arithmetic,
            },
        ],
    }
}

fn lesson() -> Vec<Block> {
    vec![
        Block::paragraph(
            r"Cutting a set into groups so that every element lands in exactly one group is something we do all the time: sorting words by their first letter, integers by their remainder, students by their year. This section makes that precise and shows that it is the same thing as an equivalence relation seen from another side: every equivalence relation cuts its set into classes, and every way of cutting a set into groups defines an equivalence relation.",
        )
        .cite(Cite::section(SECTION, 76)),
        Block::heading("Classes cut up the integers"),
        Block::example(
            Some("The five classes modulo 5"),
            r"Work modulo $5$. The classes are $[0], [1], [2], [3], [4]$, and two of them never overlap unless they are the same class: if $i \ne j$ are in $\{0, \dots, 4\}$ then $0 < |i - j| < 5$, so $5 \nmid (i - j)$ and no integer lies in both $[i]$ and $[j]$. Together they use up every integer, because each $a \in \mathbb{Z}$ is $5q + r$ with $0 \le r \le 4$ and so lies in $[r]$. In symbols: $[i] \cap [j] = \varnothing$ unless $[i] = [j]$, and $\bigcup_{i=0}^{4} [i] = \mathbb{Z}$. The notes make the same observation for the twelve classes modulo $12$, and these two properties are what the next definition records.",
        )
        .cite(Cite::item(SECTION, "Example 3.3.0.1", 76)),
        Block::heading("Partitions"),
        Block::definition(
            "Pairwise disjoint; partition",
            r"Let $\Lambda$ be a collection of sets. Call its members pairwise disjoint when two different members never share an element. $\Lambda$ is a partition of a set $S$ when every member is a subset of $S$, distinct members never share an element, and every element of $S$ lies in some member (so $\bigcup_{A \in \Lambda} A = S$). (The notes word disjointness for every distinct pair $A, B \in \Lambda$ as: $A \cap B \ne \varnothing$ if and only if $A = B$.)",
        )
        .cite(Cite::item(SECTION, "Definition 3.3.0.2", 76)),
        Block::paragraph(
            r"Unpacking the “if and only if” in the parenthetical form above: for distinct $A$ and $B$ the statement $A = B$ is false, so the equivalence says that $A \cap B \ne \varnothing$ is false too, that is, $A \cap B = \varnothing$. A collection $\Lambda$ of sets is therefore a partition of $S$ exactly when three things hold: (i) every member of $\Lambda$ is a subset of $S$; (ii) any two different members share no element; (iii) every element of $S$ lies in some member. The members of $\Lambda$ are called blocks. Both the blocks and the collection may each be finite or infinite: modulo $n$ there are finitely many classes, each of them infinite, while equality on $\mathbb{Z}$ has infinitely many classes, each with one element.",
        )
        .cite(Cite::item(SECTION, "Definition 3.3.0.2", 76)),
        Block::remark(
            r"Blocks are nonempty. The definition as printed does not say this in so many words, but every partition in the notes has nonempty blocks, and the standard meaning of “partition” requires it, so we use it too. In this app the partition checker reports an empty block with its own message, “a block is empty”, and no graded question depends on whether $\varnothing$ may be a block.",
        )
        .cite(Cite::item(SECTION, "Definition 3.3.0.2", 76)),
        Block::remark(
            r"$\Lambda$ is a set, so a block that is written down twice is still one block, not two overlapping blocks. Pairwise disjointness is only demanded of distinct members: $A \cap A = A$ is no violation.",
        )
        .cite(Cite::item(SECTION, "Definition 3.3.0.2", 76)),
        Block::paragraph(
            r"A few small cases for $S = \{1, 2, 3, 4\}$. The collection $\{\{1, 2\}, \{3, 4\}\}$ is a partition. The collection $\{\{1, 2\}, \{3\}\}$ is not: the element $4$ lies in no block, so the union is only $\{1, 2, 3\}$. The collection $\{\{1, 2\}, \{2, 3\}, \{4\}\}$ is not: the distinct blocks $\{1, 2\}$ and $\{2, 3\}$ share the element $2$. And $\{\{1, 2\}, \{3, 4, 5\}\}$ is not: the block $\{3, 4, 5\}$ is not a subset of $S$ because of $5$.",
        ),
        Block::heading("Every equivalence relation gives a partition"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"An equivalence relation $\sim$ on a set $S$ induces a partition of $S$.",
            Some(
                r"Let $\Lambda := \{[a] : a \in S\}$ be the set of all classes, where $[a] = \{x \in S : x \sim a\}$. We show that $\Lambda$ is a partition of $S$. Union: each $[a]$ is a subset of $S$ by definition, so $\bigcup_{[a] \in \Lambda} [a] \subseteq S$. Conversely let $x \in S$. Since $\sim$ is reflexive, $x \sim x$, which says $x \in [x]$; so $x$ lies in the union and $S \subseteq \bigcup_{[a] \in \Lambda} [a]$. Thus the union is $S$. Disjointness: let $[a], [b] \in \Lambda$ with $[a] \cap [b] \ne \varnothing$, and pick $c$ in both, so $c \sim a$ and $c \sim b$. Take any $x \in [a]$, so $x \sim a$. Symmetry turns $c \sim a$ into $a \sim c$; then $x \sim a$ and $a \sim c$ give $x \sim c$ by transitivity, and $x \sim c$ with $c \sim b$ give $x \sim b$. So $x \in [b]$, which shows $[a] \subseteq [b]$. Swapping the roles of $a$ and $b$ gives $[b] \subseteq [a]$. So $[a] = [b]$ whenever two classes meet, and $\Lambda$ is pairwise disjoint.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 3.3.0.3", 76)),
        Block::paragraph(
            r"Where each property of $\sim$ is used: reflexivity is what makes the classes cover $S$; symmetry and transitivity are what make two classes that meet coincide. Antisymmetry plays no role in the proof; a partial order such as $\le$ is usually not symmetric, so the disjointness step breaks down, and that is why a partial order does not cut its set into blocks. Assemble the argument yourself; the prompt asks for the union first and the disjointness afterwards.",
        ),
        Block::puzzle("classes-partition"),
        Block::heading("Every partition gives an equivalence relation"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $\Lambda$ be a partition of a set $S$. Define $x \sim y$ to mean that there is $A \in \Lambda$ with $x, y \in A$, for $x, y \in S$. Then $\sim$ is an equivalence relation on $S$.",
            Some(
                r"(The notes leave this proof as an exercise; the argument below is ours.) Reflexive: let $x \in S$. Since $\bigcup_{A \in \Lambda} A = S$, some $A \in \Lambda$ contains $x$; then $x, x \in A$, so $x \sim x$. Symmetric: if $x \sim y$ there is $A \in \Lambda$ with $x, y \in A$, and “$x, y \in A$” says the same as “$y, x \in A$”, so $y \sim x$. Transitive: let $x \sim y$ and $y \sim z$, say $x, y \in A$ and $y, z \in B$ with $A, B \in \Lambda$. Then $y \in A \cap B$, so $A \cap B \ne \varnothing$. Because $\Lambda$ is pairwise disjoint, $A \cap B \ne \varnothing$ forces $A = B$. Hence $x$ and $z$ both lie in $A$, and $x \sim z$. So $\sim$ is reflexive, symmetric and transitive.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 3.3.0.4", 77)),
        Block::paragraph(
            r"This time the three conditions of a partition get used as follows: “union is $S$” gives reflexivity, and “pairwise disjoint” gives transitivity. (The condition that blocks lie inside $S$ makes $\sim$ a relation on $S$.) The prompt below fixes the order reflexive, symmetric, transitive.",
        ),
        Block::puzzle("partition-equivalence"),
        Block::heading("Both directions on small sets"),
        Block::example(
            Some("From a list of pairs to blocks, and back"),
            r"Let $S = \{p, q, r, s, t\}$ and let $\sim$ be given by the listed pairs $p \sim p$, $q \sim q$, $r \sim r$, $s \sim s$, $t \sim t$, $p \sim s$, $s \sim p$, $q \sim t$, $t \sim q$. Two elements share a block exactly when they are related, so the induced partition is $\Lambda = \{\{p, s\}, \{q, t\}, \{r\}\}$. In the other direction, take $S = \{1, 2, 3, 4, 5, 6\}$ and $\Lambda = \{\{1, 4\}, \{2, 5, 6\}, \{3\}\}$. The induced relation relates $x$ and $y$ whenever they lie in a common block. A block with $m$ elements contributes $m \cdot m$ ordered pairs $(x, y)$, counting the pairs $(x, x)$, so the relation has $2^2 + 3^2 + 1^2 = 14$ pairs. In general the induced relation has $\sum_{A \in \Lambda} |A|^2$ pairs; for the five-element example this is $2^2 + 2^2 + 1^2 = 9$, matching the nine pairs listed.",
        )
        .cite(Cite::item(SECTION, "Example 3.3.0.5", 77)),
        Block::lab(LAB_RELATION_PARTITION),
        Block::lab(LAB_PARTITION_CHECKER),
        Block::heading("Congruence classes"),
        Block::paragraph(
            r"For an integer $n > 0$, congruence modulo $n$ is an equivalence relation, so by Proposition 3.3.0.3 its classes, called congruence classes, partition $\mathbb{Z}$. The set $\mathbb{Z}_n$ of these classes is a partition of $\mathbb{Z}$ with exactly $n$ blocks, $[0]_n, \dots, [n-1]_n$.",
        )
        .cite(Cite::section(SECTION, 77)),
        Block::pitfall(
            r"A list of classes is a collection of sets, and equal classes count once. Modulo $4$ the classes $[9], [-3], [6], [-2], [4], [13]$ are, in order, $[1], [1], [2], [2], [0], [1]$, so the collection is just $\{[0], [1], [2]\}$. It is not a partition of $\mathbb{Z}$: the integer $3$ is in none of these classes, so the union is not all of $\mathbb{Z}$.",
        ),
        Block::heading("Arithmetic on classes"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $[a], [b] \in \mathbb{Z}_n$. Then the addition of classes defined by $[a] + [b] := [a + b]$ is well-defined.",
            Some(
                r"Well-defined means that the answer does not depend on which representatives we use: we must show that $[a] = [a']$ and $[b] = [b']$ imply $[a + b] = [a' + b']$. Assume $[a] = [a']$ and $[b] = [b']$. Then $a \equiv a' \mod n$ and $b \equiv b' \mod n$, so there are integers $k, \ell$ with $a - a' = nk$ and $b - b' = n\ell$. Adding, $(a + b) - (a' + b') = nk + n\ell = n(k + \ell)$, and $k + \ell$ is an integer. So $a + b \equiv a' + b' \mod n$, which says $[a + b] = [a' + b']$.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 3.3.0.6", 77)),
        Block::puzzle("zn-addition-well-defined"),
        Block::paragraph(
            r"Multiplication of classes, $[a] \cdot [b] := [a \cdot b]$, is handled by the same method (fix representatives, write the differences as multiples of $n$, and show the products differ by a multiple of $n$); you can try it as a challenge. For example modulo $7$: $[3] + [5] = [8] = [1]$, and replacing $3$ by $10$ and $5$ by $-2$ gives $[10 + (-2)] = [8] = [1]$ again.",
        )
        .cite(Cite::section(SECTION, 78)),
        Block::lab(LAB_ZN_TABLES),
        Block::heading("Common mistakes"),
        Block::pitfall(
            r"Having the blocks disjoint is not enough: they must also cover $S$. And covering is not enough: they must not overlap. A collection can fail either way, or have a block that sticks out of $S$.",
        )
        .cite(Cite::item(SECTION, "Definition 3.3.0.2", 76)),
        Block::pitfall(
            r"A partial order does not give a partition: antisymmetry does not do the work that symmetry does in Proposition 3.3.0.3. On $\{1, 2\}$ the order $\le$ gives the sets $\{x : x \le 1\} = \{1\}$ and $\{x : x \le 2\} = \{1, 2\}$, which overlap without being equal, so they do not cut the set into blocks.",
        ),
        Block::heading("Practice"),
        Block::practice("induced-partition"),
        Block::practice("induced-relation"),
        Block::practice("is-partition"),
        Block::practice("zn-arithmetic"),
    ]
}

// ---------------------------------------------------------------- puzzles

fn classes_partition() -> Puzzle {
    Puzzle {
        id: "classes-partition",
        title: "The classes form a partition",
        claim: r"An equivalence relation $\sim$ on a set $S$ induces a partition of $S$, namely $\Lambda = \{[a] : a \in S\}$. (Prove that the union of $\Lambda$ is $S$ first, then that $\Lambda$ is pairwise disjoint.)",
        cite: Some(Cite::item(SECTION, "Proposition 3.3.0.3", 76)),
        steps: vec![
            Step {
                id: "define",
                text: r"Let $\sim$ be an equivalence relation on $S$ and put $\Lambda := \{[a] : a \in S\}$. We must show $\bigcup_{[a] \in \Lambda} [a] = S$ and that $\Lambda$ is pairwise disjoint.",
                after: &[],
            },
            Step {
                id: "union-subset",
                text: r"Each class $[a]$ is a subset of $S$ by definition, so $\bigcup_{[a] \in \Lambda} [a] \subseteq S$.",
                after: &["define"],
            },
            Step {
                id: "union-superset",
                text: r"Let $x \in S$. Since $\sim$ is reflexive, $x \sim x$, so $x \in [x]$ and $x$ is in the union. Hence $S \subseteq \bigcup_{[a] \in \Lambda} [a]$, and the union equals $S$.",
                after: &["define"],
            },
            Step {
                id: "assume-meet",
                text: r"Disjointness: suppose $[a] \cap [b] \ne \varnothing$. Pick $c$ with $c \in [a]$ and $c \in [b]$, that is, $c \sim a$ and $c \sim b$.",
                after: &["union-subset", "union-superset"],
            },
            Step {
                id: "a-in-b",
                text: r"Let $x \in [a]$, so $x \sim a$. Symmetry turns $c \sim a$ into $a \sim c$; transitivity gives $x \sim c$, and then, with $c \sim b$, $x \sim b$. So $x \in [b]$, and $[a] \subseteq [b]$.",
                after: &["assume-meet"],
            },
            Step {
                id: "b-in-a",
                text: r"Swapping the roles of $a$ and $b$ in the same argument gives $[b] \subseteq [a]$.",
                after: &["a-in-b"],
            },
            Step {
                id: "conclude",
                text: r"So $[a] = [b]$ whenever $[a] \cap [b] \ne \varnothing$: $\Lambda$ is pairwise disjoint. Together with the union being $S$, $\Lambda$ is a partition of $S$ (Definition 3.3.0.2).",
                after: &["b-in-a"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "antisymmetry",
                text: r"Since $c \sim a$ and $c \sim b$, antisymmetry gives $a = b$, so $[a] = [b]$.",
                why: r"An equivalence relation need not be antisymmetric. Modulo $5$ we have $3 \equiv 8$ and $8 \equiv 3$ but $3 \ne 8$. The classes agree, the elements do not, and the proof must show the classes agree using symmetry and transitivity.",
            },
            Distractor {
                id: "union-pick",
                text: r"Suppose $[a] \cap [b] \ne \varnothing$ and pick $c \in [a] \cup [b]$, so $c \sim a$ or $c \sim b$.",
                why: r"An element of the union lies in at least one of the two classes, not necessarily both, so it gives only one of $c \sim a$, $c \sim b$. The hypothesis $[a] \cap [b] \ne \varnothing$ provides an element of the intersection, which lies in both.",
            },
        ],
    }
}

fn partition_equivalence() -> Puzzle {
    Puzzle {
        id: "partition-equivalence",
        title: "A partition gives an equivalence relation",
        claim: r"Let $\Lambda$ be a partition of $S$ and, for $x, y \in S$, let $x \sim y$ mean that $x, y \in A$ for some $A \in \Lambda$. Then $\sim$ is an equivalence relation. (Prove the properties in the order reflexive, symmetric, transitive.)",
        cite: Some(Cite::item(SECTION, "Proposition 3.3.0.4", 77)),
        steps: vec![
            Step {
                id: "reflexive",
                text: r"Reflexive: let $x \in S$. Since $S = \bigcup_{A \in \Lambda} A$, there is $A \in \Lambda$ with $x \in A$. Then $x, x \in A$, so $x \sim x$.",
                after: &[],
            },
            Step {
                id: "symmetric",
                text: r"Symmetric: if $x \sim y$ there is $A \in \Lambda$ with $x, y \in A$. The statement “$x, y \in A$” is the same as “$y, x \in A$”, so $y \sim x$.",
                after: &["reflexive"],
            },
            Step {
                id: "assume",
                text: r"Transitive: let $x \sim y$ and $y \sim z$. So $x, y \in A$ and $y, z \in B$ for some $A, B \in \Lambda$.",
                after: &["symmetric"],
            },
            Step {
                id: "common",
                text: r"Then $y \in A \cap B$, so $A \cap B \ne \varnothing$.",
                after: &["assume"],
            },
            Step {
                id: "disjoint",
                text: r"Since $\Lambda$ is pairwise disjoint, $A \cap B \ne \varnothing$ implies $A = B$.",
                after: &["common"],
            },
            Step {
                id: "same-block",
                text: r"Hence $x$ and $z$ both belong to $A$, so $x \sim z$.",
                after: &["disjoint"],
            },
            Step {
                id: "conclude",
                text: r"The relation $\sim$ is reflexive, symmetric and transitive, so it is an equivalence relation on $S$ (Definition 3.2.0.1).",
                after: &["same-block"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "assumes-transitive",
                text: r"Since $x \sim y$ and $y \sim z$, we get $x \sim z$ by transitivity.",
                why: r"Transitivity of $\sim$ is the statement being proved, so it cannot be used. The pair $x, y$ may lie in one block and $y, z$ in another; the disjointness of $\Lambda$ is what puts $x, z$ together.",
            },
            Distractor {
                id: "blocks-disjoint",
                text: r"The blocks of a partition are disjoint, so $A \cap B = \varnothing$.",
                why: r"Only distinct blocks are disjoint, and here $y$ lies in both $A$ and $B$, so $A \cap B \ne \varnothing$. Disjointness then forces $A$ and $B$ to be the same block rather than giving an empty intersection.",
            },
        ],
    }
}

fn zn_addition_well_defined() -> Puzzle {
    Puzzle {
        id: "zn-addition-well-defined",
        title: "Addition of classes is well-defined",
        claim: r"Let $n > 0$. If $[a] = [a']$ and $[b] = [b']$ in $\mathbb{Z}_n$, then $[a + b] = [a' + b']$, so the rule $[a] + [b] := [a + b]$ gives the same class whichever representatives are used.",
        cite: Some(Cite::item(SECTION, "Proposition 3.3.0.6", 77)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Assume $[a] = [a']$ and $[b] = [b']$ in $\mathbb{Z}_n$. We must show $[a + b] = [a' + b']$: the sum may not depend on the representatives chosen.",
                after: &[],
            },
            Step {
                id: "congruent",
                text: r"Two classes are equal exactly when their representatives are congruent (Proposition 3.2.0.7), so $a \equiv a' \mod n$ and $b \equiv b' \mod n$.",
                after: &["assume"],
            },
            Step {
                id: "multiples",
                text: r"By the definition of congruence there are integers $k$ and $\ell$ with $a - a' = nk$ and $b - b' = n\ell$.",
                after: &["congruent"],
            },
            Step {
                id: "add",
                text: r"Adding the two equations, $(a + b) - (a' + b') = (a - a') + (b - b') = nk + n\ell = n(k + \ell)$.",
                after: &["multiples"],
            },
            Step {
                id: "integer",
                text: r"Since $k + \ell$ is an integer, $n$ divides $(a + b) - (a' + b')$, that is, $a + b \equiv a' + b' \mod n$.",
                after: &["add"],
            },
            Step {
                id: "conclude",
                text: r"Using Proposition 3.2.0.7 once more, congruent representatives give equal classes: $[a + b] = [a' + b']$.",
                after: &["integer"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "equal-representatives",
                text: r"Since $[a] = [a']$ and $[b] = [b']$, we have $a = a'$ and $b = b'$, so $a + b = a' + b'$ and the two sums are trivially equal.",
                why: r"Equal classes do not mean equal representatives. Modulo $5$ we have $[2] = [7]$ although $2 \ne 7$. The whole point of well-definedness is that different representatives may be used, so the proof may only use that they are congruent.",
            },
            Distractor {
                id: "one-example",
                text: r"Modulo $7$, take $a = 3$, $b = 5$ and $a' = 10$, $b' = -2$: both sums are congruent to $1$, so the addition is well-defined.",
                why: r"One numerical check shows that the rule works for those representatives only. Well-definedness is a claim about every choice of representatives, so it needs an argument that does not depend on particular numbers.",
            },
        ],
    }
}

// ---------------------------------------------------------------- helpers

fn letter(i: usize) -> char {
    char::from(b'a' + u8::try_from(i.min(25)).unwrap_or(25))
}

/// `\{a, c\}` for the sorted block.
fn block_tex(b: &[usize]) -> String {
    let items: Vec<String> = b.iter().map(|&x| letter(x).to_string()).collect();
    format!(r"\{{{}\}}", items.join(", "))
}

/// `\{\{a, c\}, \{b\}\}`.
fn blocks_tex(blocks: &[Vec<usize>]) -> String {
    let items: Vec<String> = blocks.iter().map(|b| block_tex(b)).collect();
    format!(r"\{{{}\}}", items.join(", "))
}

fn s_tex(n: usize) -> String {
    block_tex(&(0..n).collect::<Vec<_>>())
}

fn unreadable(hint: &str) -> Grade {
    Grade {
        correct: false,
        feedback: format!("Could not read your answer. {hint}"),
    }
}

fn to_partition(n: usize, blocks: &[Vec<usize>]) -> Partition {
    check_partition(n, blocks).expect("blocks are built as a partition of S")
}

/// A random partition of `{0, …, n−1}` with `n` in `4..=7` and between 2 and `min(4, n−1)`
/// nonempty blocks (so some block has two elements and at least two blocks exist).
fn random_partition(rng: &mut Rng) -> (usize, Partition) {
    let n = usize::try_from(rng.range(4, 7)).unwrap_or(5);
    let k = usize::try_from(rng.range(2, n.saturating_sub(1).min(4) as i64)).unwrap_or(2);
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
    (n, to_partition(n, &blocks))
}

// ---------------------------------------------------------------- G3.1

/// Parses `{a, c}, {b, d}` (optionally wrapped in one more pair of braces) into blocks of letters
/// `a`.. as indices. Anything that is not a list of brace groups of single letters is unreadable.
fn parse_blocks(text: &str) -> Result<Vec<Vec<usize>>, String> {
    let bad = || "Write the blocks in braces, for example {a, c}, {b}.".to_string();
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
                    let mut cs = tok.chars();
                    match (cs.next(), cs.next()) {
                        (Some(l), None) if l.is_ascii_alphabetic() => {
                            block.push(usize::from(l.to_ascii_lowercase() as u8 - b'a'))
                        }
                        _ => return Err(bad()),
                    }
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

/// What is wrong with the student's blocks for the induced partition `truth` on `n` elements, or
/// `None` when they are the same set of sets.
fn blocks_mismatch(n: usize, truth: &Partition, student: &[Vec<usize>]) -> Option<String> {
    if same_partition(truth.blocks(), student) {
        return None;
    }
    let mut norm: Vec<Vec<usize>> = student
        .iter()
        .map(|b| {
            let mut b = b.clone();
            b.sort_unstable();
            b.dedup();
            b
        })
        .collect();
    norm.sort();
    norm.dedup();
    if let Some(&e) = norm.iter().flatten().find(|&&e| e >= n) {
        return Some(format!(
            "${}$ is not an element of $S$; the elements are ${}$.",
            letter(e),
            (0..n)
                .map(|i| letter(i).to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if norm.iter().any(|b| b.is_empty()) {
        return Some(
            "You wrote an empty block; every class [x] contains x, so ∅ is not one of the classes."
                .to_string(),
        );
    }
    for x in 0..n {
        let holding: Vec<&Vec<usize>> = norm.iter().filter(|b| b.contains(&x)).collect();
        if holding.len() > 1 {
            return Some(format!(
                "${}$ appears in more than one of your blocks; related elements share one block and different blocks share nothing.",
                letter(x)
            ));
        }
        if holding.is_empty() {
            return Some(format!(
                "${}$ is missing from your answer: every element lies in some block (it is at least related to itself).",
                letter(x)
            ));
        }
    }
    for x in 0..n {
        let mine: Vec<usize> = norm
            .iter()
            .find(|b| b.contains(&x))
            .cloned()
            .unwrap_or_default();
        if let Some(right) = truth.block_of(x) {
            if right != mine.as_slice() {
                return Some(format!(
                    "Check ${}$: the elements related to ${}$ are exactly ${}$, so that is its block, but you put it in ${}$.",
                    letter(x),
                    letter(x),
                    block_tex(right),
                    block_tex(&mine)
                ));
            }
        }
    }
    Some("The blocks are not the classes of the relation.".to_string())
}

fn gen_induced_partition(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let (n, p) = random_partition(&mut rng);
    let rel = relation_from_partition(n, &p);
    let mut pairs = rel.pairs();
    rng.shuffle(&mut pairs);
    let list = pairs
        .iter()
        .map(|&(x, y)| format!("{} \\sim {}", letter(x), letter(y)))
        .collect::<Vec<_>>()
        .join(", ");
    // The expected answer is read off the relation by the engine (Proposition 3.3.0.3).
    let truth = classes(&rel).expect("a relation built from a partition is an equivalence");
    let sample = truth
        .blocks()
        .iter()
        .map(|b| {
            format!(
                "{{{}}}",
                b.iter()
                    .map(|&x| letter(x).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let explanation = format!(
        r"Two elements share a block exactly when they are related. Reading off the relation, the classes are ${}$.",
        blocks_tex(truth.blocks())
    );
    let ok_text = explanation.clone();
    let prompt = format!(
        r"Let $S = {}$ and let $\sim$ be the equivalence relation whose related pairs (all of them) are ${}$. Which partition of $S$ does $\sim$ induce? Type the blocks in braces, for example {{a, c}}, {{b}}.",
        s_tex(n),
        list
    );
    let mut q = Question::custom(prompt, sample, explanation, move |text| {
        let blocks = match parse_blocks(text) {
            Ok(b) => b,
            Err(hint) => return unreadable(&hint),
        };
        match blocks_mismatch(n, &truth, &blocks) {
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
        *format_hint = Some("Blocks in braces, e.g. {a, c}, {b}.");
    }
    q
}

// ---------------------------------------------------------------- G3.2

fn parse_yes_no(tok: &str) -> Option<bool> {
    match tok.to_ascii_lowercase().as_str() {
        "yes" | "y" | "true" | "t" => Some(true),
        "no" | "n" | "false" | "f" => Some(false),
        _ => None,
    }
}

/// Four yes/no answers then a count, separated by commas, semicolons or spaces.
fn parse_g32(text: &str) -> Result<([bool; 4], i64), String> {
    let hint = || {
        "Type four answers yes or no and then the number of pairs, for example: yes, no, no, yes, 14.".to_string()
    };
    let toks: Vec<&str> = text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect();
    if toks.len() != 5 {
        return Err(hint());
    }
    let mut yn = [false; 4];
    for (slot, tok) in yn.iter_mut().zip(&toks) {
        *slot = parse_yes_no(tok).ok_or_else(hint)?;
    }
    let count = dm_kit::practice::parse_int(toks[4]).map_err(|_| hint())?;
    Ok((yn, count))
}

fn gen_induced_relation(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let (n, p) = random_partition(&mut rng);
    let rel = relation_from_partition(n, &p);
    let mut related = Vec::new();
    let mut unrelated = Vec::new();
    for x in 0..n {
        for y in 0..n {
            if x != y {
                if rel.contains(x, y) {
                    related.push((x, y));
                } else {
                    unrelated.push((x, y));
                }
            }
        }
    }
    rng.shuffle(&mut related);
    rng.shuffle(&mut unrelated);
    let mut asked: Vec<(usize, usize)> = related
        .iter()
        .take(2)
        .chain(unrelated.iter().take(2))
        .copied()
        .collect();
    rng.shuffle(&mut asked);
    // Display the blocks in a shuffled order and element order.
    let mut shown: Vec<Vec<usize>> = p.blocks().to_vec();
    for b in &mut shown {
        rng.shuffle(b);
    }
    rng.shuffle(&mut shown);
    let shown_tex = format!(
        r"\{{{}\}}",
        shown
            .iter()
            .map(|b| {
                format!(
                    r"\{{{}\}}",
                    b.iter()
                        .map(|&x| letter(x).to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    let truth: Vec<bool> = asked.iter().map(|&(x, y)| rel.contains(x, y)).collect();
    let count = rel.len() as i64;
    let sizes: Vec<usize> = p.blocks().iter().map(Vec::len).collect();
    let sum_tex = sizes
        .iter()
        .map(|m| format!("{m}^2"))
        .collect::<Vec<_>>()
        .join(" + ");
    let answer_word = |b: bool| if b { "yes" } else { "no" };
    let item_explanations: Vec<String> = asked
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let bx = p.block_of(x).map(block_tex).unwrap_or_default();
            if rel.contains(x, y) {
                format!(
                    "({}) ${} \\sim {}$: yes, both lie in the block ${}$.",
                    i + 1,
                    letter(x),
                    letter(y),
                    bx
                )
            } else {
                let by = p.block_of(y).map(block_tex).unwrap_or_default();
                format!(
                    "({}) ${} \\sim {}$: no, ${}$ is in ${}$ and ${}$ is in ${}$, different blocks.",
                    i + 1,
                    letter(x),
                    letter(y),
                    letter(x),
                    bx,
                    letter(y),
                    by
                )
            }
        })
        .collect();
    let count_expl = format!(
        "Pairs: a block with $m$ elements gives $m^2$ ordered pairs, so there are ${sum_tex} = {count}$ pairs."
    );
    let explanation = format!("{} {count_expl}", item_explanations.join(" "));
    let sample = format!(
        "{}, {count}",
        truth
            .iter()
            .map(|&b| answer_word(b))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let questions = asked
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| format!("({}) ${} \\sim {}$", i + 1, letter(x), letter(y)))
        .collect::<Vec<_>>()
        .join(", ");
    let prompt = format!(
        r"Let $S = {}$ and let $\Lambda = {}$, a partition of $S$. Let $\sim$ be the relation it induces: $x \sim y$ exactly when some block of $\Lambda$ contains both $x$ and $y$. Is it true that {}? Then: how many ordered pairs $(x, y) \in S \times S$ satisfy $x \sim y$ (pairs $(x, x)$ included)? Answer with four times yes or no, then the number.",
        s_tex(n),
        shown_tex,
        questions
    );
    let expl_for_grader = explanation.clone();
    let asked_for_grader = asked.clone();
    let mut q = Question::custom(prompt, sample, explanation, move |text| {
        let (yn, c) = match parse_g32(text) {
            Ok(v) => v,
            Err(h) => return unreadable(&h),
        };
        let mut notes = Vec::new();
        for i in 0..4 {
            if yn[i] != truth[i] {
                let (x, y) = asked_for_grader[i];
                notes.push(format!(
                    "({}) ${} \\sim {}$ is {}, not {}.",
                    i + 1,
                    letter(x),
                    letter(y),
                    answer_word(truth[i]),
                    answer_word(yn[i])
                ));
            }
        }
        if c != count {
            notes.push(format!(
                "The number of pairs is not {c}: add up $m^2$ over the blocks, ${sum_tex} = {count}$."
            ));
        }
        if notes.is_empty() {
            Grade {
                correct: true,
                feedback: format!("Correct. {expl_for_grader}"),
            }
        } else {
            Grade {
                correct: false,
                feedback: format!("Not quite. {} {expl_for_grader}", notes.join(" ")),
            }
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Four times yes or no, then the number, e.g. yes, no, no, yes, 14.");
    }
    q
}

// ---------------------------------------------------------------- G3.3

/// The three conditions of Definition 3.3.0.2 that a collection can fail, worded precisely, and the
/// option "none fails".
const G33_OPTIONS: [&str; 4] = [
    "Some block contains an element that is not in $S$.",
    "Two different blocks have an element in common.",
    "Some element of $S$ lies in none of the blocks.",
    "None of these happens: $\\Lambda$ is a partition of $S$.",
];

/// The option indices (0..=2) that `check_partition` reports as violated; `None` if it reports an
/// empty block (never generated).
fn violation_kinds(n: usize, blocks: &[Vec<usize>]) -> Option<BTreeSet<usize>> {
    let mut kinds = BTreeSet::new();
    if let Err(vs) = check_partition(n, blocks) {
        for v in vs {
            match v {
                PartitionViolation::EmptyBlock { .. } => return None,
                PartitionViolation::NotSubset { .. } => kinds.insert(0),
                PartitionViolation::Overlap { .. } => kinds.insert(1),
                PartitionViolation::Missing { .. } => kinds.insert(2),
            };
        }
    }
    Some(kinds)
}

/// `(n, blocks)`: a collection of nonempty distinct blocks on `{0..n-1}` plus at most one planted
/// defect (an element outside `S` is an index `>= n`). Guards: the engine must report exactly the
/// planted kind and no empty block, otherwise the valid partition is used instead.
fn g33_parts(seed: u64) -> (usize, Vec<Vec<usize>>) {
    let mut rng = Rng::new(seed.wrapping_add(5000));
    let (n, p) = random_partition(&mut rng);
    let base: Vec<Vec<usize>> = p.blocks().to_vec();
    let mut blocks = base.clone();
    let k = blocks.len();
    let planted: Option<usize> = match rng.range(0, 3) {
        0 => None,
        d => Some(usize::try_from(d - 1).unwrap_or(0)),
    };
    match planted {
        None => {}
        Some(0) => {
            // An element outside S (the letter after the last element of S) joins some block.
            let i = rng.index(k);
            blocks[i].push(n);
        }
        Some(1) => {
            // Overlap: copy an element of one block into a different block.
            let i = rng.index(k);
            let j = (i + 1 + rng.index(k - 1)) % k;
            if let Some(&e) = rng.pick(&base[i]) {
                blocks[j].push(e);
            }
        }
        Some(_) => {
            // Missing: take an element out of a block that keeps at least one other element.
            let big: Vec<usize> = (0..k).filter(|&i| base[i].len() >= 2).collect();
            if let Some(&i) = rng.pick(&big) {
                let at = rng.index(blocks[i].len());
                blocks[i].remove(at);
            }
        }
    }
    for b in &mut blocks {
        b.sort_unstable();
        b.dedup();
    }
    let expected: BTreeSet<usize> = planted.into_iter().collect();
    let distinct = blocks
        .iter()
        .enumerate()
        .all(|(i, b)| !b.is_empty() && !blocks[..i].contains(b));
    if distinct && violation_kinds(n, &blocks) == Some(expected) {
        (n, blocks)
    } else {
        (n, base)
    }
}

fn gen_is_partition(seed: u64) -> Question {
    let (n, blocks) = g33_parts(seed);
    let kinds = violation_kinds(n, &blocks).unwrap_or_default();
    let correct: BTreeSet<usize> = if kinds.is_empty() {
        BTreeSet::from([3])
    } else {
        kinds
    };
    // Shuffle only the display.
    let mut rng = Rng::new(seed.wrapping_add(6000));
    let mut shown = blocks.clone();
    for b in &mut shown {
        rng.shuffle(b);
    }
    rng.shuffle(&mut shown);
    let shown_tex = format!(
        r"\{{{}\}}",
        shown
            .iter()
            .map(|b| {
                format!(
                    r"\{{{}\}}",
                    b.iter()
                        .map(|&x| letter(x).to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    let witnesses: Vec<String> = match check_partition(n, &blocks) {
        Ok(_) => vec![format!(
            "Every block is a subset of $S$, no element lies in two blocks, and every element of $S$ lies in a block, so $\\Lambda$ is a partition of $S$."
        )],
        Err(vs) => vs
            .iter()
            .map(|v| match *v {
                PartitionViolation::EmptyBlock { .. } => "A block is empty.".to_string(),
                PartitionViolation::NotSubset { elem, .. } => format!(
                    "${}$ lies in a block but is not an element of $S$.",
                    letter(elem)
                ),
                PartitionViolation::Overlap { elem, .. } => format!(
                    "${}$ lies in two different blocks, so they are not disjoint.",
                    letter(elem)
                ),
                PartitionViolation::Missing { elem } => format!(
                    "${}$ is an element of $S$ that lies in no block, so the union is not $S$.",
                    letter(elem)
                ),
            })
            .collect(),
    };
    let explanation = witnesses.join(" ");
    let prompt = format!(
        r"Let $S = {}$ and $\Lambda = {}$. Tick every condition of the definition of a partition that fails here; if none fails, tick the last option only.",
        s_tex(n),
        shown_tex
    );
    Question {
        prompt,
        kind: QuestionKind::SelectMany {
            options: G33_OPTIONS.iter().map(|s| (*s).to_string()).collect(),
            correct,
        },
        explanation,
    }
}

// ---------------------------------------------------------------- G3.4

fn paren(x: i64) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// `(a, b, n, is_sum)`: `n` in `2..=12`, `a, b` in `-30..=30`; the raw result `a + b` or `a * b`
/// leaves `0..n` in most seeds (and always when a negative is involved).
fn zn_parts(seed: u64) -> (i64, i64, i64, bool) {
    let mut rng = Rng::new(seed.wrapping_add(7000));
    let n = rng.range(2, 12);
    let is_sum = rng.coin();
    let a = rng.range(-30, 30);
    let b = rng.range(-30, 30);
    (a, b, n, is_sum)
}

fn gen_zn_arithmetic(seed: u64) -> Question {
    let (a, b, n, is_sum) = zn_parts(seed);
    let (op_tex, raw, r, cite) = if is_sum {
        (
            "+",
            a + b,
            zn_add(a, b, n).unwrap_or(0),
            "Notes §3.3, Proposition 3.3.0.6, pp. 77-78",
        )
    } else {
        (
            r"\cdot",
            a * b,
            zn_mul(a, b, n).unwrap_or(0),
            "Notes §3.3, p. 78 and Exercise 3.3.1.2",
        )
    };
    let k = (raw - r) / n;
    let explanation = format!(
        r"By the definition of the operation, $[{a}]_{{{n}}} {op_tex} [{b}]_{{{n}}} = [{raw}]_{{{n}}}$ ({cite}). Since ${raw} = {} \cdot {n} + {r}$ with $0 \le {r} < {n}$, we get ${raw} \equiv {r} \mod {n}$, so the result is $[{r}]_{{{n}}}$.",
        paren(k)
    );
    let ok_text = explanation.clone();
    let prompt = format!(
        r"In $\mathbb{{Z}}_{{{n}}}$ compute $[{a}] {op_tex} [{b}]$ (with $n = {n}$). The answer is a class $[r]$ with $0 \le r < {n}$. Type that one integer $r$.",
    );
    let mut q = Question::custom(prompt, r.to_string(), explanation, move |text| {
        let x = match parse_int(text) {
            Ok(x) => x,
            Err(_) => return unreadable("Type a single integer, for example 4."),
        };
        let in_range = (0..n).contains(&x);
        let same_class = (x as i128 - raw as i128).rem_euclid(n as i128) == 0;
        if in_range && same_class {
            return Grade {
                correct: true,
                feedback: format!("Correct. {ok_text}"),
            };
        }
        let why = if same_class {
            format!(
                "{x} names the right class, but the answer must be the representative from $0$ to ${}$ (reduce modulo {n}), and {x} is outside that range.",
                n - 1
            )
        } else {
            format!("{x} is not in the class of {raw} modulo {n}.")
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

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::{Answer, BlockKind};

    #[test]
    fn puzzles_accept_intended_orders_and_reject_wrong_ones() {
        let p = classes_partition();
        let order = [
            "define",
            "union-subset",
            "union-superset",
            "assume-meet",
            "a-in-b",
            "b-in-a",
            "conclude",
        ];
        assert!(p.check(&order).solved);
        // The two union halves may swap.
        assert!(
            p.check(&[
                "define",
                "union-superset",
                "union-subset",
                "assume-meet",
                "a-in-b",
                "b-in-a",
                "conclude"
            ])
            .solved
        );
        // Disjointness before the union is finished, and the conclusion too early, are refused.
        assert!(
            !p.check(&[
                "define",
                "union-subset",
                "assume-meet",
                "union-superset",
                "a-in-b",
                "b-in-a",
                "conclude"
            ])
            .solved
        );
        assert!(
            !p.check(&[
                "define",
                "union-subset",
                "union-superset",
                "assume-meet",
                "conclude",
                "a-in-b",
                "b-in-a"
            ])
            .solved
        );
        for d in ["antisymmetry", "union-pick"] {
            let mut v: Vec<&str> = order.to_vec();
            v.insert(4, d);
            assert!(!p.check(&v).solved, "{d}");
        }

        let q = partition_equivalence();
        let order = [
            "reflexive",
            "symmetric",
            "assume",
            "common",
            "disjoint",
            "same-block",
            "conclude",
        ];
        assert!(q.check(&order).solved);
        // Transitivity before symmetry is refused.
        assert!(
            !q.check(&[
                "reflexive",
                "assume",
                "common",
                "disjoint",
                "same-block",
                "symmetric",
                "conclude"
            ])
            .solved
        );
        for d in ["assumes-transitive", "blocks-disjoint"] {
            let mut v: Vec<&str> = order.to_vec();
            v.insert(4, d);
            assert!(!q.check(&v).solved, "{d}");
        }

        let w = zn_addition_well_defined();
        let order = [
            "assume",
            "congruent",
            "multiples",
            "add",
            "integer",
            "conclude",
        ];
        assert!(w.check(&order).solved);
        // The chain is strict: adding before the multiples exist is refused.
        assert!(
            !w.check(&[
                "assume",
                "congruent",
                "add",
                "multiples",
                "integer",
                "conclude"
            ])
            .solved
        );
        for d in ["equal-representatives", "one-example"] {
            let mut v: Vec<&str> = order.to_vec();
            v.insert(2, d);
            assert!(!w.check(&v).solved, "{d}");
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
    fn parse_blocks_accepts_and_rejects() {
        assert_eq!(
            parse_blocks("{a, c}, {b}").unwrap(),
            vec![vec![0, 2], vec![1]]
        );
        assert_eq!(
            parse_blocks("{{a,c},{b}}").unwrap(),
            vec![vec![0, 2], vec![1]]
        );
        assert_eq!(
            parse_blocks(" { A  c } ; {b} ").unwrap(),
            vec![vec![0, 2], vec![1]]
        );
        assert_eq!(parse_blocks("{}").unwrap(), vec![Vec::<usize>::new()]);
        for junk in [
            "",
            "a, b",
            "{a, b",
            "a}",
            "{{a}, {b}",
            "{ab}",
            "{1}",
            "{a}{{b}}",
            "x{a}",
        ] {
            assert!(parse_blocks(junk).is_err(), "{junk:?}");
        }
    }

    #[test]
    fn g31_grades_by_set_of_sets_through_the_engine() {
        for seed in (0..200u64).chain([u64::MAX]) {
            let mut rng = Rng::new(seed.wrapping_add(3000));
            let (n, p) = random_partition(&mut rng);
            assert!((4..=7).contains(&n));
            assert!((2..=4).contains(&p.len()) && p.blocks().iter().all(|b| !b.is_empty()));
            let q = gen_induced_partition(seed);
            let text = |bs: &[Vec<usize>]| {
                bs.iter()
                    .map(|b| {
                        format!(
                            "{{{}}}",
                            b.iter()
                                .map(|&x| letter(x).to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            // Any order of blocks and elements, duplicates ignored.
            let mut rev: Vec<Vec<usize>> = p.blocks().iter().rev().cloned().collect();
            for b in &mut rev {
                b.reverse();
            }
            assert!(q.grade_text(&text(&rev)).correct, "seed {seed}");
            assert!(q.grade_text(&format!("{{{}}}", text(p.blocks()))).correct);
            let dup = format!("{} {}", text(p.blocks()), text(&p.blocks()[..1]));
            assert!(
                q.grade_text(&dup).correct,
                "repeated block is the same block"
            );
            // Move one element to another block: wrong, and the feedback names it.
            let from = p.blocks().iter().position(|b| b.len() >= 2).unwrap();
            let to = usize::from(from == 0);
            let x = p.blocks()[from][0];
            let mut moved: Vec<Vec<usize>> = p.blocks().to_vec();
            moved[from].retain(|&e| e != x);
            moved[to].push(x);
            let g = q.grade_text(&text(&moved));
            assert!(!g.correct && g.feedback.contains("Check"), "{}", g.feedback);
            // Merging two blocks, splitting into singletons, a missing element, a foreign letter.
            let mut merged = p.blocks().to_vec();
            let b1 = merged.remove(1);
            merged[0].extend(b1);
            assert!(!q.grade_text(&text(&merged)).correct);
            let singles: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
            assert!(!q.grade_text(&text(&singles)).correct);
            let g = q.grade_text(&text(&[p.blocks()[0].clone()]));
            assert!(
                !g.correct && g.feedback.contains("missing"),
                "{}",
                g.feedback
            );
            let mut foreign = p.blocks().to_vec();
            foreign[0].push(n + 1);
            assert!(!q.grade_text(&text(&foreign)).correct);
            // An element in two blocks, and an empty block.
            let mut twice = p.blocks().to_vec();
            let dup = twice[0][0];
            twice[1].push(dup);
            let g = q.grade_text(&text(&twice));
            assert!(
                !g.correct && g.feedback.contains("more than one"),
                "{}",
                g.feedback
            );
            let mut empty = p.blocks().to_vec();
            empty.push(vec![]);
            assert!(!q.grade_text(&text(&empty)).correct);
            for junk in ["", "abc", "{a b", "{ab}", "{1, 2}"] {
                let g = q.grade_text(junk);
                assert!(
                    !g.correct && g.feedback.contains("Could not read"),
                    "{junk:?}"
                );
            }
        }
    }

    #[test]
    fn g32_grades_booleans_and_the_pair_count() {
        for seed in (0..200u64).chain([u64::MAX]) {
            let mut rng = Rng::new(seed.wrapping_add(4000));
            let (n, p) = random_partition(&mut rng);
            let rel = relation_from_partition(n, &p);
            let sum: usize = p.blocks().iter().map(|b| b.len() * b.len()).sum();
            assert_eq!(rel.len(), sum, "sum of squares");
            let q = gen_induced_relation(seed);
            let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
                panic!("custom question");
            };
            let toks: Vec<String> = sample_answer
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            assert_eq!(toks.len(), 5);
            assert_eq!(toks[4], sum.to_string());
            assert!(q.grade_text(sample_answer).correct);
            let mixed = toks.join(" ").replace("yes", "Y").replace("no", "n");
            assert!(q.grade_text(&mixed).correct, "{mixed}");
            // Two of the four are related, two are not.
            assert_eq!(toks[..4].iter().filter(|t| *t == "yes").count(), 2);
            // Flipping any one answer, or the count, is wrong.
            for i in 0..4 {
                let mut t = toks.clone();
                t[i] = if t[i] == "yes" {
                    "no".into()
                } else {
                    "yes".into()
                };
                let g = q.grade_text(&t.join(", "));
                assert!(!g.correct && g.feedback.contains(&format!("({})", i + 1)));
            }
            let mut t = toks.clone();
            t[4] = (sum + 1).to_string();
            let g = q.grade_text(&t.join(", "));
            assert!(!g.correct && g.feedback.contains("number of pairs"));
            for junk in [
                "",
                "yes, no",
                "yes, no, no, yes",
                "maybe, no, no, yes, 3",
                "yes, no, no, yes, x",
                "1 2 3 4 5",
            ] {
                let g = q.grade_text(junk);
                assert!(
                    !g.correct && g.feedback.contains("Could not read"),
                    "{junk:?}"
                );
            }
        }
    }

    /// The literal conditions of Definition 3.3.0.2 on lists of blocks (C14).
    fn literal_kinds(n: usize, blocks: &[Vec<usize>]) -> BTreeSet<usize> {
        let mut kinds = BTreeSet::new();
        let mut uniq: Vec<&Vec<usize>> = Vec::new();
        for b in blocks {
            if !uniq.contains(&b) {
                uniq.push(b);
            }
        }
        if uniq.iter().any(|b| b.iter().any(|&e| e >= n)) {
            kinds.insert(0);
        }
        for (i, a) in uniq.iter().enumerate() {
            for b in &uniq[i + 1..] {
                if a.iter().any(|e| b.contains(e)) {
                    kinds.insert(1);
                }
            }
        }
        if (0..n).any(|e| !uniq.iter().any(|b| b.contains(&e))) {
            kinds.insert(2);
        }
        kinds
    }

    #[test]
    fn g33_guards_and_exact_grading() {
        let mut seen = [0usize; 4];
        for seed in (0..600u64).chain([u64::MAX]) {
            let (n, blocks) = g33_parts(seed);
            assert!((4..=7).contains(&n));
            assert!(!blocks.is_empty());
            // No empty block, no repeated block, S nonempty (C15, C16).
            assert!(blocks.iter().all(|b| !b.is_empty()));
            assert!(blocks
                .iter()
                .enumerate()
                .all(|(i, b)| !blocks[..i].contains(b)));
            let kinds = violation_kinds(n, &blocks).expect("no empty block");
            assert_eq!(kinds, literal_kinds(n, &blocks), "seed {seed}");
            assert!(kinds.len() <= 1, "at most one defect, seed {seed}");
            match kinds.iter().next() {
                Some(&k) => seen[k] += 1,
                None => seen[3] += 1,
            }
            let q = gen_is_partition(seed);
            let want: BTreeSet<usize> = if kinds.is_empty() {
                BTreeSet::from([3])
            } else {
                kinds.clone()
            };
            assert_eq!(q.correct_answer(), Answer::Choices(want.clone()));
            // Grade every one of the 16 tick sets: correct only on the exact set.
            for mask in 0u8..16 {
                let ticked: BTreeSet<usize> = (0..4).filter(|i| mask >> i & 1 == 1).collect();
                let g = q.grade(&Answer::Choices(ticked.clone()));
                assert_eq!(g.correct, ticked == want, "seed {seed} mask {mask}");
            }
        }
        assert!(
            seen.iter().all(|&c| c > 80),
            "all four cases occur: {seen:?}"
        );
    }

    #[test]
    fn g33_check_partition_matches_literal_conditions_on_small_lists() {
        // Every list of up to 3 subsets of {0,1,2,3} with n = 3 (3 is outside S), no empty block.
        let subsets: Vec<Vec<usize>> = (1u8..16)
            .map(|m| (0..4).filter(|i| m >> i & 1 == 1).collect())
            .collect();
        let mut lists: Vec<Vec<Vec<usize>>> = vec![vec![]];
        for a in &subsets {
            lists.push(vec![a.clone()]);
            for b in &subsets {
                lists.push(vec![a.clone(), b.clone()]);
                for c in &subsets {
                    lists.push(vec![a.clone(), b.clone(), c.clone()]);
                }
            }
        }
        for l in &lists {
            assert_eq!(violation_kinds(3, l), Some(literal_kinds(3, l)), "{l:?}");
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
            "Example 3.3.0.1",
            "Definition 3.3.0.2",
            "Proposition 3.3.0.3",
            "Proposition 3.3.0.4",
            "Example 3.3.0.5",
            "Proposition 3.3.0.6",
        ] {
            assert!(cites.contains(&item), "{item} is not cited");
        }
        let s = section();
        assert!(s.lab(LAB_RELATION_PARTITION).is_some());
        assert!(s.lab(LAB_PARTITION_CHECKER).is_some());
        assert!(s.lab(LAB_ZN_TABLES).is_some());
        assert_eq!(s.puzzles.len(), 3);
        assert_eq!(s.practice.len(), 4);
    }

    #[test]
    fn example_numbers_are_right() {
        use crate::engine::{congruent, Relation};
        // Mod 5: distinct residues are not congruent; every integer in a window is in some class.
        for i in 0..5i64 {
            for j in 0..5i64 {
                assert_eq!(congruent(i, j, 5), Ok(i == j));
            }
        }
        // Mod 4: [9],[-3],[6],[-2],[4],[13] = [1],[1],[2],[2],[0],[1]; 3 is in none of them.
        let reps = [9i64, -3, 6, -2, 4, 13];
        for (a, r) in reps.iter().zip([1, 1, 2, 2, 0, 1]) {
            assert_eq!(congruent(*a, r, 4), Ok(true));
        }
        assert!(reps.iter().all(|&a| congruent(a, 3, 4) == Ok(false)));
        // Mod 7: [3] + [5] = [1] with other representatives 10 and -2.
        assert_eq!(congruent(3 + 5, 1, 7), Ok(true));
        assert_eq!(congruent(10 + -2, 1, 7), Ok(true));
        assert_eq!(congruent(10, 3, 7), Ok(true));
        assert_eq!(congruent(-2, 5, 7), Ok(true));
        // The five-element example: p,q,r,s,t = 0..4; nine pairs and the stated blocks.
        let pairs = [
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (0, 3),
            (3, 0),
            (1, 4),
            (4, 1),
        ];
        let rel = Relation::from_pairs(5, &pairs).unwrap();
        assert_eq!(rel.len(), 9);
        let p = classes(&rel).unwrap();
        assert_eq!(p.blocks(), &[vec![0, 3], vec![1, 4], vec![2]]);
        // The six-element example has 2² + 3² + 1² = 14 pairs.
        let p6 = check_partition(6, &[vec![0, 3], vec![1, 4, 5], vec![2]]).unwrap();
        assert_eq!(relation_from_partition(6, &p6).len(), 14);
        // The small non-partitions of S = {1,2,3,4} (indices 0..3, 4 is the outside element 5).
        assert!(check_partition(4, &[vec![0, 1], vec![2, 3]]).is_ok());
        assert_eq!(
            check_partition(4, &[vec![0, 1], vec![2]]),
            Err(vec![PartitionViolation::Missing { elem: 3 }])
        );
        assert!(matches!(
            check_partition(4, &[vec![0, 1], vec![1, 2], vec![3]]).unwrap_err()[..],
            [PartitionViolation::Overlap { elem: 1, .. }]
        ));
        assert!(matches!(
            check_partition(4, &[vec![0, 1], vec![2, 3, 4]]).unwrap_err()[..],
            [PartitionViolation::NotSubset { elem: 4, .. }]
        ));
    }

    #[test]
    fn g34_grades_zn_arithmetic_against_the_engine() {
        let g = section()
            .practice
            .into_iter()
            .find(|g| g.id == "zn-arithmetic")
            .unwrap();
        let (mut sums, mut prods, mut neg) = (0, 0, 0);
        for seed in 0..400u64 {
            let q = (g.generate)(seed);
            let (a, b, n, is_sum) = zn_parts(seed);
            assert!((2..=12).contains(&n) && (-30..=30).contains(&a) && (-30..=30).contains(&b));
            let want = if is_sum {
                zn_add(a, b, n)
            } else {
                zn_mul(a, b, n)
            }
            .unwrap();
            assert!((0..n).contains(&want));
            if is_sum {
                sums += 1
            } else {
                prods += 1
            }
            if a < 0 || b < 0 {
                neg += 1
            }
            assert!(q.grade_text(&want.to_string()).correct, "{seed}");
            assert!(q.grade_text(&format!(" +{want} ")).correct, "{seed}");
            // every other integer in a wide range is wrong; the right class outside 0..n gets a hint
            for x in -40..=40i64 {
                let gr = q.grade_text(&x.to_string());
                assert_eq!(gr.correct, x == want, "{seed} {x}");
                if !gr.correct {
                    assert!(gr.feedback.starts_with("Not quite."));
                    if (x - want).rem_euclid(n) == 0 {
                        assert!(gr.feedback.contains("reduce modulo"), "{}", gr.feedback);
                    }
                }
            }
            for bad in ["", "abc", "1.5", "1e3", "99999999999999999999999999", "[3]"] {
                let gr = q.grade_text(bad);
                assert!(
                    !gr.correct && gr.feedback.starts_with("Could not read"),
                    "{bad}"
                );
            }
            assert!(!q.prompt.contains("--"));
        }
        assert!(sums > 100 && prods > 100 && neg > 200);
    }

    #[test]
    fn g34_explanation_arithmetic_is_true_for_many_seeds() {
        for seed in 0..5000u64 {
            let q = gen_zn_arithmetic(seed);
            let (a, b, n, is_sum) = zn_parts(seed);
            let raw = if is_sum { a + b } else { a * b };
            let r = raw.rem_euclid(n);
            assert!(q.grade_text(&r.to_string()).correct, "{seed}");
            let k = (raw - r) / n;
            assert_eq!(k * n + r, raw);
            let want = format!("${raw} = {} \\cdot {n} + {r}$", paren(k));
            let g = q.grade_text(&r.to_string());
            assert!(g.feedback.contains(&want), "{seed}: {}", g.feedback);
            let cite = if is_sum {
                "Proposition 3.3.0.6"
            } else {
                "Exercise 3.3.1.2"
            };
            assert!(g.feedback.contains(cite), "{seed}");
        }
    }

    #[test]
    fn section_is_valid() {
        let s = section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
    }
}
