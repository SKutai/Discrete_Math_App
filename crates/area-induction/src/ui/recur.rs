//! Recurrence vs closed form (Notes §4.2, Propositions 4.2.0.3 and 4.2.0.4, Exercises 4.2.1.1,
//! 4.2.1.3, 4.2.1.5 in our variants): exact terms from the recurrence next to a claimed closed
//! form, the first mismatch, and what one strong-induction step uses.
//!
//! Test ids (prefix `recurrence-closed-form-`): `pick-<key>` (library buttons, `aria-pressed`),
//! `recurrence`, `closed` (TeX of the recurrence and the claim), `source`, `input-upto`
//! (last index), `error`, `empty`, `verdict` (`data-first-mismatch`: `none` or the index),
//! `proof` (`data-bases-ok`, `data-first-bad-step`), `table` (focusable; Up/Down, Home/End select a
//! row), `row-<n>` (`data-match`, `data-selected`), `pick-n-<n>`, `rec-<n>`, `closed-<n>`,
//! `step` (`data-n`, `data-base`), `step-uses` (`data-k`, `data-k-minus-1`), `step-values`,
//! `step-verdict` (`data-holds`), `why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_2::LAB_RECURRENCE;
use crate::engine::common::EngineError;
use crate::engine::recur::{
    closed_terms, first_mismatch, info, largest_safe_upto, proof_check, step_check, terms,
    ProofCheck, RecId, RecInfo, ALL, MAX_UPTO,
};

const P: &str = "recurrence-closed-form-";

fn tid(part: &str) -> String {
    format!("{P}{part}")
}

#[derive(Debug, Clone, PartialEq)]
struct Row {
    n: u32,
    a: i128,
    c: i128,
}

#[derive(Debug, Clone, PartialEq)]
struct Model {
    info: RecInfo,
    upto: u32,
    rows: Vec<Row>,
    mismatch: Option<u32>,
    proof: ProofCheck,
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Ok(Box<Model>),
}

fn engine_message(rec: RecId, e: EngineError) -> String {
    match e {
        EngineError::Overflow => format!(
            "The terms are too large to compute exactly that far. For this recurrence use a last index of at most {}.",
            largest_safe_upto(rec)
        ),
        other => format!("This cannot be computed ({other}). Use a last index from 0 to {MAX_UPTO}."),
    }
}

fn compute(rec: RecId, upto_text: &str) -> Outcome {
    let Some(upto) = parse_lab_int(upto_text) else {
        // a whole number too long to parse is still a number: say it is out of range
        let digits = upto_text.trim().trim_start_matches(['+', '-']);
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
            return Outcome::Error(format!(
                "The last index must be a whole number from 0 to {MAX_UPTO}."
            ));
        }
        return Outcome::Error(format!(
            "Enter the last index as a whole number from 0 to {MAX_UPTO}, for example 10."
        ));
    };
    let Some(upto) = u32::try_from(upto).ok().filter(|u| *u <= MAX_UPTO) else {
        return Outcome::Error(format!(
            "The last index must be a whole number from 0 to {MAX_UPTO}."
        ));
    };
    let built = (|| {
        let a = terms(rec, upto)?;
        let c = closed_terms(rec, upto)?;
        let mismatch = first_mismatch(rec, upto)?;
        let proof = proof_check(rec, upto)?;
        Ok::<_, EngineError>((a, c, mismatch, proof))
    })();
    match built {
        Ok((a, c, mismatch, proof)) => {
            let inf = info(rec);
            let rows = a
                .iter()
                .zip(c.iter())
                .enumerate()
                .map(|(i, (a, c))| Row {
                    n: inf.start + u32::try_from(i).unwrap_or(0),
                    a: *a,
                    c: *c,
                })
                .collect();
            Outcome::Ok(Box::new(Model {
                info: inf,
                upto,
                rows,
                mismatch,
                proof,
            }))
        }
        Err(e) => Outcome::Error(engine_message(rec, e)),
    }
}

/// The letter the notes use for this sequence.
fn letter(rec: RecId) -> char {
    match rec {
        RecId::TwoPowPlusOne => 'g',
        _ => 'a',
    }
}

/// `a₁₀`: the term name with a Unicode subscript index.
fn term(rec: RecId, n: u32) -> String {
    let sub: String = n
        .to_string()
        .chars()
        .map(|c| {
            c.to_digit(10)
                .and_then(|d| char::from_u32(0x2080 + d))
                .unwrap_or(c)
        })
        .collect();
    format!("{}{sub}", letter(rec))
}

const CELL: &str = "padding:3px 16px 3px 6px;text-align:left;";

fn par(v: i128) -> String {
    if v < 0 {
        format!("({v})")
    } else {
        v.to_string()
    }
}

/// What the lab says about the selected index.
#[derive(Debug, Clone, PartialEq)]
struct Detail {
    n: u32,
    base: bool,
    /// `(k, k - 1)` when the step at `n` uses the hypothesis.
    uses: Option<(u32, u32)>,
    intro: String,
    values: String,
    verdict: String,
    holds: Option<bool>,
    tex: Option<String>,
}

fn row_of(md: &Model, n: u32) -> Option<&Row> {
    md.rows.iter().find(|r| r.n == n)
}

fn detail(md: &Model, n: u32) -> Option<Detail> {
    let row = row_of(md, n)?;
    let inf = md.info;
    let ok = row.a == row.c;
    if n < inf.start + 2 {
        return Some(Detail {
            n,
            base: true,
            uses: None,
            intro: format!(
                "n = {n} is a base case. The recurrence needs two earlier terms, and {t} has fewer, so its value is given: {t} = {}.",
                row.a,
                t = term(inf.id, n)
            ),
            values: format!("The closed form gives {} at n = {n}.", row.c),
            verdict: if ok {
                "The closed form agrees, so this base case checks.".to_string()
            } else {
                "The closed form disagrees with the given value: this base case fails.".to_string()
            },
            holds: Some(ok),
            tex: None,
        });
    }
    let (k, k1) = (n - 1, n - 2);
    let (r1, r2) = (row_of(md, k)?, row_of(md, k1)?);
    let step = step_check(inf.id, n).ok().flatten()?;
    let actual = format!(
        "Recurrence: {tn} = {p}·{tk} + {q}·{tk1} = {p}·{x} + {q}·{y} = {v}.",
        tn = term(inf.id, n),
        tk = term(inf.id, k),
        tk1 = term(inf.id, k1),
        p = par(inf.p),
        q = par(inf.q),
        x = par(r1.a),
        y = par(r2.a),
        v = row.a
    );
    let tex = format!(
        r"{p} \cdot {x} + {q} \cdot {y} = {v}",
        p = par(inf.p),
        q = par(inf.q),
        x = par(step.at_k),
        y = par(step.at_k_minus_1),
        v = step.combined
    );
    Some(Detail {
        n,
        base: false,
        uses: Some((k, k1)),
        intro: format!(
            "This step used the induction hypothesis at indices k = {k} and k − 1 = {k1}, to reach k + 1 = {n}. It looks back two places, which is why there are two base cases."
        ),
        values: actual,
        verdict: if step.holds {
            format!(
                "Feeding the formula's values at {k} and {k1} ({} and {}) into the recurrence gives {}, which is exactly the formula's value at {n}. The step holds here.",
                step.at_k, step.at_k_minus_1, step.combined
            )
        } else {
            format!(
                "Feeding the formula's values at {k} and {k1} ({} and {}) into the recurrence gives {}, but the formula's value at {n} is {}. The step fails here.",
                step.at_k, step.at_k_minus_1, step.combined, step.target
            )
        },
        holds: Some(step.holds),
        tex: Some(tex),
    })
}

/// The algebra of the step for general `k` (the hypothesis at `k` and `k - 1`).
fn identity_tex(rec: RecId) -> &'static str {
    match rec {
        RecId::TwoPowPlusOne => {
            r"3(2^k + 1) - 2(2^{k-1} + 1) = 3\cdot 2^k + 3 - 2^k - 2 = 2\cdot 2^k + 1 = 2^{k+1} + 1"
        }
        RecId::ThreeTwoPow => {
            r"\begin{aligned} a_k + 2a_{k-1} &= \bigl(3\cdot 2^{k-1} + 2(-1)^k\bigr) + 2\bigl(3\cdot 2^{k-2} + 2(-1)^{k-1}\bigr) \\ &= 3\cdot 2^{k-1} + 3\cdot 2^{k-1} + 2(-1)^k - 4(-1)^k \\ &= 3\cdot 2^k + 2(-1)^{k+1} \end{aligned}"
        }
        RecId::FourSix => {
            r"\begin{aligned} 10\cdot\dfrac{4^k + 6^k}{2} - 24\cdot\dfrac{4^{k-1} + 6^{k-1}}{2} &= 5\cdot 4^k + 5\cdot 6^k - 3\cdot 4^k - 2\cdot 6^k \\ &= 2\cdot 4^k + 3\cdot 6^k = \dfrac{4^{k+1} + 6^{k+1}}{2} \end{aligned}"
        }
        RecId::ThreePow => {
            r"7\cdot 3^k - 12\cdot 3^{k-1} = 7\cdot 3^k - 4\cdot 3^k = 3\cdot 3^k = 3^{k+1}"
        }
        RecId::DoubleRoot => {
            r"6(k+1)3^k - 9k\cdot 3^{k-1} = 6(k+1)3^k - 3k\cdot 3^k = (3k+6)3^k = (k+2)3^{k+1}"
        }
        RecId::WrongClaim => {
            r"(2^k - 1) + 2(2^{k-1} - 1) = 2^k + 2^k - 3 = 2^{k+1} - 3 \ne 2^{k+1} - 1"
        }
    }
}

fn why_text(inf: &RecInfo, md: Option<&Model>) -> String {
    if inf.correct {
        "A proof of this closed form by strong induction has two base cases, because the recurrence looks back two places, and one step. In the step, the hypothesis supplies the formula at k and at k − 1; pushing those two values through the recurrence must give the formula at k + 1. For general k the algebra is:".to_string()
    } else {
        let at = md.and_then(|m| m.mismatch).map_or_else(String::new, |n| {
            format!(" The first mismatch is at n = {n}.")
        });
        format!(
            "This claim passes both base cases (a₀ = 0 and a₁ = 1 agree with 2^n − 1), which is exactly why it looks plausible. The step is where it breaks: pushing the formula's values at k and k − 1 through the recurrence gives 2^(k+1) − 3, never 2^(k+1) − 1, so no induction can go through.{at} The true closed form is (2^n − (−1)^n)/3."
        )
    }
}

fn row_style(selected: bool, matches: bool) -> String {
    let bg = if matches {
        "transparent"
    } else {
        "var(--warm-soft)"
    };
    let outline = if selected {
        "outline:3px solid var(--accent);outline-offset:-3px;"
    } else {
        ""
    };
    format!("background:{bg};{outline}")
}

fn shift_text(text: &str, delta: i64) -> String {
    let current = parse_lab_int(text).unwrap_or(0);
    current
        .saturating_add(delta)
        .clamp(0, i64::from(MAX_UPTO))
        .to_string()
}

#[component]
pub fn RecurrenceClosedForm() -> impl IntoView {
    let rec = RwSignal::new(RecId::TwoPowPlusOne);
    let upto_text = RwSignal::new(String::from("10"));
    let selected = RwSignal::new(None::<u32>);
    let outcome = Memo::new(move |_| compute(rec.get(), &upto_text.get()));

    let lab_info = crate::content::s4_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_RECURRENCE)
        .expect("recurrence lab is registered");

    // The effective selection: the user's pick (clamped to the rows), else the first mismatch,
    // else the first step.
    let effective = move |md: &Model| -> Option<u32> {
        let first = md.rows.first()?.n;
        let last = md.rows.last()?.n;
        if let Some(n) = selected.get() {
            return Some(n.clamp(first, last));
        }
        if let Some(m) = md.mismatch {
            return Some(m);
        }
        Some((md.info.start + 2).clamp(first, last))
    };

    let on_table_key = move |ev: leptos::ev::KeyboardEvent| {
        let Outcome::Ok(md) = outcome.get_untracked() else {
            return;
        };
        let Some(cur) = effective(&md) else {
            return;
        };
        let (Some(first), Some(last)) = (md.rows.first(), md.rows.last()) else {
            return;
        };
        let next = match ev.key().as_str() {
            "ArrowDown" => cur.saturating_add(1),
            "ArrowUp" => cur.saturating_sub(1),
            "Home" => first.n,
            "End" => last.n,
            _ => return,
        };
        ev.prevent_default();
        selected.set(Some(next.clamp(first.n, last.n)));
    };

    let library = ALL
        .iter()
        .map(|&r| {
            let inf = info(r);
            view! {
                <button
                    type="button"
                    class="btn"
                    data-testid=tid(&format!("pick-{}", inf.key))
                    aria-pressed=move || if rec.get() == r { "true" } else { "false" }
                    style=move || if rec.get() == r {
                        "outline:3px solid var(--accent);outline-offset:1px;font-weight:700;"
                    } else {
                        ""
                    }
                    on:click=move |_| {
                        rec.set(r);
                        selected.set(None);
                    }
                >
                    {inf.name}
                </button>
            }
        })
        .collect_view();

    let results = move || {
        let r = rec.get();
        let inf = info(r);
        match outcome.get() {
            Outcome::Error(msg) => view! {
                <p class="lab-error" data-testid=tid("error") role="alert">{msg}</p>
                <div data-testid=tid("why")>
                    <WhyPanel>
                        <p>{why_text(&inf, None)}</p>
                        <Math tex=identity_tex(r).to_string() display=true />
                    </WhyPanel>
                </div>
            }
            .into_any(),
            Outcome::Ok(md) => {
                let md = *md;
                let sel = effective(&md);
                let det = sel.and_then(|n| detail(&md, n));
                let verdict_attr = md
                    .mismatch
                    .map_or_else(|| "none".to_string(), |n| n.to_string());
                let verdict = match md.mismatch {
                    Some(n) => {
                        let row = row_of(&md, n);
                        let (a, c) = row.map_or((0, 0), |r| (r.a, r.c));
                        format!(
                            "First mismatch at n = {n}: the recurrence gives {a}, the claimed formula gives {c}. The formula is false."
                        )
                    }
                    None if md.rows.is_empty() => format!(
                        "No terms yet: this sequence starts at n = {}.",
                        md.info.start
                    ),
                    None => format!(
                        "The formula agrees with the recurrence for every n from {} to {}. That is evidence for a finite range, not a proof; the induction below is the proof.",
                        md.info.start, md.upto
                    ),
                };
                let pc = md.proof.clone();
                let proof_line = {
                    let lead = if md.rows.is_empty() {
                        "Base cases (checked on their own, whatever the last index)"
                    } else {
                        "Base cases"
                    };
                    let bases = if pc.bases_ok {
                        format!(
                            "{lead}: the formula gives {} and {} correctly.",
                            term(inf.id, inf.start),
                            term(inf.id, inf.start + 1)
                        )
                    } else {
                        format!(
                            "{lead}: the formula fails at n = {}.",
                            pc.first_bad_base.unwrap_or(inf.start)
                        )
                    };
                    let steps = match pc.first_bad_step {
                        Some(n) => format!("Steps: the formula's values do not reproduce themselves at n = {n}, so the step fails."),
                        None if md.upto < inf.start + 2 => {
                            "Steps: none to check yet (raise the last index).".to_string()
                        }
                        None => format!(
                            "Steps: the step holds for every n from {} to {}.",
                            inf.start + 2,
                            md.upto
                        ),
                    };
                    format!("{bases} {steps}")
                };
                let rows = md
                    .rows
                    .iter()
                    .map(|row| {
                        let n = row.n;
                        let m = row.a == row.c;
                        let is_sel = sel == Some(n);
                        let base = n < inf.start + 2;
                        view! {
                            <tr
                                data-testid=tid(&format!("row-{n}"))
                                data-match=if m { "true" } else { "false" }
                                data-base=if base { "true" } else { "false" }
                                data-selected=if is_sel { "true" } else { "false" }
                                style=row_style(is_sel, m)
                            >
                                <td style=CELL>
                                    <button
                                        type="button"
                                        tabindex="-1"
                                        class="btn"
                                        data-testid=tid(&format!("pick-n-{n}"))
                                        aria-pressed=if is_sel { "true" } else { "false" }
                                        aria-label=format!("Select n = {n}")
                                        on:click=move |_| selected.set(Some(n))
                                    >
                                        {n.to_string()}
                                    </button>
                                </td>
                                <td style=format!("{CELL}overflow-wrap:anywhere;word-break:break-all;") data-testid=tid(&format!("rec-{n}"))>{row.a.to_string()}</td>
                                <td style=format!("{CELL}overflow-wrap:anywhere;word-break:break-all;") data-testid=tid(&format!("closed-{n}"))>{row.c.to_string()}</td>
                                <td style=CELL>{if m { "✓" } else { "✗" }}</td>
                            </tr>
                        }
                    })
                    .collect_view();
                let table = if md.rows.is_empty() {
                    view! {
                        <p data-testid=tid("empty")>
                            {format!("Nothing to show: the first term of this sequence is {}.", term(inf.id, inf.start))}
                        </p>
                    }
                    .into_any()
                } else {
                    view! {
                        <div
                            data-testid=tid("table")
                            role="group"
                            tabindex="0"
                            aria-label="Terms, use the up and down arrow keys to select a row"
                            on:keydown=on_table_key
                            style="max-height:360px;overflow:auto;margin:8px 0;"
                        >
                            <table style="border-collapse:collapse;width:100%;table-layout:fixed;">
                                <thead>
                                    <tr>
                                        <th scope="col" style=CELL>"n"</th>
                                        <th scope="col" style=CELL>"From the recurrence"</th>
                                        <th scope="col" style=CELL>"From the closed form"</th>
                                        <th scope="col" style=CELL>"Equal?"</th>
                                    </tr>
                                </thead>
                                <tbody>{rows}</tbody>
                            </table>
                        </div>
                    }
                    .into_any()
                };
                let step_view = det.map(|d| {
                    let uses = d.uses.map(|(k, k1)| {
                        view! {
                            <p
                                data-testid=tid("step-uses")
                                data-k=k.to_string()
                                data-k-minus-1=k1.to_string()
                                role="status"
                            >
                                {d.intro.clone()}
                            </p>
                        }
                    });
                    let base_intro = d.base.then(|| {
                        view! { <p data-testid=tid("step-uses") role="status">{d.intro.clone()}</p> }
                    });
                    let tex = d.tex.clone();
                    view! {
                        <div
                            data-testid=tid("step")
                            data-n=d.n.to_string()
                            data-base=if d.base { "true" } else { "false" }
                        >
                            <h4>{format!("Selected index n = {}", d.n)}</h4>
                            {uses}
                            {base_intro}
                            <p data-testid=tid("step-values")>{d.values.clone()}</p>
                            {tex.map(|t| view! { <Math tex=t display=true /> })}
                            <p
                                data-testid=tid("step-verdict")
                                data-holds=match d.holds {
                                    Some(true) => "true",
                                    Some(false) => "false",
                                    None => "n/a",
                                }
                                role="status"
                            >
                                {d.verdict.clone()}
                            </p>
                        </div>
                    }
                });
                view! {
                    <div class="lab-results">
                        <div data-testid=tid("recurrence")>
                            <Math tex=format!(r"{},\quad {}", inf.init_tex, inf.rec_tex) display=true />
                        </div>
                        <div data-testid=tid("closed")>
                            <Math tex=format!(r"\text{{Claim: }}\ {}", inf.closed_tex) display=true />
                        </div>
                        <p class="lab-note" data-testid=tid("source")>{format!("Source: {}.", inf.source)}</p>
                        <p
                            class="verdict"
                            data-testid=tid("verdict")
                            data-first-mismatch=verdict_attr
                            role="status"
                            aria-live="polite"
                        >
                            {verdict}
                        </p>
                        <p
                            data-testid=tid("proof")
                            data-bases-ok=if pc.bases_ok { "true" } else { "false" }
                            data-first-bad-step=pc.first_bad_step.map_or_else(|| "none".to_string(), |n| n.to_string())
                        >
                            {proof_line}
                        </p>
                        <p class="lab-note">"Click a row, or focus the table and use Up/Down (Home/End): the panel below shows which earlier terms that step uses."</p>
                        {table}
                        {step_view}
                        <div data-testid=tid("why")>
                            <WhyPanel>
                                <p>{why_text(&inf, Some(&md))}</p>
                                <Math tex=identity_tex(r).to_string() display=true />
                            </WhyPanel>
                        </div>
                    </div>
                }
                .into_any()
            }
        }
    };

    view! {
        <LabFrame info=lab_info>
            <div class="controls">
                <div role="group" aria-label="Recurrence library" style="display:flex;flex-wrap:wrap;gap:8px;">
                    {library}
                </div>
                <label class="field">
                    <span>{format!("Last index n (0 to {MAX_UPTO})")}</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid=tid("input-upto")
                        prop:value=move || upto_text.get()
                        on:input=move |ev| upto_text.set(event_target_value(&ev))
                        on:keydown=move |ev| match ev.key().as_str() {
                            "ArrowUp" => {
                                ev.prevent_default();
                                upto_text.set(shift_text(&upto_text.get_untracked(), 1));
                            }
                            "ArrowDown" => {
                                ev.prevent_default();
                                upto_text.set(shift_text(&upto_text.get_untracked(), -1));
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

    fn ok(rec: RecId, upto: &str) -> Model {
        match compute(rec, upto) {
            Outcome::Ok(md) => *md,
            Outcome::Error(e) => panic!("unexpected error {e}"),
        }
    }

    #[test]
    fn defaults() {
        let md = ok(RecId::TwoPowPlusOne, "10");
        assert_eq!(md.rows.len(), 10);
        assert_eq!(
            md.rows[9],
            Row {
                n: 10,
                a: 1025,
                c: 1025
            }
        );
        assert_eq!(md.mismatch, None);
        let d = detail(&md, 4).unwrap();
        assert_eq!(d.uses, Some((3, 2)));
        assert!(d.intro.contains("k = 3 and k − 1 = 2"));
        assert_eq!(d.holds, Some(true));
        assert!(detail(&md, 2).unwrap().base);
        assert!(detail(&md, 11).is_none());
        assert!(detail(&md, 0).is_none());
    }

    #[test]
    fn wrong_claim() {
        let md = ok(RecId::WrongClaim, "10");
        assert_eq!(md.mismatch, Some(2));
        assert!(md.proof.bases_ok);
        assert_eq!(md.proof.first_bad_step, Some(2));
        let d = detail(&md, 2).unwrap();
        assert_eq!(d.holds, Some(false));
        assert!(d.verdict.contains("fails"));
    }

    #[test]
    fn edge_indices() {
        assert!(ok(RecId::TwoPowPlusOne, "0").rows.is_empty());
        assert_eq!(ok(RecId::FourSix, "0").rows.len(), 1);
        assert_eq!(ok(RecId::TwoPowPlusOne, "1").rows.len(), 1);
        assert_eq!(ok(RecId::TwoPowPlusOne, "60").rows.len(), 60);
        assert_eq!(ok(RecId::TwoPowPlusOne, " +7 ").upto, 7);
    }

    #[test]
    fn every_row_has_detail() {
        for r in ALL {
            let md = ok(r, &largest_safe_upto(r).to_string());
            for row in &md.rows {
                assert!(detail(&md, row.n).is_some(), "{r:?} {}", row.n);
            }
        }
    }

    #[test]
    fn junk_and_overflow_are_messages() {
        for t in [
            "",
            "abc",
            "1e3",
            "-1",
            "61",
            "1000",
            "1.5",
            "99999999999999999999999",
        ] {
            assert!(
                matches!(compute(RecId::TwoPowPlusOne, t), Outcome::Error(_)),
                "{t:?}"
            );
        }
        match compute(RecId::FourSix, "60") {
            Outcome::Error(m) => assert!(m.contains("too large"), "{m}"),
            Outcome::Ok(_) => panic!("expected overflow message"),
        }
    }

    #[test]
    fn long_numbers_are_out_of_range_not_junk() {
        for t in ["1234567890123456789012345", "-99999999999999999999999"] {
            match compute(RecId::TwoPowPlusOne, t) {
                Outcome::Error(m) => assert!(m.contains("must be a whole number from 0"), "{m}"),
                Outcome::Ok(_) => panic!("{t}"),
            }
        }
        for t in ["", "-", "abc", "+"] {
            match compute(RecId::TwoPowPlusOne, t) {
                Outcome::Error(m) => assert!(m.starts_with("Enter the last index"), "{t:?}: {m}"),
                Outcome::Ok(_) => panic!("{t:?}"),
            }
        }
    }

    #[test]
    fn shifting() {
        assert_eq!(shift_text("abc", 1), "1");
        assert_eq!(shift_text("60", 1), "60");
        assert_eq!(shift_text("0", -1), "0");
    }

    #[test]
    fn identities_are_present() {
        for r in ALL {
            assert!(!identity_tex(r).is_empty());
            assert!(!why_text(&info(r), None).is_empty());
        }
    }
}
