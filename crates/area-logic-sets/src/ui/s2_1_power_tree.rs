//! Lab "Power-set decision tree" (Notes §2.1, Definition 2.1.0.10 and Proposition 2.1.0.11).
//!
//! Test ids all start with `power-set-decision-tree-`:
//! `input`, `palette-<name>`, `error` (+ `error-mark`) from the roster field; `refused` (a set with more than five
//! elements); `count` (attributes `data-n`, `data-count`); `set`; `tree` (focusable: arrow keys, Home, End move the
//! selected leaf), `leaf-<k>` (attributes `data-code`, `data-subset`, `data-selected`, k = 0.. from the left),
//! `table`, `row-<k>` (same attributes) with the button `pick-<k>` and the typeset `subset-<k>`;
//! `selected` (the decisions for the selected leaf), `why`.

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use super::widgets::{FormulaError, FormulaInput, SymbolKey};
use crate::content::s2_1::LAB_POWER_TREE;
use crate::engine::powertree::{read, InputError, PowerTree, MAX_TREE_BASE};
use crate::engine::roster::SetVal;

const P: &str = "power-set-decision-tree";

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

/// What the text field currently says.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Reading {
    Tree(Box<PowerTree>),
    /// The roster cannot be read; the span marks the place.
    Bad(FormulaError),
    /// Readable, but more than five elements.
    Refused(String),
}

pub(super) fn reading(text: &str) -> Reading {
    match read(text) {
        Ok(t) => Reading::Tree(Box::new(t)),
        Err(InputError::Parse(e)) => Reading::Bad(FormulaError {
            span: e.span.clone(),
            message: e.message,
        }),
        Err(InputError::Tree(e)) => Reading::Refused(e.to_string()),
    }
}

fn sup(n: usize) -> String {
    n.to_string()
        .chars()
        .map(|c| {
            "⁰¹²³⁴⁵⁶⁷⁸⁹"
                .chars()
                .nth(c.to_digit(10).unwrap_or(0) as usize)
                .unwrap_or(c)
        })
        .collect()
}

/// `2 · 2 · 2 = 2³ = 8` in words (plain text).
pub(super) fn count_text(t: &PowerTree) -> String {
    let n = t.n();
    let c = t.count();
    match n {
        0 => "S has no elements, so there are no decisions to make: the tree is a single leaf, and the one subset is ∅. That is 2⁰ = 1 subset.".to_string(),
        1 => format!("S has 1 element, with 2 choices (in or out), so there are 2¹ = {c} subsets."),
        _ => format!(
            "S has {n} elements, each with 2 choices (in or out), so there are {} = 2{} = {c} subsets, one for each leaf.",
            vec!["2"; n].join(" · "),
            sup(n)
        ),
    }
}

/// The decisions on the way to leaf `k`, one sentence per element.
pub(super) fn path_text(t: &PowerTree, k: usize) -> String {
    match t.leaves.get(k) {
        None => String::new(),
        Some(l) if t.n() == 0 => format!(
            "No decisions are needed, so the only leaf is the subset {}.",
            l.subset
        ),
        Some(l) => {
            let steps: Vec<String> = t
                .path(k)
                .into_iter()
                .map(|(e, f)| format!("{e}: {}", if f { "in" } else { "out" }))
                .collect();
            format!("{} ⟹ {}", steps.join("; "), l.subset)
        }
    }
}

/// Short label for a level of the tree.
fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut o: String = s.chars().take(max - 1).collect();
        o.push('…');
        o
    }
}

fn has_set_element(t: &PowerTree) -> bool {
    t.elements.iter().any(|e| matches!(e, SetVal::Set(_)))
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

const DX: f64 = 46.0;
const DY: f64 = 64.0;
const GUTTER: f64 = 110.0;
const TOP: f64 = 28.0;

fn node_x(n: usize, k: usize, i: usize) -> f64 {
    let leaves = (1usize << n) as f64;
    let span = leaves * DX / (1usize << k) as f64;
    GUTTER + (i as f64 + 0.5) * span
}

fn node_y(k: usize) -> f64 {
    TOP + k as f64 * DY
}

fn symbols() -> Vec<SymbolKey> {
    vec![
        SymbolKey {
            insert: "{",
            label: "{",
            name: "open",
        },
        SymbolKey {
            insert: "}",
            label: "}",
            name: "close",
        },
        SymbolKey {
            insert: "∅",
            label: "∅",
            name: "empty",
        },
        SymbolKey {
            insert: ", ",
            label: ",",
            name: "comma",
        },
    ]
}

fn tree_svg(t: &PowerTree, sel: RwSignal<usize>) -> impl IntoView {
    let n = t.n();
    let leaves = t.count();
    let width = GUTTER + leaves as f64 * DX + 10.0;
    let height = TOP + n as f64 * DY + 62.0;
    let mut edges = Vec::new();
    for k in 0..n {
        for i in 0..(1usize << k) {
            for (b, label) in [(0usize, "in"), (1usize, "out")] {
                let c = 2 * i + b;
                let (x1, y1) = (node_x(n, k, i), node_y(k));
                let (x2, y2) = (node_x(n, k + 1, c), node_y(k + 1));
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let on = move || sel.get() >> (n - k - 1) == c;
                edges.push(view! {
                    <g>
                        <line x1=x1 y1=y1 x2=x2 y2=y2
                            stroke=move || if on() { "var(--accent)" } else { "var(--line)" }
                            stroke-width=move || if on() { "2.5" } else { "1.2" } />
                        <text x=mx + if b == 0 { -8.0 } else { 8.0 } y=my text-anchor=if b == 0 { "end" } else { "start" }
                            font-size="10" fill="var(--muted)">{label}</text>
                    </g>
                });
            }
        }
    }
    let mut nodes = Vec::new();
    for k in 0..n {
        for i in 0..(1usize << k) {
            let on = move || sel.get() >> (n - k) == i;
            nodes.push(view! {
                <circle cx=node_x(n, k, i) cy=node_y(k) r="6"
                    fill=move || if on() { "var(--accent)" } else { "var(--panel)" }
                    stroke="var(--line)" />
            });
        }
    }
    let gutter: Vec<_> = t
        .elements
        .iter()
        .enumerate()
        .map(|(k, e)| {
            let full = e.to_text();
            view! {
                <text x="6" y=node_y(k) + 4.0 font-size="13" font-weight="600" fill="var(--ink)">
                    <title>{format!("Level {}: is {} in the subset?", k + 1, full)}</title>
                    {short(&full, 11)}
                </text>
            }
        })
        .collect();
    let leaf_y = node_y(n);
    let leaf_views: Vec<_> = t
        .leaves
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let x = node_x(n, n, k);
            let code = l.code();
            let sub_text = l.subset.to_text();
            let show_sub = n <= 3;
            let on = move || sel.get() == k;
            view! {
                <g
                    role="button"
                    style="cursor:pointer"
                    data-testid=format!("{P}-leaf-{k}")
                    data-code=code.clone()
                    data-subset=sub_text.clone()
                    data-selected=move || on().to_string()
                    aria-label=format!("Leaf {}: subset {}", k + 1, sub_text.clone())
                    on:click=move |_| sel.set(k)
                >
                    <rect x=x - DX / 2.0 y=leaf_y - 16.0 width=DX height="64" fill="transparent" />
                    <circle cx=x cy=leaf_y r="12"
                        fill=move || if on() { "var(--accent)" } else { "var(--accent-soft)" }
                        stroke="var(--accent)" />
                    <text x=x y=leaf_y + 4.0 text-anchor="middle" font-size="10"
                        fill=move || if on() { "#fff" } else { "var(--accent)" }>{k + 1}</text>
                    <text x=x y=leaf_y + 30.0 text-anchor="middle" font-size="11" fill="var(--muted)">{code.clone()}</text>
                    {show_sub.then(|| view! {
                        <text x=x y=leaf_y + 46.0 text-anchor="middle" font-size="11" fill="var(--ink)">{short(&sub_text, 6)}</text>
                    })}
                </g>
            }
        })
        .collect();
    view! {
        <div style="overflow-x:auto">
            <svg viewBox=format!("0 0 {width} {height}") width=width height=height
                style="max-width:none;display:block" role="img"
                aria-label=format!("Decision tree with {leaves} leaves")>
                {edges}
                {nodes}
                {gutter}
                {leaf_views}
            </svg>
        </div>
    }
}

fn table_view(t: &PowerTree, sel: RwSignal<usize>) -> impl IntoView {
    let head: Vec<_> = t
        .elements
        .iter()
        .map(|e| view! { <th scope="col" style="text-align:center;padding:3px 12px">{short(&e.to_text(), 12)}</th> })
        .collect();
    let rows: Vec<_> = t
        .leaves
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let on = move || sel.get() == k;
            let cells: Vec<_> = l
                .flags
                .iter()
                .map(|&f| view! { <td style="text-align:center;padding:3px 12px">{if f { "in" } else { "out" }}</td> })
                .collect();
            let code = l.code();
            let sub_text = l.subset.to_text();
            view! {
                <tr
                    data-testid=format!("{P}-row-{k}")
                    data-code=code
                    data-subset=sub_text.clone()
                    data-selected=move || on().to_string()
                    style=move || if on() { "background:var(--accent-soft)" } else { "" }
                >
                    <td>
                        <button type="button" style="cursor:pointer;min-width:2.2rem"
                            data-testid=format!("{P}-pick-{k}")
                            aria-label=format!("Select leaf {}: {}", k + 1, sub_text)
                            aria-pressed=move || on().to_string()
                            on:click=move |_| sel.set(k)>{k + 1}</button>
                    </td>
                    {cells}
                    <td style="padding:3px 12px" data-testid=format!("{P}-subset-{k}")><Math tex=l.subset.to_tex() /></td>
                </tr>
            }
        })
        .collect();
    view! {
        <div style="overflow-x:auto">
            <table data-testid=format!("{P}-table") style="border-collapse:collapse">
                <thead><tr><th scope="col">"Leaf"</th>{head}<th scope="col">"Subset"</th></tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}

#[component]
pub fn PowerSetDecisionTree() -> impl IntoView {
    let text = RwSignal::new(String::from("{a, b, c}"));
    let reading_m = Memo::new(move |_| reading(&text.get()));
    let sel = RwSignal::new(0usize);
    let info = crate::content::s2_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_POWER_TREE)
        .expect("power-set tree lab is registered");

    let error = Signal::derive(move || match reading_m.get() {
        Reading::Bad(e) => Some(e),
        _ => None,
    });

    // Keep the selection inside the current tree.
    Effect::new(move |_| {
        if let Reading::Tree(t) = reading_m.get() {
            if sel.get_untracked() >= t.count() {
                sel.set(0);
            }
        }
    });

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let Reading::Tree(t) = reading_m.get_untracked() else {
            return;
        };
        let last = t.count().saturating_sub(1);
        let cur = sel.get_untracked().min(last);
        let next = match ev.key().as_str() {
            "ArrowRight" | "ArrowDown" => Some((cur + 1).min(last)),
            "ArrowLeft" | "ArrowUp" => Some(cur.saturating_sub(1)),
            "Home" => Some(0),
            "End" => Some(last),
            _ => None,
        };
        if let Some(k) = next {
            ev.prevent_default();
            sel.set(k);
        }
    };

    let results = move || match reading_m.get() {
        Reading::Bad(_) => ().into_any(),
        Reading::Refused(msg) => view! {
            <p class="lab-error" role="status" data-testid=format!("{P}-refused")>{msg}</p>
        }
        .into_any(),
        Reading::Tree(t) => {
            let n = t.n();
            let c = t.count();
            let pick = move || sel.get().min(c - 1);
            let t2 = (*t).clone();
            let t3 = (*t).clone();
            let t4 = (*t).clone();
            let nested = has_set_element(&t);
            view! {
                <div class="lab-results">
                    <p data-testid=format!("{P}-set")>
                        <Math tex=format!(r"S = {}", t.set.to_tex()) />
                    </p>
                    <p role="status" data-testid=format!("{P}-count") data-n=n.to_string() data-count=c.to_string()>
                        <strong><Math tex=format!(r"|\mathcal{{P}}(S)| = 2^{{{n}}} = {c}") />". "</strong>
                        {count_text(&t)}
                    </p>
                    <p class="lab-note">"Each level of the tree decides one element of S (left branch: in, right branch: out). Click a leaf, or focus the tree and use the arrow keys, to follow one path."</p>
                    <div tabindex="0" role="group" aria-label="Decision tree; arrow keys move between leaves"
                        data-testid=format!("{P}-tree") on:keydown=on_key>
                        {tree_svg(&t2, sel)}
                    </div>
                    <p role="status" data-testid=format!("{P}-selected")>
                        <strong>{move || format!("Leaf {} of {c}: ", pick() + 1)}</strong>
                        {let t = t3.clone(); move || path_text(&t, pick())}
                    </p>
                    <h4>"All the subsets"</h4>
                    {table_view(&t4, sel)}
                    <div data-testid=format!("{P}-why")>
                        <WhyPanel>
                            <p>"A subset of S is settled by answering, for each element of S, “in or out?” (Notes §2.1, Proposition 2.1.0.11). The answers for different elements do not affect each other, so each level of the tree doubles the number of branches; after n levels there are 2" <sup>"n"</sup> " leaves. Different leaves give different subsets, and every subset of S is reached by exactly one path, so the leaves are exactly the elements of 𝒫(S)."</p>
                            <p>"The leftmost leaf says “in” every time, so it is S itself; the rightmost says “out” every time, so it is ∅. Both are subsets of S, which is why they are counted."</p>
                            {nested.then(|| view! {
                                <p>"An element that is itself a set is decided about as one unit. For example, if {∅} is an element of S, the leaf that keeps it and drops everything else is the set {{∅}}: one element, namely {∅}. That set is a subset of S, not an element of S, unless S also lists it."</p>
                            })}
                        </WhyPanel>
                    </div>
                </div>
            }
            .into_any()
        }
    };

    view! {
        <LabFrame info=info>
            <FormulaInput
                prefix=P
                label="Set S (a roster, at most 5 distinct elements; elements may be sets such as {a} or ∅)"
                text=text
                symbols=symbols()
                error=error
                on_enter=Callback::new(|_| {})
            />
            <p class="lab-note">{format!("Repeats collapse, so {{1, 1, 2}} has 2 elements. Trees are drawn for up to {MAX_TREE_BASE} elements (32 subsets).")}</p>
            {results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_covers_every_outcome() {
        assert!(matches!(reading("{a, b}"), Reading::Tree(_)));
        assert!(
            matches!(reading("{1, 2, 3, 4, 5, 6}"), Reading::Refused(m) if m.contains("6 distinct"))
        );
        for junk in [
            "",
            "{",
            "}",
            "abc",
            "5",
            "{1,,2}",
            "😀",
            "{a b}",
            "{{{{{{{{}}}}}}}}",
        ] {
            assert!(matches!(reading(junk), Reading::Bad(_)), "{junk}");
        }
        assert!(matches!(reading(&"{".repeat(500)), Reading::Bad(_)));
    }

    #[test]
    fn texts() {
        let Reading::Tree(t) = reading("{∅, {∅}}") else {
            panic!()
        };
        assert!(count_text(&t).contains("2 · 2 = 2^2 = 4"));
        assert_eq!(path_text(&t, 2), "∅: out; {∅}: in ⟹ {{∅}}");
        assert_eq!(path_text(&t, 99), "");
        let Reading::Tree(e) = reading("{}") else {
            panic!()
        };
        assert!(count_text(&e).contains("single leaf"));
        assert!(path_text(&e, 0).contains("∅"));
        let Reading::Tree(one) = reading("{7}") else {
            panic!()
        };
        assert!(count_text(&one).contains("2¹ = 2"));
        assert_eq!(short("abcdefghijkl", 5), "abcd…");
    }
}
