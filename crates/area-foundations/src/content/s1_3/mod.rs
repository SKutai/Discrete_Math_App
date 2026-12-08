//! Notes §1.3 Division Algorithm (pp. 23-26): the reference section.
//!
//! Conventions (from the notes): the theorem is stated for integers `m` and
//! `n > 0` with `0 <= r < n` and `m = n·q + r`; `b | a` is only written for
//! `b != 0` (Definition 1.1.0.5); 0 is a natural number. All prose is ours.
//!
//! Files: `lesson.rs`, `puzzles.rs`, `practice.rs` (content), `ready.rs`
//! (the visibility flag), labs in `content/labs/`.

use dm_kit::SectionBundle;

pub mod lesson;
pub mod practice;
pub mod puzzles;
pub mod ready;

pub use ready::READY;

pub const SECTION: &str = "1.3";
/// Kept for existing references: the id of the Division explorer lab.
pub const LAB_DIVISION: &str = crate::content::labs::div_explorer::ID;

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,
        chapter: 1,
        chapter_title: "Fundamentals",
        title: "Division Algorithm",
        pages: (23, 26),
        lesson: lesson::lesson(),
        labs: crate::content::labs::ready_for(SECTION),
        puzzles: puzzles::puzzles(),
        practice: practice::generators(),
    }
}
