//! The kit gallery: section `kit` ("Kit gallery (developers)", route `#/s/kit/labs`) shows the
//! shared widgets with sample data so the route sweep and a browser test cover them. The sidebar
//! and the start page do not list it.

use dm_kit::{Block, LabInfo, SectionBundle};
use leptos::prelude::*;

use crate::{
    mask_of, region_name, Arrow, ArrowDiagram, ArrowNode, FormulaInput, GridColumn, LabFrame,
    RelationDigraph, TruthGrid, VennSvg, VerdictLine, WhyPanel,
};

/// Section id of the gallery.
pub const KIT_SECTION: &str = "kit";
pub const LAB_FORMULA: &str = "kit-formula";
pub const LAB_GRID: &str = "kit-grid";
pub const LAB_ARROWS: &str = "kit-arrows";
pub const LAB_DIGRAPH: &str = "kit-digraph";
pub const LAB_VENN: &str = "kit-venn";

pub fn gallery_section() -> SectionBundle {
    SectionBundle {
        id: KIT_SECTION,
        chapter: 99,
        chapter_title: "Developer kit",
        title: "Kit gallery (developers)",
        pages: (1, 1),
        lesson: vec![
            Block::paragraph(
                "This page is for developers: it shows the shared widgets of the app kit with sample data.",
            )
            .our_addition(),
            Block::lab(LAB_FORMULA).our_addition(),
            Block::lab(LAB_GRID).our_addition(),
            Block::lab(LAB_ARROWS).our_addition(),
            Block::lab(LAB_DIGRAPH).our_addition(),
            Block::lab(LAB_VENN).our_addition(),
        ],
        labs: vec![
            LabInfo {
                id: LAB_FORMULA,
                title: "Formula input",
                description: "A text box with a symbol palette. Parenthesis errors are underlined.",
            },
            LabInfo {
                id: LAB_GRID,
                title: "Truth grid",
                description: "A keyboard-operable grid. Only the last column can be edited.",
            },
            LabInfo {
                id: LAB_ARROWS,
                title: "Arrow diagram",
                description: "A function drawn as arrows between two columns of dots.",
            },
            LabInfo {
                id: LAB_DIGRAPH,
                title: "Relation digraph",
                description: "A relation on four elements as a directed graph, with a loop and a symmetric pair.",
            },
            LabInfo {
                id: LAB_VENN,
                title: "Venn diagram",
                description: "Three sets with clickable regions, and a read-only two-set diagram with shading.",
            },
        ],
        puzzles: vec![],
        practice: vec![],
    }
}

/// The view of a gallery lab.
pub fn gallery_lab_view(id: &str) -> Option<AnyView> {
    match id {
        LAB_FORMULA => Some(view! { <FormulaLab /> }.into_any()),
        LAB_GRID => Some(view! { <GridLab /> }.into_any()),
        LAB_ARROWS => Some(view! { <ArrowsLab /> }.into_any()),
        LAB_DIGRAPH => Some(view! { <DigraphLab /> }.into_any()),
        LAB_VENN => Some(view! { <VennLab /> }.into_any()),
        _ => None,
    }
}

/// The first parenthesis without a partner, as a char range of length 1.
pub fn first_unmatched_paren(text: &str) -> Option<(usize, usize)> {
    let mut open: Vec<usize> = Vec::new();
    for (i, c) in text.chars().enumerate() {
        match c {
            '(' => open.push(i),
            ')' => {
                if open.pop().is_none() {
                    return Some((i, i + 1));
                }
            }
            _ => {}
        }
    }
    open.first().map(|&i| (i, i + 1))
}

fn lab_info(id: &str) -> LabInfo {
    gallery_section().lab(id).copied().unwrap_or(LabInfo {
        id: "kit",
        title: "Kit",
        description: "",
    })
}

#[component]
fn FormulaLab() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let entered = RwSignal::new(None::<String>);
    let span = Memo::new(move |_| first_unmatched_paren(&text.get()));
    view! {
        <LabFrame info=lab_info(LAB_FORMULA)>
            <FormulaInput
                value=text
                error_span=span
                on_enter=Callback::new(move |t: String| entered.set(Some(t)))
                testid="kit-formula-input"
                label="Sample formula"
            />
            <VerdictLine testid="kit-formula-verdict">
                {move || {
                    let t = text.get();
                    let state = match span.get() {
                        Some((a, _)) => format!("unmatched parenthesis at position {}", a + 1),
                        None => "parentheses match".to_string(),
                    };
                    format!("Text: \u{201c}{t}\u{201d}: {state}")
                }}
            </VerdictLine>
            <VerdictLine testid="kit-formula-entered">
                {move || match entered.get() {
                    Some(t) => format!("Entered: \u{201c}{t}\u{201d}"),
                    None => "Press Enter to submit.".to_string(),
                }}
            </VerdictLine>
            <WhyPanel>
                <p>"The palette inserts at the caret and keeps the focus in the text box."</p>
            </WhyPanel>
        </LabFrame>
    }
}

fn expected_and(row: usize) -> bool {
    row == 0
}

#[component]
fn GridLab() -> impl IntoView {
    let rows = RwSignal::new(vec![
        vec![Some(true), Some(true), None],
        vec![Some(true), Some(false), None],
        vec![Some(false), Some(true), None],
        vec![Some(false), Some(false), None],
    ]);
    let focused = RwSignal::new(None::<usize>);
    let columns = vec![
        GridColumn {
            header_tex: "p".into(),
            editable: false,
        },
        GridColumn {
            header_tex: "q".into(),
            editable: false,
        },
        GridColumn {
            header_tex: r"p \land q".into(),
            editable: true,
        },
    ];
    let summary = move || {
        rows.with(|all| {
            let filled = all
                .iter()
                .filter(|r| r.get(2).copied().flatten().is_some())
                .count();
            let right = all
                .iter()
                .enumerate()
                .filter(|(i, r)| r.get(2).copied().flatten() == Some(expected_and(*i)))
                .count();
            format!("Last column: {filled} of 4 filled, {right} correct.")
        })
    };
    view! {
        <LabFrame info=lab_info(LAB_GRID)>
            <TruthGrid
                columns=columns
                rows=rows
                highlight_row=Signal::derive(move || focused.get())
                on_focus=Callback::new(move |(r, _): (usize, usize)| focused.set(Some(r)))
                testid="kit-grid"
                label="Sample truth table"
            />
            <VerdictLine testid="kit-grid-verdict">{summary}</VerdictLine>
            <VerdictLine testid="kit-grid-focus">
                {move || match focused.get() {
                    Some(r) => format!("Focused row: {}", r + 1),
                    None => "No row focused.".to_string(),
                }}
            </VerdictLine>
        </LabFrame>
    }
}

fn arrow_node(label: &str, aria: &str) -> ArrowNode {
    ArrowNode {
        label_tex: label.to_string(),
        aria: aria.to_string(),
    }
}

#[component]
fn ArrowsLab() -> impl IntoView {
    // f: {1,2,3} -> {a,b,c}; `targets[k]` is the image of k + 1.
    let targets = RwSignal::new([1usize, 0, 2]);
    let picked = RwSignal::new(None::<(usize, usize)>);
    let columns = vec![
        vec![
            arrow_node("1", "1"),
            arrow_node("2", "2"),
            arrow_node("3", "3"),
        ],
        vec![
            arrow_node("a", "a"),
            arrow_node("b", "b"),
            arrow_node("c", "c"),
        ],
    ];
    let arrows = Signal::derive(move || {
        targets
            .get()
            .iter()
            .enumerate()
            .map(|(k, &t)| Arrow {
                from: (0, k),
                to: (1, t),
                class: String::new(),
            })
            .collect::<Vec<_>>()
    });
    let node_class = Signal::derive(move || {
        picked
            .get()
            .map(|p| vec![(p, "hl".to_string())])
            .unwrap_or_default()
    });
    view! {
        <LabFrame info=lab_info(LAB_ARROWS)>
            <ArrowDiagram
                columns=columns
                headings=vec!["Domain".to_string(), "Codomain".to_string()]
                arrows=arrows
                node_class=node_class
                on_node=Callback::new(move |p: (usize, usize)| picked.set(Some(p)))
                testid="kit-arrows"
                label="Sample function f from {1, 2, 3} to {a, b, c}"
            />
            <button
                type="button"

                data-testid="kit-arrows-remap"
                on:click=move |_| targets.update(|t| t[0] = (t[0] + 1) % 3)
            >
                "Send 1 to the next element"
            </button>
            <VerdictLine testid="kit-arrows-readout">
                {move || match picked.get() {
                    Some((c, i)) => format!("Picked: column {} node {}", c + 1, i + 1),
                    None => "Nothing picked.".to_string(),
                }}
            </VerdictLine>
        </LabFrame>
    }
}

#[component]
fn DigraphLab() -> impl IntoView {
    let edges = RwSignal::new(vec![(0usize, 0usize), (0, 1), (1, 0), (2, 3)]);
    let picked = RwSignal::new(None::<usize>);
    let toggle = move |_| {
        edges.update(|e| {
            if let Some(p) = e.iter().position(|&x| x == (1, 2)) {
                e.remove(p);
            } else {
                e.push((1, 2));
            }
        })
    };
    let node_class = Signal::derive(move || {
        picked
            .get()
            .map(|p| vec![(p, "hl".to_string())])
            .unwrap_or_default()
    });
    let edge_class = Signal::derive(move || vec![((2, 3), "ok".to_string())]);
    view! {
        <LabFrame info=lab_info(LAB_DIGRAPH)>
            <RelationDigraph
                n=4
                edges=edges
                node_class=node_class
                edge_class=edge_class
                on_node=Callback::new(move |i: usize| picked.set(Some(i)))
                testid="kit-digraph"
                label="Sample relation on four elements"
            />
            <button type="button" data-testid="kit-digraph-toggle" on:click=toggle>
                "Toggle the edge from 2 to 3"
            </button>
            <VerdictLine testid="kit-digraph-count">
                {move || {
                    let n = crate::clean_edges(4, &edges.get()).len();
                    format!("Edges: {n}")
                }}
            </VerdictLine>
            <VerdictLine testid="kit-digraph-readout">
                {move || match picked.get() {
                    Some(i) => format!("Picked node: {}", i + 1),
                    None => "No node picked.".to_string(),
                }}
            </VerdictLine>
        </LabFrame>
    }
}

/// The status line of the Venn lab: the chosen masks, in increasing order.
pub fn venn_status(chosen: &[u8]) -> String {
    let mut m: Vec<u8> = chosen.to_vec();
    m.sort_unstable();
    m.dedup();
    if m.is_empty() {
        "Chosen masks: none".to_string()
    } else {
        format!(
            "Chosen masks: {}",
            m.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
        )
    }
}

fn venn_names() -> Vec<String> {
    ["A", "B", "C"].iter().map(|s| s.to_string()).collect()
}

#[component]
fn VennLab() -> impl IntoView {
    let chosen = RwSignal::new(Vec::<u8>::new());
    let last = RwSignal::new(None::<u8>);
    let shade = Signal::derive(move || {
        chosen
            .get()
            .into_iter()
            .map(|m| (m, "hl".to_string()))
            .collect::<Vec<_>>()
    });
    let on_region = Callback::new(move |m: u8| {
        last.set(Some(m));
        chosen.update(|c| {
            if let Some(p) = c.iter().position(|&x| x == m) {
                c.remove(p);
            } else {
                c.push(m);
            }
        });
    });
    // A read-only two-set diagram: A only is "ok", B only is "bad", both is "hl".
    let fixed = Signal::derive(|| {
        vec![
            (1u8, "ok".to_string()),
            (2, "bad".to_string()),
            (3, "hl".to_string()),
        ]
    });
    let both = mask_of(2, &[true, true]);
    view! {
        <LabFrame info=lab_info(LAB_VENN)>
            <VennSvg
                sets=venn_names()
                shade=shade
                on_region=on_region
                testid="kit-venn"
                label="Sample Venn diagram of three sets A, B and C"
            />
            <VerdictLine testid="kit-venn-status">
                {move || venn_status(&chosen.get())}
            </VerdictLine>
            <VerdictLine testid="kit-venn-last">
                {move || match last.get() {
                    Some(m) => format!("Last region: {}", region_name(&venn_names(), m)),
                    None => "No region picked.".to_string(),
                }}
            </VerdictLine>
            <VennSvg
                sets=vec!["Evens".to_string(), "Squares".to_string()]
                universe_label="N"
                shade=fixed
                testid="kit-venn2"
                label="Read-only Venn diagram of Evens and Squares"
            />
            <p data-testid="kit-venn2-note">
                {format!("Read-only: region {both} (in both) is highlighted.")}
            </p>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmatched_paren_rule() {
        assert_eq!(first_unmatched_paren(""), None);
        assert_eq!(first_unmatched_paren("(p ∧ q)"), None);
        assert_eq!(first_unmatched_paren("p)"), Some((1, 2)));
        assert_eq!(first_unmatched_paren("((p)"), Some((0, 1)));
        assert_eq!(first_unmatched_paren("😀)"), Some((1, 2)));
    }

    #[test]
    fn venn_status_line() {
        assert_eq!(venn_status(&[]), "Chosen masks: none");
        assert_eq!(venn_status(&[5, 1, 5]), "Chosen masks: 1, 5");
    }

    #[test]
    fn gallery_section_is_valid() {
        let s = gallery_section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
        assert_eq!(s.routes()[1], "#/s/kit/labs");
    }
}
