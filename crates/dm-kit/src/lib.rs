//! dm-kit: the pure-Rust model shared by every crate of Discrete Math Lab.
//!
//! No UI dependencies: everything here is plain data plus functions, so it is
//! unit-tested natively and reused by the catalog tool and the web UI.
//!
//! * [`richtext`]: prose with `$...$` / `$$...$$` TeX.
//! * [`lesson`]: lesson blocks and notes citations.
//! * [`puzzle`]: "arrange the proof steps" puzzles and their checker.
//! * [`practice`]: auto-graded questions, answer parsing, grading.
//! * [`rng`]: a tiny seeded RNG for practice generators.
//! * [`registry`]: [`registry::SectionBundle`] and registry validation.

pub mod lesson;
pub mod practice;
pub mod puzzle;
pub mod registry;
pub mod richtext;
pub mod rng;

pub use lesson::{Block, BlockKind, Cite, ResultKind};
pub use practice::{Answer, Grade, Grader, Question, QuestionKind};
pub use puzzle::{GroupedPuzzle, Puzzle, PuzzleCheck, Step, StepFeedback};
pub use registry::{LabInfo, PracticeGen, SectionBundle};
pub use rng::Rng;
