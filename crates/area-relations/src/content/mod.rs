//! Sections of Notes Chapter 3 (§3.1-3.3) as dm-kit data.

use dm_kit::SectionBundle;

pub mod s3_1;
pub mod s3_2;
pub mod s3_3;

/// Every section of this area, in notes order.
pub fn sections() -> Vec<SectionBundle> {
    vec![s3_1::section(), s3_2::section(), s3_3::section()]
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
