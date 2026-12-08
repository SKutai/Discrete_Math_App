//! Sections of this area as dm-kit data. Placeholder until the area is built.

use dm_kit::{Block, Cite, SectionBundle};

pub fn sections() -> Vec<SectionBundle> {
    vec![SectionBundle {
        id: "5.1",
        chapter: 5,
        chapter_title: "Functions",
        title: "Function Basics",
        pages: (105, 111),
        lesson: vec![Block::paragraph(
            "This section is coming soon: its lesson, labs, puzzles and practice are being written.",
        )
        .cite(Cite::section("5.1", 105))],
        labs: vec![],
        puzzles: vec![],
        practice: vec![],
    }]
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
