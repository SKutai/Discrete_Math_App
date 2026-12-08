//! The kit gallery: section `kit` ("Kit gallery (developers)", route `#/s/kit/labs`) shows the
//! shared widgets with sample data so the route sweep and a browser test cover them. The sidebar
//! and the start page do not list it.

use dm_kit::{Block, LabInfo, SectionBundle};
use leptos::prelude::*;

use crate::{FormulaInput, GridColumn, LabFrame, TruthGrid, VerdictLine, WhyPanel};

/// Section id of the gallery.
pub const KIT_SECTION: &str = "kit";
pub const LAB_FORMULA: &str = "kit-formula";
pub const LAB_GRID: &str = "kit-grid";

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
    fn gallery_section_is_valid() {
        let s = gallery_section();
        assert!(s.problems().is_empty(), "{:?}", s.problems());
        assert_eq!(s.routes()[1], "#/s/kit/labs");
    }
}
