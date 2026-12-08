//! Division algorithm by well-ordering lab (Notes §4.1.1, Theorem 4.1.1.3).
//!
//! Test ids (prefix `division-by-well-ordering-`): `m`, `n` (inputs), `error`,
//! `q`, `r`, `identity`, `chips` (`chip-<value>`, the least one has
//! `data-least="true"`), `witness-x`, `witness-value`, `witness`, `checks`, `why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_1_1::LAB_DIVISION;
use crate::engine::common::EngineError;
use crate::engine::divalg::{div_alg, nonempty_witness, s_elements};

/// How many elements of `S` the lab lists.
const CHIPS: usize = 7;

#[derive(Debug, Clone, PartialEq)]
struct Model {
    m: i128,
    n: i128,
    q: i128,
    r: i128,
    /// `(x, m - n x)`, ascending from the least element.
    elements: Vec<(i128, i128)>,
    witness: (i128, i128),
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Ok(Box<Model>),
}

fn engine_message(e: EngineError) -> String {
    format!("This pair is too large to work with exactly ({e}). Try smaller numbers.")
}

/// True when the text is an optionally signed run of digits (so only its size is the problem).
fn is_integer_text(text: &str) -> bool {
    let t = text.trim();
    let t = t.strip_prefix(['+', '-', '\u{2212}']).unwrap_or(t);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

fn too_large(name: &str) -> String {
    format!("{name} is too large: use a whole number with absolute value below 9 \u{d7} 10^18 so the exact arithmetic stays safe.")
}

fn compute(m_text: &str, n_text: &str) -> Outcome {
    let Some(m) = parse_lab_int(m_text) else {
        return Outcome::Error(if is_integer_text(m_text) {
            too_large("m")
        } else {
            "Enter m as a whole number (it may be negative or zero), for example -17.".to_string()
        });
    };
    let Some(n) = parse_lab_int(n_text) else {
        return Outcome::Error(if is_integer_text(n_text) {
            too_large("n")
        } else {
            "Enter n as a positive whole number, for example 5.".to_string()
        });
    };
    let (m, n) = (i128::from(m), i128::from(n));
    if n == 0 {
        return Outcome::Error(
            "n = 0 is not allowed: the Division Algorithm needs n > 0 (dividing by 0 makes no sense).".to_string(),
        );
    }
    if n < 0 {
        return Outcome::Error(format!(
            "n = {n} is negative: the Division Algorithm here needs n > 0. Choose a positive n."
        ));
    }
    let built = (|| {
        let (q, r) = div_alg(m, n)?;
        let elements = s_elements(m, n, CHIPS)?;
        let witness = nonempty_witness(m, n)?;
        Ok((q, r, elements, witness))
    })();
    match built {
        Ok((q, r, elements, witness)) => Outcome::Ok(Box::new(Model {
            m,
            n,
            q,
            r,
            elements,
            witness,
        })),
        Err(e) => Outcome::Error(engine_message(e)),
    }
}

fn paren(v: i128) -> String {
    if v < 0 {
        format!("({v})")
    } else {
        v.to_string()
    }
}

fn why_text(md: &Model) -> String {
    let (x, v) = md.witness;
    format!(
        "S is not empty: the witness x = −|m| = {x} gives m − n·x = {v} ≥ 0, so S has at least one element, and well-ordering gives a least one, r = {r} (at x = q = {q}). \
         It is less than n: if r ≥ n, then r − n = m − n·(q + 1) would also be in S and smaller than r. \
         Here r − n = {rn} is {verdict}.",
        r = md.r,
        q = md.q,
        rn = md.r - md.n,
        verdict = "negative, so it is not in S, and nothing smaller than r is left in S"
    )
}

fn shift_text(text: &str, delta: i64, lowest: i64, default: i64) -> String {
    let current = parse_lab_int(text).unwrap_or(default);
    current.saturating_add(delta).max(lowest).to_string()
}

#[component]
pub fn DivisionByWellOrdering() -> impl IntoView {
    let m_text = RwSignal::new(String::from("-17"));
    let n_text = RwSignal::new(String::from("5"));
    let outcome = Memo::new(move |_| compute(&m_text.get(), &n_text.get()));

    let info = crate::content::s4_1_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_DIVISION)
        .expect("division lab is registered");

    let results = move || {
        match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="division-by-well-ordering-error" role="alert">{msg}</p>
            <div data-testid="division-by-well-ordering-why">
                <WhyPanel>
                    <p>"Once m is any integer and n is positive, the lab shows the set S = {m − n·x ≥ 0}, its least element r, and why S cannot be empty."</p>
                </WhyPanel>
            </div>
        }
        .into_any(),
        Outcome::Ok(md) => {
            let md = *md;
            let identity = format!(
                r"{} = {} \cdot {} + {}",
                md.m,
                md.n,
                paren(md.q),
                md.r
            );
            let chips = md
                .elements
                .iter()
                .enumerate()
                .map(|(i, (x, v))| {
                    let least = i == 0;
                    let style = if least {
                        "display:inline-flex;flex-direction:column;align-items:center;min-width:56px;padding:6px 10px;border:3px solid var(--accent);border-radius:999px;background:var(--accent-soft);font-weight:700;"
                    } else {
                        "display:inline-flex;flex-direction:column;align-items:center;min-width:56px;padding:6px 10px;border:1px solid var(--line);border-radius:999px;"
                    };
                    view! {
                        <li
                            data-testid=format!("division-by-well-ordering-chip-{v}")
                            data-least=if least { "true" } else { "false" }
                            style=style
                        >
                            <span>{v.to_string()}</span>
                            <span class="lab-note">{format!("x = {x}")}</span>
                            {least.then(|| view! { <span class="lab-note">"least"</span> })}
                        </li>
                    }
                })
                .collect_view();
            let (wx, wv) = md.witness;
            let checks = format!(
                "m = n·q + r: {} = {}·{} + {} ✓;  0 ≤ r < n: 0 ≤ {} < {} ✓",
                md.m,
                md.n,
                paren(md.q),
                md.r,
                md.r,
                md.n
            );
            let why = why_text(&md);
            view! {
                <div class="lab-results">
                    <p>
                        "quotient q = " <strong data-testid="division-by-well-ordering-q">{md.q.to_string()}</strong>
                        ", remainder r = " <strong data-testid="division-by-well-ordering-r">{md.r.to_string()}</strong>
                    </p>
                    <div data-testid="division-by-well-ordering-identity">
                        <Math tex=identity display=true />
                    </div>
                    <p data-testid="division-by-well-ordering-checks" role="status">{checks}</p>
                    <h4>"The set S (smallest elements, each from x = q, q − 1, …)"</h4>
                    <ol
                        data-testid="division-by-well-ordering-chips"
                        aria-label="Smallest elements of S"
                        style="display:flex;gap:8px;flex-wrap:wrap;list-style:none;padding:0;margin:8px 0;"
                    >
                        {chips}
                    </ol>
                    <p data-testid="division-by-well-ordering-witness">
                        "Starting witness (S is not empty): x = "
                        <strong data-testid="division-by-well-ordering-witness-x">{wx.to_string()}</strong>
                        " = −|m|, with m − n·x = "
                        <strong data-testid="division-by-well-ordering-witness-value">{wv.to_string()}</strong>
                        " ≥ 0."
                    </p>
                    <div data-testid="division-by-well-ordering-why">
                        <WhyPanel>
                            <p>{why}</p>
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
                    <span>"Dividend m (any integer)"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="division-by-well-ordering-m"
                        prop:value=move || m_text.get()
                        on:input=move |ev| m_text.set(event_target_value(&ev))
                        on:keydown=move |ev| match ev.key().as_str() {
                            "ArrowUp" => {
                                ev.prevent_default();
                                m_text.set(shift_text(&m_text.get_untracked(), 1, i64::MIN, 0));
                            }
                            "ArrowDown" => {
                                ev.prevent_default();
                                m_text.set(shift_text(&m_text.get_untracked(), -1, i64::MIN, 0));
                            }
                            _ => {}
                        }
                    />
                </label>
                <label class="field">
                    <span>"Divisor n (positive)"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="division-by-well-ordering-n"
                        prop:value=move || n_text.get()
                        on:input=move |ev| n_text.set(event_target_value(&ev))
                        on:keydown=move |ev| match ev.key().as_str() {
                            "ArrowUp" => {
                                ev.prevent_default();
                                n_text.set(shift_text(&n_text.get_untracked(), 1, 1, 1));
                            }
                            "ArrowDown" => {
                                ev.prevent_default();
                                n_text.set(shift_text(&n_text.get_untracked(), -1, 1, 1));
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

    fn ok(m: &str, n: &str) -> Model {
        match compute(m, n) {
            Outcome::Ok(md) => *md,
            Outcome::Error(e) => panic!("unexpected error {e}"),
        }
    }

    #[test]
    fn huge_integers_get_a_too_large_message() {
        for (m, n) in [
            ("1234567890123456789012345", "5"),
            ("-1234567890123456789012345", "5"),
            ("7", "1234567890123456789012345"),
        ] {
            match compute(m, n) {
                Outcome::Error(msg) => assert!(msg.contains("too large"), "{msg}"),
                Outcome::Ok(_) => panic!("expected error"),
            }
        }
        match compute("abc", "5") {
            Outcome::Error(msg) => assert!(msg.contains("whole number")),
            Outcome::Ok(_) => panic!("expected error"),
        }
    }

    #[test]
    fn negative_dividend() {
        let md = ok("-17", "5");
        assert_eq!((md.q, md.r), (-4, 3));
        assert_eq!(md.elements[0], (-4, 3));
        assert_eq!(md.witness, (-17, 68));
        assert!(why_text(&md).contains("68"));
    }

    #[test]
    fn edges() {
        assert_eq!((ok("0", "7").q, ok("0", "7").r), (0, 0));
        assert_eq!(ok("9", "1").r, 0);
        assert_eq!(ok("−7", "3").r, 2);
    }

    #[test]
    fn junk_and_bad_divisors_are_messages() {
        for (m, n) in [
            ("", "5"),
            ("abc", "5"),
            ("1e3", "5"),
            ("5", ""),
            ("5", "abc"),
            ("5", "0"),
            ("5", "-3"),
            ("1234567890123456789012345", "5"),
            ("5", "1234567890123456789012345"),
            (" ", "+"),
        ] {
            assert!(matches!(compute(m, n), Outcome::Error(_)), "{m:?} {n:?}");
        }
    }

    #[test]
    fn i64_extremes_never_panic() {
        for m in ["9223372036854775807", "-9223372036854775808", "0"] {
            for n in ["1", "9223372036854775807", "2"] {
                match compute(m, n) {
                    Outcome::Ok(md) => {
                        let _ = why_text(&md);
                    }
                    Outcome::Error(_) => {}
                }
            }
        }
    }

    #[test]
    fn shifting() {
        assert_eq!(shift_text("abc", 1, 1, 1), "2");
        assert_eq!(shift_text("1", -1, 1, 1), "1");
        assert_eq!(shift_text("-3", -1, i64::MIN, 0), "-4");
    }
}
