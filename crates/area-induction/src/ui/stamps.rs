//! Stamp lab (Notes §4.2, Proposition 4.2.0.5): which earlier case does the strong step use?
//!
//! Test ids (prefix `stamps-`): `c`, `d` (inputs), `error`, `banner`, `f` (largest impossible
//! value), `block` (the base block, `data-start`/`data-end`), `strip` (focusable row; Left/Right,
//! Home/End, Up/Down by 10 select a cell), `cell-<n>` (`data-state`: `ok`, `impossible`;
//! `data-base`, `data-selected`, `data-source`), `selected` (`data-n`), `witness`, `arrow`
//! (`data-from`, `data-to`), `why`.

use dm_ui_kit::{parse_lab_int, LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_2::LAB_STAMPS;
use crate::engine::common::{gcd_u128, EngineError};
use crate::engine::stamps::{base_block, largest_impossible, represent};

/// Smallest number of cells shown (`n = 0 ..= 60`).
const MIN_WINDOW: u64 = 60;
/// Largest stamp value the lab accepts.
const MAX_COIN: i64 = 20;

#[derive(Debug, Clone, PartialEq)]
struct Model {
    c: u64,
    d: u64,
    f: Option<u64>,
    start: u64,
    end: u64,
    last: u64,
    cells: Vec<Option<(u64, u64)>>,
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Ok(Box<Model>),
}

fn engine_message(e: EngineError) -> String {
    format!("These values cannot be handled exactly ({e}). Try values between 1 and {MAX_COIN}.")
}

fn compute(c_text: &str, d_text: &str) -> Outcome {
    let Some(c) = parse_lab_int(c_text) else {
        return Outcome::Error(format!(
            "Enter c as a whole number from 1 to {MAX_COIN}, for example 4."
        ));
    };
    let Some(d) = parse_lab_int(d_text) else {
        return Outcome::Error(format!(
            "Enter d as a whole number from 1 to {MAX_COIN}, for example 5."
        ));
    };
    if !(1..=MAX_COIN).contains(&c) || !(1..=MAX_COIN).contains(&d) {
        return Outcome::Error(format!(
            "Both stamp values must be whole numbers from 1 to {MAX_COIN}."
        ));
    }
    if c == d {
        return Outcome::Error(format!(
            "c = d = {c}: with one stamp value only multiples of {c} can be paid. Choose c < d."
        ));
    }
    if c > d {
        return Outcome::Error(format!(
            "c = {c} is larger than d = {d}: the lab needs c < d. Swap the two values."
        ));
    }
    let (c, d) = (c.unsigned_abs(), d.unsigned_abs());
    let g = gcd_u128(u128::from(c), u128::from(d));
    if g != 1 {
        return Outcome::Error(format!(
            "gcd({c}, {d}) = {g}, not 1: only multiples of {g} can be paid, so infinitely many amounts are impossible and no base block exists. Choose coprime values."
        ));
    }
    let built = (|| {
        let f = largest_impossible(c, d)?;
        let block = base_block(c, d)?;
        let (start, end) = (*block.start(), *block.end());
        let last = MIN_WINDOW.max(end.saturating_add(12));
        let mut cells = Vec::new();
        for n in 0..=last {
            cells.push(represent(n, c, d)?);
        }
        Ok((f, start, end, last, cells))
    })();
    match built {
        Ok((f, start, end, last, cells)) => Outcome::Ok(Box::new(Model {
            c,
            d,
            f,
            start,
            end,
            last,
            cells,
        })),
        Err(e) => Outcome::Error(engine_message(e)),
    }
}

/// What the lab says about the selected amount `n`.
#[derive(Debug, Clone, PartialEq)]
struct Detail {
    witness: String,
    /// `(from, to)` when `n` lies beyond the base block.
    arrow: Option<(u64, u64)>,
    why: String,
}

fn detail(md: &Model, n: u64) -> Detail {
    let (c, d) = (md.c, md.d);
    let cell = usize::try_from(n)
        .ok()
        .and_then(|i| md.cells.get(i))
        .copied()
        .flatten();
    let Some((a, b)) = cell else {
        let values: Vec<String> = (0..=n / d)
            .take(8)
            .map(|b| (n - d * b).to_string())
            .collect();
        let more = if n / d >= 8 { ", …" } else { "" };
        return Detail {
            witness: format!("{n} cannot be paid: there are no a, b ≥ 0 with {c}a + {d}b = {n}."),
            arrow: None,
            why: format!(
                "Counterexample: {n} ≤ F = {f}. For b = 0, 1, … the leftover {n} − {d}b is {values}{more}, and none of these is a multiple of {c}, so {c}a = {n} − {d}b has no solution with a, b ≥ 0. So no claim \"every amount from s on\" with s ≤ {n} is true; the largest such amount, F = {f}, is why the induction starts at {start}.",
                f = md.f.unwrap_or(0),
                values = values.join(", "),
                start = md.start
            ),
        };
    };
    let pay = format!("{n} = {c}·{a} + {d}·{b}");
    if n < md.start {
        return Detail {
            witness: format!("{pay} (a = {a}, b = {b})."),
            arrow: None,
            why: format!(
                "{n} can be paid: {pay}. It lies before the base block {start}, …, {end}, so the induction does not use it: the claim \"every amount from {start} on\" starts at {start}.",
                start = md.start,
                end = md.end
            ),
        };
    }
    if n <= md.end {
        return Detail {
            witness: format!("{pay} (a = {a}, b = {b})."),
            arrow: None,
            why: format!(
                "{n} is in the base block {start}, …, {end}, so it is checked directly: {pay}. No earlier case is needed; this is one of the {d} base cases.",
                start = md.start,
                end = md.end
            ),
        };
    }
    let m = n - d;
    let (ma, mb) = md
        .cells
        .get(usize::try_from(m).unwrap_or(usize::MAX))
        .copied()
        .flatten()
        .unwrap_or((0, 0));
    Detail {
        witness: format!("{pay} (a = {a}, b = {b})."),
        arrow: Some((n, m)),
        why: format!(
            "The strong step for k + 1 = {n} uses one earlier case, {n} − {d} = {m}. Since {n} > {end} we have {m} ≥ {start}, so {m} lies in the range where the hypothesis holds: {m} = {c}·{ma} + {d}·{mb}. Adding one more stamp of value {d} gives {n} = {c}·{ma} + {d}·{nb}. The step does not use k = {k}; it reaches back {d} places.",
            end = md.end,
            start = md.start,
            nb = mb + 1,
            k = n - 1
        ),
    }
}

fn cell_style(ok: bool, base: bool, selected: bool, source: bool) -> String {
    let (border, bg, fg) = if ok {
        ("var(--ok)", "var(--ok-soft)", "var(--ok)")
    } else {
        ("var(--warm)", "var(--warm-soft)", "var(--warm)")
    };
    let width = if selected || source || base { 3 } else { 1 };
    let outline = if selected {
        "outline:3px solid var(--accent);outline-offset:1px;"
    } else if source {
        "outline:3px dashed var(--accent);outline-offset:1px;"
    } else {
        ""
    };
    format!(
        "display:inline-flex;flex-direction:column;align-items:center;justify-content:center;width:44px;height:48px;border:{width}px solid {border};border-radius:6px;background:{bg};color:{fg};font-weight:700;cursor:pointer;font-size:0.9em;{outline}"
    )
}

fn shift_text(text: &str, delta: i64) -> String {
    let current = parse_lab_int(text).unwrap_or(1);
    current.saturating_add(delta).clamp(1, MAX_COIN).to_string()
}

#[component]
pub fn StampLab() -> impl IntoView {
    let c_text = RwSignal::new(String::from("4"));
    let d_text = RwSignal::new(String::from("5"));
    let selected = RwSignal::new(23u64);
    let outcome = Memo::new(move |_| compute(&c_text.get(), &d_text.get()));

    let info = crate::content::s4_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_STAMPS)
        .expect("stamp lab is registered");

    let on_strip_key = move |ev: leptos::ev::KeyboardEvent| {
        let Outcome::Ok(md) = outcome.get_untracked() else {
            return;
        };
        let cur = selected.get_untracked().min(md.last);
        let next = match ev.key().as_str() {
            "ArrowRight" => cur.saturating_add(1),
            "ArrowLeft" => cur.saturating_sub(1),
            "ArrowDown" => cur.saturating_add(10),
            "ArrowUp" => cur.saturating_sub(10),
            "Home" => 0,
            "End" => md.last,
            _ => return,
        };
        ev.prevent_default();
        selected.set(next.min(md.last));
    };

    let results = move || {
        match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="stamps-error" role="alert">{msg}</p>
            <div data-testid="stamps-why">
                <WhyPanel>
                    <p>"Once c < d are coprime values from 1 to 20, the lab shows which amounts are payable, the largest impossible amount F, the base block F + 1, …, F + d, and for a later amount the one earlier case it uses."</p>
                </WhyPanel>
            </div>
        }
        .into_any(),
        Outcome::Ok(md) => {
            let md = *md;
            let sel = selected.get().min(md.last);
            let det = detail(&md, sel);
            let source = det.arrow.map(|(_, m)| m);
            let banner = match md.f {
                Some(f) => format!(
                    "The largest amount that cannot be paid is F = {f} (= {c}·{d} − {c} − {d}). The base block is {s}, …, {e}: {d} consecutive payable amounts.",
                    c = md.c,
                    d = md.d,
                    s = md.start,
                    e = md.end
                ),
                None => format!(
                    "With c = 1 every amount can be paid, so nothing is impossible. The base block is {s}, …, {e} (the {d} amounts below d).",
                    d = md.d,
                    s = md.start,
                    e = md.end
                ),
            };
            let cells = md
                .cells
                .iter()
                .enumerate()
                .map(|(i, cell)| {
                    let n = i as u64;
                    let ok = cell.is_some();
                    let base = n >= md.start && n <= md.end;
                    let is_sel = n == sel;
                    let is_src = source == Some(n);
                    let label = match cell {
                        Some((a, b)) => format!("{n} = {}·{a} + {}·{b}", md.c, md.d),
                        None => format!("{n} cannot be paid"),
                    };
                    let label = format!("{label}{}", if base { ", base block" } else { "" });
                    view! {
                        <button
                            type="button"
                            tabindex="-1"
                            data-testid=format!("stamps-cell-{n}")
                            data-state=if ok { "ok" } else { "impossible" }
                            data-base=if base { "true" } else { "false" }
                            data-selected=if is_sel { "true" } else { "false" }
                            data-source=if is_src { "true" } else { "false" }
                            aria-label=label
                            aria-pressed=if is_sel { "true" } else { "false" }
                            style=cell_style(ok, base, is_sel, is_src)
                            on:click=move |_| selected.set(n)
                        >
                            <span>{n.to_string()}</span>
                            <span aria-hidden="true">{if ok { "✓" } else { "✗" }}</span>
                        </button>
                    }
                })
                .collect_view();
            let arrow = det.arrow.map(|(from, to)| {
                view! {
                    <p
                        data-testid="stamps-arrow"
                        data-from=from.to_string()
                        data-to=to.to_string()
                        role="status"
                    >
                        {format!("Arrow: {from} → {to} (the step uses the earlier case {from} − {} = {to}, not {}).", md.d, from - 1)}
                    </p>
                }
            });
            view! {
                <div class="lab-results">
                    <p data-testid="stamps-banner" role="status">{banner}</p>
                    <p>
                        "Largest impossible amount F = "
                        <strong data-testid="stamps-f">{md.f.map_or_else(|| "none".to_string(), |f| f.to_string())}</strong>
                        ";  base block "
                        <strong
                            data-testid="stamps-block"
                            data-start=md.start.to_string()
                            data-end=md.end.to_string()
                        >
                            {format!("{} … {}", md.start, md.end)}
                        </strong>
                    </p>
                    <p class="lab-note">"Click an amount, or focus the row and use the arrow keys (Home/End, Up/Down jump by 10). Green ✓: payable. Red ✗: impossible. Thick border: base block."</p>
                    <div
                        data-testid="stamps-strip"
                        role="group"
                        tabindex="0"
                        aria-label="Amounts n from 0, use the arrow keys to select one"
                        on:keydown=on_strip_key
                        style="display:flex;flex-wrap:wrap;gap:6px;margin:8px 0;padding:6px;"
                    >
                        {cells}
                    </div>
                    <h4>"Selected amount"</h4>
                    <p data-testid="stamps-selected" data-n=sel.to_string()>
                        {format!("n = {sel}")}
                    </p>
                    <p data-testid="stamps-witness" role="status">{det.witness.clone()}</p>
                    {arrow}
                    <div data-testid="stamps-why">
                        <WhyPanel>
                            <p>{det.why.clone()}</p>
                        </WhyPanel>
                    </div>
                </div>
            }
            .into_any()
        }
    }
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field">
                    <span>"Smaller stamp c (1 to 20)"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="stamps-c"
                        prop:value=move || c_text.get()
                        on:input=move |ev| c_text.set(event_target_value(&ev))
                        on:keydown=move |ev| match ev.key().as_str() {
                            "ArrowUp" => {
                                ev.prevent_default();
                                c_text.set(shift_text(&c_text.get_untracked(), 1));
                            }
                            "ArrowDown" => {
                                ev.prevent_default();
                                c_text.set(shift_text(&c_text.get_untracked(), -1));
                            }
                            _ => {}
                        }
                    />
                </label>
                <label class="field">
                    <span>"Larger stamp d (1 to 20)"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="stamps-d"
                        prop:value=move || d_text.get()
                        on:input=move |ev| d_text.set(event_target_value(&ev))
                        on:keydown=move |ev| match ev.key().as_str() {
                            "ArrowUp" => {
                                ev.prevent_default();
                                d_text.set(shift_text(&d_text.get_untracked(), 1));
                            }
                            "ArrowDown" => {
                                ev.prevent_default();
                                d_text.set(shift_text(&d_text.get_untracked(), -1));
                            }
                            _ => {}
                        }
                    />
                </label>
            </div>
            {results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(c: &str, d: &str) -> Model {
        match compute(c, d) {
            Outcome::Ok(md) => *md,
            Outcome::Error(e) => panic!("unexpected error {e}"),
        }
    }

    #[test]
    fn defaults() {
        let md = ok("4", "5");
        assert_eq!((md.f, md.start, md.end), (Some(11), 12, 16));
        assert!(md.cells[11].is_none());
        let det = detail(&md, 23);
        assert_eq!(det.arrow, Some((23, 18)));
        assert!(det.why.contains("18"));
        assert_eq!(detail(&md, 11).arrow, None);
        assert!(detail(&md, 11).why.contains("Counterexample"));
        assert_eq!(detail(&md, 14).arrow, None);
    }

    #[test]
    fn c_one() {
        let md = ok("1", "7");
        assert_eq!(md.f, None);
        assert_eq!((md.start, md.end), (0, 6));
        assert_eq!(detail(&md, 9).arrow, Some((9, 2)));
    }

    #[test]
    fn every_cell_has_detail() {
        for c in 1..=20 {
            for d in (c + 1)..=20 {
                if let Outcome::Ok(md) = compute(&c.to_string(), &d.to_string()) {
                    for n in 0..=md.last {
                        let _ = detail(&md, n);
                    }
                }
            }
        }
    }

    #[test]
    fn junk_and_bad_pairs_are_messages() {
        for (c, d) in [
            ("", "5"),
            ("abc", "5"),
            ("1e3", "5"),
            ("4", ""),
            ("4", "abc"),
            ("5", "5"),
            ("6", "4"),
            ("4", "6"),
            ("0", "5"),
            ("-3", "5"),
            ("4", "21"),
            ("1234567890123456789012345", "5"),
            ("4", "1234567890123456789012345"),
        ] {
            assert!(matches!(compute(c, d), Outcome::Error(_)), "{c:?} {d:?}");
        }
    }

    #[test]
    fn shifting() {
        assert_eq!(shift_text("abc", 1), "2");
        assert_eq!(shift_text("20", 1), "20");
        assert_eq!(shift_text("1", -1), "1");
    }
}
