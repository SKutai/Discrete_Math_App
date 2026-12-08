//! Pure helpers of the shell (no DOM, no signals): grouping sections into
//! chapters, choosing the "Continue" section, arrow-key navigation.

use dm_kit::SectionBundle;

/// One chapter of the notes with its sections in notes order.
#[derive(Debug)]
pub struct Chapter<'a> {
    pub num: u8,
    pub title: &'static str,
    pub sections: Vec<&'a SectionBundle>,
}

/// Groups consecutive sections with the same chapter number into chapters.
/// The developer-only kit gallery section is skipped. The input is expected
/// in notes order (as `registry::sections()` is).
pub fn chapters_of<'a>(sections: impl IntoIterator<Item = &'a SectionBundle>) -> Vec<Chapter<'a>> {
    let mut chapters: Vec<Chapter<'a>> = Vec::new();
    for s in sections
        .into_iter()
        .filter(|s| s.id != dm_ui_kit::gallery::KIT_SECTION)
    {
        match chapters.last_mut() {
            Some(c) if c.num == s.chapter => c.sections.push(s),
            _ => chapters.push(Chapter {
                num: s.chapter,
                title: s.chapter_title,
                sections: vec![s],
            }),
        }
    }
    chapters
}

/// The section the "Continue" link points to: the first id (in the given
/// notes order) that is not visited yet, or the very first id when all are
/// visited. `None` only for an empty list.
pub fn continue_section<'a>(
    ids: impl IntoIterator<Item = &'a str>,
    visited: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    let mut first = None;
    for id in ids {
        if first.is_none() {
            first = Some(id);
        }
        if !visited(id) {
            return Some(id);
        }
    }
    first
}

/// Arrow-key navigation inside a row of `len` links: the index to focus after
/// `key` is pressed on link `idx`, or `None` when the key is not handled (or
/// `idx` is out of range). Left/Right wrap around; Home/End jump to the ends.
pub fn roving_next(idx: usize, len: usize, key: &str) -> Option<usize> {
    if idx >= len {
        return None;
    }
    match key {
        "ArrowRight" => Some((idx + 1) % len),
        "ArrowLeft" => Some((idx + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn sec(id: &'static str, chapter: u8, chapter_title: &'static str) -> SectionBundle {
        SectionBundle {
            id,
            chapter,
            chapter_title,
            title: "T",
            pages: (1, 2),
            lesson: vec![],
            labs: vec![],
            puzzles: vec![],
            practice: vec![],
        }
    }

    #[test]
    fn chapters_group_consecutive_sections_and_skip_kit() {
        let v = vec![
            sec("1.1", 1, "A"),
            sec("1.2", 1, "A"),
            sec("2.1", 2, "B"),
            sec(dm_ui_kit::gallery::KIT_SECTION, 99, "Kit"),
        ];
        let cs = chapters_of(&v);
        assert_eq!(cs.len(), 2);
        assert_eq!((cs[0].num, cs[0].title, cs[0].sections.len()), (1, "A", 2));
        assert_eq!(cs[1].sections[0].id, "2.1");
        assert!(chapters_of(&[]).is_empty());
        assert!(chapters_of(&v[3..]).is_empty());
    }

    #[test]
    fn chapters_of_the_real_registry_are_the_five_chapters() {
        let cs = chapters_of(crate::registry::sections());
        assert_eq!(
            cs.iter().map(|c| c.num).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5]
        );
        let total: usize = cs.iter().map(|c| c.sections.len()).sum();
        assert_eq!(total, crate::registry::sections().len() - 1); // minus the kit
        for c in &cs {
            assert!(c.sections.iter().all(|s| s.chapter == c.num));
        }
    }

    #[test]
    fn continue_is_first_unvisited_else_first() {
        let ids = ["1.1", "1.2", "1.3", "2.1"];
        let none: HashSet<&str> = HashSet::new();
        assert_eq!(continue_section(ids, |s| none.contains(s)), Some("1.1"));
        let some: HashSet<&str> = ["1.1", "1.2"].into();
        assert_eq!(continue_section(ids, |s| some.contains(s)), Some("1.3"));
        // a gap: later visits do not matter, the first hole wins
        let gap: HashSet<&str> = ["1.1", "1.3", "2.1"].into();
        assert_eq!(continue_section(ids, |s| gap.contains(s)), Some("1.2"));
        let all: HashSet<&str> = ids.into();
        assert_eq!(continue_section(ids, |s| all.contains(s)), Some("1.1"));
        assert_eq!(continue_section([], |_| false), None);
        assert_eq!(continue_section(["7.7"], |_| true), Some("7.7"));
    }

    #[test]
    fn continue_agrees_with_brute_force() {
        let ids = ["a", "b", "c", "d"];
        for mask in 0u32..16 {
            let visited = |s: &str| mask & (1 << ids.iter().position(|x| *x == s).unwrap()) != 0;
            let expect = ids.iter().copied().find(|s| !visited(s)).or(Some("a"));
            assert_eq!(continue_section(ids, visited), expect, "mask {mask}");
        }
    }

    #[test]
    fn roving_wraps_and_ignores_other_keys() {
        assert_eq!(roving_next(0, 4, "ArrowRight"), Some(1));
        assert_eq!(roving_next(3, 4, "ArrowRight"), Some(0));
        assert_eq!(roving_next(0, 4, "ArrowLeft"), Some(3));
        assert_eq!(roving_next(2, 4, "ArrowLeft"), Some(1));
        assert_eq!(roving_next(2, 4, "Home"), Some(0));
        assert_eq!(roving_next(1, 4, "End"), Some(3));
        assert_eq!(roving_next(1, 4, "ArrowDown"), None);
        assert_eq!(roving_next(1, 4, "a"), None);
        assert_eq!(roving_next(0, 0, "ArrowRight"), None);
        assert_eq!(roving_next(4, 4, "ArrowRight"), None);
        assert_eq!(roving_next(0, 1, "ArrowRight"), Some(0));
        assert_eq!(roving_next(0, 1, "ArrowLeft"), Some(0));
    }
}
