//! Sections of Notes Chapter 5 (§5.1-5.3) as dm-kit data.

use dm_kit::{Block, Cite, SectionBundle};

pub mod s5_1;
pub mod s5_1_practice;
pub mod s5_3;
pub mod s5_3_practice;

/// Placeholder bundle for a section that is not written yet (keeps its routes alive).
fn placeholder(id: &'static str, title: &'static str, pages: (u16, u16)) -> SectionBundle {
    SectionBundle {
        id,
        chapter: 5,
        chapter_title: "Functions",
        title,
        pages,
        lesson: vec![Block::paragraph(
            "This section is coming soon: its lesson, labs, puzzles and practice are being written.",
        )
        .cite(Cite::section(id, pages.0))],
        labs: vec![],
        puzzles: vec![],
        practice: vec![],
    }
}

/// Every section of this area, in notes order.
pub fn sections() -> Vec<SectionBundle> {
    vec![
        s5_1::section(),
        placeholder("5.2", "Composition", (111, 115)),
        s5_3::section(),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn sections_are_valid() {
        for s in super::sections() {
            assert!(s.problems().is_empty(), "{:?}", s.problems());
        }
    }
}
