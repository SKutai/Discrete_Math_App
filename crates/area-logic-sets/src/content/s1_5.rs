//! Notes §1.5 Symbolic Logic (pp. 33-43).
//!
//! Conventions (from the notes): negation `\sim`, truth values T and F, the
//! connectives `\wedge \vee \Rightarrow \Leftrightarrow`, `\equiv` for logical
//! equivalence. The notes list three-variable tables in the order TTT, TTF,
//! TFT, FTT, TFF, FFT, FTF, FFF (p. 39); the app's generated tables use the
//! binary order. The notes call `~X => ~Y` the "negation" of `X => Y` (p. 39);
//! we keep the word and warn that it is not `~(X => Y)`. All prose is ours and
//! every table in the lesson is computed by the engine, never typed by hand.

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::eval::eval;
use crate::engine::expr::{vars, Expr, Mode};
use crate::engine::family::Role;
use crate::engine::logic::{classify, equivalent, implication_family, Class, Equivalence};
use crate::engine::parser::parse;
use crate::engine::table::{rows, truth_table, RowOrder, TruthTable};

pub const SECTION: &str = "1.5";

/// Lab id of the truth-table workbench.
pub const LAB_TRUTH_TABLE: &str = "truth-table-workbench";
/// Lab id of the equivalence checker and implication family view.
pub const LAB_EQUIV: &str = "equivalence-implication-family";
/// Lab id of the negation stepper and the contrapositive on integers.
pub const LAB_NEGATION: &str = "negation-contrapositive";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Symbolic Logic",
        pages: (33, 43),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_TRUTH_TABLE,
            title: "Truth-table workbench",
            description: "Type a formula and watch its truth table appear column by column. Hover or focus a row to see why each value is what it is, or hide the answer column and fill it in yourself.",
        },
        LabInfo {
            id: LAB_EQUIV,
            title: "Equivalence checker and implication family",
            description: "Type two formulas and see whether they have the same truth table; if not, the first row where they differ is shown with both values. Then type an implication and compare it with its converse, contrapositive, the notes' “negation” and its true negation: columns with equal values share a colour.",
        },
        LabInfo {
            id: LAB_NEGATION,
            title: "Negation stepper and contrapositive on integers",
            description: "Type a compound statement and press Step to push the negation inward one law at a time; each law is named and each line is checked to have the same truth table as the one before. Then pick statements P(n) and Q(n) about an integer n, scan n from −50 to 50, and compare the counterexamples to P ⇒ Q with those to ∼Q ⇒ ∼P.",
        }],
        puzzles: vec![distributive_law(), negate_parity(), contrapositive_square()],
        practice: vec![
            PracticeGen {
                id: "fill-table",
                title: "Fill in a truth table",
                generate: gen_fill_table,
            },
            PracticeGen {
                id: "equivalent-or-not",
                title: "Equivalent or not?",
                generate: gen_equivalent,
            },
            PracticeGen {
                id: "classify",
                title: "Tautology, contradiction or neither",
                generate: gen_classify,
            },
            PracticeGen {
                id: "implication-family",
                title: "Converse, contrapositive and negation",
                generate: gen_family_pick,
            },
            PracticeGen {
                id: "sentence-kind",
                title: "Statement, predicate or neither?",
                generate: gen_sentence_kind,
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Tables rendered from the engine
// ---------------------------------------------------------------------------

fn tf(b: bool) -> &'static str {
    if b {
        "T"
    } else {
        "F"
    }
}

/// KaTeX `array` for a truth table: inputs | (optionally) intermediate columns and target.
fn array_tex(t: &TruthTable, numbered: bool, all_cols: bool) -> String {
    let n = t.vars.len();
    let ncols = if all_cols { t.columns.len() } else { 0 };
    let mut spec = String::new();
    let mut head: Vec<String> = Vec::new();
    if numbered {
        spec.push_str("r|");
        head.push(r"\#".to_string());
    }
    spec.push_str(&"c".repeat(n));
    head.extend(t.vars.iter().map(|v| v.to_string()));
    if ncols > 0 {
        spec.push('|');
        spec.push_str(&"c".repeat(ncols));
        head.extend(t.columns.iter().map(|c| c.tex.clone()));
    }
    let mut s = format!(r"\begin{{array}}{{{spec}}} {} \\ \hline ", head.join(" & "));
    let body: Vec<String> = t
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut cells: Vec<String> = Vec::new();
            if numbered {
                cells.push((i + 1).to_string());
            }
            cells.extend(r.assignment.iter().map(|(_, b)| tf(*b).to_string()));
            if ncols > 0 {
                cells.extend(r.values.iter().map(|b| tf(*b).to_string()));
            }
            cells.join(" & ")
        })
        .collect();
    s.push_str(&body.join(r" \\ "));
    s.push_str(r" \end{array}");
    s
}

fn table_of(f: &str, order: RowOrder) -> Option<TruthTable> {
    truth_table(&parse(f, Mode::Logic).ok()?, order).ok()
}

/// A lesson table for the formula `f`; lesson tables live for the whole program,
/// so the few small strings are leaked once per call of `section()`.
fn tbl(f: &str, order: RowOrder) -> &'static str {
    let s = table_of(f, order)
        .map(|t| array_tex(&t, false, true))
        .unwrap_or_else(|| r"\text{(table unavailable)}".to_string());
    Box::leak(s.into_boxed_str())
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// A proof or example body: some prose, then a display table.
fn with_tables(prose: &str, formulas: &[&str], order: RowOrder) -> &'static str {
    let mut s = prose.to_string();
    for f in formulas {
        s.push_str(" $$");
        s.push_str(tbl(f, order));
        s.push_str("$$");
    }
    leak(s)
}

// ---------------------------------------------------------------------------
// Lesson
// ---------------------------------------------------------------------------

fn lesson() -> Vec<Block> {
    use RowOrder::{Notes, Standard};
    vec![
        Block::paragraph(
            r"So far we have proved statements informally. This section looks at statements as objects in their own right: how to combine them, how the truth of a combination depends only on the truth of its parts, and how to tell when two combinations say the same thing.",
        )
        .cite(Cite::section(SECTION, 33)),
        Block::heading("Statements and predicates"),
        Block::definition(
            "Statement",
            r"A sentence that is definitely either true or definitely false is a statement. There is no room for ambiguity or opinion: whether it is true must not depend on who is reading it.",
        )
        .cite(Cite::section(SECTION, 33)),
        Block::example(
            Some("Statements and non-statements"),
            r"“$17$ is divisible by $4$” and “$17$ is prime” are statements (the first is false, the second true). None of the following is a statement: “Is $12$ divisible by $4$?” (a question), “Add up the digits.” (a command), “Primes are beautiful.” (an opinion), “Flurb the gax mondle.” (gibberish), “It is larger than $10$.” (it is unclear what “it” refers to).",
        )
        .cite(Cite::section(SECTION, 34)),
        Block::definition(
            "Predicate",
            r"A predicate is a sentence containing a variable that turns into a statement as soon as a particular value is substituted for the variable.",
        )
        .cite(Cite::section(SECTION, 34)),
        Block::example(
            None,
            r"“$x + 3 = 8$” is a predicate. Substituting $x = 5$ gives a true statement, substituting $x = 2$ gives a false one. In the same way, “It is larger than $10$” becomes a statement once “it” is replaced by a particular number.",
        ),
        Block::practice("sentence-kind"),
        Block::heading("Truth values, compound statements, truth tables"),
        Block::paragraph(
            r"We name statements with capital Roman letters such as $X, Y$ or $P, Q, R$. Since a statement is either true or false, its truth value is T (true) or F (false). From single statements we build compound statements, and the aim is to compute the truth value of a compound statement from the truth values of its parts.",
        )
        .cite(Cite::section(SECTION, 34)),
        Block::definition(
            "Truth table",
            r"A truth table is a chart that lists every possible combination of T and F for the input statements, and next to each combination the truth value of the compound statement. For two inputs the rows are in the order TT, TF, FT, FF, as in every table below.",
        )
        .cite(Cite::section(SECTION, 34)),
        Block::paragraph(
            r"A note on brackets. Compound statements are grouped with $($ $)$ and, inside those, with $[$ $]$. The symbol $\sim$ applies only to what stands immediately after it. The formula fields of this app read $\sim$ first, then $\wedge$ and $\vee$, then $\Rightarrow$ and $\Leftrightarrow$; whenever $\wedge$ and $\vee$ are mixed, bracket them, as the notes do.",
        ),
        Block::heading("Disjunction"),
        Block::definition(
            "Disjunction (Definition 1.5.0.1)",
            r"Let $X$ and $Y$ be statements. The disjunction of $X$ and $Y$, written $X \vee Y$, is the compound statement that is false when both $X$ and $Y$ are false and true in every other case.",
        )
        .cite(Cite::item(SECTION, "Definition 1.5.0.1", 34)),
        Block::paragraph(
            r"The same definition can be given as a truth table; the two descriptions carry exactly the same information.",
        )
        .cite(Cite::section(SECTION, 35)),
        Block::display_math(tbl("X ∨ Y", Standard)),
        Block::remark(
            r"In mathematics “or” is always the inclusive or, unless a text says otherwise: $X \vee Y$ is true when $X$ is true, when $Y$ is true, and also when both are. The exclusive or is true when exactly one of the two holds, so it differs from the inclusive or only in the row TT. Everyday speech uses both and context decides: “the coin lands heads or tails” is exclusive, while “$n$ is a multiple of $2$ or a multiple of $3$” is inclusive, since $n = 6$ satisfies both and the statement is certainly true for it.",
        )
        .cite(Cite::item(SECTION, "Remark 1.5.0.2", 35)),
        Block::heading("Conjunction, negation, implication"),
        Block::definition(
            "Conjunction",
            r"The conjunction of $X$ and $Y$, written $X \wedge Y$, is true exactly when both $X$ and $Y$ are true; its table is below.",
        )
        .cite(Cite::section(SECTION, 36)),
        Block::display_math(tbl("X ∧ Y", Standard)),
        Block::definition(
            "Negation",
            r"The negation of $X$, written $\sim X$, has the opposite truth value to $X$.",
        )
        .cite(Cite::section(SECTION, 36)),
        Block::display_math(tbl("∼X", Standard)),
        Block::definition(
            "Implication",
            r"The implication of $X$ and $Y$, written $X \Rightarrow Y$, is false in the single case where $X$ is true and $Y$ is false, and true in the other three cases. The table is the definition.",
        )
        .cite(Cite::section(SECTION, 36)),
        Block::display_math(tbl("X ⇒ Y", Standard)),
        Block::paragraph(
            r"Where do these values come from? Think of $X \Rightarrow Y$ as a promise that whenever $X$ holds, $Y$ holds too. If $X$ and $Y$ are both true the promise is kept, and if $X$ is true while $Y$ is false it is broken, so the first two rows are natural. The last two rows have a false $X$: the promise is then never put to the test, so it cannot be broken and we count it as true, whatever $Y$ is. These are the vacuous statements.",
        )
        .cite(Cite::section(SECTION, 37)),
        Block::example(
            Some("A vacuous implication"),
            r"“If $2 + 2 = 5$, then $3$ is even” is a true implication: its hypothesis is false, so it is in one of the last two rows. It does not claim that $3$ is even; it only claims that we never see a true hypothesis together with a false conclusion.",
        ),
        Block::pitfall(
            r"The truth of $X \Rightarrow Y$ is computed from the truth values of $X$ and $Y$ alone; the meaning of the two sentences plays no role, and neither does any link between them. So “if $5 < 3$, then $7$ is prime” is a true implication, even though one half has nothing to do with the other. Everyday “if … then” usually suggests a reason; the logical connective does not.",
        )
        .cite(Cite::section(SECTION, 37)),
        Block::heading("Biconditional and logical equivalence"),
        Block::definition(
            "Biconditional",
            r"The biconditional of $X$ and $Y$, written $X \Leftrightarrow Y$, is defined to be the statement $(X \Rightarrow Y) \wedge (Y \Rightarrow X)$. Its truth value is found by building the pieces first, using the tables above.",
        )
        .cite(Cite::section(SECTION, 38)),
        Block::display_math(tbl("(X ⇒ Y) ∧ (Y ⇒ X)", Standard)),
        Block::paragraph(
            r"The last column is T exactly in the rows where $X$ and $Y$ have the same truth value.",
        ),
        Block::definition(
            "Logically equivalent",
            r"Two compound statements $P$ and $Q$ are logically equivalent, written $P \equiv Q$, if they have the same truth table. (The same symbol $\equiv$ is also used in the notes to mean “is defined as”, as in $A(x) \equiv$ “$x$ is even”.)",
        )
        .cite(Cite::section(SECTION, 38)),
        Block::result(
            ResultKind::Proposition,
            Some("Distributive law"),
            r"Let $A, B, C$ be statements. Then $A \vee (B \wedge C) \equiv (A \vee B) \wedge (A \vee C)$.",
            Some(with_tables(
                r"We show that the two statements have the same truth table. Left side, then right side, with the eight rows in the order the notes use:",
                &["A ∨ (B ∧ C)", "(A ∨ B) ∧ (A ∨ C)"],
                Notes,
            )),
        )
        .cite(Cite::item(SECTION, "Proposition 1.5.0.3", 38)),
        Block::remark(
            r"For three statements the notes list the rows as TTT, TTF, TFT, FTT, TFF, FFT, FTF, FFF, grouped by how many T's they contain. The app's generated tables use the usual binary order TTT, TTF, TFT, TFF, FTT, FTF, FFT, FFF. Both lists contain all eight assignments, so which one is used makes no difference to a truth table or to the equivalence test.",
        )
        .cite(Cite::section(SECTION, 39)),
        Block::puzzle("distributive-law"),
        Block::heading("Converse, contrapositive and the notes' “negation”"),
        Block::definition(
            "Converse",
            r"The converse of $X \Rightarrow Y$ is the compound statement $Y \Rightarrow X$.",
        )
        .cite(Cite::section(SECTION, 39)),
        Block::definition(
            "Contrapositive",
            r"The contrapositive of $X \Rightarrow Y$ is the compound statement $\sim Y \Rightarrow \sim X$.",
        )
        .cite(Cite::section(SECTION, 39)),
        Block::definition(
            "The notes' “negation” of an implication",
            r"The notes define the negation of $X \Rightarrow Y$ to be the compound statement $\sim X \Rightarrow \sim Y$.",
        )
        .cite(Cite::section(SECTION, 39)),
        Block::pitfall(
            r"Many books call $\sim X \Rightarrow \sim Y$ the inverse. The notes' “negation” is not the logical negation $\sim(X \Rightarrow Y)$, which is true exactly when $X \Rightarrow Y$ is false. The two are different statements (compare the table for $\sim X \Rightarrow \sim Y$ further down with the table for $\sim(X \Rightarrow Y)$ in the lesson of §1.6), and when §1.6 negates an implication in a proof by contradiction it means $\sim(X \Rightarrow Y)$.",
        ),
        Block::paragraph(
            r"The converse has a different truth table from $X \Rightarrow Y$: it is false in the row FT, where the original is true.",
        )
        .cite(Cite::section(SECTION, 40)),
        Block::display_math(tbl("Y ⇒ X", Standard)),
        Block::paragraph(
            r"The contrapositive, in contrast, has the same truth table as the original.",
        )
        .cite(Cite::section(SECTION, 40)),
        Block::display_math(tbl("∼Y ⇒ ∼X", Standard)),
        Block::result(
            ResultKind::Proposition,
            Some("Contrapositive equivalence"),
            r"For statements $X, Y$: $(X \Rightarrow Y) \equiv (\sim Y \Rightarrow \sim X)$.",
            Some(r"Compare the two tables above: $X \Rightarrow Y$ is F only in the row TF, and $\sim Y \Rightarrow \sim X$ is F only in the row TF as well."),
        )
        .cite(Cite::section(SECTION, 40)),
        Block::paragraph(
            r"Finally, the notes' “negation” is true in the rows TT, TF, FF and false in FT, which makes it a different statement from $X \Rightarrow Y$, with the same table as the converse:",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::display_math(tbl("∼X ⇒ ∼Y", Standard)),
        Block::paragraph(
            r"Compare any two formulas, and see all five relatives of an implication side by side, in the lab below.",
        ),
        Block::lab(LAB_EQUIV),
        Block::practice("implication-family"),
        Block::paragraph(
            r"Equivalent claims are useful because one may be easier to prove. A statement and its contrapositive stand or fall together, and the next two propositions are an example.",
        )
        .cite(Cite::section(SECTION, 40)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $n^2$ is even, then $n$ is even.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.5.0.4", 40)),
        Block::result(
            ResultKind::Proposition,
            None,
            r"If $n$ is not even, then $n^2$ is not even.",
            None,
        )
        .cite(Cite::item(SECTION, "Proposition 1.5.0.5", 40)),
        Block::remark(
            r"Proposition 1.5.0.5 is the contrapositive of Proposition 1.5.0.4, so the two are logically equivalent. (That “not even” means odd is shown in Proposition 4.1.0.5; the notes return to the use of the contrapositive in Chapter 4.)",
        )
        .cite(Cite::section(SECTION, 40)),
        Block::puzzle("square-even-contrapositive"),
        Block::heading("Negating compound statements"),
        Block::result(
            ResultKind::Proposition,
            Some("De Morgan's laws and double negation"),
            r"For statements $X, Y$: $\sim[X \wedge Y] \equiv \sim X \vee \sim Y$, $\sim[X \vee Y] \equiv \sim X \wedge \sim Y$, and $\sim\sim X \equiv X$.",
            Some(with_tables(
                r"Compare truth tables. First law, then second law, then double negation:",
                &["∼(X ∧ Y)", "∼X ∨ ∼Y", "∼(X ∨ Y)", "∼X ∧ ∼Y", "∼(∼X)"],
                Standard,
            )),
        )
        .cite(Cite::section(SECTION, 41)),
        Block::paragraph(
            r"The notes use these three facts on p. 41 without giving them names; the names De Morgan and double negation are the usual ones. In words: negating an “and” gives an “or” of the negations, negating an “or” gives an “and” of the negations, and two negations cancel.",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::example(
            Some("Negating “both even or both odd”"),
            r"Let $A(x) \equiv$ “$x$ is even” and take the statement “$m$ and $n$ are both even or both odd”, with “odd” read as “not even”. Negate it, using the laws just named:",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::display_math(
            r"\begin{aligned} \sim\big([A(m) \wedge A(n)] \vee [\sim A(m) \wedge \sim A(n)]\big) &\equiv \sim[A(m) \wedge A(n)] \wedge \sim[\sim A(m) \wedge \sim A(n)] && \text{(De Morgan, outer } \vee) \\ &\equiv [\sim A(m) \vee \sim A(n)] \wedge [\sim\sim A(m) \vee \sim\sim A(n)] && \text{(De Morgan, twice)} \\ &\equiv [\sim A(m) \vee \sim A(n)] \wedge [A(m) \vee A(n)] && \text{(double negation)} \end{aligned}",
        ),
        Block::paragraph(
            r"Read back in words: at least one of $m, n$ is not even and at least one of them is even, that is, one of $m, n$ is odd and the other is even.",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::puzzle("negate-parity"),
        Block::remark(
            r"Beyond this section of the notes: the logical negation of an implication is $\sim(X \Rightarrow Y) \equiv X \wedge \sim Y$. Indeed $X \Rightarrow Y$ is false only in the row TF, and $X \wedge \sim Y$ is true only there. Compare it with the notes' “negation” $\sim X \Rightarrow \sim Y$ above: they are not equivalent. This is the form §1.6 uses when it assumes the opposite of an implication.",
        ),
        Block::paragraph(
            r"Try the laws one at a time in the lab below, and then test an implication and its contrapositive on the integers.",
        ),
        Block::lab(LAB_NEGATION),
        Block::heading("Tautologies and contradictions"),
        Block::definition(
            "Tautology",
            r"A compound statement whose truth table is all T is called a tautology.",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::example(
            None,
            with_tables(
                r"The statement $(X \Rightarrow Y) \Leftrightarrow (\sim Y \Rightarrow \sim X)$ is a tautology, as its table shows (it says that an implication and its contrapositive always have the same truth value):",
                &["(X ⇒ Y) ⇔ (∼Y ⇒ ∼X)"],
                Standard,
            ),
        )
        .cite(Cite::section(SECTION, 41)),
        Block::pitfall(
            r"Do not confuse this with $(X \Rightarrow Y) \wedge (\sim Y \Rightarrow \sim X)$. The two parts of that conjunction have the same truth table, so the conjunction has that table too: it is F in the row TF, hence not a tautology. It is the biconditional of the two parts, as above, that is T in every row. (The notes' own text on p. 41 and Exercise 1.5.1.5 on p. 42 call the conjunction a tautology; that is a slip, since the conjunction has the table of $X \Rightarrow Y$.)",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::definition(
            "Contradiction",
            r"A compound statement whose truth table is all F is called a contradiction.",
        )
        .cite(Cite::section(SECTION, 41)),
        Block::example(
            None,
            with_tables(
                r"The statement $X \wedge \sim X$ is a contradiction:",
                &["X ∧ ∼X"],
                Standard,
            ),
        )
        .cite(Cite::section(SECTION, 41)),
        Block::paragraph(
            r"A compound statement that is neither all T nor all F is neither a tautology nor a contradiction; its table then contains at least one T row and at least one F row. Try some formulas of your own below.",
        ),
        Block::heading("Summary"),
        Block::paragraph(
            r"A statement is T or F, and the connectives $\sim, \wedge, \vee, \Rightarrow, \Leftrightarrow$ are defined by their truth tables ($\Leftrightarrow$ through $(X \Rightarrow Y) \wedge (Y \Rightarrow X)$). Two compound statements are logically equivalent, $P \equiv Q$, when their truth tables agree row by row. An implication is equivalent to its contrapositive but not to its converse, and the notes' “negation” $\sim X \Rightarrow \sim Y$ is equivalent to the converse, not to $\sim(X \Rightarrow Y)$. A tautology is T in every row, a contradiction is F in every row. Next, §1.6 uses these facts for proof by contradiction.",
        ),
        Block::lab(LAB_TRUTH_TABLE),
        Block::practice("fill-table"),
        Block::practice("equivalent-or-not"),
        Block::practice("classify"),
    ]
}

// ---------------------------------------------------------------------------
// Puzzles
// ---------------------------------------------------------------------------

fn distributive_law() -> Puzzle {
    Puzzle {
        id: "distributive-law",
        title: "The distributive law by truth tables",
        claim: r"$A \vee (B \wedge C) \equiv (A \vee B) \wedge (A \vee C)$ for statements $A, B, C$.",
        cite: Some(Cite::item(SECTION, "Proposition 1.5.0.3", 38)),
        steps: vec![
            Step {
                id: "list",
                text: r"Two statements are logically equivalent when their truth tables agree, so write one row for each of the eight assignments of T and F to $A, B, C$.",
                after: &[],
            },
            Step {
                id: "bc",
                text: r"Add a column for $B \wedge C$: it is T exactly in the rows where $B$ and $C$ are both T.",
                after: &["list"],
            },
            Step {
                id: "left",
                text: r"Add the column for $A \vee (B \wedge C)$, combining the column of $A$ with the column of $B \wedge C$.",
                after: &["bc"],
            },
            Step {
                id: "ab",
                text: r"In a second table, add a column for $A \vee B$.",
                after: &["list"],
            },
            Step {
                id: "ac",
                text: r"Add a column for $A \vee C$ as well.",
                after: &["list"],
            },
            Step {
                id: "right",
                text: r"Add the column for $(A \vee B) \wedge (A \vee C)$, combining the columns of $A \vee B$ and $A \vee C$.",
                after: &["ab", "ac"],
            },
            Step {
                id: "compare",
                text: r"Compare the last columns of the two tables row by row: they hold the same entry in all eight rows.",
                after: &["left", "right"],
            },
            Step {
                id: "conclude",
                text: r"The two statements have the same truth table, so $A \vee (B \wedge C) \equiv (A \vee B) \wedge (A \vee C)$.",
                after: &["compare"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "only-a-true",
                text: r"Only the rows with $A = T$ need checking, since $A \vee$ anything is then T.",
                why: r"equivalence means the tables agree in every row; leaving out the four rows with $A = F$ leaves the claim unchecked for half of the assignments.",
            },
            Distractor {
                id: "b-or-c",
                text: r"Add a column for $B \vee C$, which occurs in both statements.",
                why: r"$B \vee C$ occurs in neither statement: the left side uses $B \wedge C$ and the right side uses $A \vee B$ and $A \vee C$.",
            },
            Distractor {
                id: "one-row",
                text: r"Both tables end with F in the last row, so the statements are equivalent.",
                why: r"agreement in a single row says nothing about the other seven rows; all eight must be compared.",
            },
        ],
    }
}

fn negate_parity() -> Puzzle {
    Puzzle {
        id: "negate-parity",
        title: "Negating “both even or both odd”",
        claim: r"Let $A(x) \equiv$ “$x$ is even”. Then $\sim([A(m) \wedge A(n)] \vee [\sim A(m) \wedge \sim A(n)]) \equiv [\sim A(m) \vee \sim A(n)] \wedge [A(m) \vee A(n)]$.",
        cite: Some(Cite::section(SECTION, 41)),
        steps: vec![
            Step {
                id: "name",
                text: r"Let $A(x)$ mean “$x$ is even”, so that $\sim A(x)$ means “$x$ is not even”.",
                after: &[],
            },
            Step {
                id: "write",
                text: r"Writing “odd” as “not even”, “$m$ and $n$ are both even or both odd” is $[A(m) \wedge A(n)] \vee [\sim A(m) \wedge \sim A(n)]$.",
                after: &["name"],
            },
            Step {
                id: "outer",
                text: r"Negate it and apply De Morgan to the outer $\vee$: the result is $\sim[A(m) \wedge A(n)] \wedge \sim[\sim A(m) \wedge \sim A(n)]$.",
                after: &["write"],
            },
            Step {
                id: "first",
                text: r"De Morgan on the first bracket: $\sim[A(m) \wedge A(n)] \equiv \sim A(m) \vee \sim A(n)$.",
                after: &["outer"],
            },
            Step {
                id: "second",
                text: r"De Morgan on the second bracket: $\sim[\sim A(m) \wedge \sim A(n)] \equiv \sim\sim A(m) \vee \sim\sim A(n)$.",
                after: &["outer"],
            },
            Step {
                id: "double",
                text: r"Double negation gives $\sim\sim A(m) \equiv A(m)$ and $\sim\sim A(n) \equiv A(n)$, so the second bracket is $A(m) \vee A(n)$.",
                after: &["second"],
            },
            Step {
                id: "assemble",
                text: r"Joining the two brackets by $\wedge$ gives $[\sim A(m) \vee \sim A(n)] \wedge [A(m) \vee A(n)]$.",
                after: &["first", "double"],
            },
            Step {
                id: "read",
                text: r"Read back: at least one of $m, n$ is not even and at least one is even, so one of them is odd and the other is even.",
                after: &["assemble"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "and-and",
                text: r"$\sim[A(m) \wedge A(n)] \equiv \sim A(m) \wedge \sim A(n)$.",
                why: r"De Morgan changes the connective: the negation of an $\wedge$ is an $\vee$ of the negations. If $A(m)$ is T and $A(n)$ is F, the left side is T but the right side is F.",
            },
            Distractor {
                id: "or-or",
                text: r"The negation of $X \vee Y$ is $\sim X \vee \sim Y$.",
                why: r"$X \vee Y$ is false only when both $X$ and $Y$ are false, so its negation is $\sim X \wedge \sim Y$. With $X$ T and $Y$ F, $\sim(X \vee Y)$ is F while $\sim X \vee \sim Y$ is T.",
            },
            Distractor {
                id: "swap",
                text: r"Negating swaps “even” and “odd” inside each atom, giving $[\sim A(m) \wedge \sim A(n)] \vee [A(m) \wedge A(n)]$.",
                why: r"that is the original statement with its two halves exchanged, so it is equivalent to the original, not to its negation: it is true when both are even.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice
// ---------------------------------------------------------------------------

const TRIPLES: [[char; 3]; 3] = [['P', 'Q', 'R'], ['X', 'Y', 'Z'], ['A', 'B', 'C']];

fn atom(rng: &mut Rng, vs: &[char]) -> Expr {
    let c = rng.pick(vs).copied().unwrap_or('P');
    if rng.index(3) == 0 {
        Expr::not(Expr::var(c))
    } else {
        Expr::var(c)
    }
}

/// A random formula of depth at most `depth` over `vs`.
fn rand_expr(rng: &mut Rng, vs: &[char], depth: u32) -> Expr {
    if depth == 0 || (depth < 3 && rng.index(3) == 0) {
        return atom(rng, vs);
    }
    match rng.index(7) {
        0 => {
            let s = rand_expr(rng, vs, depth - 1);
            if matches!(s, Expr::Not(_)) {
                s
            } else {
                Expr::not(s)
            }
        }
        1 | 2 => Expr::and(rand_expr(rng, vs, depth - 1), rand_expr(rng, vs, depth - 1)),
        3 | 4 => Expr::or(rand_expr(rng, vs, depth - 1), rand_expr(rng, vs, depth - 1)),
        5 => Expr::implies(rand_expr(rng, vs, depth - 1), rand_expr(rng, vs, depth - 1)),
        _ => Expr::iff(rand_expr(rng, vs, depth - 1), rand_expr(rng, vs, depth - 1)),
    }
}

/// A node that makes the exercise pointless: `A ∧ A`, `A ⇒ A`, `A ∨ ∼A`, `∼A ⇔ A`, ...
fn degenerate(e: &Expr) -> bool {
    match e {
        Expr::Not(x) => degenerate(x),
        Expr::Bin(_, l, r) => {
            **l == **r
                || matches!(&**l, Expr::Not(x) if **x == **r)
                || matches!(&**r, Expr::Not(x) if **x == **l)
                || degenerate(l)
                || degenerate(r)
        }
        _ => false,
    }
}

/// A random formula using exactly the variables `vs` (2 or 3 of them), depth at most 3,
/// without trivial parts and with both T and F rows.
fn target_formula(rng: &mut Rng, vs: &[char]) -> Expr {
    for _ in 0..4000 {
        let e = rand_expr(rng, vs, 3);
        if vars(&e).len() == vs.len()
            && e.size() >= 5
            && !degenerate(&e)
            && matches!(classify(&e), Class::Neither { .. })
        {
            return e;
        }
    }
    let v = |i: usize| Expr::var(vs.get(i).copied().unwrap_or('P'));
    let tail = if vs.len() > 2 {
        Expr::or(v(1), v(2))
    } else {
        v(1)
    };
    Expr::implies(v(0), tail)
}

fn tex(e: &Expr) -> String {
    crate::engine::print::to_tex(e, Mode::Logic)
}

fn assignment_tex(a: &[(char, bool)]) -> String {
    a.iter()
        .map(|(c, b)| format!("{c} = {}", tf(*b)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn fallback_question() -> Question {
    Question {
        prompt: r"Is $P \vee \sim P$ true in every row of its truth table?".to_string(),
        kind: QuestionKind::TrueFalse { answer: true },
        explanation: r"If $P$ is T the statement is T, and if $P$ is F then $\sim P$ is T, so the statement is true in both rows.".to_string(),
    }
}

fn gen_fill_table(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let triple = TRIPLES[rng.index(TRIPLES.len())];
    let nv = if rng.coin() { 2 } else { 3 };
    let vs = &triple[..nv];
    let e = target_formula(&mut rng, vs);
    let Ok(t) = truth_table(&e, RowOrder::Standard) else {
        return fallback_question();
    };
    let answer: BTreeSet<i64> = t
        .target()
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i as i64 + 1)
        .collect();
    let names = vs
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    // Show one row's evaluation: the first row where the statement is false, else row 1.
    let focus = t.target().iter().position(|b| !*b).unwrap_or(0);
    let trace = t
        .rows
        .get(focus)
        .map(|r| {
            let parts = t
                .columns
                .iter()
                .zip(&r.values)
                .map(|(c, v)| format!("${}$ is {}", c.tex, tf(*v)))
                .collect::<Vec<_>>()
                .join("; ");
            format!(
                "In row {} ($ {} $) the parts evaluate to: {}.",
                focus + 1,
                assignment_tex(&r.assignment),
                parts
            )
        })
        .unwrap_or_default();
    Question {
        prompt: format!(
            "Consider the compound statement ${}$ built from statements ${}$. The rows below list every assignment of T and F, numbered in order. In which rows is the statement true? Type the row numbers as a set.$${}$$",
            tex(&e),
            names,
            array_tex(&t, true, false)
        ),
        kind: QuestionKind::SetAnswer { answer },
        explanation: format!(
            "Fill the table column by column, innermost parts first. {trace} All rows:$${}$$",
            array_tex(&t, true, true)
        ),
    }
}

/// Pairs (left, right) of formulas over placeholders X, Y, Z. Whether a pair is
/// equivalent is always decided by the engine; the split only steers the mix.
const VALID_PAIRS: [(&str, &str); 11] = [
    ("X ⇒ Y", "∼Y ⇒ ∼X"),
    ("X ⇒ Y", "∼X ∨ Y"),
    ("∼(X ∧ Y)", "∼X ∨ ∼Y"),
    ("∼(X ∨ Y)", "∼X ∧ ∼Y"),
    ("X ∨ (Y ∧ Z)", "(X ∨ Y) ∧ (X ∨ Z)"),
    ("X ∧ (Y ∨ Z)", "(X ∧ Y) ∨ (X ∧ Z)"),
    ("X ⇔ Y", "(X ⇒ Y) ∧ (Y ⇒ X)"),
    ("X ⇒ (Y ∧ Z)", "(X ⇒ Y) ∧ (X ⇒ Z)"),
    ("(X ∨ Y) ⇒ Z", "(X ⇒ Z) ∧ (Y ⇒ Z)"),
    ("X ⇒ (Y ⇒ Z)", "(X ∧ Y) ⇒ Z"),
    ("∼(X ⇒ Y)", "X ∧ ∼Y"),
];

const INVALID_PAIRS: [(&str, &str); 10] = [
    ("X ⇒ Y", "Y ⇒ X"),
    ("X ⇒ Y", "∼X ⇒ ∼Y"),
    ("∼(X ∧ Y)", "∼X ∧ ∼Y"),
    ("∼(X ∨ Y)", "∼X ∨ ∼Y"),
    ("X ∨ (Y ∧ Z)", "(X ∨ Y) ∧ Z"),
    ("X ∧ (Y ∨ Z)", "(X ∧ Y) ∨ Z"),
    ("(X ∨ Y) ⇒ Z", "(X ⇒ Z) ∨ (Y ⇒ Z)"),
    ("X ⇒ (Y ⇒ Z)", "(X ⇒ Y) ⇒ Z"),
    ("X ⇔ Y", "(X ⇒ Y) ∨ (Y ⇒ X)"),
    ("∼(X ⇒ Y)", "∼X ⇒ ∼Y"),
];

/// Instantiates a template pair with three letters (the order of letters is shuffled).
fn instantiate(t: (&str, &str), l: [char; 3]) -> Option<(Expr, Expr)> {
    let sub = |s: &str| -> String {
        s.chars()
            .map(|c| match c {
                'X' => l[0],
                'Y' => l[1],
                'Z' => l[2],
                _ => c,
            })
            .collect()
    };
    Some((
        parse(&sub(t.0), Mode::Logic).ok()?,
        parse(&sub(t.1), Mode::Logic).ok()?,
    ))
}

fn pick_pair(rng: &mut Rng, valid: bool) -> Option<(Expr, Expr)> {
    let list: &[(&str, &str)] = if valid { &VALID_PAIRS } else { &INVALID_PAIRS };
    let mut l = TRIPLES[rng.index(TRIPLES.len())];
    rng.shuffle(&mut l);
    let (a, b) = *rng.pick(list)?;
    let (x, y) = instantiate((a, b), l)?;
    Some(if rng.coin() { (x, y) } else { (y, x) })
}

fn union_vars(a: &Expr, b: &Expr) -> Vec<char> {
    let mut v = vars(a);
    v.extend(vars(b));
    v.sort_unstable();
    v.dedup();
    v
}

fn gen_equivalent(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let want_valid = rng.coin();
    let Some((l, r)) = pick_pair(&mut rng, want_valid) else {
        return fallback_question();
    };
    let vs = union_vars(&l, &r);
    let (mut differ, mut agree) = (Vec::new(), Vec::new());
    let mut shown_diff = 0usize;
    for bits in rows(vs.len(), RowOrder::Standard) {
        let a: Vec<(char, bool)> = vs.iter().copied().zip(bits).collect();
        let (x, y) = (eval(&l, &a), eval(&r, &a));
        if x == y {
            agree.push(a);
        } else {
            differ.push((a, x, y));
        }
    }
    // The engine decides which case we are in.
    let same = matches!(equivalent(&l, &r), Equivalence::Same);
    rng.shuffle(&mut agree);
    let wrong_rows = |rows: &[Vec<(char, bool)>], k: usize| -> Vec<String> {
        rows.iter()
            .take(k)
            .map(|a| format!("Not equivalent: they disagree when ${}$", assignment_tex(a)))
            .collect()
    };
    let equal_option = "They are equivalent".to_string();
    let mut options: Vec<String>;
    let correct_text: String;
    if same {
        options = vec![equal_option.clone()];
        options.extend(wrong_rows(&agree, 3));
        correct_text = equal_option;
    } else {
        let k = rng.index(differ.len().max(1));
        shown_diff = k;
        let (a, ..) = differ.get(k).cloned().unwrap_or_default();
        correct_text = format!(
            "Not equivalent: they disagree when ${}$",
            assignment_tex(&a)
        );
        options = vec![equal_option, correct_text.clone()];
        options.extend(wrong_rows(&agree, 2));
    }
    rng.shuffle(&mut options);
    let correct = options.iter().position(|o| *o == correct_text).unwrap_or(0);

    // Comparison table: inputs | left | right.
    let mut spec = "c".repeat(vs.len());
    spec.push_str("|cc");
    let mut cmp = format!(
        r"\begin{{array}}{{{spec}}} {} & {} & {} \\ \hline ",
        vs.iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" & "),
        tex(&l),
        tex(&r)
    );
    let body: Vec<String> = rows(vs.len(), RowOrder::Standard)
        .into_iter()
        .map(|bits| {
            let a: Vec<(char, bool)> = vs.iter().copied().zip(bits.iter().copied()).collect();
            let mut cells: Vec<&str> = bits.iter().map(|b| tf(*b)).collect();
            cells.push(tf(eval(&l, &a)));
            cells.push(tf(eval(&r, &a)));
            cells.join(" & ")
        })
        .collect();
    cmp.push_str(&body.join(r" \\ "));
    cmp.push_str(r" \end{array}");
    let explanation = if same {
        format!(
            "The two columns agree in every row, so the statements have the same truth table and are logically equivalent.$${cmp}$$"
        )
    } else {
        let (a, x, y) = differ.get(shown_diff).cloned().unwrap_or_default();
        format!(
            "The columns differ, so the statements are not equivalent. For example, when ${}$ the left side is {} and the right side is {}.$${cmp}$$",
            assignment_tex(&a),
            tf(x),
            tf(y)
        )
    };
    Question {
        prompt: format!(
            "Are ${}$ and ${}$ logically equivalent (do they have the same truth table)? If not, choose an assignment of T and F on which they take different values.",
            tex(&l),
            tex(&r)
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation,
    }
}

fn gen_classify(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let triple = TRIPLES[rng.index(TRIPLES.len())];
    let e = match rng.index(4) {
        0 => pick_pair(&mut rng, true).map(|(a, b)| Expr::iff(a, b)),
        1 => pick_pair(&mut rng, true).map(|(a, b)| Expr::and(a, Expr::not(b))),
        2 => pick_pair(&mut rng, false).map(|(a, b)| Expr::iff(a, b)),
        _ => {
            let nv = if rng.coin() { 2 } else { 3 };
            Some(target_formula(&mut rng, &triple[..nv]))
        }
    };
    let Some(e) = e else {
        return fallback_question();
    };
    let Ok(t) = truth_table(&e, RowOrder::Standard) else {
        return fallback_question();
    };
    let options = vec![
        "A tautology".to_string(),
        "A contradiction".to_string(),
        "Neither".to_string(),
    ];
    let (correct, verdict) = match classify(&e) {
        Class::Tautology => (0, "Every row of the last column is T, so it is a tautology.".to_string()),
        Class::Contradiction => (
            1,
            "Every row of the last column is F, so it is a contradiction.".to_string(),
        ),
        Class::Neither { true_at, false_at } => (
            2,
            format!(
                "The last column contains both values: T when ${}$, and F when ${}$. So it is neither a tautology nor a contradiction.",
                assignment_tex(&true_at),
                assignment_tex(&false_at)
            ),
        ),
        Class::TooManyVars { .. } => return fallback_question(),
    };
    Question {
        prompt: format!(
            "Is ${}$ a tautology (true in every row), a contradiction (false in every row), or neither?",
            tex(&e)
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation: format!("{verdict}$${}$$", array_tex(&t, false, true)),
    }
}

// ---------------------------------------------------------------------------
// P1: puzzle 3, implication-family practice, sentence-kind practice
// ---------------------------------------------------------------------------

fn contrapositive_square() -> Puzzle {
    Puzzle {
        id: "square-even-contrapositive",
        title: "If a² is even then a is even, by the contrapositive",
        claim: r"For every integer $a$: if $a^2$ is even, then $a$ is even.",
        cite: Some(Cite::item(SECTION, "Exercise 1.5.1.11", 43)),
        steps: vec![
            Step {
                id: "goal",
                text: r"We must prove: for an integer $a$, “$a^2$ is even” $\Rightarrow$ “$a$ is even”.",
                after: &[],
            },
            Step {
                id: "contra",
                text: r"An implication has the same truth table as its contrapositive, so it is enough to prove “$a$ is not even” $\Rightarrow$ “$a^2$ is not even”.",
                after: &["goal"],
            },
            Step {
                id: "dichotomy",
                text: r"Every integer is even or odd, and none is both, so for an integer “not even” means “odd” (Propositions 4.1.0.5 and 2.2.0.14, proved later in the notes).",
                after: &["goal"],
            },
            Step {
                id: "suppose",
                text: r"Suppose $a$ is not even; by the previous remark, $a$ is odd.",
                after: &["contra", "dichotomy"],
            },
            Step {
                id: "square",
                text: r"The square of an odd integer is odd (Proposition 1.2.0.5), so $a^2$ is odd.",
                after: &["suppose"],
            },
            Step {
                id: "not-even",
                text: r"Since no integer is both odd and even, $a^2$ is not even.",
                after: &["square", "dichotomy"],
            },
            Step {
                id: "conclude",
                text: r"The contrapositive is proved, so the original implication holds: if $a^2$ is even, then $a$ is even.",
                after: &["not-even"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "converse",
                text: r"Suppose $a$ is even, say $a = 2k$; then $a^2 = 4k^2 = 2(2k^2)$ is even.",
                why: r"this proves “$a$ even $\Rightarrow$ $a^2$ even”, which is the converse of the statement we need. A converse does not have the truth table of the original, so proving it proves nothing here.",
            },
            Distractor {
                id: "swap-negation",
                text: r"The contrapositive of “$a^2$ even $\Rightarrow$ $a$ even” is “$a^2$ not even $\Rightarrow$ $a$ not even”.",
                why: r"that statement negates both parts but keeps their order, so it is the notes' “negation” $\sim X \Rightarrow \sim Y$, which has the table of the converse. The contrapositive swaps the parts as well: “$a$ not even $\Rightarrow$ $a^2$ not even”.",
            },
        ],
    }
}

/// A role-and-options description of a "which one is it?" question. Kept separate from the
/// text so that a test can check the options with the engine.
pub(crate) struct FamilyPick {
    pub original: Expr,
    pub role: Role,
    pub options: Vec<Expr>,
    pub correct: usize,
}

const FAMILY_X: [&str; 4] = ["{a}", "{b}", "{a} ∧ {b}", "{a} ∨ {b}"];
const FAMILY_Y: [&str; 4] = ["{c}", "{b} ∨ {c}", "{c} ∧ {d}", "{d}"];

fn fill_letters(template: &str, l: &[char; 4]) -> String {
    template
        .replace("{a}", &l[0].to_string())
        .replace("{b}", &l[1].to_string())
        .replace("{c}", &l[2].to_string())
        .replace("{d}", &l[3].to_string())
}

pub(crate) fn family_pick(seed: u64) -> Option<FamilyPick> {
    let mut rng = Rng::new(seed.wrapping_add(4000));
    let sets = [
        ['P', 'Q', 'R', 'S'],
        ['K', 'L', 'M', 'N'],
        ['A', 'B', 'C', 'D'],
    ];
    let letters = sets[rng.index(sets.len())];
    let x = parse(
        &fill_letters(FAMILY_X[rng.index(FAMILY_X.len())], &letters),
        Mode::Logic,
    )
    .ok()?;
    let y_template = FAMILY_Y[rng.index(FAMILY_Y.len())];
    let y = parse(&fill_letters(y_template, &letters), Mode::Logic).ok()?;
    let original = Expr::implies(x.clone(), y.clone());
    let fam = implication_family(&original).ok()?;
    let role = [
        Role::Converse,
        Role::Contrapositive,
        Role::NotesNegation,
        Role::TrueNegation,
    ][rng.index(4)];
    let target = match role {
        Role::Converse => fam.converse.clone(),
        Role::Contrapositive => fam.contrapositive.clone(),
        Role::NotesNegation => fam.notes_negation.clone(),
        _ => fam.true_negation.clone(),
    };
    // Distractors: the other relatives (only those that are NOT equivalent to the target,
    // so there is one correct choice) and two plausible mis-writings.
    let mut pool = vec![
        fam.converse.clone(),
        fam.contrapositive.clone(),
        fam.notes_negation.clone(),
        fam.true_negation.clone(),
        Expr::implies(x.clone(), Expr::not(y.clone())),
        Expr::implies(Expr::not(x.clone()), y.clone()),
        Expr::or(Expr::not(x), y),
    ];
    rng.shuffle(&mut pool);
    let mut options = vec![target.clone()];
    for cand in pool {
        if options.len() == 4 {
            break;
        }
        let differs = matches!(equivalent(&cand, &target), Equivalence::Differ { .. });
        let fresh = options.iter().all(|o| *o != cand && tex(o) != tex(&cand));
        if differs && fresh {
            options.push(cand);
        }
    }
    if options.len() < 4 {
        return None;
    }
    rng.shuffle(&mut options);
    let correct = options.iter().position(|o| *o == target)?;
    Some(FamilyPick {
        original,
        role,
        options,
        correct,
    })
}

fn gen_family_pick(seed: u64) -> Question {
    let Some(pk) = family_pick(seed) else {
        return fallback_question();
    };
    let o = tex(&pk.original);
    let (what, why) = match pk.role {
        Role::Converse => (
            "the converse".to_string(),
            r"The converse swaps the two parts of the implication: $Y \Rightarrow X$. It is not equivalent to the original, but it has the same truth table as the notes' “negation” $\sim X \Rightarrow \sim Y$, which is why that statement is not among the choices.".to_string(),
        ),
        Role::Contrapositive => (
            "the contrapositive".to_string(),
            r"The contrapositive swaps the two parts and negates both: $\sim Y \Rightarrow \sim X$. It has the same truth table as the original, so the two are logically equivalent.".to_string(),
        ),
        Role::NotesNegation => (
            r"the notes' “negation” (the statement many books call the inverse)".to_string(),
            r"The notes' “negation” of $X \Rightarrow Y$ negates both parts and keeps their order: $\sim X \Rightarrow \sim Y$. It has the same truth table as the converse, so the converse is not among the choices. It is not the logical negation $\sim(X \Rightarrow Y)$.".to_string(),
        ),
        _ => (
            r"the logical negation $\sim(X \Rightarrow Y)$, written without a leading $\sim$".to_string(),
            r"The implication $X \Rightarrow Y$ is false only when $X$ is true and $Y$ is false, so its negation is true exactly then: $X \wedge \sim Y$.".to_string(),
        ),
    };
    let correct_tex = pk.options.get(pk.correct).map(tex).unwrap_or_default();
    Question {
        prompt: format!("Here $X \\Rightarrow Y$ is ${o}$. Which statement is {what} of it?"),
        kind: QuestionKind::MultipleChoice {
            options: pk.options.iter().map(|e| format!("${}$", tex(e))).collect(),
            correct: pk.correct,
        },
        explanation: format!("{why} Here it is ${correct_tex}$."),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SentenceKind {
    Statement,
    Predicate,
    Question,
    Command,
    Opinion,
    Nonsense,
}

const SENTENCE_KINDS: [(SentenceKind, &str); 6] = [
    (SentenceKind::Statement, "A statement"),
    (SentenceKind::Predicate, "A predicate"),
    (SentenceKind::Question, "A question"),
    (SentenceKind::Command, "A command"),
    (SentenceKind::Opinion, "An opinion"),
    (SentenceKind::Nonsense, "Nonsense"),
];

/// Curated sentences (TeX allowed in `$...$`); each belongs to exactly one kind.
const SENTENCES: [(SentenceKind, &str); 32] = [
    (
        SentenceKind::Statement,
        "The number $91$ is divisible by $7$.",
    ),
    (SentenceKind::Statement, "Every multiple of $6$ is even."),
    (SentenceKind::Statement, "The number $51$ is prime."),
    (
        SentenceKind::Statement,
        "The sum of two odd integers is odd.",
    ),
    (SentenceKind::Statement, "$0$ is a natural number."),
    (SentenceKind::Statement, "$7 + 8 = 15$."),
    (
        SentenceKind::Statement,
        "The square of every integer is nonnegative.",
    ),
    (
        SentenceKind::Statement,
        "There are exactly four primes below $10$.",
    ),
    (SentenceKind::Predicate, "$x^2 = 49$."),
    (SentenceKind::Predicate, "$n$ is divisible by $5$."),
    (SentenceKind::Predicate, "$y + 4 > 10$."),
    (SentenceKind::Predicate, "$m$ is a prime number."),
    (SentenceKind::Predicate, "$k$ lies between $3$ and $8$."),
    (SentenceKind::Question, "Is $51$ a prime number?"),
    (
        SentenceKind::Question,
        "How many even numbers lie between $1$ and $20$?",
    ),
    (SentenceKind::Question, "Which integers divide $24$?"),
    (SentenceKind::Question, "Does $7$ divide $343$?"),
    (SentenceKind::Command, "Factor $84$ into primes."),
    (
        SentenceKind::Command,
        "Show that the sum of two even integers is even.",
    ),
    (SentenceKind::Command, "List the divisors of $30$."),
    (
        SentenceKind::Command,
        "Draw the truth table of $P \\wedge Q$.",
    ),
    (
        SentenceKind::Opinion,
        "Truth tables are the most elegant tool in logic.",
    ),
    (
        SentenceKind::Opinion,
        "The number $7$ is luckier than $13$.",
    ),
    (
        SentenceKind::Opinion,
        "Proofs by contradiction are more satisfying than direct proofs.",
    ),
    (SentenceKind::Opinion, "Seven is a beautiful number."),
    (
        SentenceKind::Nonsense,
        "Prime the over tabulates divisible.",
    ),
    (SentenceKind::Nonsense, "Blorp the zindle quarmly."),
    (SentenceKind::Nonsense, "If seventeen then wherever and."),
    (
        SentenceKind::Nonsense,
        "Therefore of both implies sideways.",
    ),
    (SentenceKind::Statement, "Every integer is even or odd."),
    (SentenceKind::Predicate, "$z$ is an even integer."),
    (
        SentenceKind::Opinion,
        "Mathematics is more fun on rainy days.",
    ),
];

fn gen_sentence_kind(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(5000));
    // Walk the bank in a seed-dependent order; consecutive seeds give different kinds.
    let (kind, sentence) = SENTENCES[(seed as usize).wrapping_mul(7) % SENTENCES.len()];
    let mut options: Vec<(SentenceKind, &str)> = SENTENCE_KINDS.to_vec();
    rng.shuffle(&mut options);
    let correct = options.iter().position(|(k, _)| *k == kind).unwrap_or(0);
    let why = match kind {
        SentenceKind::Statement => {
            r"It is definitely true or definitely false (whichever it is, and whoever reads it), so it is a statement."
        }
        SentenceKind::Predicate => {
            r"It contains a variable and becomes a statement as soon as a value is substituted for it, so it is a predicate, not yet a statement."
        }
        SentenceKind::Question => {
            r"It asks something instead of asserting something, so it is neither true nor false."
        }
        SentenceKind::Command => r"It tells the reader to do something, so it has no truth value.",
        SentenceKind::Opinion => {
            r"Whether it holds depends on taste, so it is not definitely true or false."
        }
        SentenceKind::Nonsense => {
            r"The words do not form a meaningful sentence, so there is nothing to be true or false."
        }
    };
    Question {
        prompt: format!("What kind of sentence is this? “{sentence}”"),
        kind: QuestionKind::MultipleChoice {
            options: options.iter().map(|(_, t)| t.to_string()).collect(),
            correct,
        },
        explanation: why.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }

    #[test]
    fn stated_facts_hold() {
        let same = |a: &str, b: &str| equivalent(&p(a), &p(b)) == Equivalence::Same;
        assert!(same("A ∨ (B ∧ C)", "(A ∨ B) ∧ (A ∨ C)"));
        assert!(same("X ⇒ Y", "∼Y ⇒ ∼X"));
        assert!(!same("X ⇒ Y", "Y ⇒ X"));
        assert!(!same("X ⇒ Y", "∼X ⇒ ∼Y"));
        assert!(same("Y ⇒ X", "∼X ⇒ ∼Y"));
        assert!(same("∼(X ∧ Y)", "∼X ∨ ∼Y"));
        assert!(same("∼(X ∨ Y)", "∼X ∧ ∼Y"));
        assert!(same("∼(∼X)", "X"));
        assert!(same("∼(X ⇒ Y)", "X ∧ ∼Y"));
        assert!(!same("∼(X ⇒ Y)", "∼X ⇒ ∼Y"));
        assert!(same("X ⇔ Y", "(X ⇒ Y) ∧ (Y ⇒ X)"));
        assert!(same("∼((A ∧ B) ∨ (∼A ∧ ∼B))", "(∼A ∨ ∼B) ∧ (A ∨ B)"));
        assert_eq!(classify(&p("(X ⇒ Y) ⇔ (∼Y ⇒ ∼X)")), Class::Tautology);
        assert_eq!(classify(&p("X ∧ ∼X")), Class::Contradiction);
        let fam = implication_family(&p("X ⇒ Y")).unwrap();
        assert_eq!(
            equivalent(&fam.converse, &fam.notes_negation),
            Equivalence::Same
        );
    }

    #[test]
    fn template_pairs_are_what_they_claim() {
        for (a, b) in VALID_PAIRS {
            let (x, y) = instantiate((a, b), ['P', 'Q', 'R']).unwrap();
            assert_eq!(equivalent(&x, &y), Equivalence::Same, "{a} / {b}");
        }
        for (a, b) in INVALID_PAIRS {
            let (x, y) = instantiate((a, b), ['P', 'Q', 'R']).unwrap();
            assert_ne!(equivalent(&x, &y), Equivalence::Same, "{a} / {b}");
        }
    }

    #[test]
    fn lesson_tables_match_the_notes() {
        let col = |f: &str, o: RowOrder| -> String {
            table_of(f, o)
                .unwrap()
                .target()
                .iter()
                .map(|b| tf(*b))
                .collect()
        };
        assert_eq!(col("X ∨ Y", RowOrder::Standard), "TTTF");
        assert_eq!(col("X ⇒ Y", RowOrder::Standard), "TFTT");
        assert_eq!(col("(X ⇒ Y) ∧ (Y ⇒ X)", RowOrder::Standard), "TFFT");
        assert_eq!(col("Y ⇒ X", RowOrder::Standard), "TTFT");
        // Notes p. 39 (rows TTT, TTF, TFT, FTT, TFF, FFT, FTF, FFF).
        assert_eq!(col("A ∨ (B ∧ C)", RowOrder::Notes), "TTTTTFFF");
        assert_eq!(col("(A ∨ B) ∧ (A ∨ C)", RowOrder::Notes), "TTTTTFFF");
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let d = distributive_law();
        assert!(
            d.check(&["list", "ab", "ac", "right", "bc", "left", "compare", "conclude"])
                .solved
        );
        assert!(!d.check(&["list", "only-a-true"]).solved);
        assert!(!d.check(&["conclude", "list"]).solved);
        let n = negate_parity();
        assert!(
            n.check(&["name", "write", "outer", "second", "double", "first", "assemble", "read"])
                .solved
        );
        assert!(!n.check(&["name", "and-and"]).solved);
        for pz in [d, n] {
            assert!((5..=9).contains(&pz.steps.len()));
        }
    }

    #[test]
    fn generators_are_consistent() {
        let mut kinds = vec![BTreeSet::new(); section().practice.len()];
        for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
            for (i, g) in section().practice.into_iter().enumerate() {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                assert!(
                    !q.grade_text("zzz").correct
                        || matches!(q.kind, QuestionKind::TrueFalse { .. })
                );
                for t in q.texts() {
                    assert_eq!(t.matches('$').count() % 2, 0, "{} {seed}: {t}", g.id);
                }
                match &q.kind {
                    QuestionKind::MultipleChoice { options, correct } => {
                        let distinct: BTreeSet<_> = options.iter().collect();
                        assert_eq!(distinct.len(), options.len(), "{} {seed}", g.id);
                        assert!(options.len() >= 3 && *correct < options.len());
                        kinds[i].insert(options[*correct].clone());
                    }
                    QuestionKind::SetAnswer { answer } => {
                        assert!(answer.iter().all(|r| (1..=8).contains(r)));
                        kinds[i].insert(format!("{}", answer.len()));
                    }
                    _ => panic!("fallback used: {} {seed}", g.id),
                }
            }
        }
        // Variety: several different answers per generator.
        assert!(kinds.iter().all(|k| k.len() >= 3), "{kinds:?}");
    }

    #[test]
    fn practice_covers_all_classes() {
        let mut seen = BTreeSet::new();
        for seed in 0..200 {
            if let QuestionKind::MultipleChoice { correct, .. } = gen_classify(seed).kind {
                seen.insert(correct);
            }
        }
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn contrapositive_square_puzzle() {
        let z = contrapositive_square();
        assert_eq!(z.steps.len(), 7);
        assert!(
            z.check(&[
                "goal",
                "dichotomy",
                "contra",
                "suppose",
                "square",
                "not-even",
                "conclude"
            ])
            .solved
        );
        assert!(!z.check(&["goal", "contra", "converse"]).solved);
        assert!(
            !z.check(&["goal", "contra", "suppose", "square", "not-even", "conclude"])
                .solved
        );
    }

    #[test]
    fn family_pick_has_exactly_one_right_option() {
        let mut roles = BTreeSet::new();
        for seed in 0..400 {
            let pk = family_pick(seed).expect("always builds");
            let fam = implication_family(&pk.original).unwrap();
            let target = &pk.options[pk.correct];
            let expect = match pk.role {
                Role::Converse => &fam.converse,
                Role::Contrapositive => &fam.contrapositive,
                Role::NotesNegation => &fam.notes_negation,
                _ => &fam.true_negation,
            };
            assert_eq!(target, expect);
            assert_eq!(pk.options.len(), 4);
            roles.insert(pk.role.key());
            // no other option has the same truth table as the right one
            for (i, o) in pk.options.iter().enumerate() {
                if i != pk.correct {
                    assert!(
                        matches!(equivalent(o, target), Equivalence::Differ { .. }),
                        "seed {seed}"
                    );
                }
            }
        }
        assert_eq!(roles.len(), 4);
    }

    #[test]
    fn sentence_bank_covers_every_kind_and_every_sentence_is_reached() {
        for (k, _) in SENTENCE_KINDS {
            assert!(
                SENTENCES.iter().filter(|(x, _)| *x == k).count() >= 4,
                "{k:?}"
            );
        }
        let seen: BTreeSet<String> = (0..64).map(|s| gen_sentence_kind(s).prompt).collect();
        assert_eq!(seen.len(), SENTENCES.len());
        for (_, t) in SENTENCES {
            assert_eq!(t.matches('$').count() % 2, 0, "{t}");
        }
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
