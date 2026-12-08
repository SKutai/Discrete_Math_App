//! Relation ↔ partition lab (Notes §3.3, Definition 3.3.0.2, p. 76; Propositions 3.3.0.3 and
//! 3.3.0.4, pp. 76–77).
//!
//! Test ids (prefix `relation-partition`): `-mode-relation|partition`, `-size`, `-size-dec`,
//! `-size-inc`, `-grid`, `-cell-<a>-<b>` (1-based, `data-on`), `-preset-*`, `-selected`,
//! `-move-menu`, `-elem-<letter>` (`data-slot`, `aria-pressed`), `-why`; and unprefixed
//! `blocks` (`data-mode`, `data-verdict` = `yes|no`, `data-block-count`; in relation mode with
//! verdict `no` also `data-property` and `data-witness` in letters), `block-<k>` (`data-empty`),
//! `pair-count` (`data-count`; partition mode).

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use super::grid::RelationGrid;
use crate::content::s3_3::LAB_RELATION_PARTITION;
use crate::engine::partition::classes;
use crate::engine::partition_lab::{
    block_text, fit, induced, letter, move_element, one_block, pair_count, partition_of,
    property_name, singletons, slots, witness_attr, witness_property, witness_sentence, LAB_MAX_N,
};
use crate::engine::report::resized;
use crate::engine::Relation;

const P: &str = "relation-partition";
const MIN_N: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Relation,
    Partition,
}

fn elem_id(x: usize) -> String {
    format!("{P}-elem-{}", letter(x))
}

fn focus_elem(x: usize) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document().get_element_by_id(&elem_id(x)) {
        if let Ok(el) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}

/// Fill colour of block slot `k` (0-based); the block number is always shown as text too.
fn slot_colour(k: usize) -> String {
    format!("hsl({},65%,88%)", (k * 360 / LAB_MAX_N + 20) % 360)
}

#[component]
pub fn RelationPartition() -> impl IntoView {
    let mode = RwSignal::new(Mode::Relation);
    let n = RwSignal::new(3usize);
    let rel =
        RwSignal::new(Relation::identity(3).unwrap_or_else(|_| Relation::identity(1).unwrap()));
    let assign = RwSignal::new(singletons(3));
    let sel = RwSignal::new(None::<usize>);

    let resize = move |delta: isize| {
        let cur = n.get_untracked();
        let new = (cur as isize + delta).clamp(MIN_N as isize, LAB_MAX_N as isize) as usize;
        if new != cur {
            n.set(new);
            rel.update(|r| *r = resized(r, new));
            assign.update(|a| *a = fit(new, a));
            if sel.get_untracked().is_some_and(|x| x >= new) {
                sel.set(None);
            }
        }
    };
    let preset = move |which: &'static str| {
        let size = n.get_untracked();
        match (mode.get_untracked(), which) {
            (Mode::Relation, "empty") => {
                if let Ok(r) = Relation::empty(size) {
                    rel.set(r);
                }
            }
            (Mode::Relation, "full") => {
                if let Ok(r) = Relation::full(size) {
                    rel.set(r);
                }
            }
            (Mode::Relation, _) => {
                if let Ok(r) = Relation::identity(size) {
                    rel.set(r);
                }
            }
            (Mode::Partition, "one") => assign.set(one_block(size)),
            (Mode::Partition, _) => assign.set(singletons(size)),
        }
    };

    // The relation drawn in the grid: the edited one, or the one induced by the blocks.
    let shown = Memo::new(move |_| match mode.get() {
        Mode::Relation => rel.get(),
        Mode::Partition => induced(n.get(), &assign.get()),
    });
    let on_toggle = Callback::new(move |(a, b): (usize, usize)| {
        if mode.get_untracked() == Mode::Relation {
            rel.update(|r| r.toggle(a, b));
        }
    });

    let do_move = move |x: usize, slot: usize| {
        let size = n.get_untracked();
        if x < size && slot < size {
            assign.update(|a| *a = move_element(size, a, x, slot));
            // The chips are rebuilt: give the element its keyboard focus back.
            set_timeout(move || focus_elem(x), std::time::Duration::from_millis(0));
        }
    };
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        let mut chars = key.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return;
        };
        let Some(d) = c.to_digit(10) else { return };
        let (Some(x), true) = (sel.get_untracked(), (1..=LAB_MAX_N as u32).contains(&d)) else {
            return;
        };
        if (d as usize) <= n.get_untracked() {
            ev.prevent_default();
            do_move(x, d as usize - 1);
        }
    };
    let on_menu = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        if let (Some(x), Ok(k)) = (sel.get_untracked(), value.parse::<usize>()) {
            if k >= 1 {
                do_move(x, k - 1);
            }
        }
        // Back to the prompt entry, so the same block can be picked again later.
        event_target::<leptos::web_sys::HtmlSelectElement>(&ev).set_value("");
    };

    // Relation mode: blocks of the classes, or the failing property with its witness.
    let relation_side = move || {
        let r = rel.get();
        match classes(&r) {
            Ok(p) => {
                let count = p.len();
                let chips = p
                    .blocks()
                    .iter()
                    .enumerate()
                    .map(|(k, b)| {
                        view! {
                            <span class="chip" data-testid=format!("block-{}", k + 1)
                                style=format!("display:inline-block;margin:4px;padding:6px 10px;border:2px solid #2f6f5e;border-radius:14px;background:{};color:#222", slot_colour(k))>
                                {block_text(b)}
                            </span>
                        }
                    })
                    .collect_view();
                view! {
                    <div data-testid="blocks" data-mode="relation" data-verdict="yes" data-block-count=count.to_string()>
                        <p>"This is an equivalence relation. Its classes, the blocks of the partition, are:"</p>
                        <div>{chips}</div>
                    </div>
                }
                .into_any()
            }
            Err(w) => view! {
                <div data-testid="blocks" data-mode="relation" data-verdict="no" data-block-count="0"
                    data-property=property_name(witness_property(&w)) data-witness=witness_attr(&w)>
                    <p>"This is not an equivalence relation, so it has no partition of classes."</p>
                    <p class="lab-error" role="status">{witness_sentence(&w)}</p>
                </div>
            }
            .into_any(),
        }
    };

    // Partition mode: one chip per block slot 1..n holding its element buttons.
    let partition_side = move || {
        let size = n.get();
        let a = assign.get();
        let list = slots(size, &a);
        let count = list.iter().filter(|b| !b.is_empty()).count();
        let chips = list
            .into_iter()
            .enumerate()
            .map(|(k, b)| {
                let empty = b.is_empty();
                let elems = b
                    .iter()
                    .map(|&x| {
                        view! {
                            <button type="button" id=elem_id(x) data-testid=elem_id(x)
                                data-slot=(k + 1).to_string()
                                aria-pressed=move || (sel.get() == Some(x)).to_string()
                                aria-label=format!("element {}, in block {}", letter(x), k + 1)
                                style=move || if sel.get() == Some(x) {
                                    "margin:2px;min-width:34px;font-weight:700;background:#2f6f5e;border-color:#2f6f5e;color:#fff"
                                } else {
                                    "margin:2px;min-width:34px;font-weight:700"
                                }
                                on:click=move |_| sel.set(Some(x))
                                on:focus=move |_| sel.set(Some(x))>
                                {letter(x).to_string()}
                            </button>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="chip" data-testid=format!("block-{}", k + 1) data-empty=empty.to_string()
                        style=format!("display:inline-block;vertical-align:top;margin:4px;padding:6px 10px;min-width:92px;border:2px {} #2f6f5e;border-radius:14px;background:{};color:{}",
                            if empty { "dashed" } else { "solid" },
                            if empty { "var(--btn)".to_string() } else { slot_colour(k) },
                            if empty { "var(--ink)" } else { "#222" })>
                        <div style=format!("font-size:0.85em;color:{}", if empty { "var(--muted)" } else { "#4a4a42" })>{format!("Block {}", k + 1)}</div>
                        <div>{elems}{if empty { "(empty)" } else { "" }}</div>
                    </div>
                }
            })
            .collect_view();
        let pairs = {
            let p = partition_of(size, &a);
            pair_count(&p)
        };
        let terms = partition_of(size, &a)
            .blocks()
            .iter()
            .map(|b| format!("{}²", b.len()))
            .collect::<Vec<_>>()
            .join(" + ");
        view! {
            <div data-testid="blocks" data-mode="partition" data-verdict="yes" data-block-count=count.to_string()
                on:keydown=on_key>
                <p class="lab-note">{if size == 1 { "Pick an element, then press the digit 1 to move it to that block, or use the menu.".to_string() } else { format!("Pick an element, then press a digit 1 to {size} to move it to that block, or use the menu.") }}</p>
                <div>{chips}</div>
                <p data-testid="pair-count-line">
                    "pairs: Σ|A|² = " <strong data-testid="pair-count" data-count=pairs.to_string()>{pairs}</strong>
                    {if terms.is_empty() { String::new() } else { format!("  ({terms})") }}
                </p>
            </div>
        }
    };

    let side = move || match mode.get() {
        Mode::Relation => relation_side().into_any(),
        Mode::Partition => partition_side().into_any(),
    };

    let info = crate::content::s3_3::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_RELATION_PARTITION)
        .expect("relation-partition lab is registered");

    let mode_btn = move |m: Mode, id: &'static str, text: &'static str| {
        view! {
            <button type="button" data-testid=format!("{P}-mode-{id}")
                aria-pressed=move || (mode.get() == m).to_string()
                style=move || if mode.get() == m { "font-weight:700;background:#2f6f5e;border-color:#2f6f5e;color:#fff" } else { "" }
                on:click=move |_| mode.set(m)>{text}</button>
        }
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                <div class="field">
                    <span>"Mode"</span>
                    <div>
                        {mode_btn(Mode::Relation, "relation", "Relation → partition")}
                        " "
                        {mode_btn(Mode::Partition, "partition", "Partition → relation")}
                    </div>
                </div>
                <div class="field">
                    <span>"Size n (elements a to g)"</span>
                    <div>
                        <button type="button" data-testid=format!("{P}-size-dec") aria-label="Decrease size"
                            disabled=move || (n.get() <= MIN_N) on:click=move |_| resize(-1)>"−"</button>
                        " "
                        <strong data-testid=format!("{P}-size") aria-live="polite">{move || n.get()}</strong>
                        " "
                        <button type="button" data-testid=format!("{P}-size-inc") aria-label="Increase size"
                            disabled=move || (n.get() >= LAB_MAX_N) on:click=move |_| resize(1)>"+"</button>
                    </div>
                </div>
                <div class="field">
                    <span>"Presets"</span>
                    {move || match mode.get() {
                        Mode::Relation => view! {
                            <div>
                                <button type="button" data-testid=format!("{P}-preset-empty") on:click=move |_| preset("empty")>"Empty"</button>
                                " "
                                <button type="button" data-testid=format!("{P}-preset-full") on:click=move |_| preset("full")>"Full"</button>
                                " "
                                <button type="button" data-testid=format!("{P}-preset-identity") on:click=move |_| preset("identity")>"Identity"</button>
                            </div>
                        }.into_any(),
                        Mode::Partition => view! {
                            <div>
                                <button type="button" data-testid=format!("{P}-preset-singletons") on:click=move |_| preset("singletons")>"All singletons"</button>
                                " "
                                <button type="button" data-testid=format!("{P}-preset-one") on:click=move |_| preset("one")>"One block"</button>
                            </div>
                        }.into_any(),
                    }}
                </div>
            </div>
            <p class="lab-note">
                "Rows are the first coordinate: the cell in row a and column b is on exactly when aRb. "
                {move || match mode.get() {
                    Mode::Relation => "Click a cell, or use the arrow keys and Space, to edit the relation.",
                    Mode::Partition => "The grid is the relation induced by the blocks; it changes when you move elements.",
                }}
            </p>
            <div style="display:flex;flex-wrap:wrap;gap:24px;align-items:flex-start">
                <RelationGrid rel=Signal::from(shown) on_toggle=on_toggle prefix=P letters=true />
                <div style="flex:1;min-width:260px">
                    {move || (mode.get() == Mode::Partition).then(|| view! {
                        <div class="field">
                            <span data-testid=format!("{P}-selected")>
                                {move || match sel.get() {
                                    Some(x) => format!("Selected element: {}", letter(x)),
                                    None => "No element selected".to_string(),
                                }}
                            </span>
                            <select data-testid=format!("{P}-move-menu") aria-label="Move the selected element to block"
                                disabled=move || sel.get().is_none() on:change=on_menu prop:value="">
                                <option value="">"Move to block…"</option>
                                {move || (1..=n.get()).map(|k| view! { <option value=k.to_string()>{format!("Block {k}")}</option> }).collect_view()}
                            </select>
                        </div>
                    })}
                    {side}
                </div>
            </div>
            <WhyPanel>
                <p data-testid=format!("{P}-why")>
                    "An equivalence relation is reflexive, symmetric and transitive. Its classes then cut the set into nonempty blocks that do not overlap and together cover every element: a partition. If one of the three properties fails, the lab shows one witness. In the other direction, any partition gives a relation: two elements are related exactly when they lie in the same block. A block with m elements contributes m·m ordered pairs, including the pairs (x,x), so the relation has Σ|A|² pairs."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}
