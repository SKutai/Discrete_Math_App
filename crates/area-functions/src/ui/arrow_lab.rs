//! Lab `fn-arrow` (Notes §5.1, Def 5.1.0.1 and Def 5.1.0.7, pp. 105-106): an arrow diagram of a
//! finite relation, with verdicts for "function", injective, surjective, bijective.
//! All mathematics is in `crate::engine::finite_map`; this file only parses, formats and draws.

use dm_ui_kit::{LabFrame, RichText, WhyPanel};
use leptos::html::Input;
use leptos::prelude::*;

use crate::content::s5_1::{section, LAB_ARROW};
use crate::engine::finite_map::{
    check_function, classify, image, inverse_on_image, parse_labels, parse_pairs, Field, FnVerdict,
    Rel,
};

const INIT_A: &str = "1, 2, 3";
const INIT_B: &str = "a, b";
const INIT_PAIRS: &str = "1->a, 2->a, 3->b";

/// Preset buttons: (button label, A, B, arrows).
const PRESETS: [(&str, &str, &str, &str); 5] = [
    ("a function", INIT_A, INIT_B, INIT_PAIRS),
    ("not total", "1, 2, 3", "a, b", "1->a, 2->b"),
    (
        "not well-defined",
        "1, 2, 3",
        "a, b",
        "1->a, 1->b, 2->a, 3->b",
    ),
    ("a bijection", "1, 2, 3", "a, b, c", "1->b, 2->c, 3->a"),
    ("empty domain", "", "a, b", ""),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Yes,
    No,
    Na,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Yes => "yes",
            State::No => "no",
            State::Na => "na",
        }
    }
}

/// Everything the page shows for one valid input.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    a: Vec<String>,
    b: Vec<String>,
    pairs: Vec<(usize, usize)>,
    fn_line: (State, String),
    fn_detail: Vec<String>,
    inj_line: (State, String),
    surj_line: (State, String),
    bij_line: (State, String),
    inv_line: (State, String),
    image_line: Option<String>,
    why: String,
    /// Witness highlighting: dots of A, dots of B, arrows.
    bad_a: Vec<usize>,
    bad_b: Vec<usize>,
    bad_arrows: Vec<(usize, usize)>,
}

/// What the page shows: the last valid model, plus the current error if the input is invalid.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    model: Option<Model>,
    error: Option<(Field, String)>,
}

fn name(v: &[String], i: usize) -> String {
    v.get(i).cloned().unwrap_or_else(|| "?".to_string())
}

/// "a", "a and b", "a, b and c".
fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [x] => x.clone(),
        [init @ .., last] => format!("{} and {}", init.join(", "), last),
    }
}

fn count_word(n: usize) -> String {
    match n {
        2 => "two".to_string(),
        _ => n.to_string(),
    }
}

/// Pure input-to-outcome function of the lab. Never panics.
fn compute(a_text: &str, b_text: &str, pairs_text: &str) -> Result<Model, (Field, String)> {
    let a = parse_labels(a_text, Field::A).map_err(|e| (Field::A, e.message()))?;
    let b = parse_labels(b_text, Field::B).map_err(|e| (Field::B, e.message()))?;
    let pairs = parse_pairs(pairs_text, &a, &b).map_err(|e| (Field::Pairs, e.message()))?;
    let rel = Rel {
        dom: a.len(),
        cod: b.len(),
        pairs: pairs.clone(),
    };
    let verdict = check_function(&rel).map_err(|e| (Field::Pairs, e.message()))?;
    let na = "Not applicable: f is not a function.".to_string();
    let mut m = Model {
        a: a.clone(),
        b: b.clone(),
        pairs,
        fn_line: (State::Yes, String::new()),
        fn_detail: Vec::new(),
        inj_line: (State::Na, na.clone()),
        surj_line: (State::Na, na.clone()),
        bij_line: (State::Na, na.clone()),
        inv_line: (State::Na, na),
        image_line: None,
        why: String::new(),
        bad_a: Vec::new(),
        bad_b: Vec::new(),
        bad_arrows: Vec::new(),
    };
    match verdict {
        FnVerdict::NotFunction {
            no_output,
            many_outputs,
        } => {
            let mut clauses = Vec::new();
            if let Some(&x) = no_output.first() {
                clauses.push(format!("{} has no arrow (totality fails)", name(&a, x)));
            }
            if let Some((x, outs)) = many_outputs.first() {
                let tos: Vec<String> = outs
                    .iter()
                    .map(|&o| format!("to {}", name(&b, o)))
                    .collect();
                clauses.push(format!(
                    "{} has {} arrows, {} (well-definedness fails)",
                    name(&a, *x),
                    count_word(outs.len()),
                    join_and(&tos)
                ));
            }
            m.fn_line = (
                State::No,
                format!("Not a function: {}.", clauses.join("; ")),
            );
            if !no_output.is_empty() {
                let l: Vec<String> = no_output.iter().map(|&x| name(&a, x)).collect();
                m.fn_detail
                    .push(format!("Inputs without an arrow: {}", l.join(", ")));
            }
            if !many_outputs.is_empty() {
                let l: Vec<String> = many_outputs.iter().map(|(x, _)| name(&a, *x)).collect();
                m.fn_detail
                    .push(format!("Inputs with several arrows: {}", l.join(", ")));
            }
            m.bad_a = no_output
                .iter()
                .copied()
                .chain(many_outputs.iter().map(|(x, _)| *x))
                .collect();
            for (x, outs) in &many_outputs {
                for &o in outs {
                    m.bad_arrows.push((*x, o));
                }
            }
            m.why = "A function needs exactly one arrow leaving every element of A. The highlighted elements break that rule, so the three tests below do not apply.".to_string();
        }
        FnVerdict::Function(f) => {
            m.fn_line = (State::Yes, "f is a function from A to B.".to_string());
            let c = classify(&f);
            let im: Vec<String> = image(&f).iter().map(|&x| name(&b, x)).collect();
            m.image_line = Some(format!("Im f = {{{}}}", im.join(", ")));
            match c.collision {
                None => m.inj_line = (State::Yes, "Injective (1-1).".to_string()),
                Some((a1, a2, bb)) => {
                    let (x1, x2, y) = (name(&a, a1), name(&a, a2), name(&b, bb));
                    m.inj_line = (
                        State::No,
                        format!("Not injective: f({x1}) = f({x2}) = {y} but {x1} ≠ {x2}."),
                    );
                    m.bad_a.push(a1);
                    m.bad_a.push(a2);
                    m.bad_b.push(bb);
                    m.bad_arrows.push((a1, bb));
                    m.bad_arrows.push((a2, bb));
                }
            }
            if c.missed.is_empty() {
                m.surj_line = (
                    State::Yes,
                    "Surjective (onto): every element of B is hit.".to_string(),
                );
            } else {
                let l: Vec<String> = c.missed.iter().map(|&x| name(&b, x)).collect();
                let verb = if l.len() == 1 { "is" } else { "are" };
                m.surj_line = (
                    State::No,
                    format!("Not surjective: {} {} not hit.", join_and(&l), verb),
                );
                m.bad_b.extend(c.missed.iter().copied());
            }
            m.inv_line = match inverse_on_image(&f) {
                Ok(inv) => {
                    let pairs: Vec<String> = inv
                        .iter()
                        .map(|&(y, x)| format!("({}, {})", name(&b, y), name(&a, x)))
                        .collect();
                    let dom = if c.bijective { "B" } else { "Im f" };
                    (
                        State::Yes,
                        format!(
                            "Inverse: f is injective, so f⁻¹ : {dom} → A is a function, f⁻¹ = {{{}}}. (Notes §5.1, Definition 5.1.0.10 and Proposition 5.1.0.11 (p. 108){}.)",
                            pairs.join(", "),
                            if c.bijective { "; a bijection gives f⁻¹ : B → A" } else { "" }
                        ),
                    )
                }
                Err((a1, a2, bb)) => (
                    State::No,
                    format!(
                        "No inverse function: f({0}) = f({1}) = {2}, so reversing the arrows gives {0} and {1} for {2}.",
                        name(&a, a1),
                        name(&a, a2),
                        name(&b, bb)
                    ),
                ),
            };
            m.bij_line = if c.bijective {
                (State::Yes, "Bijective.".to_string())
            } else {
                (State::No, "Not bijective.".to_string())
            };
            m.why = match (&c.collision, c.missed.is_empty()) {
                (None, true) => "Each element of B receives exactly one arrow, so f matches A with B one to one.".to_string(),
                (None, false) => "No two inputs share an output, but some element of B receives no arrow.".to_string(),
                (Some(_), true) => "Every element of B is hit, but two different inputs end at the same element.".to_string(),
                (Some(_), false) => "Two different inputs share an output, and some element of B receives no arrow.".to_string(),
            };
        }
    }
    Ok(m)
}

/// The arrow text after toggling the arrow `i -> j` in `m`.
fn toggled_text(m: &Model, i: usize, j: usize) -> String {
    let mut pairs = m.pairs.clone();
    if let Some(p) = pairs.iter().position(|&p| p == (i, j)) {
        pairs.remove(p);
    } else {
        pairs.push((i, j));
    }
    pairs
        .iter()
        .map(|&(x, y)| format!("{}->{}", name(&m.a, x), name(&m.b, y)))
        .collect::<Vec<_>>()
        .join(", ")
}

const W: f64 = 520.0;
const X_LEFT: f64 = 150.0;
const X_RIGHT: f64 = 370.0;
const ROW: f64 = 44.0;
const TOP: f64 = 34.0;
const R: f64 = 11.0;

fn y_of(i: usize) -> f64 {
    TOP + ROW * i as f64
}

const INK: &str = "var(--ink)";
const WARN: &str = "var(--warm)";
const ACCENT: &str = "var(--accent)";

#[component]
pub fn ArrowLab() -> impl IntoView {
    let a_text = RwSignal::new(String::from(INIT_A));
    let b_text = RwSignal::new(String::from(INIT_B));
    let p_text = RwSignal::new(String::from(INIT_PAIRS));
    let a_ref = NodeRef::<Input>::new();
    let b_ref = NodeRef::<Input>::new();
    let p_ref = NodeRef::<Input>::new();
    let selected = RwSignal::new(None::<usize>);

    // The last valid model stays visible when the input becomes invalid.
    let shown = Memo::new(move |prev: Option<&Shown>| {
        match compute(&a_text.get(), &b_text.get(), &p_text.get()) {
            Ok(m) => Shown {
                model: Some(m),
                error: None,
            },
            Err(e) => Shown {
                model: prev.and_then(|p| p.model.clone()),
                error: Some(e),
            },
        }
    });
    // Dots only change when labels or witness sets change, so keyboard focus survives toggling.
    let dots = Memo::new(move |_| shown.get().model.map(|m| (m.a, m.b, m.bad_a, m.bad_b)));
    let error_in = move |f: Field| shown.get().error.is_some_and(|(g, _)| g == f);

    let apply = move |a: &str, b: &str, p: &str| {
        a_text.set(a.to_string());
        b_text.set(b.to_string());
        p_text.set(p.to_string());
        if let Some(el) = a_ref.get() {
            el.set_value(a);
        }
        if let Some(el) = b_ref.get() {
            el.set_value(b);
        }
        if let Some(el) = p_ref.get() {
            el.set_value(p);
        }
        selected.set(None);
    };

    // While the text is invalid the diagram is stale: dot clicks must not rewrite the fields.
    let click_left = move |i: usize| {
        if shown.get_untracked().error.is_some() {
            return;
        }
        selected.update(|s| *s = if *s == Some(i) { None } else { Some(i) });
    };
    let click_right = move |j: usize| {
        let sh = shown.get_untracked();
        if let (Some(i), Some(m), None) = (selected.get_untracked(), sh.model, sh.error) {
            let t = toggled_text(&m, i, j);
            p_text.set(t.clone());
            if let Some(el) = p_ref.get() {
                el.set_value(&t);
            }
        }
        selected.set(None);
    };

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_ARROW)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_ARROW,
            title: "Arrow-diagram lab",
            description: "",
        });

    let field_view = move |label: &'static str,
                           id: &'static str,
                           init: &'static str,
                           f: Field,
                           sig: RwSignal<String>,
                           r: NodeRef<Input>| {
        view! {
            <label class="field"><span>{label}</span>
                <input type="text" id=id data-testid=id value=init node_ref=r
                    aria-invalid=move || if error_in(f) { "true" } else { "false" }
                    aria-describedby="fn-error"
                    autocomplete="off" spellcheck="false"
                    on:input=move |ev| sig.set(event_target_value(&ev)) /></label>
        }
    };

    let arrows_layer = move || {
        let Some(m) = shown.get().model else {
            return ().into_any();
        };
        m.pairs
            .iter()
            .map(|&(i, j)| {
                let bad = m.bad_arrows.contains(&(i, j));
                let (x1, y1) = (X_LEFT + R, y_of(i));
                let (x2, y2) = (X_RIGHT - R - 6.0, y_of(j));
                let label = format!(
                    "Arrow from {} to {}{}",
                    name(&m.a, i),
                    name(&m.b, j),
                    if bad { " (witness)" } else { "" }
                );
                let color = if bad { WARN } else { INK };
                let head = if bad { "url(#fn-head-bad)" } else { "url(#fn-head)" };
                view! {
                    <line x1=format!("{x1:.1}") y1=format!("{y1:.1}") x2=format!("{x2:.1}") y2=format!("{y2:.1}")
                        style=format!("stroke:{color};stroke-width:{}", if bad { 3 } else { 2 })
                        marker-end=head
                        role="img" aria-label=label
                        data-witness=if bad { "true" } else { "false" } />
                }
            })
            .collect_view()
            .into_any()
    };

    let dots_layer = move || {
        let Some((a, b, bad_a, bad_b)) = dots.get() else {
            return ().into_any();
        };
        let left = a
            .iter()
            .enumerate()
            .map(|(i, nm)| {
                let bad = bad_a.contains(&i);
                let label = format!(
                    "Domain element {nm}{}",
                    if bad { " (witness)" } else { "" }
                );
                let nm = nm.clone();
                view! {
                    <g tabindex="0" role="button" aria-label=label data-witness=if bad { "true" } else { "false" }
                        aria-pressed=move || if selected.get() == Some(i) { "true" } else { "false" }
                        style="cursor:pointer"
                        on:click=move |_| click_left(i)
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " { ev.prevent_default(); click_left(i); }
                        }>
                        <text x=format!("{:.1}", X_LEFT - R - 8.0) y=format!("{:.1}", y_of(i) + 5.0) text-anchor="end"
                            style=format!("fill:{};font-size:15px", if bad { WARN } else { INK })>{nm}</text>
                        <circle cx=format!("{X_LEFT:.1}") cy=format!("{:.1}", y_of(i)) r=format!("{R}")
                            style=move || format!("fill:{};stroke:{};stroke-width:{}",
                                if selected.get() == Some(i) { ACCENT } else { "var(--panel)" },
                                if bad { WARN } else { INK },
                                if bad || selected.get() == Some(i) { 3 } else { 2 }) />
                    </g>
                }
            })
            .collect_view();
        let right = b
            .iter()
            .enumerate()
            .map(|(j, nm)| {
                let bad = bad_b.contains(&j);
                let label = format!(
                    "Codomain element {nm}{}",
                    if bad { " (witness)" } else { "" }
                );
                let nm = nm.clone();
                view! {
                    <g tabindex="0" role="button" aria-label=label data-witness=if bad { "true" } else { "false" }
                        style="cursor:pointer"
                        on:click=move |_| click_right(j)
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " { ev.prevent_default(); click_right(j); }
                        }>
                        <circle cx=format!("{X_RIGHT:.1}") cy=format!("{:.1}", y_of(j)) r=format!("{R}")
                            style=format!("fill:var(--panel);stroke:{};stroke-width:{}", if bad { WARN } else { INK }, if bad { 3 } else { 2 }) />
                        <text x=format!("{:.1}", X_RIGHT + R + 8.0) y=format!("{:.1}", y_of(j) + 5.0) text-anchor="start"
                            style=format!("fill:{};font-size:15px", if bad { WARN } else { INK })>{nm}</text>
                    </g>
                }
            })
            .collect_view();
        view! { {left} {right} }.into_any()
    };

    let diagram = move || {
        let rows = shown
            .get()
            .model
            .map(|m| m.a.len().max(m.b.len()))
            .unwrap_or(0)
            .max(1);
        let h = TOP + ROW * (rows as f64 - 1.0) + 40.0;
        view! {
            <svg viewBox=format!("0 0 {W} {h:.0}") width="100%" role="group" aria-label="Arrow diagram: A on the left, B on the right"
                data-testid="fn-diagram"
                style="max-width:520px;background:var(--panel);border:1px solid var(--line);border-radius:8px">
                <defs>
                    <marker id="fn-head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto">
                        <path d="M0,0 L10,5 L0,10 z" style="fill:var(--ink)" />
                    </marker>
                    <marker id="fn-head-bad" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto">
                        <path d="M0,0 L10,5 L0,10 z" style="fill:var(--warm)" />
                    </marker>
                </defs>
                <text x=format!("{X_LEFT:.0}") y="16" text-anchor="middle" style="fill:var(--muted);font-size:13px">"A"</text>
                <text x=format!("{X_RIGHT:.0}") y="16" text-anchor="middle" style="fill:var(--muted);font-size:13px">"B"</text>
                <g>{arrows_layer}</g>
                <g>{dots_layer}</g>
            </svg>
        }
    };

    let line = move |id: &'static str, pick: fn(&Model) -> (State, String)| {
        move || {
            let sh = shown.get();
            if sh.error.is_some() {
                return None;
            }
            sh.model.map(|m| {
                let (s, t) = pick(&m);
                view! { <p data-testid=id data-state=s.as_str()>{t}</p> }
            })
        }
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                {field_view("Domain A", "fn-a", INIT_A, Field::A, a_text, a_ref)}
                {field_view("Codomain B", "fn-b", INIT_B, Field::B, b_text, b_ref)}
                {field_view("Arrows", "fn-pairs", INIT_PAIRS, Field::Pairs, p_text, p_ref)}
            </div>
            <p class="lab-note">"Write arrows like 1->a, 2->b. Presets:"</p>
            <div class="controls" role="group" aria-label="Presets">
                {PRESETS.iter().map(|&(label, a, b, p)| view! {
                    <button type="button" data-testid=format!("fn-preset-{}", label.replace(' ', "-"))
                        on:click=move |_| apply(a, b, p)>{label}</button>
                }).collect_view()}
            </div>
            {move || shown.get().error.map(|(_, msg)| view! {
                <p class="lab-error" id="fn-error" data-testid="fn-error" role="alert">{msg}</p>
            })}
            <p class="lab-note" aria-live="polite" data-testid="fn-hint">
                {move || match selected.get() {
                    Some(i) => format!("Selected {}. Now choose an element of B.", shown.get().model.map(|m| name(&m.a, i)).unwrap_or_default()),
                    None => "Click an element of A, then an element of B, to add or remove that arrow.".to_string(),
                }}
            </p>
            {move || shown.get().error.is_some().then(|| view! {
                <p class="lab-note" data-testid="fn-stale">"Last valid input"</p>
            })}
            <div data-testid="fn-diagram-wrap" data-stale=move || shown.get().error.is_some().to_string()
                style=move || if shown.get().error.is_some() { "opacity:0.4" } else { "" }>
                {diagram}
            </div>
            <div class="lab-results">
                {line("fn-verdict", |m| m.fn_line.clone())}
                {move || shown.get().model.filter(|_| shown.get().error.is_none()).map(|m| m.fn_detail.iter().map(|d| view! { <p class="lab-note">{d.clone()}</p> }).collect_view())}
                {move || shown.get().model.filter(|_| shown.get().error.is_none()).and_then(|m| m.image_line).map(|t| view! { <p data-testid="fn-image">{t}</p> })}
                {line("inj-verdict", |m| m.inj_line.clone())}
                {line("surj-verdict", |m| m.surj_line.clone())}
                {line("bij-verdict", |m| m.bij_line.clone())}
                {line("inv-verdict", |m| m.inv_line.clone())}
            </div>
            <WhyPanel>
                <p data-testid="fn-why">{move || shown.get().model.filter(|_| shown.get().error.is_none()).map(|m| m.why).unwrap_or_default()}</p>
                <RichText text="Here $f(a) = b$ means an arrow from $a$ to $b$; $f$ is injective when no two inputs share an output, and surjective when every element of $B$ is an output." />
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(a: &str, b: &str, p: &str) -> Model {
        compute(a, b, p).expect("valid")
    }

    #[test]
    fn plan_texts() {
        let m = ok("1, 2, 3", "a, b", "1->a, 2->a, 3->b");
        assert_eq!(m.fn_line.1, "f is a function from A to B.");
        assert_eq!(m.inj_line.1, "Not injective: f(1) = f(2) = a but 1 ≠ 2.");
        assert_eq!(
            m.surj_line.1,
            "Surjective (onto): every element of B is hit."
        );
        assert_eq!(m.bij_line.1, "Not bijective.");
        assert_eq!(m.image_line.as_deref(), Some("Im f = {a, b}"));
        let m = ok("1, 2, 3", "a, b", "1->a, 2->b");
        assert_eq!(
            m.fn_line.1,
            "Not a function: 3 has no arrow (totality fails)."
        );
        assert_eq!(
            m.inj_line,
            (State::Na, "Not applicable: f is not a function.".into())
        );
        let m = ok("1, 2, 3", "a, b", "1->a, 1->b, 2->a, 3->b");
        assert_eq!(
            m.fn_line.1,
            "Not a function: 1 has two arrows, to a and to b (well-definedness fails)."
        );
        let m = ok("1, 2", "a, b, c", "1->a, 2->b");
        assert_eq!(m.inj_line.1, "Injective (1-1).");
        assert_eq!(m.surj_line.1, "Not surjective: c is not hit.");
        let m = ok("1, 2", "a, b", "1->b, 2->a");
        assert_eq!(m.bij_line.1, "Bijective.");
        let m = ok("", "a, b", "");
        assert_eq!(m.fn_line.1, "f is a function from A to B.");
        assert_eq!(m.inj_line.1, "Injective (1-1).");
        assert_eq!(m.image_line.as_deref(), Some("Im f = {}"));
    }

    #[test]
    fn inverse_lines() {
        let m = ok("1, 2, 3", "a, b", "1->a, 2->a, 3->b");
        assert_eq!(
            m.inv_line.1,
            "No inverse function: f(1) = f(2) = a, so reversing the arrows gives 1 and 2 for a."
        );
        let m = ok("1, 2", "a, b, c", "1->c, 2->a");
        assert!(m.inv_line.1.contains("f⁻¹ : Im f → A"));
        assert!(m.inv_line.1.contains("{(a, 2), (c, 1)}"));
        let m = ok("1, 2", "a, b", "1->b, 2->a");
        assert!(m.inv_line.1.contains("f⁻¹ : B → A"));
        let m = ok("", "a", "");
        assert!(m.inv_line.1.contains("f⁻¹ = {}"));
        let m = ok("0, -1, 1", "a, b", "-1->a, 0->b, 1->a");
        assert!(m
            .inv_line
            .1
            .starts_with("No inverse function: f(-1) = f(1) = a"));
    }

    #[test]
    fn both_failures_joined() {
        let m = ok("1, 2, 3", "a, b", "1->a, 1->b");
        assert_eq!(
            m.fn_line.1,
            "Not a function: 2 has no arrow (totality fails); 1 has two arrows, to a and to b (well-definedness fails)."
        );
    }

    #[test]
    fn errors_never_panic() {
        assert_eq!(
            compute("1, 2", "a, b", "1->z").err(),
            Some((Field::Pairs, "z is not in the codomain B.".to_string()))
        );
        for bad in [
            "", "abc", "->", "1->", "(1,", "((", "é", "1->a->b", "{", "}}",
        ] {
            let _ = compute(bad, bad, bad);
            let _ = compute("1, 2", "a, b", bad);
        }
        let big = "x".repeat(3000);
        assert!(compute(&big, "a", "").is_err());
        assert!(compute("1,2,3,4,5,6,7,8,9", "a", "").is_err());
    }

    #[test]
    fn toggling_rewrites_text() {
        let m = ok("1, 2", "a, b", "1->a");
        assert_eq!(toggled_text(&m, 1, 1), "1->a, 2->b");
        assert_eq!(toggled_text(&m, 0, 0), "");
    }
}
