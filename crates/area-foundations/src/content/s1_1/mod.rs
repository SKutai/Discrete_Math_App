//! Notes §1.1 Definition, Hypothesis, and Conclusion (pp. 4-13).
//!
//! Files: `lesson.rs`, `puzzles.rs`, `practice.rs` (content), `ready.rs`
//! (the visibility flag), labs in `content/labs/`.

use dm_kit::SectionBundle;

pub mod lesson;
pub mod practice;
pub mod puzzles;
pub mod ready;

pub use ready::READY;

pub const SECTION: &str = "1.1";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Definition, Hypothesis, and Conclusion",
        pages: (4, 13),
        lesson: lesson::lesson(),
        labs: crate::content::labs::ready_for(SECTION),
        puzzles: puzzles::puzzles(),
        practice: practice::generators(),
    }
}
