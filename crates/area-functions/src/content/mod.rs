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

/// Every order of the proof steps that the `after` edges allow (test helper). Each one is
/// accepted by `Puzzle::check`, so a puzzle's proof must read correctly in all of them.
#[cfg(test)]
pub(crate) fn accepted_orders(p: &dm_kit::Puzzle) -> Vec<Vec<&'static str>> {
    fn go(p: &dm_kit::Puzzle, cur: &mut Vec<&'static str>, out: &mut Vec<Vec<&'static str>>) {
        if cur.len() == p.steps.len() {
            out.push(cur.clone());
            return;
        }
        for s in &p.steps {
            if !cur.contains(&s.id) && s.after.iter().all(|a| cur.contains(a)) {
                cur.push(s.id);
                go(p, cur, out);
                cur.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(p, &mut Vec::new(), &mut out);
    for o in &out {
        assert!(p.check(o).solved, "{}: order {:?} rejected", p.id, o);
    }
    out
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
