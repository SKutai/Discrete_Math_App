//! Lab views of Notes §1.1-1.4 (Leptos).
//!
//! `lab_view` dispatches by lab id and only for labs whose `READY` flag (in
//! `content/labs/<lab>.rs`) is true. Each lab file exposes `pub fn view() ->
//! AnyView`. This file never changes when a lab is built.

use leptos::prelude::*;

use crate::content::labs;

mod abs_triangle;
mod bezout;
mod cx_hunter;
mod def_checker;
mod div_explorer;
mod div_grid;
mod witness_calc;
mod witness_check;

/// The view of the lab with this id, or `None` if this area has no such lab
/// or it is not ready.
pub fn lab_view(id: &str) -> Option<AnyView> {
    if !labs::is_ready(id) {
        return None;
    }
    match id {
        labs::div_explorer::ID => Some(div_explorer::view()),
        labs::bezout::ID => Some(bezout::view()),
        labs::def_checker::ID => Some(def_checker::view()),
        labs::div_grid::ID => Some(div_grid::view()),
        labs::abs_triangle::ID => Some(abs_triangle::view()),
        labs::witness_calc::ID => Some(witness_calc::view()),
        labs::cx_hunter::ID => Some(cx_hunter::view()),
        labs::witness_check::ID => Some(witness_check::view()),
        _ => None,
    }
}
