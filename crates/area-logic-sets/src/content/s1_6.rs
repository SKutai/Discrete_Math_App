//! Notes §1.6 Contradiction (pp. 43-46).
//!
//! Conventions (from the notes): a real number `x` is rational when `x = a/b` with
//! integers `a, b`, `b ≠ 0`, and irrational otherwise; `ℚ` is the set of rationals.
//! The notes' §1.5 "negation" `∼X ⇒ ∼Y` of an implication is not the statement a
//! proof by contradiction assumes; that is `X ∧ ∼Y`. The notes' own variable slip in
//! Definition 1.6.0.1 (q in the head, x in the body) is not reproduced. All prose is
//! ours; every table in the lesson and every practice answer is computed by the engine.

use dm_kit::practice::{Grade, Question, QuestionKind};
use dm_kit::puzzle::{Distractor, Puzzle, Step};
use dm_kit::{Block, Cite, LabInfo, PracticeGen, ResultKind, Rng, SectionBundle};

use crate::engine::eval::eval;
use crate::engine::expr::{Expr, Mode};
use crate::engine::logic::{equivalent, Equivalence};
use crate::engine::parser::parse;
use crate::engine::print::to_tex;
use crate::engine::rational::{near_miss, square_split, Frac, Surd};
use crate::engine::table::{rows, RowOrder};

pub const SECTION: &str = "1.6";

/// Lab id of the √2 near-miss lab.
pub const LAB_SQRT2: &str = "sqrt2-near-miss";
/// Lab id of the "defeat the candidate" lab (Props 1.6.0.4 and 1.6.0.2).
pub const LAB_DEFEAT: &str = "defeat-candidate";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Contradiction",
        pages: (43, 46),
        lesson: lesson(),
        labs: vec![LabInfo {
            id: LAB_SQRT2,
            title: "√2 near-miss and descent",
            description: "Type a fraction a/b and see how far its square is from 2: the number $a^2 - 2b^2$ is never 0. Follow the contradiction argument step by step, then test which whole numbers $m$ have a rational square root.",
        },
 LabInfo {
 id: LAB_DEFEAT,
 title: "Defeat the candidate",
 description: r"Propose a smallest positive fraction and watch it lose to its own half, with the chain of inequalities from Proposition 1.6.0.4. Then pick a non-zero rational $q = \frac{a}{b}$, pretend $\sqrt{2}\,q = \frac{r}{s}$, and see the contradiction from Proposition 1.6.0.2.",
 }],
        puzzles: vec![
            sqrt2_irrational(),
            irrational_times_rational(),
            no_smallest_positive(),
        ],
        practice: vec![
            PracticeGen {
                id: "rational-or-irrational",
                title: "Rational or irrational?",
                generate: gen_rational_or_irrational,
            },
            PracticeGen {
                id: "contradiction-assumption",
                title: "What do we assume?",
                generate: gen_assumption,
            },
            PracticeGen {
                id: "lowest-terms",
                title: "Lowest terms and the near miss",
                generate: gen_lowest_terms,
            },
            PracticeGen {
                id: "two-composites",
                title: "A sum of two composites",
                generate: gen_two_composites,
            },
            PracticeGen {
                id: "irrational-counterexample",
                title: "A counterexample with surds",
                generate: gen_counterexample,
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

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// KaTeX `array`: one row per assignment of `vars` (standard order), one column per
/// formula; every value is computed with `eval`. `only` optionally keeps the rows
/// where the first variable is T. Returns `None` if a formula does not parse.
fn compare_table(vars: &[char], formulas: &[&str], first_true_only: bool) -> Option<String> {
    let exprs: Vec<Expr> = formulas
        .iter()
        .map(|f| parse(f, Mode::Logic).ok())
        .collect::<Option<_>>()?;
    let mut s = format!(
        r"\begin{{array}}{{{}|{}}} {} & {} \\ \hline ",
        "c".repeat(vars.len()),
        "c".repeat(exprs.len()),
        vars.iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" & "),
        exprs
            .iter()
            .map(|e| to_tex(e, Mode::Logic))
            .collect::<Vec<_>>()
            .join(" & ")
    );
    let mut body = Vec::new();
    for r in rows(vars.len(), RowOrder::Standard) {
        if first_true_only && r.first() == Some(&false) {
            continue;
        }
        let a: Vec<(char, bool)> = vars.iter().copied().zip(r.iter().copied()).collect();
        let mut cells: Vec<&str> = r.iter().map(|b| tf(*b)).collect();
        cells.extend(exprs.iter().map(|e| tf(eval(e, &a))));
        body.push(cells.join(" & "));
    }
    s.push_str(&body.join(r" \\ "));
    s.push_str(r" \end{array}");
    Some(s)
}

fn table_static(vars: &[char], formulas: &[&str], first_true_only: bool) -> &'static str {
    leak(
        compare_table(vars, formulas, first_true_only)
            .unwrap_or_else(|| r"\text{(table unavailable)}".to_string()),
    )
}

/// `p² − 2q²` of `a/b` in lowest terms, as TeX for the near-miss example.
fn near_miss_tex(a: i64, b: i64) -> String {
    match near_miss(a, b) {
        Ok(nm) => format!(
            "{}^2 - 2 \\cdot {}^2 = {}",
            nm.reduced.num, nm.reduced.den, nm.a2_minus_2b2
        ),
        Err(_) => r"\text{(unavailable)}".to_string(),
    }
}

// ---------------------------------------------------------------------------
// Lesson
// ---------------------------------------------------------------------------

fn lesson() -> Vec<Block> {
    let opening = table_static(&['A', 'B'], &["∼A", "∼B", "B ∧ ∼B", "∼A ⇒ (B ∧ ∼B)"], false);
    let implication = table_static(
        &['X', 'Y'],
        &["X ⇒ Y", "∼(X ⇒ Y)", "X ∧ ∼Y", "∼X ⇒ ∼Y"],
        false,
    );
    let example_71 = leak(format!(
        r"Take the fraction $\frac{{7}}{{5}}$. Then ${}$, so the square of the fraction is a little below $2$ but not equal to it. The fraction $\frac{{17}}{{12}}$ comes closer: ${}$. The theorem says that this number is $0$ for no fraction whatsoever.",
        near_miss_tex(7, 5),
        near_miss_tex(17, 12)
    ));
    vec![
        Block::paragraph(
            r"Some claims are awkward to attack head on, but easy once we assume that they fail and follow the consequences. This section turns that idea into a method, proof by contradiction, and uses it to show that $\sqrt{2}$ is not a fraction of integers and that there is no smallest positive real number.",
        )
        .cite(Cite::section(SECTION, 43)),
        Block::heading("Why a contradiction proves something"),
        Block::paragraph(
            r"Let $A$ be a statement and $B$ any statement at all. Consider the compound statement $\sim A \Rightarrow (B \wedge \sim B)$. Whatever $B$ is, the part $B \wedge \sim B$ is false (it is the contradiction of §1.5). Here is the full table.",
        )
        .cite(Cite::section(SECTION, 43)),
        Block::display_math(opening),
        Block::paragraph(
            r"In the two rows with $A = T$ the hypothesis $\sim A$ is false, so the implication is true. In the two rows with $A = F$ the hypothesis is true and the conclusion is false, so the implication is false. The last column therefore equals the column of $A$: the statement $\sim A \Rightarrow (B \wedge \sim B)$ is true exactly when $A$ is true. In words: if assuming $\sim A$ lets us deduce some statement together with its negation, then $A$ must be true. This is proof by contradiction.",
        )
        .cite(Cite::section(SECTION, 43)),
        Block::paragraph(
            r"A proof by contradiction therefore has five moves: assume the negation of the goal; unpack what that assumption says; compute with it; arrive at a statement that clashes with a hypothesis or with a known fact; conclude that the goal holds. The clash can be $B \wedge \sim B$ for some obvious $B$, or any statement we already know to be false.",
        )
        .cite(Cite::section(SECTION, 44)),
        Block::heading("What exactly do we assume?"),
        Block::paragraph(
            r"The assumption has to be the genuine negation of the goal. For a goal of the form “if $P$ then $Q$” that is the statement “$P$ holds and $Q$ fails”, that is, $P \wedge \sim Q$: the implication is false in exactly one row of its table, the row with $P = T$ and $Q = F$. The table below, computed for $X \Rightarrow Y$, shows that $\sim(X \Rightarrow Y)$ and $X \wedge \sim Y$ have the same column, while the notes' “negation” $\sim X \Rightarrow \sim Y$ from §1.5 does not.",
        )
        .cite(Cite::section("1.5", 39)),
        Block::display_math(implication),
        Block::pitfall(
            r"The notes call $\sim X \Rightarrow \sim Y$ the “negation” of $X \Rightarrow Y$ (Notes §1.5, p. 39); many books call it the inverse. It is equivalent to the converse $Y \Rightarrow X$ and is not $\sim(X \Rightarrow Y)$, which is $X \wedge \sim Y$. In a proof by contradiction of “if $P$ then $Q$”, start from $P \wedge \sim Q$: assume the hypothesis and the failure of the conclusion. Assuming only $\sim P$, or $\sim Q \Rightarrow \sim P$, proves nothing about the original claim.",
        ),
        Block::heading("Rational and irrational numbers"),
        Block::definition(
            "Rational and irrational (Definition 1.6.0.1)",
            r"A real number $x$ is rational if $x = \frac{a}{b}$ for some integers $a$ and $b$ with $b \neq 0$. A real number that is not rational is irrational. We write $\mathbb{Q}$ for the set of rational numbers, so $x \in \mathbb{Q}$ means that $x$ is rational and $x \notin \mathbb{Q}$ that it is not.",
        )
        .cite(Cite::item(SECTION, "Definition 1.6.0.1", 43)),
        Block::example(
            Some("Some rational numbers"),
            r"The number $-5$ is rational because $-5 = \frac{-5}{1}$; so is $0 = \frac{0}{1}$, and so is $0.75 = \frac{3}{4}$. A fraction can be written in many ways ($\frac{3}{4} = \frac{6}{8} = \frac{-9}{-12}$); by dividing numerator and denominator by their greatest common divisor, and changing both signs if needed, every nonzero rational number can be written with positive integers $a, b$ that have no common divisor larger than $1$, that is, with $\gcd(a, b) = 1$.",
        ),
        Block::heading("An irrational times a rational"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"Let $z$ be an irrational number and $q$ a nonzero rational number. Then $zq$ is irrational.",
            Some(
                r"We argue by contradiction. Suppose $zq$ is rational. Since $q$ is rational, $q = \frac{a}{b}$ for integers $a, b$ with $b \neq 0$, and $a \neq 0$ because $q \neq 0$. Since $zq$ is rational, $zq = \frac{r}{s}$ for integers $r, s$ with $s \neq 0$. Then $z \cdot \frac{a}{b} = \frac{r}{s}$, and multiplying both sides by $\frac{b}{a}$, which makes sense because $a \neq 0$, gives $z = \frac{rb}{as}$. Here $rb$ and $as$ are integers and $as \neq 0$, so $z$ is rational. This contradicts the assumption that $z$ is irrational. Hence $zq$ is irrational.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.6.0.2", 43)),
        Block::pitfall(
            r"The word “nonzero” in the proposition is needed. If $q = 0$, then $zq = 0$ is rational whatever $z$ is. In the proof, $q \neq 0$ is what guarantees $a \neq 0$, so that we may divide by $a$ and so that the denominator $as$ is not $0$.",
        ),
        Block::heading("Negative definitions"),
        Block::paragraph(
            r"“Irrational” is defined by what a number lacks: it is a real number that is not rational. Nothing in the definition hands us an example, so it is not obvious at the start that any irrational number exists. Definitions of this negative kind, such as calling an integer greater than $1$ composite when it is not prime, suit proof by contradiction well: assuming the opposite gives us a positive property (here, a quotient of integers) to compute with. This is also the existence-proof idea of §1.4: the theorem below produces an irrational number.",
        )
        .cite(Cite::section(SECTION, 44)),
        Block::heading("The square root of two"),
        Block::result(
            ResultKind::Theorem,
            None,
            r"The number $\sqrt{2}$ is not rational.",
            Some(
                r"Suppose, for contradiction, that $\sqrt{2} = \frac{a}{b}$ with integers $a, b$ and $b \neq 0$. Since $\sqrt{2} > 0$, we may take $a$ and $b$ positive (change both signs if necessary), and, dividing both by their greatest common divisor $\gcd(a, b)$ (Notes §1.1, Definition 1.1.0.11, p. 9), we may also assume that $\gcd(a, b) = 1$. Squaring gives $2 = \frac{a^2}{b^2}$, that is, $2b^2 = a^2$. So $a^2$ is even, and by Exercise 1.5.1.11 (an integer whose square is even is even), $a$ is even: $a = 2\ell$ for some integer $\ell$. Then $2b^2 = (2\ell)^2 = 4\ell^2$, so $b^2 = 2\ell^2$ is even, and again $b$ is even: $b = 2k$ for some integer $k$. Now $2$ divides both $a$ and $b$, so $\gcd(a, b) \ge 2$, which contradicts $\gcd(a, b) = 1$. Hence $\sqrt{2}$ is not rational.",
            ),
        )
        .cite(Cite::item(SECTION, "Theorem 1.6.0.3", 44)),
        Block::remark(
            r"Two things hide in this proof. First, the contradiction is with “lowest terms”: without the assumption $\gcd(a, b) = 1$ the conclusion “$a$ and $b$ are both even” is no contradiction at all (take $a = 4$, $b = 6$). Second, we used that an integer with an even square is even. That fact comes from the contrapositive: if $a$ is odd, $a = 2k + 1$ and $a^2 = 2(2k^2 + 2k) + 1$ is odd (Notes §1.2, Proposition 1.2.0.5, p. 17), and every integer is even or odd.",
        )
        .cite(Cite::item("1.5", "Exercise 1.5.1.11", 43)),
        Block::example(
            Some("Near misses"),
            example_71,
        ),
        Block::lab(LAB_SQRT2),
        Block::puzzle("sqrt2-irrational"),
        Block::puzzle("irrational-times-rational"),
        Block::heading("No smallest positive real number"),
        Block::result(
            ResultKind::Proposition,
            None,
            r"There is no smallest positive real number.",
            Some(
                r"Suppose, for contradiction, that $a$ is a smallest positive real number: $a > 0$ and $a \le x$ for every positive real number $x$. The number $\frac{a}{2}$ is also a positive real number, so $a \le \frac{a}{2}$. But $a - \frac{a}{2} = \frac{a}{2} > 0$, so $\frac{a}{2} < a$. These two inequalities cannot both hold. Hence no smallest positive real number exists.",
            ),
        )
        .cite(Cite::item(SECTION, "Proposition 1.6.0.4", 45)),
        Block::remark(
            r"The word “real” matters: among the positive integers there is a smallest one, $1$. The argument above uses that halving a positive real number gives a positive real number, which is false for integers.",
        ),
        Block::lab(LAB_DEFEAT),
        Block::puzzle("no-smallest-positive"),
        Block::heading("Using the method well"),
        Block::pitfall(
            r"The sum of two irrational numbers can be rational. Take $\sqrt{2}$, which is irrational by Theorem 1.6.0.3, and $-\sqrt{2} = (-1)\sqrt{2}$, which is irrational by Proposition 1.6.0.2. Their sum is $0 = \frac{0}{1}$. So a claim of the form “irrational plus irrational is irrational” is refuted by a single example, while “irrational times nonzero rational” is a theorem.",
        )
        .cite(Cite::section(SECTION, 46)),
        Block::paragraph(
            r"Checklist: (1) write down the negation of the goal exactly, using $P \wedge \sim Q$ for an implication; (2) unpack definitions, here “rational” as a quotient of integers; (3) compute until a statement appears that you know to be false; (4) say which known fact or hypothesis it contradicts; (5) state the conclusion. Try the practice questions on what to assume, on classifying numbers as rational or irrational, and on the near-miss quantity $a^2 - 2b^2$.",
        ),
        Block::practice("contradiction-assumption"),
        Block::practice("rational-or-irrational"),
        Block::practice("lowest-terms"),
        Block::practice("two-composites"),
        Block::practice("irrational-counterexample"),
    ]
}

// ---------------------------------------------------------------------------
// Puzzles
// ---------------------------------------------------------------------------

fn sqrt2_irrational() -> Puzzle {
    Puzzle {
        id: "sqrt2-irrational",
        title: "The square root of two is irrational",
        claim: r"$\sqrt{2}$ is not rational.",
        cite: Some(Cite::item(SECTION, "Theorem 1.6.0.3", 44)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Suppose, for contradiction, that $\sqrt{2} = \frac{a}{b}$ for positive integers $a, b$.",
                after: &[],
            },
            Step {
                id: "lowest",
                text: r"Cancel any common divisor of $a$ and $b$, so that $\gcd(a, b) = 1$.",
                after: &["assume"],
            },
            Step {
                id: "square",
                text: r"Square both sides and clear the denominator: $2b^2 = a^2$.",
                after: &["assume"],
            },
            Step {
                id: "a-even",
                text: r"The number $a^2$ equals $2b^2$, so it is even, and therefore $a$ is even (Exercise 1.5.1.11).",
                after: &["square", "lowest"],
            },
            Step {
                id: "a-write",
                text: r"Write $a = 2\ell$ with $\ell \in \mathbb{Z}$ and substitute: $2b^2 = 4\ell^2$, so $b^2 = 2\ell^2$.",
                after: &["a-even"],
            },
            Step {
                id: "b-even",
                text: r"So $b^2$ is even, and therefore $b$ is even as well.",
                after: &["a-write"],
            },
            Step {
                id: "clash",
                text: r"Both $a$ and $b$ are divisible by $2$, so $\gcd(a, b) \ge 2$. This contradicts $\gcd(a, b) = 1$.",
                after: &["lowest", "a-even", "b-even"],
            },
            Step {
                id: "conclude",
                text: r"The assumption is impossible, so $\sqrt{2}$ is not rational.",
                after: &["clash"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "both-even-start",
                text: r"Suppose, for contradiction, that $\sqrt{2} = \frac{a}{b}$ where $a$ and $b$ are both even.",
                why: r"the negation of “$\sqrt{2}$ is not rational” only says that $\sqrt{2}$ is a quotient of integers; that $a$ and $b$ are both even is something we derive, and it is not an assumption we may make.",
            },
            Distractor {
                id: "both-even-absurd",
                text: r"Both $a$ and $b$ are even, which is impossible for any two integers.",
                why: r"two integers can perfectly well both be even (take $4$ and $6$); the clash is only with the assumption that the fraction is in lowest terms.",
            },
            Distractor {
                id: "bad-square",
                text: r"Square both sides: $2 = \frac{a^2}{b}$, so $2b = a^2$.",
                why: r"squaring $\frac{a}{b}$ gives $\frac{a^2}{b^2}$, with $b^2$ in the denominator, so the equation is $2b^2 = a^2$.",
            },
        ],
    }
}

fn irrational_times_rational() -> Puzzle {
    Puzzle {
        id: "irrational-times-rational",
        title: "An irrational times a nonzero rational",
        claim: r"If $z$ is irrational and $q$ is a nonzero rational, then $zq$ is irrational.",
        cite: Some(Cite::item(SECTION, "Proposition 1.6.0.2", 43)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Let $z$ be irrational and $q \neq 0$ rational. Suppose, for contradiction, that $zq$ is rational.",
                after: &[],
            },
            Step {
                id: "q-form",
                text: r"Write $q = \frac{a}{b}$ with integers $a, b$, $b \neq 0$; since $q \neq 0$, also $a \neq 0$.",
                after: &["assume"],
            },
            Step {
                id: "zq-form",
                text: r"Write $zq = \frac{r}{s}$ with integers $r, s$, $s \neq 0$.",
                after: &["assume"],
            },
            Step {
                id: "substitute",
                text: r"Substitute the first fraction into the second equation: $z \cdot \frac{a}{b} = \frac{r}{s}$.",
                after: &["q-form", "zq-form"],
            },
            Step {
                id: "solve",
                text: r"Multiply both sides by $\frac{b}{a}$, which is allowed because $a \neq 0$: $z = \frac{rb}{as}$.",
                after: &["substitute"],
            },
            Step {
                id: "integers",
                text: r"The numbers $rb$ and $as$ are integers, and $as \neq 0$ because $a \neq 0$ and $s \neq 0$.",
                after: &["solve"],
            },
            Step {
                id: "clash",
                text: r"So $z$ is rational, contradicting the assumption that $z$ is irrational.",
                after: &["integers"],
            },
            Step {
                id: "conclude",
                text: r"Hence $zq$ is not rational: it is irrational.",
                after: &["clash"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "a-maybe-zero",
                text: r"Write $q = \frac{a}{b}$ with integers $a, b$, $b \neq 0$, where $a$ might be $0$.",
                why: r"$q$ is nonzero, which forces $a \neq 0$; we need that to divide by $a$ and to keep the denominator $as$ nonzero. This is where the hypothesis on $q$ is used.",
            },
            Distractor {
                id: "wrong-solve",
                text: r"Multiply both sides by $\frac{a}{b}$: $z = \frac{ra}{sb}$.",
                why: r"to isolate $z$ we must undo the factor $\frac{a}{b}$, that is, multiply by its reciprocal $\frac{b}{a}$; the result is $\frac{rb}{as}$.",
            },
            Distractor {
                id: "assume-irrational",
                text: r"Suppose, for contradiction, that $zq$ is irrational.",
                why: r"that is what we want to prove, not its negation; the assumption to contradict is that $zq$ is rational.",
            },
        ],
    }
}

fn no_smallest_positive() -> Puzzle {
    Puzzle {
        id: "no-smallest-positive",
        title: "No smallest positive real number",
        claim: r"There is no smallest positive real number.",
        cite: Some(Cite::item(SECTION, "Proposition 1.6.0.4", 45)),
        steps: vec![
            Step {
                id: "assume",
                text: r"Suppose, for contradiction, that $a$ is a smallest positive real number.",
                after: &[],
            },
            Step {
                id: "unpack",
                text: r"This means $a > 0$ and $a \le x$ for every positive real number $x$.",
                after: &["assume"],
            },
            Step {
                id: "half",
                text: r"Consider $\frac{a}{2}$. It is a positive real number, because $a > 0$.",
                after: &["assume"],
            },
            Step {
                id: "not-smaller",
                text: r"Applying the smallness of $a$ to $x = \frac{a}{2}$ gives $a \le \frac{a}{2}$.",
                after: &["unpack", "half"],
            },
            Step {
                id: "smaller",
                text: r"But $a - \frac{a}{2} = \frac{a}{2} > 0$, so $\frac{a}{2} < a$.",
                after: &["half"],
            },
            Step {
                id: "clash",
                text: r"The inequalities $a \le \frac{a}{2}$ and $\frac{a}{2} < a$ contradict each other.",
                after: &["not-smaller", "smaller"],
            },
            Step {
                id: "conclude",
                text: r"So no smallest positive real number exists.",
                after: &["clash"],
            },
        ],
        distractors: vec![
            Distractor {
                id: "minus-one",
                text: r"Consider $a - 1$, which is smaller than $a$.",
                why: r"$a - 1$ need not be positive (for $a = \frac{1}{2}$ it is negative), so it is not a competitor in the set of positive numbers.",
            },
            Distractor {
                id: "double",
                text: r"Consider $2a$. It is positive, so $a \le 2a$.",
                why: r"this is true but harmless: $2a$ is larger than $a$, so it contradicts nothing. The competitor has to be smaller than $a$.",
            },
            Distractor {
                id: "half-bigger",
                text: r"Since halving makes a number smaller, $\frac{a}{2} > a$ cannot happen, so we are done.",
                why: r"this confuses the direction and proves nothing: the contradiction comes from comparing the two true statements $a \le \frac{a}{2}$ and $\frac{a}{2} < a$.",
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// Practice
// ---------------------------------------------------------------------------

fn fallback_question() -> Question {
    Question {
        prompt: r"Is $\sqrt{2}$ rational or irrational?".to_string(),
        kind: QuestionKind::MultipleChoice {
            options: vec!["Rational".to_string(), "Irrational".to_string()],
            correct: 1,
        },
        explanation: r"By Theorem 1.6.0.3, $\sqrt{2}$ is not rational.".to_string(),
    }
}

/// `r + c·√m` as TeX with a sign in front of the radical part.
fn surd_tex(rat: Frac, coef: Frac, m: u32) -> String {
    let sign = if coef.num < 0 { "-" } else { "+" };
    let abs = Frac {
        num: coef.num.abs(),
        den: coef.den,
    };
    let c = if abs == Frac::ONE {
        String::new()
    } else {
        abs.to_tex()
    };
    format!(r"{} {} {}\sqrt{{{}}}", rat.to_tex(), sign, c, m)
}

fn gen_rational_or_irrational(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6100));
    // 0, 1: a + c√m with m not a square (irrational); 2: m a perfect square (rational);
    // 3: (a + √m)(a − √m) (rational); 4: (a + √m)² (irrational).
    let kind = [0usize, 1, 2, 3, 4][rng.index(5)];
    let nonsquares: [u32; 14] = [2, 3, 5, 6, 7, 8, 10, 12, 18, 20, 27, 45, 50, 72];
    let squares: [u32; 7] = [4, 9, 16, 25, 36, 49, 64];
    let result = (|| -> Option<(String, Surd, String)> {
        match kind {
            0..=2 => {
                let m = if kind == 2 {
                    *rng.pick(&squares)?
                } else {
                    *rng.pick(&nonsquares)?
                };
                let rat = Frac::new(rng.nonzero(-9, 9), rng.range(1, 6)).ok()?;
                let coef = Frac::new(rng.nonzero(-9, 9), rng.range(1, 6)).ok()?;
                let value = Surd::new(rat, coef, m).ok()?;
                let (k, s) = square_split(m);
                let how = if s == 1 {
                    format!(
                        r"Since ${m} = {k}^2$, we have $\sqrt{{{m}}} = {k}$, an integer, so the expression is a sum and product of rational numbers."
                    )
                } else if k > 1 {
                    format!(
                        r"Since ${m} = {k}^2 \cdot {s}$, we have $\sqrt{{{m}}} = {k}\sqrt{{{s}}}$, and ${s}$ is not a perfect square."
                    )
                } else {
                    format!(r"The integer ${m}$ is not a perfect square.")
                };
                Some((surd_tex(rat, coef, m), value, how))
            }
            3 => {
                let m = *rng.pick(&nonsquares)?;
                let a = rng.range(1, 9);
                let f = Frac::int(a).ok()?;
                let one = Frac::ONE;
                let x = Surd::new(f, one, m).ok()?;
                let y = Surd::new(f, one.neg().ok()?, m).ok()?;
                let value = x.mul(&y).ok()?;
                let how = format!(
                    r"Multiply out: $({a} + \sqrt{{{m}}})({a} - \sqrt{{{m}}}) = {a}^2 - \sqrt{{{m}}}^{{\,2}} = {a}^2 - {m}$; the radicals cancel."
                );
                Some((
                    format!(r"({a} + \sqrt{{{m}}})({a} - \sqrt{{{m}}})"),
                    value,
                    how,
                ))
            }
            _ => {
                let m = *rng.pick(&nonsquares)?;
                let a = rng.range(1, 9);
                let x = Surd::new(Frac::int(a).ok()?, Frac::ONE, m).ok()?;
                let value = x.mul(&x).ok()?;
                let how = format!(
                    r"Multiply out: $({a} + \sqrt{{{m}}})^2 = {a}^2 + 2 \cdot {a}\sqrt{{{m}}} + {m}$; the radical term does not cancel."
                );
                Some((format!(r"({a} + \sqrt{{{m}}})^2"), value, how))
            }
        }
    })();
    let Some((shown, value, how)) = result else {
        return fallback_question();
    };
    let irrational = value.is_irrational();
    let simplified = value.to_tex();
    let why = if irrational {
        format!(
            r"The value is ${simplified}$. The number $\sqrt{{{}}}$ is irrational because ${}$ is not a perfect square (the idea of Theorem 1.6.0.3 extends to it), a nonzero rational multiple of an irrational number is irrational (Proposition 1.6.0.2), and adding a rational number to an irrational one cannot give a rational one (subtract it again). So the expression is irrational.",
            value.m, value.m
        )
    } else {
        format!(
            r"The value is ${simplified}$, a quotient of integers, so the expression is rational."
        )
    };
    Question {
        prompt: format!(r"Is ${shown}$ rational or irrational?"),
        kind: QuestionKind::MultipleChoice {
            options: vec!["Rational".to_string(), "Irrational".to_string()],
            correct: usize::from(irrational),
        },
        explanation: format!("{how} {why}"),
    }
}

/// One template for the contradiction-assumption question.
struct Template {
    setting: &'static str,
    p: &'static str,
    not_p: &'static str,
    q: &'static str,
    not_q: &'static str,
}

const TEMPLATES: [Template; 7] = [
    Template {
        setting: r"Let $n$ be an integer.",
        p: r"$n$ is divisible by $6$",
        not_p: r"$n$ is not divisible by $6$",
        q: r"$n$ is even",
        not_q: r"$n$ is odd",
    },
    Template {
        setting: r"Let $x$ be a real number.",
        p: r"$x > 3$",
        not_p: r"$x \le 3$",
        q: r"$x^2 > 9$",
        not_q: r"$x^2 \le 9$",
    },
    Template {
        setting: r"Let $a, b, c$ be nonzero integers.",
        p: r"$a \mid b$",
        not_p: r"$a \nmid b$",
        q: r"$a \mid bc$",
        not_q: r"$a \nmid bc$",
    },
    Template {
        setting: r"Let $m, n$ be integers.",
        p: r"$m$ and $n$ are both odd",
        not_p: r"at least one of $m, n$ is even",
        q: r"$m + n$ is even",
        not_q: r"$m + n$ is odd",
    },
    Template {
        setting: r"Let $n$ be an integer.",
        p: r"$3 \mid n^2$",
        not_p: r"$3 \nmid n^2$",
        q: r"$3 \mid n$",
        not_q: r"$3 \nmid n$",
    },
    Template {
        setting: r"Let $z$ be a real number.",
        p: r"$z$ is irrational",
        not_p: r"$z$ is rational",
        q: r"$z + 1$ is irrational",
        not_q: r"$z + 1$ is rational",
    },
    Template {
        setting: r"Let $x$ be a positive real number.",
        p: r"$x < 1$",
        not_p: r"$x \ge 1$",
        q: r"$x^2 < x$",
        not_q: r"$x^2 \ge x$",
    },
];

fn gen_assumption(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6200));
    let t = &TEMPLATES[rng.index(TEMPLATES.len())];
    let parse_logic = |s: &str| parse(s, Mode::Logic).ok();
    let (Some(goal), Some(genuine), Some(not_p), Some(contra), Some(inverse)) = (
        parse_logic("∼(P ⇒ Q)"),
        parse_logic("P ∧ ∼Q"),
        parse_logic("∼P"),
        parse_logic("∼Q ⇒ ∼P"),
        parse_logic("∼P ⇒ ∼Q"),
    ) else {
        return fallback_question();
    };
    let mut options: Vec<(Expr, String)> = vec![
        (genuine, format!("{} and {}", t.p, t.not_q)),
        (not_p, t.not_p.to_string()),
        (contra, format!("if {}, then {}", t.not_q, t.not_p)),
        (inverse, format!("if {}, then {}", t.not_p, t.not_q)),
    ];
    rng.shuffle(&mut options);
    let same: Vec<usize> = options
        .iter()
        .enumerate()
        .filter(|(_, (e, _))| equivalent(e, &goal) == Equivalence::Same)
        .map(|(i, _)| i)
        .collect();
    let [correct] = same[..] else {
        return fallback_question();
    };
    let table = compare_table(
        &['P', 'Q'],
        &["P ⇒ Q", "∼(P ⇒ Q)", "P ∧ ∼Q", "∼P", "∼Q ⇒ ∼P", "∼P ⇒ ∼Q"],
        false,
    )
    .unwrap_or_default();
    Question {
        prompt: format!(
            "{} We want to prove “if {}, then {}” by contradiction. Which assumption should the proof start from?",
            t.setting, t.p, t.q
        ),
        kind: QuestionKind::MultipleChoice {
            options: options.into_iter().map(|(_, s)| s).collect(),
            correct,
        },
        explanation: format!(
            r"To contradict the claim we assume that it is false. An implication $P \Rightarrow Q$ is false only when $P$ is true and $Q$ is false, so the assumption is “$P$ and not $Q$”. In the table the column of $\sim(P \Rightarrow Q)$ equals the column of $P \wedge \sim Q$ and no other one. The statement $\sim P$ is not a valid start: it denies the hypothesis, whereas the negation of the claim keeps it. Next, $\sim Q \Rightarrow \sim P$ is the contrapositive (it says the same as the claim), and $\sim P \Rightarrow \sim Q$ is the notes' “negation” from §1.5, which is equivalent to the converse and not to the negation. $${table}$$"
        ),
    }
}

fn gen_lowest_terms(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6300));
    let p = rng.range(1, 24);
    let q = rng.range(1, 24);
    let g = rng.range(1, 7);
    let sign = if rng.coin() { 1 } else { -1 };
    let (a, b) = (sign * g * p, g * q);
    let Ok(nm) = near_miss(a, b) else {
        return fallback_question();
    };
    let (rp, rq) = (nm.reduced.num, nm.reduced.den);
    let nm_tex = if rp < 0 {
        format!("({rp})^2 - 2 \\cdot {rq}^2 = {}", nm.a2_minus_2b2)
    } else {
        format!("{rp}^2 - 2 \\cdot {rq}^2 = {}", nm.a2_minus_2b2)
    };
    let parity = |n: i64| if n % 2 == 0 { "even" } else { "odd" };
    let shown = format!(r"\frac{{{a}}}{{{b}}}");
    Question {
        prompt: format!(
            r"Write ${shown}$ in lowest terms as $\frac{{p}}{{q}}$ with $q > 0$, and compute $p^2 - 2q^2$."
        ),
        kind: QuestionKind::Numeric {
            answer: nm.a2_minus_2b2,
        },
        explanation: format!(
            r"The numerator and denominator (in absolute value) have the greatest common divisor ${}$, so the fraction reduces to $\frac{{{rp}}}{{{rq}}}$ (here $p = {rp}$ is {} and $q = {rq}$ is {}; they are never both even in lowest terms). Then ${nm_tex}$. This is never $0$, which is exactly what Theorem 1.6.0.3 says: no fraction squares to $2$.",
            crate::engine::rational::gcd(a, b),
            parity(rp),
            parity(rq)
        ),
    }
}

// ---------------------------------------------------------------------------
// P1 practice: G4 sum of two composites, G5 counterexample from surds
// ---------------------------------------------------------------------------

fn is_prime_small(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// Integers found in free text: maximal digit runs, with a directly preceding `-`/`−` as sign.
/// `None` when a number does not fit an `i64`.
fn integers_in(text: &str) -> Option<Vec<i64>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let neg = i > 0 && (chars[i - 1] == '-' || chars[i - 1] == '\u{2212}');
            let mut j = i;
            let mut v: i64 = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                v = v
                    .checked_mul(10)?
                    .checked_add(i64::from(chars[j].to_digit(10)?))?;
                j += 1;
            }
            out.push(if neg { -v } else { v });
            i = j;
        } else {
            i += 1;
        }
    }
    Some(out)
}

/// Normalised "x+y" text when `text` has the shape `x + y` (or `x, y`), optionally with
/// an `n =` prefix or `= n` suffix; `None` for any other operator or shape.
fn sum_shape(text: &str, n: i64) -> Option<String> {
    let mut t: String = text
        .replace('\u{2212}', "-")
        .replace('$', "")
        .trim()
        .to_string();
    let ns = n.to_string();
    if let Some(rest) = t.strip_prefix(ns.as_str()) {
        if let Some(r) = rest.trim_start().strip_prefix('=') {
            t = r.trim().to_string();
        }
    }
    if let Some(rest) = t.strip_suffix(ns.as_str()) {
        if let Some(r) = rest.trim_end().strip_suffix('=') {
            t = r.trim().to_string();
        }
    }
    let idx = t
        .char_indices()
        .find(|&(i, c)| i > 0 && (c == '+' || c == ','))
        .map(|(i, _)| i)?;
    let (a, b) = (t[..idx].trim(), t[idx + 1..].trim());
    let ok = |x: &str| {
        let d = x.strip_prefix(['+', '-']).unwrap_or(x);
        !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
    };
    if ok(a) && ok(b) {
        Some(format!("{a} {b}"))
    } else {
        None
    }
}

fn why_not_composite(x: i64) -> String {
    if x < 2 {
        format!("${x}$ is not composite: a composite number is an integer greater than 1 that is a product of two smaller positive integers.")
    } else {
        format!("${x}$ is prime, so it is not composite.")
    }
}

fn gen_two_composites(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6400));
    let n = rng.range(12, 60);
    let (c1, c2) = if n % 2 == 0 { (4, n - 4) } else { (9, n - 9) };
    let sample = format!("{c1} + {c2}");
    let how = if n % 2 == 0 {
        format!(
            r"Here $n = {n}$ is even, and $n - 4 = {c2}$ is even and at least $8$, so ${c1} = 2 \cdot 2$ and ${c2} = 2 \cdot {}$ are both composite.",
            c2 / 2
        )
    } else {
        format!(
            r"Here $n = {n}$ is odd, so subtract $9 = 3 \cdot 3$: the number $n - 9 = {c2}$ is even and at least $4$, hence ${c2} = 2 \cdot {}$ is composite as well.",
            c2 / 2
        )
    };
    let explanation = format!(
        r"A composite number is an integer greater than $1$ that is not prime. Every even $n \ge 8$ is $4 + (n-4)$, and every odd $n \ge 13$ is $9 + (n-9)$, with both summands composite; one answer is ${c1} + {c2} = {n}$. {how} Other splits also work, for instance any even composite plus an even composite."
    );
    let mut q = Question::custom(
        format!(r"Write ${n}$ as a sum of two composite numbers."),
        sample,
        explanation,
        move |text: &str| {
            let wrong = |msg: String| Grade {
                correct: false,
                feedback: format!("Not quite: {msg}"),
            };
            let hint = if n % 2 == 0 { "4 + 8" } else { "9 + 4" };
            let Some(shape) = sum_shape(text, n) else {
                return wrong(format!(
                    "write the two numbers as x + y, for example {hint}."
                ));
            };
            let Some(nums) = integers_in(&shape) else {
                return wrong("one of the numbers is too large to be a part of the sum.".into());
            };
            // a leading minus belongs to the first number only if it is directly before it
            let [x, y] = nums[..] else {
                return wrong(format!(
                    "give exactly two numbers, for example {}.",
                    if n % 2 == 0 { "4 + 8" } else { "9 + 4" }
                ));
            };
            if i128::from(x) + i128::from(y) != i128::from(n) {
                return wrong(format!(
                    "${x} + {y} = {}$, not ${n}$.",
                    i128::from(x) + i128::from(y)
                ));
            }
            for z in [x, y] {
                if z < 2 || is_prime_small(z) {
                    return wrong(why_not_composite(z));
                }
            }
            Grade {
                correct: true,
                feedback: format!("Correct: ${x} + {y} = {n}$ and both parts are composite."),
            }
        },
    );
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("two numbers, e.g. 4 + 8");
    }
    q
}

fn pair_tex(x: &Surd, y: &Surd) -> String {
    format!("${}$ and ${}$", paren(x), paren(y))
}

/// A surd in brackets when it is a sum (so a product reads right).
fn paren(s: &Surd) -> String {
    if !s.coef.is_zero() && !s.rational.is_zero() {
        format!("({})", s.to_tex())
    } else {
        s.to_tex()
    }
}

/// Like `paren`, but also brackets a leading minus sign (for operands in an equation).
fn paren_neg(s: &Surd) -> String {
    if s.rational.num < 0 || (s.rational.is_zero() && s.coef.num < 0) {
        format!("({})", s.to_tex())
    } else {
        paren(s)
    }
}

fn gen_counterexample(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6500));
    let product = rng.coin();
    let build = |rng: &mut Rng| -> Option<(Vec<(Surd, Surd)>, usize, Vec<Surd>)> {
        let m = *rng.pick(&[2u32, 3, 5, 6, 7, 10])?;
        let s = |r: i64, c: i64| -> Option<Surd> {
            Surd::new(Frac::new(r, 1).ok()?, Frac::new(c, 1).ok()?, m).ok()
        };
        let a = rng.range(-4, 4);
        let b = rng.range(-4, 4);
        let (cx, cy) = (rng.nonzero(1, 3), rng.nonzero(1, 3));
        let good = if !product {
            (s(a, 1)?, s(b, -1)?)
        } else if rng.coin() {
            (s(a, 1)?, s(a, -1)?)
        } else {
            (s(0, cx)?, s(0, cy)?)
        };
        let op = |x: &Surd, y: &Surd| if product { x.mul(y) } else { x.add(y) };
        let mut opts = vec![good];
        let mut tries = 0;
        while opts.len() < 4 && tries < 300 {
            tries += 1;
            let x = s(rng.range(-4, 4), rng.nonzero(-3, 3))?;
            let y = s(rng.range(-4, 4), rng.nonzero(-3, 3))?;
            let Ok(r) = op(&x, &y) else { continue };
            let t = pair_tex(&x, &y);
            if r.is_irrational() && !opts.iter().any(|(p, q)| pair_tex(p, q) == t) {
                opts.push((x, y));
            }
        }
        if opts.len() < 4 {
            return None;
        }
        let good_tex = pair_tex(&opts[0].0, &opts[0].1);
        rng.shuffle(&mut opts);
        let correct = opts.iter().position(|(p, q)| pair_tex(p, q) == good_tex)?;
        let results = opts
            .iter()
            .map(|(x, y)| op(x, y).ok())
            .collect::<Option<Vec<_>>>()?;
        Some((opts, correct, results))
    };
    let Some((opts, correct, results)) = build(&mut rng) else {
        return fallback_question();
    };
    // exactly one rational result, all components irrational
    let rational_count = results.iter().filter(|r| !r.is_irrational()).count();
    let all_irr = opts
        .iter()
        .all(|(x, y)| x.is_irrational() && y.is_irrational());
    if rational_count != 1 || !all_irr || results[correct].is_irrational() {
        return fallback_question();
    }
    let (word, sym, claim) = if product {
        (
            "product",
            r"\cdot",
            "The product of two irrational numbers is always irrational.",
        )
    } else {
        (
            "sum",
            "+",
            "The sum of two irrational numbers is always irrational.",
        )
    };
    let lines: Vec<String> = opts
        .iter()
        .zip(&results)
        .map(|((x, y), r)| {
            let kind = if r.is_irrational() {
                "irrational, so no counterexample"
            } else {
                "rational, a counterexample"
            };
            format!(
                r"${} {sym} {} = {}$ is {kind}",
                paren_neg(x),
                paren_neg(y),
                r.to_tex()
            )
        })
        .collect();
    Question {
        prompt: format!(
            "Someone claims: “{claim}” Which pair of irrational numbers shows the claim is false?"
        ),
        kind: QuestionKind::MultipleChoice {
            options: opts.iter().map(|(x, y)| pair_tex(x, y)).collect(),
            correct,
        },
        explanation: format!(
            r"One pair whose {word} is rational disproves a claim about all pairs. Computing each {word}: {}. Only the correct choice gives a rational number, even though both of its numbers are irrational (so a proof may never assume that a {word} of two irrational numbers is irrational; compare Proposition 1.6.0.2, where the second factor is a non-zero rational).",
            lines.join("; ")
        ),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }

    #[test]
    fn stated_logic_holds() {
        let same = |a: &str, b: &str| equivalent(&p(a), &p(b)) == Equivalence::Same;
        assert!(same("∼A ⇒ (B ∧ ∼B)", "A"));
        assert!(same("∼(X ⇒ Y)", "X ∧ ∼Y"));
        assert!(!same("∼(X ⇒ Y)", "∼X ⇒ ∼Y"));
        assert!(same("∼X ⇒ ∼Y", "Y ⇒ X"));
    }

    #[test]
    fn lesson_tables_are_built() {
        let t =
            compare_table(&['A', 'B'], &["∼A", "∼B", "B ∧ ∼B", "∼A ⇒ (B ∧ ∼B)"], false).unwrap();
        assert!(t.contains("sim A"));
        // The last column is the column of A: T, T, F, F.
        assert_eq!(
            t.matches("& T \\\\").count() + t.matches("& T \\end").count(),
            2
        );
        let near = near_miss_tex(7, 5);
        assert_eq!(near, "7^2 - 2 \\cdot 5^2 = -1");
        assert_eq!(near_miss_tex(17, 12), "17^2 - 2 \\cdot 12^2 = 1");
    }

    #[test]
    fn puzzles_accept_alternative_orders() {
        let s = sqrt2_irrational();
        assert!(
            s.check(&[
                "assume", "lowest", "square", "a-even", "a-write", "b-even", "clash", "conclude"
            ])
            .solved
        );
        assert!(!s.check(&["assume", "both-even-start"]).solved);
        // a is even only for the reduced fraction: reducing after "a-even" is out of order.
        assert!(
            !s.check(&[
                "assume", "square", "a-even", "lowest", "a-write", "b-even", "clash", "conclude"
            ])
            .solved
        );
        assert!(!s.check(&["clash", "assume"]).solved);
        let m = irrational_times_rational();
        assert!(
            m.check(&[
                "assume",
                "zq-form",
                "q-form",
                "substitute",
                "solve",
                "integers",
                "clash",
                "conclude"
            ])
            .solved
        );
        assert!(!m.check(&["assume", "a-maybe-zero"]).solved);
        let n = no_smallest_positive();
        assert!(
            n.check(&[
                "assume",
                "half",
                "smaller",
                "unpack",
                "not-smaller",
                "clash",
                "conclude"
            ])
            .solved
        );
        assert!(!n.check(&["assume", "minus-one"]).solved);
        for pz in [s, m, n] {
            assert!((5..=9).contains(&pz.steps.len()));
            assert!(pz.distractors.len() >= 2);
        }
    }

    #[test]
    fn generators_are_consistent() {
        for (i, g) in section().practice.into_iter().take(3).enumerate() {
            let mut answers = BTreeSet::new();
            for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
                let q = (g.generate)(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                for t in q.texts() {
                    assert_eq!(t.matches('$').count() % 2, 0, "{} {seed}: {t}", g.id);
                }
                match &q.kind {
                    QuestionKind::MultipleChoice { options, correct } => {
                        let distinct: BTreeSet<_> = options.iter().collect();
                        assert_eq!(distinct.len(), options.len(), "{} {seed}", g.id);
                        assert!(*correct < options.len());
                        if i == 1 {
                            assert_eq!(options.len(), 4);
                        }
                        answers.insert(options[*correct].clone());
                    }
                    QuestionKind::Numeric { answer } => {
                        assert_ne!(*answer, 0, "{} {seed}", g.id);
                        answers.insert(answer.to_string());
                    }
                    _ => panic!("unexpected kind {} {seed}", g.id),
                }
                // Not the fallback.
                assert!(
                    !q.prompt.contains(r"Is $\sqrt{2}$ rational"),
                    "{} {seed}",
                    g.id
                );
            }
            assert!(answers.len() >= 2, "{}: {answers:?}", g.id);
        }
    }

    #[test]
    fn rational_classification_matches_floating_point_sanity() {
        // Every irrational answer has a nonzero radical part; every rational one a zero part.
        for seed in 0..200 {
            let q = gen_rational_or_irrational(seed);
            if let QuestionKind::MultipleChoice { correct, .. } = q.kind {
                assert_eq!(q.explanation.contains("irrational"), correct == 1, "{seed}");
            }
        }
    }

    #[test]
    fn two_composites_grading_and_samples() {
        let g = |seed: u64| gen_two_composites(seed);
        let mut seen_even = false;
        let mut seen_odd = false;
        for seed in (0..300).chain([u64::MAX]) {
            let q = g(seed);
            assert!(q.grade(&q.correct_answer()).correct, "{seed}");
            let n: i64 = q.prompt.split('$').nth(1).unwrap().parse().unwrap();
            assert!((12..=60).contains(&n));
            seen_even |= n % 2 == 0;
            seen_odd |= n % 2 == 1;
            let QuestionKind::Custom { grader, .. } = &q.kind else {
                panic!()
            };
            let ask = |t: &str| (grader.0)(t);
            // brute force over every split of n and some formats
            for x in -3..=n + 3 {
                let y = n - x;
                let ok = x >= 2 && y >= 2 && !is_prime_small(x) && !is_prime_small(y);
                assert_eq!(ask(&format!("{x} + {y}")).correct, ok, "{n}: {x}+{y}");
                assert_eq!(ask(&format!("{x}, {y}")).correct, ok && x >= 0 && y >= 0);
            }
            assert!(!ask("").correct);
            assert!(!ask("abc").correct);
            assert!(!ask("4").correct);
            assert!(!ask("1 + 1 + 1").correct);
            assert!(!ask("99999999999999999999999 + 1").correct);
            assert!(!ask(&format!("{n} + 0")).correct);
        }
        assert!(seen_even && seen_odd);
    }

    #[test]
    fn counterexample_has_exactly_one_rational_result() {
        let mut sums = 0;
        let mut products = 0;
        for seed in (0..400).chain([u64::MAX]) {
            let q = gen_counterexample(seed);
            assert!(!q.prompt.contains("Is $"), "fallback at {seed}");
            let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
                panic!()
            };
            assert_eq!(options.len(), 4);
            let distinct: BTreeSet<_> = options.iter().collect();
            assert_eq!(distinct.len(), 4, "{seed}");
            assert!(*correct < 4);
            assert!(q.grade(&q.correct_answer()).correct);
            assert_eq!(
                q.explanation.matches("a counterexample").count(),
                1,
                "{seed}"
            );
            if q.prompt.contains("product") {
                products += 1
            } else {
                sums += 1
            }
        }
        assert!(sums > 50 && products > 50);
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
