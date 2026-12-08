//! Lab `fn-diagonal` (Notes §5.3, Thm 5.3.0.9, p. 120): from any finite list of rows, build a
//! row `y` that is on none of them, and check it row by row. All mathematics is in
//! `crate::engine::diagonal`; this file only parses, formats and draws.

use dm_ui_kit::{LabFrame, RichText, WhyPanel};
use leptos::html::Textarea;
use leptos::prelude::*;

use crate::content::s5_3::{section, LAB_DIAGONAL};
use crate::engine::diagonal::{
    certificate, diagonal_binary, diagonal_decimal, parse_rows, DiagError,
};

const SAMPLE_DEC: &str = "0.1234\n0.5555\n0.9090\n0.0000";
const SAMPLE_BIN: &str = "0101\n1111\n0000\n1010";
const EXAMPLE_DEC: &str = "0.1000\n0.0999…";
const EXAMPLE_BIN: &str = "1000\n0111";

/// Everything the page shows for one valid input.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    binary: bool,
    rows: Vec<Vec<u8>>,
    y: Vec<u8>,
    headline: String,
    cert: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct Shown {
    model: Option<Model>,
    error: Option<String>,
}

fn digits_text(d: &[u8]) -> String {
    d.iter().map(|x| x.to_string()).collect()
}

/// The text of a new row made from `y` (a terminating decimal, or a 0-1 string).
fn row_text(binary: bool, y: &[u8]) -> String {
    if binary {
        digits_text(y)
    } else {
        format!("0.{}", digits_text(y))
    }
}

/// Pure input-to-outcome function. Never panics.
fn compute(text: &str, binary: bool) -> Result<Model, String> {
    let fail = |e: DiagError| {
        if binary {
            e.message_binary()
        } else {
            e.message()
        }
    };
    let rows = parse_rows(text, binary).map_err(fail)?;
    let y = if binary {
        diagonal_binary(&rows)
    } else {
        diagonal_decimal(&rows)
    }
    .map_err(fail)?;
    let cert = certificate(&rows, &y)
        .into_iter()
        .map(|(n, d, yn)| {
            let len = rows.get(n - 1).map_or(0, |r| r.len());
            let pad = if n > len { " (a padded zero)" } else { "" };
            format!("y differs from x{n} in digit {n}: x{n} has {d}{pad}, y has {yn}.")
        })
        .collect();
    let lead = if binary { "" } else { "0." };
    let headline = format!("y = {lead}{}… is not on your list.", digits_text(&y));
    Ok(Model {
        binary,
        rows,
        y,
        headline,
        cert,
    })
}

#[component]
pub fn DiagonalLab() -> impl IntoView {
    let binary = RwSignal::new(false);
    let text = RwSignal::new(String::from(SAMPLE_DEC));
    let seed = RwSignal::new(0u64);
    let area = NodeRef::<Textarea>::new();

    let set_text = move |t: &str| {
        text.set(t.to_string());
        if let Some(el) = area.get() {
            el.set_value(t);
        }
    };

    let shown = Memo::new(
        move |_: Option<&Shown>| match compute(&text.get(), binary.get()) {
            Ok(m) => Shown {
                model: Some(m),
                error: None,
            },
            Err(e) => Shown {
                model: None,
                error: Some(e),
            },
        },
    );

    let set_mode = move |b: bool| {
        if binary.get_untracked() != b {
            binary.set(b);
            set_text(if b { SAMPLE_BIN } else { SAMPLE_DEC });
        }
    };

    let random = move |_| {
        seed.update(|s| *s += 1);
        let mut rng = dm_kit::Rng::new(0xD1A6_0000 + seed.get_untracked() * 7919);
        let b = binary.get_untracked();
        let n = rng.range(3, 6) as usize;
        let lines: Vec<String> = (0..n)
            .map(|_| {
                let len = rng.range(2, 6) as usize;
                let ds: Vec<u8> = (0..len)
                    .map(|_| rng.range(0, if b { 1 } else { 9 }) as u8)
                    .collect();
                row_text(b, &ds)
            })
            .collect();
        set_text(&lines.join("\n"));
    };

    let add_y = move |_| {
        let sh = shown.get_untracked();
        if sh.error.is_some() {
            return;
        }
        if let Some(m) = sh.model {
            let mut t = text.get_untracked().trim_end().to_string();
            t.push('\n');
            t.push_str(&row_text(m.binary, &m.y));
            set_text(&t);
        }
    };

    let example = move |_| {
        set_text(if binary.get_untracked() {
            EXAMPLE_BIN
        } else {
            EXAMPLE_DEC
        })
    };

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_DIAGONAL)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_DIAGONAL,
            title: "Diagonal game",
            description: "",
        });

    let grid = move || {
        let m = shown.get().model?;
        let k = m.y.len();
        let head = (1..=k)
            .map(|c| view! { <th scope="col">{c}</th> })
            .collect_view();
        let body = m
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let cells = (0..k)
                    .map(|c| {
                        let pad = c >= r.len();
                        let d = r.get(c).copied().unwrap_or(0);
                        let diag = c == i;
                        view! {
                            <td data-diag=diag.to_string() data-pad=pad.to_string()
                                style=format!("text-align:center;padding:3px 8px;{}{}",
                                    if diag { "background:var(--warm-soft);color:var(--ink);font-weight:700;" } else { "" },
                                    if pad { "color:var(--muted);" } else { "" })>{d}</td>
                        }
                    })
                    .collect_view();
                view! { <tr><th scope="row">{format!("x{}", i + 1)}</th>{cells}</tr> }
            })
            .collect_view();
        let ycells = m
            .y
            .iter()
            .map(|d| {
                view! { <td data-ycell="true" style="text-align:center;padding:3px 8px;font-weight:700;border-top:2px solid var(--ink)">{*d}</td> }
            })
            .collect_view();
        Some(view! {
            <p class="lab-note">"Rows and their first digits; the diagonal is highlighted, padded zeros are grey."</p>
            <table data-testid="diag-grid" style="border-collapse:collapse;margin:8px 0">
                <thead><tr><th></th>{head}</tr></thead>
                <tbody>{body}<tr><th scope="row" style="border-top:2px solid var(--ink)">"y"</th>{ycells}</tr></tbody>
            </table>
        })
    };

    view! {
        <LabFrame info=info>
            <div class="controls" role="group" aria-label="Mode">
                <button type="button" data-testid="diag-mode-decimal"
                    aria-pressed=move || if binary.get() { "false" } else { "true" }
                    class=move || if binary.get() { "" } else { "primary" }
                    on:click=move |_| set_mode(false)>"Decimal (as in the notes)"</button>
                <button type="button" data-testid="diag-mode-binary"
                    aria-pressed=move || if binary.get() { "true" } else { "false" }
                    class=move || if binary.get() { "primary" } else { "" }
                    on:click=move |_| set_mode(true)>"Binary (variant)"</button>
            </div>
            <label class="field"><span>"Rows (one number per line)"</span>
                <textarea id="diag-rows" data-testid="diag-rows" rows="6" node_ref=area
                    style="width:min(100%,360px);font-family:monospace;font-size:1.05rem;padding:7px 10px;border:1px solid var(--line);border-radius:8px"
                    aria-describedby="diag-error"
                    aria-invalid=move || if shown.get().error.is_some() { "true" } else { "false" }
                    autocomplete="off" spellcheck="false"
                    prop:value=SAMPLE_DEC
                    on:input=move |ev| text.set(event_target_value(&ev))></textarea></label>
            <p class="lab-note">{move || if binary.get() {
                "Binary mode treats each row as an infinite 0-1 sequence (not as a real number's binary expansion, which need not be unique)."
            } else {
                "Write each row as 0. followed by digits; a short row is read with trailing zeros, and a trailing … (or ...) repeats the last digit forever. The number 1 is entered as 0.999… (or just 1)."
            }}</p>
            <div class="controls">
                <button type="button" data-testid="diag-random" on:click=random>"Random list"</button>
                <button type="button" data-testid="diag-add" on:click=add_y>"Add y's first digits to the list"</button>
                <button type="button" data-testid="diag-example" on:click=example>"Example 0.1000… / 0.0999…"</button>
            </div>
            {move || shown.get().error.map(|msg| view! {
                <p class="lab-error" id="diag-error" data-testid="diag-error" role="alert">{msg}</p>
            })}
            <p class="verdict" id="diag-result" data-testid="diag-result" role="status" aria-live="polite">
                {move || shown.get().model.map(|m| m.headline).unwrap_or_default()}
            </p>
            {grid}
            <div class="lab-results" id="diag-cert" data-testid="diag-cert">
                {move || shown.get().model.map(|m| m.cert.into_iter()
                    .map(|l| view! { <p data-testid="diag-cert-line">{l}</p> }).collect_view())}
            </div>
            <WhyPanel>
                {move || if binary.get() {
                    view! { <RichText text="Digit $n$ of $y$ is the opposite bit of digit $n$ of the $n$-th row (0 becomes 1 and 1 becomes 0), so $y$ differs from every row in at least one place and cannot equal any row. Rows are compared as 0-1 sequences." /> }
                } else {
                    view! { <RichText text="Digit $n$ of $y$ is chosen to differ from digit $n$ of the $n$-th row, so $y$ cannot equal any row. Using only the digits 1 to 8 keeps $y$ away from the two-expansion trap ($0.1000\\ldots = 0.0999\\ldots$). All later digits of $y$ are 5 (our choice)." /> }
                }}
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_texts() {
        let m = compute(SAMPLE_DEC, false).expect("valid");
        assert_eq!(m.headline, "y = 0.5455… is not on your list.");
        assert_eq!(
            m.cert[1],
            "y differs from x2 in digit 2: x2 has 5, y has 4."
        );
        let mut t = SAMPLE_DEC.to_string();
        t.push_str("\n0.5455");
        assert_eq!(
            compute(&t, false).expect("ok").headline,
            "y = 0.54555… is not on your list."
        );
        assert_eq!(
            compute("0.1234\n0.12a4", false).unwrap_err(),
            "Line 2: use the form 0.1234 (digits only after the point)."
        );
        assert_eq!(
            compute(SAMPLE_BIN, true).expect("ok").headline,
            "y = 1011… is not on your list."
        );
    }

    #[test]
    fn junk_never_panics() {
        for t in [
            "",
            "\n\n",
            "abc",
            "0.",
            "0.1\n",
            "1e3",
            "0.9999999999999999999999999999999999999999999",
        ] {
            let _ = compute(t, false);
            let _ = compute(t, true);
        }
    }
}
