//! Division explorer lab (Notes §1.3, Theorem 1.3.0.1).
//!
//! Test ids: inputs `div-a` (m), `div-b` (n); outputs `div-q`, `div-r`,
//! `div-identity`; number line `number-line`; error `div-error`; extension
//! badge `div-ext-badge` (only for n < 0); remainder status
//! `division-explorer-cond`; "Try your own (q, r)": inputs `div-try-q`,
//! `div-try-r`, button `division-explorer-check`, verdict `div-try-result`.

use dm_ui_kit::svg::{NumberLine, Point, Span, Tick};
use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::engine::division::{check_pair, divide, multiples_around};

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
    if n == 0 {
        return Outcome::Error(
            "The Division Algorithm in the notes requires n > 0; n = 0 is not allowed.".to_string(),
        );
    }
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

    let try_q = RwSignal::new(String::new());
    let try_r = RwSignal::new(String::new());
    // Snapshot of the (q', r') texts taken when Check is pressed.
    let checked: RwSignal<Option<(String, String)>> = RwSignal::new(None);
    let run_check = move || checked.set(Some((try_q.get_untracked(), try_r.get_untracked())));
    let on_enter = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" {
            run_check();
        }
    };

    let info = crate::content::labs::div_explorer::info();

    let try_result = move || {
        let (qt, rt) = checked.get()?;
        let msg = |text: String| {
            view! { <p class="lab-error" data-testid="div-try-result" role="alert">{text}</p> }
                .into_any()
        };
        let (Some(m), Some(n)) = (parse_lab_int(&m_text.get()), parse_lab_int(&n_text.get()))
        else {
            return Some(msg(
                "Fix m and n above first: both must be whole numbers.".to_string()
            ));
        };
        if n == 0 {
            return Some(msg(
                "The Division Algorithm in the notes requires n > 0; n = 0 is not allowed."
                    .to_string(),
            ));
        }
        let (Some(q), Some(r)) = (parse_lab_int(&qt), parse_lab_int(&rt)) else {
            return Some(msg(
                "Enter whole numbers for q′ and r′, for example 3 and 2.".to_string(),
            ));
        };
        let c = check_pair(m, n, q, r);
        let value = i128::from(n) * i128::from(q) + i128::from(r);
        let abs_n = i128::from(n).abs();
        let word = |ok: bool| if ok { "holds ✓" } else { "fails ✗" };
        let identity = if c.identity {
            format!("m = n·q′ + r′ holds ✓ ({m} = {value})")
        } else {
            format!("m = n·q′ + r′ fails ✗ (n·q′ + r′ = {value}, but m = {m})")
        };
        let nonneg = format!("0 ≤ r′ {} (r′ = {r})", word(c.r_nonneg));
        let below = format!("r′ < {abs_n} {} (r′ = {r})", word(c.r_below_n));
        let verdict = if c.all() {
            "All three conditions hold, so (q′, r′) is a valid pair; by uniqueness it is the quotient and remainder."
        } else {
            "Not a valid pair: at least one condition fails."
        };
        Some(
            view! {
                <div data-testid="div-try-result" role="status" aria-live="polite">
                    <ul>
                        <li data-testid="div-try-identity">{identity}</li>
                        <li data-testid="div-try-nonneg">{nonneg}</li>
                        <li data-testid="div-try-below">{below}</li>
                    </ul>
                    <p><strong>{verdict}</strong></p>
                </div>
            }
            .into_any(),
        )
    };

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
                    <p class="lab-note" data-testid="div-ext-badge">
                        <strong style="background:var(--warm-soft);border:1px solid var(--warm-line);border-radius:6px;padding:1px 8px;margin-right:8px;color:var(--ink);">
                            "Beyond the notes (ext)"
                        </strong>
                        "The notes state the theorem only for n > 0. For a negative divisor this lab uses the natural extension: 0 ≤ r < |n|."
                    </p>
                }
            });
            let lower = i128::from(n) * i128::from(q);
            let upper = lower + abs_n;
            let wide = m.to_string().len().max(n.to_string().len()) > 8;
            let reach: u8 = if wide { 1 } else { 2 };
            let big = is_big(m, n);
            let ticks: Vec<Tick> = multiples_around(m, n, reach)
                .unwrap_or_default()
                .into_iter()
                .zip(-i64::from(reach)..)
                .map(|(value, k)| Tick {
                    value,
                    label: if big {
                        symbolic_label(k)
                    } else {
                        abbrev(value)
                    },
                    sublabel: if big {
                        String::new()
                    } else {
                        let j = value / i128::from(n);
                        format!("n·{}", abbrev_paren(j))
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
                    <p
                        role="status"
                        aria-label="Remainder condition holds"
                        data-testid="division-explorer-cond"
                    >
                        "Remainder condition: " <Math tex=cond_tex />
                        <span aria-hidden="true">" ✓"</span>
                        <span class="lab-note">" (holds for this r)"</span>
                    </p>
                    {extension}
                    <NumberLine
                        lo=lo
                        hi=hi
                        ticks=ticks
                        spans=vec![Span { from: lower, to: i128::from(m), label: if big { "r".to_string() } else { format!("r = {r}") } }]
                        points=vec![Point { value: i128::from(m), label: if big { "m".to_string() } else { format!("m = {m}") } }]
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
            <h4>"Try your own (q, r)"</h4>
            <p class="lab-note">
                "Propose a quotient q′ and remainder r′ for the m and n above, then press Check (or Enter in either field)."
            </p>
            <div class="controls">
                <label class="field">
                    <span>"Your quotient q′"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="div-try-q"
                        on:input=move |ev| try_q.set(event_target_value(&ev))
                        on:keydown=on_enter
                    />
                </label>
                <label class="field">
                    <span>"Your remainder r′"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="div-try-r"
                        on:input=move |ev| try_r.set(event_target_value(&ev))
                        on:keydown=on_enter
                    />
                </label>
                <button class="primary" data-testid="division-explorer-check" on:click=move |_| run_check()>
                    "Check"
                </button>
            </div>
            {try_result}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn huge_inputs_get_distinct_symbolic_labels() {
        assert!(is_big(i64::MAX, 2));
        assert!(!is_big(1_000_000, 7));
        let labels: Vec<String> = (-1..=2).map(symbolic_label).collect();
        let mut dedup = labels.clone();
        dedup.sort();
        dedup.dedup();
        assert_eq!(dedup.len(), labels.len());
        assert!(matches!(
            compute("9223372036854775807", "2"),
            Outcome::Ok { .. }
        ));
    }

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
        assert!(matches!(
            compute("7", "-3"),
            Outcome::Ok { q: -2, r: 1, .. }
        ));
        match compute("7", "0") {
            Outcome::Error(e) => assert!(e.contains("requires n > 0")),
            Outcome::Ok { .. } => panic!("n = 0 must be an error"),
        }
    }
}

/// True when the numbers are too large for readable tick labels.
fn is_big(m: i64, n: i64) -> bool {
    i128::from(m).abs() > 1_000_000 || i128::from(n).abs() > 1_000_000
}

/// Symbolic tick label for the multiple `n·q + k·|n|` (k = 0 is the multiple n·q at or below m).
fn symbolic_label(k: i64) -> String {
    match k {
        0 => "n·q".to_string(),
        1 => "n·q + |n|".to_string(),
        k if k > 0 => format!("n·q + {k}|n|"),
        -1 => "n·q − |n|".to_string(),
        k => format!("n·q − {}|n|", -k),
    }
}

/// Short tick label: plain up to 8 characters, else scientific (e.g. -9.22e18).
fn abbrev(v: i128) -> String {
    let s = v.to_string();
    if s.len() <= 8 {
        return s;
    }
    let (sign, digits) = match s.strip_prefix('-') {
        Some(d) => ("-", d),
        None => ("", s.as_str()),
    };
    format!(
        "{sign}{}.{}e{}",
        &digits[..1],
        &digits[1..3],
        digits.len() - 1
    )
}

fn abbrev_paren(v: i128) -> String {
    let a = abbrev(v);
    if v < 0 {
        format!("({a})")
    } else {
        a
    }
}
