//! Tables of ℤ_n (Notes §3.3, Definition 3.2.0.5 pp. 70-71 for ℤ_n; Proposition 3.3.0.6 and the
//! multiplication remark, pp. 77-78). Zero divisors are an extra, not in the notes.
//!
//! Test ids (prefix `zn-tables`): `-n`, `-n-error`, `-add`, `-mul` (the tables; `data-n`),
//! `-add-cell-<a>-<b>` and `-mul-cell-<a>-<b>` (0-based representatives; `data-value`, and on
//! multiplication cells `data-zero-divisor`; each table is one tab stop with a roving tabindex,
//! arrow keys, Home and End move between cells, Enter and Space pick the cell), `-detail` (`data-op`, `data-a`, `data-b`,
//! `data-value`), `-zero-divisors` (`data-elements`, `data-count`), `-why`.

use dm_ui_kit::{move_focus, LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::checker::{
    cell_sentence, is_zero_divisor_cell, parse_zn_modulus, zero_divisors, zn_table, ZnOp, ZN_MAX_N,
};
use crate::content::s3_3::LAB_ZN_TABLES;

const P: &str = "zn-tables";

/// Moves keyboard focus to the cell with this id if it exists.
fn focus_id(id: &str) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document().get_element_by_id(id) {
        if let Ok(el) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}

fn sub(n: i64) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or(c))
        .collect()
}

#[component]
pub fn ZnTables() -> impl IntoView {
    let n_text = RwSignal::new("6".to_string());
    let picked = RwSignal::new(None::<(ZnOp, i64, i64)>);
    let modulus = Memo::new(move |_| parse_zn_modulus(&n_text.get()));
    let n_error = move || modulus.get().err();
    // Focus position of each table (roving tabindex): row and column of the one cell with tabindex 0.
    let add_cursor = RwSignal::new((0usize, 0usize));
    let mul_cursor = RwSignal::new((0usize, 0usize));

    let table = move |op: ZnOp| {
        let n = modulus.get().ok()?;
        let t = zn_table(op, n);
        let cursor = if op == ZnOp::Add {
            add_cursor
        } else {
            mul_cursor
        };
        let size = n as usize;
        let on_key = move |ev: leptos::ev::KeyboardEvent| {
            let key = ev.key();
            if ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
                return;
            }
            if !matches!(
                key.as_str(),
                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End"
            ) {
                return;
            }
            ev.prevent_default();
            let (r, c) = cursor.get_untracked();
            let (nr, nc) = move_focus(r, c, size, size, &key);
            cursor.set((nr, nc));
            focus_id(&format!("{P}-{}-cell-{nr}-{nc}", op.slug()));
        };
        let head = (0..n)
            .map(|b| view! { <th scope="col" style="padding:2px 8px">{format!("[{b}]")}</th> })
            .collect_view();
        let rows = (0..n)
            .map(|a| {
                let cells = (0..n)
                    .map(|b| {
                        let v = t
                            .get(a as usize)
                            .and_then(|r| r.get(b as usize))
                            .copied()
                            .unwrap_or(0);
                        let zd = op == ZnOp::Mul && is_zero_divisor_cell(a, b, n);
                        let slug = op.slug();
                        view! {
                            <td style="padding:1px">
                                <button type="button" id=format!("{P}-{slug}-cell-{a}-{b}")
                                    data-testid=format!("{P}-{slug}-cell-{a}-{b}")
                                    tabindex=move || {
                                        let (r, c) = cursor.get();
                                        if (r.min(size - 1), c.min(size - 1)) == (a as usize, b as usize) { "0" } else { "-1" }
                                    }
                                    on:focus=move |_| cursor.set((a as usize, b as usize))
                                    data-value=v.to_string()
                                    data-zero-divisor=if op == ZnOp::Mul { zd.to_string() } else { String::new() }
                                    aria-label=format!("[{a}] {} [{b}] = [{v}]{}", op.symbol(), if zd { ", product of two zero divisors" } else { "" })
                                    aria-pressed=move || (picked.get() == Some((op, a, b))).to_string()
                                    style=move || format!(
                                        "min-width:38px;padding:3px 4px;color:#222;font-weight:{};background:{};border:{}",
                                        if zd { 700 } else { 400 },
                                        if zd { "#f6c9a4" } else { "#fbfaf5" },
                                        if picked.get() == Some((op, a, b)) { "3px solid #1f3d36" } else { "1px solid #bdb9a8" })
                                    on:click=move |_| picked.set(Some((op, a, b)))>
                                    {v}
                                </button>
                            </td>
                        }
                    })
                    .collect_view();
                view! { <tr><th scope="row" style="padding:2px 8px">{format!("[{a}]")}</th>{cells}</tr> }
            })
            .collect_view();
        let title = match op {
            ZnOp::Add => "Addition",
            ZnOp::Mul => "Multiplication",
        };
        Some(view! {
            <div style="margin:8px 24px 8px 0">
                <h4>{format!("{title} in ℤ{}", sub(n))}</h4>
                <table data-testid=format!("{P}-{}", op.slug()) data-n=n.to_string() style="border-collapse:collapse"
                    aria-label=format!("{title} table of Z_{n}") on:keydown=on_key>
                    <thead><tr><th scope="col" style="padding:2px 8px">{op.symbol().to_string()}</th>{head}</tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        })
    };

    let detail = move || {
        let n = modulus.get().ok();
        let (text, op, a, b, v) = match (n, picked.get()) {
            (Some(n), Some((op, a, b))) if a < n && b < n => (
                cell_sentence(op, a, b, n),
                op.slug(),
                a.to_string(),
                b.to_string(),
                crate::checker::zn_value(op, a, b, n)
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            ),
            _ => (
                "Click a cell to see how it is computed.".to_string(),
                "",
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        view! {
            <p data-testid=format!("{P}-detail") data-op=op data-a=a data-b=b data-value=v aria-live="polite">{text}</p>
        }
    };

    let zd = move || {
        let n = modulus.get().ok()?;
        let ds = zero_divisors(n);
        let list = ds
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let msg = if ds.is_empty() {
            format!(
                "ℤ{} has no zero divisors: the product of two nonzero classes is never [0].",
                sub(n)
            )
        } else {
            format!(
                "Zero divisors of ℤ{} (extra, not in the notes): {}. Each is a nonzero class [a] with [a]·[b] = [0] for some nonzero [b]; those products are highlighted (shaded and bold).",
                sub(n),
                ds.iter().map(|d| format!("[{d}]")).collect::<Vec<_>>().join(", ")
            )
        };
        Some(view! {
            <p data-testid=format!("{P}-zero-divisors") data-elements=list data-count=ds.len().to_string()>{msg}</p>
        })
    };

    let info = crate::content::s3_3::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_ZN_TABLES)
        .expect("zn-tables lab is registered");

    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field">
                    <span>{format!("n (1 to {ZN_MAX_N})")}</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-n") aria-label="Modulus n"
                        spellcheck="false" prop:value=move || n_text.get()
                        on:input=move |ev| n_text.set(event_target_value(&ev)) />
                </label>
            </div>
            {move || n_error().map(|m| view! { <p class="lab-error" role="alert" data-testid=format!("{P}-n-error")>{m}</p> })}
            <p class="lab-note">
                "[a] + [b] := [a + b] and [a] · [b] := [a · b], written with the representative from 0 to n−1. Row [a], column [b]. Click a cell, or use the arrow keys and Enter, for its computation. Each table is one tab stop."
            </p>
            <div class="lab-results">
                <div style="display:flex;flex-wrap:wrap;align-items:flex-start">
                    {move || table(ZnOp::Add)}
                    {move || table(ZnOp::Mul)}
                </div>
                {detail}
                {zd}
            </div>
            <WhyPanel>
                <p data-testid=format!("{P}-why")>
                    "The operations are well-defined by Proposition 3.3.0.6 (and its multiplication analogue): the answer does not depend on which representatives of the classes are used, so it is enough to compute with 0 to n−1 and reduce. A zero divisor is a nonzero class whose product with another nonzero class is [0]; when n is prime there are none, and when n is composite there are always some. This is a look at small cases, not a proof."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}
