//! Lab views of Notes §1.1-1.4 (Leptos).

use leptos::prelude::*;

mod division;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s1_3::LAB_DIVISION => {
            Some(view! { <division::DivisionExplorer /> }.into_any())
        }
        _ => None,
    }
}
