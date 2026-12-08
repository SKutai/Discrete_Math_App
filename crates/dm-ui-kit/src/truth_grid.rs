//! `TruthGrid`: a keyboard-operable grid of three-state cells (blank, true, false).

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::math::Math;

/// How true and false are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridLabels {
    /// `T` and `F`.
    #[default]
    TF,
    /// `∈` and `∉`.
    Membership,
}

impl GridLabels {
    /// The text of a cell: an em dash for blank.
    pub fn text(self, v: Option<bool>) -> &'static str {
        match (self, v) {
            (_, None) => "—",
            (GridLabels::TF, Some(true)) => "T",
            (GridLabels::TF, Some(false)) => "F",
            (GridLabels::Membership, Some(true)) => "∈",
            (GridLabels::Membership, Some(false)) => "∉",
        }
    }
    fn word(self, v: Option<bool>) -> &'static str {
        match (self, v) {
            (_, None) => "blank",
            (GridLabels::TF, Some(true)) => "true",
            (GridLabels::TF, Some(false)) => "false",
            (GridLabels::Membership, Some(true)) => "element",
            (GridLabels::Membership, Some(false)) => "not an element",
        }
    }
}

/// One column: a TeX header (rendered with KaTeX, no `$` delimiters) and whether its cells can be edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridColumn {
    pub header_tex: String,
    pub editable: bool,
}

/// Click cycle: blank -> true -> false -> blank.
pub fn next_value(v: Option<bool>) -> Option<bool> {
    match v {
        None => Some(true),
        Some(true) => Some(false),
        Some(false) => None,
    }
}

/// Where the focus goes after `key` (a `KeyboardEvent.key`) from `(row, col)` in a grid of
/// `rows x cols`: arrows move by one and clamp at the edges (no wrap), Home/End go to the first/last
/// column of the row. Other keys, and an empty grid, leave the position (clamped) alone.
pub fn move_focus(row: usize, col: usize, rows: usize, cols: usize, key: &str) -> (usize, usize) {
    if rows == 0 || cols == 0 {
        return (0, 0);
    }
    let (r, c) = (row.min(rows - 1), col.min(cols - 1));
    match key {
        "ArrowUp" => (r.saturating_sub(1), c),
        "ArrowDown" => ((r + 1).min(rows - 1), c),
        "ArrowLeft" => (r, c.saturating_sub(1)),
        "ArrowRight" => (r, (c + 1).min(cols - 1)),
        "Home" => (r, 0),
        "End" => (r, cols - 1),
        _ => (r, c),
    }
}

/// What a key does to an editable cell currently holding `cur`: `Some(new)` or `None` for no effect.
/// (Enter and Space are not here: the button's own click handles them.)
pub fn key_value(key: &str) -> Option<Option<bool>> {
    match key {
        "t" | "T" => Some(Some(true)),
        "f" | "F" => Some(Some(false)),
        "Backspace" | "Delete" => Some(None),
        _ => None,
    }
}

/// A grid of cells. `rows` holds the cells (row-major); editing writes back to it.
///
/// Test ids: cell `<testid>-cell-<row>-<col>`, header `<testid>-head-<col>` (default testid `truth-grid`).
/// Editable cells are buttons (click/Enter/Space cycle, `t`/`f` set, Backspace/Delete clear); arrows,
/// Home and End move the focus (roving tabindex). `highlight_row`/`highlight_col` add class `hl`.
/// `on_change(row, col, value)` fires after an edit; `on_focus(row, col)` when a cell gets the focus.
#[component]
pub fn TruthGrid(
    columns: Vec<GridColumn>,
    rows: RwSignal<Vec<Vec<Option<bool>>>>,
    #[prop(optional)] labels: GridLabels,
    #[prop(optional, into)] highlight_row: Signal<Option<usize>>,
    #[prop(optional, into)] highlight_col: Signal<Option<usize>>,
    #[prop(optional, into)] on_change: Option<Callback<(usize, usize, Option<bool>)>>,
    #[prop(optional, into)] on_focus: Option<Callback<(usize, usize)>>,
    #[prop(optional, into)] testid: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let testid = if testid.is_empty() {
        "truth-grid".to_string()
    } else {
        testid
    };
    let label = if label.is_empty() {
        "Truth table".to_string()
    } else {
        label
    };
    let ncols = columns.len();
    let nrows = Memo::new(move |_| rows.with(|r| r.len()));
    let active = RwSignal::new((0usize, 0usize));
    let grid_ref = NodeRef::<leptos::html::Div>::new();
    let editable: Vec<bool> = columns.iter().map(|c| c.editable).collect();

    let focus_cell = move |r: usize, c: usize| {
        let Some(grid) = grid_ref.get() else { return };
        let sel = format!("[data-cell=\"{r}-{c}\"]");
        if let Ok(Some(el)) = grid.query_selector(&sel) {
            if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
                let _ = el.focus();
            }
        }
    };
    let set_cell = move |r: usize, c: usize, v: Option<bool>| {
        rows.update(|all| {
            if let Some(row) = all.get_mut(r) {
                if row.len() <= c {
                    row.resize(c + 1, None);
                }
                row[c] = v;
            }
        });
        if let Some(cb) = on_change {
            cb.run((r, c, v));
        }
    };

    let heads = columns
        .iter()
        .enumerate()
        .map(|(j, col)| {
            let tex = col.header_tex.clone();
            view! {
                <div
                    role="columnheader"
                    class="grid-head"
                    class:hl=move || highlight_col.get() == Some(j)
                    data-testid=format!("{testid}-head-{j}")
                >
                    <Math tex=tex />
                </div>
            }
        })
        .collect_view();

    let body_testid = testid.clone();
    let body = move || {
        let testid = body_testid.clone();
        let editable = editable.clone();
        (0..nrows.get())
            .map(|i| {
                let cells = (0..ncols)
                    .map(|j| {
                        let value = move || {
                            rows.with(|r| r.get(i).and_then(|row| row.get(j)).copied().flatten())
                        };
                        let cell_id = format!("{testid}-cell-{i}-{j}");
                        let data_cell = format!("{i}-{j}");
                        let tab = move || if active.get() == (i, j) { "0" } else { "-1" };
                        let hl = move || {
                            highlight_row.get() == Some(i) || highlight_col.get() == Some(j)
                        };
                        let text = move || labels.text(value());
                        let aria = move || {
                            format!("Row {}, column {}: {}", i + 1, j + 1, labels.word(value()))
                        };
                        let on_focus_cell = move |_| {
                            active.set((i, j));
                            if let Some(cb) = on_focus {
                                cb.run((i, j));
                            }
                        };
                        let nav = move |ev: &web_sys::KeyboardEvent| -> bool {
                            let key = ev.key();
                            let (r, c) = move_focus(i, j, nrows.get_untracked(), ncols, &key);
                            let arrow = matches!(
                                key.as_str(),
                                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End"
                            );
                            if arrow {
                                ev.prevent_default();
                                active.set((r, c));
                                focus_cell(r, c);
                            }
                            arrow
                        };
                        if editable.get(j).copied().unwrap_or(false) {
                            view! {
                                <button
                                    type="button"
                                    role="gridcell"
                                    class="grid-cell editable"
                                    class:hl=hl
                                    class:blank=move || value().is_none()
                                    data-testid=cell_id
                                    data-cell=data_cell
                                    aria-label=aria
                                    tabindex=tab
                                    on:focus=on_focus_cell
                                    on:click=move |_| set_cell(i, j, next_value(value()))
                                    on:keydown=move |ev| {
                                        if nav(&ev) {
                                            return;
                                        }
                                        if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                                            return;
                                        }
                                        if let Some(v) = key_value(&ev.key()) {
                                            ev.prevent_default();
                                            set_cell(i, j, v);
                                        }
                                    }
                                >
                                    {text}
                                </button>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div
                                    role="gridcell"
                                    class="grid-cell"
                                    class:hl=hl
                                    class:blank=move || value().is_none()
                                    data-testid=cell_id
                                    data-cell=data_cell
                                    aria-label=aria
                                    tabindex=tab
                                    on:focus=on_focus_cell
                                    on:keydown=move |ev| {
                                        nav(&ev);
                                    }
                                >
                                    {text}
                                </div>
                            }
                            .into_any()
                        }
                    })
                    .collect_view();
                view! {
                    <div role="row" class="grid-row" class:hl=move || highlight_row.get() == Some(i)>
                        {cells}
                    </div>
                }
            })
            .collect_view()
    };

    view! {
        <div
            role="grid"
            class="truth-grid"
            aria-label=label
            aria-rowcount=move || (nrows.get() + 1).to_string()
            aria-colcount=ncols.to_string()
            data-testid=testid
            node_ref=grid_ref
        >
            <div role="row" class="grid-row grid-head-row">{heads}</div>
            {body}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_value_cycles() {
        assert_eq!(next_value(None), Some(true));
        assert_eq!(next_value(Some(true)), Some(false));
        assert_eq!(next_value(Some(false)), None);
        let mut v = None;
        for _ in 0..3 {
            v = next_value(v);
        }
        assert_eq!(v, None);
    }

    #[test]
    fn move_focus_clamps_without_wrap() {
        assert_eq!(move_focus(0, 0, 4, 3, "ArrowUp"), (0, 0));
        assert_eq!(move_focus(0, 0, 4, 3, "ArrowLeft"), (0, 0));
        assert_eq!(move_focus(0, 0, 4, 3, "ArrowDown"), (1, 0));
        assert_eq!(move_focus(0, 0, 4, 3, "ArrowRight"), (0, 1));
        assert_eq!(move_focus(3, 2, 4, 3, "ArrowDown"), (3, 2));
        assert_eq!(move_focus(3, 2, 4, 3, "ArrowRight"), (3, 2));
        assert_eq!(move_focus(1, 1, 4, 3, "Home"), (1, 0));
        assert_eq!(move_focus(1, 1, 4, 3, "End"), (1, 2));
        assert_eq!(move_focus(1, 1, 4, 3, "x"), (1, 1));
        assert_eq!(move_focus(99, 99, 4, 3, "Enter"), (3, 2));
    }

    #[test]
    fn move_focus_empty_grid() {
        for key in [
            "ArrowUp",
            "ArrowDown",
            "ArrowLeft",
            "ArrowRight",
            "Home",
            "End",
            "",
        ] {
            assert_eq!(move_focus(5, 5, 0, 3, key), (0, 0));
            assert_eq!(move_focus(5, 5, 3, 0, key), (0, 0));
        }
    }

    #[test]
    fn move_focus_always_in_range() {
        let keys = [
            "ArrowUp",
            "ArrowDown",
            "ArrowLeft",
            "ArrowRight",
            "Home",
            "End",
            "q",
        ];
        for rows in 1..5 {
            for cols in 1..5 {
                for r in 0..rows + 2 {
                    for c in 0..cols + 2 {
                        for k in keys {
                            let (nr, nc) = move_focus(r, c, rows, cols, k);
                            assert!(nr < rows && nc < cols);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn keys_set_values() {
        assert_eq!(key_value("t"), Some(Some(true)));
        assert_eq!(key_value("F"), Some(Some(false)));
        assert_eq!(key_value("Backspace"), Some(None));
        assert_eq!(key_value("Delete"), Some(None));
        assert_eq!(key_value("a"), None);
        assert_eq!(key_value("Enter"), None);
    }

    #[test]
    fn labels() {
        assert_eq!(GridLabels::default(), GridLabels::TF);
        assert_eq!(GridLabels::TF.text(Some(true)), "T");
        assert_eq!(GridLabels::TF.text(None), "—");
        assert_eq!(GridLabels::Membership.text(Some(false)), "∉");
    }
}
