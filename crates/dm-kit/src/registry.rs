//! The registry: one [`SectionBundle`] per notes section.
//!
//! Each area crate exports `pub fn sections() -> Vec<SectionBundle>`; the web
//! shell and the `dm-catalog` tool list them. [`SectionBundle::problems`]
//! checks the invariants every section must satisfy.

use std::collections::BTreeSet;

use crate::lesson::{Block, BlockKind};
use crate::practice::{Question, QuestionKind};
use crate::puzzle::Puzzle;

/// A lab listed in a section. Its view lives in the area crate's `ui` module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabInfo {
    /// Unique within the section, e.g. `"division-explorer"`.
    pub id: &'static str,
    pub title: &'static str,
    /// One sentence (rich text).
    pub description: &'static str,
}

/// A practice generator: `generate(seed)` builds a question.
#[derive(Debug, Clone, Copy)]
pub struct PracticeGen {
    pub id: &'static str,
    pub title: &'static str,
    pub generate: fn(u64) -> Question,
}

/// Everything the app knows about one notes section.
#[derive(Debug, Clone)]
pub struct SectionBundle {
    /// Notes section number, e.g. `"1.3"`. Used in routes: `#/s/1.3`.
    pub id: &'static str,
    /// Chapter number and title, e.g. `1`, `"Fundamentals"`.
    pub chapter: u8,
    pub chapter_title: &'static str,
    /// Section title as in the notes' table of contents.
    pub title: &'static str,
    /// First and last printed page of the section.
    pub pages: (u16, u16),
    pub lesson: Vec<Block>,
    pub labs: Vec<LabInfo>,
    pub puzzles: Vec<Puzzle>,
    pub practice: Vec<PracticeGen>,
}

/// Seeds every generator is checked with.
pub const CHECK_SEEDS: std::ops::Range<u64> = 0..20;

impl SectionBundle {
    pub fn puzzle(&self, id: &str) -> Option<&Puzzle> {
        self.puzzles.iter().find(|p| p.id == id)
    }
    pub fn lab(&self, id: &str) -> Option<&LabInfo> {
        self.labs.iter().find(|l| l.id == id)
    }
    pub fn practice_gen(&self, id: &str) -> Option<&PracticeGen> {
        self.practice.iter().find(|g| g.id == id)
    }

    /// The four routes of this section.
    pub fn routes(&self) -> Vec<String> {
        let base = format!("#/s/{}", self.id);
        vec![
            base.clone(),
            format!("{base}/labs"),
            format!("{base}/puzzles"),
            format!("{base}/practice"),
        ]
    }

    /// Every rich-text string of the section with a location label:
    /// lesson, labs, puzzles and practice (every generator at [`CHECK_SEEDS`]).
    pub fn texts(&self) -> Vec<(String, String)> {
        let mut v = Vec::new();
        v.push((format!("§{} title", self.id), self.title.to_string()));
        for (i, b) in self.lesson.iter().enumerate() {
            for t in b.texts() {
                v.push((format!("§{} lesson block {}", self.id, i + 1), t));
            }
        }
        for l in &self.labs {
            v.push((
                format!("§{} lab {}", self.id, l.id),
                l.description.to_string(),
            ));
        }
        for p in &self.puzzles {
            for (w, t) in p.texts() {
                v.push((format!("§{} {}", self.id, w), t));
            }
        }
        for g in &self.practice {
            for seed in CHECK_SEEDS {
                for t in (g.generate)(seed).texts() {
                    v.push((format!("§{} practice {} seed {}", self.id, g.id, seed), t));
                }
            }
        }
        v
    }

    /// Invariant violations (empty = fine): embeds name existing items, ids
    /// unique, puzzles well formed, every generated question accepts its own
    /// correct answer, no unterminated `$`.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        let s = self.id;
        for b in &self.lesson {
            match b.kind {
                BlockKind::Lab(id) if self.lab(id).is_none() => {
                    p.push(format!("§{s}: lesson embeds unknown lab {id}"))
                }
                BlockKind::Puzzle(id) if self.puzzle(id).is_none() => {
                    p.push(format!("§{s}: lesson embeds unknown puzzle {id}"))
                }
                BlockKind::Practice(id) if self.practice_gen(id).is_none() => {
                    p.push(format!("§{s}: lesson embeds unknown practice {id}"))
                }
                _ => {}
            }
        }
        dupes(s, "lab", self.labs.iter().map(|l| l.id), &mut p);
        dupes(s, "puzzle", self.puzzles.iter().map(|x| x.id), &mut p);
        dupes(s, "practice", self.practice.iter().map(|g| g.id), &mut p);
        for puzzle in &self.puzzles {
            p.extend(puzzle.problems().into_iter().map(|m| format!("§{s}: {m}")));
        }
        for g in &self.practice {
            for seed in CHECK_SEEDS {
                let q = (g.generate)(seed);
                p.extend(
                    typed_question_problems(&q)
                        .into_iter()
                        .map(|m| format!("§{s}: practice {} seed {seed}: {m}", g.id)),
                );
                if !q.grade(&q.correct_answer()).correct {
                    p.push(format!(
                        "§{s}: practice {} seed {seed}: own answer graded wrong",
                        g.id
                    ));
                }
            }
        }
        for (w, t) in self.texts() {
            if crate::richtext::unterminated(&t) > 0 {
                p.push(format!("{w}: unterminated $ in {t:?}"));
            }
        }
        p
    }
}

/// For Custom, TokenSet and PairSet questions: the sample answer must be non-empty
/// (Custom) and accepted by `grade_text`.
pub fn typed_question_problems(q: &Question) -> Vec<String> {
    let mut p = Vec::new();
    match &q.kind {
        QuestionKind::Custom { sample_answer, .. } => {
            if sample_answer.trim().is_empty() {
                p.push("custom question has an empty sample_answer".to_string());
            }
            if !q.grade_text(sample_answer).correct {
                p.push(format!(
                    "custom grader rejects its sample {sample_answer:?}"
                ));
            }
        }
        QuestionKind::TokenSet { .. } => {
            let t = q.answer_text();
            if !q.grade_text(&t).correct {
                p.push(format!(
                    "token-set question rejects its own answer text {t:?}"
                ));
            }
        }
        QuestionKind::PairSet { .. } => {
            let t = q.answer_text();
            let typed = t.trim_matches('$');
            if !q.grade_text(typed).correct {
                p.push(format!(
                    "pair-set question rejects its own answer text {typed:?}"
                ));
            }
        }
        _ => {}
    }
    p
}

fn dupes<'a>(s: &str, what: &str, ids: impl Iterator<Item = &'a str>, p: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            p.push(format!("§{s}: duplicate {what} id {id}"));
        }
    }
}

/// Problems across sections: duplicate section ids plus each section's own.
pub fn registry_problems(sections: &[SectionBundle]) -> Vec<String> {
    let mut p = Vec::new();
    dupes("*", "section", sections.iter().map(|s| s.id), &mut p);
    for s in sections {
        p.extend(s.problems());
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice::QuestionKind;

    fn q(seed: u64) -> Question {
        Question {
            prompt: format!("$x = {seed}$"),
            kind: QuestionKind::Numeric {
                answer: seed as i64,
            },
            explanation: String::new(),
        }
    }

    fn bundle() -> SectionBundle {
        SectionBundle {
            id: "9.9",
            chapter: 9,
            chapter_title: "Test",
            title: "Test section",
            pages: (1, 2),
            lesson: vec![Block::paragraph("Hi $x$"), Block::practice("g")],
            labs: vec![],
            puzzles: vec![],
            practice: vec![PracticeGen {
                id: "g",
                title: "G",
                generate: q,
            }],
        }
    }

    #[test]
    fn good_bundle_has_no_problems() {
        let b = bundle();
        assert!(b.problems().is_empty(), "{:?}", b.problems());
        assert_eq!(b.routes()[3], "#/s/9.9/practice");
        assert!(b.texts().len() > 20);
    }

    #[test]
    fn detects_bad_embeds_and_duplicates() {
        let mut b = bundle();
        b.lesson.push(Block::lab("nope"));
        b.lesson.push(Block::paragraph("broken $x"));
        let p = b.problems();
        assert!(p.iter().any(|m| m.contains("unknown lab")));
        assert!(p.iter().any(|m| m.contains("unterminated")));
        let p2 = registry_problems(&[bundle(), bundle()]);
        assert!(p2.iter().any(|m| m.contains("duplicate section")));
    }
}
