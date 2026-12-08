//! Lab views of this area (Leptos).

use leptos::prelude::*;

mod arrow_lab;
mod cantor_lab;
mod compose_lab;
mod diagonal_lab;
mod hotel_lab;
mod preimage_lab;
mod zigzag_lab;

/// The view of the lab with this id, or `None` if this area has no such lab.
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s5_1::LAB_ARROW => Some(view! { <arrow_lab::ArrowLab /> }.into_any()),
        crate::content::s5_2::LAB_COMPOSE => Some(view! { <compose_lab::ComposeLab /> }.into_any()),
        crate::content::s5_2::LAB_PREIMAGE => {
            Some(view! { <preimage_lab::PreimageLab /> }.into_any())
        }
        crate::content::s5_3::LAB_DIAGONAL => {
            Some(view! { <diagonal_lab::DiagonalLab /> }.into_any())
        }
        crate::content::s5_3::LAB_ZIGZAG => Some(view! { <zigzag_lab::ZigzagLab /> }.into_any()),
        crate::content::s5_3::LAB_HOTEL => Some(view! { <hotel_lab::HotelLab /> }.into_any()),
        crate::content::s5_3::LAB_CANTOR => Some(view! { <cantor_lab::CantorLab /> }.into_any()),
        _ => None,
    }
}
