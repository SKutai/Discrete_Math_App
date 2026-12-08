//! Lab `div-grid` (Notes §1.1, Definition 1.1.0.5, p. 7): a grid of divisors `b` (rows,
//! -6..=6) and integers `a` (columns, -12..=12). Each cell says whether `b | a`; the focused
//! cell's certificate (`a = b·n`, or the two multiples of `b` that surround `a`) is shown
//! below. The row `b = 0` is greyed out: `0 | a` is not defined, it is neither true nor false.
//!
//! Keyboard: arrow keys move the focus (clamped, no wrap), Home/End jump to the row ends.
//! Test ids: `div-grid` (the grid), `div-grid-cell-<b>-<a>`, `div-grid-verdict`,
//! `div-grid-why`, `div-grid-focus` (the readout "b = .., a = ..").

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::content::labs::div_grid;
use crate::engine::defs::{divides, Divides};

const B_MAX: i64 = 6;
const A_MAX: i64 = 12;

fn fmt(v: impl ToString) -> String {
    v.to_string().replace('-', "−")
}

/// Parenthesised when negative, as in "4·(−2)".
fn paren(v: i128) -> String {
    if v < 0 {
        format!("({})", fmt(v))
    } else {
        fmt(v)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct CellInfo {
    /// Text shown inside the cell.
    mark: &'static str,
    /// `yes`, `no` or `undef`.
    kind: &'static str,
    /// One-line certificate.
    verdict: String,
    /// Longer explanation for the why panel.
    why: String,
}

fn describe(b: i64, a: i64) -> CellInfo {
    match divides(b, a) {
        Divides::Undefined => CellInfo {
            mark: "–",
            kind: "undef",
            verdict: format!("0 | {} is not defined (b = 0).", fmt(a)),
            why: "The definition of b | a only speaks about b ≠ 0, so for b = 0 the statement is neither true nor false. That is why this row is greyed out.".into(),
        },
        Divides::Yes { n } => CellInfo {
            mark: "✓",
            kind: "yes",
            verdict: format!("{} = {}·{}", fmt(a), paren(i128::from(b)), paren(n)),
            why: format!(
                "{b_s} | {a_s} holds because the integer n = {n_s} satisfies {a_s} = {b_s}·n. One such n is all the definition asks for.",
                b_s = fmt(b),
                a_s = fmt(a),
                n_s = fmt(n)
            ),
        },
        Divides::No { below, above } => CellInfo {
            mark: "·",
            kind: "no",
            verdict: format!(
                "{b_s} ∤ {a_s}: {a_s} lies strictly between the consecutive multiples {lo} and {hi} of {b_s}.",
                b_s = fmt(b),
                a_s = fmt(a),
                lo = fmt(below),
                hi = fmt(above)
            ),
            why: format!(
                "Every multiple of {b_s} is {b_s}·n for some integer n, and these are spaced {m} apart. {a_s} falls between {lo} and {hi}, so no integer n gives {a_s} = {b_s}·n.",
                b_s = fmt(b),
                a_s = fmt(a),
                m = b.unsigned_abs(),
                lo = fmt(below),
                hi = fmt(above)
            ),
        },
    }
}

/// Where the focus goes from `(b, a)` after `key`. Clamped to the grid, never wraps.
/// Up/Down change `b` (rows run from -6 at the top to 6 at the bottom).
fn step(b: i64, a: i64, key: &str) -> (i64, i64) {
    let (nb, na) = match key {
        "ArrowUp" => (b - 1, a),
        "ArrowDown" => (b + 1, a),
        "ArrowLeft" => (b, a - 1),
        "ArrowRight" => (b, a + 1),
        "Home" => (b, -A_MAX),
        "End" => (b, A_MAX),
        _ => (b, a),
    };
    (nb.clamp(-B_MAX, B_MAX), na.clamp(-A_MAX, A_MAX))
}

fn cell_id(b: i64, a: i64) -> String {
    format!("div-grid-cell-{b}-{a}")
}

fn focus_cell(b: i64, a: i64) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document().get_element_by_id(&cell_id(b, a)) {
        if let Ok(el) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}

#[component]
fn DivGrid() -> impl IntoView {
    let info = div_grid::info();
    // The focused cell (b, a). Starts on b = 3, a = 6.
    let cur = RwSignal::new((3i64, 6i64));
    let cell = Memo::new(move |_| {
        let (b, a) = cur.get();
        describe(b, a)
    });

    let head_cells = (-A_MAX..=A_MAX)
        .map(|a| {
            view! {
                <div class="grid-head" role="columnheader" data-testid=format!("div-grid-col-{a}")
                    class:hl=move || cur.get().1 == a
                    style="min-width:34px;padding:4px 2px;font-size:0.85rem;">{fmt(a)}</div>
            }
        })
        .collect_view();

    let rows = (-B_MAX..=B_MAX)
        .map(|b| {
            let cells = (-A_MAX..=A_MAX)
                .map(|a| {
                    let kind = describe(b, a);
                    let style = match kind.kind {
                        "yes" => "min-width:34px;padding:4px 2px;background:var(--ok-soft);",
                        "undef" => "min-width:34px;padding:4px 2px;opacity:0.4;cursor:not-allowed;",
                        _ => "min-width:34px;padding:4px 2px;",
                    };
                    let label = format!(
                        "b = {}, a = {}: {}",
                        fmt(b),
                        fmt(a),
                        match kind.kind {
                            "yes" => "b divides a",
                            "no" => "b does not divide a",
                            _ => "not defined",
                        }
                    );
                    view! {
                        <button type="button" role="gridcell" class="grid-cell" id=cell_id(b, a)
                            data-testid=cell_id(b, a) data-kind=kind.kind aria-label=label
                            aria-disabled=if kind.kind == "undef" { "true" } else { "false" }
                            tabindex=move || if cur.get() == (b, a) { "0" } else { "-1" }
                            class:hl=move || cur.get() == (b, a)
                            style=style
                            on:focus=move |_| cur.set((b, a))
                            on:click=move |_| cur.set((b, a))
                            on:keydown=move |ev| {
                                let key = ev.key();
                                let (nb, na) = step(b, a, &key);
                                if matches!(key.as_str(), "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End") {
                                    ev.prevent_default();
                                    cur.set((nb, na));
                                    focus_cell(nb, na);
                                }
                            }>{kind.mark}</button>
                    }
                })
                .collect_view();
            view! {
                <div class="grid-row" role="row">
                    <div class="grid-head" role="rowheader" data-testid=format!("div-grid-row-{b}")
                        class:hl=move || cur.get().0 == b
                        style="min-width:34px;padding:4px 2px;font-size:0.85rem;">{fmt(b)}</div>
                    {cells}
                </div>
            }
        })
        .collect_view();

    view! {
        <LabFrame info=info>
            <p class="lab-note">"Rows are the divisor b, columns the integer a. ✓ means b | a, a dot means b does not divide a, a dash means the statement is not defined (b = 0). Click a cell or move with the arrow keys; Home and End jump to the ends of the row."</p>
            <div style="overflow-x:auto;max-width:100%;min-width:0;">
                <div class="truth-grid" role="grid" data-testid="div-grid" aria-label="Divisibility grid: rows b from −6 to 6, columns a from −12 to 12"
                    style="display:block;width:max-content;">
                    <div class="grid-row" role="row">
                        <div class="grid-head" role="columnheader" style="min-width:34px;padding:4px 2px;font-size:0.85rem;">"b \\ a"</div>
                        {head_cells}
                    </div>
                    {rows}
                </div>
            </div>
            <p data-testid="div-grid-focus" class="lab-note">{move || { let (b, a) = cur.get(); format!("Focused cell: b = {}, a = {}", fmt(b), fmt(a)) }}</p>
            <p class="verdict" role="status" aria-live="polite" data-testid="div-grid-verdict">{move || cell.get().verdict}</p>
            <WhyPanel>
                <p data-testid="div-grid-why">{move || cell.get().why}</p>
            </WhyPanel>
        </LabFrame>
    }
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <DivGrid /> }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificates() {
        assert_eq!(describe(4, -8).verdict, "−8 = 4·(−2)");
        assert_eq!(describe(-3, 6).verdict, "6 = (−3)·(−2)");
        assert_eq!(describe(5, 0).verdict, "0 = 5·0");
        assert_eq!(describe(0, 3).kind, "undef");
        let n = describe(4, -7);
        assert_eq!(n.kind, "no");
        assert!(n.verdict.contains("−8") && n.verdict.contains("−4"));
    }

    #[test]
    fn grid_matches_brute_force() {
        for b in -B_MAX..=B_MAX {
            for a in -A_MAX..=A_MAX {
                let want = if b == 0 {
                    "undef"
                } else if (-40..=40).any(|n| b * n == a) {
                    "yes"
                } else {
                    "no"
                };
                assert_eq!(describe(b, a).kind, want, "b={b} a={a}");
            }
        }
    }

    #[test]
    fn focus_moves_and_clamps() {
        assert_eq!(step(0, 0, "ArrowUp"), (-1, 0));
        assert_eq!(step(-B_MAX, 0, "ArrowUp"), (-B_MAX, 0));
        assert_eq!(step(B_MAX, A_MAX, "ArrowDown"), (B_MAX, A_MAX));
        assert_eq!(step(2, -A_MAX, "ArrowLeft"), (2, -A_MAX));
        assert_eq!(step(2, 3, "Home"), (2, -A_MAX));
        assert_eq!(step(2, 3, "End"), (2, A_MAX));
        assert_eq!(step(2, 3, "x"), (2, 3));
    }
}
