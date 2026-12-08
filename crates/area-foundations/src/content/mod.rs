//! Sections of Notes Chapter 1 (§1.1-1.4) as dm-kit data.
//!
//! Every section has its own directory with `ready.rs`; a section whose flag
//! is `false` is not part of [`sections`] (no routes, no sidebar entry).
//! Labs are described in `labs/`, each with its own ready flag.

use dm_kit::SectionBundle;

pub mod labs;
pub mod s1_1;
pub mod s1_2;
pub mod s1_3;
pub mod s1_4;

/// Every ready section of this area, in notes order.
pub fn sections() -> Vec<SectionBundle> {
    let mut v = Vec::new();
    if s1_1::READY {
        v.push(s1_1::section());
    }
    if s1_2::READY {
        v.push(s1_2::section());
    }
    if s1_3::READY {
        v.push(s1_3::section());
    }
    if s1_4::READY {
        v.push(s1_4::section());
    }
    v
}

/// All four sections, ready or not (for tests).
#[cfg(test)]
fn all_sections() -> Vec<SectionBundle> {
    vec![
        s1_1::section(),
        s1_2::section(),
        s1_3::section(),
        s1_4::section(),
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

    /// A section under construction must already be consistent, so that
    /// flipping its ready flag is the only change needed.
    #[test]
    fn unfinished_sections_are_consistent_too() {
        for s in super::all_sections() {
            assert!(s.problems().is_empty(), "{:?}", s.problems());
        }
    }

    #[test]
    fn section_ids_follow_notes_order() {
        let ids: Vec<_> = super::all_sections().iter().map(|s| s.id).collect();
        assert_eq!(ids, ["1.1", "1.2", "1.3", "1.4"]);
    }
}
