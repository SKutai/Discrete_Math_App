//! Sections of Notes Chapter 5 (§5.1-5.3) as dm-kit data.

use dm_kit::SectionBundle;

pub mod s5_1;
pub mod s5_1_practice;
pub mod s5_2;
pub mod s5_2_practice;
pub mod s5_3;
pub mod s5_3_practice;

/// Every section of this area, in notes order.
pub fn sections() -> Vec<SectionBundle> {
    vec![s5_1::section(), s5_2::section(), s5_3::section()]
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
