//! Bézout certificate lab (Notes §1.3, Corollary 1.3.0.2; Definition 1.1.0.11).
//!
//! Test ids: inputs `bezout-m`, `bezout-n`; outputs `bezout-d`, `bezout-s`,
//! `bezout-t`, `bezout-identity`; common divisors `bezout-divisors` (items
//! `bezout-divisor`, the largest also `bezout-max`); more pairs
//! `bezout-family` (rows `bezout-pair`); error `bezout-error`; divisor-list
//! message `bezout-divisors-note`. Exercise 1.3.1.2 mode: inputs `bezout-p`,
//! `bezout-q`, result `bezout-one`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::engine::bezout::{bezout_family, common_divisors, ext_gcd, solvable_one};

const NEED_INTS: &str =
    "Enter whole numbers, for example 84 and 36 (numbers up to about 9.2 × 10^18 in size).";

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
    view! { <Bezout /> }.into_any()
}

#[component]
pub fn Bezout() -> impl IntoView {
    // Uncontrolled inputs: only the initial value attribute is set.
    let m_text = RwSignal::new(String::from("84"));
    let n_text = RwSignal::new(String::from("36"));
    let p_text = RwSignal::new(String::from("8"));
    let q_text = RwSignal::new(String::from("15"));
    let info = crate::content::labs::bezout::info();

    let results = move || {
        let (Some(m), Some(n)) = (parse_lab_int(&m_text.get()), parse_lab_int(&n_text.get()))
        else {
            return view! { <p class="lab-error" data-testid="bezout-error" role="alert">{NEED_INTS}</p> }
                .into_any();
        };
        let b = match ext_gcd(m, n) {
            Ok(b) => b,
            Err(e) => {
                return view! { <p class="lab-error" data-testid="bezout-error" role="alert">{e.message()}</p> }
                    .into_any();
            }
        };
        let (am, an) = (i128::from(m), i128::from(n));
        let p1 = b.s.checked_mul(am);
        let p2 = b.t.checked_mul(an);
        let value = p1.zip(p2).and_then(|(x, y)| x.checked_add(y));
        let ok = value == Some(b.d);
        let plain = format!(
            "{} = {}·{} + {}·{}",
            b.d,
            paren(b.s),
            paren(am),
            paren(b.t),
            paren(an)
        );
        let tex = format!(
            r"{} = {} \cdot {} + {} \cdot {}",
            b.d,
            paren(b.s),
            paren(am),
            paren(b.t),
            paren(an)
        );
        let check = match (p1, p2, value) {
            (Some(x), Some(y), Some(v)) => format!(
                "Check: {}·{} + {}·{} = {} + {} = {} {}",
                paren(b.s),
                paren(am),
                paren(b.t),
                paren(an),
                paren(x),
                paren(y),
                v,
                if ok { "= d ✓" } else { "≠ d ✗" }
            ),
            _ => String::from(
                "Check: the products are too large to display; the identity holds exactly (computed with the algorithm's own certificate).",
            ),
        };
        let neg_note = (m < 0 || n < 0).then(|| {
            view! {
                <p class="lab-note" data-testid="bezout-neg-note">
                    "For negative numbers we use gcd(|m|, |n|), as in Corollary 1.3.0.2; this goes beyond the notes' definition for positive numbers, and the divisors listed are the positive ones."
                </p>
            }
        });

        let divisors = match common_divisors(m, n) {
            Ok(list) => {
                let max = list.last().copied();
                let items = list
                    .iter()
                    .map(|&c| {
                        let is_max = Some(c) == max;
                        let style = if is_max {
                            "display:inline-block;min-width:1.8em;text-align:center;padding:2px 8px;margin:2px 4px;border:3px solid var(--ok);border-radius:999px;font-weight:700;"
                        } else {
                            "display:inline-block;min-width:1.8em;text-align:center;padding:2px 8px;margin:2px 4px;border:1px solid var(--muted);border-radius:999px;"
                        };
                        view! {
                            <li style="display:inline;list-style:none;">
                                <span
                                    style=style
                                    data-testid=if is_max { "bezout-max" } else { "bezout-divisor" }
                                    data-max=is_max.to_string()
                                >
                                    {c.to_string()}
                                </span>
                                {is_max.then(|| view! { <span>" (greatest)"</span> })}
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <h4>"Common divisors of " {m} " and " {n}</h4>
                    <ul data-testid="bezout-divisors" aria-label="Common positive divisors, the greatest is ringed" style="padding:0;margin:0 0 8px 0;">
                        {items}
                    </ul>
                    <p class="lab-note">
                        "The ringed one is the greatest common divisor. By Definition 1.1.0.11 the gcd is a common divisor that is at least as large as every other one, so it is the ringed number, " {b.d.to_string()} ". The identity above is the certificate from Corollary 1.3.0.2: it shows that every common divisor divides d."
                    </p>
                }
                .into_any()
            }
            Err(e) => view! {
                <p class="lab-note" data-testid="bezout-divisors-note">{e.message()}</p>
            }
            .into_any(),
        };

        let rows = (1..=5i64)
            .map(|k| {
                let (s, t) = bezout_family(&b, m, n, k);
                let v = s
                    .checked_mul(am)
                    .zip(t.checked_mul(an))
                    .and_then(|(x, y)| x.checked_add(y));
                let good = v.is_none_or(|x| x == b.d);
                let text = match v {
                    Some(v) => format!(
                        "{}·{} + {}·{} = {}",
                        paren(s),
                        paren(am),
                        paren(t),
                        paren(an),
                        v
                    ),
                    None => String::from(
                        "(products too large to display; the identity still holds, see Why)",
                    ),
                };
                view! {
                    <tr data-testid="bezout-pair">
                        <td>{k}</td>
                        <td>{s.to_string()}</td>
                        <td>{t.to_string()}</td>
                        <td>{text}
                            {match v { Some(_) if good => " ✓", Some(_) => " ✗", None => "" }}</td>
                    </tr>
                }
            })
            .collect_view();

        let why = format!(
            "Run Euclid's algorithm on |{m}| and |{n}|, keeping track of how each remainder is a combination of the two numbers; the last non-zero remainder is d = {}. Then the pair (s, t) = ({}, {}) gives {}. It is not the only pair: replacing (s, t) by (s + k·n/d, t − k·m/d) changes s·m by k·m·n/d and t·n by the same amount in the other direction, so the sum stays d.",
            b.d, b.s, b.t, plain
        );

        view! {
            <div class="lab-results">
                <p>
                    "d = gcd(" {m} ", " {n} ") = " <strong data-testid="bezout-d">{b.d.to_string()}</strong>
                    ", s = " <strong data-testid="bezout-s">{b.s.to_string()}</strong>
                    ", t = " <strong data-testid="bezout-t">{b.t.to_string()}</strong>
                </p>
                <p style="overflow-wrap:anywhere;">"Identity: " <span data-testid="bezout-identity">{plain}</span></p>
                <div style="width:0;min-width:100%;overflow-x:auto;"><Math tex=tex display=true /></div>
                <p role="status" data-testid="bezout-check" style="overflow-wrap:anywhere;">{check}</p>
                {neg_note}
                {divisors}
                <h4>"Five more pairs (s, t)"</h4>
                <p class="lab-note">"The pair is not unique: for each whole number k, (s + k·n/d, t − k·m/d) works too."</p>
                <div style="width:0;min-width:100%;overflow-x:auto;"><table style="border-collapse:separate;border-spacing:16px 3px;text-align:left;" data-testid="bezout-family" aria-label="More Bézout pairs">
                    <thead><tr><th>"k"</th><th>"s"</th><th>"t"</th><th>"s·m + t·n"</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table></div>
                <WhyPanel><p>{why}</p></WhyPanel>
            </div>
        }
        .into_any()
    };

    let one = move || {
        let (Some(p), Some(q)) = (parse_lab_int(&p_text.get()), parse_lab_int(&q_text.get()))
        else {
            return view! { <p class="lab-error" data-testid="bezout-one" role="alert">{NEED_INTS}</p> }
                .into_any();
        };
        match solvable_one(p, q) {
            Err(e) => view! { <p class="lab-error" data-testid="bezout-one" role="alert">{e.message()}</p> }
                .into_any(),
            Ok(Some((s, t))) => view! {
                <p data-testid="bezout-one" role="status">
                    "Yes: " {format!("1 = {}·{} + {}·{}", paren(s), paren(p), paren(t), paren(q))}
                    ", because gcd(" {p} ", " {q} ") = 1."
                </p>
            }
            .into_any(),
            Ok(None) => {
                let d = ext_gcd(p, q).map(|b| b.d).unwrap_or(0);
                view! {
                    <p data-testid="bezout-one" role="status">
                        "No: every number " {format!("s·{p} + t·{q}")} " is a multiple of gcd(" {p} ", " {q} ") = " {d.to_string()}
                        ", so it can never equal 1."
                    </p>
                }
                .into_any()
            }
        }
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field">
                    <span>"First number m"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="bezout-m"
                        value="84"
                        on:input=move |ev| m_text.set(event_target_value(&ev))
                    />
                </label>
                <label class="field">
                    <span>"Second number n"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="bezout-n"
                        value="36"
                        on:input=move |ev| n_text.set(event_target_value(&ev))
                    />
                </label>
            </div>
            {results}
            <h4>"Can 1 be written as s·p + t·q?"</h4>
            <p class="lab-note">"A solvability check in the spirit of Notes §1.3, Exercise 1.3.1.2 (p. 26): try two non-zero integers."</p>
            <div class="controls">
                <label class="field">
                    <span>"Number p"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="bezout-p"
                        value="8"
                        on:input=move |ev| p_text.set(event_target_value(&ev))
                    />
                </label>
                <label class="field">
                    <span>"Number q"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="bezout-q"
                        value="15"
                        on:input=move |ev| q_text.set(event_target_value(&ev))
                    />
                </label>
            </div>
            {one}
        </LabFrame>
    }
}
