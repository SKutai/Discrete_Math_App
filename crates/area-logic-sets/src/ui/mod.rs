//! Lab views of this area (Leptos).

use leptos::prelude::*;

mod s1_5_equivalence_family;
mod s1_5_negation_contrapositive;
mod s1_5_truth_table;
mod s1_6_defeat;
mod s1_6_sqrt2;
mod s2_1_power_tree;
mod s2_1_set_builder;
mod s2_2_cartesian_family;
mod s2_2_claim_refuter;
mod s2_2_venn_membership;
mod widgets;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s1_5::LAB_TRUTH_TABLE => {
            Some(view! { <s1_5_truth_table::TruthTableWorkbench /> }.into_any())
        }
        crate::content::s1_5::LAB_EQUIV => {
            Some(view! { <s1_5_equivalence_family::EquivalenceFamilyLab /> }.into_any())
        }
        crate::content::s1_5::LAB_NEGATION => {
            Some(view! { <s1_5_negation_contrapositive::NegationContrapositiveLab /> }.into_any())
        }
        crate::content::s1_6::LAB_SQRT2 => Some(view! { <s1_6_sqrt2::Sqrt2NearMiss /> }.into_any()),
        crate::content::s1_6::LAB_DEFEAT => {
            Some(view! { <s1_6_defeat::DefeatTheCandidate /> }.into_any())
        }
        crate::content::s2_1::LAB_SET_BUILDER => {
            Some(view! { <s2_1_set_builder::SetBuilderPlayground /> }.into_any())
        }
        crate::content::s2_1::LAB_POWER_TREE => {
            Some(view! { <s2_1_power_tree::PowerSetDecisionTree /> }.into_any())
        }
        crate::content::s2_2::LAB_VENN => {
            Some(view! { <s2_2_venn_membership::VennMembershipChecker /> }.into_any())
        }
        crate::content::s2_2::LAB_CARTESIAN => {
            Some(view! { <s2_2_cartesian_family::CartesianFamilyExplorer /> }.into_any())
        }
        crate::content::s2_2::LAB_REFUTER => {
            Some(view! { <s2_2_claim_refuter::ClaimRefuter /> }.into_any())
        }
        _ => None,
    }
}
