//! Notes §1.2 Proofs (pp. 13-23).
//!
//! Files: `lesson.rs`, `puzzles.rs`, `practice.rs` (content), `ready.rs`
//! (the visibility flag), labs in `content/labs/`.

use dm_kit::SectionBundle;

pub mod lesson;
pub mod practice;
pub mod puzzles;
pub mod ready;

pub use ready::READY;

pub const SECTION: &str = "1.2";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Proofs",
        pages: (13, 23),
        lesson: lesson::lesson(),
        labs: crate::content::labs::ready_for(SECTION),
        puzzles: puzzles::puzzles(),
        practice: practice::generators(),
    }
}
