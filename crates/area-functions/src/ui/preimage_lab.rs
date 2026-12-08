//! Lab `fn-preimage` (Notes §5.2, pre-image p. 113, Prop 5.2.0.13): choose `S ⊆ A` and `T ⊆ B`
//! for a finite function `f`, see `f(S)` and `f⁻¹(T)` highlighted, and find a case where the
//! image of an intersection is smaller than the intersection of the images.
//! All mathematics is in `crate::engine`; this file only parses, formats and draws.

use dm_ui_kit::{Arrow, ArrowDiagram, ArrowNode, LabFrame, RichText, WhyPanel};
use leptos::prelude::*;

use crate::content::s5_2::{section, LAB_PREIMAGE};
use crate::engine::finite_map::{
    check_function, parse_labels, parse_pairs, Field, FnTable, FnVerdict, Rel,
};
use crate::engine::preimage::{image_of, preimage, strict_image_intersection};

const INIT_A: &str = "1, 2, 3";
const INIT_B: &str = "a, b, c";
const INIT_F: &str = "1->a, 2->a, 3->b";

#[derive(Debug, Clone, PartialEq)]
struct Model {
    a: Vec<String>,
    b: Vec<String>,
    f: FnTable,
    /// Shown instead of results when `f` is not a function.
    note: Option<String>,
}

fn name(v: &[String], i: usize) -> String {
    v.get(i).cloned().unwrap_or_else(|| "?".to_string())
}

/// `{x, y}` for the elements of `v` selected by `mask`; `∅` when none.
fn set_text(v: &[String], mask: u16) -> String {
    let items: Vec<String> = (0..v.len().min(16))
        .filter(|&i| (mask >> i) & 1 == 1)
        .map(|i| name(v, i))
        .collect();
    if items.is_empty() {
        "∅".to_string()
    } else {
        format!("{{{}}}", items.join(", "))
    }
}

fn clip(mask: u16, n: usize) -> u16 {
    if n >= 16 {
        mask
    } else {
        mask & ((1u16 << n) - 1)
    }
}

/// Parse the three fields. Never panics.
fn compute(a_t: &str, b_t: &str, f_t: &str) -> Result<Model, (Field, String)> {
    let a = parse_labels(a_t, Field::A).map_err(|e| (Field::A, e.message()))?;
    let b = parse_labels(b_t, Field::B).map_err(|e| (Field::B, e.message()))?;
    let pairs = parse_pairs(f_t, &a, &b).map_err(|e| (Field::Pairs, e.message()))?;
    let v = check_function(&Rel {
        dom: a.len(),
        cod: b.len(),
        pairs,
    })
    .map_err(|e| (Field::Pairs, e.message()))?;
    match v {
        FnVerdict::Function(f) => Ok(Model {
            a,
            b,
            f,
            note: None,
        }),
        other => {
            let msg = match other {
                FnVerdict::NotFunction {
                    no_output,
                    many_outputs,
                } => {
                    if let Some(&x) = no_output.first() {
                        format!("f is not a function: {} has no arrow.", name(&a, x))
                    } else if let Some((x, _)) = many_outputs.first() {
                        format!("f is not a function: {} has several arrows.", name(&a, *x))
                    } else {
                        "f is not a function.".to_string()
                    }
                }
                _ => "f is not a function.".to_string(),
            };
            // A placeholder table keeps the diagram's labels; results are hidden.
            let f = FnTable::new(b.len(), vec![0; a.len()])
                .or_else(|| FnTable::new(1, vec![0; a.len()]))
                .unwrap_or_else(|| FnTable::new(0, vec![]).expect("empty table"));
            Ok(Model {
                a,
                b,
                f,
                note: Some(msg),
            })
        }
    }
}

/// Text of the "smaller image of an intersection" search.
fn find_text(m: &Model) -> String {
    if m.note.is_some() {
        return "Fix f first: it must be a function.".to_string();
    }
    match strict_image_intersection(&m.f) {
        Some((u1, u2, bb)) => {
            let (s1, s2) = (set_text(&m.a, u1), set_text(&m.a, u2));
            format!(
                "f({s1} ∩ {s2}) = ∅ but f({s1}) ∩ f({s2}) = {}",
                set_text(&m.b, 1u16 << bb.min(15))
            )
        }
        None => "f is injective, so no such case exists: f(U ∩ V) = f(U) ∩ f(V) for all U, V ⊆ A (only an injective f guarantees this).".to_string(),
    }
}

#[component]
pub fn PreimageLab() -> impl IntoView {
    let a_text = RwSignal::new(String::from(INIT_A));
    let b_text = RwSignal::new(String::from(INIT_B));
    let f_text = RwSignal::new(String::from(INIT_F));
    let s_mask = RwSignal::new(0b001u16);
    let t_mask = RwSignal::new(0b001u16);
    let find_msg = RwSignal::new(String::new());

    let shown = Memo::new(
        move |prev: Option<&(Option<Model>, Option<(Field, String)>)>| match compute(
            &a_text.get(),
            &b_text.get(),
            &f_text.get(),
        ) {
            Ok(m) => (Some(m), None),
            Err(e) => (prev.and_then(|p| p.0.clone()), Some(e)),
        },
    );
    let model = move || shown.get().0;
    let error_in = move |f: Field| shown.get().1.is_some_and(|(g, _)| g == f);
    let dots = Memo::new(move |_| model().map(|m| (m.a, m.b)));

    let info = section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_PREIMAGE)
        .unwrap_or(dm_kit::LabInfo {
            id: LAB_PREIMAGE,
            title: "Images and pre-images of sets",
            description: "",
        });

    let field = move |label: &'static str,
                      id: &'static str,
                      init: &'static str,
                      f: Field,
                      sig: RwSignal<String>| {
        view! {
            <label class="field"><span>{label}</span>
                <input type="text" id=id data-testid=id value=init
                    aria-invalid=move || if error_in(f) { "true" } else { "false" }
                    aria-describedby="pre-error"
                    autocomplete="off" spellcheck="false"
                    on:input=move |ev| sig.set(event_target_value(&ev)) /></label>
        }
    };

    let ok_model = move || model().filter(|m| m.note.is_none() && shown.get().1.is_none());

    let arrows = move || {
        let Some(m) = model() else { return Vec::new() };
        if m.note.is_some() {
            return Vec::new();
        }
        let (s, t) = (clip(s_mask.get(), m.a.len()), clip(t_mask.get(), m.b.len()));
        m.f.values()
            .iter()
            .enumerate()
            .map(|(i, &j)| {
                let mut cls = Vec::new();
                if (s >> i) & 1 == 1 {
                    cls.push("hl");
                }
                if (t >> j.min(15)) & 1 == 1 {
                    cls.push("ok");
                }
                Arrow {
                    from: (0, i),
                    to: (1, j),
                    class: cls.join(" "),
                }
            })
            .collect()
    };
    let node_cls = move || {
        let Some(m) = model() else { return Vec::new() };
        if m.note.is_some() {
            return Vec::new();
        }
        let (s, t) = (clip(s_mask.get(), m.a.len()), clip(t_mask.get(), m.b.len()));
        let (img, pre) = (image_of(&m.f, s), preimage(&m.f, t));
        let mut out = Vec::new();
        for i in 0..m.a.len().min(16) {
            if (s >> i) & 1 == 1 {
                out.push(((0, i), "hl".to_string()));
            }
            if (pre >> i) & 1 == 1 {
                out.push(((0, i), "ok".to_string()));
            }
        }
        for j in 0..m.b.len().min(16) {
            if (img >> j) & 1 == 1 {
                out.push(((1, j), "hl".to_string()));
            }
            if (t >> j) & 1 == 1 {
                out.push(((1, j), "ok".to_string()));
            }
        }
        out
    };

    let diagram = move || {
        dots.get().map(|(a, b)| {
            let nodes = |v: &[String], pre: &str| -> Vec<ArrowNode> {
                v.iter()
                    .map(|s| ArrowNode {
                        label_tex: s.clone(),
                        aria: format!("{pre} {s}"),
                    })
                    .collect()
            };
            let cols = vec![nodes(&a, "Element of A:"), nodes(&b, "Element of B:")];
            view! {
                <ArrowDiagram columns=cols headings=vec!["A".to_string(), "B".to_string()]
                    arrows=Signal::derive(arrows) node_class=Signal::derive(node_cls)
                    testid="pre-diagram" label="Arrow diagram of f from A to B; chosen S and its image, chosen T and its pre-image highlighted" />
            }
        })
    };

    let boxes = move |which: char| {
        move || {
            dots.get().map(|(a, b)| {
                let (items, sig, pre) = if which == 's' {
                    (a, s_mask, "pre-s")
                } else {
                    (b, t_mask, "pre-t")
                };
                items
                    .into_iter()
                    .enumerate()
                    .take(16)
                    .map(|(i, nm)| {
                        view! {
                            <label class="check"><input type="checkbox"
                                data-testid=format!("{pre}-{i}")
                                prop:checked=move || (sig.get() >> i) & 1 == 1
                                on:change=move |ev| {
                                    let on = event_target_checked(&ev);
                                    sig.update(|m| if on { *m |= 1 << i } else { *m &= !(1u16 << i) });
                                } />
                                <span>{nm}</span></label>
                        }
                    })
                    .collect_view()
            })
        }
    };

    let results = move || {
        let m = ok_model()?;
        let (s, t) = (clip(s_mask.get(), m.a.len()), clip(t_mask.get(), m.b.len()));
        let img = text_img(&m, s);
        let pre = format!(
            "f⁻¹({}) = {}",
            set_text(&m.b, t),
            set_text(&m.a, preimage(&m.f, t))
        );
        Some(view! {
            <p data-testid="pre-image-line">{img}</p>
            <p data-testid="pre-preimage-line">{pre}</p>
        })
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                {field("Domain A", "pre-a", INIT_A, Field::A, a_text)}
                {field("Codomain B", "pre-b", INIT_B, Field::B, b_text)}
                {field("Arrows of f", "pre-f", INIT_F, Field::Pairs, f_text)}
            </div>
            <p class="lab-note">"Write arrows like 1->a, 2->b. Tick the elements of S (in A) and of T (in B)."</p>
            {move || shown.get().1.map(|(_, msg)| view! {
                <p class="lab-error" id="pre-error" data-testid="pre-error" role="alert">{msg}</p>
            })}
            {move || model().and_then(|m| m.note).map(|n| view! { <p class="lab-note" data-testid="pre-notfn" role="status">{n}</p> })}
            <div class="controls" role="group" aria-label="Choose S, a subset of A"><span>"S ⊆ A:"</span>{boxes('s')}</div>
            <div class="controls" role="group" aria-label="Choose T, a subset of B"><span>"T ⊆ B:"</span>{boxes('t')}</div>
            {diagram}
            <div class="lab-results">{results}</div>
            <div class="controls">
                <button type="button" data-testid="pre-find"
                    on:click=move |_| find_msg.set(model().map(|m| find_text(&m)).unwrap_or_default())>
                    "Find a case where the image of an intersection is smaller"</button>
            </div>
            <p aria-live="polite" data-testid="pre-find-msg">{move || find_msg.get()}</p>
            <WhyPanel>
                <RichText text="The pre-image $f^{-1}(T)=\\{x\\in A : f(x)\\in T\\}$ collects every input that lands in $T$. The image $f(S)=\\{f(s): s\\in S\\}$ is our definition (the notes use it, e.g. Ex 5.2.0.12, p. 113). Pre-images commute with unions (Notes §5.2, Prop 5.2.0.13, p. 113) and with intersections (our addition); images only satisfy $f(U\\cap V)\\subseteq f(U)\\cap f(V)$ (our addition)." />
            </WhyPanel>
        </LabFrame>
    }
}

fn text_img(m: &Model, s: u16) -> String {
    format!(
        "f({}) = {}",
        set_text(&m.a, s),
        set_text(&m.b, image_of(&m.f, s))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_map_case() {
        let m = compute("1, 2", "a, b", "1->a, 2->a").expect("valid");
        assert_eq!(find_text(&m), "f({1} ∩ {2}) = ∅ but f({1}) ∩ f({2}) = {a}");
        assert_eq!(text_img(&m, 0b11), "f({1, 2}) = {a}");
        assert_eq!(text_img(&m, 0), "f(∅) = ∅");
    }

    #[test]
    fn injective_and_bad_inputs_never_panic() {
        let m = compute("1, 2", "a, b", "1->a, 2->b").expect("valid");
        assert!(find_text(&m).contains("injective"));
        let m = compute("1, 2", "a", "1->a").expect("parses");
        assert!(m.note.is_some());
        assert!(find_text(&m).starts_with("Fix f"));
        let m = compute("", "", "").expect("empty");
        assert!(find_text(&m).contains("injective"));
        for bad in ["", "->", "((", "é", "1->a->b", "{"] {
            let _ = compute(bad, bad, bad);
            let _ = compute("1, 2", "a, b", bad);
        }
        assert!(compute(&"x".repeat(3000), "a", "").is_err());
    }
}
