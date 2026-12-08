//! Lab "Venn and membership-table identity checker" (Notes §2.2, Propositions 2.2.0.3 and 2.2.0.8).
//!
//! Test ids all start with `venn-membership-checker-`: `formula-input` (+ `formula-palette-<name>`,
//! `formula-error`), `preset-<n>`, `verdict`, `why`, `witness`, `witness-sets`, `lhs-value`,
//! `rhs-value`, `table`, `row-<r>`, `cell-<r>-<c>`, `head-<c>`, `venn-lhs`, `venn-rhs`
//! (+ `-circle-<i>`, `-region-<mask>`), `venn-note`, and the quiz: `quiz-toggle`, `quiz-venn`
//! (+ `-region-<mask>`), `quiz-check`, `quiz-reset`, `quiz-result`.

use std::collections::BTreeSet;

use dm_ui_kit::{LabFrame, Math, VerdictLine, WhyPanel};
use leptos::prelude::*;

use super::widgets::{FormulaError, FormulaInput, SymbolKey, BTN_ON_STYLE, BTN_STYLE};
use crate::content::s2_2::LAB_VENN;
use crate::engine::expr::{vars, Expr, Mode, Rel};
use crate::engine::parser::parse_set_relation;
use crate::engine::print::to_text;
use crate::engine::sets::{
    check_relation, eval_set, membership_table, region_label, venn_regions, MembershipTable,
    Verdict,
};

const P: &str = "venn-membership-checker";

const PRESETS: [&str; 5] = [
    "C - (A & B) = (C - A) | (C - B)",
    "A - (B | C) = (A - B) | (A - C)",
    "(A | B)^U = A^U & B^U",
    "A | (B & C) = (A | B) & (A | C)",
    "A <= A | B",
];

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

/// A concrete counterexample: the universe {1} and the sets of the failing row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Witness {
    /// "U = {1}, A = {1}, B = ∅".
    pub sets: String,
    /// The left and right side evaluated on those sets, as sets.
    pub lhs_value: String,
    pub rhs_value: String,
    /// "in A; not in B".
    pub region: String,
    /// Index of the failing table row.
    pub row: Option<usize>,
}

/// Everything the lab shows for one typed statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Analysis {
    pub lhs: Expr,
    pub rel: Rel,
    pub rhs: Expr,
    pub lhs_text: String,
    pub rhs_text: String,
    pub verdict: Verdict,
    pub table: MembershipTable,
    /// Table rows where the statement fails.
    pub bad_rows: Vec<usize>,
    /// Venn diagram of 2 or 3 sets, when every set is named A, B or C.
    pub venn_n: Option<usize>,
    pub lhs_shade: Vec<bool>,
    pub rhs_shade: Vec<bool>,
    pub witness: Option<Witness>,
}

fn whole(text: &str, message: String) -> FormulaError {
    FormulaError {
        span: 0..text.chars().count(),
        message,
    }
}

pub(super) fn set_text(s: &BTreeSet<i64>) -> String {
    if s.is_empty() {
        "∅".to_string()
    } else {
        let v: Vec<String> = s.iter().map(|x| x.to_string()).collect();
        format!("{{{}}}", v.join(", "))
    }
}

/// Read and check a statement `lhs = rhs` or `lhs ⊆ rhs`. Total: never panics.
pub(super) fn analyse(text: &str) -> Result<Analysis, FormulaError> {
    if text.trim().is_empty() {
        return Err(FormulaError {
            span: 0..0,
            message: "Type a statement about the sets A, B, C, for example A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C) or A ⊆ A ∪ B. You can also write & for ∩, | for ∪, - for difference, ^U for a complement and <= for ⊆.".to_string(),
        });
    }
    let (lhs, rel, rhs) = parse_set_relation(text).map_err(|e| FormulaError {
        span: e.span,
        message: e.message,
    })?;
    let verdict = check_relation(&lhs, rel, &rhs);
    if let Verdict::TooManyVars { found, max } = &verdict {
        return Err(whole(
            text,
            format!("The statement uses {found} different sets; the lab handles at most {max}."),
        ));
    }
    let table =
        membership_table(&[lhs.clone(), rhs.clone()]).map_err(|e| whole(text, e.to_string()))?;
    let (li, ri) = match table.targets.as_slice() {
        [l, r] => (*l, *r),
        _ => return Err(whole(text, "The table could not be built.".to_string())),
    };
    let bad_rows: Vec<usize> = table
        .rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            let (l, rr) = (
                r.values.get(li).copied().unwrap_or(false),
                r.values.get(ri).copied().unwrap_or(false),
            );
            match rel {
                Rel::Subset => l && !rr,
                Rel::Equal => l != rr,
            }
        })
        .map(|(i, _)| i)
        .collect();

    let mut all: BTreeSet<char> = vars(&lhs).into_iter().collect();
    all.extend(vars(&rhs));
    let venn_n = if all.iter().all(|c| ('A'..='C').contains(c)) {
        Some(if all.contains(&'C') { 3 } else { 2 })
    } else {
        None
    };
    let (lhs_shade, rhs_shade) = match venn_n {
        Some(n) => (venn_regions(&lhs, n), venn_regions(&rhs, n)),
        None => (Vec::new(), Vec::new()),
    };

    let witness = match &verdict {
        Verdict::Fails {
            mask,
            names,
            witness_env,
            ..
        } => {
            let l = eval_set(&lhs, witness_env).map_err(|e| whole(text, e.to_string()))?;
            let r = eval_set(&rhs, witness_env).map_err(|e| whole(text, e.to_string()))?;
            let mut parts = vec!["U = {1}".to_string()];
            for n in names {
                let s = witness_env.sets.get(n).cloned().unwrap_or_default();
                parts.push(format!("{n} = {}", set_text(&s)));
            }
            Some(Witness {
                sets: parts.join(", "),
                lhs_value: set_text(&l),
                rhs_value: set_text(&r),
                region: region_label(names, *mask),
                row: table.rows.iter().position(|r| r.mask == *mask),
            })
        }
        _ => None,
    };
    Ok(Analysis {
        lhs_text: to_text(&lhs, Mode::Set),
        rhs_text: to_text(&rhs, Mode::Set),
        lhs,
        rel,
        rhs,
        verdict,
        table,
        bad_rows,
        venn_n,
        lhs_shade,
        rhs_shade,
        witness,
    })
}

fn headline(a: &Analysis) -> String {
    match (&a.verdict, a.rel) {
        (Verdict::Holds { regions }, Rel::Equal) => {
            let rows = if *regions == 1 {
                "the only row agrees".to_string()
            } else {
                format!("all {regions} rows agree")
            };
            format!(
                "Identity holds ({rows}): {} = {} for every choice of the sets.",
                a.lhs_text, a.rhs_text
            )
        }
        (Verdict::Holds { regions }, Rel::Subset) => {
            let rows = if *regions == 1 {
                "in the only row, ∈ on the left forces ∈ on the right".to_string()
            } else {
                format!("in all {regions} rows, ∈ on the left forces ∈ on the right")
            };
            format!(
                "Inclusion holds ({rows}): {} ⊆ {} for every choice of the sets.",
                a.lhs_text, a.rhs_text
            )
        }
        (_, rel) => {
            let (bad, total) = (a.bad_rows.len(), a.table.rows.len());
            let row = a.bad_rows.first().map(|r| r + 1).unwrap_or(0);
            let which = if bad == 1 {
                format!("it is row {row}")
            } else {
                format!("the first is row {row}")
            };
            if rel == Rel::Equal {
                let rows = if total == 1 {
                    "the only row differs".to_string()
                } else if bad == 1 {
                    format!("{bad} of the {total} rows differs")
                } else {
                    format!("{bad} of the {total} rows differ")
                };
                let which = if total == 1 {
                    String::new()
                } else {
                    format!(" ({which})")
                };
                format!(
                    "Not an identity: {rows}{which}, so {} = {} fails for some sets.",
                    a.lhs_text, a.rhs_text
                )
            } else {
                let rows = if total == 1 {
                    "the only row has".to_string()
                } else if bad == 1 {
                    format!("{bad} of the {total} rows has")
                } else {
                    format!("{bad} of the {total} rows have")
                };
                let which = if total == 1 {
                    String::new()
                } else {
                    format!(" ({which})")
                };
                format!(
                    "Not always true: {rows} ∈ on the left and ∉ on the right{which}, so {} ⊆ {} fails for some sets.",
                    a.lhs_text, a.rhs_text
                )
            }
        }
    }
}

/// Region masks where the student's shading differs from the target.
pub(super) fn wrong_regions(target: &[bool], mine: &BTreeSet<usize>) -> Vec<usize> {
    (0..target.len())
        .filter(|m| target.get(*m).copied().unwrap_or(false) != mine.contains(m))
        .collect()
}

// ---------------------------------------------------------------------------
// Venn diagram
// ---------------------------------------------------------------------------

const TH: &str = "padding:4px 12px;border-bottom:2px solid var(--line);white-space:nowrap";
const TD: &str = "padding:3px 12px;border-bottom:1px solid var(--line)";

const BOX_W: f64 = 300.0;

/// Circle centres and radius, and the height of the universe box.
fn geometry(n: usize) -> (Vec<(f64, f64)>, f64, f64) {
    if n >= 3 {
        (
            vec![(115.0, 95.0), (185.0, 95.0), (150.0, 155.0)],
            55.0,
            230.0,
        )
    } else {
        (vec![(115.0, 100.0), (185.0, 100.0)], 55.0, 200.0)
    }
}

fn fmt(x: f64) -> String {
    format!("{x:.1}")
}

fn nest(ids: &[String], inner: AnyView) -> AnyView {
    match ids.split_last() {
        None => inner,
        Some((last, rest)) => {
            let wrapped = view! { <g clip-path=format!("url(#{last})")>{inner}</g> }.into_any();
            nest(rest, wrapped)
        }
    }
}

/// An SVG Venn diagram of `n` (2 or 3) sets. Regions are numbered by membership mask (bit 0 = A,
/// bit 1 = B, bit 2 = C). `on_toggle` makes the regions clickable and keyboard-operable.
fn venn_svg(
    testid: String,
    n: usize,
    shade: Signal<Vec<bool>>,
    highlight: Signal<Option<usize>>,
    wrong: Signal<Vec<usize>>,
    on_toggle: Option<Callback<usize>>,
    label: String,
) -> impl IntoView {
    let n = n.clamp(2, 3);
    let (centres, r, h) = geometry(n);
    let names = ['A', 'B', 'C'];
    let defs = centres
        .iter()
        .enumerate()
        .map(|(i, (cx, cy))| {
            let inside = format!("{testid}-in{i}");
            let outside = format!("{testid}-out{i}");
            let d = format!(
                "M0 0H{BOX_W}V{h}H0Z M{} {}a{r} {r} 0 1 0 {} 0a{r} {r} 0 1 0 {} 0Z",
                fmt(cx - r),
                fmt(*cy),
                fmt(2.0 * r),
                fmt(-2.0 * r)
            );
            view! {
                <clipPath id=inside><circle cx=fmt(*cx) cy=fmt(*cy) r=fmt(r) /></clipPath>
                <clipPath id=outside><path d=d clip-rule="evenodd" /></clipPath>
            }
        })
        .collect_view();
    let regions = (0..1usize << n)
        .map(|m| {
            let ids: Vec<String> = (0..n)
                .map(|i| {
                    if (m >> i) & 1 == 1 {
                        format!("{testid}-in{i}")
                    } else {
                        format!("{testid}-out{i}")
                    }
                })
                .collect();
            let fill = view! {
                <g>
                    <rect x="10" y="10" width=fmt(BOX_W - 20.0) height=fmt(h - 20.0)
                        style=move || if shade.get().get(m).copied().unwrap_or(false) {
                            "fill:var(--accent);fill-opacity:0.45"
                        } else {
                            "fill:#ffffff;fill-opacity:0"
                        } />
                    <rect x="10" y="10" width=fmt(BOX_W - 20.0) height=fmt(h - 20.0)
                        style=move || if highlight.get() == Some(m) {
                            "fill:#e0a100;fill-opacity:0.5"
                        } else {
                            "fill:#e0a100;fill-opacity:0"
                        } />
                    <rect x="10" y="10" width=fmt(BOX_W - 20.0) height=fmt(h - 20.0)
                        style=move || if wrong.get().contains(&m) {
                            "fill:#b4410c;fill-opacity:0.55"
                        } else {
                            "fill:#b4410c;fill-opacity:0"
                        } />
                </g>
            }
            .into_any();
            let inner = nest(&ids, fill);
            let desc = region_label(&names[..n], m);
            let interactive = on_toggle.is_some();
            view! {
                <g
                    data-testid=format!("{testid}-region-{m}")
                    data-mask=m.to_string()
                    data-shaded=move || shade.get().get(m).copied().unwrap_or(false).to_string()
                    role=if interactive { "button" } else { "img" }
                    tabindex=if interactive { "0" } else { "-1" }
                    aria-label=move || format!(
                        "Region {desc}: {}",
                        if shade.get().get(m).copied().unwrap_or(false) { "shaded" } else { "not shaded" }
                    )
                    style=if interactive { "cursor:pointer" } else { "" }
                    on:click=move |_| if let Some(cb) = on_toggle { cb.run(m) }
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == " " || ev.key() == "Enter" {
                            ev.prevent_default();
                            if let Some(cb) = on_toggle {
                                cb.run(m);
                            }
                        }
                    }
                >
                    {inner}
                </g>
            }
        })
        .collect_view();
    let outlines = centres
        .iter()
        .enumerate()
        .map(|(i, (cx, cy))| {
            let lx = match i {
                0 => cx - r + 6.0,
                1 => cx + r - 14.0,
                _ => cx + 4.0,
            };
            let ly = if i == 2 { cy + r + 14.0 } else { cy - r - 6.0 };
            view! {
                <circle data-testid=format!("{testid}-circle-{i}")
                    cx=fmt(*cx) cy=fmt(*cy) r=fmt(r)
                    style="fill:none;stroke:var(--ink);stroke-width:1.6;pointer-events:none" />
                <text x=fmt(lx) y=fmt(ly) style="font-size:15px;font-weight:700;fill:var(--ink);pointer-events:none">
                    {names[i].to_string()}
                </text>
            }
        })
        .collect_view();
    view! {
        <svg
            viewBox=format!("0 0 {BOX_W} {h}")
            data-testid=testid
            data-circles=n.to_string()
            role="group"
            aria-label=label
            style="width:100%;max-width:300px;height:auto;display:block"
        >
            <defs>{defs}</defs>
            <rect x="10" y="10" width=fmt(BOX_W - 20.0) height=fmt(h - 20.0)
                style="fill:var(--panel);stroke:var(--muted);stroke-width:1.2" />
            <text x="16" y="26" style="font-size:13px;fill:var(--muted);pointer-events:none">"U"</text>
            {regions}
            {outlines}
        </svg>
    }
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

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
        k("^U", "ᶜ", "complement"),
        k("(", "(", "open"),
        k(")", ")", "close"),
        k(" = ", "=", "equals"),
        k(" ⊆ ", "⊆", "subset"),
    ]
}

fn cell(v: bool) -> &'static str {
    if v {
        "∈"
    } else {
        "∉"
    }
}

#[component]
pub fn VennMembershipChecker() -> impl IntoView {
    let text = RwSignal::new(PRESETS[0].to_string());
    let generation = RwSignal::new(0usize);
    let selected = RwSignal::new(None::<usize>);
    let quiz_on = RwSignal::new(false);
    let mine = RwSignal::new(BTreeSet::<usize>::new());
    let checked = RwSignal::new(false);
    let info = crate::content::s2_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_VENN)
        .expect("registered");

    let analysis = Memo::new(move |_| analyse(&text.get()));
    let error = Signal::derive(move || analysis.get().err());

    // A new left side or a different diagram starts the quiz over.
    let quiz_key = Memo::new(move |_| analysis.get().ok().map(|a| (a.venn_n, a.lhs_shade.clone())));
    Effect::new(move |_| {
        quiz_key.track();
        mine.set(BTreeSet::new());
        checked.set(false);
    });
    Effect::new(move |_| {
        text.track();
        selected.set(None);
    });

    let presets = PRESETS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let p = *p;
            view! {
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-preset-{i}")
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
        let a =
            match analysis.get() {
                Ok(a) => a,
                Err(_) => return view! {
                    <p class="lab-note" data-testid=format!("{P}-blocked")>
                        "Fix the statement above to see the diagrams, the table and the verdict."
                    </p>
                }
                .into_any(),
            };
        let head = headline(&a);
        let ok = a.bad_rows.is_empty();

        // Venn panels
        let venn = match a.venn_n {
            Some(n) => {
                let hl = Signal::derive(move || {
                    selected.get().and_then(|r| {
                        let a = analysis.get().ok()?;
                        let row = a.table.rows.get(r)?;
                        let mut m = 0usize;
                        for (c, inn) in &row.inputs {
                            if *inn {
                                m |= 1 << (*c as usize - 'A' as usize);
                            }
                        }
                        Some(m)
                    })
                });
                let none = Signal::derive(Vec::<usize>::new);
                let l = a.lhs_shade.clone();
                let r = a.rhs_shade.clone();
                Some(view! {
                    <div style="display:flex;gap:18px;flex-wrap:wrap">
                        <figure style="margin:0;flex:1 1 220px;max-width:320px">
                            <figcaption>"Left side: "<Math tex=crate::engine::print::to_tex(&a.lhs, Mode::Set) /></figcaption>
                            {venn_svg(format!("{P}-venn-lhs"), n, Signal::derive(move || l.clone()), hl, none, None, "Venn diagram of the left side".to_string())}
                        </figure>
                        <figure style="margin:0;flex:1 1 220px;max-width:320px">
                            <figcaption>"Right side: "<Math tex=crate::engine::print::to_tex(&a.rhs, Mode::Set) /></figcaption>
                            {venn_svg(format!("{P}-venn-rhs"), n, Signal::derive(move || r.clone()), hl, none, None, "Venn diagram of the right side".to_string())}
                        </figure>
                    </div>
                }.into_any())
            }
            None => Some(
                view! {
                    <p class="lab-note" data-testid=format!("{P}-venn-note")>
                        "The Venn diagram is drawn for statements about the sets A, B and C only; this statement uses other letters, so only the table is shown."
                    </p>
                }
                .into_any(),
            ),
        };

        // Table
        let t = a.table.clone();
        let li = t.targets.first().copied().unwrap_or(0);
        let ri = t.targets.get(1).copied().unwrap_or(0);
        let n_in = t.names.len();
        let head_cells = t
            .names
            .iter()
            .map(|c| view! { <th scope="col" style=TH><Math tex=c.to_string() /></th> }.into_any())
            .chain(t.columns.iter().enumerate().map(|(i, c)| {
                let mark = if i == li && i == ri {
                    " (both sides)"
                } else if i == li {
                    " (left)"
                } else if i == ri {
                    " (right)"
                } else {
                    ""
                };
                let tex = c.tex.clone();
                view! {
                    <th scope="col" style=TH data-testid=format!("{P}-head-{}", n_in + i)>
                        <Math tex=tex />{mark}
                    </th>
                }
                .into_any()
            }))
            .collect_view();
        let bad = a.bad_rows.clone();
        let rows = t
            .rows
            .iter()
            .enumerate()
            .map(|(ri_, row)| {
                let differs = bad.contains(&ri_);
                let style = if differs {
                    "background:#f3c9b5;color:#7a1f00;font-weight:700;cursor:pointer"
                } else {
                    "cursor:pointer"
                };
                let inputs = row
                    .inputs
                    .iter()
                    .enumerate()
                    .map(|(c, (_, v))| {
                        view! { <td style=TD data-testid=format!("{P}-cell-{ri_}-{c}") data-in=v.to_string()>{cell(*v)}</td> }
                    })
                    .collect_view();
                let outs = row
                    .values
                    .iter()
                    .enumerate()
                    .map(|(c, v)| {
                        view! { <td style=TD data-testid=format!("{P}-cell-{ri_}-{}", n_in + c) data-in=v.to_string()>{cell(*v)}</td> }
                    })
                    .collect_view();
                view! {
                    <tr data-testid=format!("{P}-row-{ri_}") data-differs=differs.to_string()
                        tabindex="0" style=style
                        aria-label=format!("Row {}", ri_ + 1)
                        on:click=move |_| selected.set(Some(ri_))
                        on:focus=move |_| selected.set(Some(ri_))>
                        {inputs}{outs}
                    </tr>
                }
            })
            .collect_view();

        let why = match (&a.witness, &a.verdict) {
            (Some(w), _) => view! {
                <div data-testid=format!("{P}-why")>
                    <p>"A statement about all sets is refuted by a single choice of sets. Row "
                        {(w.row.map(|r| r + 1).unwrap_or(0)).to_string()}
                        " describes an element that lies "{w.region.clone()}
                        "; it is in the left side exactly when the left column says ∈, and likewise on the right."</p>
                    <p>"Put exactly that element, 1, into a universe of its own and build the sets from the row:"</p>
                    <p><strong data-testid=format!("{P}-witness-sets")>{w.sets.clone()}</strong></p>
                    <p>"Evaluating both sides on these sets: the left side "{a.lhs_text.clone()}" is "
                        <strong data-testid=format!("{P}-lhs-value")>{w.lhs_value.clone()}</strong>
                        " and the right side "{a.rhs_text.clone()}" is "
                        <strong data-testid=format!("{P}-rhs-value")>{w.rhs_value.clone()}</strong>
                        {match a.rel {
                            Rel::Equal => ". These are different sets, so the two sides are not equal.",
                            Rel::Subset => ". The left side has an element the right side lacks, so the left side is not a subset of the right.",
                        }}</p>
                </div>
            }
            .into_any(),
            _ => view! {
                <div data-testid=format!("{P}-why")>
                    <p>"Every element of the universe falls into exactly one row of the table: the row records which of the sets it lies in. "
                        {match a.rel {
                            Rel::Equal => "In every row the left and right columns give the same answer, so an element is in the left side exactly when it is in the right side. That is what \"the two sets have the same elements\" says, so the sets are equal whatever they are.",
                            Rel::Subset => "In every row where the left column says ∈, the right column says ∈ as well, so each element of the left side is in the right side. That is the definition of ⊆, so the inclusion holds whatever the sets are.",
                        }}</p>
                    <p>"The table is a truth table for the statements “x ∈ A”, “x ∈ B”, “x ∈ C”, with ∈ playing the role of T and ∉ the role of F. This one table check replaces a proof by double inclusion."</p>
                </div>
            }
            .into_any(),
        };

        view! {
            <div class="lab-results">
                <VerdictLine testid=format!("{P}-verdict") class=if ok { "ok".to_string() } else { "bad".to_string() }>
                    {head.clone()}
                </VerdictLine>
                {venn}
                <h4>"Membership table"</h4>
                <p class="lab-note">"Each row is one kind of element x: it says which of the sets contain x, then whether x lies in each part of the expression. Click or tab to a row to see its region in the diagrams."</p>
                <div style="overflow-x:auto">
                    <table data-testid=format!("{P}-table") style="border-collapse:collapse;text-align:center"
                        aria-label="Membership table">
                        <thead><tr>{head_cells}</tr></thead>
                        <tbody>{rows}</tbody>
                    </table>
                </div>
                <WhyPanel>{why}</WhyPanel>
            </div>
        }
        .into_any()
    };

    // Quiz: shade the left side yourself.
    let quiz = move || {
        if !quiz_on.get() {
            return ().into_any();
        }
        let Ok(a) = analysis.get() else {
            return view! { <p class="lab-note">"Fix the statement first; the quiz shades its left side."</p> }.into_any();
        };
        let Some(n) = a.venn_n else {
            return view! { <p class="lab-note">"The shading quiz needs a statement about the sets A, B and C only."</p> }.into_any();
        };
        let target = a.lhs_shade.clone();
        let target2 = target.clone();
        let shade = Signal::derive(move || {
            let m = mine.get();
            (0..target2.len())
                .map(|i| m.contains(&i))
                .collect::<Vec<bool>>()
        });
        let t3 = target.clone();
        let wrong = Signal::derive(move || {
            if checked.get() {
                wrong_regions(&t3, &mine.get())
            } else {
                Vec::new()
            }
        });
        let t4 = target.clone();
        let result = move || {
            if !checked.get() {
                return view! { <p class="lab-note" data-testid=format!("{P}-quiz-result")>"Click or press Space on the regions that belong to "{a.lhs_text.clone()}", then check."</p> }.into_any();
            }
            let w = wrong_regions(&t4, &mine.get());
            if w.is_empty() {
                view! { <p class="verdict ok" data-testid=format!("{P}-quiz-result")>"Correct: your shading is exactly the left side."</p> }.into_any()
            } else {
                let names = ['A', 'B', 'C'];
                let list: Vec<String> = w.iter().map(|m| region_label(&names[..n], *m)).collect();
                view! { <p class="lab-error" role="alert" data-testid=format!("{P}-quiz-result")>
                    {format!("{} region(s) are wrong (outlined in red): {}.", w.len(), list.join(" | "))}</p> }.into_any()
            }
        };
        view! {
            <div data-testid=format!("{P}-quiz")>
                <p class="lab-note">"Shade the left side "<Math tex=crate::engine::print::to_tex(&a.lhs, Mode::Set) />" yourself. Regions toggle with a click, or Tab to a region and press Space."</p>
                <figure style="margin:0;max-width:320px">
                    {venn_svg(format!("{P}-quiz-venn"), n, shade, Signal::derive(|| None), wrong,
                        Some(Callback::new(move |m: usize| {
                            checked.set(false);
                            mine.update(|s| { if !s.remove(&m) { s.insert(m); } });
                        })), "Your shading".to_string())}
                </figure>
                <div class="controls">
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-quiz-check")
                        on:click=move |_| checked.set(true)>"Check my shading"</button>
                    <button type="button" style=BTN_STYLE data-testid=format!("{P}-quiz-reset")
                        on:click=move |_| { mine.set(BTreeSet::new()); checked.set(false); }>"Clear"</button>
                </div>
                {result}
            </div>
        }
        .into_any()
    };

    view! {
        <LabFrame info=info>
            <p class="lab-note">"Examples to try: "</p>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">{presets}</div>
            {move || {
                generation.track();
                view! {
                    <FormulaInput
                        prefix="venn-membership-checker-formula"
                        label="Statement"
                        text=text
                        symbols=symbols()
                        error=error
                        on_enter=Callback::new(|_| {})
                    />
                }
            }}
            {results}
            <h4>"Shade it yourself"</h4>
            <button type="button" data-testid=format!("{P}-quiz-toggle")
                aria-pressed=move || quiz_on.get().to_string()
                style=move || if quiz_on.get() { BTN_ON_STYLE } else { BTN_STYLE }
                on:click=move |_| quiz_on.update(|q| *q = !*q)>
                {move || if quiz_on.get() { "Quiz mode: on" } else { "Quiz mode: off" }}
            </button>
            {quiz}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Analysis {
        analyse(s).unwrap_or_else(|e| panic!("{s}: {}", e.message))
    }

    #[test]
    fn acceptance_cases() {
        let a = ok("C - (A & B) = (C - A) | (C - B)");
        assert!(matches!(a.verdict, Verdict::Holds { regions: 8 }));
        assert!(a.bad_rows.is_empty());
        assert_eq!(a.venn_n, Some(3));
        assert!(headline(&a).contains("all 8 rows agree"));

        let a = ok("A - (B | C) = (A - B) | (A - C)");
        assert!(!a.bad_rows.is_empty());
        let w = a.witness.as_ref().unwrap();
        assert_ne!(w.lhs_value, w.rhs_value);

        let a = ok("(A | B)^U = A^U & B^U");
        assert!(matches!(a.verdict, Verdict::Holds { regions: 4 }));
        assert_eq!(a.venn_n, Some(2));
    }

    #[test]
    fn bracket_error_and_junk() {
        let e = analyse("A | B & C").unwrap_err();
        assert!(e.message.contains("Brackets"), "{}", e.message);
        for s in [
            "",
            "   ",
            "A",
            "=",
            "A =",
            "= A",
            "A = = B",
            "((A",
            "A ⊆ B ⊆ C",
            "😀 = 😀",
            "A = B | ",
            "∅ = ∅",
            "U = U",
            "A = A^U^U",
            "A ⊆ ∅",
            "∅ ⊆ A",
            "A Δ B = (A - B) | (B - A)",
            "A = B & C & D & E & F & G",
        ] {
            let _ = analyse(s);
        }
        let long = format!("A = {}", "A | ".repeat(400));
        assert!(analyse(&long).is_err());
    }

    #[test]
    fn subset_and_other_letters() {
        let a = ok("A <= A | B");
        assert!(matches!(a.verdict, Verdict::Holds { .. }));
        let a = ok("A | B <= A");
        assert_eq!(a.bad_rows.len(), 1);
        assert!(a.witness.as_ref().unwrap().sets.contains("B = {1}"));
        let a = ok("X & Y = Y & X");
        assert_eq!(a.venn_n, None);
        assert!(a.lhs_shade.is_empty());
        let a = ok("∅ = A - A");
        assert!(matches!(a.verdict, Verdict::Holds { .. }));
    }

    #[test]
    fn counterexample_really_differs() {
        for s in [
            "A - (B | C) = (A - B) | (A - C)",
            "A | C = B | C",
            "A & B = A | B",
        ] {
            let a = ok(s);
            let w = a.witness.expect("fails");
            assert_ne!(w.lhs_value, w.rhs_value, "{s}");
        }
    }

    #[test]
    fn quiz_wrong_regions() {
        let target = vec![false, true, false, true];
        let mine: BTreeSet<usize> = [1, 2].into_iter().collect();
        assert_eq!(wrong_regions(&target, &mine), vec![2, 3]);
        assert!(wrong_regions(&target, &[1, 3].into_iter().collect()).is_empty());
    }
}
