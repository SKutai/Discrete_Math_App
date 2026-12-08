//! Descriptors of the labs of Notes §1.1-1.4.
//!
//! One file per lab with its id, section, `READY` flag and [`LabInfo`]. A lab
//! with `READY = false` is invisible: [`ready_for`] leaves it out of its
//! section, [`embed`] adds nothing to a lesson, and `ui::lab_view` returns
//! `None`. The lab's task fills its own files and flips its own flag; this
//! file never changes.

use dm_kit::{Block, LabInfo};

pub mod abs_triangle;
pub mod bezout;
pub mod cx_hunter;
pub mod def_checker;
pub mod div_explorer;
pub mod div_grid;
pub mod witness_calc;
pub mod witness_check;

/// One lab: section, ready flag and description.
#[derive(Debug, Clone, Copy)]
pub struct Lab {
    pub section: &'static str,
    pub ready: bool,
    pub info: fn() -> LabInfo,
}

/// All labs of the area, ready or not.
pub fn all() -> Vec<Lab> {
    macro_rules! lab {
        ($m:ident) => {
            Lab {
                section: $m::SECTION,
                ready: $m::READY,
                info: $m::info,
            }
        };
    }
    vec![
        lab!(div_explorer),
        lab!(bezout),
        lab!(def_checker),
        lab!(div_grid),
        lab!(abs_triangle),
        lab!(witness_calc),
        lab!(cx_hunter),
        lab!(witness_check),
    ]
}

/// The ready labs of a section (what `SectionBundle::labs` holds).
pub fn ready_for(section: &str) -> Vec<LabInfo> {
    all()
        .into_iter()
        .filter(|l| l.ready && l.section == section)
        .map(|l| (l.info)())
        .collect()
}

/// Whether the lab with this id exists and is ready.
pub fn is_ready(id: &str) -> bool {
    all().into_iter().any(|l| l.ready && (l.info)().id == id)
}

/// `[Block::lab(id)]` when the lab is ready, else no blocks. Use it in a
/// lesson: `blocks.extend(labs::embed(labs::cx_hunter::ID))`.
pub fn embed(id: &'static str) -> Vec<Block> {
    if is_ready(id) {
        vec![Block::lab(id)]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn ids_are_unique_kebab_and_sections_known() {
        let labs = all();
        assert_eq!(labs.len(), 8);
        let ids: BTreeSet<_> = labs.iter().map(|l| (l.info)().id).collect();
        assert_eq!(ids.len(), labs.len());
        for l in &labs {
            let id = (l.info)().id;
            assert!(
                id.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{id}"
            );
            assert!(["1.1", "1.2", "1.3", "1.4"].contains(&l.section), "{id}");
        }
    }

    #[test]
    fn embed_follows_the_flag() {
        assert_eq!(embed(div_explorer::ID).len(), 1);
        assert!(embed("no-such-lab").is_empty());
    }
}
