//! Division explorer lab (Notes §1.3, Theorem 1.3.0.1).
//!
//! Test ids: inputs `div-a`, `div-b`; outputs `div-q`, `div-r`,
//! `div-identity`; number line `number-line`; error `div-error`.

use dm_ui_kit::svg::{NumberLine, Point, Span, Tick};
use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::engine::division::{divide, multiples_around};

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Ok { m: i64, n: i64, q: i64, r: i64 },
    Error(String),
}

fn compute(m_text: &str, n_text: &str) -> Outcome {
    let (Some(m), Some(n)) = (parse_lab_int(m_text), parse_lab_int(n_text)) else {
        return Outcome::Error(
            "Enter whole numbers for m and n, for example 17 and 5 (numbers up to about 9.2 × 10^18 in size)."
                .to_string(),
        );
    };
    match divide(m, n) {
        Ok(d) => Outcome::Ok {
            m,
            n,
            q: d.q,
            r: d.r,
        },
        Err(e) => Outcome::Error(e.message().to_string()),
    }
}

/// `-3` in parentheses when negative, for products like `5·(-3)`.
fn paren(x: impl Into<i128>) -> String {
    let x = x.into();
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <DivisionExplorer /> }.into_any()
}

#[component]
pub fn DivisionExplorer() -> impl IntoView {
    // Uncontrolled inputs (initial value attribute only): binding the value
    // to a signal would wipe partial entries such as "-".
    let m_text = RwSignal::new(String::from("17"));
    let n_text = RwSignal::new(String::from("5"));
    let outcome = Memo::new(move |_| compute(&m_text.get(), &n_text.get()));

    let info = crate::content::labs::div_explorer::info();

    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="div-error" role="alert">{msg}</p>
        }
        .into_any(),
        Outcome::Ok { m, n, q, r } => {
            let plain = format!("{m} = {n}·{} + {r}", paren(q));
            let tex = format!(r"{m} = {} \cdot {} + {r}", paren(n), paren(q));
            let abs_n = i128::from(n).abs();
            let cond_tex = format!(r"0 \le {r} < {abs_n}");
            let extension = (n < 0).then(|| {
                view! {
                    <p class="lab-note">
                        "The notes state the theorem for n > 0. For a negative divisor this lab uses the natural extension 0 ≤ r < |n|."
                    </p>
                }
            });
            let lower = i128::from(n) * i128::from(q);
            let upper = lower + abs_n;
            let ticks: Vec<Tick> = multiples_around(m, n, 2)
                .unwrap_or_default()
                .into_iter()
                .zip(-2i64..)
                .map(|(value, k)| Tick {
                    value,
                    label: value.to_string(),
                    sublabel: if n > 0 {
                        format!("{n}·{}", paren(i128::from(q) + i128::from(k)))
                    } else {
                        format!("{}·{}", paren(n), paren(i128::from(q) - i128::from(k)))
                    },
                    strong: k == 0,
                })
                .collect();
            let (lo, hi) = (
                ticks.first().map_or(lower, |t| t.value),
                ticks.last().map_or(upper, |t| t.value),
            );
            let why = format!(
                "The multiples of {n} nearest to {m} are {lower} and {upper}. The theorem takes the one at or below m: n·q = {lower}, so q = {q}. What is left over is r = m − n·q = {m} − {} = {r}, and 0 ≤ {r} < {abs_n} as required.",
                paren(lower)
            );
            view! {
                <div class="lab-results">
                    <p>
                        "quotient q = " <strong data-testid="div-q">{q}</strong>
                        ", remainder r = " <strong data-testid="div-r">{r}</strong>
                    </p>
                    <p>"Identity: " <span data-testid="div-identity">{plain}</span></p>
                    <Math tex=tex display=true />
                    <p>"Remainder condition: " <Math tex=cond_tex /> " ✓"</p>
                    {extension}
                    <NumberLine
                        lo=lo
                        hi=hi
                        ticks=ticks
                        spans=vec![Span { from: lower, to: i128::from(m), label: format!("r = {r}") }]
                        points=vec![Point { value: i128::from(m), label: format!("m = {m}") }]
                        testid="number-line"
                        label=format!("Number line: m = {m} lies {r} to the right of the multiple {lower} of n")
                    />
                    <WhyPanel>
                        <p>{why}</p>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field">
                    <span>"Dividend m"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="div-a"
                        value="17"
                        on:input=move |ev| m_text.set(event_target_value(&ev))
                    />
                </label>
                <label class="field">
                    <span>"Divisor n"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="div-b"
                        value="5"
                        on:input=move |ev| n_text.set(event_target_value(&ev))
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

    #[test]
    fn compute_never_panics() {
        assert_eq!(
            compute("17", "5"),
            Outcome::Ok {
                m: 17,
                n: 5,
                q: 3,
                r: 2
            }
        );
        assert!(matches!(compute("x", "5"), Outcome::Error(_)));
        assert!(matches!(compute("", ""), Outcome::Error(_)));
        assert!(matches!(compute("5", "0"), Outcome::Error(_)));
        assert!(matches!(
            compute("-9223372036854775808", "-1"),
            Outcome::Error(_)
        ));
        assert!(matches!(compute("1e3", "2"), Outcome::Error(_)));
    }
}
