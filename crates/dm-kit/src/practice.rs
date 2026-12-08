//! Auto-graded practice questions.
//!
//! A generator is a plain `fn(seed: u64) -> Question` (see
//! [`crate::registry::PracticeGen`]); use [`crate::Rng`] inside it. Typed
//! answers are parsed by [`parse_int`], [`parse_int_list`] and
//! [`parse_int_set`], which never panic.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

/// A custom grading closure for typed answers. It receives the trimmed text
/// and must not panic. Equality is pointer identity of the closure.
#[derive(Clone)]
pub struct Grader(pub Arc<dyn Fn(&str) -> Grade + Send + Sync>);

impl Grader {
    pub fn new(f: impl Fn(&str) -> Grade + Send + Sync + 'static) -> Self {
        Grader(Arc::new(f))
    }
}

impl fmt::Debug for Grader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Grader(..)")
    }
}

impl PartialEq for Grader {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Grader {}

/// What kind of answer a question expects, together with the correct answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestionKind {
    /// Pick exactly one option (rich text each).
    MultipleChoice {
        options: Vec<String>,
        correct: usize,
    },
    /// Type one integer.
    Numeric {
        answer: i64,
    },
    TrueFalse {
        answer: bool,
    },
    /// Tick every correct option.
    SelectMany {
        options: Vec<String>,
        correct: BTreeSet<usize>,
    },
    /// Type a finite set of integers: order and duplicates do not matter.
    SetAnswer {
        answer: BTreeSet<i64>,
    },
    /// Type a list of integers: order matters.
    ListAnswer {
        answer: Vec<i64>,
    },
    /// Type free text, graded by a closure. `sample_answer` (rich text) is
    /// one correct answer, shown after a wrong check; it must be non-empty
    /// and must itself be accepted by the grader.
    Custom {
        grader: Grader,
        sample_answer: String,
        format_hint: Option<&'static str>,
    },
    /// Type a finite set of words/tokens: order and duplicates do not
    /// matter; tokens are compared case-sensitively.
    TokenSet {
        answer: BTreeSet<String>,
    },
    /// Type a finite set of integer pairs such as `{(1,2),(3,4)}` (a relation
    /// or the graph of a function): order and duplicates do not matter.
    PairSet {
        answer: BTreeSet<(i64, i64)>,
    },
}

/// A learner's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Choice(usize),
    Int(i64),
    Bool(bool),
    Choices(BTreeSet<usize>),
    Set(BTreeSet<i64>),
    List(Vec<i64>),
    /// Free text (for [`QuestionKind::Custom`]).
    Text(String),
    /// A set of tokens (for [`QuestionKind::TokenSet`]).
    Tokens(BTreeSet<String>),
    /// A set of integer pairs (for [`QuestionKind::PairSet`]).
    Pairs(BTreeSet<(i64, i64)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Rich text.
    pub prompt: String,
    pub kind: QuestionKind,
    /// Rich text shown after a check: why the correct answer is correct.
    pub explanation: String,
}

/// Result of grading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grade {
    pub correct: bool,
    /// Rich text.
    pub feedback: String,
}

impl Question {
    /// A question graded by a closure over the typed text.
    pub fn custom(
        prompt: impl Into<String>,
        sample_answer: impl Into<String>,
        explanation: impl Into<String>,
        f: impl Fn(&str) -> Grade + Send + Sync + 'static,
    ) -> Self {
        Question {
            prompt: prompt.into(),
            kind: QuestionKind::Custom {
                grader: Grader::new(f),
                sample_answer: sample_answer.into(),
                format_hint: None,
            },
            explanation: explanation.into(),
        }
    }

    /// The correct answer, as an [`Answer`].
    pub fn correct_answer(&self) -> Answer {
        match &self.kind {
            QuestionKind::MultipleChoice { correct, .. } => Answer::Choice(*correct),
            QuestionKind::Numeric { answer } => Answer::Int(*answer),
            QuestionKind::TrueFalse { answer } => Answer::Bool(*answer),
            QuestionKind::SelectMany { correct, .. } => Answer::Choices(correct.clone()),
            QuestionKind::SetAnswer { answer } => Answer::Set(answer.clone()),
            QuestionKind::ListAnswer { answer } => Answer::List(answer.clone()),
            QuestionKind::Custom { sample_answer, .. } => Answer::Text(sample_answer.clone()),
            QuestionKind::TokenSet { answer } => Answer::Tokens(answer.clone()),
            QuestionKind::PairSet { answer } => Answer::Pairs(answer.clone()),
        }
    }

    /// The correct answer as display text (rich text).
    pub fn answer_text(&self) -> String {
        match &self.kind {
            QuestionKind::MultipleChoice { options, correct } => {
                options.get(*correct).cloned().unwrap_or_default()
            }
            QuestionKind::Numeric { answer } => format!("${answer}$"),
            QuestionKind::TrueFalse { answer } => {
                if *answer { "True" } else { "False" }.to_string()
            }
            QuestionKind::SelectMany { options, correct } => correct
                .iter()
                .filter_map(|i| options.get(*i).cloned())
                .collect::<Vec<_>>()
                .join("; "),
            QuestionKind::SetAnswer { answer } => format!("${}$", set_tex(answer)),
            QuestionKind::ListAnswer { answer } => format!(
                "${}$",
                answer
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            QuestionKind::Custom { sample_answer, .. } => sample_answer.clone(),
            QuestionKind::TokenSet { answer } => token_set_text(answer),
            QuestionKind::PairSet { answer } => format!("${}$", pair_set_text(answer)),
        }
    }

    /// Grades an answer. An answer of the wrong shape is simply incorrect.
    pub fn grade(&self, answer: &Answer) -> Grade {
        if let QuestionKind::Custom { .. } = &self.kind {
            return match answer {
                Answer::Text(t) => self.grade_text(t),
                _ => Grade {
                    correct: false,
                    feedback: "Type your answer as text.".to_string(),
                },
            };
        }
        let correct = match (&self.kind, answer) {
            (QuestionKind::MultipleChoice { correct, .. }, Answer::Choice(c)) => c == correct,
            (QuestionKind::Numeric { answer }, Answer::Int(x)) => x == answer,
            (QuestionKind::TrueFalse { answer }, Answer::Bool(b)) => b == answer,
            (QuestionKind::SelectMany { correct, .. }, Answer::Choices(c)) => c == correct,
            (QuestionKind::SetAnswer { answer }, Answer::Set(s)) => s == answer,
            (QuestionKind::SetAnswer { answer }, Answer::List(l)) => {
                l.iter().copied().collect::<BTreeSet<_>>() == *answer
            }
            (QuestionKind::ListAnswer { answer }, Answer::List(l)) => l == answer,
            (QuestionKind::TokenSet { answer }, Answer::Tokens(t)) => t == answer,
            (QuestionKind::PairSet { answer }, Answer::Pairs(t)) => t == answer,
            _ => false,
        };
        let feedback = if correct {
            format!("Correct. {}", self.explanation)
        } else {
            format!(
                "Not quite. The answer is {}. {}",
                trim_stop(&self.answer_text()),
                self.explanation
            )
        };
        Grade { correct, feedback }
    }

    /// Parses typed text for the typed kinds (Numeric, SetAnswer, ListAnswer)
    /// and grades it. A parse error is returned as an incorrect grade whose
    /// feedback explains the expected format.
    pub fn grade_text(&self, text: &str) -> Grade {
        if let QuestionKind::Custom { grader, .. } = &self.kind {
            return (grader.0)(text.trim());
        }
        let parsed = match &self.kind {
            QuestionKind::Numeric { .. } => parse_int(text).map(Answer::Int),
            QuestionKind::SetAnswer { .. } => parse_int_set(text).map(Answer::Set),
            QuestionKind::ListAnswer { .. } => parse_int_list(text).map(Answer::List),
            QuestionKind::TokenSet { .. } => parse_token_set(text).map(Answer::Tokens),
            QuestionKind::PairSet { .. } => parse_pair_set(text).map(Answer::Pairs),
            _ => Err("This question is answered by choosing, not typing.".to_string()),
        };
        match parsed {
            Ok(a) => self.grade(&a),
            Err(e) => Grade {
                correct: false,
                feedback: e,
            },
        }
    }

    /// Every rich-text string of the question (for TeX checks).
    pub fn texts(&self) -> Vec<String> {
        let mut v = vec![self.prompt.clone(), self.explanation.clone()];
        match &self.kind {
            QuestionKind::MultipleChoice { options, .. }
            | QuestionKind::SelectMany { options, .. } => v.extend(options.iter().cloned()),
            _ => v.push(self.answer_text()),
        }
        v
    }

    /// Hint on the typed format, for the typed kinds.
    pub fn format_hint(&self) -> Option<&'static str> {
        match &self.kind {
            QuestionKind::Numeric { .. } => Some("Type an integer, e.g. -3."),
            QuestionKind::SetAnswer { .. } => {
                Some("Type a set of integers, e.g. {1, -2, 3}; {} is the empty set.")
            }
            QuestionKind::ListAnswer { .. } => Some("Type integers in order, e.g. 3, -1."),
            QuestionKind::Custom { format_hint, .. } => *format_hint,
            QuestionKind::TokenSet { .. } => {
                Some("comma-separated, e.g. {a, b}; \u{2205} for empty")
            }
            QuestionKind::PairSet { .. } => Some("Type pairs like (1,2), (3,4); {} for none."),
            _ => None,
        }
    }
}

/// `{a, b}` sorted, or `∅` for the empty set.
pub fn token_set_text(set: &BTreeSet<String>) -> String {
    if set.is_empty() {
        "\u{2205}".to_string()
    } else {
        format!(
            "{{{}}}",
            set.iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// Parses a set of tokens: optional surrounding braces, comma-separated,
/// each token trimmed, empty tokens skipped, duplicates and order ignored.
/// `{}`, `∅` and empty text give the empty set. Case-sensitive. Never panics.
pub fn parse_token_set(text: &str) -> Result<BTreeSet<String>, String> {
    let t = text.trim();
    if t == "\u{2205}" {
        return Ok(BTreeSet::new());
    }
    let starts = t.starts_with('{');
    let ends = t.ends_with('}');
    let inner = if starts && ends && t.len() >= 2 {
        &t[1..t.len() - 1]
    } else if starts != ends {
        return Err("Unbalanced braces: expected { ... }.".to_string());
    } else {
        t
    };
    Ok(inner
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

/// `\{(1,2),(3,4)\}` (TeX, sorted) or `\varnothing` for the empty set.
pub fn pair_set_text(set: &BTreeSet<(i64, i64)>) -> String {
    if set.is_empty() {
        r"\varnothing".to_string()
    } else {
        format!(
            r"\{{{}\}}",
            set.iter()
                .map(|(a, b)| format!("({a},{b})"))
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

/// Strips trailing whitespace and one final full stop, so a template that adds
/// its own "." never doubles it. An ellipsis ("..." or the single character
/// `\u{2026}`) is left alone, and so is text without a full stop.
pub fn trim_stop(s: &str) -> &str {
    let t = s.trim_end();
    if t.ends_with("..") {
        return t;
    }
    t.strip_suffix('.').unwrap_or(t)
}

/// Echoed typed text: cut to 30 characters, then escaped (`$` made harmless).
fn echo(text: &str) -> String {
    let t: String = text.chars().take(30).collect();
    let more = if text.chars().count() > 30 {
        "\u{2026}"
    } else {
        ""
    };
    format!("{}{more}", crate::richtext::escape(&t))
}

const PAIR_FORMAT: &str = "Type pairs like (1,2), (3,4); {} for none.";

/// Parses a set of integer pairs such as `{(1,2),(3,4)}` or `(1,2) (3,4)`.
///
/// Accepted: optional outer braces (`{}`, `\{ \}`, fullwidth), pairs in `()`, `[]`, `⟨⟩`, `〈〉`
/// or fullwidth parentheses with a comma (or fullwidth comma) inside, pairs separated by commas,
/// semicolons or any whitespace (Unicode spaces included), integers with an optional sign
/// (`+`, `-` or `−`). `{}`, `∅`, `\varnothing` and empty text give the empty set. Order and
/// duplicates are ignored. Never panics; errors are rich text with the typed text escaped.
pub fn parse_pair_set(text: &str) -> Result<BTreeSet<(i64, i64)>, String> {
    let norm = text
        .replace("\\{", "{")
        .replace("\\}", "}")
        .replace("\\varnothing", "\u{2205}")
        .replace("\\emptyset", "\u{2205}")
        .replace('\u{ff5b}', "{")
        .replace('\u{ff5d}', "}");
    let t = norm.trim();
    if t == "\u{2205}" {
        return Ok(BTreeSet::new());
    }
    let starts = t.starts_with('{');
    let ends = t.ends_with('}');
    let inner = if starts && ends && t.len() >= 2 {
        &t[1..t.len() - 1]
    } else if starts != ends {
        return Err(format!("Unbalanced braces. {PAIR_FORMAT}"));
    } else {
        t
    };
    let is_open = |c: char| {
        matches!(
            c,
            '(' | '[' | '\u{27e8}' | '\u{2329}' | '\u{3008}' | '\u{ff08}'
        )
    };
    let is_close = |c: char| {
        matches!(
            c,
            ')' | ']' | '\u{27e9}' | '\u{232a}' | '\u{3009}' | '\u{ff09}'
        )
    };
    let is_sep = |c: char| c.is_whitespace() || matches!(c, ',' | ';' | '\u{ff0c}' | '\u{ff1b}');
    let mut out = BTreeSet::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if is_sep(c) {
            continue;
        }
        if !is_open(c) {
            let rest: String = std::iter::once(c).chain(chars).collect();
            return Err(format!(
                "Expected a pair like (1,2) but found \u{201c}{}\u{201d}. {PAIR_FORMAT}",
                echo(&rest)
            ));
        }
        let mut body = String::new();
        let mut closed = false;
        for d in chars.by_ref() {
            if is_close(d) {
                closed = true;
                break;
            }
            if is_open(d) {
                return Err(format!(
                    "A pair cannot contain another \u{201c}(\u{201d}. {PAIR_FORMAT}"
                ));
            }
            body.push(d);
        }
        if !closed {
            return Err(format!(
                "The pair \u{201c}{}\u{201d} is missing its closing parenthesis. {PAIR_FORMAT}",
                echo(&format!("({body}"))
            ));
        }
        let parts: Vec<&str> = body.split(|c| c == ',' || c == '\u{ff0c}').collect();
        if parts.len() != 2 {
            return Err(format!(
                "A pair has exactly two integers, but \u{201c}{}\u{201d} has {}. {PAIR_FORMAT}",
                echo(&format!("({body})")),
                parts.iter().filter(|p| !p.trim().is_empty()).count()
            ));
        }
        let num = |p: &str| -> Result<i64, String> {
            let q = p.trim().replace('\u{2212}', "-");
            q.parse::<i64>().map_err(|_| {
                format!(
                    "\u{201c}{}\u{201d} is not an integer I can read. {PAIR_FORMAT}",
                    echo(p.trim())
                )
            })
        };
        out.insert((num(parts[0])?, num(parts[1])?));
    }
    Ok(out)
}

/// `\{1, 2, 3\}` (TeX) or `\varnothing` for the empty set.
pub fn set_tex(set: &BTreeSet<i64>) -> String {
    if set.is_empty() {
        r"\varnothing".to_string()
    } else {
        format!(
            r"\{{{}\}}",
            set.iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// Parses one integer, allowing surrounding spaces and a leading `+`.
/// Accepts the Unicode minus sign `−` as well as `-`.
pub fn parse_int(text: &str) -> Result<i64, String> {
    let t = text.trim().replace('−', "-");
    if t.is_empty() {
        return Err("Type an integer.".to_string());
    }
    t.parse::<i64>().map_err(|_| {
        let digits = t.strip_prefix(['+', '-']).unwrap_or(&t);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            // Only sign and digits, so the value is simply out of range.
            format!("{} has too many digits (limit 18).", echo(text.trim()))
        } else {
            format!(
                "“{}” is not an integer.",
                crate::richtext::escape(text.trim())
            )
        }
    })
}

/// Parses a comma- or space-separated list of integers, optionally wrapped
/// in `{}`, `()` or `[]`. Empty input or empty brackets give an empty list.
pub fn parse_int_list(text: &str) -> Result<Vec<i64>, String> {
    let t = text.trim();
    let inner = strip_brackets(t)?;
    let parts: Vec<&str> = inner
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    parts.into_iter().map(parse_int).collect()
}

/// Like [`parse_int_list`] but returns a set (order and duplicates ignored).
pub fn parse_int_set(text: &str) -> Result<BTreeSet<i64>, String> {
    parse_int_list(text).map(|v| v.into_iter().collect())
}

fn strip_brackets(t: &str) -> Result<&str, String> {
    for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
        let starts = t.starts_with(open);
        let ends = t.ends_with(close);
        if starts && ends && t.len() >= 2 {
            return Ok(&t[open.len_utf8()..t.len() - close.len_utf8()]);
        }
        if starts != ends {
            return Err(format!("Unbalanced brackets: expected {open} ... {close}."));
        }
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(v: &[i64]) -> BTreeSet<i64> {
        v.iter().copied().collect()
    }

    #[test]
    fn parse_int_cases() {
        assert_eq!(parse_int(" 42 "), Ok(42));
        assert_eq!(parse_int("-7"), Ok(-7));
        assert_eq!(parse_int("+3"), Ok(3));
        assert_eq!(parse_int("−5"), Ok(-5));
        assert!(parse_int("").is_err());
        assert!(parse_int("abc").is_err());
        assert!(parse_int("99999999999999999999").is_err());
        assert!(parse_int("1.5").is_err());
    }

    #[test]
    fn parse_int_too_many_digits() {
        let nines = "9".repeat(25);
        let e = parse_int(&nines).unwrap_err();
        assert!(e.ends_with("has too many digits (limit 18)."), "{e}");
        assert!(e.starts_with("9999999999"), "{e}");
        let e = parse_int(&format!("-{nines}")).unwrap_err();
        assert!(e.contains("too many digits"), "{e}");
        let e = parse_int(&format!("\u{2212}{nines}")).unwrap_err();
        assert!(e.contains("too many digits"), "{e}");
        assert_eq!(parse_int("12a").unwrap_err(), "“12a” is not an integer.");
        assert_eq!(parse_int("").unwrap_err(), "Type an integer.");
        assert_eq!(parse_int("+5"), Ok(5));
        assert_eq!(parse_int("-"), Err("“-” is not an integer.".to_string()));
        assert_eq!(parse_int(&i64::MAX.to_string()), Ok(i64::MAX));
        assert_eq!(parse_int(&i64::MIN.to_string()), Ok(i64::MIN));
        assert!(parse_int_list(&format!("1, {nines}"))
            .unwrap_err()
            .contains("too many digits"));
    }

    #[test]
    fn trim_stop_cases() {
        assert_eq!(trim_stop("Step 6 is broken."), "Step 6 is broken");
        assert_eq!(trim_stop("Step 6 is broken. "), "Step 6 is broken");
        assert_eq!(trim_stop("no stop"), "no stop");
        assert_eq!(trim_stop(""), "");
        assert_eq!(trim_stop("."), "");
        assert_eq!(trim_stop("and so on..."), "and so on...");
        assert_eq!(trim_stop("and so on\u{2026}"), "and so on\u{2026}");
        assert_eq!(trim_stop("$x = 1$."), "$x = 1$");
    }

    #[test]
    fn wrong_answer_feedback_has_one_full_stop() {
        let q = Question {
            prompt: "p".into(),
            kind: QuestionKind::MultipleChoice {
                options: vec!["Step 6 is broken.".into(), "Step 2 is broken.".into()],
                correct: 0,
            },
            explanation: "Because.".into(),
        };
        let g = q.grade(&Answer::Choice(1));
        assert!(!g.correct);
        assert_eq!(
            g.feedback,
            "Not quite. The answer is Step 6 is broken. Because."
        );
        let q2 = Question {
            kind: QuestionKind::MultipleChoice {
                options: vec!["Yes".into(), "No".into()],
                correct: 0,
            },
            ..q
        };
        assert_eq!(
            q2.grade(&Answer::Choice(1)).feedback,
            "Not quite. The answer is Yes. Because."
        );
    }

    #[test]
    fn parse_lists_and_sets() {
        assert_eq!(parse_int_set("{1, -2, 3}"), Ok(set(&[1, -2, 3])));
        assert_eq!(parse_int_set("1,2,3"), Ok(set(&[1, 2, 3])));
        assert_eq!(parse_int_set("  {  3 ,1 , 1 }  "), Ok(set(&[1, 3])));
        assert_eq!(parse_int_set("{}"), Ok(set(&[])));
        assert_eq!(parse_int_set(""), Ok(set(&[])));
        assert_eq!(parse_int_list("(3, -1)"), Ok(vec![3, -1]));
        assert_eq!(parse_int_list("[1 2 2]"), Ok(vec![1, 2, 2]));
        assert!(parse_int_set("{1, 2").is_err());
        assert!(parse_int_set("1, x").is_err());
        assert!(parse_int_set("}").is_err());
        assert!(parse_int_set("{").is_err());
    }

    #[test]
    fn grading_every_kind() {
        let q = |kind| Question {
            prompt: "p".into(),
            kind,
            explanation: "e".into(),
        };
        let mc = q(QuestionKind::MultipleChoice {
            options: vec!["a".into(), "b".into()],
            correct: 1,
        });
        assert!(mc.grade(&Answer::Choice(1)).correct);
        assert!(!mc.grade(&Answer::Choice(0)).correct);
        assert!(!mc.grade(&Answer::Int(1)).correct);

        let num = q(QuestionKind::Numeric { answer: -4 });
        assert!(num.grade_text(" -4").correct);
        assert!(!num.grade_text("4").correct);
        assert!(!num.grade_text("four").correct);

        let tf = q(QuestionKind::TrueFalse { answer: false });
        assert!(tf.grade(&Answer::Bool(false)).correct);
        assert!(!tf.grade_text("false").correct);

        let sm = q(QuestionKind::SelectMany {
            options: vec!["a".into(), "b".into(), "c".into()],
            correct: [0, 2].into_iter().collect(),
        });
        assert!(
            sm.grade(&Answer::Choices([2, 0].into_iter().collect()))
                .correct
        );
        assert!(
            !sm.grade(&Answer::Choices([0].into_iter().collect()))
                .correct
        );

        let st = q(QuestionKind::SetAnswer { answer: set(&[]) });
        assert!(st.grade_text("{}").correct);
        assert!(!st.grade_text("{0}").correct);
        let st2 = q(QuestionKind::SetAnswer {
            answer: set(&[-1, 2]),
        });
        assert!(st2.grade_text("2, -1, 2").correct);

        let ls = q(QuestionKind::ListAnswer {
            answer: vec![3, -1],
        });
        assert!(ls.grade_text("3, -1").correct);
        assert!(!ls.grade_text("-1, 3").correct);

        for question in [&mc, &num, &tf, &sm, &st, &st2, &ls] {
            assert!(question.grade(&question.correct_answer()).correct);
            assert!(!question.texts().is_empty());
        }
    }

    fn toks(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn token_set_parsing_edge_cases() {
        assert_eq!(parse_token_set(""), Ok(toks(&[])));
        assert_eq!(parse_token_set("   "), Ok(toks(&[])));
        assert_eq!(parse_token_set("{}"), Ok(toks(&[])));
        assert_eq!(parse_token_set("\u{2205}"), Ok(toks(&[])));
        assert_eq!(parse_token_set(" { a , b,a} "), Ok(toks(&["a", "b"])));
        assert_eq!(parse_token_set("{,}"), Ok(toks(&[])));
        assert_eq!(parse_token_set("b,a"), Ok(toks(&["a", "b"])));
        assert_eq!(parse_token_set("{é, ∪, é}"), Ok(toks(&["é", "∪"])));
        assert_eq!(parse_token_set("{A, a}"), Ok(toks(&["A", "a"])));
        assert!(parse_token_set("{a, b").is_err());
        assert!(parse_token_set("a}").is_err());
        assert!(parse_token_set("{").is_err());
        assert!(parse_token_set("}").is_err());
        assert_eq!(token_set_text(&toks(&["b", "a"])), "{a, b}");
        assert_eq!(token_set_text(&toks(&[])), "\u{2205}");
    }

    #[test]
    fn token_set_question() {
        let q = Question {
            prompt: "p".into(),
            kind: QuestionKind::TokenSet {
                answer: toks(&["x", "y"]),
            },
            explanation: "e".into(),
        };
        assert!(q.grade_text("{y, x, y}").correct);
        assert!(!q.grade_text("{x}").correct);
        assert!(!q.grade_text("{X, y}").correct);
        assert!(!q.grade_text("{x").correct);
        assert!(q.grade(&q.correct_answer()).correct);
        assert!(q.grade_text(&q.answer_text()).correct);
        assert!(q.format_hint().is_some());
        let empty = Question {
            prompt: "p".into(),
            kind: QuestionKind::TokenSet { answer: toks(&[]) },
            explanation: "e".into(),
        };
        assert!(empty.grade_text("∅").correct);
        assert!(empty.grade_text(&empty.answer_text()).correct);
    }

    #[test]
    fn typed_junk_is_not_interpreted_as_tex() {
        use crate::richtext::{parse, Segment};
        for junk in ["$\\foo$", "$x$", "$$y$$", "\\$z$"] {
            let q = Question {
                prompt: "p".into(),
                kind: QuestionKind::Numeric { answer: 3 },
                explanation: "e".into(),
            };
            let g = q.grade_text(junk);
            assert!(!g.correct);
            assert!(
                parse(&g.feedback)
                    .iter()
                    .all(|s| matches!(s, Segment::Text(_))),
                "{junk}: {}",
                g.feedback
            );
        }
    }

    #[test]
    fn custom_grader() {
        let allowed = vec!["red".to_string(), "blue".to_string()];
        let q = Question::custom("p", "red", "because", move |t| {
            let ok = allowed.iter().any(|a| a == t);
            Grade {
                correct: ok,
                feedback: if ok {
                    "yes".into()
                } else {
                    format!("{t} is not allowed")
                },
            }
        });
        assert!(q.grade_text("  blue ").correct);
        let bad = q.grade_text("green");
        assert!(!bad.correct);
        assert_eq!(bad.feedback, "green is not allowed");
        // (a custom grader that echoes typed text must use richtext::escape; see ARCHITECTURE)
        assert!(q.grade_text(&q.answer_text()).correct);
        assert!(q.grade(&q.correct_answer()).correct);
        assert!(!q.grade(&Answer::Int(1)).correct);
        assert_eq!(q.clone(), q);
        let other = Question::custom("p", "red", "because", |_| Grade {
            correct: true,
            feedback: String::new(),
        });
        assert_ne!(q, other);
        assert_eq!(format!("{:?}", q.format_hint()), "None");
        assert!(format!("{q:?}").contains("Grader(..)"));
    }

    fn pairs(v: &[(i64, i64)]) -> BTreeSet<(i64, i64)> {
        v.iter().copied().collect()
    }

    #[test]
    fn pair_set_valid_forms() {
        let want = pairs(&[(1, 2), (3, 4)]);
        for ok in [
            "{(1,2),(3,4)}",
            "(1,2) (3,4)",
            "(1,2),(3,4)",
            "  { ( 1 , 2 ) ; ( 3 , 4 ) }  ",
            "{(3,4),(1,2),(3,4)}",
            "{(1,2)(3,4)}",
            "[1,2] [3,4]",
            "\u{27e8}1,2\u{27e9}\u{3000}\u{27e8}3,4\u{27e9}",
            "\u{ff5b}\u{ff08}1\u{ff0c}2\u{ff09}\u{ff0c}\u{ff08}3\u{ff0c}4\u{ff09}\u{ff5d}",
            "(1,2)\u{a0}(3,4)\n(1,2)",
            "\\{(1,2),(3,4)\\}",
            "{(+1, 2), (3,+4)}",
        ] {
            assert_eq!(parse_pair_set(ok), Ok(want.clone()), "{ok:?}");
        }
        assert_eq!(
            parse_pair_set("{(-1,\u{2212}2), (0,0), (9223372036854775807,-9223372036854775808)}"),
            Ok(pairs(&[(-1, -2), (0, 0), (i64::MAX, i64::MIN)]))
        );
        assert_eq!(parse_pair_set("(1,1)"), Ok(pairs(&[(1, 1)])));
    }

    #[test]
    fn pair_set_empty_forms() {
        for e in [
            "",
            "   ",
            "{}",
            "{ }",
            "\u{2205}",
            " \u{2205} ",
            "\\varnothing",
            "\\{\\}",
            "{,;}",
        ] {
            assert_eq!(parse_pair_set(e), Ok(pairs(&[])), "{e:?}");
        }
    }

    #[test]
    fn pair_set_junk_is_an_error_and_never_panics() {
        for bad in [
            "(1,2",
            "((",
            "(1,2,3)",
            "(1)",
            "()",
            "(,)",
            "(1,)",
            "(,2)",
            "(a,b)",
            "(1.5,2)",
            "1,2",
            "{1,2}",
            "{(1,2)",
            "(1,2)}",
            "{",
            "}",
            "(1,2)(",
            "((1,2))",
            "(1,2) x",
            "\u{1f600}",
            "(99999999999999999999,1)",
            "(1,-9223372036854775809)",
            "(1 2)",
            "(1,2)]",
        ] {
            let r = parse_pair_set(bad);
            assert!(r.is_err(), "{bad:?} gave {r:?}");
            let msg = r.unwrap_err();
            assert!(msg.contains("(1,2)"), "{bad:?}: {msg}");
        }
        // never panics on long or odd input, and error text stays short
        let long = "(".repeat(10_000);
        let e = parse_pair_set(&long).unwrap_err();
        assert!(e.chars().count() < 300, "{}", e.chars().count());
        let long2 = format!("({}", "1,".repeat(5_000));
        assert!(parse_pair_set(&long2).unwrap_err().chars().count() < 300);
        let big = (0..2_000)
            .map(|i| format!("({i},{})", -i))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(parse_pair_set(&format!("{{{big}}}")).unwrap().len(), 2_000);
        for u in [
            "\u{200b}",
            "é",
            "\u{0}",
            "\u{ff08}\u{ff09}",
            "\\",
            "\\{",
            "\u{2205}x",
            "{\u{2205}}",
        ] {
            let _ = parse_pair_set(u);
        }
    }

    #[test]
    fn pair_set_errors_escape_dollars() {
        use crate::richtext::{parse, Segment};
        for junk in [
            "$x$",
            "($x$,1)",
            "($\\foo$",
            "(1,$2$)",
            "$$y$$",
            "\\$z$ (1,2,3)",
            "{$a$",
        ] {
            let e = parse_pair_set(junk).unwrap_err();
            assert!(
                parse(&e).iter().all(|s| matches!(s, Segment::Text(_))),
                "{junk}: {e}"
            );
            let q = Question {
                prompt: "p".into(),
                kind: QuestionKind::PairSet {
                    answer: pairs(&[(1, 2)]),
                },
                explanation: "e".into(),
            };
            let g = q.grade_text(junk);
            assert!(!g.correct);
            assert!(
                parse(&g.feedback)
                    .iter()
                    .all(|s| matches!(s, Segment::Text(_))),
                "{junk}: {}",
                g.feedback
            );
        }
    }

    #[test]
    fn pair_set_text_and_round_trip() {
        assert_eq!(pair_set_text(&pairs(&[])), r"\varnothing");
        assert_eq!(
            pair_set_text(&pairs(&[(3, 4), (1, 2), (-1, 0)])),
            r"\{(-1,0),(1,2),(3,4)\}"
        );
        // brute force: every subset of a small grid round-trips through text and the parser
        let grid: Vec<(i64, i64)> = (-1..=1)
            .flat_map(|a| (0..=2).map(move |b| (a, b)))
            .collect();
        for mask in 0u32..(1 << grid.len()) {
            let set: BTreeSet<(i64, i64)> = grid
                .iter()
                .enumerate()
                .filter(|(i, _)| mask >> i & 1 == 1)
                .map(|(_, p)| *p)
                .collect();
            assert_eq!(parse_pair_set(&pair_set_text(&set)), Ok(set.clone()));
            let plain = set
                .iter()
                .map(|(a, b)| format!("({a}, {b})"))
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(parse_pair_set(&plain), Ok(set));
        }
    }

    #[test]
    fn pair_set_question() {
        let q = Question {
            prompt: "p".into(),
            kind: QuestionKind::PairSet {
                answer: pairs(&[(1, 2), (3, 4)]),
            },
            explanation: "e".into(),
        };
        assert!(q.grade_text("{(3,4), (1,2)}").correct);
        assert!(q.grade_text("(1,2)(3,4)(1,2)").correct);
        assert!(!q.grade_text("{(1,2)}").correct);
        assert!(!q.grade_text("{(2,1),(4,3)}").correct);
        assert!(!q.grade_text("{(1,2),(3,4),(5,6)}").correct);
        assert!(!q.grade_text("{}").correct);
        let bad = q.grade_text("(1,2");
        assert!(!bad.correct);
        assert!(bad.feedback.contains("closing"));
        assert!(q.grade(&q.correct_answer()).correct);
        assert!(!q.grade(&Answer::Pairs(pairs(&[(1, 2)]))).correct);
        assert!(
            !q.grade(&Answer::Set(pairs(&[]).iter().map(|p| p.0).collect()))
                .correct
        );
        assert!(!q.grade(&Answer::Tokens(BTreeSet::new())).correct);
        assert_eq!(q.answer_text(), r"$\{(1,2),(3,4)\}$");
        assert!(q.grade_text(q.answer_text().trim_matches('$')).correct);
        assert!(!q.grade(&Answer::Pairs(pairs(&[]))).correct);
        assert_eq!(
            q.format_hint(),
            Some("Type pairs like (1,2), (3,4); {} for none.")
        );
        assert!(q
            .texts()
            .iter()
            .all(|t| crate::richtext::unterminated(t) == 0));
        let wrong = q.grade(&Answer::Pairs(pairs(&[])));
        assert!(wrong
            .feedback
            .starts_with("Not quite. The answer is $\\{(1,2),(3,4)\\}$."));
        let empty = Question {
            prompt: "p".into(),
            kind: QuestionKind::PairSet { answer: pairs(&[]) },
            explanation: "e".into(),
        };
        assert!(empty.grade_text("{}").correct);
        assert!(empty.grade_text("\u{2205}").correct);
        assert!(empty.grade_text("").correct);
        assert!(
            empty
                .grade_text(empty.answer_text().trim_matches('$'))
                .correct
        );
        assert!(crate::registry::typed_question_problems(&q).is_empty());
        assert!(crate::registry::typed_question_problems(&empty).is_empty());
    }

    #[test]
    fn set_tex_rendering() {
        assert_eq!(set_tex(&set(&[])), r"\varnothing");
        assert_eq!(set_tex(&set(&[2, 1])), r"\{1, 2\}");
    }
}
