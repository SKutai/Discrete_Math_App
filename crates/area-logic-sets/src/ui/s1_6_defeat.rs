//! Lab "Defeat the candidate" (Notes §1.6, Propositions 1.6.0.4 and 1.6.0.2).
//!
//! Pane 1: propose a "smallest positive" fraction; the lab halves it and shows the chain.
//! Pane 2: pick `q = a/b ≠ 0`, pretend `√2·q = r/s`, and the lab solves for `√2`.
//!
//! Test ids all start with `defeat-candidate-`. Pane 1: `n`, `d`, `preset-<n>-<d>`,
//! `error`, `reduced`, `half`, `chain`, `rounds`, `verdict`, `why`. Pane 2: `qa`, `qb`,
//! `r`, `s`, `q-preset-<a>-<b>-<r>-<s>`, `q-error`, `q-expr`, `solved`, `q-near`,
//! `q-verdict`, `q-why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, VerdictLine, WhyPanel};
use leptos::prelude::*;

use super::widgets::BTN_STYLE;
use crate::content::s1_6::{LAB_DEFEAT, SECTION};
use crate::engine::defeat::{
    challenge, halving_chain, pretend_product, reduction_gcd, Challenge, DefeatError, Pretend,
};
use crate::engine::rational::{Frac, Parity};

const P: &str = "defeat-candidate";

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

/// One integer field: the message names the field and says what is wrong.
fn field(name: &str, text: &str) -> Result<i64, String> {
    if let Some(n) = parse_lab_int(text) {
        return Ok(n);
    }
    let t = text.trim().replace('\u{2212}', "-");
    let digits = t.strip_prefix(['+', '-']).unwrap_or(&t);
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        Err(format!(
            "{name} is too large (keep it within 10^9 in absolute value)."
        ))
    } else {
        Err(format!(
            "{name} must be a whole number such as 7 or -3 (digits only)."
        ))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CandOutcome {
    Error(String),
    Ok {
        input: (i64, i64),
        win: Challenge,
        rounds: Vec<Frac>,
    },
}

pub(super) fn compute_candidate(n_text: &str, d_text: &str) -> CandOutcome {
    let n = match field("The numerator", n_text) {
        Ok(v) => v,
        Err(e) => return CandOutcome::Error(e),
    };
    let d = match field("The denominator", d_text) {
        Ok(v) => v,
        Err(e) => return CandOutcome::Error(e),
    };
    let c = match Frac::new(n, d) {
        Ok(c) => c,
        Err(e) => return CandOutcome::Error(e.to_string()),
    };
    match (challenge(c), halving_chain(c, 4)) {
        (Ok(win), Ok(rounds)) => CandOutcome::Ok {
            input: (n, d),
            win,
            rounds,
        },
        (Err(e), _) | (_, Err(e)) => CandOutcome::Error(e.to_string()),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum PretendOutcome {
    Error(String),
    Ok(Pretend),
}

pub(super) fn compute_pretend(a: &str, b: &str, r: &str, s: &str) -> PretendOutcome {
    let vals = [
        field("The numerator a", a),
        field("The denominator b", b),
        field("The numerator r", r),
        field("The denominator s", s),
    ];
    let mut nums = [0i64; 4];
    for (slot, v) in nums.iter_mut().zip(vals) {
        match v {
            Ok(x) => *slot = x,
            Err(e) => return PretendOutcome::Error(e),
        }
    }
    match pretend_product(nums[0], nums[1], nums[2], nums[3]) {
        Ok(p) => PretendOutcome::Ok(p),
        Err(e @ (DefeatError::QIsZero | DefeatError::ZeroB | DefeatError::ZeroS)) => {
            PretendOutcome::Error(e.to_string())
        }
        Err(e) => PretendOutcome::Error(e.to_string()),
    }
}

fn par(p: Parity) -> &'static str {
    match p {
        Parity::Even => "even",
        Parity::Odd => "odd",
    }
}

fn tex_int(n: i128) -> String {
    if n < 0 {
        format!("({n})")
    } else {
        n.to_string()
    }
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

#[component]
pub fn DefeatTheCandidate() -> impl IntoView {
    let n_text = RwSignal::new(String::from("1"));
    let d_text = RwSignal::new(String::from("1000"));
    let a_text = RwSignal::new(String::from("3"));
    let b_text = RwSignal::new(String::from("4"));
    let r_text = RwSignal::new(String::from("5"));
    let s_text = RwSignal::new(String::from("6"));
    let cand = Memo::new(move |_| compute_candidate(&n_text.get(), &d_text.get()));
    let pret = Memo::new(move |_| {
        compute_pretend(&a_text.get(), &b_text.get(), &r_text.get(), &s_text.get())
    });
    let info = crate::content::s1_6::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_DEFEAT)
        .expect("registered");

    let preset = move |n: i64, d: i64| {
        view! {
            <button type="button" style=BTN_STYLE data-testid=format!("{P}-preset-{n}-{d}")
                on:click=move |_| { n_text.set(n.to_string()); d_text.set(d.to_string()); }>
                {format!("{n}/{d}")}
            </button>
        }
    };
    let qpreset = move |a: i64, b: i64, r: i64, s: i64| {
        view! {
            <button type="button" style=BTN_STYLE data-testid=format!("{P}-q-preset-{a}-{b}-{r}-{s}")
                on:click=move |_| {
                    a_text.set(a.to_string()); b_text.set(b.to_string());
                    r_text.set(r.to_string()); s_text.set(s.to_string());
                }>
                {format!("q = {a}/{b}, r/s = {r}/{s}")}
            </button>
        }
    };

    let cand_results = move || match cand.get() {
        CandOutcome::Error(msg) => view! {
            <p class="lab-error" data-testid=format!("{P}-error") role="alert">{msg}</p>
        }
        .into_any(),
        CandOutcome::Ok { input, win, rounds } => {
            let c = win.candidate;
            let h = win.challenger;
            let reduced = if input.0 != c.num || input.1 != c.den {
                format!(
                    "{}/{} is {} in lowest terms.",
                    input.0,
                    input.1,
                    c.to_text()
                )
            } else {
                format!("Your candidate is {}.", c.to_text())
            };
            let chain_tex = format!("0 < {} < {}", h.to_tex(), c.to_tex());
            let rounds_tex = rounds
                .iter()
                .map(|f| f.to_tex())
                .collect::<Vec<_>>()
                .join(r" \;>\; ");
            let half_tex = format!(r"\frac{{{}}}{{2}} = {}", c.to_tex(), h.to_tex());
            let diff_tex = format!("{} - {} = {}", c.to_tex(), h.to_tex(), h.to_tex());
            view! {
                <div class="lab-results">
                    <p data-testid=format!("{P}-reduced")>{reduced}</p>
                    <p>"The challenger is the half: "
                        <strong data-testid=format!("{P}-half")>{h.to_text()}</strong>
                        ", since "<Math tex=half_tex />"."</p>
                    <p data-testid=format!("{P}-chain")>
                        "The chain: "<Math tex=chain_tex />", so "
                        {format!("{} is positive and strictly smaller than {}.", h.to_text(), c.to_text())}
                    </p>
                    <VerdictLine testid=format!("{P}-verdict")>
                        {format!("{} is defeated by {}: it is positive and smaller, so {} is not the smallest positive number.", c.to_text(), h.to_text(), c.to_text())}
                    </VerdictLine>
                    <p data-testid=format!("{P}-rounds")>"Defeat the challenger too, and so on: "
                        <Math tex=rounds_tex />" \u{2026} (each one positive, each one smaller, with no end)."</p>
                    <WhyPanel>
                        <div data-testid=format!("{P}-why")>
                            <p>"Suppose "<Math tex=c.to_tex() />" were the smallest positive real number, that is, "
                                <Math tex=format!("{} \\le x", c.to_tex()) />" for every positive real "<Math tex="x" />" (Proposition 1.6.0.4, Notes §"{SECTION}", p. 45)."</p>
                            <ol>
                                <li>"Half of a positive number is positive, so "<Math tex=h.to_tex() />" is a positive real number."</li>
                                <li>"Therefore the assumption gives "<Math tex=format!("{} \\le {}", c.to_tex(), h.to_tex()) />"."</li>
                                <li>"But "<Math tex=diff_tex />", and "<Math tex=format!("{} > 0", h.to_tex()) />", so "<Math tex=format!("{} < {}", h.to_tex(), c.to_tex()) />"."</li>
                                <li>"The last two lines clash, so no smallest positive real number exists."</li>
                            </ol>
                        </div>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    let pret_results = move || match pret.get() {
        PretendOutcome::Error(msg) => view! {
            <p class="lab-error" data-testid=format!("{P}-q-error") role="alert">{msg}</p>
        }
        .into_any(),
        PretendOutcome::Ok(p) => {
            let sol = p.solved;
            let eq_tex = format!(
                r"\sqrt{{2}} = \frac{{r\,b}}{{a\,s}} = \frac{{{} \cdot {}}}{{{} \cdot {}}} = \frac{{{}}}{{{}}}",
                tex_int(i128::from(p.r)),
                tex_int(i128::from(p.b)),
                tex_int(i128::from(p.a)),
                tex_int(i128::from(p.s)),
                p.numer,
                p.denom
            );
            let g = reduction_gcd(&p);
            let lowest = if g > 1 {
                format!(
                    "Divide the top and bottom by {g}{}: {}.",
                    if p.denom < 0 {
                        " (and make the denominator positive)"
                    } else {
                        ""
                    },
                    sol.to_text()
                )
            } else if p.denom < 0 {
                format!("Make the denominator positive: {}.", sol.to_text())
            } else {
                format!("It is already in lowest terms: {}.", sol.to_text())
            };
            let near_tex = format!(
                "{}^2 - 2 \\cdot {}^2 = {}",
                tex_int(i128::from(sol.num)),
                tex_int(i128::from(sol.den)),
                p.near_miss
            );
            let q_tex = format!(
                r"\sqrt{{2}} \cdot \frac{{{}}}{{{}}} = \frac{{{}}}{{{}}}",
                p.a, p.b, p.r, p.s
            );
            view! {
                <div class="lab-results">
                    <p data-testid=format!("{P}-q-expr")>"Pretend that "<Math tex=q_tex />"."</p>
                    <p>"Multiply both sides by "<Math tex=format!(r"\frac{{{}}}{{{}}}", p.b, p.a) />
                        " (allowed because "<Math tex=format!("a = {} \\ne 0", p.a) />"): "
                        <Math tex=eq_tex />"."</p>
                    <p>"As a number: "<strong data-testid=format!("{P}-solved")>{sol.to_text()}</strong>". "{lowest}</p>
                    <p data-testid=format!("{P}-q-near")>
                        "Check against 2: "<Math tex=near_tex />
                        {format!(" (numerator {}, denominator {}); never 0, so this fraction does not square to 2.", par(p.parity_p), par(p.parity_q))}
                    </p>
                    <VerdictLine testid=format!("{P}-q-verdict")>
                        {format!("The pretend equation would make √2 equal to the fraction {}, a quotient of integers with non-zero denominator, so √2 would be rational. That contradicts Theorem 1.6.0.3.", sol.to_text())}
                    </VerdictLine>
                    <WhyPanel>
                        <div data-testid=format!("{P}-q-why")>
                            <p>"Proposition 1.6.0.2 (Notes §"{SECTION}", pp. 43\u{2013}44): if "<Math tex="z" />" is irrational and "<Math tex="q \\ne 0" />" is rational, then "<Math tex="zq" />" is irrational. Here "<Math tex="z = \\sqrt{2}" />"."</p>
                            <ol>
                                <li>"Suppose "<Math tex="zq" />" were rational, say "<Math tex=format!("\\sqrt{{2}}\\, q = \\frac{{r}}{{s}}") />" with "<Math tex="s \\ne 0" />"."</li>
                                <li>"Write "<Math tex=format!("q = \\frac{{a}}{{b}}") />". Since "<Math tex="q \\ne 0" />", we have "<Math tex="a \\ne 0" />", so we may divide by it."</li>
                                <li>"Solving gives "<Math tex=format!(r"\sqrt{{2}} = \frac{{r\,b}}{{a\,s}}") />", where "<Math tex="rb" />" and "<Math tex="as" />" are integers and "<Math tex="as \\ne 0" />"."</li>
                                <li>"So "<Math tex="\\sqrt{2}" />" would be rational, contradicting Theorem 1.6.0.3. Hence "<Math tex="\\sqrt{2}\\, q" />" is irrational."</li>
                            </ol>
                            <p>"Why "<Math tex="q = 0" />" is refused: then "<Math tex="a = 0" />", the step \u{201C}divide by "<Math tex="a" />"\u{201D} is division by 0, and indeed "<Math tex="\\sqrt{2} \\cdot 0 = 0" />" is rational."</p>
                        </div>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    let text_input = |label: &'static str, id: &'static str, sig: RwSignal<String>| {
        view! {
            <label class="field"><span>{label}</span>
                <input type="text" inputmode="numeric" data-testid=format!("{P}-{id}")
                    prop:value=move || sig.get()
                    on:input=move |ev| sig.set(event_target_value(&ev)) /></label>
        }
    };

    view! {
        <LabFrame info=info>
            <h4>"1. Propose a smallest positive number"</h4>
            <div class="controls">
                {text_input("Numerator", "n", n_text)}
                {text_input("Denominator", "d", d_text)}
            </div>
            <p class="lab-note">"Presets: "
                {preset(1, 1000)} " " {preset(3, 7)} " " {preset(1, 1)} " " {preset(2, 4)}</p>
            {cand_results}
            <h4>"2. Pretend that an irrational times a non-zero rational is rational"</h4>
            <p class="lab-note">"Take "<Math tex=r"z = \sqrt{2}" />", a rational "<Math tex=r"q = \frac{a}{b}" />" (not 0), and pretend "
                <Math tex=r"\sqrt{2}\,q = \frac{r}{s}" />"."</p>
            <div class="controls">
                {text_input("a", "qa", a_text)}
                {text_input("b", "qb", b_text)}
                {text_input("r", "r", r_text)}
                {text_input("s", "s", s_text)}
            </div>
            <p class="lab-note">"Presets: "
                {qpreset(3, 4, 5, 6)} " " {qpreset(-2, 7, 3, 1)} " " {qpreset(0, 5, 1, 2)}</p>
            {pret_results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_cases() {
        match compute_candidate("1", "1000") {
            CandOutcome::Ok { win, rounds, .. } => {
                assert_eq!(win.challenger.to_text(), "1/2000");
                assert_eq!(rounds.len(), 5);
            }
            o => panic!("{o:?}"),
        }
        match compute_candidate("2", "4") {
            CandOutcome::Ok { win, .. } => assert_eq!(win.candidate.to_text(), "1/2"),
            o => panic!("{o:?}"),
        }
        match compute_candidate("-3", "-4") {
            CandOutcome::Ok { win, .. } => assert_eq!(win.challenger.to_text(), "3/8"),
            o => panic!("{o:?}"),
        }
        for (n, d) in [
            ("0", "5"),
            ("-1", "2"),
            ("1", "0"),
            ("x", "1"),
            ("1", ""),
            ("99999999999", "1"),
        ] {
            assert!(
                matches!(compute_candidate(n, d), CandOutcome::Error(_)),
                "{n}/{d}"
            );
        }
    }

    #[test]
    fn pretend_cases_and_junk() {
        assert!(matches!(
            compute_pretend("0", "5", "1", "2"),
            PretendOutcome::Error(_)
        ));
        assert!(matches!(
            compute_pretend("3", "4", "5", "6"),
            PretendOutcome::Ok(_)
        ));
        for s in [
            "",
            "abc",
            "1e3",
            "-",
            "99999999999",
            "123456789012345678901234",
            "0",
        ] {
            for t in ["", "1", "x"] {
                let _ = compute_pretend(s, t, s, t);
                let _ = compute_pretend(t, s, t, s);
                let _ = compute_candidate(s, t);
            }
        }
    }
}
