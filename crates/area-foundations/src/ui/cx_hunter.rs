//! Lab `cx-hunter` (Notes §1.4): pick a claim, test values of its variables and see
//! whether they form a counterexample (hypothesis holds, conclusion fails); or ask
//! for the first counterexample in a stated search order.
//!
//! Test ids: radios `cx-hunter-claim-<key>` (keys: `two-pow`, `no-composite`,
//! `four-square`, `product-split`, `tower`, `prime-once`, `triple`, `square-minus-four`,
//! `odd-square`, `two-primes`); `cx-hunter-statement`, `cx-hunter-cite`,
//! `cx-hunter-hypothesis`, `cx-hunter-conclusion`; value fields
//! `cx-hunter-input-<var>` (a, b, c, n, m, p, q; unused ones are hidden); `cx-hunter-check`;
//! results `cx-hunter-verdict`, `cx-hunter-hypothesis-result`, `cx-hunter-conclusion-result`,
//! `cx-hunter-certificate`, `cx-hunter-repair`, error `cx-hunter-error`; search:
//! `cx-hunter-bound`, `cx-hunter-first`, `cx-hunter-order`, `cx-hunter-first-result`,
//! `cx-hunter-first-error`.

use dm_ui_kit::{parse_lab_int, LabFrame, RichText, VerdictLine, WhyPanel};
use leptos::prelude::*;

use crate::engine::claims::{
    check, claim_info, first_counterexample, ClaimError, ClaimId, ClaimInfo, Instance, Search,
    VarSpec,
};

/// Short stable key of a claim, used in test ids.
#[allow(unreachable_patterns)]
fn key(id: ClaimId) -> &'static str {
    match id {
        ClaimId::TwoPowPlusOne => "two-pow",
        ClaimId::NoCompositeAbove100 => "no-composite",
        ClaimId::FourSquareMinusOne => "four-square",
        ClaimId::ProductSplit => "product-split",
        ClaimId::TowerPower => "tower",
        ClaimId::PrimeOnce => "prime-once",
        ClaimId::TripleComposite => "triple",
        ClaimId::SquareMinusFour => "square-minus-four",
        ClaimId::OddSquareOdd => "odd-square",
        ClaimId::TwoPrimesCoprime => "two-primes",
        _ => "claim",
    }
}

/// Integer for display: Unicode minus.
fn fmt(v: i64) -> String {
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

fn parse_value(label: &str, text: &str) -> Result<i64, String> {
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

/// "n = 3" or "a = 4, b = 2, c = 2".
fn assignment(vars: &[VarSpec], vals: &[i64]) -> String {
    vars.iter()
        .zip(vals)
        .map(|(v, x)| format!("{} = {}", v.name, fmt(*x)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Sentence for a value outside the accepted range of its variable.
fn range_sentence(v: &VarSpec) -> String {
    if v.min == i64::MIN && v.max == i64::MAX {
        format!("{} can be any integer.", v.name)
    } else if v.max == i64::MAX {
        format!(
            "{} must be a whole number that is at least {}: the claim is only about such values.",
            v.name,
            fmt(v.min)
        )
    } else {
        format!(
            "{} must be a whole number from {} to {} (larger values are beyond what this lab tests exactly).",
            v.name,
            fmt(v.min),
            fmt(v.max)
        )
    }
}

fn error_sentence(info: &ClaimInfo, e: ClaimError) -> String {
    match e {
        ClaimError::OutOfRange(name) => info
            .vars
            .iter()
            .find(|v| v.name == name)
            .map(range_sentence)
            .unwrap_or_else(|| e.message()),
        _ => e.message(),
    }
}

/// The result of one check.
#[derive(Debug, Clone, PartialEq)]
struct Checked {
    id: ClaimId,
    vals: Vec<i64>,
    inst: Instance,
}

/// Pure input-to-outcome function: never panics.
fn run_check(id: ClaimId, texts: &[String]) -> Result<Checked, String> {
    let info = claim_info(id);
    let mut vals = Vec::new();
    for (v, t) in info.vars.iter().zip(texts) {
        vals.push(parse_value(&format!("Value of {}", v.name), t)?);
    }
    if vals.len() != info.vars.len() {
        return Err(ClaimError::Arity.message());
    }
    let inst = check(id, &vals).map_err(|e| error_sentence(&info, e))?;
    Ok(Checked { id, vals, inst })
}

/// How the first-counterexample search is ordered, in words.
fn order_sentence(info: &ClaimInfo) -> String {
    let n = info.vars.len();
    if n == 1 && info.vars[0].min == i64::MIN {
        format!(
            "Search order: {} = 0, 1, −1, 2, −2, 3, −3, … up to the bound (in absolute value).",
            info.vars[0].name
        )
    } else if n == 1 {
        format!(
            "Search order: {} = {}, {}, {}, … in increasing order, up to the bound.",
            info.vars[0].name,
            fmt(info.vars[0].min),
            fmt(info.vars[0].min + 1),
            fmt(info.vars[0].min + 2)
        )
    } else {
        let names = info
            .vars
            .iter()
            .map(|v| v.name)
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Search order: all values of ({names}) from 1 up to the bound, sorted first by the largest value among them, then in dictionary order."
        )
    }
}

/// A search bound that reaches the claim's own domain (n >= 101 for one claim).
fn default_bound(id: ClaimId) -> u32 {
    match claim_info(id).vars {
        [v] if v.min > 50 && v.min != i64::MIN => u32::try_from(v.min * 2).unwrap_or(50),
        _ => 50,
    }
}

fn run_search(id: ClaimId, text: &str) -> Result<Search, String> {
    let info = claim_info(id);
    if text.trim().is_empty() {
        return Err("Search bound: type a whole number, for example 100.".into());
    }
    let b = parse_lab_int(text).ok_or_else(|| {
        format!(
            "Search bound: “{}” is not a whole number. Use digits, for example 100.",
            echo(text)
        )
    })?;
    if b < 0 {
        return Err(
            "Search bound: it cannot be negative; try 0 or a positive whole number.".into(),
        );
    }
    let bound = u32::try_from(b).unwrap_or(u32::MAX);
    first_counterexample(id, bound).map_err(|e| error_sentence(&info, e))
}

#[component]
pub fn CxHunter() -> impl IntoView {
    let info = crate::content::labs::cx_hunter::info();
    let claim = RwSignal::new(ClaimId::TwoPowPlusOne);
    // Uncontrolled inputs: only the signals are updated, never the fields.
    let texts = [
        RwSignal::new(String::from("4")),
        RwSignal::new(String::from("2")),
        RwSignal::new(String::from("2")),
    ];
    let bound = RwSignal::new(String::from("50"));
    let result: RwSignal<Option<Result<Checked, String>>> = RwSignal::new(None);
    let found: RwSignal<Option<Result<(ClaimId, Search), String>>> = RwSignal::new(None);

    let do_check = move || {
        let id = claim.get_untracked();
        let n = claim_info(id).vars.len();
        let t: Vec<String> = texts.iter().take(n).map(|s| s.get_untracked()).collect();
        result.set(Some(run_check(id, &t)));
    };
    let do_search = move || {
        let id = claim.get_untracked();
        found.set(Some(
            run_search(id, &bound.get_untracked()).map(|s| (id, s)),
        ));
    };

    let radios = ClaimId::ALL
        .iter()
        .map(|&id| {
            let ci = claim_info(id);
            view! {
                <label class="cx-claim" style="display:flex;gap:8px;align-items:baseline;margin:3px 0;">
                    <input
                        type="radio"
                        name="cx-hunter-claim"
                        value=key(id)
                        data-testid=format!("cx-hunter-claim-{}", key(id))
                        checked=id == ClaimId::TwoPowPlusOne
                        on:change=move |_| {
                            claim.set(id);
                            bound.set(default_bound(id).to_string());
                            result.set(None);
                            found.set(None);
                        }
                    />
                    <span><RichText text=ci.tex /></span>
                </label>
            }
        })
        .collect_view();

    // Fixed-size set of fields; unused ones are hidden. Labels follow the claim.
    let fields = (0..3usize)
        .map(|i| {
            let t = texts[i];
            let label = move || {
                claim_info(claim.get())
                    .vars
                    .get(i)
                    .map(|v| format!("Value of {}", v.name))
                    .unwrap_or_default()
            };
            let tid = move || {
                format!(
                    "cx-hunter-input-{}",
                    claim_info(claim.get()).vars.get(i).map(|v| v.name).unwrap_or("x")
                )
            };
            let init = ["4", "2", "2"][i];
            view! {
                <label
                    class="field"
                    style:display=move || if i < claim_info(claim.get()).vars.len() { "grid" } else { "none" }
                >
                    <span>{label}</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid=tid
                        value=init
                        on:input=move |ev| t.set(event_target_value(&ev))
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" {
                                t.set(event_target_value(&ev));
                                do_check();
                            }
                        }
                    />
                </label>
            }
        })
        .collect_view();

    let check_view = move || match result.get() {
        None => view! {
            <p class="lab-note">"Enter a value for each variable and press Check."</p>
        }
        .into_any(),
        Some(Err(msg)) => view! {
            <p class="lab-error" data-testid="cx-hunter-error" role="alert">{msg}</p>
        }
        .into_any(),
        Some(Ok(c)) => {
            let ci = claim_info(c.id);
            let at = assignment(ci.vars, &c.vals);
            let h = c.inst.hypothesis;
            let k = c.inst.conclusion;
            let verdict = if h && !k {
                format!("{at}: a counterexample. The hypothesis holds and the conclusion fails.")
            } else if !h {
                format!("{at}: not a counterexample, because the hypothesis fails here.")
            } else {
                format!(
                    "{at}: the claim holds here. The hypothesis holds and so does the conclusion."
                )
            };
            let repair = (h && !k).then_some(ci.repair_tex).flatten().map(|r| {
                view! {
                    <p class="lab-note" data-testid="cx-hunter-repair">
                        "A repair: "<RichText text=r />
                    </p>
                }
            });
            let lines = c
                .inst
                .why
                .iter()
                .map(|l| view! { <li><RichText text=l.clone() /></li> })
                .collect_view();
            view! {
                <div class="lab-results">
                    <VerdictLine testid="cx-hunter-verdict">{verdict.clone()}</VerdictLine>
                    <p data-testid="cx-hunter-hypothesis-result">
                        <strong>{if h { "Hypothesis holds: " } else { "Hypothesis fails: " }}</strong>
                        <RichText text=ci.hypothesis_tex />
                    </p>
                    <p data-testid="cx-hunter-conclusion-result">
                        <strong>{if k { "Conclusion holds: " } else { "Conclusion fails: " }}</strong>
                        <RichText text=ci.conclusion_tex />
                    </p>
                    {repair}
                    <WhyPanel>
                        <p>"A counterexample needs both: the hypothesis true and the conclusion false. The certificate:"</p>
                        <ul data-testid="cx-hunter-certificate">{lines}</ul>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    let search_view = move || {
        match found.get() {
        None => ().into_any(),
        Some(Err(msg)) => view! {
            <p class="lab-error" data-testid="cx-hunter-first-error" role="alert">{msg}</p>
        }
        .into_any(),
        Some(Ok((id, Search::Found(vals)))) => {
            let ci = claim_info(id);
            let at = assignment(ci.vars, &vals);
            let repair = ci.repair_tex.map(|r| {
                view! { <p class="lab-note">"A repair: "<RichText text=r /></p> }
            });
            view! {
                <div data-testid="cx-hunter-first-result" role="status" aria-live="polite">
                    <p class="verdict">{format!("First counterexample in this order: {at}.")}</p>
                    {repair}
                </div>
            }
            .into_any()
        }
        Some(Ok((_, Search::NoneUpTo(b)))) => view! {
            <div data-testid="cx-hunter-first-result" role="status" aria-live="polite">
                <p class="verdict">
                    {format!("No counterexample found with every value up to {b}. That is evidence, not a proof: a larger value might still break the claim, and only an argument covering every case shows it holds.")}
                </p>
            </div>
        }
        .into_any(),
    }
    };

    view! {
        <LabFrame info=info>
            <fieldset class="cx-claims" style="border:1px solid var(--line);border-radius:8px;margin:0 0 12px;padding:6px 12px;">
                <legend>"Claim (arrow keys move between claims)"</legend>
                {radios}
            </fieldset>
            <div class="cx-statement" style="margin-bottom:10px;">
                <p data-testid="cx-hunter-statement">
                    {move || view! { <RichText text=claim_info(claim.get()).tex /> }}
                    " "
                    <span class="lab-note" data-testid="cx-hunter-cite">
                        {move || format!("({})", claim_info(claim.get()).citation)}
                    </span>
                </p>
                <p>
                    <span
                        data-testid="cx-hunter-hypothesis"
                        style="display:inline-block;padding:2px 8px;margin-right:8px;border-left:4px solid var(--accent);background:var(--accent-soft);color:var(--ink);"
                    >
                        <strong>"Hypothesis: "</strong>
                        {move || view! { <RichText text=claim_info(claim.get()).hypothesis_tex /> }}
                    </span>
                    <span
                        data-testid="cx-hunter-conclusion"
                        style="display:inline-block;padding:2px 8px;border-left:4px solid var(--warm);background:var(--warm-soft);color:var(--ink);"
                    >
                        <strong>"Conclusion: "</strong>
                        {move || view! { <RichText text=claim_info(claim.get()).conclusion_tex /> }}
                    </span>
                </p>
            </div>
            <div class="controls">
                {fields}
                <button type="button" data-testid="cx-hunter-check" on:click=move |_| do_check()>
                    "Check"
                </button>
            </div>
            {check_view}
            <div class="cx-search" style="margin-top:14px;">
                <p class="lab-note" data-testid="cx-hunter-order">
                    {move || order_sentence(&claim_info(claim.get()))}
                </p>
                <div class="controls">
                    <label class="field">
                        <span>"Search bound"</span>
                        <input
                            type="text"
                            inputmode="numeric"
                            data-testid="cx-hunter-bound"
                            prop:value=move || bound.get()
                            on:input=move |ev| bound.set(event_target_value(&ev))
                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    bound.set(event_target_value(&ev));
                                    do_search();
                                }
                            }
                        />
                    </label>
                    <button type="button" data-testid="cx-hunter-first" on:click=move |_| do_search()>
                        "Show the first counterexample"
                    </button>
                </div>
                {search_view}
            </div>
        </LabFrame>
    }
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <CxHunter /> }.into_any()
}

#[cfg(test)]
mod tests {
    #[test]
    fn twenty_five_digit_input_is_too_large_not_malformed() {
        let e = parse_value("Value of p", "12345678901234567890123456").unwrap_err();
        assert!(e.contains("too large"), "{e}");
        assert!(e.contains("9.2 × 10^18"), "{e}");
        assert!(!e.contains("not a whole number"));
        let e = parse_value("Value of p", "12ab").unwrap_err();
        assert!(e.contains("not a whole number"), "{e}");
    }

    use super::*;

    fn t(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn check_cases() {
        let c = run_check(ClaimId::TwoPowPlusOne, &t(&["2"])).unwrap();
        assert!(c.inst.hypothesis && c.inst.conclusion);
        let c = run_check(ClaimId::TwoPowPlusOne, &t(&["4"])).unwrap();
        assert!(!c.inst.hypothesis);
        let c = run_check(ClaimId::TwoPowPlusOne, &t(&["3"])).unwrap();
        assert!(c.inst.is_counterexample());
        assert!(c.inst.why.iter().any(|l| l.contains("3 \\cdot 3")));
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
            "1000000000001",
            "0",
            "−7",
            "1.5",
        ];
        for id in ClaimId::ALL {
            for a in junk {
                for b in junk {
                    let _ = run_check(id, &t(&[a, b, a]));
                    let _ = run_search(id, a);
                }
            }
            let _ = order_sentence(&claim_info(id));
        }
    }

    #[test]
    fn errors_are_sentences() {
        assert!(run_check(ClaimId::NoCompositeAbove100, &t(&["5"]))
            .unwrap_err()
            .contains("101"));
        assert!(run_search(ClaimId::TwoPowPlusOne, "-1").is_err());
        assert!(run_search(ClaimId::ProductSplit, "100").is_err());
    }

    #[test]
    fn firsts() {
        let s = run_search(ClaimId::TwoPowPlusOne, "50").unwrap();
        assert_eq!(s, Search::Found(vec![3]));
        let s = run_search(ClaimId::OddSquareOdd, "0").unwrap();
        assert_eq!(s, Search::NoneUpTo(0));
    }
}
