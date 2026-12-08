//! Congruence class explorer lab (Notes §3.2, Example 3.2.0.2, p. 68; Definitions 3.2.0.4 and
//! 3.2.0.5, pp. 70–71).
//!
//! Unprefixed test ids: `congruence-result` (`data-verdict` = `none|yes|no`, `data-quotient`,
//! `data-remainder`, `data-a`, `data-b`) and `class-list` (the class of the first picked integer:
//! `data-rep`, `data-members`). Prefix `congruence-explorer`: `-n`, `-n-error`, `-lo`, `-hi`,
//! `-window-error`, `-int-<a>` (each with `data-class` and `data-pick` = `a|b|""`), `-zn`,
//! `-zn-<r>` (`data-rep`, `data-members`), `-reset`, `-why`.

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::content::s3_2::LAB_CONGRUENCE_EXPLORER;
use crate::explorer::{
    compare, members, parse_modulus, parse_window, rep, sentence, show, Comparison,
};

const P: &str = "congruence-explorer";

fn int_id(a: i64) -> String {
    format!("{P}-int-{a}")
}

fn focus_int(a: i64) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document().get_element_by_id(&int_id(a)) {
        if let Ok(el) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}

/// Colour of the class with representative `r` among `n` classes.
fn class_colour(r: i64, n: i64) -> String {
    let hue = (r * 360 / n.max(1) + 20) % 360;
    format!("hsl({hue},65%,84%)")
}

fn list_text(v: &[i64]) -> String {
    v.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

#[component]
pub fn CongruenceExplorer() -> impl IntoView {
    let n_text = RwSignal::new("3".to_string());
    let lo_text = RwSignal::new("-10".to_string());
    let hi_text = RwSignal::new("10".to_string());
    let first = RwSignal::new(None::<i64>);
    let second = RwSignal::new(None::<i64>);

    let modulus = Memo::new(move |_| parse_modulus(&n_text.get()));
    let window = Memo::new(move |_| parse_window(&lo_text.get(), &hi_text.get()));

    // Picks that fall outside the current window are ignored, so a stale pick never reaches the result.
    let in_window = move |x: i64| {
        window
            .get()
            .map(|(lo, hi)| (lo..=hi).contains(&x))
            .unwrap_or(false)
    };
    let first_v = Memo::new(move |_| first.get().filter(|x| in_window(*x)));
    let second_v = Memo::new(move |_| {
        first_v.get()?;
        second.get().filter(|x| in_window(*x))
    });
    // Roving tabindex: only one cell is a tab stop.
    let anchor = RwSignal::new(None::<i64>);

    let pick = move |x: i64| {
        if first_v.get_untracked().is_some() && second_v.get_untracked().is_none() {
            second.set(Some(x));
        } else {
            first.set(Some(x));
            second.set(None);
        }
    };
    let reset = move |_| {
        first.set(None);
        second.set(None);
    };

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let Ok((lo, hi)) = window.get_untracked() else {
            return;
        };
        let Some(cur) = event_target::<leptos::web_sys::HtmlElement>(&ev)
            .get_attribute("data-int")
            .and_then(|s| s.parse::<i64>().ok())
        else {
            return;
        };
        let next = match ev.key().as_str() {
            "ArrowLeft" | "ArrowUp" => cur.saturating_sub(1).max(lo),
            "ArrowRight" | "ArrowDown" => cur.saturating_add(1).min(hi),
            "Home" => lo,
            "End" => hi,
            _ => return,
        };
        ev.prevent_default();
        focus_int(next);
    };

    let info = crate::content::s3_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_CONGRUENCE_EXPLORER)
        .expect("congruence explorer lab is registered");

    let n_error = move || modulus.get().err();
    let window_error = move || window.get().err();

    let grid = move || {
        let (Ok(n), Ok((lo, hi))) = (modulus.get(), window.get()) else {
            return ().into_any();
        };
        let cells = (lo..=hi)
            .map(|x| {
                let r = rep(x, n).unwrap_or(0);
                let which = move || {
                    if first_v.get() == Some(x) {
                        "a"
                    } else if second_v.get() == Some(x) {
                        "b"
                    } else {
                        ""
                    }
                };
                view! {
                    <button
                        type="button"
                        id=int_id(x)
                        data-testid=int_id(x)
                        data-int=x.to_string()
                        data-class=r.to_string()
                        data-pick=which
                        tabindex=move || {
                            let cur = anchor.get().filter(|c| in_window(*c)).unwrap_or(lo);
                            if cur == x { "0" } else { "-1" }
                        }
                        on:focus=move |_| anchor.set(Some(x))
                        aria-pressed=move || (!which().is_empty()).to_string()
                        aria-label=format!("{}, class {} mod {}", show(x as i128), r, n)
                        style=move || format!(
                            "min-width:52px;padding:4px 6px;line-height:1.25;background:{};color:#222;border:{}",
                            class_colour(r, n),
                            if which().is_empty() { "1px solid #bdb9a8" } else { "3px solid #1f3d36" }
                        )
                        on:click=move |_| pick(x)
                    >
                        <strong>{show(x as i128)}</strong>
                        <br />
                        <small>{format!("[{r}]")}</small>
                        {move || { let w = which(); (!w.is_empty()).then(|| view! { <br /><small>{format!("({w})")}</small> }) }}
                    </button>
                }
            })
            .collect_view();
        view! {
            <div role="group" aria-label="Integers in the window, coloured by class"
                data-testid=format!("{P}-window")
                style="display:flex;flex-wrap:wrap;gap:6px;margin:8px 0"
                on:keydown=on_key>
                {cells}
            </div>
        }
        .into_any()
    };

    let zn = move || {
        let (Ok(n), Ok((lo, hi))) = (modulus.get(), window.get()) else {
            return ().into_any();
        };
        let items = (0..n)
            .map(|r| {
                let m = members(r, n, lo, hi);
                let shown = if m.is_empty() {
                    "no element in the window".to_string()
                } else {
                    m.iter().map(|x| show(*x as i128)).collect::<Vec<_>>().join(", ")
                };
                view! {
                    <li data-testid=format!("{P}-zn-{r}") data-rep=r.to_string() data-members=list_text(&m)
                        style=format!("padding:4px 8px;margin:3px 0;border-radius:6px;background:{};color:#222", class_colour(r, n))>
                        <strong>{format!("[{r}]")}</strong>
                        {format!(" = {{ …, {shown}, … }}")}
                    </li>
                }
            })
            .collect_view();
        view! {
            <h4>{format!("ℤ{} has {} classes, with representatives 0 to {}", sub(n), n, n - 1)}</h4>
            <ul style="list-style:none;padding:0;margin:0" data-testid=format!("{P}-zn")>{items}</ul>
        }
        .into_any()
    };

    let result = move || {
        let n = modulus.get().ok();
        let a = first_v.get();
        let b = second_v.get();
        let (verdict, text, quotient, remainder) = match (n, a, b) {
            (None, _, _) => (
                "none",
                "Choose a modulus n first.".to_string(),
                String::new(),
                String::new(),
            ),
            (Some(_), None, _) => (
                "none",
                "Pick an integer a, then an integer b.".to_string(),
                String::new(),
                String::new(),
            ),
            (Some(_), Some(a), None) => (
                "none",
                format!("a = {}. Now pick b.", show(a as i128)),
                String::new(),
                String::new(),
            ),
            (Some(n), Some(a), Some(b)) => match compare(a, b, n) {
                Some(c @ Comparison::Congruent { c: q }) => {
                    ("yes", sentence(a, b, n, &c), q.to_string(), String::new())
                }
                Some(c @ Comparison::NotCongruent { r }) => {
                    ("no", sentence(a, b, n, &c), String::new(), r.to_string())
                }
                None => (
                    "none",
                    "Choose a modulus n first.".to_string(),
                    String::new(),
                    String::new(),
                ),
            },
        };
        view! {
            <p data-testid="congruence-result" data-verdict=verdict data-quotient=quotient data-remainder=remainder
                data-a=a.map(|v| v.to_string()).unwrap_or_default() data-b=b.map(|v| v.to_string()).unwrap_or_default()
                aria-live="polite" style="font-size:1.1rem">
                {text}
            </p>
        }
    };

    let class_panel = move || {
        let n = modulus.get().ok()?;
        let (lo, hi) = window.get().ok()?;
        let a = first_v.get()?;
        let r = rep(a, n)?;
        let m = members(r, n, lo, hi);
        let shown = m
            .iter()
            .map(|x| show(*x as i128))
            .collect::<Vec<_>>()
            .join(", ");
        Some(view! {
            <p data-testid="class-list" data-rep=r.to_string() data-members=list_text(&m)>
                {format!("The class of {} is [{}]; its members in the window: {}.", show(a as i128), r, shown)}
            </p>
        })
    };

    view! {
        <LabFrame info=info>
            <p class="lab-note">
                "Two integers are congruent mod n when their difference is c·n for some integer c. Each integer below shows its class by colour and by the number in brackets, the representative of its class from 0 to n−1."
            </p>
            <div class="controls">
                <label class="field">
                    <span>"Modulus n (1 to 30)"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-n") aria-label="Modulus n"
                        spellcheck="false" prop:value=move || n_text.get()
                        on:input=move |ev| n_text.set(event_target_value(&ev)) />
                </label>
                <label class="field">
                    <span>"Window from"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-lo") aria-label="Window start"
                        spellcheck="false" prop:value=move || lo_text.get()
                        on:input=move |ev| lo_text.set(event_target_value(&ev)) />
                </label>
                <label class="field">
                    <span>"Window to (at most 61 integers)"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-hi") aria-label="Window end"
                        spellcheck="false" prop:value=move || hi_text.get()
                        on:input=move |ev| hi_text.set(event_target_value(&ev)) />
                </label>
            </div>
            {move || n_error().map(|m| view! { <p class="lab-error" role="alert" data-testid=format!("{P}-n-error")>{m}</p> })}
            {move || window_error().map(|m| view! { <p class="lab-error" role="alert" data-testid=format!("{P}-window-error")>{m}</p> })}
            <p class="lab-note">
                "Pick a, then b, by clicking or with Tab, the arrow keys and Space or Enter. A third pick starts over."
                " "
                <button type="button" data-testid=format!("{P}-reset") on:click=reset>"Clear picks"</button>
            </p>
            {grid}
            <div class="lab-results">
                {result}
                {class_panel}
                {zn}
            </div>
            <WhyPanel>
                <p data-testid=format!("{P}-why")>
                    "Looking at a window of integers is evidence, not a proof; the notes prove that congruence mod n is an equivalence relation, so these classes never overlap and together cover every integer. When the integers are not congruent, the remainder of a − b on division by n is not 0, and that is exactly why no integer c fits."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}

fn sub(n: i64) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or(c))
        .collect()
}
