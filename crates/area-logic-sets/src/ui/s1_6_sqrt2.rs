//! Lab "√2 near-miss and descent" (Notes §1.6, Theorem 1.6.0.3).
//!
//! Test ids all start with `sqrt2-near-miss-`: `a`, `b`, `preset-<a>-<b>`, `error`,
//! `reduced`, `value` (the number `a² − 2b²`), `parity`, `verdict`, `chain`, `walk`,
//! `why`, `m`, `m-error`, `m-verdict`, `m-witness`, `m-why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, VerdictLine, WhyPanel};
use leptos::prelude::*;

use super::widgets::BTN_STYLE;
use crate::content::s1_6::{LAB_SQRT2, SECTION};
use crate::engine::rational::{descent, isqrt, near_miss, square_split, NearMiss, Parity};

const P: &str = "sqrt2-near-miss";
/// Largest `m` accepted by the square-root pane.
const M_LIMIT: i64 = 1_000_000_000;

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Outcome {
    Error(String),
    Ok {
        input: (i64, i64),
        miss: NearMiss,
        chain: Vec<(i64, i64)>,
    },
}

enum FieldError {
    NotNumber,
    TooBig,
}

/// Parses a numerator or denominator; digits that do not fit an `i64` are "too big", not "not a number".
fn parse_field(text: &str) -> Result<i64, FieldError> {
    if let Some(n) = parse_lab_int(text) {
        return Ok(n);
    }
    let t = text.trim().replace('\u{2212}', "-");
    let digits = t.strip_prefix(['+', '-']).unwrap_or(&t);
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        Err(FieldError::TooBig)
    } else {
        Err(FieldError::NotNumber)
    }
}

pub(super) fn compute(a_text: &str, b_text: &str) -> Outcome {
    let a = match parse_field(a_text) {
        Ok(a) => a,
        Err(FieldError::TooBig) => {
            return Outcome::Error(
                "The numerator a is too large (keep it within 10^9 in absolute value).".into(),
            )
        }
        Err(FieldError::NotNumber) => {
            return Outcome::Error(
                "The numerator a must be a whole number such as 7 or -3 (digits only).".into(),
            )
        }
    };
    let b = match parse_field(b_text) {
        Ok(b) => b,
        Err(FieldError::TooBig) => {
            return Outcome::Error(
                "The denominator b is too large (keep it within 10^9 in absolute value).".into(),
            )
        }
        Err(FieldError::NotNumber) => {
            return Outcome::Error(
                "The denominator b must be a whole number such as 5 (digits only).".into(),
            )
        }
    };
    match near_miss(a, b) {
        Err(e) => Outcome::Error(e.to_string()),
        Ok(miss) => Outcome::Ok {
            input: (a, b),
            miss,
            chain: descent(a, b),
        },
    }
}

fn par(p: Parity) -> &'static str {
    match p {
        Parity::Even => "even",
        Parity::Odd => "odd",
    }
}

/// Why `p² ≠ 2q²` for a reduced `p/q`, from the parities (never both even).
fn parity_reason(p: Parity, q: Parity) -> &'static str {
    match (p, q) {
        (Parity::Odd, _) => {
            "p is odd, so p² is odd, while 2q² is even: the two sides cannot be equal."
        }
        (Parity::Even, Parity::Odd) => {
            "p is even, so p² is a multiple of 4, while 2q² with q odd leaves remainder 2 when divided by 4: the two sides cannot be equal."
        }
        (Parity::Even, Parity::Even) => "p and q are both even, which lowest terms rules out.",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum RootOutcome {
    Error(String),
    Square { m: i64, k: u64 },
    NotSquare { m: i64, k: u32, s: u32, floor: u64 },
}

pub(super) fn compute_root(text: &str) -> RootOutcome {
    let Some(m) = parse_lab_int(text) else {
        return RootOutcome::Error(
            "m must be a whole number such as 49 or 12 (digits only).".into(),
        );
    };
    if m < 0 {
        return RootOutcome::Error(
            "m must be 0 or more: a negative number has no real square root.".into(),
        );
    }
    if m > M_LIMIT {
        return RootOutcome::Error("That m is too large (keep it at most 10^9).".into());
    }
    let r = isqrt(m as u64);
    if r * r == m as u64 {
        return RootOutcome::Square { m, k: r };
    }
    let (k, s) = square_split(m as u32);
    RootOutcome::NotSquare { m, k, s, floor: r }
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

fn tex_int(n: i64) -> String {
    if n < 0 {
        format!("({n})")
    } else {
        n.to_string()
    }
}

#[component]
pub fn Sqrt2NearMiss() -> impl IntoView {
    let a_text = RwSignal::new(String::from("7"));
    let b_text = RwSignal::new(String::from("5"));
    let m_text = RwSignal::new(String::from("49"));
    let outcome = Memo::new(move |_| compute(&a_text.get(), &b_text.get()));
    let root = Memo::new(move |_| compute_root(&m_text.get()));
    let info = crate::content::s1_6::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_SQRT2)
        .expect("registered");

    let preset = move |a: i64, b: i64| {
        view! {
            <button type="button" style=BTN_STYLE data-testid=format!("{P}-preset-{a}-{b}")
                on:click=move |_| { a_text.set(a.to_string()); b_text.set(b.to_string()); }>
                {format!("{a}/{b}")}
            </button>
        }
    };

    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid=format!("{P}-error") role="alert">{msg}</p>
        }
        .into_any(),
        Outcome::Ok { input, miss, chain } => {
            let (p, q) = (miss.reduced.num, miss.reduced.den);
            let v = miss.a2_minus_2b2;
            let reduced_tex = miss.reduced.to_tex();
            let value_tex = format!("{}^2 - 2 \\cdot {}^2 = {}", tex_int(p), tex_int(q), v);
            let shown_reduced = if input.0 != p || input.1 != q {
                format!(
                    "{}/{} reduces to {}/{} (divide both by their gcd, and make the denominator positive).",
                    input.0, input.1, p, q
                )
            } else {
                format!("{}/{} is already in lowest terms.", p, q)
            };
            let chain_view = if chain.len() > 1 {
                let steps = chain
                    .iter()
                    .map(|(x, y)| format!("({x}, {y})"))
                    .collect::<Vec<_>>()
                    .join(" → ");
                format!("Halving while both are even: {steps}. Both entries are even only while the fraction is not yet in lowest terms.")
            } else {
                "Neither halving step applies: the entries are not both even.".to_string()
            };
            let side = if v < 0 { "below 2" } else { "above 2" };
            let walk = view! {
                <ol data-testid=format!("{P}-walk")>
                    <li>"Pretend that "<Math tex=format!("\\left(\\tfrac{{a}}{{b}}\\right)^2 = 2") />" with "<Math tex="\\gcd(a,b)=1" />", so "<Math tex="a^2 = 2b^2" />"."</li>
                    <li>"Then "<Math tex="a^2" />" is even, so "<Math tex="a" />" is even (Exercise 1.5.1.11): "<Math tex="a = 2\\ell" />"."</li>
                    <li>"Then "<Math tex="4\\ell^2 = 2b^2" />", so "<Math tex="b^2 = 2\\ell^2" />" is even, and "<Math tex="b" />" is even too."</li>
                    <li>"Both are even, so "<Math tex="\\gcd(a,b) \\ge 2" />", contradicting "<Math tex="\\gcd(a,b)=1" />"."</li>
                </ol>
            };
            view! {
                <div class="lab-results">
                    <p data-testid=format!("{P}-reduced")>{shown_reduced}" As a fraction: "<Math tex=reduced_tex />"."</p>
                    <p>"The near miss: "
                        <strong data-testid=format!("{P}-value")>{v.to_string()}</strong>
                        ", that is "<Math tex=value_tex />"."</p>
                    <p data-testid=format!("{P}-parity")>
                        {format!("Parity: numerator {}, denominator {}.", par(miss.parity_a), par(miss.parity_b))}
                    </p>
                    <p data-testid=format!("{P}-chain")>{chain_view}</p>
                    <VerdictLine testid=format!("{P}-verdict")>
                        {format!("The square of {}/{} lands {} (p² − 2q² = {}, so it differs from 2 by {}/{}); it is never equal to 2.", p, q, side, v, v.unsigned_abs(), q * q)}
                    </VerdictLine>
                    <WhyPanel>
                        <div data-testid=format!("{P}-why")>
                            <p>{parity_reason(miss.parity_a, miss.parity_b)}
                                " So the number "<Math tex="p^2 - 2q^2" />" is never 0, here it is "<strong>{v.to_string()}</strong>"."</p>
                            <p>"For any fraction at all this is the content of Theorem 1.6.0.3 (Notes §"{SECTION}", p. 44), proved by contradiction:"</p>
                            {walk}
                        </div>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    let root_results = move || {
        match root.get() {
        RootOutcome::Error(msg) => view! {
            <p class="lab-error" data-testid=format!("{P}-m-error") role="alert">{msg}</p>
        }
        .into_any(),
        RootOutcome::Square { m, k } => view! {
            <div class="lab-results">
                <VerdictLine testid=format!("{P}-m-verdict")>
                    {format!("√{m} is rational.")}
                </VerdictLine>
                <p>"Witness: "<strong data-testid=format!("{P}-m-witness")>{k.to_string()}</strong>
                    ", because "<Math tex=format!("{k}^2 = {m}") />"."</p>
                <WhyPanel><p data-testid=format!("{P}-m-why")>
                    {format!("{m} is a perfect square, so its square root is the whole number {k}, which is the fraction {k}/1.")}
                </p></WhyPanel>
            </div>
        }
        .into_any(),
        RootOutcome::NotSquare { m, k, s, floor } => {
            let next = floor + 1;
            let wit = if k > 1 {
                format!("{m} = {k}² · {s}, so √{m} = {k}√{s}")
            } else {
                format!("{m} is squarefree (no square factor above 1)")
            };
            view! {
                <div class="lab-results">
                    <VerdictLine testid=format!("{P}-m-verdict")>
                        {format!("√{m} is irrational.")}
                    </VerdictLine>
                    <p>"Witness: "<strong data-testid=format!("{P}-m-witness")>{wit}</strong>"."</p>
                    <WhyPanel><p data-testid=format!("{P}-m-why")>
                        {format!("{m} lies strictly between the consecutive squares {floor}² = {} and {next}² = {}, so it is not a perfect square, and a positive integer has a rational square root only if it is a perfect square.", floor * floor, next * next)}
                    </p></WhyPanel>
                </div>
            }
            .into_any()
        }
    }
    };

    view! {
        <LabFrame info=info>
            <h4>"Near misses of 2"</h4>
            <div class="controls">
                <label class="field"><span>"Numerator a"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-a")
                        prop:value=move || a_text.get()
                        on:input=move |ev| a_text.set(event_target_value(&ev)) /></label>
                <label class="field"><span>"Denominator b"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-b")
                        prop:value=move || b_text.get()
                        on:input=move |ev| b_text.set(event_target_value(&ev)) /></label>
            </div>
            <p class="lab-note">"Presets: "
                {preset(3, 2)} " " {preset(7, 5)} " " {preset(17, 12)} " " {preset(41, 29)}
                " " {preset(14, 10)}</p>
            {results}
            <h4>"Is √m rational?"</h4>
            <div class="controls">
                <label class="field"><span>"Whole number m"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-m")
                        prop:value=move || m_text.get()
                        on:input=move |ev| m_text.set(event_target_value(&ev)) /></label>
            </div>
            {root_results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_miss_cases() {
        match compute("7", "5") {
            Outcome::Ok { miss, .. } => assert_eq!(miss.a2_minus_2b2, -1),
            o => panic!("{o:?}"),
        }
        match compute("14", "10") {
            Outcome::Ok { miss, chain, .. } => {
                assert_eq!((miss.reduced.num, miss.reduced.den), (7, 5));
                assert_eq!(chain, vec![(14, 10), (7, 5)]);
            }
            o => panic!("{o:?}"),
        }
    }

    #[test]
    fn junk_never_panics() {
        for s in [
            "",
            "abc",
            "1e3",
            "99999999999",
            "123456789012345678901234",
            "-",
            "−3",
            "0",
        ] {
            for t in ["", "0", "abc", "5", "-0", "9223372036854775807"] {
                let _ = compute(s, t);
                let _ = compute_root(s);
                let _ = compute_root(t);
            }
        }
        assert!(matches!(compute("1", "0"), Outcome::Error(_)));
        assert!(matches!(compute("99999999999", "1"), Outcome::Error(_)));
        assert!(matches!(compute_root("-4"), RootOutcome::Error(_)));
    }

    #[test]
    fn roots() {
        assert_eq!(compute_root("49"), RootOutcome::Square { m: 49, k: 7 });
        assert_eq!(
            compute_root("12"),
            RootOutcome::NotSquare {
                m: 12,
                k: 2,
                s: 3,
                floor: 3
            }
        );
        assert_eq!(compute_root("0"), RootOutcome::Square { m: 0, k: 0 });
        assert_eq!(compute_root("1000000000"), compute_root("1000000000"));
    }
}
