//! Lab "Cartesian grid and indexed family explorer" (Notes §2.2, Definitions 2.2.0.4 and 2.2.0.10,
//! Proposition 2.2.0.12).
//!
//! Test ids all start with `cartesian-family-explorer-`:
//! sets: `chip-<A|B|C>-<1..6>` (attribute `aria-pressed`), `sets-reset`, `sets-clear`, `set-<A|B|C>` (text of the set);
//! grids (`ab`, `ov`, `sw`): `<g>-grid` (focusable; arrow keys move the selected pair), `<g>-cell-<a>-<b>`
//! (attributes `data-state`, `data-selected`, `data-differing`), `ab-count`, `ov-verdict` / `sw-verdict`
//! (attribute `data-result`), `sw-pair`, `cell-why`, `why`;
//! family: `fam-kind-multiples`, `fam-kind-residues`, `fam-n` (range), `fam-n-value`, `fam-x` (+ `fam-x-error`),
//! `fam-table`, `fam-cell-<index|union|inter>-<x>` (attribute `data-in`), `fam-union`, `fam-inter`
//! (attributes `data-result`, `data-witness`), `fam-totals`, `fam-why`.

use std::collections::BTreeSet;

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use super::s2_2_venn_membership::set_text;
use super::widgets::{BTN_ON_STYLE, BTN_STYLE};
use crate::content::s2_2::LAB_CARTESIAN;
use crate::engine::cartesian::{overlay, reason, swap, Cell, Reason};
use crate::engine::indexed::{
    analyze, intersection_tex, lcm_upto, union_tex, window, Analysis, IndexedError, Kind, MAX_N,
};

const P: &str = "cartesian-family-explorer";
const N: i64 = 6;

type SetS = BTreeSet<i64>;

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

fn yn(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

fn pair_text(c: Cell) -> String {
    format!("({}, {})", c.0, c.1)
}

/// One line per grid saying why the selected pair is, or is not, in it.
pub(super) fn cell_why(a: &SetS, b: &SetS, c: &SetS, cell: Cell) -> Vec<String> {
    let (x, y) = cell;
    let p = pair_text(cell);
    let word = |r: Reason, first: &str, second: &str| match r {
        Reason::In => "so the pair is in".to_string(),
        Reason::FirstOut => format!("the first entry {x} is not in {first}, so the pair is not in"),
        Reason::SecondOut => {
            format!("the second entry {y} is not in {second}, so the pair is not in")
        }
        Reason::BothOut => {
            format!("neither entry fits ({x} ∉ {first}, {y} ∉ {second}), so the pair is not in")
        }
    };
    let r_ab = reason(a, b, cell);
    let ab = format!(
        "{p} ∈ A × B needs x ∈ A and y ∈ B; here {x} ∈ A is {} and {y} ∈ B is {}: {} A × B.",
        yn(a.contains(&x)),
        yn(b.contains(&y)),
        word(r_ab, "A", "B")
    );
    let (ia, ib, ic) = (a.contains(&x), b.contains(&y), c.contains(&y));
    let ov = format!(
        "Both A × (B ∩ C) and (A × B) ∩ (A × C) ask for the same three facts about {p}: {x} ∈ A is {}, {y} ∈ B is {}, {y} ∈ C is {}. So the pair is {} both sides.",
        yn(ia),
        yn(ib),
        yn(ic),
        if ia && ib && ic { "in" } else { "outside" }
    );
    let r_ba = reason(b, a, cell);
    let sw = format!(
        "{p} ∈ B × A needs {x} ∈ B (is {}) and {y} ∈ A (is {}): {} B × A. For A × B the facts are {x} ∈ A ({}) and {y} ∈ B ({}).",
        yn(b.contains(&x)),
        yn(a.contains(&y)),
        word(r_ba, "B", "A"),
        yn(ia),
        yn(ib)
    );
    vec![ab, ov, sw]
}

/// The headline for `A × B` versus `B × A`, with the reason.
pub(super) fn swap_text(a: &SetS, b: &SetS) -> (&'static str, String) {
    let s = swap(a, b);
    match &s.differing {
        None => {
            let why = if a.is_empty() || b.is_empty() {
                "one of the sets is empty, so both products are empty"
            } else {
                "A = B, so the two products list the same pairs"
            };
            (
                "equal",
                format!("A × B = B × A here: {why}. In general the order of the factors matters."),
            )
        }
        Some(d) => {
            let (x, y) = d.pair;
            let (from_ab, left, right) = if d.in_ab {
                (true, "A × B", "B × A")
            } else {
                (false, "B × A", "A × B")
            };
            // the pair is in `left` (first entry from its first factor) but not in `right`
            let (f_in, s_in, f_out, s_out) = if from_ab {
                ("A", "B", "B", "A")
            } else {
                ("B", "A", "A", "B")
            };
            let miss = if from_ab {
                reason(b, a, d.pair)
            } else {
                reason(a, b, d.pair)
            };
            let cause = match miss {
                Reason::FirstOut => format!("{x} ∉ {f_out}"),
                Reason::SecondOut => format!("{y} ∉ {s_out}"),
                _ => format!("{x} ∉ {f_out} and {y} ∉ {s_out}"),
            };
            (
                "differ",
                format!(
                    "A × B ≠ B × A: the pair {} is in {left} ({x} ∈ {f_in}, {y} ∈ {s_in}) but not in {right}, which would need {x} ∈ {f_out} and {y} ∈ {s_out}; here {cause}.",
                    pair_text(d.pair)
                ),
            )
        }
    }
}

pub(super) struct OverlayText {
    pub b_and_c: String,
    pub verdict: String,
    pub only: usize,
}

pub(super) fn overlay_text(a: &SetS, b: &SetS, c: &SetS) -> OverlayText {
    let o = overlay(a, b, c);
    let only = o.differing().len();
    let verdict = format!(
        "A × (B ∩ C) has {} cells and (A × B) ∩ (A × C) has {}; {} cell(s) lie in only one of them. This is Proposition 2.2.0.12: the cell (x, y) is in either side exactly when x ∈ A, y ∈ B and y ∈ C.",
        o.left.len(),
        o.right.len(),
        only
    );
    OverlayText {
        b_and_c: set_text(&o.b_and_c),
        verdict,
        only,
    }
}

pub(super) struct FamText {
    pub union_result: &'static str,
    pub union_text: String,
    pub union_witness: Option<i64>,
    pub inter_result: &'static str,
    pub inter_text: String,
    pub inter_witness: Option<i64>,
}

fn member_name(kind: Kind, idx: i64) -> String {
    match kind {
        Kind::Multiples => format!("M{}", subscript(idx)),
        Kind::Residues => format!("[{idx}]"),
    }
}

fn subscript(n: i64) -> String {
    n.to_string()
        .chars()
        .map(|c| match c {
            '-' => '₋',
            d => char::from_u32('₀' as u32 + d as u32 - '0' as u32).unwrap_or(d),
        })
        .collect()
}

/// Why `x` is in or out of the member with index `idx`.
fn member_reason(kind: Kind, n: i64, idx: i64, x: i64) -> String {
    match kind {
        Kind::Multiples => {
            if x < 0 {
                format!(
                    "{x} is negative and every {} = {idx}ℕ lies inside ℕ",
                    member_name(kind, idx)
                )
            } else if x % idx == 0 {
                format!("{x} = {idx} · {}", x / idx)
            } else {
                format!(
                    "{idx} does not divide {x} ({x} = {idx} · {} + {}), so {x} is not {idx} · k for any k ∈ ℕ",
                    x.div_euclid(idx),
                    x.rem_euclid(idx)
                )
            }
        }
        Kind::Residues => {
            let r = x.rem_euclid(n);
            if r == idx {
                format!("{x} − {idx} = {} is divisible by {n}", x - idx)
            } else {
                format!("{x} leaves remainder {r} on division by {n}, not {idx}")
            }
        }
    }
}

pub(super) fn family_text(a: &Analysis) -> FamText {
    let (kind, n, x) = (a.kind, a.n, a.x);
    let sym = match kind {
        Kind::Multiples => "Mₖ",
        Kind::Residues => "[i]",
    };
    let informative = if kind == Kind::Multiples {
        a.informative_union_witness()
    } else {
        a.union_witness()
    };
    let (union_result, union_text, union_witness) = match informative {
        Some(w) => (
            "in",
            format!(
                "{x} ∈ ⋃ {sym}: yes. Witness: index {w}, because {}, so {x} ∈ {}. One containing index is enough for a union{}.",
                member_reason(kind, n, w, x),
                member_name(kind, w),
                if kind == Kind::Multiples && w > 1 {
                    format!(" (M₁ = ℕ always contains {x}, so k = {w} is a sharper witness; the indices {} all work)", join(&a.containing))
                } else if a.containing.len() > 1 {
                    format!(" (the indices {} all work)", join(&a.containing))
                } else {
                    String::new()
                }
            ),
            Some(w),
        ),
        None => (
            "out",
            format!(
                "{x} ∈ ⋃ {sym}: no. A point is in a union only if some member contains it, and every index fails: {}.",
                a.excluding
                    .iter()
                    .take(4)
                    .map(|&i| format!("{}: {}", member_name(kind, i), member_reason(kind, n, i, x)))
                    .collect::<Vec<_>>()
                    .join("; ")
                    + if a.excluding.len() > 4 { "; …" } else { "" }
            ),
            None,
        ),
    };
    let (inter_result, inter_text, inter_witness) = match a.intersection_witness() {
        Some(w) => (
            "out",
            format!(
                "{x} ∈ ⋂ {sym}: no. Witness: index {w}, because {}, so {x} ∉ {}. One excluding index is enough to leave an intersection{}.",
                member_reason(kind, n, w, x),
                member_name(kind, w),
                if a.excluding.len() > 1 {
                    format!(" (the indices {} all exclude it)", join(&a.excluding))
                } else {
                    String::new()
                }
            ),
            Some(w),
        ),
        None => (
            "in",
            format!(
                "{x} ∈ ⋂ {sym}: yes. A point is in an intersection only if every member contains it, and all {n} do: {}.",
                a.containing
                    .iter()
                    .take(4)
                    .map(|&i| format!("{}: {}", member_name(kind, i), member_reason(kind, n, i, x)))
                    .collect::<Vec<_>>()
                    .join("; ")
                    + if a.containing.len() > 4 { "; …" } else { "" }
            ),
            None,
        ),
    };
    FamText {
        union_result,
        union_text,
        union_witness,
        inter_result,
        inter_text,
        inter_witness,
    }
}

fn join(v: &[i64]) -> String {
    v.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
}

/// Totals of the whole family as TeX: `⋃_{k=1}^{N} M_k = ℕ` and `⋂ = L ℕ`.
pub(super) fn totals_tex(kind: Kind, n: i64) -> (String, String) {
    let (idx, name) = match kind {
        Kind::Multiples => (format!("k=1}}^{{{n}"), "M_k"),
        Kind::Residues => (format!("i=0}}^{{{}", n - 1), "[i]"),
    };
    (
        format!(r"\bigcup_{{{idx}}} {name} = {}", union_tex(kind)),
        format!(r"\bigcap_{{{idx}}} {name} = {}", intersection_tex(kind, n)),
    )
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum XInput {
    Empty,
    Bad(String),
    Ok(i64),
}

pub(super) fn read_x(text: &str) -> XInput {
    if text.trim().is_empty() {
        return XInput::Empty;
    }
    match dm_ui_kit::parse_lab_int(text) {
        Some(x) => XInput::Ok(x),
        None => XInput::Bad(
            "Type a whole number such as 12 or −3 (no decimals, letters or spaces inside)."
                .to_string(),
        ),
    }
}

pub(super) fn error_text(e: IndexedError) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

const CELL_BASE: &str = "width:34px;height:34px;text-align:center;border:1px solid var(--line);font-size:0.85rem;cursor:pointer;";

fn state_style(state: &str) -> &'static str {
    match state {
        "in" | "both" => "background:var(--accent-soft);color:var(--accent);font-weight:700;",
        "left-only" => "background:var(--warm-soft);color:var(--warm);font-weight:700;",
        "right-only" => "background:var(--def-soft);color:var(--def);font-weight:700;",
        _ => "background:var(--panel);color:var(--muted);",
    }
}

fn glyph(grid: &str, state: &str) -> &'static str {
    match (grid, state) {
        (_, "none" | "out") => "",
        ("ab", _) => "●",
        ("ov", "both") => "●",
        ("ov", "left-only") => "L",
        ("ov", _) => "R",
        (_, "both") => "●",
        (_, "left-only") => "AB",
        _ => "BA",
    }
}

fn grid_view(
    grid: &'static str,
    label: &'static str,
    state: impl Fn(Cell) -> &'static str + Copy + Send + Sync + 'static,
    differing: impl Fn() -> Option<Cell> + Copy + Send + Sync + 'static,
    sel: RwSignal<Cell>,
) -> impl IntoView {
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let (x, y) = sel.get_untracked();
        let next = match ev.key().as_str() {
            "ArrowLeft" => (x - 1, y),
            "ArrowRight" => (x + 1, y),
            "ArrowUp" => (x, y + 1),
            "ArrowDown" => (x, y - 1),
            "Home" => (1, y),
            "End" => (N, y),
            _ => return,
        };
        ev.prevent_default();
        sel.set((next.0.clamp(1, N), next.1.clamp(1, N)));
    };
    let rows = (1..=N)
        .rev()
        .map(|y| {
            let cells = (1..=N)
                .map(|x| {
                    view! {
                        <td
                            data-testid=format!("{P}-{grid}-cell-{x}-{y}")
                            data-state=move || state((x, y))
                            data-selected=move || (sel.get() == (x, y)).to_string()
                            data-differing=move || (differing() == Some((x, y))).to_string()
                            aria-label=move || format!("{}: {}", pair_text((x, y)), state((x, y)))
                            style=move || {
                                let mut s = format!("{CELL_BASE}{}", state_style(state((x, y))));
                                if differing() == Some((x, y)) {
                                    s.push_str("outline:3px solid var(--warm);outline-offset:-3px;");
                                }
                                if sel.get() == (x, y) {
                                    s.push_str("box-shadow:inset 0 0 0 2px var(--ink);");
                                }
                                s
                            }
                            on:click=move |_| sel.set((x, y))
                        >
                            {move || glyph(grid, state((x, y)))}
                        </td>
                    }
                })
                .collect_view();
            view! {
                <tr>
                    <th scope="row" style="padding:0 6px;font-weight:400;color:var(--muted)">{y}</th>
                    {cells}
                </tr>
            }
        })
        .collect_view();
    let foot = (1..=N)
        .map(|x| view! { <th scope="col" style="font-weight:400;color:var(--muted)">{x}</th> })
        .collect_view();
    view! {
        <div
            tabindex="0"
            role="group"
            aria-label=format!("{label}: arrow keys move the selected pair, first entry across, second entry up")
            data-testid=format!("{P}-{grid}-grid")
            on:keydown=on_key
            style="display:inline-block;margin:6px 0"
        >
            <table style="border-collapse:collapse"><tbody>{rows}<tr><td></td>{foot}</tr></tbody></table>
        </div>
    }
}

fn toggle(set: RwSignal<SetS>, v: i64) {
    set.update(|s| {
        if !s.remove(&v) {
            s.insert(v);
        }
    });
}

fn chips(name: &'static str, set: RwSignal<SetS>) -> impl IntoView {
    let buttons = (1..=N)
        .map(|v| {
            view! {
                <button
                    type="button"
                    data-testid=format!("{P}-chip-{name}-{v}")
                    aria-pressed=move || set.with(|s| s.contains(&v)).to_string()
                    aria-label=format!("{name} contains {v}")
                    style=move || if set.with(|s| s.contains(&v)) { BTN_ON_STYLE } else { BTN_STYLE }
                    on:click=move |_| toggle(set, v)
                >
                    {v}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="controls" style="align-items:center;gap:6px">
            <strong style="min-width:1.5rem">{name}</strong>
            {buttons}
            <span data-testid=format!("{P}-set-{name}") style="margin-left:8px">
                {move || format!("{name} = {}", set.with(set_text))}
            </span>
        </div>
    }
}

fn legend(items: &[(&'static str, &'static str)]) -> impl IntoView {
    items
        .iter()
        .map(|(state, text)| {
            view! {
                <span style=format!("{CELL_BASE}display:inline-block;width:auto;height:auto;padding:1px 8px;margin-right:6px;cursor:default;{}", state_style(state))>{*text}</span>
            }
        })
        .collect_view()
}

#[component]
pub fn CartesianFamilyExplorer() -> impl IntoView {
    let a = RwSignal::new([1, 2, 3].into_iter().collect::<SetS>());
    let b = RwSignal::new([2, 3, 4].into_iter().collect::<SetS>());
    let c = RwSignal::new([3, 4, 5].into_iter().collect::<SetS>());
    let sel = RwSignal::new((1i64, 2i64));

    let kind = RwSignal::new(Kind::Multiples);
    let n = RwSignal::new(6i64);
    let x_text = RwSignal::new(String::from("12"));

    let info = crate::content::s2_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_CARTESIAN)
        .expect("cartesian lab is registered");

    let ab_state = move |cell: Cell| {
        if a.with(|a| a.contains(&cell.0)) && b.with(|b| b.contains(&cell.1)) {
            "in"
        } else {
            "out"
        }
    };
    let ov_state =
        move |cell: Cell| a.with(|a| b.with(|b| c.with(|c| overlay(a, b, c).place(cell).key())));
    let sw_state = move |cell: Cell| a.with(|a| b.with(|b| swap(a, b).place(cell).key()));
    let sw_diff = move || a.with(|a| b.with(|b| swap(a, b).differing.map(|d| d.pair)));

    let reset = move |_| {
        a.set([1, 2, 3].into_iter().collect());
        b.set([2, 3, 4].into_iter().collect());
        c.set([3, 4, 5].into_iter().collect());
    };
    let clear = move |_| {
        a.set(SetS::new());
        b.set(SetS::new());
        c.set(SetS::new());
    };

    let ab_count = move || {
        let (na, nb) = (a.with(|s| s.len()), b.with(|s| s.len()));
        if na * nb == 0 {
            format!(
                "A × B is empty: {} has no elements, so no pair can be formed (|A| · |B| = {na} · {nb} = 0).",
                if na == 0 { "A" } else { "B" }
            )
        } else {
            format!("A × B has |A| · |B| = {na} · {nb} = {} cells: one for every pair (x, y) with x ∈ A and y ∈ B.", na * nb)
        }
    };
    let ov = move || a.with(|a| b.with(|b| c.with(|c| overlay_text(a, b, c))));
    let sw = move || a.with(|a| b.with(|b| swap_text(a, b)));
    let why_cell = move || a.with(|a| b.with(|b| c.with(|c| cell_why(a, b, c, sel.get()))));

    let x_in = Memo::new(move |_| read_x(&x_text.get()));
    let analysis = Memo::new(move |_| match x_in.get() {
        XInput::Ok(x) => Some(analyze(kind.get(), n.get(), x)),
        _ => None,
    });
    let x_msg = move || match (x_in.get(), analysis.get()) {
        (XInput::Bad(m), _) => Some(m),
        (_, Some(Err(e))) => Some(error_text(e)),
        _ => None,
    };

    let table_view = move || {
        let (k, count) = (kind.get(), n.get());
        let Ok(w) = window(k, count, 0, 30) else {
            return ().into_any();
        };
        let xv = match x_in.get() {
            XInput::Ok(x) => Some(x),
            _ => None,
        };
        let head = (0..=30i64)
            .map(|v| {
                let hl = xv == Some(v);
                view! { <th scope="col" style=format!("min-width:22px;font-weight:{};{}", if hl { 700 } else { 400 }, if hl { "color:var(--warm)" } else { "color:var(--muted)" })>{v}</th> }
            })
            .collect_view();
        let cell = |id: String, on: bool, v: i64, strong: bool| {
            let hl = xv == Some(v);
            view! {
                <td
                    data-testid=id
                    data-in=on.to_string()
                    style=format!(
                        "width:22px;height:22px;text-align:center;border:1px solid var(--line);font-size:0.75rem;{}{}",
                        if on { "background:var(--accent-soft);color:var(--accent);" } else { "background:var(--panel);" },
                        if hl { "outline:2px solid var(--warm);outline-offset:-2px;" } else if strong { "font-weight:700;" } else { "" }
                    )
                >
                    {if on { "●" } else { "" }}
                </td>
            }
        };
        let rows = w
            .indices
            .iter()
            .enumerate()
            .map(|(j, &idx)| {
                let cells = (0..=30i64)
                    .map(|v| cell(format!("{P}-fam-cell-{idx}-{v}"), w.members[j][v as usize], v, false))
                    .collect_view();
                let name = match k {
                    Kind::Multiples => member_name(Kind::Multiples, idx),
                    Kind::Residues => format!("[{idx}]"),
                };
                view! { <tr><th scope="row" style="text-align:right;padding-right:6px;font-weight:400">{name}</th>{cells}</tr> }
            })
            .collect_view();
        let union_cells = (0..=30i64)
            .map(|v| {
                cell(
                    format!("{P}-fam-cell-union-{v}"),
                    w.union[v as usize],
                    v,
                    true,
                )
            })
            .collect_view();
        let inter_cells = (0..=30i64)
            .map(|v| {
                cell(
                    format!("{P}-fam-cell-inter-{v}"),
                    w.inter[v as usize],
                    v,
                    true,
                )
            })
            .collect_view();
        view! {
            <div style="overflow-x:auto;margin:10px 0">
                <table data-testid=format!("{P}-fam-table") aria-label="Members of the family on the window 0 to 30" style="border-collapse:collapse">
                    <thead><tr><th></th>{head}</tr></thead>
                    <tbody>
                        {rows}
                        <tr><th scope="row" style="text-align:right;padding-right:6px">"⋃"</th>{union_cells}</tr>
                        <tr><th scope="row" style="text-align:right;padding-right:6px">"⋂"</th>{inter_cells}</tr>
                    </tbody>
                </table>
            </div>
        }
        .into_any()
    };

    let fam_results = move || {
        match (x_in.get(), analysis.get()) {
        (XInput::Empty, _) => view! {
            <p class="lab-note" data-testid=format!("{P}-fam-hint")>"Type a whole number x to see which indices contain it."</p>
        }
        .into_any(),
        (_, Some(Ok(an))) => {
            let t = family_text(&an);
            view! {
                <div>
                    <p role="status" style="font-weight:600" data-testid=format!("{P}-fam-union") data-result=t.union_result data-witness=t.union_witness.map(|w| w.to_string()).unwrap_or_default()>{t.union_text}</p>
                    <p role="status" style="font-weight:600" data-testid=format!("{P}-fam-inter") data-result=t.inter_result data-witness=t.inter_witness.map(|w| w.to_string()).unwrap_or_default()>{t.inter_text}</p>
                </div>
            }
            .into_any()
        }
        _ => ().into_any(),
    }
    };

    let totals = move || {
        let (u, i) = totals_tex(kind.get(), n.get());
        let extra = match kind.get() {
            Kind::Multiples => format!(
                " (the smallest positive number divisible by 1, …, {} is {})",
                n.get(),
                lcm_upto(n.get())
            ),
            Kind::Residues => String::new(),
        };
        view! {
            <p data-testid=format!("{P}-fam-totals")>
                <Math tex=u /> ", " <Math tex=i /> {extra}
            </p>
        }
    };

    let kind_btn = move |k: Kind, id: &'static str, label: &'static str| {
        view! {
            <button
                type="button"
                data-testid=format!("{P}-fam-kind-{id}")
                aria-pressed=move || (kind.get() == k).to_string()
                style=move || if kind.get() == k { BTN_ON_STYLE } else { BTN_STYLE }
                on:click=move |_| kind.set(k)
            >
                {label}
            </button>
        }
    };

    view! {
        <LabFrame info=info>
            <h4>"Choose the sets"</h4>
            <p class="lab-note">"Toggle the numbers 1 to 6 that belong to each set."</p>
            {chips("A", a)}
            {chips("B", b)}
            {chips("C", c)}
            <div class="controls">
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-sets-reset") on:click=reset>"Reset example"</button>
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-sets-clear") on:click=clear>"Clear all sets"</button>
            </div>

            <h4 style="margin-top:20px"><Math tex=r"A \times B" /> " as a grid"</h4>
            <p class="lab-note">"First entry across, second entry up. Click a cell, or focus a grid and use the arrow keys, to see why that pair is in or out."</p>
            {grid_view("ab", "A times B", ab_state, || None, sel)}
            <p role="status" data-testid=format!("{P}-ab-count")>{ab_count}</p>

            <h4 style="margin-top:20px"><Math tex=r"A \times (B \cap C)" /> " against " <Math tex=r"(A \times B) \cap (A \times C)" /></h4>
            <p class="lab-note" data-testid=format!("{P}-bc")>{move || format!("B ∩ C = {}", ov().b_and_c)}</p>
            {grid_view("ov", "Overlay of the two sides of Proposition 2.2.0.12", ov_state, || None, sel)}
            <div class="lab-note">{legend(&[("both", "● in both sides"), ("left-only", "L only in A × (B ∩ C)"), ("right-only", "R only in (A × B) ∩ (A × C)")])}</div>
            <p role="status" style="font-weight:600" data-testid=format!("{P}-ov-verdict") data-result=move || if ov().only == 0 { "same" } else { "differ" }>
                {move || ov().verdict}
            </p>

            <h4 style="margin-top:20px"><Math tex=r"A \times B" /> " against " <Math tex=r"B \times A" /></h4>
            {grid_view("sw", "A times B against B times A", sw_state, sw_diff, sel)}
            <div class="lab-note">{legend(&[("both", "● in both"), ("left-only", "AB only in A × B"), ("right-only", "BA only in B × A")])}</div>
            <p role="status" style="font-weight:600" data-testid=format!("{P}-sw-verdict") data-result=move || sw().0>
                {move || sw().1}
            </p>
            <p data-testid=format!("{P}-sw-pair")>
                {move || match sw_diff() {
                    Some(p) => format!("Differing pair: {}", pair_text(p)),
                    None => "No differing pair.".to_string(),
                }}
            </p>

            <div data-testid=format!("{P}-why")>
                <WhyPanel>
                    <p><strong>{move || format!("Selected pair {}", pair_text(sel.get()))}</strong></p>
                    <ul data-testid=format!("{P}-cell-why") style="margin:4px 0 8px 18px">
                        {move || why_cell().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
                    </ul>
                    <p>"A pair belongs to a product only when each entry comes from its own factor (Notes §2.2, Definition 2.2.0.10). That is why swapping the factors changes the picture, and why the two sides of Proposition 2.2.0.12 always agree: both ask for the same three facts."</p>
                </WhyPanel>
            </div>

            <h4 style="margin-top:28px">"An indexed family"</h4>
            <div class="controls" style="align-items:center">
                {kind_btn(Kind::Multiples, "multiples", "Mₖ = kℕ, k = 1…N")}
                {kind_btn(Kind::Residues, "residues", "residue classes [i] mod N")}
            </div>
            <div class="controls" style="align-items:center;gap:8px">
                <label>
                    "N = "
                    <input
                        type="range"
                        min="1"
                        max=MAX_N.to_string()
                        data-testid=format!("{P}-fam-n")
                        prop:value=move || n.get().to_string()
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<i64>() {
                                n.set(v.clamp(1, MAX_N));
                            }
                        }
                    />
                </label>
                <span data-testid=format!("{P}-fam-n-value")>{move || n.get().to_string()}</span>
                <label>
                    "point x = "
                    <input
                        type="text"
                        inputmode="numeric"
                        style="width:7rem"
                        data-testid=format!("{P}-fam-x")
                        aria-label="Point x"
                        prop:value=move || x_text.get()
                        on:input=move |ev| x_text.set(event_target_value(&ev))
                    />
                </label>
            </div>
            {move || x_msg().map(|m| view! { <p class="lab-error" role="alert" data-testid=format!("{P}-fam-x-error")>{m}</p> })}
            {totals}
            {table_view}
            {fam_results}
            <div data-testid=format!("{P}-fam-why")>
                <WhyPanel>
                    <p>"A point is in the union " <Math tex=r"\bigcup A_\alpha" /> " when at least one member contains it, so one containing index is a complete witness. A point is in the intersection " <Math tex=r"\bigcap A_\alpha" /> " only when every member contains it, so one excluding index is a complete witness that it is out (Notes §2.2, Definition 2.2.0.4)."</p>
                    <p>"For " <Math tex=r"M_k = k\mathbb{N}" /> " the number 0 is in every member because " <Math tex=r"0 = k \cdot 0" /> " (the notes' " <Math tex=r"\mathbb{N}" /> " contains 0), while negative numbers are in none. The window above shows 0 to 30 only; the verdicts use the exact point you typed."</p>
                </WhyPanel>
            </div>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[i64]) -> SetS {
        v.iter().copied().collect()
    }

    #[test]
    fn swap_text_names_the_pair_and_the_reason() {
        let (r, t) = swap_text(&s(&[1, 2]), &s(&[3]));
        assert_eq!(r, "differ");
        assert!(t.contains("(1, 3)") && t.contains("1 ∉ B"), "{t}");
        assert_eq!(swap_text(&s(&[1]), &s(&[1])).0, "equal");
        assert_eq!(swap_text(&s(&[]), &s(&[1])).0, "equal");
        assert!(swap_text(&s(&[]), &s(&[])).1.contains("empty"));
        assert!(swap_text(&s(&[2]), &s(&[2])).1.contains("A = B"));
        assert!(swap_text(&s(&[]), &s(&[1])).1.contains("empty"));
        // A ⊂ B: the pair comes from B x A
        let (r, t) = swap_text(&s(&[1]), &s(&[1, 2]));
        assert_eq!(r, "differ");
        assert!(t.contains("(1, 2) is in A × B"), "{t}");
    }

    #[test]
    fn overlay_text_never_differs() {
        for (a, b, c) in [
            (s(&[]), s(&[]), s(&[])),
            (s(&[1, 2]), s(&[2, 3]), s(&[3, 4])),
            (s(&[1, 2, 3, 4, 5, 6]), s(&[1, 2, 3, 4, 5, 6]), s(&[])),
        ] {
            let t = overlay_text(&a, &b, &c);
            assert_eq!(t.only, 0);
        }
        assert!(overlay_text(&s(&[1, 2]), &s(&[2, 3]), &s(&[3, 4]))
            .verdict
            .starts_with("A × (B ∩ C) has 2 cells"));
    }

    #[test]
    fn cell_why_covers_all_reasons() {
        let (a, b, c) = (s(&[1]), s(&[2]), s(&[]));
        let w = cell_why(&a, &b, &c, (1, 2));
        assert!(w[0].contains("so the pair is in A × B"), "{}", w[0]);
        assert!(cell_why(&a, &b, &c, (2, 2))[0].contains("first entry 2 is not in A"));
        assert!(cell_why(&a, &b, &c, (1, 1))[0].contains("second entry 1 is not in B"));
        assert!(cell_why(&a, &b, &c, (5, 5))[0].contains("neither entry"));
        assert!(w[1].contains("2 ∈ C is no"));
    }

    #[test]
    fn family_text_witnesses() {
        let a = analyze(Kind::Multiples, 6, 12).unwrap();
        let t = family_text(&a);
        assert_eq!((t.union_result, t.union_witness), ("in", Some(2)));
        assert_eq!((t.inter_result, t.inter_witness), ("out", Some(5)));
        assert!(t.inter_text.contains("12 ∉ M₅"), "{}", t.inter_text);
        let a = analyze(Kind::Multiples, 4, 0).unwrap();
        let t = family_text(&a);
        assert_eq!((t.inter_result, t.inter_witness), ("in", None));
        let a = analyze(Kind::Multiples, 3, -4).unwrap();
        let t = family_text(&a);
        assert_eq!(t.union_result, "out");
        assert!(t.union_text.contains("negative"));
        let a = analyze(Kind::Residues, 5, -1).unwrap();
        let t = family_text(&a);
        assert_eq!(t.union_witness, Some(4));
        assert_eq!(t.inter_witness, Some(0));
        let a = analyze(Kind::Residues, 1, 7).unwrap();
        assert_eq!(family_text(&a).inter_result, "in");
    }

    #[test]
    fn totals_and_input() {
        assert_eq!(
            totals_tex(Kind::Multiples, 4).1,
            r"\bigcap_{k=1}^{4} M_k = 12\mathbb{N}"
        );
        assert!(totals_tex(Kind::Residues, 3).0.contains("i=0"));
        assert!(matches!(read_x(""), XInput::Empty));
        assert!(matches!(read_x("  "), XInput::Empty));
        assert!(matches!(read_x("1.5"), XInput::Bad(_)));
        assert!(matches!(read_x("−3"), XInput::Ok(-3)));
        assert!(matches!(read_x("99999999999999999999999"), XInput::Bad(_)));
    }
}
