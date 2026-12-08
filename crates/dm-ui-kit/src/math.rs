//! Math (one formula) and rich text (prose with `$...$` math).

use dm_kit::richtext::{parse, Segment};
use leptos::prelude::*;

use crate::katex;

/// One formula. `data-tex` keeps the source for tests.
#[component]
pub fn Math(
    /// TeX source without delimiters.
    #[prop(into)]
    tex: String,
    /// Display (block) math instead of inline math.
    #[prop(optional)]
    display: bool,
) -> impl IntoView {
    match katex::render(&tex, display) {
        Ok(html) if display => {
            view! { <div class="math math-display" data-tex=tex inner_html=html></div> }.into_any()
        }
        Ok(html) => {
            view! { <span class="math math-inline" data-tex=tex inner_html=html></span> }.into_any()
        }
        // KaTeX missing: show the source so the page stays readable.
        Err(err) => view! { <code class="math math-error" title=err>{tex}</code> }.into_any(),
    }
}

/// Prose + math from any string. Prose becomes text nodes (no HTML escaping needed).
pub fn rich_text(text: &str) -> AnyView {
    parse(text)
        .into_iter()
        .map(|segment| match segment {
            Segment::Text(prose) => prose.into_any(),
            Segment::InlineMath(tex) => view! { <Math tex=tex /> }.into_any(),
            Segment::DisplayMath(tex) => view! { <Math tex=tex display=true /> }.into_any(),
        })
        .collect_view()
        .into_any()
}

/// Rich text in a `span` (inline) or `div` (`block`). A `div` is needed when
/// the text may contain display math.
#[component]
pub fn RichText(#[prop(into)] text: String, #[prop(optional)] block: bool) -> impl IntoView {
    if block {
        view! { <div class="rich-text">{rich_text(&text)}</div> }.into_any()
    } else {
        view! { <span class="rich-text">{rich_text(&text)}</span> }.into_any()
    }
}
