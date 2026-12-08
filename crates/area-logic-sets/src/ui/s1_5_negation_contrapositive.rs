//! Lab "Negation stepper and contrapositive on integers" (Notes §1.5).
//!
//! Test ids all start with `negation-contrapositive-`.
//! Stepper: `neg-input` (+ `neg-palette-<name>`, `neg-error`), `preset-<name>`, `step`, `back`,
//! `all`, `reset`, `status` (attributes `data-shown`, `data-total`, `data-state`),
//! `steps` (the list), `line-<i>` (attributes `data-formula`, `data-rule`, `data-check`),
//! `rule-<i>`, `check-<i>`, `current` (attribute `data-formula`), `neg-why`.
//! Integers: `p-select`, `q-select`, `int-preset-<name>`, `statement-p`, `statement-q`,
//! `scan-note`, `cx-implication`, `cx-contrapositive` (attributes `data-values`, `data-count`),
//! `lists-same`, `vacuous`, `verdict` (attribute `data-result`), `int-why`.

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::widgets::{FormulaError, FormulaInput, SymbolKey, BTN_STYLE};
use crate::content::s1_5::LAB_NEGATION;
use crate::engine::expr::{vars, Expr, Mode};
use crate::engine::intpred::{scan, Contrast, IntPred, SCAN_HI, SCAN_LO};
use crate::engine::logic::{equivalent, negation_steps, Equivalence, NegRule, MAX_NEGATION_SIZE};
use crate::engine::parser::parse;
use crate::engine::print::{to_tex, to_text};

const P: &str = "negation-contrapositive";
const NEG: &str = "negation-contrapositive-neg";
/// Formulas with more variables than this are not table-checked step by step.
const MAX_CHECK_VARS: usize = 8;

// ---------------------------------------------------------------------------
// Pure part: the stepper
// ---------------------------------------------------------------------------

/// The law name, its statement in TeX and a stable key.
pub(super) fn rule_info(r: NegRule) -> (&'static str, &'static str, &'static str) {
    match r {
        NegRule::DeMorganAnd => (
            "de-morgan-and",
            "De Morgan's law for ∧",
            r"\sim(X \wedge Y) \equiv \sim X \vee \sim Y",
        ),
        NegRule::DeMorganOr => (
            "de-morgan-or",
            "De Morgan's law for ∨",
            r"\sim(X \vee Y) \equiv \sim X \wedge \sim Y",
        ),
        NegRule::DoubleNegation => ("double-negation", "Double negation", r"\sim\sim X \equiv X"),
        NegRule::NegImplication => (
            "negated-implication",
            "True negation of an implication",
            r"\sim(X \Rightarrow Y) \equiv X \wedge \sim Y",
        ),
        NegRule::NegIff => (
            "negated-biconditional",
            "Negation of a biconditional",
            r"\sim(X \Leftrightarrow Y) \equiv (X \wedge \sim Y) \vee (Y \wedge \sim X)",
        ),
        NegRule::NegDiff => (
            "negated-difference",
            "Negation of a difference",
            r"\sim(X \wedge \sim Y) \equiv \sim X \vee Y",
        ),
        NegRule::NegSymDiff => (
            "negated-xor",
            "Negation of an exclusive or",
            r"\sim(X \oplus Y) \equiv X \Leftrightarrow Y",
        ),
        NegRule::NegConst => (
            "negated-constant",
            "Negation of a constant",
            r"\sim T \equiv F, \quad \sim F \equiv T",
        ),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Same truth table as the line before, over this many rows.
    Same { rows: u64 },
    /// The engine found a row where the two lines differ (never expected).
    Differ(String),
    /// Not checked: more than `MAX_CHECK_VARS` variables.
    Skipped { vars: usize },
}

impl Check {
    fn key(&self) -> &'static str {
        match self {
            Check::Same { .. } => "same",
            Check::Differ(_) => "differ",
            Check::Skipped { .. } => "skipped",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub expr: Expr,
    pub rule: NegRule,
    pub check: Check,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Stepper {
    Empty,
    Bad(FormulaError),
    TooBig,
    Ok {
        /// The statement `e` typed by the user.
        input: Expr,
        /// `∼e`, where the stepper starts.
        start: Expr,
        lines: Vec<Line>,
    },
}

fn check_pair(a: &Expr, b: &Expr) -> Check {
    let n = vars(a).len().max(vars(b).len());
    if n > MAX_CHECK_VARS {
        return Check::Skipped { vars: n };
    }
    match equivalent(a, b) {
        Equivalence::Same => Check::Same { rows: 1u64 << n },
        Equivalence::Differ { assignment, .. } => Check::Differ(
            assignment
                .iter()
                .map(|(c, v)| format!("{c} = {}", if *v { "T" } else { "F" }))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        Equivalence::TooManyVars { found } => Check::Skipped { vars: found },
    }
}

/// Rough cap on table-check work (rows times symbols, summed over the steps).
const MAX_CHECK_WORK: usize = 5_000_000;

fn every_not_on_letter(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Var(_) => true,
        Expr::Not(x) => matches!(**x, Expr::Var(_)),
        Expr::Bin(_, x, y) => every_not_on_letter(x) && every_not_on_letter(y),
    }
}

pub(super) fn stepper(text: &str) -> Stepper {
    if text.trim().is_empty() {
        return Stepper::Empty;
    }
    let input = match parse(text, Mode::Logic) {
        Err(e) => {
            return Stepper::Bad(FormulaError {
                message: format!("{} (near character {})", e.message, e.span.start + 1),
                span: e.span,
            })
        }
        Ok(e) => e,
    };
    if input.size() > MAX_NEGATION_SIZE {
        return Stepper::TooBig;
    }
    let start = Expr::not(input.clone());
    let mut prev = start.clone();
    let mut work = 0usize;
    let mut lines: Vec<Line> = Vec::new();
    for s in negation_steps(&input) {
        let n = vars(&prev).len().max(vars(&s.expr).len());
        work = work.saturating_add((1usize << n.min(20)).saturating_mul(s.expr.size()));
        let check = if work > MAX_CHECK_WORK {
            Check::Skipped { vars: n }
        } else {
            check_pair(&prev, &s.expr)
        };
        prev = s.expr.clone();
        lines.push(Line {
            expr: s.expr,
            rule: s.rule,
            check,
        });
    }
    let end = lines.last().map(|l| &l.expr).unwrap_or(&start);
    if !every_not_on_letter(end) {
        return Stepper::TooBig;
    }
    Stepper::Ok {
        input,
        start,
        lines,
    }
}

// ---------------------------------------------------------------------------
// Pure part: the integer pane
// ---------------------------------------------------------------------------

/// `-3` printed with a real minus sign.
pub(super) fn fmt_int(n: i64) -> String {
    if n < 0 {
        format!("−{}", n.unsigned_abs())
    } else {
        n.to_string()
    }
}

pub(super) fn fmt_list(v: &[i64]) -> String {
    v.iter().map(|n| fmt_int(*n)).collect::<Vec<_>>().join(", ")
}

fn plain_list(v: &[i64]) -> String {
    v.iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// One sentence on how the pair of statements stands over the scan.
pub(super) fn verdict_text(p: IntPred, q: IntPred, c: &Contrast) -> (&'static str, String) {
    let (pt, qt) = (p.to_text(), q.to_text());
    if c.implication.is_empty() && c.vacuous() {
        (
            "vacuous",
            format!(
                "No counterexample, and “{pt}” is false for every n from {} to {}, so “{pt} ⇒ {qt}” holds only vacuously.",
                fmt_int(c.lo),
                fmt_int(c.hi)
            ),
        )
    } else if c.implication.is_empty() {
        (
            "holds",
            format!(
                "No counterexample: at all {} values of n where “{pt}” is true, “{qt}” is true too.",
                c.p_count
            ),
        )
    } else {
        (
            "fails",
            format!(
                "{} counterexample{}: n = {}.",
                c.implication.len(),
                if c.implication.len() == 1 { "" } else { "s" },
                fmt_list(&c.implication)
            ),
        )
    }
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

fn symbols() -> Vec<SymbolKey> {
    let k = |insert, label, name| SymbolKey {
        insert,
        label,
        name,
    };
    vec![
        k("∼", "∼", "not"),
        k(" ∧ ", "∧", "and"),
        k(" ∨ ", "∨", "or"),
        k(" ⇒ ", "⇒", "implies"),
        k(" ⇔ ", "⇔", "iff"),
        k("(", "(", "open"),
        k(")", ")", "close"),
        k("P", "P", "v1"),
        k("Q", "Q", "v2"),
        k("R", "R", "v3"),
    ]
}

fn set_field(text: RwSignal<String>, value: &str) {
    let sel = format!("[data-testid=\"{NEG}-input\"]");
    if let Ok(Some(el)) = document().query_selector(&sel) {
        if let Ok(input) = el.dyn_into::<leptos::web_sys::HtmlInputElement>() {
            input.set_value(value);
        }
    }
    text.set(value.to_string());
}

#[component]
pub fn NegationContrapositiveLab() -> impl IntoView {
    let text = RwSignal::new(String::from("P ⇒ (Q ∧ ∼R)"));
    let shown = RwSignal::new(0usize);
    let out = Memo::new(move |_| stepper(&text.get()));
    // a new formula starts again from ∼e
    Effect::new(move |_| {
        text.track();
        shown.set(0);
    });
    let total = Memo::new(move |_| match out.get() {
        Stepper::Ok { lines, .. } => lines.len(),
        _ => 0,
    });
    let err = Signal::derive(move || match out.get() {
        Stepper::Bad(e) => Some(e),
        _ => None,
    });

    let step = move || shown.update(|s| *s = (*s + 1).min(total.get_untracked()));
    let back = move || shown.update(|s| *s = s.saturating_sub(1));
    let all = move || shown.set(total.get_untracked());

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let in_text_box = ev
            .target()
            .and_then(|t| t.dyn_into::<leptos::web_sys::HtmlInputElement>().ok())
            .is_some()
            || ev
                .target()
                .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
                .and_then(|el| el.get_attribute("data-testid"))
                .is_some_and(|id| id.starts_with("negation-contrapositive-neg-palette"));
        if in_text_box || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
            return;
        }
        match ev.key().as_str() {
            "ArrowRight" => {
                ev.prevent_default();
                step();
            }
            "ArrowLeft" => {
                ev.prevent_default();
                back();
            }
            _ => {}
        }
    };

    let preset = move |name: &'static str, label: &'static str, f: &'static str| {
        view! {
            <button type="button" style=BTN_STYLE data-testid=format!("{P}-preset-{name}") on:click=move |_| set_field(text, f)>
                {label}
            </button>
        }
    };

    let status = move || {
        match out.get() {
        Stepper::Empty => view! {
            <p class="lab-note" role="status" data-testid=format!("{P}-status") data-state="empty" data-shown="0" data-total="0">
                "Type a statement such as P ⇒ (Q ∧ ∼R); the stepper negates it and pushes the ∼ inward."
            </p>
        }
        .into_any(),
        Stepper::Bad(_) => ().into_any(),
        Stepper::TooBig => view! {
            <p class="lab-error" role="alert" data-testid=format!("{P}-status") data-state="too-big" data-shown="0" data-total="0">
                {format!("This statement is too long for the stepper (over {MAX_NEGATION_SIZE} symbols, or it needs more steps than the stepper allows); try a shorter one.")}
            </p>
        }
        .into_any(),
        Stepper::Ok { lines, .. } => {
            let n = lines.len();
            let s = shown.get().min(n);
            let (state, msg) = if n == 0 {
                (
                    "nothing-to-do",
                    "This is a single statement letter, so ∼ is already on a letter: no law applies.".to_string(),
                )
            } else if s == 0 {
                ("ready", format!("{n} step{} in all. Press Step (or Enter in the box) to apply the first law.", if n == 1 { "" } else { "s" }))
            } else if s == n {
                ("done", format!("Done after {n} step{}: every ∼ now sits directly on a letter.", if n == 1 { "" } else { "s" }))
            } else {
                ("running", format!("Step {s} of {n}."))
            };
            view! {
                <p role="status" style="font-weight:600" data-testid=format!("{P}-status") data-state=state data-shown=s.to_string() data-total=n.to_string()>{msg}</p>
            }
            .into_any()
        }
    }
    };

    let steps_view = move || match out.get() {
        Stepper::Ok { start, lines, .. } => {
            let s = shown.get().min(lines.len());
            let first = view! {
                <li data-testid=format!("{P}-line-0") data-formula=to_text(&start, Mode::Logic) style="margin:6px 0">
                    <span class="lab-note">"Start: negate the whole statement. "</span>
                    <Math tex=to_tex(&start, Mode::Logic) />
                </li>
            };
            let rest = lines
                .iter()
                .take(s)
                .enumerate()
                .map(|(i, l)| {
                    let (key, name, law) = rule_info(l.rule);
                    let last = i + 1 == s;
                    let check = match &l.check {
                        Check::Same { rows } if *rows == 1 => "Checked: same truth table as the line above (one row).".to_string(),
                        Check::Same { rows } => format!("Checked: same truth table as the line above, all {rows} rows."),
                        Check::Differ(w) => format!("Check FAILED at {w}."),
                        Check::Skipped { vars } => format!("Not table-checked ({vars} letters is more than {MAX_CHECK_VARS})."),
                    };
                    view! {
                        <li
                            data-testid=format!("{P}-line-{}", i + 1)
                            data-formula=to_text(&l.expr, Mode::Logic)
                            data-rule=key
                            data-check=l.check.key()
                            style=if last { "margin:6px 0;padding:4px 8px;border-left:4px solid var(--accent);background:var(--accent-soft)" } else { "margin:6px 0;padding:4px 8px" }
                        >
                            <Math tex=to_tex(&l.expr, Mode::Logic) />
                            <div style="font-size:0.9rem">
                                <strong data-testid=format!("{P}-rule-{}", i + 1)>{name}</strong>
                                ": " <Math tex=law />
                            </div>
                            <div class="lab-note" data-testid=format!("{P}-check-{}", i + 1)>{check}</div>
                        </li>
                    }
                })
                .collect_view();
            let cur = if s == 0 { &start } else { &lines[s - 1].expr };
            view! {
                <ol data-testid=format!("{P}-steps") style="margin:8px 0 8px 22px">{first}{rest}</ol>
                <p data-testid=format!("{P}-current") data-formula=to_text(cur, Mode::Logic) class="lab-note">
                    "Current form: " <Math tex=to_tex(cur, Mode::Logic) />
                </p>
            }
            .into_any()
        }
        _ => ().into_any(),
    };

    let neg_why = move || {
        match out.get() {
        Stepper::Ok { input, lines, .. } => {
            let s = shown.get().min(lines.len());
            let mut used: Vec<NegRule> = Vec::new();
            for l in lines.iter().take(s) {
                if !used.contains(&l.rule) {
                    used.push(l.rule);
                }
            }
            let items = used
                .into_iter()
                .map(|r| {
                    let (_, name, law) = rule_info(r);
                    view! { <li><strong>{name}</strong> ": " <Math tex=law /></li> }
                })
                .collect_view();
            view! {
                <div>
                    <p>"The statement is " <Math tex=to_tex(&input, Mode::Logic) /> ". Each step replaces one " <Math tex=r"\sim" /> " that sits on a compound statement by an equivalent form, using one named law. After every step the engine compares the truth table of the new line with the line above, so each arrow in the list is a checked equivalence, not an assumption."</p>
                    {if s == 0 { view! { <p>"Take a step to see which law applies first."</p> }.into_any() } else { view! { <p>"Laws used so far:"</p><ul style="margin:4px 0 8px 18px">{items}</ul> }.into_any() }}
                    <p>"The law for an implication is the one to remember: " <Math tex=r"X \Rightarrow Y" /> " is false only in the row " <Math tex="X = T, Y = F" /> ", and " <Math tex=r"X \wedge \sim Y" /> " is true only there. Note this is not the notes' “negation” " <Math tex=r"\sim X \Rightarrow \sim Y" /> " (Notes §1.5, p. 39)."</p>
                </div>
            }
            .into_any()
        }
        _ => view! { <p>"Once the statement is readable, this panel names each law used and why it is valid."</p> }.into_any(),
    }
    };

    // ---- integer pane ----
    let p_key = RwSignal::new(String::from("prime"));
    let q_key = RwSignal::new(String::from("odd"));
    let pred_of = |k: String, fallback: IntPred| IntPred::from_key(&k).unwrap_or(fallback);
    let p_pred = Memo::new(move |_| pred_of(p_key.get(), IntPred::Prime));
    let q_pred = Memo::new(move |_| pred_of(q_key.get(), IntPred::Odd));
    let contrast = Memo::new(move |_| scan(p_pred.get(), q_pred.get()));

    let options = |chosen: RwSignal<String>| {
        IntPred::ALL
            .into_iter()
            .map(|p| {
                let k = p.key();
                view! { <option value=k selected=move || chosen.get_untracked() == k>{p.to_text()}</option> }
            })
            .collect_view()
    };
    let int_preset =
        move |name: &'static str, label: &'static str, a: &'static str, b: &'static str| {
            view! {
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-int-preset-{name}")
                    on:click=move |_| { p_key.set(a.to_string()); q_key.set(b.to_string()); }>
                    {label}
                </button>
            }
        };

    let int_results = move || {
        let (p, q, c) = (p_pred.get(), q_pred.get(), contrast.get());
        let (result, msg) = verdict_text(p, q, &c);
        let list = |v: &[i64]| {
            if v.is_empty() {
                "none".to_string()
            } else {
                fmt_list(v)
            }
        };
        let vacuous = c.vacuous().then(|| {
            view! {
                <p data-testid=format!("{P}-vacuous") style="border:1px solid var(--warm-line);background:var(--warm-soft);border-radius:8px;padding:8px 12px">
                    <strong>"Vacuously true. "</strong>
                    "The hypothesis " <Math tex=p.to_tex() /> " is false for every integer scanned, so " <Math tex=r"P \Rightarrow Q" /> " has no row where it could fail: an implication with a false hypothesis is true."
                </p>
            }
        });
        view! {
            <div>
                <p data-testid=format!("{P}-statement-p")>"P(n): " <Math tex=p.to_tex() /></p>
                <p data-testid=format!("{P}-statement-q")>"Q(n): " <Math tex=q.to_tex() /></p>
                <p class="lab-note" data-testid=format!("{P}-scan-note")>
                    {format!("Scanned every integer n from {} to {} ({} values): P is true at {}, Q is true at {}.", fmt_int(SCAN_LO), fmt_int(SCAN_HI), c.scanned, c.p_count, c.q_count)}
                </p>
                <p role="status" style="font-weight:600" data-testid=format!("{P}-verdict") data-result=result>{msg}</p>
                <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(16rem,1fr));gap:12px;margin:10px 0">
                    <div style="border:1px solid var(--line);border-radius:8px;padding:8px 12px;background:var(--panel)">
                        <div style="font-weight:600">"Counterexamples to " <Math tex=r"P \Rightarrow Q" /></div>
                        <div class="lab-note"><Math tex=format!(r"P(n)\ \text{{true and }}\ Q(n)\ \text{{false}}") /></div>
                        <p style="margin:6px 0;font-size:1.05rem;word-break:break-word" data-testid=format!("{P}-cx-implication")
                           data-values=plain_list(&c.implication) data-count=c.implication.len().to_string()>
                            {list(&c.implication)}
                        </p>
                    </div>
                    <div style="border:1px solid var(--line);border-radius:8px;padding:8px 12px;background:var(--panel)">
                        <div style="font-weight:600">"Counterexamples to " <Math tex=r"\sim Q \Rightarrow \sim P" /></div>
                        <div class="lab-note"><Math tex=r"\sim Q(n)\ \text{true and}\ \sim P(n)\ \text{false}" /></div>
                        <p style="margin:6px 0;font-size:1.05rem;word-break:break-word" data-testid=format!("{P}-cx-contrapositive")
                           data-values=plain_list(&c.contrapositive) data-count=c.contrapositive.len().to_string()>
                            {list(&c.contrapositive)}
                        </p>
                    </div>
                </div>
                <p data-testid=format!("{P}-lists-same") data-same=(c.implication == c.contrapositive).to_string()>
                    {if c.implication == c.contrapositive { "The two lists are identical, as they always are." } else { "The two lists differ (this should never happen)." }}
                </p>
                {vacuous}
            </div>
        }
    };

    let int_why = move || {
        let (p, q, c) = (p_pred.get(), q_pred.get(), contrast.get());
        let body = match c.implication.first() {
            Some(&n0) => view! {
                <p>
                    "Take n = " {fmt_int(n0)} ". There " <Math tex=p.to_tex() /> " is true and " <Math tex=q.to_tex() /> " is false, so " <Math tex=r"P \Rightarrow Q" />
                    " is false at " {fmt_int(n0)} ". The same n makes " <Math tex=r"\sim Q" /> " true and " <Math tex=r"\sim P" /> " false, so " <Math tex=r"\sim Q \Rightarrow \sim P" /> " is false there as well."
                </p>
            }
            .into_any(),
            None if c.vacuous() => view! {
                <p>
                    "Nowhere is " <Math tex=p.to_tex() /> " true, so there is no n with P true and Q false. In the contrapositive the conclusion " <Math tex=r"\sim P" />
                    " is true at every n, so " <Math tex=r"\sim Q \Rightarrow \sim P" /> " cannot fail either."
                </p>
            }
            .into_any(),
            None => view! {
                <p>
                    "At each of the " {c.p_count} " values of n where " <Math tex=p.to_tex() /> " is true, " <Math tex=q.to_tex() /> " is true as well, so " <Math tex=r"P \Rightarrow Q" />
                    " never fails. Equivalently, wherever Q is false, P is false, which is exactly " <Math tex=r"\sim Q \Rightarrow \sim P" /> "."
                </p>
            }
            .into_any(),
        };
        view! {
            <div>
                {body}
                <p>"The lists agree because the two statements fail in the same way: " <Math tex=r"P \Rightarrow Q" /> " is false exactly when P is true and Q is false, and " <Math tex=r"\sim Q \Rightarrow \sim P" /> " is false exactly when " <Math tex=r"\sim Q" /> " is true and " <Math tex=r"\sim P" /> " is false, which says Q is false and P is true. An implication and its contrapositive are logically equivalent (Notes §1.5, p. 40)."</p>
                <p>"A scan of 101 integers can show that an implication fails (by one counterexample), but it cannot prove that it holds for all integers; for that you need an argument."</p>
            </div>
        }
    };

    let info = crate::content::s1_5::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_NEGATION)
        .expect("negation lab is registered");

    view! {
        <LabFrame info=info>
            <h4>"Push a negation inward"</h4>
            <div on:keydown=on_key>
                <FormulaInput
                    prefix=NEG
                    label="Statement to negate"
                    text=text
                    symbols=symbols()
                    error=err
                    on_enter=Callback::new(move |_| step())
                />
                <div class="controls" style="align-items:center">
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-step") on:click=move |_| step()>"Step"</button>
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-back") on:click=move |_| back()>"Back"</button>
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-all") on:click=move |_| all()>"Show all"</button>
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-reset") on:click=move |_| shown.set(0)>"Start over"</button>
                    <span class="lab-note">"Enter in the box or Step goes forward; with a button focused, ← and → go back and forward."</span>
                </div>
                <div class="controls" style="align-items:center">
                    <span class="lab-note">"Examples:"</span>
                    {preset("implication", "P ⇒ (Q ∧ ∼R)", "P ⇒ (Q ∧ ∼R)")}
                    {preset("both-or-neither", "both or neither", "(P ∧ Q) ∨ (∼P ∧ ∼Q)")}
                    {preset("iff", "P ⇔ Q", "P ⇔ Q")}
                    {preset("double", "∼∼P ∨ Q", "∼∼P ∨ Q")}
                </div>
                {status}
                {steps_view}
            </div>
            <div data-testid=format!("{P}-neg-why")>
                <WhyPanel>{neg_why}</WhyPanel>
            </div>

            <h4 style="margin-top:28px">"An implication and its contrapositive on the integers"</h4>
            <div class="controls" style="align-items:center">
                <label class="field"><span>"P(n)"</span>
                    <select data-testid=format!("{P}-p-select") aria-label="Hypothesis P of n" prop:value=move || p_key.get()
                        on:change=move |ev| p_key.set(event_target_value(&ev))>
                        {options(p_key)}
                    </select></label>
                <label class="field"><span>"Q(n)"</span>
                    <select data-testid=format!("{P}-q-select") aria-label="Conclusion Q of n" prop:value=move || q_key.get()
                        on:change=move |ev| q_key.set(event_target_value(&ev))>
                        {options(q_key)}
                    </select></label>
            </div>
            <div class="controls" style="align-items:center">
                <span class="lab-note">"Examples:"</span>
                {int_preset("prime-odd", "prime ⇒ odd", "prime", "odd")}
                {int_preset("sq-even", "n² even ⇒ n even", "sq-even", "even")}
                {int_preset("vacuous", "n² < 0 ⇒ n even", "sq-negative", "even")}
                {int_preset("even-div4", "even ⇒ 4 | n", "even", "div4")}
            </div>
            {int_results}
            <div data-testid=format!("{P}-int-why")>
                <WhyPanel>{int_why}</WhyPanel>
            </div>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_of(s: &str) -> Vec<Line> {
        match stepper(s) {
            Stepper::Ok { lines, .. } => lines,
            o => panic!("{s}: {o:?}"),
        }
    }

    #[test]
    fn implication_example_steps() {
        let l = lines_of("P ⇒ (Q ∧ ∼R)");
        let rules: Vec<_> = l.iter().map(|x| x.rule).collect();
        assert_eq!(
            rules,
            vec![
                NegRule::NegImplication,
                NegRule::DeMorganAnd,
                NegRule::DoubleNegation
            ]
        );
        assert_eq!(to_text(&l[2].expr, Mode::Logic), "P ∧ (∼Q ∨ R)");
        assert!(l.iter().all(|x| matches!(x.check, Check::Same { rows: 8 })));
    }

    #[test]
    fn edge_cases() {
        assert!(matches!(stepper(""), Stepper::Empty));
        assert!(matches!(stepper("   "), Stepper::Empty));
        assert!(matches!(stepper("P ∧"), Stepper::Bad(_)));
        assert!(lines_of("P").is_empty());
        let l = lines_of("∼P");
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].rule, NegRule::DoubleNegation);
        assert_eq!(lines_of("T")[0].rule, NegRule::NegConst);
        // many variables: steps still listed, check skipped
        let l = lines_of("A ∧ B ∧ C ∧ D ∧ E ∧ G ∧ H ∧ I ∧ J");
        assert!(l.iter().all(|x| matches!(x.check, Check::Skipped { .. })));
        // oversize
        let big = vec!["P"; 300].join(" ∧ ");
        assert!(matches!(stepper(&big), Stepper::TooBig | Stepper::Bad(_)));
    }

    #[test]
    fn every_rule_is_named_and_every_step_checked() {
        for f in ["P ⇔ Q", "(P ∧ Q) ∨ (∼P ∧ ∼Q)", "∼(P ∨ ∼Q) ⇒ R"] {
            for l in lines_of(f) {
                assert!(matches!(l.check, Check::Same { .. }), "{f}");
                let (k, n, t) = rule_info(l.rule);
                assert!(!k.is_empty() && !n.is_empty() && !t.is_empty());
            }
        }
    }

    #[test]
    fn junk_never_panics() {
        for s in [
            "",
            "abc",
            "((",
            "😀",
            "\u{0}",
            &"(".repeat(5000),
            &"P ⇒ ".repeat(500),
        ] {
            let _ = stepper(s);
        }
    }

    #[test]
    fn integer_texts() {
        assert_eq!(fmt_int(-3), "−3");
        assert_eq!(fmt_list(&[-4, 2]), "−4, 2");
        let c = scan(IntPred::SqNegative, IntPred::Even);
        assert_eq!(
            verdict_text(IntPred::SqNegative, IntPred::Even, &c).0,
            "vacuous"
        );
        let c = scan(IntPred::SqEven, IntPred::Even);
        assert_eq!(verdict_text(IntPred::SqEven, IntPred::Even, &c).0, "holds");
        let c = scan(IntPred::Prime, IntPred::Odd);
        let (r, m) = verdict_text(IntPred::Prime, IntPred::Odd, &c);
        assert_eq!(r, "fails");
        assert!(m.starts_with("1 counterexample: n = 2"));
    }
}
