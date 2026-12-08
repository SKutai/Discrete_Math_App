//! Lab views of this area (Leptos).

use leptos::prelude::*;

mod division;
mod factor_tree;
mod least;
mod recur;
mod stamps;
mod stepper;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s4_1::LAB_STEPPER => {
            Some(view! { <stepper::InductionStepper /> }.into_any())
        }
        crate::content::s4_1::LAB_LEAST_ELEMENT => {
            Some(view! { <least::LeastElementFinder /> }.into_any())
        }
        crate::content::s4_1_1::LAB_DIVISION => {
            Some(view! { <division::DivisionByWellOrdering /> }.into_any())
        }
        crate::content::s4_2::LAB_STAMPS => Some(view! { <stamps::StampLab /> }.into_any()),
        crate::content::s4_2::LAB_FACTOR_TREE => {
            Some(view! { <factor_tree::FactorTreeLab /> }.into_any())
        }
        crate::content::s4_2::LAB_RECURRENCE => {
            Some(view! { <recur::RecurrenceClosedForm /> }.into_any())
        }
        _ => None,
    }
}
