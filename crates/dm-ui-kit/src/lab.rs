//! The frame every lab uses: title, description, body, and a "why" panel.

use dm_kit::LabInfo;
use leptos::prelude::*;

use crate::math::rich_text;

/// Wraps a lab body. Put the inputs and outputs in `children`, and a
/// [`WhyPanel`] explaining the result (witness or counterexample) inside it.
///
/// Optional props: `id` becomes the section's `id` attribute; `testid` becomes its
/// `data-testid` (default `lab-<info.id>`, see [`lab_testid`]).
#[component]
pub fn LabFrame(
    info: LabInfo,
    children: Children,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] testid: Option<String>,
) -> impl IntoView {
    let testid = testid.unwrap_or_else(|| lab_testid(info.id));
    view! {
        <section class="lab" data-lab=info.id id=id data-testid=testid>
            <h3 class="lab-title">{info.title}</h3>
            <p class="lab-description">{rich_text(info.description)}</p>
            <div class="lab-body">{children()}</div>
        </section>
    }
}

/// The default `data-testid` of a [`LabFrame`] whose lab id is `lab_id`: `lab-<lab_id>`.
pub fn lab_testid(lab_id: &str) -> String {
    format!("lab-{lab_id}")
}

/// A one-line live result ("the verdict"): `<p class="verdict" role="status" aria-live="polite">`.
/// `testid` sets `data-testid`; `class` adds extra classes after `verdict`.
#[component]
pub fn VerdictLine(
    children: ChildrenFn,
    #[prop(optional, into)] testid: Option<String>,
    #[prop(optional, into)] class: Option<String>,
) -> impl IntoView {
    let classes = verdict_class(class.as_deref());
    view! {
        <p class=classes role="status" aria-live="polite" data-testid=testid>
            {children()}
        </p>
    }
}

fn verdict_class(extra: Option<&str>) -> String {
    match extra.map(str::trim).filter(|c| !c.is_empty()) {
        Some(c) => format!("verdict {c}"),
        None => "verdict".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_testid() {
        assert_eq!(lab_testid("division-explorer"), "lab-division-explorer");
    }

    #[test]
    fn verdict_classes() {
        assert_eq!(verdict_class(None), "verdict");
        assert_eq!(verdict_class(Some("")), "verdict");
        assert_eq!(verdict_class(Some("  ")), "verdict");
        assert_eq!(verdict_class(Some("ok big")), "verdict ok big");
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
