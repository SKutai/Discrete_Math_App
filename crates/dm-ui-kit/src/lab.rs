//! The frame every lab uses: title, description, body, and a "why" panel.

use dm_kit::LabInfo;
use leptos::prelude::*;

use crate::math::rich_text;

/// Wraps a lab body. Put the inputs and outputs in `children`, and a
/// [`WhyPanel`] explaining the result (witness or counterexample) inside it.
#[component]
pub fn LabFrame(info: LabInfo, children: Children) -> impl IntoView {
    view! {
        <section class="lab" data-lab=info.id>
            <h3 class="lab-title">{info.title}</h3>
            <p class="lab-description">{rich_text(info.description)}</p>
            <div class="lab-body">{children()}</div>
        </section>
    }
}

/// The "why" panel of a lab: shows the reason behind the current result.
#[component]
pub fn WhyPanel(children: Children) -> impl IntoView {
    view! {
        <aside class="why" aria-label="Why">
            <h4>"Why?"</h4>
            {children()}
        </aside>
    }
}
