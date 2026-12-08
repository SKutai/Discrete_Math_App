//! Lab "Claim refuter" (Notes §2.2, set implications over A, B, C).
//!
//! Test ids all start with `claim-refuter-`: `claim-input` (+ `claim-palette-<name>`, `claim-error`),
//! `preset-<n>`, `result` (attribute `data-result` = `counterexample` | `none` | `vacuous`),
//! `verdict`, `sets`, `hyp-eval`, `hyp-sides`, `concl-eval`, `concl-sides`, `counts`, `evidence`,
//! `why`, `blocked`.

use dm_ui_kit::{LabFrame, VerdictLine, WhyPanel};
use leptos::prelude::*;

use super::widgets::{FormulaError, FormulaInput, SymbolKey};
use crate::content::s2_2::LAB_REFUTER;
use crate::engine::expr::{Expr, Mode, Rel};
use crate::engine::print::to_text as raw_to_text;
use crate::engine::refuter::{
    parse_claim, refute, Claim, Counterexample, Evaluated, Relation, Report, TRIPLES,
};

const P: &str = "claim-refuter";

const PRESETS: [&str; 5] = [
    "A ∪ C = B ∪ C ⇒ A = B",
    "A ∩ C = B ∩ C ⇒ A = B",
    "A ⊆ B ⇒ A ∩ C ⊆ B ∩ C",
    "A - C ⊆ B ⇒ A ⊆ B ∪ C",
    "A ∩ B ⊆ C ⇒ A ⊆ C",
];

/// Everything the lab shows for one typed claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    pub claim: Claim,
    pub report: Report,
}

/// Reads and searches a claim. Total: never panics.
pub(super) fn analyse(text: &str) -> Result<Outcome, FormulaError> {
    let claim = parse_claim(text).map_err(|e| FormulaError {
        span: e.span,
        message: e.message,
    })?;
    let report = refute(&claim).map_err(|m| FormulaError {
        span: 0..text.chars().count(),
        message: m,
    })?;
    Ok(Outcome { claim, report })
}

pub(super) fn set_text(s: &std::collections::BTreeSet<i64>) -> String {
    if s.is_empty() {
        "∅".to_string()
    } else {
        let v: Vec<String> = s.iter().map(|x| x.to_string()).collect();
        format!("{{{}}}", v.join(", "))
    }
}

fn rel_text(r: Rel) -> &'static str {
    match r {
        Rel::Subset => "⊆",
        Rel::Equal => "=",
    }
}

/// Display form: the complement A^U is shown with a superscript U.
fn to_text(e: &Expr, m: Mode) -> String {
    raw_to_text(e, m).replace("^U", "ᵁ")
}

fn relation_text(r: &Relation) -> String {
    format!(
        "{} {} {}",
        to_text(&r.lhs, Mode::Set),
        rel_text(r.rel),
        to_text(&r.rhs, Mode::Set)
    )
}

/// "A ∪ C = {1} and B ∪ C = {1}".
fn sides_text(r: &Relation, e: &Evaluated) -> String {
    format!(
        "{} = {} and {} = {}",
        to_text(&r.lhs, Mode::Set),
        set_text(&e.lhs),
        to_text(&r.rhs, Mode::Set),
        set_text(&e.rhs)
    )
}

/// Why the relation is true or false on the triple.
fn reason(r: &Relation, e: &Evaluated) -> String {
    let (l, rr) = (to_text(&r.lhs, Mode::Set), to_text(&r.rhs, Mode::Set));
    match (r.rel, e.holds) {
        (Rel::Equal, true) => format!("the two sides are the same set, so {l} = {rr} is true"),
        (Rel::Equal, false) => {
            let x = e.differing.unwrap_or(0);
            let (inl, side) = if e.lhs.contains(&x) {
                (&l, &rr)
            } else {
                (&rr, &l)
            };
            format!("{x} is in {inl} but not in {side}, so {l} = {rr} is false")
        }
        (Rel::Subset, true) => {
            format!("every element of {l} is in {rr}, so {l} ⊆ {rr} is true")
        }
        (Rel::Subset, false) => {
            let x = e.missing.unwrap_or(0);
            format!("{x} is in {l} but not in {rr}, so {l} ⊆ {rr} is false")
        }
    }
}

fn result_kind(o: &Outcome) -> &'static str {
    if o.report.counterexample.is_some() {
        "counterexample"
    } else if o.report.vacuous() {
        "vacuous"
    } else {
        "none"
    }
}

pub(super) fn headline(o: &Outcome) -> String {
    match &o.report.counterexample {
        Some(ce) => format!(
            "Refuted: for A = {}, B = {}, C = {} the hypothesis is true and the conclusion is false.",
            set_text(&ce.triple.a),
            set_text(&ce.triple.b),
            set_text(&ce.triple.c)
        ),
        None if o.report.vacuous() => format!(
            "No counterexample, but only vacuously: the hypothesis is false for all {TRIPLES} choices of A, B, C ⊆ {{1, 2, 3}}."
        ),
        None => format!(
            "No counterexample among all {TRIPLES} choices of A, B, C ⊆ {{1, 2, 3}}: whenever the hypothesis was true ({} of the {TRIPLES} choices), the conclusion was true too.",
            o.report.hyp_true
        ),
    }
}

fn counts_text(r: &Report) -> String {
    format!(
        "Searched {TRIPLES} choices of A, B, C ⊆ {{1, 2, 3}}: the hypothesis is true for {}, and for {} of those the conclusion is false.",
        r.hyp_true, r.counterexamples
    )
}

fn symbols() -> Vec<SymbolKey> {
    let k = |insert, label, name| SymbolKey {
        insert,
        label,
        name,
    };
    vec![
        k("A", "A", "a"),
        k("B", "B", "b"),
        k("C", "C", "c"),
        k(" ∩ ", "∩", "intersection"),
        k(" ∪ ", "∪", "union"),
        k(" - ", "−", "difference"),
        k("^U", "ᵁ", "complement"),
        k("(", "(", "open"),
        k(")", ")", "close"),
        k(" = ", "=", "equals"),
        k(" ⊆ ", "⊆", "subset"),
        k(" ⇒ ", "⇒", "implies"),
    ]
}

fn ce_view(o: &Outcome, ce: &Counterexample) -> impl IntoView {
    let hyp = &o.claim.hyp;
    let concl = &o.claim.concl;
    let sets = format!(
        "A = {}, B = {}, C = {}",
        set_text(&ce.triple.a),
        set_text(&ce.triple.b),
        set_text(&ce.triple.c)
    );
    let hs = sides_text(hyp, &ce.hyp);
    let cs = sides_text(concl, &ce.concl);
    let hr = reason(hyp, &ce.hyp);
    let cr = reason(concl, &ce.concl);
    let h_head = format!("Hypothesis {}: true", relation_text(hyp));
    let c_head = format!("Conclusion {}: false", relation_text(concl));
    let n = ce.index + 1;
    view! {
        <p data-testid=format!("{P}-sets")><strong>"First counterexample (choice number "{n}" of the search): "</strong>{sets}</p>
        <ul class="lab-list">
            <li>
                <strong>{h_head}</strong>
                <br />
                <span data-testid=format!("{P}-hyp-sides")>{hs}</span>
                <br />
                <span data-testid=format!("{P}-hyp-eval")>{hr}</span>
            </li>
            <li>
                <strong>{c_head}</strong>
                <br />
                <span data-testid=format!("{P}-concl-sides")>{cs}</span>
                <br />
                <span data-testid=format!("{P}-concl-eval")>{cr}</span>
            </li>
        </ul>
    }
}

#[component]
pub fn ClaimRefuter() -> impl IntoView {
    let text = RwSignal::new(PRESETS[0].to_string());
    let generation = RwSignal::new(0usize);
    let info = crate::content::s2_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_REFUTER)
        .expect("registered");

    let analysis = Memo::new(move |_| analyse(&text.get()));
    let error = Signal::derive(move || analysis.get().err());

    let presets = PRESETS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let p = *p;
            view! {
                <button type="button" style=super::widgets::BTN_STYLE data-testid=format!("{P}-preset-{i}")
                    on:click=move |_| {
                        text.set(p.to_string());
                        generation.update(|g| *g += 1);
                    }>
                    {p}
                </button>
            }
        })
        .collect_view();

    let results = move || {
        let o = match analysis.get() {
            Ok(o) => o,
            Err(_) => {
                return view! {
                    <p class="lab-note" data-testid=format!("{P}-blocked")>
                        "Fix the claim above to run the search."
                    </p>
                }
                .into_any()
            }
        };
        let kind = result_kind(&o);
        let head = headline(&o);
        let counts = counts_text(&o.report);
        let detail = match &o.report.counterexample {
            Some(ce) => ce_view(&o, ce).into_any(),
            None => view! {
                <p>
                    {if o.report.vacuous() {
                        "The hypothesis never holds for these sets, so there is no choice to test the conclusion on. Such a claim is not a useful test of anything: change the hypothesis."
                    } else {
                        "Every choice that makes the hypothesis true also makes the conclusion true."
                    }}
                </p>
            }
            .into_any(),
        };
        let ok = o.report.counterexample.is_none();
        let why = if ok {
            "A claim \"if H then K\" is false as soon as one choice of sets makes H true and K false. The search tried every choice of A, B, C ⊆ {1, 2, 3} and found none. That is evidence for the claim, not a proof: the search only looked at subsets of {1, 2, 3}, while a proof has to cover arbitrary sets, for example by following an arbitrary element x through both statements."
        } else {
            "One choice of sets with the hypothesis true and the conclusion false is enough to show the claim is not true for all sets: the two lines above show both statements evaluated on that choice. The search goes through A, then B, then C, each in the order ∅, {1}, {2}, {1, 2}, {3}, {1, 3}, {2, 3}, {1, 2, 3}, so this is the first such choice it meets."
        };
        view! {
            <div class="lab-results" data-testid=format!("{P}-result") data-result=kind>
                <VerdictLine testid=format!("{P}-verdict") class=if ok { "ok".to_string() } else { "bad".to_string() }>
                    {head.clone()}
                </VerdictLine>
                {detail}
                <p class="lab-note" data-testid=format!("{P}-counts")>{counts}</p>
                <p class="lab-note" data-testid=format!("{P}-evidence")>
                    "A search over a finite universe can refute a claim but cannot prove it: finding no counterexample is evidence, not a proof."
                </p>
                <WhyPanel><p data-testid=format!("{P}-why")>{why}</p></WhyPanel>
            </div>
        }
        .into_any()
    };

    view! {
        <LabFrame info=info>
            <p class="lab-note">
                "Write the claim as: if H then K (or H ⇒ K), where H and K are each a statement X = Y or X ⊆ Y about A, B, C (written with ∩ ∪ − and ^U for complement in U = {1, 2, 3}). Pick an example or type your own."
            </p>
            <div role="group" aria-label="Examples" style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">
                {presets}
            </div>
            // A keyed list of one item: a preset click bumps `generation`, which builds a fresh input
            // (a plain re-render would only update the `value` attribute of the typed-in field).
            <For
                each=move || vec![generation.get()]
                key=|g| *g
                children=move |_| {
                    view! {
                        <FormulaInput
                            prefix="claim-refuter-claim"
                            label="Claim"
                            text=text
                            symbols=symbols()
                            error=error
                            on_enter=Callback::new(|_| {})
                        />
                    }
                }
            />
            {results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Outcome {
        analyse(s).unwrap_or_else(|e| panic!("{s}: {}", e.message))
    }

    #[test]
    fn cancellation_headline_and_reasons() {
        let o = ok("A ∪ C = B ∪ C ⇒ A = B");
        assert_eq!(result_kind(&o), "counterexample");
        assert_eq!(
            headline(&o),
            "Refuted: for A = ∅, B = {1}, C = {1} the hypothesis is true and the conclusion is false."
        );
        let ce = o.report.counterexample.clone().unwrap();
        assert_eq!(
            sides_text(&o.claim.hyp, &ce.hyp),
            "A ∪ C = {1} and B ∪ C = {1}"
        );
        assert_eq!(sides_text(&o.claim.concl, &ce.concl), "A = ∅ and B = {1}");
        assert_eq!(
            reason(&o.claim.concl, &ce.concl),
            "1 is in B but not in A, so A = B is false"
        );
        assert_eq!(
            reason(&o.claim.hyp, &ce.hyp),
            "the two sides are the same set, so A ∪ C = B ∪ C is true"
        );
    }

    #[test]
    fn true_claim_and_vacuous() {
        let o = ok("A ⊆ B ⇒ A ∩ C ⊆ B ∩ C");
        assert_eq!(result_kind(&o), "none");
        assert!(headline(&o).contains("No counterexample among all 512"));
        let o = ok("A^U = A ⇒ A = B");
        assert_eq!(result_kind(&o), "vacuous");
        assert!(headline(&o).contains("vacuously"));
    }

    #[test]
    fn presets_all_parse() {
        for p in PRESETS {
            let _ = ok(p);
        }
        assert_eq!(result_kind(&ok(PRESETS[3])), "none");
        assert_eq!(result_kind(&ok(PRESETS[2])), "none");
        assert_eq!(result_kind(&ok(PRESETS[4])), "counterexample");
    }

    #[test]
    fn junk_is_an_error() {
        for s in [
            "",
            "A = B",
            "⇒",
            "A = B ⇒ Q = Q",
            "((((",
            "A = B ⇒ A =",
            "if if",
        ] {
            assert!(analyse(s).is_err(), "{s}");
        }
    }
}
