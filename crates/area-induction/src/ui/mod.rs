//! Lab views of this area (Leptos).

use leptos::prelude::*;

mod stepper;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s4_1::LAB_STEPPER => {
            Some(view! { <stepper::InductionStepper /> }.into_any())
        }
        _ => None,
    }
}
