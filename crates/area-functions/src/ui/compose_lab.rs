//! Lab `fn-compose` (Notes §5.2, Def 5.2.0.1, Props 5.2.0.5 and 5.2.0.6, pp. 111-112): two finite
//! functions `f: A -> B`, `g: B -> C`, their composite, a chase of one element, injective /
//! surjective facts for `f`, `g`, `g∘f`, and a search for examples with prescribed properties.
//! All mathematics is in `crate::engine`; this file only parses, formats and draws.

use dm_ui_kit::{Arrow, ArrowDiagram, ArrowNode, LabFrame, RichText, WhyPanel};
use leptos::html::{Input, Select};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::content::s5_2::{section, LAB_COMPOSE};
use crate::engine::compose::{chase, compose, facts, find_smallest, forbidden_by, Pattern, Want};
use crate::engine::finite_map::{
    check_function, parse_labels, parse_pairs, Classification, Field, FnTable, FnVerdict, Rel,
};

const INIT_A: &str = "1, 2";
const INIT_B: &str = "a, b, c";
const INIT_C: &str = "x, y";
const INIT_F: &str = "1->a, 2->b";
const INIT_G: &str = "a->x, b->y, c->y";

/// Which text field an error belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fld {
    A,
    B,
    Dg,
    C,
    F,
    G,
}

impl Fld {
    fn testid(self) -> &'static str {
        match self {
            Fld::A => "cmp-a",
            Fld::B => "cmp-b",
            Fld::Dg => "cmp-dg",
            Fld::C => "cmp-c",
            Fld::F => "cmp-f",
            Fld::G => "cmp-g",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Row {
    name: &'static str,
    inj: (bool, String),
    surj: (bool, String),
}

#[derive(Debug, Clone, PartialEq)]
struct Model {
    a: Vec<String>,
    b: Vec<String>,
    c: Vec<String>,
    f: FnTable,
    g: FnTable,
    gf: FnTable,
    rows: Vec<Row>,
    /// (hypothesis, conclusion) of Prop 5.2.0.5; Prop 5.2.0.6 lines.
    thm5: String,
    thm6: String,
}

/// What the page shows for one parsed input.
#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Ok(Box<Model>),
    /// `g∘f` undefined, or one of the maps is not a function: only this message is shown.
    Message(&'static str, String),
}

fn name(v: &[String], i: usize) -> String {
    v.get(i).cloned().unwrap_or_else(|| "?".to_string())
}

fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [x] => x.clone(),
        [init @ .., last] => format!("{} and {}", init.join(", "), last),
    }
}

fn set_text(v: &[String]) -> String {
    format!("{{{}}}", v.join(", "))
}

/// Error text for the field it came from (the engine words it for A, B and the arrows of f).
fn reword(f: Fld, msg: String) -> String {
    match f {
        Fld::Dg => msg
            .replace("the domain A", "the domain of g")
            .replace("the codomain B", "the domain of g"),
        Fld::C => msg
            .replace("the domain A", "C")
            .replace("the codomain B", "C"),
        Fld::G => msg
            .replace("in the domain A", "in the domain of g")
            .replace("in the codomain B", "in C"),
        _ => msg,
    }
}

fn labels(text: &str, which: Fld) -> Result<Vec<String>, (Fld, String)> {
    let field = match which {
        Fld::B | Fld::C => Field::B,
        _ => Field::A,
    };
    parse_labels(text, field).map_err(|e| (which, reword(which, e.message())))
}

/// The classification texts of one function `h` (named `nm`) with domain labels and codomain
/// labels; `cod_name` is how the codomain is called in the "onto" sentence.
fn row(
    nm: &'static str,
    shown: &str,
    cl: &Classification,
    dom: &[String],
    cod: &[String],
    cod_name: &str,
) -> Row {
    let inj = match cl.collision {
        None => (true, "Injective (1-1).".to_string()),
        Some((a1, a2, y)) => {
            let (x1, x2, yy) = (name(dom, a1), name(dom, a2), name(cod, y));
            (
                false,
                format!("Not injective: {shown}({x1}) = {shown}({x2}) = {yy} but {x1} ≠ {x2}."),
            )
        }
    };
    let surj = if cl.missed.is_empty() {
        (
            true,
            format!("Surjective (onto): every element of {cod_name} is hit."),
        )
    } else {
        let l: Vec<String> = cl.missed.iter().map(|&x| name(cod, x)).collect();
        let verb = if l.len() == 1 { "is" } else { "are" };
        (
            false,
            format!("Not surjective: {} {} not hit.", join_and(&l), verb),
        )
    };
    Row {
        name: nm,
        inj,
        surj,
    }
}

fn not_function(nm: &str, a: &[String], b: &[String], v: &FnVerdict) -> String {
    let mut clauses = Vec::new();
    if let FnVerdict::NotFunction {
        no_output,
        many_outputs,
    } = v
    {
        if let Some(&x) = no_output.first() {
            clauses.push(format!("{} has no arrow (totality fails)", name(a, x)));
        }
        if let Some((x, outs)) = many_outputs.first() {
            let tos: Vec<String> = outs.iter().map(|&o| format!("to {}", name(b, o))).collect();
            clauses.push(format!(
                "{} has several arrows, {} (well-definedness fails)",
                name(a, *x),
                join_and(&tos)
            ));
        }
    }
    format!("{nm} is not a function: {}.", clauses.join("; "))
}

fn same_set(x: &[String], y: &[String]) -> bool {
    x.len() == y.len() && x.iter().all(|t| y.contains(t))
}

const NOTHING: &str = " (the proposition says nothing when the hypothesis fails)";

fn theorem_lines(f: &Classification, g: &Classification, gf: &Classification) -> (String, String) {
    let (fs, gs, gfs) = (
        f.missed.is_empty(),
        g.missed.is_empty(),
        gf.missed.is_empty(),
    );
    let (fi, gfi) = (f.collision.is_none(), gf.collision.is_none());
    let hyp5 = fs && gs;
    let t5 = format!(
        "Proposition 5.2.0.5 (f and g onto gives g∘f onto): Hypothesis {} here (f is {}onto, g is {}onto); conclusion: g∘f is {}onto{}.",
        if hyp5 { "holds" } else { "does not hold" },
        if fs { "" } else { "not " },
        if gs { "" } else { "not " },
        if gfs { "" } else { "not " },
        if hyp5 { "" } else { NOTHING },
    );
    let t6 = format!(
        "From the proof of Proposition 5.2.0.6 and Exercise 5.2.1.6 (g∘f one-to-one gives f one-to-one; g∘f onto gives g onto): First hypothesis {} here, conclusion: f is {}one-to-one{}. Second hypothesis {} here, conclusion: g is {}onto{}.",
        if gfi { "holds" } else { "does not hold" },
        if fi { "" } else { "not " },
        if gfi { "" } else { NOTHING },
        if gfs { "holds" } else { "does not hold" },
        if gs { "" } else { "not " },
        if gfs { "" } else { NOTHING },
    );
    (t5, t6)
}

/// Pure input-to-outcome function. Never panics.
fn compute(
    a_t: &str,
    b_t: &str,
    dg_t: &str,
    c_t: &str,
    f_t: &str,
    g_t: &str,
) -> Result<Outcome, (Fld, String)> {
    let a = labels(a_t, Fld::A)?;
    let b = labels(b_t, Fld::B)?;
    let dg = labels(dg_t, Fld::Dg)?;
    let c = labels(c_t, Fld::C)?;
    let fp = parse_pairs(f_t, &a, &b).map_err(|e| (Fld::F, reword(Fld::F, e.message())))?;
    let gp = parse_pairs(g_t, &dg, &c).map_err(|e| (Fld::G, reword(Fld::G, e.message())))?;
    if !same_set(&b, &dg) {
        return Ok(Outcome::Message(
            "cmp-undefined",
            format!(
                "g∘f is undefined: the codomain of f is {} but the domain of g is {}.",
                set_text(&b),
                set_text(&dg)
            ),
        ));
    }
    // Re-index g's arrows from the order of "domain of g" to the order of B.
    let gp: Vec<(usize, usize)> = gp
        .iter()
        .filter_map(|&(i, j)| {
            let lab = dg.get(i)?;
            Some((b.iter().position(|t| t == lab)?, j))
        })
        .collect();
    let fv = check_function(&Rel {
        dom: a.len(),
        cod: b.len(),
        pairs: fp,
    })
    .map_err(|e| (Fld::F, reword(Fld::F, e.message())))?;
    let gv = check_function(&Rel {
        dom: b.len(),
        cod: c.len(),
        pairs: gp,
    })
    .map_err(|e| (Fld::G, reword(Fld::G, e.message())))?;
    let (f, g) = match (&fv, &gv) {
        (FnVerdict::Function(f), FnVerdict::Function(g)) => (f.clone(), g.clone()),
        (FnVerdict::NotFunction { .. }, _) => {
            return Ok(Outcome::Message(
                "cmp-notfn",
                not_function("f", &a, &b, &fv),
            ))
        }
        (_, FnVerdict::NotFunction { .. }) => {
            return Ok(Outcome::Message(
                "cmp-notfn",
                not_function("g", &b, &c, &gv),
            ))
        }
    };
    let Ok(gf) = compose(&f, &g) else {
        return Ok(Outcome::Message(
            "cmp-undefined",
            "g∘f is undefined.".to_string(),
        ));
    };
    let Ok(fx) = facts(&f, &g) else {
        return Ok(Outcome::Message(
            "cmp-undefined",
            "g∘f is undefined.".to_string(),
        ));
    };
    let rows = vec![
        row("f", "f", &fx.f, &a, &b, "B"),
        row("g", "g", &fx.g, &b, &c, "C"),
        row("g∘f", "(g∘f)", &fx.gf, &a, &c, "C"),
    ];
    let (thm5, thm6) = theorem_lines(&fx.f, &fx.g, &fx.gf);
    Ok(Outcome::Ok(Box::new(Model {
        a,
        b,
        c,
        f,
        g,
        gf,
        rows,
        thm5,
        thm6,
    })))
}

fn chase_line(m: &Model, i: usize) -> String {
    if m.a.is_empty() {
        return "A is empty, so there is no element to follow.".to_string();
    }
    match chase(&m.f, &m.g, i) {
        Some((bi, ci)) => {
            let (x, y, z) = (name(&m.a, i), name(&m.b, bi), name(&m.c, ci));
            format!("(g∘f)({x}) = g(f({x})) = g({y}) = {z}")
        }
        None => "Nothing to chase.".to_string(),
    }
}

fn want_of(s: &str) -> Want {
    match s {
        "yes" => Want::Yes,
        "no" => Want::No,
        _ => Want::Any,
    }
}

fn fn_text(f: &FnTable, dom: &[&str], cod: &[&str]) -> String {
    f.values()
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            format!(
                "{}->{}",
                dom.get(i).unwrap_or(&"?"),
                cod.get(v).unwrap_or(&"?")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Field texts `(A, B, domain of g, C, f, g)` for an example pair.
fn example_texts(f: &FnTable, g: &FnTable) -> [String; 6] {
    const NUM: [&str; 3] = ["1", "2", "3"];
    const MID: [&str; 3] = ["a", "b", "c"];
    const END: [&str; 3] = ["x", "y", "z"];
    let take = |s: &[&str], n: usize| s.iter().take(n).copied().collect::<Vec<_>>().join(", ");
    [
        take(&NUM, f.dom()),
        take(&MID, f.cod()),
        take(&MID, f.cod()),
        take(&END, g.cod()),
        fn_text(f, &NUM, &MID),
        fn_text(g, &MID, &END),
    ]
}

const ENDS: [&str; 6] = [
    "f injective (1-1)",
    "f surjective (onto)",
    "g injective (1-1)",
    "g surjective (onto)",
    "g∘f injective (1-1)",
    "g∘f surjective (onto)",
];
const WANT_IDS: [&str; 6] = ["f-inj", "f-surj", "g-inj", "g-surj", "gf-inj", "gf-surj"];

#[component]
pub fn ComposeLab() -> impl IntoView {
    let texts: [RwSignal<String>; 6] = [
        RwSignal::new(INIT_A.to_string()),
        RwSignal::new(INIT_B.to_string()),
        RwSignal::new(INIT_B.to_string()),
        RwSignal::new(INIT_C.to_string()),
        RwSignal::new(INIT_F.to_string()),
        RwSignal::new(INIT_G.to_string()),
    ];
    let refs: [NodeRef<Input>; 6] = std::array::from_fn(|_| NodeRef::new());
    let inits = [INIT_A, INIT_B, INIT_B, INIT_C, INIT_F, INIT_G];
    let flds = [Fld::A, Fld::B, Fld::Dg, Fld::C, Fld::F, Fld::G];
    let titles = [
        "Domain A",
        "Codomain B",
        "Domain of g",
        "Codomain C",
        "Arrows of f",
        "Arrows of g",
    ];
    let chase_i = RwSignal::new(0usize);
    let wants: [RwSignal<String>; 6] = std::array::from_fn(|_| RwSignal::new("any".to_string()));
    let find_msg = RwSignal::new(String::new());
    let chase_ref = NodeRef::<Select>::new();
    let _ = chase_ref;

    let shown = Memo::new(
        move |_: Option<&(Option<Outcome>, Option<(Fld, String)>)>| match compute(
            &texts[0].get(),
            &texts[1].get(),
            &texts[2].get(),
            &texts[3].get(),
            &texts[4].get(),
            &texts[5].get(),
        ) {
            Ok(o) => (Some(o), None),
            Err(e) => (None, Some(e)),
        },
    );
    let model = move || match shown.get().0 {
        Some(Outcome::Ok(m)) => Some(*m),
        _ => None,
    };
    let error_in = move |f: Fld| shown.get().1.is_some_and(|(g, _)| g == f);
    // Diagram columns only change when labels change, so keyboard focus survives other edits.
    let dots = Memo::new(move |_| model().map(|m| (m.a, m.b, m.c)));
    let eff_chase = move || {
        let n = dots.get().map(|d| d.0.len()).unwrap_or(0);
        chase_i.get().min(n.saturating_sub(1))
    };

    // B and "domain of g" stay equal until the user edits "domain of g" by hand.
    let set_field = move |k: usize, v: &str| {
        texts[k].set(v.to_string());
        if let Some(el) = refs[k].get() {
            el.set_value(v);
        }
    };
    let on_edit = move |k: usize, v: String| {
        if k == 1 && texts[2].get_untracked() == texts[1].get_untracked() {
            set_field(2, &v);
        }
        texts[k].set(v);
    };

    let find = move |_| {
        let p = Pattern {
            f_inj: want_of(&wants[0].get_untracked()),
            f_surj: want_of(&wants[1].get_untracked()),
            g_inj: want_of(&wants[2].get_untracked()),
            g_surj: want_of(&wants[3].get_untracked()),
            gf_inj: want_of(&wants[4].get_untracked()),
            gf_surj: want_of(&wants[5].get_untracked()),
        };
        if let Some(why) = forbidden_by(&p) {
            find_msg.set(format!("No example exists — this is impossible by {why}."));
            return;
        }
        match find_smallest(&p) {
            Some((f, g)) => {
                let t = example_texts(&f, &g);
                for (k, v) in t.iter().enumerate() {
                    set_field(k, v);
                }
                chase_i.set(0);
                find_msg.set(format!(
                    "Example filled in: |A| = {}, |B| = {}, |C| = {}.",
                    f.dom(),
                    f.cod(),
                    g.cod()
                ));
            }
            None => find_msg.set("None found with sets of size ≤ 3.".to_string()),
        }
    };

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_COMPOSE)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_COMPOSE,
            title: "Composition chaser",
            description: "",
        });

    let field_views = (0..6)
        .map(|k| {
            let (id, init, fld) = (flds[k].testid(), inits[k], flds[k]);
            view! {
                <label class="field"><span>{titles[k]}</span>
                    <input type="text" id=id data-testid=id value=init node_ref=refs[k]
                        aria-invalid=move || if error_in(fld) { "true" } else { "false" }
                        aria-describedby="cmp-error"
                        autocomplete="off" spellcheck="false"
                        on:input=move |ev| on_edit(k, event_target_value(&ev)) /></label>
            }
        })
        .collect_view();

    // Arrow classes: the chased path is highlighted.
    let f_arrows = move || {
        let Some(m) = model() else { return Vec::new() };
        let ci = eff_chase();
        let b_of = m.f.values().get(ci).copied();
        let mut out = Vec::new();
        for (i, &j) in m.f.values().iter().enumerate() {
            let hl = !m.a.is_empty() && i == ci;
            out.push(Arrow {
                from: (0, i),
                to: (1, j),
                class: if hl { "hl".into() } else { String::new() },
            });
        }
        for (j, &k) in m.g.values().iter().enumerate() {
            let hl = b_of == Some(j);
            out.push(Arrow {
                from: (1, j),
                to: (2, k),
                class: if hl { "hl".into() } else { String::new() },
            });
        }
        out
    };
    let f_nodes = move || {
        let Some(m) = model() else { return Vec::new() };
        if m.a.is_empty() {
            return Vec::new();
        }
        let ci = eff_chase();
        let mut out = vec![((0, ci), "hl".to_string())];
        if let Some((b, c)) = chase(&m.f, &m.g, ci) {
            out.push(((1, b), "hl".to_string()));
            out.push(((2, c), "hl".to_string()));
        }
        out
    };
    let gf_arrows = move || {
        let Some(m) = model() else { return Vec::new() };
        let ci = eff_chase();
        m.gf.values()
            .iter()
            .enumerate()
            .map(|(i, &k)| Arrow {
                from: (0, i),
                to: (1, k),
                class: if i == ci { "hl".into() } else { String::new() },
            })
            .collect()
    };
    let gf_nodes = move || {
        let Some(m) = model() else { return Vec::new() };
        if m.a.is_empty() {
            return Vec::new();
        }
        let ci = eff_chase();
        let mut out = vec![((0, ci), "hl".to_string())];
        if let Some(&k) = m.gf.values().get(ci) {
            out.push(((1, k), "hl".to_string()));
        }
        out
    };
    let nodes_of = |v: &[String], pre: &str| -> Vec<ArrowNode> {
        v.iter()
            .map(|s| ArrowNode {
                label_tex: s.clone(),
                aria: format!("{pre} {s}"),
            })
            .collect()
    };

    let diagrams = move || {
        dots.get().map(|(a, b, c)| {
            let cols = vec![nodes_of(&a, "Element of A:"), nodes_of(&b, "Element of B:"), nodes_of(&c, "Element of C:")];
            let cols2 = vec![nodes_of(&a, "Element of A:"), nodes_of(&c, "Element of C:")];
            view! {
                <div class="lab-diagrams">
                    <ArrowDiagram columns=cols headings=vec!["A".to_string(), "B".to_string(), "C".to_string()]
                        arrows=Signal::derive(f_arrows) node_class=Signal::derive(f_nodes)
                        testid="cmp-diagram" label="Arrow diagram of f from A to B and g from B to C" />
                    <ArrowDiagram columns=cols2 headings=vec!["A".to_string(), "C".to_string()]
                        arrows=Signal::derive(gf_arrows) node_class=Signal::derive(gf_nodes)
                        testid="cmp-gf-diagram" label="Arrow diagram of g after f, from A to C" />
                </div>
            }
        })
    };

    let chase_select = move || {
        dots.get().map(|(a, _, _)| {
            let n_a = a.len();
            view! {
                <label class="field"><span>"Chase the element"</span>
                    <select data-testid="cmp-chase" id="cmp-chase"
                        on:change=move |ev| chase_i.set(event_target_value(&ev).parse().unwrap_or(0))
                        on:input=move |ev| chase_i.set(event_target_value(&ev).parse().unwrap_or(0))
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            // Arrow keys move the choice directly (some platforms open a popup instead).
                            let n = n_a;
                            let cur = eff_chase();
                            let next = match ev.key().as_str() {
                                "ArrowDown" | "ArrowRight" => (cur + 1).min(n.saturating_sub(1)),
                                "ArrowUp" | "ArrowLeft" => cur.saturating_sub(1),
                                "Home" => 0,
                                "End" => n.saturating_sub(1),
                                _ => return,
                            };
                            ev.prevent_default();
                            chase_i.set(next);
                            if let Some(el) = ev.target().and_then(|t| t.dyn_into::<leptos::web_sys::HtmlSelectElement>().ok()) {
                                el.set_selected_index(next as i32);
                            }
                        }>
                        {a.iter().enumerate().map(|(i, s)| {
                            let s = s.clone();
                            view! { <option value=i.to_string() selected=move || eff_chase() == i>{s}</option> }
                        }).collect_view()}
                    </select></label>
            }
        })
    };

    // While an input error is shown, results of the last good input would describe fields
    // that no longer hold that text, so they are hidden.
    let results = move || match shown.get().0.filter(|_| shown.get().1.is_none()) {
        None => ().into_any(),
        Some(Outcome::Message(id, t)) => {
            view! { <p class="lab-note" data-testid=id role="status">{t}</p> }.into_any()
        }
        Some(Outcome::Ok(m)) => {
            let m = *m;
            let line = move || {
                model()
                    .map(|m| chase_line(&m, eff_chase()))
                    .unwrap_or_default()
            };
            let rows = m.rows.iter().map(|r| {
                let (id, nm) = match r.name { "f" => ("f", "f"), "g" => ("g", "g"), _ => ("gf", "g∘f") };
                view! {
                    <tr data-testid=format!("cmp-row-{id}")>
                        <th scope="row">{nm}</th>
                        <td data-testid=format!("cmp-{id}-inj") data-state=if r.inj.0 { "yes" } else { "no" }>{r.inj.1.clone()}</td>
                        <td data-testid=format!("cmp-{id}-surj") data-state=if r.surj.0 { "yes" } else { "no" }>{r.surj.1.clone()}</td>
                    </tr>
                }
            }).collect_view();
            view! {
                <p data-testid="cmp-chase-line" aria-live="polite">{line}</p>
                <table class="lab-facts" data-testid="cmp-facts">
                    <thead><tr><th scope="col">"Map"</th><th scope="col">"Injective"</th><th scope="col">"Surjective"</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
                <div data-testid="cmp-theorems">
                    <p data-testid="cmp-thm-5">{m.thm5.clone()}</p>
                    <p data-testid="cmp-thm-6">{m.thm6.clone()}</p>
                </div>
            }.into_any()
        }
    };

    let want_views = (0..6)
        .map(|k| {
            let sig = wants[k];
            let id = format!("cmp-want-{}", WANT_IDS[k]);
            view! {
                <label class="field"><span>{ENDS[k]}</span>
                    <select data-testid=id
                        on:change=move |ev| sig.set(event_target_value(&ev))>
                        <option value="any" selected=move || sig.get() == "any">"any"</option>
                        <option value="yes" selected=move || sig.get() == "yes">"yes"</option>
                        <option value="no" selected=move || sig.get() == "no">"no"</option>
                    </select></label>
            }
        })
        .collect_view();

    view! {
        <LabFrame info=info>
            <div class="controls">{field_views}</div>
            <p class="lab-note">"Write arrows like 1->a, 2->b. Arrows of g are read against \"Domain of g\" and C."</p>
            {move || shown.get().1.map(|(_, msg)| view! {
                <p class="lab-error" id="cmp-error" data-testid="cmp-error" role="alert">{msg}</p>
            })}
            <div class="controls">{chase_select}</div>
            {diagrams}
            <div class="lab-results">{results}</div>
            <h3>"Find an example"</h3>
            <p class="lab-note">"Choose which properties the maps must (or must not) have; the smallest example with sets of size at most 3 is filled in."</p>
            <div class="controls" role="group" aria-label="Find an example">
                {want_views}
                <button type="button" data-testid="cmp-find" on:click=find>"Find an example"</button>
            </div>
            <p aria-live="polite" data-testid="cmp-find-msg">{move || find_msg.get()}</p>
            <WhyPanel>
                <RichText text="The composite $g\\circ f$ sends $a$ to $g(f(a))$, so it needs the codomain of $f$ to be the domain of $g$." />
            </WhyPanel>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(a: &str, b: &str, dg: &str, c: &str, f: &str, g: &str) -> Model {
        match compute(a, b, dg, c, f, g).expect("valid") {
            Outcome::Ok(m) => *m,
            o => panic!("not ok: {o:?}"),
        }
    }

    #[test]
    fn negative_integer_names_are_allowed() {
        let m = ok(
            "-1, 0, 1",
            "a, b, c",
            "a, b, c",
            "x, y",
            "-1->a, 0->b, 1->c",
            "a->x, b->y, c->x",
        );
        assert_eq!(m.a, vec!["-1", "0", "1"]);
        assert!(m.thm5.starts_with("Proposition 5.2.0.5"));
        assert!(m.thm6.starts_with("From the proof of Proposition 5.2.0.6"));
    }

    #[test]
    fn plan_example() {
        let m = ok(
            "1, 2",
            "a, b, c",
            "a, b, c",
            "x, y",
            "1->a, 2->b",
            "a->x, b->y, c->y",
        );
        assert_eq!(chase_line(&m, 0), "(g∘f)(1) = g(f(1)) = g(a) = x");
        assert_eq!(m.rows[2].inj.1, "Injective (1-1).");
        assert_eq!(
            m.rows[2].surj.1,
            "Surjective (onto): every element of C is hit."
        );
        assert_eq!(m.rows[0].surj.1, "Not surjective: c is not hit.");
        assert_eq!(m.rows[1].inj.1, "Not injective: g(b) = g(c) = y but b ≠ c.");
    }

    #[test]
    fn reordered_domain_of_g() {
        let m = ok("1", "a, b", "b, a", "x, y", "1->a", "a->x, b->y");
        assert_eq!(chase_line(&m, 0), "(g∘f)(1) = g(f(1)) = g(a) = x");
    }

    #[test]
    fn undefined_and_junk() {
        let o = compute(
            "1, 2",
            "a, b, c",
            "a, b",
            "x, y",
            "1->a, 2->b",
            "a->x, b->y",
        )
        .expect("parses");
        assert_eq!(
            o,
            Outcome::Message(
                "cmp-undefined",
                "g∘f is undefined: the codomain of f is {a, b, c} but the domain of g is {a, b}."
                    .to_string()
            )
        );
        for bad in ["", "->", "(1,", "é", "{", "1->a->b"] {
            let _ = compute(bad, bad, bad, bad, bad, bad);
            let _ = compute("1", "a", "a", "x", bad, bad);
        }
        assert!(compute("1", "a", "a", "x", "1->a", "a->q").is_err());
    }

    #[test]
    fn edge_inputs_never_panic_and_say_something_sensible() {
        // everything empty: a function from the empty set, composite is empty
        let m = ok("", "", "", "", "", "");
        assert_eq!(
            chase_line(&m, 0),
            "A is empty, so there is no element to follow."
        );
        assert_eq!(
            chase_line(&m, 5),
            "A is empty, so there is no element to follow."
        );
        // empty A with non-empty B and C
        let m = ok("", "a", "a", "x", "", "a->x");
        assert!(m.rows[0].surj.1.starts_with("Not surjective"));
        // non-empty A into empty B is not a function
        assert!(matches!(
            compute("1", "", "", "x", "", ""),
            Ok(Outcome::Message("cmp-notfn", _)) | Err(_)
        ));
        // same size, different labels: undefined
        assert!(matches!(
            compute("1", "a, b", "a, c", "x", "1->a", "a->x, c->x"),
            Ok(Outcome::Message("cmp-undefined", _))
        ));
        // duplicates and unicode are errors, not panics
        assert!(compute("1, 1", "a", "a", "x", "", "").is_err());
        assert!(compute("1", "a, a", "a", "x", "", "").is_err());
        assert!(compute("1", "α", "α", "x", "1->α", "α->x").is_err());
        // eight elements everywhere; nine is an error
        let eight = "1, 2, 3, 4, 5, 6, 7, 8";
        let eb = "a, b, c, d, e, f, g, h";
        let f8 = "1->a, 2->b, 3->c, 4->d, 5->e, 6->f, 7->g, 8->h";
        let g8 = "a->1, b->2, c->3, d->4, e->5, f->6, g->7, h->8";
        let _ = g8;
        let m = ok(
            eight,
            eb,
            eb,
            eight.replace(',', ",").as_str(),
            f8,
            "a->1, b->2, c->3, d->4, e->5, f->6, g->7, h->8",
        );
        assert_eq!(m.rows[2].inj.1, "Injective (1-1).");
        assert_eq!(chase_line(&m, 7), "(g∘f)(8) = g(f(8)) = g(h) = 8");
        assert!(compute("1, 2, 3, 4, 5, 6, 7, 8, 9", "a", "a", "x", "", "").is_err());
        // long junk
        let long = "x".repeat(5000);
        assert!(compute(&long, "a", "a", "x", "", "").is_err());
        assert!(compute("1", "a", "a", "x", &long, "").is_err());
    }

    #[test]
    fn find_texts_parse_back() {
        let p = Pattern {
            f_inj: Want::Any,
            f_surj: Want::No,
            g_inj: Want::Any,
            g_surj: Want::Any,
            gf_inj: Want::Yes,
            gf_surj: Want::Yes,
        };
        let (f, g) = find_smallest(&p).expect("exists");
        let [a, b, dg, c, ft, gt] = example_texts(&f, &g);
        let m = ok(&a, &b, &dg, &c, &ft, &gt);
        assert!(m.rows[0].surj.1.starts_with("Not surjective"));
    }
}
