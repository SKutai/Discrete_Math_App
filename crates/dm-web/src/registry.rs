//! Every section and every lab view of the app (areas with feature `ui`).
//! Keep the area list in step with `crates/dm-catalog/src/lib.rs`.

use std::sync::OnceLock;

use dm_kit::SectionBundle;
use leptos::prelude::AnyView;

static SECTIONS: OnceLock<Vec<SectionBundle>> = OnceLock::new();

/// All sections in notes order, built once and kept for the whole session.
pub fn sections() -> &'static [SectionBundle] {
    SECTIONS.get_or_init(|| {
        let mut v = Vec::new();
        v.extend(area_foundations::sections());
        v.extend(area_logic_sets::sections());
        v.extend(area_relations::sections());
        v.extend(area_induction::sections());
        v.extend(area_functions::sections());
        v.push(dm_ui_kit::gallery::gallery_section()); // developer-only, hidden from the sidebar
        v.sort_by_key(|s| key(s.id));
        v
    })
}

fn key(id: &str) -> Vec<u32> {
    id.split('.')
        .map(|p| p.parse().unwrap_or(u32::MAX))
        .collect()
}

pub fn section(id: &str) -> Option<&'static SectionBundle> {
    sections().iter().find(|s| s.id == id)
}

/// The view of a lab, asking each area in turn.
pub fn lab_view(id: &str) -> Option<AnyView> {
    area_foundations::lab_view(id)
        .or_else(|| area_logic_sets::lab_view(id))
        .or_else(|| area_relations::lab_view(id))
        .or_else(|| area_induction::lab_view(id))
        .or_else(|| area_functions::lab_view(id))
        .or_else(|| dm_ui_kit::gallery::gallery_lab_view(id))
}
