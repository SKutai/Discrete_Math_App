//! The registry of every area, without UI (used by the `dm-catalog` tool and
//! its tests). The web shell has its own copy of this list in
//! `crates/dm-web/src/registry.rs` (it needs the areas with feature `ui`).

use dm_kit::{richtext, SectionBundle};

/// Every section of every area, in notes order.
pub fn all_sections() -> Vec<SectionBundle> {
    let mut v = Vec::new();
    v.extend(area_foundations::sections());
    v.extend(area_logic_sets::sections());
    v.extend(area_relations::sections());
    v.extend(area_induction::sections());
    v.extend(area_functions::sections());
    v.push(dm_ui_kit::gallery::gallery_section()); // developer-only kit gallery, id "kit" (sorts last)
    v.sort_by_key(|s| section_key(s.id));
    v
}

/// `"1.10"` sorts after `"1.9"`.
pub fn section_key(id: &str) -> Vec<u32> {
    id.split('.')
        .map(|p| p.parse().unwrap_or(u32::MAX))
        .collect()
}

/// Every hash route: home, then four per section.
pub fn routes(sections: &[SectionBundle]) -> Vec<String> {
    let mut v = vec!["#/".to_string()];
    for s in sections {
        v.extend(s.routes());
    }
    v
}

/// One JSON line per TeX fragment: `{"where": ..., "tex": ..., "display": ...}`.
pub fn tex_lines(sections: &[SectionBundle]) -> Vec<String> {
    let mut out = Vec::new();
    for s in sections {
        for (place, text) in s.texts() {
            for (tex, display) in richtext::math_fragments(&text) {
                out.push(format!(
                    "{{\"where\": {}, \"tex\": {}, \"display\": {}}}",
                    json_string(&place),
                    json_string(&tex),
                    display
                ));
            }
        }
    }
    out
}

/// A JSON string literal.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn registry_invariants_hold() {
        let sections = all_sections();
        let problems = dm_kit::registry::registry_problems(&sections);
        assert!(
            problems.is_empty(),
            "registry problems:\n{}",
            problems.join("\n")
        );
    }

    #[test]
    fn custom_and_token_set_questions_accept_their_samples() {
        for s in all_sections() {
            for g in &s.practice {
                for seed in 0..50 {
                    let q = (g.generate)(seed);
                    let p = dm_kit::registry::typed_question_problems(&q);
                    assert!(p.is_empty(), "§{} {} seed {seed}: {p:?}", s.id, g.id);
                }
            }
        }
    }

    #[test]
    fn section_ids_unique_and_well_formed() {
        let sections = all_sections();
        let ids: BTreeSet<&str> = sections.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), sections.len());
        for s in &sections {
            if s.id != dm_ui_kit::gallery::KIT_SECTION {
                assert!(section_key(s.id).iter().all(|n| *n != u32::MAX), "{}", s.id);
            }
            assert!(s.pages.0 <= s.pages.1, "{}", s.id);
            assert!(!s.lesson.is_empty(), "{}", s.id);
        }
        // The five areas each contribute at least one section.
        for id in ["1.3", "1.5", "3.1", "4.1", "5.1"] {
            assert!(ids.contains(id), "missing section {id}");
        }
    }

    #[test]
    fn routes_and_tex_output() {
        let sections = all_sections();
        let r = routes(&sections);
        assert_eq!(r[0], "#/");
        assert!(r.contains(&"#/s/1.3/labs".to_string()));
        assert_eq!(r.len(), 1 + 4 * sections.len());
        let tex = tex_lines(&sections);
        assert!(!tex.is_empty());
        assert!(tex.iter().all(|l| l.starts_with("{\"where\": ")));
    }

    #[test]
    fn json_escaping() {
        assert_eq!(json_string(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(json_string("x\ny"), r#""x\ny""#);
        assert_eq!(json_string("\u{1}"), r#""\u0001""#);
    }

    #[test]
    fn section_order() {
        assert!(section_key("1.10") > section_key("1.9"));
    }
}
