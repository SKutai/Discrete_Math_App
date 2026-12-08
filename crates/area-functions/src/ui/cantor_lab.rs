//! Lab `fn-cantor` (Notes §5.3, Thm 5.3.0.11, p. 121): for A = {1,2,3} choose each f(a) with
//! checkboxes, build B = {x in A : x not in f(x)} and see why no f(a) equals B.
//! The mathematics is in `crate::engine::cantor`; this file only formats and draws.

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::content::s5_3::{section, LAB_CANTOR};
use crate::engine::cantor::{diagonal_set, explain};

/// Size of A.
const N: usize = 3;

/// "{1, 3}" for a bit mask over A = {1..N} (bits >= N ignored); "∅" when empty.
fn set_text(mask: u8) -> String {
    let items: Vec<String> = (0..N)
        .filter(|&i| mask >> i & 1 == 1)
        .map(|i| (i + 1).to_string())
        .collect();
    if items.is_empty() {
        "∅".to_string()
    } else {
        format!("{{{}}}", items.join(", "))
    }
}

/// The headline for the chosen f.
fn headline(f: &[u8]) -> String {
    match diagonal_set(f) {
        Some(b) => format!("B = {} is not hit by f.", set_text(b)),
        None => "This lab handles at most 4 elements.".to_string(),
    }
}

/// One reason line per a.
fn reasons(f: &[u8]) -> Vec<String> {
    explain(f)
        .into_iter()
        .map(|(a, inside, _)| {
            let n = a + 1;
            if inside {
                format!("{n} ∈ f({n}) but {n} ∉ B, so f({n}) ≠ B.")
            } else {
                format!("{n} ∉ f({n}) but {n} ∈ B, so f({n}) ≠ B.")
            }
        })
        .collect()
}

#[component]
pub fn CantorLab() -> impl IntoView {
    // f(1) = {1, 2}, f(2) = {3}, f(3) = {1, 2, 3}: B = {2}.
    let f = RwSignal::new(vec![0b011u8, 0b100, 0b111]);

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_CANTOR)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_CANTOR,
            title: "Cantor's theorem by hand",
            description: "",
        });

    let rows = (0..N)
        .map(|a| {
            let boxes = (0..N)
                .map(|x| {
                    let label = format!("{} ∈ f({})", x + 1, a + 1);
                    view! {
                        <label style="margin-right:12px">
                            <input type="checkbox"
                                data-testid=format!("cantor-c-{}-{}", a + 1, x + 1)
                                aria-label=label.clone()
                                prop:checked=move || f.get().get(a).map_or(false, |v| v >> x & 1 == 1)
                                on:change=move |_| f.update(|v| {
                                    if let Some(m) = v.get_mut(a) { *m ^= 1 << x; }
                                }) />
                            " " {(x + 1).to_string()}
                        </label>
                    }
                })
                .collect_view();
            view! {
                <div class="controls" role="group" aria-label=format!("Choose f({})", a + 1)>
                    <span>{format!("f({}) contains:", a + 1)}</span>
                    {boxes}
                    <span data-testid=format!("cantor-f-{}", a + 1)>
                        {move || format!("f({}) = {}", a + 1, set_text(f.get().get(a).copied().unwrap_or(0)))}
                    </span>
                </div>
            }
        })
        .collect_view();

    view! {
        <LabFrame info=info>
            <p class="lab-note">"A = {1, 2, 3}. Tick the elements of each f(a); use Tab to move and Space to tick."</p>
            {rows}
            <p class="verdict" id="cantor-result" data-testid="cantor-result" role="status" aria-live="polite">
                {move || headline(&f.get())}
            </p>
            <ul data-testid="cantor-reasons">
                {move || reasons(&f.get()).into_iter().map(|r| view! { <li>{r}</li> }).collect_view()}
            </ul>
            <WhyPanel>
                <dm_ui_kit::RichText text="$B$ collects the elements that are not in their own image. So $B$ and $f(a)$ disagree about the element $a$ itself, for every $a$, and $B$ is not a value of $f$. This is the argument of Theorem 5.3.0.11 run on a three-element set." />
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_headline_and_reasons() {
        let f = [0b011u8, 0b100, 0b111];
        assert_eq!(headline(&f), "B = {2} is not hit by f.");
        let r = reasons(&f);
        assert_eq!(r[0], "1 ∈ f(1) but 1 ∉ B, so f(1) ≠ B.");
        assert_eq!(r[1], "2 ∉ f(2) but 2 ∈ B, so f(2) ≠ B.");
        assert_eq!(r.len(), 3);
    }

    #[test]
    fn edge_cases_never_panic() {
        assert_eq!(headline(&[0, 0, 0]), "B = {1, 2, 3} is not hit by f.");
        assert_eq!(headline(&[7, 7, 7]), "B = ∅ is not hit by f.");
        assert_eq!(headline(&[]), "B = ∅ is not hit by f.");
        assert!(reasons(&[255, 255, 255]).len() == 3);
        assert_eq!(headline(&[0; 5]), "This lab handles at most 4 elements.");
    }
}
