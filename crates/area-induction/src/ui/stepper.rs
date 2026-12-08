//! Induction stepper lab (Notes §4.1).
//!
//! Test ids (prefix `induction-stepper-`): `claim-<slug>` (radio per claim),
//! `statement`, `start` (input), `down`, `up`, `error`, `base` (base-case
//! verdict), `banner` (least failure), `least-failure` (the number m),
//! `dominoes`, `domino-<n>` (`data-state`: base, follows, fails, not-reached),
//! `table`, `step`, `step-line-<i>` (`data-hypothesis`), `why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_1::LAB_STEPPER;
use crate::engine::stepper::{
    claim_info, dominoes, first_failure, table, CaseRow, ClaimId, ClaimInfo, Domino, Relation,
};

/// Largest start `a` the lab accepts.
const MAX_START: i64 = 30;
/// The lab shows the cases `a ..= a + WINDOW`.
const WINDOW: i64 = 15;
/// Inline style of table cells.
const CELL: &str = "padding:3px 16px 3px 0;text-align:left;";

fn slug(id: ClaimId) -> &'static str {
    match id {
        ClaimId::SumFirstN => "sum-first-n",
        ClaimId::SumCubes => "sum-cubes",
        ClaimId::Telescoping => "telescoping",
        ClaimId::PowerIneq => "power-ineq",
        ClaimId::RationalIneq => "rational-ineq",
        ClaimId::SevenPow => "seven-pow",
        ClaimId::FivePow => "five-pow",
        ClaimId::OddSquares => "odd-squares",
        ClaimId::TwoPowGtSquare => "two-pow-gt-square",
    }
}

/// Everything the lab displays for one (claim, start) pair.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    info: ClaimInfo,
    a: i64,
    rows: Vec<CaseRow>,
    chain: Vec<Domino>,
    least: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Ok(Box<Model>),
}

fn compute(id: ClaimId, start_text: &str) -> Outcome {
    let info = claim_info(id);
    let Some(a) = parse_lab_int(start_text) else {
        return Outcome::Error(format!(
            "Enter the start a as a whole number from 0 to {MAX_START}, for example {}.",
            info.stated_start
        ));
    };
    if !(0..=MAX_START).contains(&a) {
        return Outcome::Error(format!(
            "The start a must be between 0 and {MAX_START}; {a} is outside that range."
        ));
    }
    if a < info.domain_start {
        return Outcome::Error(format!(
            "This claim only makes sense from n = {} on (a sum needs at least one term), so a = {a} is not available. Choose a ≥ {}.",
            info.domain_start, info.domain_start
        ));
    }
    let to = a + WINDOW;
    let built = (|| -> Result<_, crate::engine::common::EngineError> {
        let rows = table(id, a, to)?;
        let chain = dominoes(id, a, to)?;
        let least = first_failure(id, a, to)?;
        Ok((rows, chain, least))
    })();
    match built {
        Ok((rows, chain, least)) => Outcome::Ok(Box::new(Model {
            info,
            a,
            rows,
            chain,
            least,
        })),
        Err(e) => Outcome::Error(format!("Cannot evaluate this range: {e}.")),
    }
}

fn relation_symbol(r: Relation) -> &'static str {
    match r {
        Relation::Eq => "=",
        Relation::Lt => "<",
        Relation::Le => "≤",
        Relation::Gt => ">",
        Relation::DivisibleBy => "divisible by",
    }
}

/// `P(n)` written out for the tooltip and the table.
fn case_text(info: &ClaimInfo, row: &CaseRow) -> String {
    match info.relation {
        Relation::DivisibleBy => format!(
            "n = {}: 7^n − 1 = {}; 6 divides it? {}",
            row.n,
            row.lhs,
            if row.holds { "yes" } else { "no" }
        ),
        r => format!(
            "n = {}: left = {}, right = {}; left {} right? {}",
            row.n,
            row.lhs,
            row.rhs,
            relation_symbol(r),
            if row.holds { "yes" } else { "no" }
        ),
    }
}

fn state_name(d: Domino) -> &'static str {
    match d {
        Domino::Base => "base",
        Domino::Follows => "follows",
        Domino::Fails => "fails",
        Domino::NotReached => "not-reached",
    }
}

fn domino_style(d: Domino) -> &'static str {
    match d {
        Domino::Base | Domino::Follows => {
            "display:flex;flex-direction:column;align-items:center;justify-content:center;width:46px;height:64px;border:2px solid var(--ok);border-radius:6px;background:var(--ok-soft);color:var(--ok);font-weight:700;"
        }
        Domino::Fails => {
            "display:flex;flex-direction:column;align-items:center;justify-content:center;width:46px;height:64px;border:2px solid var(--warm);border-radius:6px;background:var(--warm-soft);color:var(--warm);font-weight:700;"
        }
        Domino::NotReached => {
            "display:flex;flex-direction:column;align-items:center;justify-content:center;width:46px;height:64px;border:2px solid #b5b5b5;border-radius:6px;background:#ececec;color:var(--muted);font-weight:700;"
        }
    }
}

fn domino_mark(d: Domino) -> &'static str {
    match d {
        Domino::Base | Domino::Follows => "✓",
        Domino::Fails => "✗",
        Domino::NotReached => "·",
    }
}

/// Text of the verdict banner and the explanation (plain strings, no TeX).
fn banner_text(m: &Model) -> String {
    match m.least {
        None => format!(
            "No failure among n = {} … {}: the base case P({}) holds and so does every later case shown.",
            m.a,
            m.a + WINDOW,
            m.a
        ),
        Some(least) if least == m.a => format!(
            "least failure m = {least} because the base case P({least}) is false: there is no first domino."
        ),
        Some(least) => format!(
            "least failure m = {least} because P({}) holds and P({least}) fails.",
            least - 1
        ),
    }
}

fn why_text(m: &Model) -> String {
    let s = m.info.step_valid_from;
    match m.least {
        None if m.a >= s => format!(
            "The base case P({a}) holds, and the step below proves P(k) ⇒ P(k+1) for every k ≥ {s}, which includes every k ≥ {a}. Each domino is knocked over by the one before it, so P(n) holds for every n ≥ {a}.",
            a = m.a
        ),
        None => format!(
            "All cases shown hold, but the step below is only proved for k ≥ {s}, and the start {a} is smaller, so this display is evidence, not yet a proof for every n ≥ {a}.",
            a = m.a
        ),
        Some(least) if least == m.a => format!(
            "P({least}) is false, so induction starting at {least} has no base case. Look at the table: the two sides differ (or the inequality fails) at n = {least}. Moving the start to a later value where the chain holds can repair this."
        ),
        Some(least) => {
            let k = least - 1;
            if k < s {
                format!(
                    "The set of failures is nonempty, so it has a least element m = {least} (well-ordering). Since m is least, P({k}) holds, yet P({least}) is false: the implication P(k) ⇒ P(k+1) breaks at k = {k}. The step below is valid only for k ≥ {s}, and k = {k} is outside that range, so the proof of the step does not reach it."
                )
            } else {
                format!(
                    "The least failure is m = {least}: P({k}) holds but P({least}) is false, so the step must break at k = {k}."
                )
            }
        }
    }
}

#[component]
pub fn InductionStepper() -> impl IntoView {
    let claims: Vec<ClaimId> = ClaimId::ALL.to_vec();
    let claim: RwSignal<ClaimId> = RwSignal::new(ClaimId::SumFirstN);
    let start_text = RwSignal::new(claim_info(ClaimId::SumFirstN).stated_start.to_string());
    let outcome = Memo::new(move |_| compute(claim.get(), &start_text.get()));

    let info = crate::content::s4_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_STEPPER)
        .expect("stepper lab is registered");

    // Move the start by `delta`, from the last parsable value (or the stated start).
    let shift = move |delta: i64| {
        let current = parse_lab_int(&start_text.get_untracked())
            .unwrap_or(claim_info(claim.get_untracked()).stated_start);
        let lowest = claim_info(claim.get_untracked()).domain_start;
        let next = current.saturating_add(delta).clamp(lowest, MAX_START);
        start_text.set(next.to_string());
    };

    let claim_list = claims
        .into_iter()
        .map(|id| {
            let ci = claim_info(id);
            let label = ci.name;
            view! {
                <label class="option" style="display:flex;gap:8px;align-items:center;padding:3px 0;">
                    <input
                        type="radio"
                        name="induction-stepper-claim"
                        data-testid=format!("induction-stepper-claim-{}", slug(id))
                        prop:checked=move || claim.get() == id
                        on:change=move |_| {
                            claim.set(id);
                            start_text.set(claim_info(id).stated_start.to_string());
                        }
                    />
                    <span>{label}</span>
                </label>
            }
        })
        .collect_view();

    let statement = move || {
        let ci = claim_info(claim.get());
        let cite = ci.notes_ref.unwrap_or("our own example");
        view! {
            <div data-testid="induction-stepper-statement">
                <p>"Claim " <Math tex="P(n)" /> ":"</p>
                <Math tex=ci.statement_tex.to_string() display=true />
                <p class="lab-note">
                    {format!("Source: {cite}. Stated for n ≥ {}.", ci.stated_start)}
                </p>
            </div>
        }
    };

    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="induction-stepper-error" role="alert">{msg}</p>
        }
        .into_any(),
        Outcome::Ok(m) => {
            let m = *m;
            let base_row = m.rows.first().copied();
            let base_verdict = match base_row {
                Some(r) => format!(
                    "Base case P({}) is {}.",
                    m.a,
                    if r.holds { "true" } else { "false" }
                ),
                None => "No cases to show.".to_string(),
            };
            let banner_class = if m.least.is_some() {
                "lab-error"
            } else {
                "feedback-ok"
            };
            let banner = banner_text(&m);
            let least_num = m.least.map(|l| l.to_string()).unwrap_or_default();
            let dominoes_view = m
                .chain
                .iter()
                .zip(m.rows.iter())
                .map(|(d, row)| {
                    let d = *d;
                    let title = if d == Domino::NotReached {
                        format!("n = {}: not reached, an earlier domino did not fall", row.n)
                    } else {
                        case_text(&m.info, row)
                    };
                    view! {
                        <li
                            tabindex="0"
                            data-testid=format!("induction-stepper-domino-{}", row.n)
                            data-state=state_name(d)
                            title=title.clone()
                            aria-label=title
                            style=domino_style(d)
                        >
                            <span>{row.n}</span>
                            <span aria-hidden="true">{domino_mark(d)}</span>
                        </li>
                    }
                })
                .collect_view();
            let lhs_head = m.info.lhs_tex.to_string();
            let rhs_head = m.info.rhs_tex.to_string();
            let rel_head = match m.info.relation {
                Relation::DivisibleBy => "6 divides it?",
                _ => "P(n)",
            };
            let body_rows = m
                .rows
                .iter()
                .map(|row| {
                    let big =
                        row.lhs.den() > 1_000_000_000_000 || row.rhs.den() > 1_000_000_000_000;
                    let _ = big;
                    view! {
                        <tr data-holds=if row.holds { "true" } else { "false" }>
                            <td style=CELL>{row.n}</td>
                            <td style=CELL>{row.lhs.to_string()}</td>
                            <td style=CELL>{row.rhs.to_string()}</td>
                            <td style=CELL>{if row.holds { "true ✓" } else { "false ✗" }}</td>
                        </tr>
                    }
                })
                .collect_view();
            let step_lines = m
                .info
                .step
                .iter()
                .enumerate()
                .map(|(i, line)| {
                    let style = if line.uses_hypothesis {
                        "background:var(--accent-soft);border-left:4px solid var(--accent);padding:4px 10px;margin:6px 0;border-radius:4px;"
                    } else {
                        "padding:4px 10px;margin:6px 0;border-left:4px solid transparent;"
                    };
                    view! {
                        <div
                            data-testid=format!("induction-stepper-step-line-{i}")
                            data-hypothesis=if line.uses_hypothesis { "true" } else { "false" }
                            style=style
                        >
                            {line.uses_hypothesis.then(|| view! { <span class="lab-note" style="display:block;font-weight:700;">"uses the induction hypothesis"</span> })}
                            <Math tex=line.tex.to_string() />
                        </div>
                    }
                })
                .collect_view();
            let why = why_text(&m);
            view! {
                <div class="lab-results">
                    <p data-testid="induction-stepper-base" role="status">{base_verdict}</p>
                    <p class=banner_class data-testid="induction-stepper-banner" role="status">
                        {banner}
                    </p>
                    <p class="lab-note">
                        "Least failure: "
                        <strong data-testid="induction-stepper-least-failure">
                            {if m.least.is_some() { least_num } else { "none".to_string() }}
                        </strong>
                    </p>
                    <h4>"Dominoes"</h4>
                    <ol
                        data-testid="induction-stepper-dominoes"
                        aria-label="Domino chain from the start value"
                        style="display:flex;gap:6px;flex-wrap:wrap;list-style:none;padding:0;margin:8px 0;"
                    >
                        {dominoes_view}
                    </ol>
                    <h4>"Table of cases"</h4>
                    <div style="overflow-x:auto;">
                        <table data-testid="induction-stepper-table" style="border-collapse:collapse;">
                            <thead>
                                <tr>
                                    <th style=CELL>"n"</th>
                                    <th style=CELL><Math tex=lhs_head /></th>
                                    <th style=CELL><Math tex=rhs_head /></th>
                                    <th style=CELL>{rel_head}</th>
                                </tr>
                            </thead>
                            <tbody>{body_rows}</tbody>
                        </table>
                    </div>
                    <h4>"The inductive step"</h4>
                    <div data-testid="induction-stepper-step">{step_lines}</div>
                    <div data-testid="induction-stepper-why">
                        <WhyPanel>
                            <p>{why}</p>
                            <p class="lab-note">
                                "In the step text, highlighted lines are the places where the induction hypothesis is used."
                            </p>
                        </WhyPanel>
                    </div>
                </div>
            }
            .into_any()
        }
    };

    view! {
        <LabFrame info=info>
            <div style="display:grid;grid-template-columns:minmax(200px,260px) 1fr;gap:20px;align-items:start;">
                <fieldset style="border:1px solid var(--line);border-radius:8px;">
                    <legend>"Claim"</legend>
                    {claim_list}
                </fieldset>
                <div>
                    {statement}
                    <div class="controls">
                        <label class="field">
                            <span>"Start a (0 to 30)"</span>
                            <input
                                type="text"
                                inputmode="numeric"
                                data-testid="induction-stepper-start"
                                autocomplete="off"
                                prop:value=move || start_text.get()
                                on:input=move |ev| start_text.set(event_target_value(&ev))
                                on:keydown=move |ev| match ev.key().as_str() {
                                    "ArrowUp" => { ev.prevent_default(); shift(1) }
                                    "ArrowDown" => { ev.prevent_default(); shift(-1) }
                                    _ => {}
                                }
                            />
                        </label>
                        <div
                            role="group"
                            aria-label="Move the start (arrow keys left and right)"
                            style="display:flex;gap:6px;align-items:end;"
                            on:keydown=move |ev| match ev.key().as_str() {
                                "ArrowRight" => { ev.prevent_default(); shift(1) }
                                "ArrowLeft" => { ev.prevent_default(); shift(-1) }
                                _ => {}
                            }
                        >
                            <button data-testid="induction-stepper-down" aria-label="Decrease the start" on:click=move |_| shift(-1)>"−"</button>
                            <button data-testid="induction-stepper-up" aria-label="Increase the start" on:click=move |_| shift(1)>"+"</button>
                        </div>
                    </div>
                    {results}
                </div>
            </div>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: ClaimId, text: &str) -> Model {
        match compute(id, text) {
            Outcome::Ok(m) => *m,
            Outcome::Error(e) => panic!("unexpected error {e}"),
        }
    }

    #[test]
    fn junk_input_gives_errors() {
        for t in [
            "",
            "abc",
            "1e3",
            "1234567890123456789012345",
            "-1",
            "31",
            " ",
            "+",
        ] {
            for id in ClaimId::ALL {
                assert!(matches!(compute(id, t), Outcome::Error(_)), "{t:?} {id:?}");
            }
        }
    }

    #[test]
    fn zero_start_for_sum_claims_is_a_message() {
        for id in [
            ClaimId::SumFirstN,
            ClaimId::SumCubes,
            ClaimId::Telescoping,
            ClaimId::OddSquares,
        ] {
            assert!(matches!(compute(id, "0"), Outcome::Error(_)));
        }
        assert!(matches!(compute(ClaimId::SevenPow, "0"), Outcome::Ok(_)));
    }

    #[test]
    fn rational_inequality_from_one_fails_at_two() {
        let m = model(ClaimId::RationalIneq, "1");
        assert_eq!(m.least, Some(2));
        assert!(banner_text(&m).contains("m = 2"));
        let m7 = model(ClaimId::RationalIneq, "7");
        assert_eq!(m7.least, None);
        assert!(m7
            .chain
            .iter()
            .all(|d| matches!(d, Domino::Base | Domino::Follows)));
    }

    #[test]
    fn every_claim_every_start_is_total() {
        for id in ClaimId::ALL {
            for a in 0..=MAX_START {
                match compute(id, &a.to_string()) {
                    Outcome::Ok(m) => {
                        assert_eq!(m.rows.len(), m.chain.len());
                        let _ = (banner_text(&m), why_text(&m));
                    }
                    Outcome::Error(_) => assert!(a < claim_info(id).domain_start),
                }
            }
        }
    }
}
