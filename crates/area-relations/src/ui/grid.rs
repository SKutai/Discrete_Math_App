//! A reusable n×n toggle grid for relations on `{1, …, n}`.
//!
//! Rows are the FIRST coordinate (C21, Notes Remark 3.1.0.2): the cell in row `a`, column `b`
//! is on exactly when `aRb`. Mouse: click a cell. Keyboard: the grid is one tab stop; arrow keys
//! move between cells, Space or Enter toggles the focused cell (cells are buttons).
//!
//! Test ids: `<prefix>-grid`, `<prefix>-cell-<a>-<b>` (1-based); each cell has `data-on`
//! (`"true"`/`"false"`) and `aria-pressed`.

use leptos::prelude::*;

use crate::engine::Relation;

fn cell_id(prefix: &str, a: usize, b: usize) -> String {
    format!("{prefix}-cell-{}-{}", a + 1, b + 1)
}

/// Moves keyboard focus to the cell `(a, b)` (0-based) if it exists. Does nothing otherwise.
fn focus_cell(prefix: &str, a: usize, b: usize) {
    use leptos::wasm_bindgen::JsCast;
    let id = cell_id(prefix, a, b);
    if let Some(el) = document().get_element_by_id(&id) {
        if let Ok(el) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}

/// The grid. `rel` is the relation shown, `on_toggle` is called with `(a, b)` (0-based) when a
/// cell is activated. `prefix` namespaces ids and test ids (use the lab id).
#[component]
pub fn RelationGrid(
    rel: Signal<Relation>,
    on_toggle: Callback<(usize, usize)>,
    prefix: &'static str,
    /// Label rows and columns `a, b, c, …` instead of `1, 2, 3, …` (test ids stay 1-based).
    #[prop(optional)]
    letters: bool,
) -> impl IntoView {
    let name = move |x: usize| {
        if letters {
            crate::engine::partition_lab::letter(x).to_string()
        } else {
            (x + 1).to_string()
        }
    };
    let cursor = RwSignal::new((0usize, 0usize));
    let n = Memo::new(move |_| rel.with(|r| r.n()));

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let size = n.get_untracked();
        if size == 0 {
            return;
        }
        let (a, b) = cursor.get_untracked();
        let (a, b) = (a.min(size - 1), b.min(size - 1));
        let (na, nb) = match ev.key().as_str() {
            "ArrowUp" => (a.saturating_sub(1), b),
            "ArrowDown" => ((a + 1).min(size - 1), b),
            "ArrowLeft" => (a, b.saturating_sub(1)),
            "ArrowRight" => (a, (b + 1).min(size - 1)),
            _ => return,
        };
        ev.prevent_default();
        cursor.set((na, nb));
        focus_cell(prefix, na, nb);
    };

    let body = move || {
        let size = n.get();
        let head = (0..size)
            .map(|b| view! { <th scope="col" style="padding:2px 6px;color:var(--muted);font-weight:600">{name(b)}</th> })
            .collect_view();
        let rows = (0..size)
            .map(|a| {
                let cells = (0..size)
                    .map(|b| {
                        let on = move || rel.with(|r| r.contains(a, b));
                        let tab = move || {
                            let (ca, cb) = cursor.get();
                            let size = n.get();
                            if size > 0 && ca.min(size - 1) == a && cb.min(size - 1) == b {
                                "0"
                            } else {
                                "-1"
                            }
                        };
                        view! {
                            <td style="padding:2px">
                                <button
                                    type="button"
                                    id=cell_id(prefix, a, b)
                                    data-testid=cell_id(prefix, a, b)
                                    data-on=move || on().to_string()
                                    aria-pressed=move || on().to_string()
                                    aria-label=format!("row {}, column {}", name(a), name(b))
                                    tabindex=tab
                                    style=move || if on() {
                                        "width:38px;height:38px;padding:0;font-weight:700;background:#2f6f5e;border-color:#2f6f5e;color:#fff"
                                    } else {
                                        "width:38px;height:38px;padding:0;background:var(--panel);color:var(--muted)"
                                    }
                                    on:focus=move |_| cursor.set((a, b))
                                    on:click=move |_| {
                                        cursor.set((a, b));
                                        on_toggle.run((a, b));
                                    }
                                >
                                    {move || if on() { "●" } else { "" }}
                                </button>
                            </td>
                        }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row" style="padding:2px 6px;color:var(--muted);font-weight:600">{name(a)}</th>
                        {cells}
                    </tr>
                }
            })
            .collect_view();
        view! {
            <thead><tr><td></td>{head}</tr></thead>
            <tbody>{rows}</tbody>
        }
    };

    view! {
        <table
            role="group"
            aria-label="Relation grid: row is the first coordinate, column the second"
            data-testid=format!("{prefix}-grid")
            style="border-collapse:collapse;text-align:center"
            on:keydown=on_key
        >
            {body}
        </table>
    }
}
