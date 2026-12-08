//! Sections of Notes Chapter 1 (§1.1-1.4) as dm-kit data.

use dm_kit::SectionBundle;

pub mod s1_3;

/// Every section of this area, in notes order.
pub fn sections() -> Vec<SectionBundle> {
    vec![s1_3::section()]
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
