//! Lab views of this area (Leptos).

use leptos::prelude::*;

mod congruence_explorer;
mod grid;
mod relation_editor;
mod relation_partition;

pub use grid::RelationGrid;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s3_1::LAB_RELATION_EDITOR => {
            Some(view! { <relation_editor::RelationEditor /> }.into_any())
        }
        crate::content::s3_2::LAB_CONGRUENCE_EXPLORER => {
            Some(view! { <congruence_explorer::CongruenceExplorer /> }.into_any())
        }
        crate::content::s3_3::LAB_RELATION_PARTITION => {
            Some(view! { <relation_partition::RelationPartition /> }.into_any())
        }
        _ => None,
    }
}
