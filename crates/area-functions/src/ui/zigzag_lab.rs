//! Lab `fn-zigzag` (Notes §5.3, Lemma 5.3.0.6 and Prop 5.3.0.7, pp. 117-120): the zigzag path
//! through the array `a_ij`, a position <-> cell converter, and the listing of Q.
//! All mathematics is in `crate::engine::zigzag`; this file only parses, formats and draws.

use std::collections::HashSet;
use std::time::Duration;

use dm_ui_kit::{LabFrame, RichText, WhyPanel};
use leptos::prelude::*;

use crate::content::s5_3::{section, LAB_ZIGZAG};
use crate::engine::zigzag::{cell, path, position, q_entry, q_listing, Rat};

const N: u64 = 6;
/// Position of the last cell of the 6x6 grid to be reached (the cell (6, 6) has position 61).
const MAX_STEP: usize = 61;

fn rat_text(q: Rat) -> String {
    if q.den == 1 {
        q.num.to_string()
    } else {
        format!("{}/{}", q.num, q.den)
    }
}

/// Parse a coordinate typed by the user; `Err` carries the message to show.
fn parse_num(s: &str, max: u64, what: &str) -> Result<u64, String> {
    let t = s.trim();
    match t.parse::<u64>() {
        Ok(v) if (1..=max).contains(&v) => Ok(v),
        _ => Err(format!("{what}: enter a whole number from 1 to {max}.")),
    }
}

/// Text for the (row, column) -> position converter.
fn pos_text(i: &str, j: &str) -> Result<String, String> {
    let i = parse_num(i, 1_000_000, "Row")?;
    let j = parse_num(j, 1_000_000, "Column")?;
    position(i, j)
        .map(|p| format!("position {p}"))
        .ok_or_else(|| {
            "That cell's position is above 1000000000000, the largest this lab computes."
                .to_string()
        })
}

/// Text for the position -> cell converter.
fn cell_text(p: &str) -> Result<String, String> {
    let p = parse_num(p, 1_000_000_000_000, "Position")?;
    cell(p)
        .map(|(i, j)| format!("cell a({i}, {j})"))
        .ok_or_else(|| "That position is out of range.".to_string())
}

/// What the grid shows in the cell (i, j): its label, its zigzag position, and (in Q mode)
/// whether its value already appeared earlier on the path.
#[derive(Debug, Clone, PartialEq)]
struct Cell {
    label: String,
    pos: u64,
    repeat: bool,
}

fn grid_cells(rational: bool) -> Vec<Vec<Cell>> {
    let mut seen: HashSet<Rat> = HashSet::new();
    let mut repeat_at: HashSet<u64> = HashSet::new();
    if rational {
        for p in 1..=MAX_STEP as u64 {
            if let Some((i, j)) = cell(p) {
                if let Some(q) = q_entry(i, j) {
                    if !seen.insert(q) {
                        repeat_at.insert(p);
                    }
                }
            }
        }
    }
    (1..=N)
        .map(|i| {
            (1..=N)
                .map(|j| {
                    let pos = position(i, j).unwrap_or(0);
                    let label = if rational {
                        q_entry(i, j).map(rat_text).unwrap_or_default()
                    } else {
                        format!("a{i}{j}")
                    };
                    Cell {
                        label,
                        pos,
                        repeat: repeat_at.contains(&pos),
                    }
                })
                .collect()
        })
        .collect()
}

fn step_text(t: usize) -> String {
    if t == 0 {
        return "Step 0: press Next to start.".to_string();
    }
    match path(t).last() {
        Some(&(i, j)) if i <= N && j <= N => format!("Step {t}: cell a({i}, {j})."),
        Some(&(i, j)) => format!("Step {t}: cell a({i}, {j}) (outside the 6x6 picture)."),
        None => format!("Step {t}."),
    }
}

fn q_list_text(k: &str) -> Result<String, String> {
    let k = parse_num(k, 200, "Count")?;
    Ok(q_listing(k as usize)
        .iter()
        .map(|(q, _)| rat_text(*q))
        .collect::<Vec<_>>()
        .join(", "))
}

fn schedule(t: RwSignal<usize>, playing: RwSignal<bool>, generation: RwSignal<u64>, g: u64) {
    set_timeout(
        move || {
            // The lab may have been left (signals disposed) while a tick was pending.
            if !playing.try_get_untracked().unwrap_or(false)
                || generation.try_get_untracked() != Some(g)
            {
                return;
            }
            match t.try_get_untracked() {
                Some(cur) if cur < MAX_STEP => {
                    t.update(|x| *x += 1);
                    schedule(t, playing, generation, g);
                }
                _ => playing.set(false),
            }
        },
        Duration::from_millis(500),
    );
}

#[component]
pub fn ZigzagLab() -> impl IntoView {
    let t = RwSignal::new(0usize);
    let rational = RwSignal::new(false);
    let playing = RwSignal::new(false);
    let generation = RwSignal::new(0u64);
    let row = RwSignal::new(String::from("2"));
    let col = RwSignal::new(String::from("3"));
    let pos_in = RwSignal::new(String::from("8"));
    let count = RwSignal::new(String::from("14"));

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_ZIGZAG)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_ZIGZAG,
            title: "Zigzag",
            description: "",
        });

    let next = move || t.update(|x| *x = (*x + 1).min(MAX_STEP));
    let back = move || t.update(|x| *x = x.saturating_sub(1));
    let pause = move || {
        playing.set(false);
        generation.update(|g| *g += 1);
    };
    let play = move || {
        if playing.get_untracked() {
            pause();
            return;
        }
        if t.get_untracked() >= MAX_STEP {
            t.set(0);
        }
        generation.update(|g| *g += 1);
        playing.set(true);
        schedule(t, playing, generation, generation.get_untracked());
    };

    let grid = move || {
        let cells = grid_cells(rational.get());
        let now = t.get();
        let cur = path(now).last().copied();
        let rows = cells
            .iter()
            .enumerate()
            .map(|(ri, r)| {
                let tds = r
                    .iter()
                    .enumerate()
                    .map(|(ci, c)| {
                        let visited = c.pos as usize <= now && now > 0;
                        let is_cur = cur == Some((ri as u64 + 1, ci as u64 + 1));
                        let style = format!(
                            "text-align:center;padding:5px 9px;min-width:3.2em;border:1px solid var(--line);{}{}{}",
                            if visited { "background:var(--accent-soft);color:var(--ink);" } else { "" },
                            if is_cur { "outline:3px solid var(--accent, #2563eb);font-weight:700;" } else { "" },
                            if c.repeat { "color:var(--muted);text-decoration:line-through;" } else { "" },
                        );
                        view! {
                            <td data-testid="zz-cell" data-pos=c.pos.to_string()
                                data-visited=if visited { "true" } else { "false" }
                                data-current=if is_cur { "true" } else { "false" }
                                data-repeat=if c.repeat { "true" } else { "false" }
                                style=style>
                                <span>{c.label.clone()}</span>
                                {visited.then(|| view! { <sub style="font-size:0.7em">{c.pos}</sub> })}
                            </td>
                        }
                    })
                    .collect_view();
                view! { <tr><th scope="row">{ri + 1}</th>{tds}</tr> }
            })
            .collect_view();
        let head = (1..=N)
            .map(|c| view! { <th scope="col">{c}</th> })
            .collect_view();
        view! {
            <table data-testid="zz-grid" style="border-collapse:collapse;margin:8px 0">
                <thead><tr><th></th>{head}</tr></thead>
                <tbody>{rows}</tbody>
            </table>
        }
    };

    view! {
        <LabFrame info=info>
            <div class="controls" role="group" aria-label="Mode">
                <button type="button" data-testid="zz-mode-plain"
                    aria-pressed=move || if rational.get() { "false" } else { "true" }
                    class=move || if rational.get() { "" } else { "primary" }
                    on:click=move |_| rational.set(false)>"Plain a_ij"</button>
                <button type="button" data-testid="zz-mode-q"
                    aria-pressed=move || if rational.get() { "true" } else { "false" }
                    class=move || if rational.get() { "primary" } else { "" }
                    on:click=move |_| rational.set(true)>"ℚ mode"</button>
            </div>
            <div class="controls">
                <button type="button" data-testid="zz-back" on:click=move |_| back()>"Back"</button>
                <button type="button" data-testid="zz-next" on:click=move |_| next()>"Next"</button>
                <button type="button" data-testid="zz-play" on:click=move |_| play()>
                    {move || if playing.get() { "Pause" } else { "Play" }}
                </button>
                <button type="button" data-testid="zz-reset" on:click=move |_| { pause(); t.set(0); }>"Reset"</button>
            </div>
            <p class="lab-note">"Click the picture, then use the arrow keys: Right or Down for the next step, Left or Up to go back."</p>
            <div data-testid="zz-keys" tabindex="0" role="group" aria-label="Zigzag grid (arrow keys step along the path)"
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    // Leave browser shortcuts (Cmd+R, Alt+Left, ...) alone.
                    if ev.ctrl_key() || ev.meta_key() || ev.alt_key() { return; }
                    match ev.key().as_str() {
                        "ArrowRight" | "ArrowDown" => { ev.prevent_default(); next(); }
                        "ArrowLeft" | "ArrowUp" => { ev.prevent_default(); back(); }
                        _ => {}
                    }
                }>
                {grid}
            </div>
            <p class="verdict" id="zz-step" data-testid="zz-step" role="status" aria-live="polite">
                {move || step_text(t.get())}
            </p>
            <p class="lab-note">{move || if rational.get() {
                "Cell (m, j) holds entry j of row m of the list 0, 1/m, -1/m, 2/m, -2/m, … A struck-out grey value already appeared earlier on the path, so we skip it (our choice)."
            } else {
                "Cell a(i, j) is row i, column j; the small number is its place on the path."
            }}</p>
            <div class="controls" role="group" aria-label="Converter">
                <label class="field"><span>"Row i"</span>
                    <input id="zz-i" data-testid="zz-i" type="text" inputmode="numeric" autocomplete="off"
                        prop:value=move || row.get()
                        on:input=move |ev| row.set(event_target_value(&ev)) /></label>
                <label class="field"><span>"Column j"</span>
                    <input id="zz-j" data-testid="zz-j" type="text" inputmode="numeric" autocomplete="off"
                        prop:value=move || col.get()
                        on:input=move |ev| col.set(event_target_value(&ev)) /></label>
                <p class="verdict" data-testid="zz-position" role="status" aria-live="polite">
                    {move || match pos_text(&row.get(), &col.get()) { Ok(s) | Err(s) => s }}
                </p>
            </div>
            <div class="controls" role="group" aria-label="Converter back">
                <label class="field"><span>"Position n"</span>
                    <input id="zz-n" data-testid="zz-n" type="text" inputmode="numeric" autocomplete="off"
                        prop:value=move || pos_in.get()
                        on:input=move |ev| pos_in.set(event_target_value(&ev)) /></label>
                <p class="verdict" data-testid="zz-cellout" role="status" aria-live="polite">
                    {move || match cell_text(&pos_in.get()) { Ok(s) | Err(s) => s }}
                </p>
            </div>
            {move || rational.get().then(|| view! {
                <div class="controls" role="group" aria-label="Listing of Q">
                    <label class="field"><span>"Show this many values of ℚ"</span>
                        <input id="zz-k" data-testid="zz-k" type="text" inputmode="numeric" autocomplete="off"
                            prop:value=move || count.get()
                            on:input=move |ev| count.set(event_target_value(&ev)) /></label>
                    <p class="verdict" data-testid="zz-qlist" role="status" aria-live="polite">
                        {move || match q_list_text(&count.get()) { Ok(s) | Err(s) => s }}
                    </p>
                </div>
            })}
            <WhyPanel>
                <RichText text="Walking the array along its anti-diagonals $i + j = 2, 3, 4, \\dots$ reaches every cell after finitely many steps, so the cell $a_{ij}$ gets one natural number. For $\\mathbb Q$ the entries are the fractions on the rows; skipping a value already seen (our choice) makes the list free of repeats." />
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_texts() {
        assert_eq!(pos_text("2", "3").unwrap(), "position 8");
        assert_eq!(cell_text("8").unwrap(), "cell a(2, 3)");
        assert!(pos_text("0", "3").is_err());
        assert!(pos_text("x", "").is_err());
        assert!(cell_text("-4").is_err());
        assert_eq!(
            q_list_text("14").unwrap(),
            "0, 1, 1/2, -1, 2, -1/2, 1/3, 1/4, -1/3, -2, 3, 2/3, -1/4, 1/5"
        );
        assert!(q_list_text("201").is_err());
        assert_eq!(step_text(0), "Step 0: press Next to start.");
        assert_eq!(step_text(2), "Step 2: cell a(1, 2).");
    }

    #[test]
    fn grid_marks_repeats() {
        let g = grid_cells(true);
        // (1,1) = 0 is first; (2,1) = 0 again is a repeat.
        assert!(!g[0][0].repeat);
        assert!(g[1][0].repeat);
        assert!(grid_cells(false).iter().flatten().all(|c| !c.repeat));
    }
}
