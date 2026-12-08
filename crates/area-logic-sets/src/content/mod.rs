//! Sections of this area as dm-kit data. Placeholder until the area is built.

use dm_kit::SectionBundle;

pub mod s1_5;
pub mod s1_6;
pub mod s2_1;
pub mod s2_2;

pub fn sections() -> Vec<SectionBundle> {
    vec![
        s1_5::section(),
        s1_6::section(),
        s2_1::section(),
        s2_2::section(),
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
