//! "Arrange the proof steps" puzzles.
//!
//! A puzzle has proof steps (listed in one intended order) and distractor
//! steps that do not belong in the proof. Each step names the steps it uses
//! (`after`); any order in which every step comes after the steps it uses is
//! accepted, so several orders can be correct.

use std::collections::{BTreeSet, HashMap};

use crate::lesson::Cite;

/// One proof step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// Unique within the puzzle (steps and distractors together).
    pub id: &'static str,
    /// Rich text.
    pub text: &'static str,
    /// Ids of proof steps that must come before this one.
    pub after: &'static [&'static str],
}

/// A wrong step that must be left out, with the reason it is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distractor {
    pub id: &'static str,
    pub text: &'static str,
    /// Rich text shown after checking.
    pub why: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    pub id: &'static str,
    pub title: &'static str,
    /// The claim being proved (rich text).
    pub claim: &'static str,
    pub cite: Option<Cite>,
    /// Proof steps in one correct (intended) order.
    pub steps: Vec<Step>,
    pub distractors: Vec<Distractor>,
}

/// Feedback for one submitted (or missing) step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepFeedback {
    /// In the proof and every step it uses comes earlier.
    Correct,
    /// In the proof, but these steps must come first.
    NeedsFirst(Vec<&'static str>),
    /// A distractor, an unknown id, or a repeated step.
    DoesNotBelong,
    /// A proof step that was not submitted.
    Missing,
}

/// Result of [`Puzzle::check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleCheck {
    /// Feedback for each submitted step in submitted order, then one
    /// [`StepFeedback::Missing`] entry for each proof step left out.
    pub steps: Vec<(String, StepFeedback)>,
    pub solved: bool,
}

impl Puzzle {
    /// Every step and distractor, in a fixed display order (proof steps and
    /// distractors interleaved deterministically, so the answer is not the
    /// listing order). Returns `(id, text)`.
    pub fn pool(&self) -> Vec<(&'static str, &'static str)> {
        let mut all: Vec<(&'static str, &'static str)> = self
            .steps
            .iter()
            .map(|s| (s.id, s.text))
            .chain(self.distractors.iter().map(|d| (d.id, d.text)))
            .collect();
        // Deterministic shuffle keyed on the ids.
        all.sort_by_key(|(id, _)| fnv(id));
        all
    }

    /// Text of a step or distractor.
    pub fn text_of(&self, id: &str) -> Option<&'static str> {
        self.steps
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.text)
            .or_else(|| self.distractors.iter().find(|d| d.id == id).map(|d| d.text))
    }

    /// The intended order of proof-step ids.
    pub fn intended_order(&self) -> Vec<&'static str> {
        self.steps.iter().map(|s| s.id).collect()
    }

    /// Checks a submitted order of ids. Never panics.
    pub fn check<S: AsRef<str>>(&self, order: &[S]) -> PuzzleCheck {
        let deps: HashMap<&str, &[&'static str]> =
            self.steps.iter().map(|s| (s.id, s.after)).collect();
        let mut seen: BTreeSet<&'static str> = BTreeSet::new();
        let mut out = Vec::new();
        for id in order {
            let id = id.as_ref();
            let feedback = match deps.get(id) {
                Some(_) if seen.contains(id) => StepFeedback::DoesNotBelong,
                Some(after) => {
                    let missing: Vec<&'static str> = after
                        .iter()
                        .copied()
                        .filter(|d| !seen.contains(d))
                        .collect();
                    if missing.is_empty() {
                        StepFeedback::Correct
                    } else {
                        StepFeedback::NeedsFirst(missing)
                    }
                }
                None => StepFeedback::DoesNotBelong,
            };
            if let Some(step) = self.steps.iter().find(|s| s.id == id) {
                seen.insert(step.id);
            }
            out.push((id.to_string(), feedback));
        }
        for s in &self.steps {
            if !seen.contains(s.id) {
                out.push((s.id.to_string(), StepFeedback::Missing));
            }
        }
        let solved = out.iter().all(|(_, f)| *f == StepFeedback::Correct);
        PuzzleCheck { steps: out, solved }
    }

    /// Human-readable feedback for one entry (rich text).
    pub fn message(&self, feedback: &StepFeedback, id: &str) -> String {
        match feedback {
            StepFeedback::Correct => "Correct here.".to_string(),
            StepFeedback::NeedsFirst(ids) => {
                let names: Vec<String> = ids
                    .iter()
                    .map(|d| format!("“{}”", self.text_of(d).unwrap_or(d)))
                    .collect();
                format!("This step needs {} first.", names.join(" and "))
            }
            StepFeedback::DoesNotBelong => match self.distractors.iter().find(|d| d.id == id) {
                Some(d) => format!("This step does not belong in the proof: {}", d.why),
                None => "This step does not belong here (it is repeated or unknown).".to_string(),
            },
            StepFeedback::Missing => "Missing: the proof needs this step.".to_string(),
        }
    }

    /// Every rich-text string of the puzzle (for TeX checks).
    pub fn texts(&self) -> Vec<(String, String)> {
        let mut v = vec![
            (format!("puzzle {} title", self.id), self.title.to_string()),
            (format!("puzzle {} claim", self.id), self.claim.to_string()),
        ];
        for s in &self.steps {
            v.push((
                format!("puzzle {} step {}", self.id, s.id),
                s.text.to_string(),
            ));
        }
        for d in &self.distractors {
            v.push((
                format!("puzzle {} distractor {}", self.id, d.id),
                d.text.to_string(),
            ));
            v.push((
                format!("puzzle {} why {}", self.id, d.id),
                d.why.to_string(),
            ));
        }
        v
    }

    /// Structural problems (empty list = fine): duplicate ids, unknown or
    /// forward dependencies, an intended order that fails its own check.
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        let mut ids = BTreeSet::new();
        for id in self
            .steps
            .iter()
            .map(|s| s.id)
            .chain(self.distractors.iter().map(|d| d.id))
        {
            if !ids.insert(id) {
                p.push(format!("puzzle {}: duplicate id {id}", self.id));
            }
        }
        for s in &self.steps {
            for d in s.after {
                if !self.steps.iter().any(|t| t.id == *d) {
                    p.push(format!(
                        "puzzle {}: step {} depends on unknown step {d}",
                        self.id, s.id
                    ));
                }
            }
        }
        if self.steps.is_empty() {
            p.push(format!("puzzle {}: no steps", self.id));
        }
        if !self.check(&self.intended_order()).solved {
            p.push(format!(
                "puzzle {}: intended order violates its dependencies",
                self.id
            ));
        }
        p
    }
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use StepFeedback::*;

    fn sample() -> Puzzle {
        Puzzle {
            id: "p",
            title: "t",
            claim: "c",
            cite: None,
            steps: vec![
                Step {
                    id: "a",
                    text: "A",
                    after: &[],
                },
                Step {
                    id: "b",
                    text: "B",
                    after: &["a"],
                },
                Step {
                    id: "c",
                    text: "C",
                    after: &["a"],
                },
                Step {
                    id: "d",
                    text: "D",
                    after: &["b", "c"],
                },
            ],
            distractors: vec![Distractor {
                id: "x",
                text: "X",
                why: "wrong",
            }],
        }
    }

    #[test]
    fn several_orders_are_correct() {
        let p = sample();
        assert!(p.check(&["a", "b", "c", "d"]).solved);
        assert!(p.check(&["a", "c", "b", "d"]).solved);
        assert!(p.problems().is_empty());
    }

    #[test]
    fn wrong_order_reports_needed_steps() {
        let p = sample();
        let r = p.check(&["b", "a", "c", "d"]);
        assert!(!r.solved);
        assert_eq!(r.steps[0], ("b".into(), NeedsFirst(vec!["a"])));
        assert_eq!(r.steps[3].1, Correct);
    }

    #[test]
    fn distractor_missing_duplicate_unknown() {
        let p = sample();
        let r = p.check(&["a", "x", "a", "zzz", "b"]);
        assert!(!r.solved);
        assert_eq!(r.steps[1].1, DoesNotBelong);
        assert_eq!(r.steps[2].1, DoesNotBelong);
        assert_eq!(r.steps[3].1, DoesNotBelong);
        assert_eq!(r.steps[4].1, Correct);
        assert_eq!(r.steps[5], ("c".into(), Missing));
        assert_eq!(r.steps[6], ("d".into(), Missing));
        assert!(p.message(&r.steps[1].1, "x").contains("wrong"));
        assert!(p.message(&NeedsFirst(vec!["a"]), "b").contains("“A”"));
    }

    #[test]
    fn empty_submission() {
        let p = sample();
        let r = p.check::<&str>(&[]);
        assert!(!r.solved);
        assert_eq!(r.steps.len(), 4);
        assert!(r.steps.iter().all(|(_, f)| *f == Missing));
    }

    #[test]
    fn problems_detects_bad_dependencies() {
        let mut p = sample();
        p.steps[0].after = &["d"];
        assert!(!p.problems().is_empty());
        let mut q = sample();
        q.steps[1].after = &["nope"];
        assert!(q.problems().iter().any(|m| m.contains("unknown")));
    }

    #[test]
    fn pool_contains_everything() {
        let p = sample();
        let pool = p.pool();
        assert_eq!(pool.len(), 5);
        assert_eq!(p.text_of("x"), Some("X"));
        assert_eq!(p.text_of("nope"), None);
    }
}
