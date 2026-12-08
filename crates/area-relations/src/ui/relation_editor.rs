//! Relation editor lab (Notes §3.1, Definition 3.1.0.5, p. 65; Remark 3.1.0.2, p. 64).
//!
//! Test ids (prefix `relation-editor`): `-size`, `-size-dec`, `-size-inc`, `-grid`,
//! `-cell-<a>-<b>`, `-pairs` (text field), `-pairs-error`, `-preset-empty|full|identity|cycle`,
//! `-convention`, `-why`, `-classes` (`data-verdict`, `data-property`,
//! `data-witness`, `data-count`), `-class-<rep>` (`data-members`); verdict rows `verdict-reflexive|symmetric|transitive|antisymmetric|
//! partial-order` carrying `data-verdict` (`yes|vacuous|no`) and `data-witness` (1-based).

use dm_ui_kit::{LabFrame, RelationDigraph, WhyPanel};
use leptos::prelude::*;

use super::grid::RelationGrid;
use crate::content::s3_1::LAB_RELATION_EDITOR;
use crate::engine::report::{
    classes_view, pairs_text, relation_from_text, report, resized, three_cycle, ClassesView,
};
use crate::engine::{
    added_pairs, equivalence_closure, reflexive_closure, symmetric_closure, transitive_closure,
    Relation,
};

const P: &str = "relation-editor";
const MIN_N: usize = 1;
const MAX_LAB_N: usize = 6;

/// The four "repair" closures (extra, not in the notes, C5): id, button text, result.
const REPAIRS: [(&str, &str); 4] = [
    ("reflexive", "Reflexive closure"),
    ("symmetric", "Symmetric closure"),
    ("transitive", "Transitive closure"),
    ("equivalence", "Equivalence closure"),
];

fn repair(kind: &str, r: &Relation) -> Relation {
    match kind {
        "reflexive" => reflexive_closure(r),
        "symmetric" => symmetric_closure(r),
        "transitive" => transitive_closure(r),
        _ => equivalence_closure(r),
    }
}

fn pair_list(pairs: &[(usize, usize)]) -> String {
    pairs
        .iter()
        .map(|&(a, b)| format!("({},{})", a + 1, b + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

#[component]
pub fn RelationEditor() -> impl IntoView {
    let init = Relation::from_pairs(3, &[]).unwrap_or_else(|_| Relation::identity(1).unwrap());
    let rel = RwSignal::new(init);
    let error = RwSignal::new(None::<String>);
    let pairs_ref = NodeRef::<leptos::html::Input>::new();

    // Writes the grid's pairs into the text field (not called while the user types there).
    let sync_text = move |r: &Relation| {
        if let Some(el) = pairs_ref.get_untracked() {
            el.set_value(&pairs_text(r));
        }
    };
    let apply = move |r: Relation| {
        sync_text(&r);
        error.set(None);
        rel.set(r);
    };

    let n = Memo::new(move |_| rel.with(|r| r.n()));
    let on_toggle = Callback::new(move |(a, b): (usize, usize)| {
        let mut r = rel.get_untracked();
        r.toggle(a, b);
        apply(r);
    });
    let resize = move |delta: isize| {
        let cur = rel.with_untracked(|r| r.n());
        let new = (cur as isize + delta).clamp(MIN_N as isize, MAX_LAB_N as isize) as usize;
        if new != cur {
            apply(rel.with_untracked(|r| resized(r, new)));
        }
    };
    let preset = move |which: &'static str| {
        let cur = rel.with_untracked(|r| r.n());
        let made = match which {
            "empty" => Relation::empty(cur),
            "full" => Relation::full(cur),
            "identity" => Relation::identity(cur),
            _ => three_cycle(cur),
        };
        if let Ok(r) = made {
            apply(r);
        }
    };
    // Typing: parse; keep the grid on failure; never rewrite the field the user is typing in.
    let on_text = move |ev: leptos::ev::Event| {
        let text = event_target_value(&ev);
        let size = rel.with_untracked(|r| r.n());
        match relation_from_text(size, &text) {
            Ok(r) => {
                error.set(None);
                rel.set(r);
            }
            Err(msg) => error.set(Some(msg)),
        }
    };

    // Digraph view: click a node, then a node, to toggle that arrow (a loop if the same node twice).
    let picked = RwSignal::new(None::<usize>);
    let edges = Memo::new(move |_| rel.with(|r| r.pairs()));
    let on_node = Callback::new(move |j: usize| match picked.get_untracked() {
        None => picked.set(Some(j)),
        Some(i) => {
            picked.set(None);
            on_toggle.run((i, j));
        }
    });
    // A pick belongs to one size: when n changes (stepper, 3-cycle preset) it is forgotten, so a
    // stale node number can never swallow the next click.
    Effect::new(move |_| {
        let _ = n.get();
        picked.set(None);
    });
    let node_class = Memo::new(move |_| {
        picked
            .get()
            .map(|i| vec![(i, "hl".to_string())])
            .unwrap_or_default()
    });
    let hint = move || {
        match picked.get() {
        None => "Click a node (or focus it and press Enter), then a second node, to switch the arrow from the first to the second. Pick the same node twice for a loop. Arrow keys move between nodes.".to_string(),
        Some(i) => format!("From {} chosen: now pick the target node (the same node again makes a loop).", i + 1),
    }
    };

    // Repair it: closures of the current relation (extra, not in the notes).
    let kind = RwSignal::new("reflexive");
    let fixed = Memo::new(move |_| rel.with(|r| repair(kind.get(), r)));
    let added = Memo::new(move |_| rel.with(|r| added_pairs(r, &fixed.get())));
    let fixed_edges = Memo::new(move |_| fixed.with(|r| r.pairs()));
    let fixed_class = Memo::new(move |_| {
        added
            .get()
            .into_iter()
            .map(|e| (e, "hl".to_string()))
            .collect::<Vec<_>>()
    });
    let kind_buttons = REPAIRS
        .iter()
        .map(|&(id, text)| {
            view! {
                <button type="button" data-testid=format!("{P}-repair-{id}")
                    aria-pressed=move || (kind.get() == id).to_string()
                    style=move || if kind.get() == id { "font-weight:700;background:#2f6f5e;border-color:#2f6f5e;color:#fff" } else { "" }
                    on:click=move |_| kind.set(id)>{text}</button>
                " "
            }
        })
        .collect_view();

    let rows = Memo::new(move |_| rel.with(report));

    let classes_panel = move || {
        match rel.with(classes_view) {
        ClassesView::Classes(rows) => {
            let count = rows.len();
            let items = rows
                .into_iter()
                .map(|c| {
                    let members = c
                        .members
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    view! {
                        <li data-testid=format!("{P}-class-{}", c.rep) data-rep=c.rep.to_string()
                            data-members=members style="padding:3px 0">{c.text}</li>
                    }
                })
                .collect_view();
            view! {
                <div data-testid="relation-editor-classes" data-verdict="yes" data-count=count.to_string()>
                    <p class="lab-note">
                        "R is an equivalence relation (reflexive, symmetric and transitive), so every element lies in exactly one class (Notes §3.3, Proposition 3.3.0.3, p. 76). The class of x is [x] = {y : y R x}, with the element on the left."
                    </p>
                    <ul style="list-style:none;padding:0;margin:0">{items}</ul>
                </div>
            }
            .into_any()
        }
        ClassesView::NotEquivalence { property, witness, sentence } => view! {
            <div data-testid="relation-editor-classes" data-verdict="no"
                data-property=property data-witness=witness>
                <p>
                    {format!("R is not an equivalence relation, so there are no classes to list. The first property that fails is {property}. ")}
                    <span data-testid="relation-editor-classes-why">{sentence}</span>
                </p>
            </div>
        }
        .into_any(),
    }
    };

    let info = crate::content::s3_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_RELATION_EDITOR)
        .expect("relation editor lab is registered");

    let verdicts = move || {
        rows.get()
            .into_iter()
            .map(|row| {
                view! {
                    <li
                        data-testid=format!("verdict-{}", row.id)
                        data-verdict=row.verdict
                        data-witness=row.witness.clone()
                        style="padding:6px 0;border-bottom:1px solid var(--line)"
                    >
                        <strong>{row.name}": "</strong>
                        <span data-testid=format!("verdict-{}-answer", row.id)>{row.answer}</span>
                        " — "
                        <span style="color:var(--muted)">{row.sentence.clone()}</span>
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <LabFrame info=info>
            <p class="lab-note" data-testid="relation-editor-convention">
                "Rows are the first coordinate: the cell in row a and column b is on exactly when aRb, that is, when the pair (a,b) is in R."
            </p>
            <div class="controls">
                <div class="field">
                    <span>"Size n (elements 1 to n)"</span>
                    <div>
                        <button type="button" data-testid="relation-editor-size-dec" aria-label="Decrease size"
                            disabled=move || (n.get() <= MIN_N) on:click=move |_| resize(-1)>"−"</button>
                        " "
                        <strong data-testid="relation-editor-size" aria-live="polite">{move || n.get()}</strong>
                        " "
                        <button type="button" data-testid="relation-editor-size-inc" aria-label="Increase size"
                            disabled=move || (n.get() >= MAX_LAB_N) on:click=move |_| resize(1)>"+"</button>
                    </div>
                </div>
                <div class="field">
                    <span>"Presets"</span>
                    <div>
                        <button type="button" data-testid="relation-editor-preset-empty" on:click=move |_| preset("empty")>"Empty"</button>
                        " "
                        <button type="button" data-testid="relation-editor-preset-full" on:click=move |_| preset("full")>"Full"</button>
                        " "
                        <button type="button" data-testid="relation-editor-preset-identity" on:click=move |_| preset("identity")>"Identity"</button>
                        " "
                        <button type="button" data-testid="relation-editor-preset-cycle" on:click=move |_| preset("cycle")>"3-cycle"</button>
                    </div>
                </div>
            </div>
            <RelationGrid rel=Signal::from(rel) on_toggle=on_toggle prefix=P />
            <p class="lab-note">"Click a cell, or use the arrow keys to move and Space or Enter to switch it. The 3-cycle preset needs at least 3 elements and raises the size if needed."</p>
            <div class="lab-results">
                <h4>"Digraph view " <em data-testid="relation-editor-digraph-tag">"(a picture of R; extra, not in the notes)"</em></h4>
                <p class="lab-note" data-testid="relation-editor-digraph-hint" aria-live="polite">{hint}</p>
                <div style="max-width:380px;user-select:none;-webkit-user-select:none"
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == "Escape" && picked.get_untracked().is_some() {
                            ev.prevent_default();
                            picked.set(None);
                        }
                    }>
                    {move || {
                        let size = n.get();
                        view! {
                            <RelationDigraph n=size edges=edges node_class=node_class on_node=on_node
                                testid="relation-editor-digraph" label="Digraph of the relation" />
                        }
                    }}
                </div>
                <button type="button" data-testid="relation-editor-digraph-cancel"
                    aria-disabled=move || picked.with(|p| p.is_none()).to_string()
                    style=move || if picked.with(|p| p.is_none()) { "margin:6px 0;opacity:.5" } else { "margin:6px 0" }
                    on:click=move |_| picked.set(None)>"Cancel the chosen node (or press Escape)"</button>
            </div>
            <label class="field">
                <span>"The set of pairs R, written (a,b), (c,d), … (it stays in step with the grid)"</span>
                <input
                    type="text"
                    node_ref=pairs_ref
                    data-testid="relation-editor-pairs"
                    aria-label="Set of pairs"
                    style="width:min(100%,460px)"
                    spellcheck="false"
                    on:input=on_text
                />
            </label>
            {move || error.get().map(|m| view! {
                <p class="lab-error" role="alert" data-testid="relation-editor-pairs-error">{m}</p>
                <p class="lab-error" role="status" data-testid="relation-editor-pairs-stale">"Not applied: everything below still shows the last valid relation."</p>
            })}
            <div class="lab-results">
                <h4>"Which properties hold?"</h4>
                <ul style="list-style:none;padding:0;margin:0" data-testid="relation-editor-verdicts">{verdicts}</ul>
            </div>
            <div class="lab-results" data-testid="relation-editor-repair">
                <h4>"Repair it " <em data-testid="relation-editor-repair-tag">"(extra, not in the notes)"</em></h4>
                <p class="lab-note">"Choose a property to repair: the picture shows the smallest relation that contains R and has it, with the pairs that had to be added highlighted."</p>
                <div>{kind_buttons}</div>
                <p data-testid="relation-editor-repair-summary" aria-live="polite"
                   data-added=move || added.with(|a| a.len().to_string())>
                    {move || {
                        let a = added.get();
                        if a.is_empty() {
                            "Nothing to add: R already has this property.".to_string()
                        } else {
                            format!("Added: {}.", pair_list(&a))
                        }
                    }}
                </p>
                <div style="max-width:380px;user-select:none;-webkit-user-select:none">
                    {move || {
                        let size = n.get();
                        view! {
                            <RelationDigraph n=size edges=fixed_edges edge_class=fixed_class
                                testid="relation-editor-repair-digraph" label="Digraph of the repaired relation" />
                        }
                    }}
                </div>
                // aria-disabled, not disabled: the button is pressed, becomes inert, and keyboard focus must stay on it.
                <button type="button" data-testid="relation-editor-repair-apply"
                    aria-disabled=move || added.with(|a| a.is_empty()).to_string()
                    style=move || if added.with(|a| a.is_empty()) { "opacity:.5" } else { "" }
                    on:click=move |_| {
                        if added.with_untracked(|a| !a.is_empty()) {
                            apply(fixed.get_untracked());
                        }
                    }>"Use the repaired relation in the editor"</button>
            </div>
            <div class="lab-results" data-testid="relation-editor-classes-panel">
                <h4>"Classes " <em>"(Notes §3.2, Definition 3.2.0.4, p. 70)"</em></h4>
                {classes_panel}
            </div>
            <WhyPanel>
                <p data-testid="relation-editor-why">
                    "A property that holds must be proved for all elements. A property that fails is shown to fail by one specific counterexample, the witness in its row. A property can also hold vacuously: its condition never applies, so there is nothing to violate. A partial order is a relation that is reflexive, antisymmetric and transitive."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}
