//! Relation editor lab (Notes §3.1, Definition 3.1.0.5, p. 65; Remark 3.1.0.2, p. 64).
//!
//! Test ids (prefix `relation-editor`): `-size`, `-size-dec`, `-size-inc`, `-grid`,
//! `-cell-<a>-<b>`, `-pairs` (text field), `-pairs-error`, `-preset-empty|full|identity|cycle`,
//! `-convention`, `-why`; verdict rows `verdict-reflexive|symmetric|transitive|antisymmetric|
//! partial-order` carrying `data-verdict` (`yes|vacuous|no`) and `data-witness` (1-based).

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use super::grid::RelationGrid;
use crate::content::s3_1::LAB_RELATION_EDITOR;
use crate::engine::report::{pairs_text, relation_from_text, report, resized, three_cycle};
use crate::engine::Relation;

const P: &str = "relation-editor";
const MIN_N: usize = 1;
const MAX_LAB_N: usize = 6;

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

    let rows = Memo::new(move |_| rel.with(report));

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
                        style="padding:6px 0;border-bottom:1px solid #e3e1d8"
                    >
                        <strong>{row.name}": "</strong>
                        <span data-testid=format!("verdict-{}-answer", row.id)>{row.answer}</span>
                        " — "
                        <span style="color:#6b6b60">{row.sentence.clone()}</span>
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
            })}
            <div class="lab-results">
                <h4>"Which properties hold?"</h4>
                <ul style="list-style:none;padding:0;margin:0" data-testid="relation-editor-verdicts">{verdicts}</ul>
            </div>
            <WhyPanel>
                <p data-testid="relation-editor-why">
                    "A property that holds must be proved for all elements. A property that fails is shown to fail by one specific counterexample, the witness in its row. A property can also hold vacuously: its condition never applies, so there is nothing to violate. A partial order is a relation that is reflexive, antisymmetric and transitive."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}
