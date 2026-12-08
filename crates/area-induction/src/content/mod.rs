//! Sections of this area as dm-kit data.

use dm_kit::SectionBundle;

pub mod s4_1;
pub mod s4_1_1;
pub mod s4_2;

pub fn sections() -> Vec<SectionBundle> {
    vec![s4_1::section(), s4_1_1::section(), s4_2::section()]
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
