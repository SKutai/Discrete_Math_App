//! Lab `witness-check` (Notes §1.4): check proposed witnesses for existence claims.
//!
//! Three tabs (radio group, arrow keys): `composite` (a composite number above a bound),
//! `multiple` (a common multiple of 2, ..., n; many witnesses), `remainder`
//! (m = qn + r; with 0 <= r < n exactly one pair, without it many).
//!
//! Test ids: `witness-check-tab-<composite|multiple|remainder>`; composite:
//! `-cand-n`, `-cand-bound`, `-cand-check`, `-cand-check1`, `-cand-check2`, `-cand-verdict`,
//! `-cand-error`; multiple: `-lcm-n`, `-lcm-m`, `-lcm-check`, `-lcm-result`, `-lcm-list`,
//! `-lcm-cand`, `-lcm-error`; remainder: `-rep-m`, `-rep-n`, `-rep-window`, `-rep-ranged`,
//! `-rep-any`, `-rep-check`, `-rep-verdict`, `-rep-list`, `-rep-error`; shared `-why-*`.

use dm_ui_kit::{parse_lab_int, LabFrame, VerdictLine, WhyPanel};
use leptos::prelude::*;

use crate::engine::existence::{
    composite_above, first_non_divisor, lcm_upto, representations, Composite, ExistError,
    MAX_CANDIDATE, MAX_LCM_N, MAX_QWIN,
};

fn fmt(v: impl ToString) -> String {
    v.to_string().replace('-', "−")
}

fn echo(text: &str) -> String {
    let t = text.trim();
    let mut s: String = t.chars().take(24).collect();
    if t.chars().count() > 24 {
        s.push('…');
    }
    s
}

fn int(label: &str, text: &str) -> Result<i64, String> {
    if text.trim().is_empty() {
        return Err(format!(
            "{label}: type a whole number, for example 7 or −3."
        ));
    }
    parse_lab_int(text).ok_or_else(|| {
        if all_digits(text) {
            format!(
                "{label}: “{}” is too large for this lab; the size limit is about 9.2 × 10^18.",
                echo(text)
            )
        } else {
            format!(
                "{label}: “{}” is not a whole number. Use digits with an optional minus sign.",
                echo(text)
            )
        }
    })
}

/// Only digits, with an optional leading minus sign (so a valid integer that does not fit in i64).
fn all_digits(text: &str) -> bool {
    let t = text.trim();
    let d = t.strip_prefix(['-', '\u{2212}']).unwrap_or(t);
    !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
}

// ---- tab 1: a composite number above a bound -------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct CandOut {
    check1: String,
    check2: String,
    verdict: String,
    accepted: bool,
}

fn run_cand(n_text: &str, bound_text: &str) -> Result<CandOut, String> {
    let n = int("Candidate n", n_text)?;
    let bound = int("Bound", bound_text)?;
    let v = composite_above(n, bound);
    if v.composite == Composite::OutOfRange {
        return Err(format!(
            "Candidate n: the divisor search here stops at {}; try a smaller candidate.",
            fmt(MAX_CANDIDATE)
        ));
    }
    let (n_s, b_s) = (fmt(n), fmt(bound));
    let check1 = if v.above_bound {
        format!("Check 1 passes: {n_s} > {b_s}.")
    } else {
        format!("Check 1 fails: {n_s} is not above {b_s}.")
    };
    let check2 = match v.composite {
        Composite::Yes { divisor, cofactor } => format!(
            "Check 2 passes: {n_s} = {divisor}·{cofactor}, so {divisor} is a positive divisor of {n_s} other than 1 and {n_s}; since {n_s} > 1 and is not prime, it is composite."
        ),
        Composite::Prime => format!(
            "Check 2 fails: no whole number from 2 up to √{n_s} divides {n_s}, so it is prime, not composite."
        ),
        _ => format!(
            "Check 2 fails: {n_s} is not above 1, and 0, 1 and negative integers are neither prime nor composite."
        ),
    };
    let verdict = if v.accepted() {
        format!("{n_s} is a witness: it is above {b_s} and composite, so a composite integer above {b_s} exists.")
    } else {
        format!("{n_s} is not a witness. That says nothing against the claim: a different candidate may still work.")
    };
    Ok(CandOut {
        check1,
        check2,
        verdict,
        accepted: v.accepted(),
    })
}

// ---- tab 2: a common multiple of 2, ..., n ---------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct LcmOut {
    result: String,
    list: Vec<String>,
    cand: Option<String>,
}

fn divisibility_line(m: i128, n: u32) -> String {
    match first_non_divisor(m, n) {
        None if n < 2 => format!("{}: there is no k to check, so it works.", fmt(m)),
        None => format!("{}: each of 2, …, {n} divides it. It works.", fmt(m)),
        Some(k) => format!(
            "{}: {k} does not divide it (remainder {}), so it fails.",
            fmt(m),
            m.rem_euclid(i128::from(k))
        ),
    }
}

fn run_lcm(n_text: &str, m_text: &str) -> Result<LcmOut, String> {
    let n = int("n", n_text)?;
    let n = u32::try_from(n)
        .ok()
        .filter(|n| (1..=MAX_LCM_N).contains(n))
        .ok_or_else(|| format!("n: use a whole number from 1 to {MAX_LCM_N}."))?;
    let l = lcm_upto(n)
        .map_err(|_: ExistError| format!("n: use a whole number from 1 to {MAX_LCM_N}."))?;
    let l_i = i128::try_from(l).map_err(|_| "n: too large.".to_string())?;
    let top = if n >= 2 {
        format!("2, …, {n}")
    } else {
        "the empty list 2, …, 1".to_string()
    };
    let result = format!(
        "m = {l} is a common multiple of {top} (it is the least positive one). It is a witness, but not the only one."
    );
    let list = [0, l_i, 2 * l_i, -l_i]
        .iter()
        .map(|&m| divisibility_line(m, n))
        .collect();
    let cand = if m_text.trim().is_empty() {
        None
    } else {
        let m = int("Your m", m_text)?;
        Some(divisibility_line(i128::from(m), n))
    };
    Ok(LcmOut { result, list, cand })
}

// ---- tab 3: m = qn + r -----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct RepOut {
    verdict: String,
    rows: Vec<String>,
}

fn run_rep(m_text: &str, n_text: &str, w_text: &str, ranged: bool) -> Result<RepOut, String> {
    let m = int("m", m_text)?;
    let n = int("n", n_text)?;
    let w = int("Window", w_text)?;
    if !(0..=MAX_QWIN).contains(&w) {
        return Err(format!("Window: use a whole number from 0 to {MAX_QWIN}."));
    }
    let reps = representations(m, n, w, ranged).map_err(|e| match e {
        ExistError::NotPositive => {
            "n: the notes divide by a positive n, so type a whole number from 1 up.".to_string()
        }
        _ => {
            "m and n are so large that some r would not fit in the lab's range; use smaller values."
                .to_string()
        }
    })?;
    let (m_s, n_s) = (fmt(m), fmt(n));
    let rows: Vec<String> = reps
        .iter()
        .map(|&(q, r)| format!("{m_s} = ({})·{n_s} + ({})", fmt(q), fmt(r)))
        .collect();
    let verdict = if !ranged {
        format!(
            "Without a range for r there are {} pairs (q, r) with q from {} to {}: every q gives one, so the pair is not unique.",
            reps.len(),
            fmt(-w),
            w
        )
    } else {
        match reps.len() {
            1 => format!(
                "Exactly one pair with 0 ≤ r < {n_s}: q = {}, r = {}.",
                fmt(reps[0].0),
                fmt(reps[0].1)
            ),
            0 => format!("No pair with q between {} and {w}: the true quotient lies outside this window. Widen it.", fmt(-w)),
            _ => "Several pairs, which cannot happen for 0 ≤ r < n.".to_string(),
        }
    };
    Ok(RepOut { verdict, rows })
}

// ---- views -----------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Composite,
    Multiple,
    Remainder,
}

fn err_view(id: &'static str, msg: String) -> AnyView {
    view! { <p class="lab-error" data-testid=id role="alert">{msg}</p> }.into_any()
}

#[component]
pub fn WitnessCheck() -> impl IntoView {
    let info = crate::content::labs::witness_check::info();
    let tab = RwSignal::new(Tab::Composite);
    // Uncontrolled inputs: only the signals are updated, never the fields.
    let (cn, cb) = (
        RwSignal::new("102".to_string()),
        RwSignal::new("100".to_string()),
    );
    let (ln, lm) = (
        RwSignal::new("10".to_string()),
        RwSignal::new(String::new()),
    );
    let (rm, rn, rw) = (
        RwSignal::new("−17".to_string()),
        RwSignal::new("5".to_string()),
        RwSignal::new("5".to_string()),
    );
    let ranged = RwSignal::new(true);
    let cand: RwSignal<Option<Result<CandOut, String>>> = RwSignal::new(None);
    let lcm: RwSignal<Option<Result<LcmOut, String>>> = RwSignal::new(None);
    let rep: RwSignal<Option<Result<RepOut, String>>> = RwSignal::new(None);

    let do_cand = move || cand.set(Some(run_cand(&cn.get_untracked(), &cb.get_untracked())));
    let do_lcm = move || lcm.set(Some(run_lcm(&ln.get_untracked(), &lm.get_untracked())));
    let do_rep = move || {
        rep.set(Some(run_rep(
            &rm.get_untracked(),
            &rn.get_untracked(),
            &rw.get_untracked(),
            ranged.get_untracked(),
        )))
    };

    let tab_radio = move |t: Tab, tid: &'static str, label: &'static str| {
        view! {
            <label style="display:flex;gap:8px;align-items:baseline;margin:3px 0;">
                <input type="radio" name="witness-check-tab" data-testid=tid
                    checked=t == Tab::Composite
                    on:change=move |_| tab.set(t) />
                <span>{label}</span>
            </label>
        }
    };

    let cand_view = move || {
        match cand.get() {
        None => view! { <p class="lab-note">"Enter a candidate and a bound, then press Check."</p> }.into_any(),
        Some(Err(m)) => err_view("witness-check-cand-error", m),
        Some(Ok(o)) => view! {
            <div class="lab-results">
                <p data-testid="witness-check-cand-check1">{o.check1.clone()}</p>
                <p data-testid="witness-check-cand-check2">{o.check2.clone()}</p>
                <VerdictLine testid="witness-check-cand-verdict" class=if o.accepted { "ok" } else { "" }>
                    {o.verdict.clone()}
                </VerdictLine>
            </div>
        }
        .into_any(),
    }
    };
    let lcm_view = move || match lcm.get() {
        None => view! { <p class="lab-note">"Choose n and press Check."</p> }.into_any(),
        Some(Err(m)) => err_view("witness-check-lcm-error", m),
        Some(Ok(o)) => {
            let items = o
                .list
                .iter()
                .map(|l| view! { <li>{l.clone()}</li> })
                .collect_view();
            let cand = o.cand.clone().map(|c| {
                view! {
                    <p data-testid="witness-check-lcm-cand"><strong>"Your m — "</strong>{c}</p>
                }
            });
            view! {
                <div class="lab-results">
                    <VerdictLine testid="witness-check-lcm-result">{o.result.clone()}</VerdictLine>
                    <p>"More witnesses (0, the lcm, 2m, −m), each checked against 2, …, n:"</p>
                    <ul data-testid="witness-check-lcm-list">{items}</ul>
                    {cand}
                    <p class="lab-note">"The claim only says some m exists; it does not say there is exactly one."</p>
                </div>
            }
            .into_any()
        }
    };
    let rep_view = move || {
        match rep.get() {
        None => view! { <p class="lab-note">"Enter m, n and a window of quotients, then press Check."</p> }.into_any(),
        Some(Err(m)) => err_view("witness-check-rep-error", m),
        Some(Ok(o)) => {
            let items = o.rows.iter().map(|l| view! { <li>{l.clone()}</li> }).collect_view();
            view! {
                <div class="lab-results">
                    <VerdictLine testid="witness-check-rep-verdict">{o.verdict.clone()}</VerdictLine>
                    <ul data-testid="witness-check-rep-list">{items}</ul>
                </div>
            }
            .into_any()
        }
    }
    };

    macro_rules! input {
        ($label:expr, $tid:expr, $init:expr, $sig:expr, $go:expr) => {{
            let sig: RwSignal<String> = $sig;
            view! {
                <label class="field">
                    <span>{$label}</span>
                    <input type="text" inputmode="numeric" data-testid=$tid value=$init
                        on:input=move |ev| sig.set(event_target_value(&ev))
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" {
                                sig.set(event_target_value(&ev));
                                $go();
                            }
                        } />
                </label>
            }
        }};
    }

    view! {
        <LabFrame info=info>
            <fieldset style="border:1px solid var(--line);border-radius:8px;margin:0 0 12px;padding:6px 12px;">
                <legend>"Claim (arrow keys move between claims)"</legend>
                {tab_radio(Tab::Composite, "witness-check-tab-composite", "There is a composite integer above a bound.")}
                {tab_radio(Tab::Multiple, "witness-check-tab-multiple", "There is a common multiple of 2, 3, …, n.")}
                {tab_radio(Tab::Remainder, "witness-check-tab-remainder", "m = qn + r: how many pairs (q, r)? (Exercise 1.4.1.2)")}
            </fieldset>

            <div style:display=move || if tab.get() == Tab::Composite { "block" } else { "none" }>
                <p>"To prove “there exists”, propose one candidate and check it. Here the candidate n has to pass two checks: n is above the bound, and n is composite (Definition 1.1.0.7)."</p>
                <div class="controls">
                    {input!("Candidate n", "witness-check-cand-n", "102", cn, do_cand)}
                    {input!("Bound", "witness-check-cand-bound", "100", cb, do_cand)}
                    <button type="button" data-testid="witness-check-cand-check" on:click=move |_| do_cand()>"Check"</button>
                </div>
                {cand_view}
            </div>

            <div style:display=move || if tab.get() == Tab::Multiple { "block" } else { "none" }>
                <p>"A witness m must be divisible by every k from 2 to n. The least one is the lcm; but 0, 2m and −m work too, so witnesses are not unique."</p>
                <div class="controls">
                    {input!("n (1 to 40)", "witness-check-lcm-n", "10", ln, do_lcm)}
                    {input!("Your own m (optional)", "witness-check-lcm-m", "", lm, do_lcm)}
                    <button type="button" data-testid="witness-check-lcm-check" on:click=move |_| do_lcm()>"Check"</button>
                </div>
                {lcm_view}
            </div>

            <div style:display=move || if tab.get() == Tab::Remainder { "block" } else { "none" }>
                <p>"Write m = qn + r with q and r integers. If r must satisfy 0 ≤ r < n there is exactly one pair; if r is free, every q gives a pair."</p>
                <div class="controls">
                    {input!("m", "witness-check-rep-m", "−17", rm, do_rep)}
                    {input!("n (positive)", "witness-check-rep-n", "5", rn, do_rep)}
                    {input!("Window: q from −w to w, w =", "witness-check-rep-window", "5", rw, do_rep)}
                </div>
                <fieldset style="border:0;padding:0;margin:6px 0;">
                    <legend>"Range for r"</legend>
                    <label><input type="radio" name="witness-check-range" data-testid="witness-check-rep-ranged" checked
                        on:change=move |_| ranged.set(true) />" 0 ≤ r < n"</label>
                    " "
                    <label><input type="radio" name="witness-check-range" data-testid="witness-check-rep-any"
                        on:change=move |_| ranged.set(false) />" any integer r"</label>
                </fieldset>
                <button type="button" data-testid="witness-check-rep-check" on:click=move |_| do_rep()>"Check"</button>
                {rep_view}
            </div>

            <WhyPanel>
                <p data-testid="witness-check-why">{move || match tab.get() {
                    Tab::Composite => "An existence claim is proved by one witness that passes every check. A failed candidate refutes only itself, not the claim.",
                    Tab::Multiple => "A claim of the form “there exists m” may have many witnesses. Showing 0, 2m and −m also work is what separates ∃ from ∃!.",
                    Tab::Remainder => "If qn + r = q′n + r′ with 0 ≤ r, r′ < n, then (q − q′)n = r′ − r has absolute value below n, so it is 0: q = q′ and r = r′. Drop the range and that argument collapses.",
                }}</p>
            </WhyPanel>
        </LabFrame>
    }
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <WitnessCheck /> }.into_any()
}

#[cfg(test)]
mod tests {
    #[test]
    fn twenty_five_digit_input_is_too_large_not_malformed() {
        let e = int("Bound", "-12345678901234567890123456").unwrap_err();
        assert!(e.contains("too large"), "{e}");
        assert!(e.contains("9.2 × 10^18"), "{e}");
        assert!(!e.contains("not a whole number"));
        let e = int("Bound", "12ab").unwrap_err();
        assert!(e.contains("not a whole number"), "{e}");
    }

    use super::*;

    #[test]
    fn cand_cases() {
        let o = run_cand("102", "100").unwrap();
        assert!(o.accepted && o.check2.contains("2·51"));
        assert!(!run_cand("101", "100").unwrap().accepted);
        assert!(run_cand("101", "100").unwrap().check2.contains("prime"));
        assert!(!run_cand("100", "100").unwrap().accepted);
        assert!(!run_cand("−4", "−10").unwrap().accepted);
        assert!(run_cand("abc", "1").is_err());
        assert!(run_cand("9223372036854775807", "0").is_err());
    }

    #[test]
    fn lcm_cases() {
        let o = run_lcm("10", "").unwrap();
        assert!(o.result.contains("2520"));
        assert_eq!(o.list.len(), 4);
        assert!(o.list.iter().all(|l| l.contains("works")));
        assert!(run_lcm("10", "7")
            .unwrap()
            .cand
            .unwrap()
            .contains("does not divide"));
        assert!(run_lcm("1", "").unwrap().result.contains("m = 1"));
        assert!(
            run_lcm("0", "").is_err() && run_lcm("41", "").is_err() && run_lcm("x", "").is_err()
        );
        assert!(run_lcm("5", "q").is_err());
    }

    #[test]
    fn rep_cases() {
        let o = run_rep("−17", "5", "5", true).unwrap();
        assert_eq!(o.rows.len(), 1);
        assert!(o.rows[0].contains("(−4)·5 + (3)"));
        assert_eq!(run_rep("−17", "5", "5", false).unwrap().rows.len(), 11);
        assert!(run_rep("5", "0", "1", true).is_err());
        assert!(run_rep("100", "3", "2", true)
            .unwrap()
            .verdict
            .contains("outside"));
    }

    #[test]
    fn junk_never_panics() {
        let junk = [
            "",
            " ",
            "abc",
            "-",
            "1e3",
            "99999999999999999999999",
            "-9223372036854775808",
            "9223372036854775807",
            "0",
            "−7",
            "1.5",
        ];
        for a in junk {
            for b in junk {
                let _ = run_cand(a, b);
                let _ = run_lcm(a, b);
                for r in [true, false] {
                    let _ = run_rep(a, b, a, r);
                    let _ = run_rep(a, "7", b, r);
                }
            }
        }
    }
}
