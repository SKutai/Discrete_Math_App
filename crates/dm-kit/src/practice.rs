//! Auto-graded practice questions.
//!
//! A generator is a plain `fn(seed: u64) -> Question` (see
//! [`crate::registry::PracticeGen`]); use [`crate::Rng`] inside it. Typed
//! answers are parsed by [`parse_int`], [`parse_int_list`] and
//! [`parse_int_set`], which never panic.

use std::collections::BTreeSet;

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
    /// The correct answer, as an [`Answer`].
    pub fn correct_answer(&self) -> Answer {
        match &self.kind {
            QuestionKind::MultipleChoice { correct, .. } => Answer::Choice(*correct),
            QuestionKind::Numeric { answer } => Answer::Int(*answer),
            QuestionKind::TrueFalse { answer } => Answer::Bool(*answer),
            QuestionKind::SelectMany { correct, .. } => Answer::Choices(correct.clone()),
            QuestionKind::SetAnswer { answer } => Answer::Set(answer.clone()),
            QuestionKind::ListAnswer { answer } => Answer::List(answer.clone()),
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
        }
    }

    /// Grades an answer. An answer of the wrong shape is simply incorrect.
    pub fn grade(&self, answer: &Answer) -> Grade {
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
            _ => false,
        };
        let feedback = if correct {
            format!("Correct. {}", self.explanation)
        } else {
            format!(
                "Not quite. The answer is {}. {}",
                self.answer_text(),
                self.explanation
            )
        };
        Grade { correct, feedback }
    }

    /// Parses typed text for the typed kinds (Numeric, SetAnswer, ListAnswer)
    /// and grades it. A parse error is returned as an incorrect grade whose
    /// feedback explains the expected format.
    pub fn grade_text(&self, text: &str) -> Grade {
        let parsed = match &self.kind {
            QuestionKind::Numeric { .. } => parse_int(text).map(Answer::Int),
            QuestionKind::SetAnswer { .. } => parse_int_set(text).map(Answer::Set),
            QuestionKind::ListAnswer { .. } => parse_int_list(text).map(Answer::List),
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
            _ => None,
        }
    }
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
    t.parse::<i64>()
        .map_err(|_| format!("“{}” is not an integer.", text.trim()))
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

    #[test]
    fn set_tex_rendering() {
        assert_eq!(set_tex(&set(&[])), r"\varnothing");
        assert_eq!(set_tex(&set(&[2, 1])), r"\{1, 2\}");
    }
}
