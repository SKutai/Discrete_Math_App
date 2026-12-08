//! Least element finder (Notes §4.1, the well-ordering principle, p. 81).
//!
//! Test ids (prefix `least-element-`): `set-<key>` (radio buttons; keys `multiples`,
//! `square`, `power`, `below`, `integers-below`, `reciprocals`), `d`, `t` (inputs),
//! `error`, `statement`, `answer` (the least element, or `empty` / `none`; `data-kind` is
//! `least`, `empty` or `chain`), `chips` (`chip-<n>` for the smallest members of S, the least
//! one has `data-least="true"`; `below-<n>` for the numbers just under it, `data-member="false"`),
//! `below` (list of reasons), `line` (number line), `checks`, `chain` (`chain-<i>`), `why`.

use dm_ui_kit::svg::{NumberLine, Point, Tick};
use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_1::LAB_LEAST_ELEMENT;
use crate::engine::common::{EngineError, MAX_SEARCH};
use crate::engine::least::{
    closed_form, descending_chain, least_element, members_from_least, non_member_reason, witness,
    NoLeastSpec, SetSpec,
};

/// Largest `d` the lab accepts.
const D_MAX: i64 = 1_000_000;
/// Largest `|t|` the lab accepts.
const T_MAX: i64 = 1_000_000_000_000;
/// Members shown after the least element.
const MEMBERS_SHOWN: usize = 6;
/// Non-members shown just below the least element.
const BELOW_SHOWN: u64 = 4;
/// Length of the descending chain in the contrast panel.
const CHAIN_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Multiples,
    Square,
    Power,
    Below,
    IntegersBelow,
    Reciprocals,
}

const KINDS: [Kind; 6] = [
    Kind::Multiples,
    Kind::Square,
    Kind::Power,
    Kind::Below,
    Kind::IntegersBelow,
    Kind::Reciprocals,
];

impl Kind {
    fn key(self) -> &'static str {
        match self {
            Kind::Multiples => "multiples",
            Kind::Square => "square",
            Kind::Power => "power",
            Kind::Below => "below",
            Kind::IntegersBelow => "integers-below",
            Kind::Reciprocals => "reciprocals",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Kind::Multiples => "multiples of d above t",
            Kind::Square => "n² > t",
            Kind::Power => "2ⁿ > n·t (n ≥ 1)",
            Kind::Below => "n < t (can be empty)",
            Kind::IntegersBelow => "integers below t (no least element)",
            Kind::Reciprocals => "1/n for n ≥ 1 (no least element)",
        }
    }
    fn uses_d(self) -> bool {
        matches!(self, Kind::Multiples)
    }
    fn uses_t(self) -> bool {
        !matches!(self, Kind::Reciprocals)
    }
    /// `t` may be negative.
    fn signed_t(self) -> bool {
        matches!(self, Kind::Below | Kind::IntegersBelow)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Model {
    tex: String,
    least: u64,
    /// Numbers just below the least element, ascending, with the reason each is not in `S`.
    below: Vec<(u64, String)>,
    /// The least element first, then the next members.
    members: Vec<u64>,
    scanned: bool,
    why: Vec<String>,
    checks: String,
}

#[derive(Debug, Clone, PartialEq)]
struct ChainModel {
    tex: String,
    items: Vec<String>,
    why: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Least(Box<Model>),
    Empty { tex: String, why: Vec<String> },
    Chain(Box<ChainModel>),
}

fn engine_message(e: EngineError) -> String {
    format!("These values cannot be handled exactly ({e}). Try smaller numbers.")
}

/// True when the text is an optionally signed run of digits (so only its size is the problem).
fn is_integer_text(text: &str) -> bool {
    let t = text.trim();
    let t = t.strip_prefix(['+', '-', '\u{2212}']).unwrap_or(t);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

fn parse_d(text: &str) -> Result<u64, String> {
    match parse_lab_int(text) {
        Some(d) if (1..=D_MAX).contains(&d) => Ok(d.unsigned_abs()),
        Some(0) => Err("d = 0 is not allowed: 0 divides no number (in the notes b | a is written only for b ≠ 0). Choose d ≥ 1.".to_string()),
        Some(d) if d < 0 => Err(format!("d = {d} is negative: choose a positive d, for example 7.")),
        Some(_) => Err(format!("d is too large: use a whole number from 1 to {D_MAX}.")),
        None if is_integer_text(text) => Err(format!("d is too large: use a whole number from 1 to {D_MAX}.")),
        None => Err("Enter d as a positive whole number, for example 7.".to_string()),
    }
}

fn parse_t(text: &str, signed: bool) -> Result<i64, String> {
    let (lo, hint) = if signed {
        (
            -T_MAX,
            "a whole number (it may be negative or zero), for example 20",
        )
    } else {
        (
            0,
            "a whole number from 0 up, for example 20 (0 is a natural number)",
        )
    };
    match parse_lab_int(text) {
        Some(t) if (lo..=T_MAX).contains(&t) => Ok(t),
        Some(t) if t < 0 && !signed => Err(format!(
            "t = {t} is negative: for this set choose a natural number t ≥ 0."
        )),
        Some(_) => Err(format!(
            "t is too large: use a whole number with absolute value at most {T_MAX}."
        )),
        None if is_integer_text(text) => Err(format!(
            "t is too large: use a whole number with absolute value at most {T_MAX}."
        )),
        None => Err(format!("Enter t as {hint}.")),
    }
}

fn set_tex(kind: Kind, d: u64, t: i64) -> String {
    match kind {
        Kind::Multiples => {
            format!(r"S = \{{ n \in \mathbb{{N}} : {d} \mid n \text{{ and }} n > {t} \}}")
        }
        Kind::Square => format!(r"S = \{{ n \in \mathbb{{N}} : n^2 > {t} \}}"),
        Kind::Power => {
            format!(r"S = \{{ n \in \mathbb{{N}} : n \ge 1 \text{{ and }} 2^n > n \cdot {t} \}}")
        }
        Kind::Below => format!(r"S = \{{ n \in \mathbb{{N}} : n < {t} \}}"),
        Kind::IntegersBelow => format!(r"S = \{{ n \in \mathbb{{Z}} : n < {t} \}}"),
        Kind::Reciprocals => {
            r"S = \left\{ \tfrac{1}{n} : n \in \mathbb{N},\ n \ge 1 \right\}".to_string()
        }
    }
}

fn spec_of(kind: Kind, d: u64, t: i64) -> Option<SetSpec> {
    let tn = u64::try_from(t).unwrap_or(0);
    match kind {
        Kind::Multiples => Some(SetSpec::MultiplesAbove { d, t: tn }),
        Kind::Square => Some(SetSpec::SquareAbove { t: tn }),
        Kind::Power => Some(SetSpec::PowerAbove { t: tn }),
        Kind::Below => Some(SetSpec::LessThan { t }),
        _ => None,
    }
}

fn why_nonempty(kind: Kind, d: u64, t: i64, w: u64) -> String {
    match kind {
        Kind::Multiples => format!(
            "S is not empty: {w} = {d}·({t} + 1) is a multiple of {d} and it is larger than {t}. A single member is all well-ordering needs, so S has a least element."
        ),
        Kind::Square => format!(
            "S is not empty: ({t} + 1)² = {sq} is larger than {t}, so {w} ∈ S. A single member is all well-ordering needs, so S has a least element.",
            sq = u128::from(w) * u128::from(w)
        ),
        Kind::Power => format!(
            "S is not empty: for n ≥ 5 we have 2ⁿ > n² (a claim you can test in the Induction Stepper), and n² ≥ n·(t + 1) > n·t once n ≥ t + 1. So n = {w} = max(5, {t} + 1) lies in S, and S has a least element."
        ),
        _ => format!(
            "S is not empty: 0 < {t}, so 0 ∈ S. In fact 0 is the smallest natural number, so it is the least element of S."
        ),
    }
}

fn why_least(kind: Kind, d: u64, t: i64, least: u64) -> String {
    match kind {
        Kind::Multiples => {
            let q = u64::try_from(t).unwrap_or(0) / d;
            let r = u64::try_from(t).unwrap_or(0) % d;
            let dq = u128::from(d) * u128::from(q);
            format!(
                "Why {least} is least: divide t by d, {t} = {d}·{q} + {r} with 0 ≤ {r} < {d}. Every multiple of {d} up to {d}·{q} = {dq} is at most {t}, so it is not above t. The next multiple is {d}·({q} + 1) = {least}, which is above {t}, and no number strictly between {dq} and {least} is a multiple of {d}. So nothing smaller than {least} is in S."
            )
        }
        Kind::Square => {
            let s = least.saturating_sub(1);
            let (s2, l2) = (u128::from(s) * u128::from(s), u128::from(least) * u128::from(least));
            format!(
                "Why {least} is least: {s}² = {s2} ≤ {t} < {l2} = {least}². Every n ≤ {s} has n² ≤ {s}² ≤ {t}, so it is not in S, while {least}² > {t}."
            )
        }
        Kind::Power if least <= 1 => format!(
            "Why {least} is least: n = 0 is excluded (the set asks for n ≥ 1), and already at n = 1 we have 2¹ = 2 > 1·{t}."
        ),
        Kind::Power => format!(
            "Why {least} is least: n = 0 is excluded, and for each n from 1 to {m} the exact values satisfy 2ⁿ ≤ n·{t}; at n = {least} we first get 2ⁿ > n·{t}.",
            m = least.saturating_sub(1)
        ),
        _ => "Why 0 is least: no natural number is smaller than 0.".to_string(),
    }
}

fn compute(kind: Kind, d_text: &str, t_text: &str) -> Outcome {
    let d = if kind.uses_d() {
        match parse_d(d_text) {
            Ok(d) => d,
            Err(m) => return Outcome::Error(m),
        }
    } else {
        1
    };
    let t = if kind.uses_t() {
        match parse_t(t_text, kind.signed_t()) {
            Ok(t) => t,
            Err(m) => return Outcome::Error(m),
        }
    } else {
        0
    };
    let tex = set_tex(kind, d, t);
    match kind {
        Kind::IntegersBelow | Kind::Reciprocals => {
            let (spec, why) = if kind == Kind::IntegersBelow {
                (
                    NoLeastSpec::IntegersBelow { t },
                    vec![
                        format!("S has no least element: whatever x ∈ S you name, x − 1 is also an integer below {t}, and x − 1 < x. The chain above starts at {} and subtracts 1 each time; it never has to stop.", i128::from(t) - 1),
                        "This does not contradict the well-ordering principle: S is not a subset of ℕ (it contains negative integers). In ℕ a chain that keeps getting smaller must stop, and that is exactly what well-ordering says.".to_string(),
                    ],
                )
            } else {
                (
                    NoLeastSpec::ReciprocalsOfPositive,
                    vec![
                        "S has no least element: if x = 1/n is in S, then 1/(n + 1) is in S too, and 1/(n + 1) < 1/n. The chain above is 1, 1/2, 1/3, … and every term can be followed by a smaller one.".to_string(),
                        "This does not contradict the well-ordering principle: S is a set of fractions, not a subset of ℕ. (Every term is positive, so the chain is bounded below, yet there is still no least element.)".to_string(),
                    ],
                )
            };
            match descending_chain(&spec, CHAIN_LEN) {
                Ok(items) => Outcome::Chain(Box::new(ChainModel {
                    tex,
                    items: items.iter().map(|r| r.to_string()).collect(),
                    why,
                })),
                Err(e) => Outcome::Error(engine_message(e)),
            }
        }
        _ => {
            let Some(spec) = spec_of(kind, d, t) else {
                return Outcome::Error("This set is not available.".to_string());
            };
            build_least(kind, d, t, spec, tex)
        }
    }
}

fn build_least(kind: Kind, d: u64, t: i64, spec: SetSpec, tex: String) -> Outcome {
    let built = (|| {
        let Some(least) = closed_form(&spec)? else {
            return Ok(None);
        };
        let w = witness(&spec)?.unwrap_or(least);
        let scanned = least <= MAX_SEARCH;
        if scanned && least_element(&spec, MAX_SEARCH)? != Some(least) {
            return Err(EngineError::Invalid("the scan and the formula disagree"));
        }
        let mut below = Vec::new();
        for n in least.saturating_sub(BELOW_SHOWN)..least {
            if let Some(reason) = non_member_reason(&spec, n)? {
                below.push((n, reason));
            }
        }
        let members = members_from_least(&spec, MEMBERS_SHOWN)?;
        Ok(Some((least, w, scanned, below, members)))
    })();
    match built {
        Err(e) => Outcome::Error(engine_message(e)),
        Ok(None) => Outcome::Empty {
            tex,
            why: vec![
                format!("S is empty: every natural number n satisfies n ≥ 0 ≥ {t}, so n < {t} is false for all n ∈ ℕ."),
                "The empty set has no least element, because a least element must belong to the set. This is why the well-ordering principle says \"nonempty\": it promises a least element only for nonempty subsets of ℕ.".to_string(),
            ],
        },
        Ok(Some((least, w, scanned, below, members))) => {
            let why = vec![
                why_nonempty(kind, d, t, w),
                why_least(kind, d, t, least),
                "Well-ordering (Notes §4.1, p. 81): every nonempty subset of ℕ has a least element, so searching upward from 0 for the first member cannot go on forever.".to_string(),
            ];
            let checks = if scanned {
                if least == 0 {
                    "Check: 0 is in S, and 0 is the smallest natural number.".to_string()
                } else {
                    format!("Check: the lab tested every n from 0 to {} exactly, and none of them is in S; {least} is.", least - 1)
                }
            } else {
                format!("The answer {least} is too far up to test one number at a time; it comes from the formula above.")
            };
            Outcome::Least(Box::new(Model {
                tex,
                least,
                below,
                members,
                scanned,
                why,
                checks,
            }))
        }
    }
}

fn shift_text(text: &str, delta: i64, lowest: i64, highest: i64, default: i64) -> String {
    let current = parse_lab_int(text).unwrap_or(default);
    current
        .saturating_add(delta)
        .clamp(lowest, highest)
        .to_string()
}

const CHIP_STYLE: &str = "display:inline-flex;flex-direction:column;align-items:center;min-width:56px;padding:6px 10px;border:1px solid var(--line);border-radius:999px;";
const LEAST_STYLE: &str = "display:inline-flex;flex-direction:column;align-items:center;min-width:56px;padding:6px 10px;border:3px solid var(--accent);border-radius:999px;background:var(--accent-soft);font-weight:700;";
const OUT_STYLE: &str = "display:inline-flex;flex-direction:column;align-items:center;min-width:56px;padding:6px 10px;border:1px dashed var(--line);border-radius:999px;color:var(--muted);text-decoration:line-through;";

fn line_view(md: &Model) -> AnyView {
    let lo = md.below.first().map_or(md.least, |(n, _)| *n);
    let hi = md.members.last().copied().unwrap_or(md.least);
    let (lo, hi) = (i128::from(lo), i128::from(hi));
    let member = |v: i128| md.members.iter().any(|m| i128::from(*m) == v);
    let all = hi - lo <= 30;
    let big = hi.to_string().len() > 6;
    let values: Vec<i128> = if all {
        (lo..=hi).collect()
    } else {
        let mut v: Vec<i128> = md.below.iter().map(|(n, _)| i128::from(*n)).collect();
        v.extend(md.members.iter().map(|m| i128::from(*m)));
        v
    };
    let ticks: Vec<Tick> = values
        .iter()
        .map(|&v| {
            let is_least = v == i128::from(md.least);
            let label = if (big && !(is_least || v == hi)) || (!all && !member(v)) {
                String::new()
            } else {
                v.to_string()
            };
            Tick {
                value: v,
                label,
                sublabel: String::new(),
                strong: member(v),
            }
        })
        .collect();
    let points = vec![Point {
        value: i128::from(md.least),
        label: "least".to_string(),
    }];
    view! {
        <NumberLine
            lo=lo
            hi=hi
            ticks=ticks
            points=points
            testid="least-element-line"
            label="Number line: the members of S are marked; the least element is ringed."
        />
    }
    .into_any()
}

#[component]
pub fn LeastElementFinder() -> impl IntoView {
    let kind = RwSignal::new(Kind::Multiples);
    let d_text = RwSignal::new(String::from("7"));
    let t_text = RwSignal::new(String::from("20"));
    let outcome = Memo::new(move |_| compute(kind.get(), &d_text.get(), &t_text.get()));

    let info = crate::content::s4_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_LEAST_ELEMENT)
        .expect("least element lab is registered");

    let results = move || {
        match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="least-element-error" role="alert">{msg}</p>
            <div data-testid="least-element-why">
                <WhyPanel>
                    <p>"Once the numbers are valid, the lab shows the set S, its least element, why S is not empty, and why nothing smaller belongs to S. For the two contrast sets it shows a chain of smaller and smaller elements instead."</p>
                </WhyPanel>
            </div>
        }
        .into_any(),
        Outcome::Empty { tex, why } => view! {
            <div class="lab-results">
                <div data-testid="least-element-statement"><Math tex=tex display=true /></div>
                <p>
                    "least element: "
                    <strong data-testid="least-element-answer" data-kind="empty">"empty"</strong>
                    " (S = ∅, so there is no least element)"
                </p>
                <div data-testid="least-element-why">
                    <WhyPanel>{why.into_iter().map(|p| view! { <p>{p}</p> }).collect_view()}</WhyPanel>
                </div>
            </div>
        }
        .into_any(),
        Outcome::Chain(cm) => {
            let cm = *cm;
            let chain = cm
                .items
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    view! {
                        <li data-testid=format!("least-element-chain-{i}") style=CHIP_STYLE>
                            <span>{s.clone()}</span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <div class="lab-results">
                    <div data-testid="least-element-statement"><Math tex=cm.tex display=true /></div>
                    <p>
                        "least element: "
                        <strong data-testid="least-element-answer" data-kind="chain">"none"</strong>
                        " (each element below is followed by a smaller one)"
                    </p>
                    <ol
                        data-testid="least-element-chain"
                        aria-label="A descending chain of elements of S"
                        style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;list-style:none;padding:0;margin:8px 0;"
                    >
                        {chain}
                        <li aria-hidden="true">"…"</li>
                    </ol>
                    <div data-testid="least-element-why">
                        <WhyPanel>{cm.why.into_iter().map(|p| view! { <p>{p}</p> }).collect_view()}</WhyPanel>
                    </div>
                </div>
            }
            .into_any()
        }
        Outcome::Least(md) => {
            let md = *md;
            let below_chips = md
                .below
                .iter()
                .map(|(n, reason)| {
                    view! {
                        <li
                            data-testid=format!("least-element-below-{n}")
                            data-member="false"
                            aria-label=format!("{n} is not in S: {reason}")
                            style=OUT_STYLE
                        >
                            <span>{n.to_string()}</span>
                        </li>
                    }
                })
                .collect_view();
            let member_chips = md
                .members
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let least = i == 0;
                    view! {
                        <li
                            data-testid=format!("least-element-chip-{n}")
                            data-least=if least { "true" } else { "false" }
                            data-member="true"
                            style=if least { LEAST_STYLE } else { CHIP_STYLE }
                        >
                            <span>{n.to_string()}</span>
                            {least.then(|| view! { <span class="lab-note">"least"</span> })}
                        </li>
                    }
                })
                .collect_view();
            let reasons = md
                .below
                .iter()
                .map(|(n, reason)| view! { <li>{format!("{n} ∉ S: {reason}.")}</li> })
                .collect_view();
            let has_below = !md.below.is_empty();
            let line = line_view(&md);
            let checks = md.checks.clone();
            let scanned = md.scanned;
            view! {
                <div class="lab-results">
                    <div data-testid="least-element-statement"><Math tex=md.tex.clone() display=true /></div>
                    <p>
                        "least element: "
                        <strong data-testid="least-element-answer" data-kind="least">{md.least.to_string()}</strong>
                    </p>
                    <ol
                        data-testid="least-element-chips"
                        aria-label="Numbers just below the least element (not in S, struck through) and the smallest members of S"
                        style="display:flex;gap:8px;flex-wrap:wrap;list-style:none;padding:0;margin:8px 0;"
                    >
                        {below_chips}
                        {member_chips}
                    </ol>
                    {line}
                    {has_below.then(|| view! {
                        <div>
                            <h4>"The numbers just below the least element"</h4>
                            <ul data-testid="least-element-below" style="overflow-wrap:anywhere;word-break:break-word;max-width:100%;padding-left:20px;">{reasons}</ul>
                        </div>
                    })}
                    <p data-testid="least-element-checks" data-scanned=if scanned { "true" } else { "false" } role="status">{checks}</p>
                    <div data-testid="least-element-why">
                        <WhyPanel>{md.why.into_iter().map(|p| view! { <p>{p}</p> }).collect_view()}</WhyPanel>
                    </div>
                </div>
            }
            .into_any()
        }
    }
    };

    let radios = KINDS
        .iter()
        .map(|&k| {
            view! {
                <label style="display:flex;gap:8px;align-items:center;">
                    <input
                        type="radio"
                        name="least-element-set"
                        data-testid=format!("least-element-set-{}", k.key())
                        prop:checked=move || kind.get() == k
                        on:change=move |_| kind.set(k)
                    />
                    <span>{k.label()}</span>
                </label>
            }
        })
        .collect_view();

    view! {
        <LabFrame info=info>
            <fieldset style="border:1px solid var(--line);border-radius:8px;margin:0 0 12px 0;padding:8px 12px;">
                <legend>"Choose a set S (arrow keys move between the choices)"</legend>
                <div style="display:grid;gap:4px;">{radios}</div>
            </fieldset>
            <div class="controls">
                <Show when=move || kind.get().uses_d()>
                    <label class="field">
                        <span>"d (positive whole number)"</span>
                        <input
                            type="text"
                            inputmode="numeric"
                            autocomplete="off"
                            data-testid="least-element-d"
                            prop:value=move || d_text.get()
                            on:input=move |ev| d_text.set(event_target_value(&ev))
                            on:keydown=move |ev| match ev.key().as_str() {
                                "ArrowUp" => {
                                    ev.prevent_default();
                                    d_text.set(shift_text(&d_text.get_untracked(), 1, 1, D_MAX, 1));
                                }
                                "ArrowDown" => {
                                    ev.prevent_default();
                                    d_text.set(shift_text(&d_text.get_untracked(), -1, 1, D_MAX, 1));
                                }
                                _ => {}
                            }
                        />
                    </label>
                </Show>
                <Show when=move || kind.get().uses_t()>
                    <label class="field">
                        <span>{move || if kind.get().signed_t() { "t (any whole number)" } else { "t (natural number)" }}</span>
                        <input
                            type="text"
                            inputmode="numeric"
                            autocomplete="off"
                            data-testid="least-element-t"
                            prop:value=move || t_text.get()
                            on:input=move |ev| t_text.set(event_target_value(&ev))
                            on:keydown=move |ev| match ev.key().as_str() {
                                "ArrowUp" => {
                                    ev.prevent_default();
                                    let lowest = if kind.get_untracked().signed_t() { -T_MAX } else { 0 };
                                    t_text.set(shift_text(&t_text.get_untracked(), 1, lowest, T_MAX, 0));
                                }
                                "ArrowDown" => {
                                    ev.prevent_default();
                                    let lowest = if kind.get_untracked().signed_t() { -T_MAX } else { 0 };
                                    t_text.set(shift_text(&t_text.get_untracked(), -1, lowest, T_MAX, 0));
                                }
                                _ => {}
                            }
                        />
                    </label>
                </Show>
            </div>
            <p class="lab-note">"The answer updates as you type. Up and Down arrows in a number box change it by 1."</p>
            {results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn least_model(kind: Kind, d: &str, t: &str) -> Model {
        match compute(kind, d, t) {
            Outcome::Least(m) => *m,
            other => panic!("expected a least element, got {other:?}"),
        }
    }

    #[test]
    fn plan_example_d7_t20() {
        let m = least_model(Kind::Multiples, "7", "20");
        assert_eq!(m.least, 21);
        assert_eq!(m.members, vec![21, 28, 35, 42, 49, 56]);
        assert_eq!(
            m.below.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            vec![17, 18, 19, 20]
        );
        assert!(m.scanned);
        assert!(m.why.iter().any(|p| p.contains("20 = 7·2 + 6")));
    }

    #[test]
    fn other_sets() {
        assert_eq!(least_model(Kind::Square, "", "50").least, 8);
        assert_eq!(least_model(Kind::Power, "", "100").least, 10);
        assert_eq!(least_model(Kind::Below, "", "3").least, 0);
        assert_eq!(least_model(Kind::Multiples, "5", "0").least, 5);
        assert_eq!(least_model(Kind::Multiples, "1", "0").least, 1);
        assert_eq!(least_model(Kind::Square, "", "0").least, 1);
        let big = least_model(Kind::Multiples, "7", "1000000000000");
        assert!(!big.scanned);
        assert_eq!(big.least, 1_000_000_000_006);
    }

    #[test]
    fn empty_and_contrast_sets() {
        for t in ["0", "-5", "−1"] {
            assert!(
                matches!(compute(Kind::Below, "", t), Outcome::Empty { .. }),
                "{t}"
            );
        }
        match compute(Kind::IntegersBelow, "", "3") {
            Outcome::Chain(c) => {
                assert_eq!(c.items, vec!["2", "1", "0", "-1", "-2", "-3", "-4", "-5"])
            }
            other => panic!("{other:?}"),
        }
        match compute(Kind::Reciprocals, "junk", "junk") {
            Outcome::Chain(c) => assert_eq!(c.items[7], "1/8"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn junk_is_a_message_not_a_crash() {
        let junk = [
            "",
            " ",
            "+",
            "-",
            "abc",
            "1e3",
            "3.5",
            "0x10",
            "1234567890123456789012345",
            "-1234567890123456789012345",
            "9223372036854775807",
            "-9223372036854775808",
            "1000000000001",
            "\u{2212}",
            "💥",
        ];
        for &k in &KINDS {
            for d in junk {
                for t in junk {
                    // never panics; the result is a value of some kind
                    let _ = compute(k, d, t);
                }
            }
        }
        for t in [
            "",
            "abc",
            "-1",
            "1000000000001",
            "1234567890123456789012345",
        ] {
            for k in [Kind::Multiples, Kind::Square, Kind::Power] {
                assert!(
                    matches!(compute(k, "7", t), Outcome::Error(_)),
                    "{k:?} {t:?}"
                );
            }
        }
        for d in ["", "abc", "0", "-3", "1000001", "99999999999999999999999"] {
            match compute(Kind::Multiples, d, "20") {
                Outcome::Error(m) => assert!(!m.is_empty()),
                other => panic!("{d:?}: {other:?}"),
            }
        }
        match compute(Kind::Multiples, "0", "20") {
            Outcome::Error(m) => assert!(m.contains("d ≥ 1")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn extremes_are_ok() {
        for k in [Kind::Multiples, Kind::Square, Kind::Power, Kind::Below] {
            for d in ["1", "1000000"] {
                for t in ["0", "1", "1000000000000"] {
                    assert!(
                        matches!(compute(k, d, t), Outcome::Least(_) | Outcome::Empty { .. }),
                        "{k:?} {d} {t}"
                    );
                }
            }
        }
        assert!(matches!(
            compute(Kind::IntegersBelow, "", "-1000000000000"),
            Outcome::Chain(_)
        ));
    }

    #[test]
    fn shifting() {
        assert_eq!(shift_text("abc", 1, 0, T_MAX, 0), "1");
        assert_eq!(shift_text("0", -1, 0, T_MAX, 0), "0");
        assert_eq!(shift_text("-3", -1, -T_MAX, T_MAX, 0), "-4");
        assert_eq!(
            shift_text("9223372036854775807", 1, 0, T_MAX, 0),
            T_MAX.to_string()
        );
        assert_eq!(shift_text("1000000", 1, 1, D_MAX, 1), D_MAX.to_string());
    }
}
