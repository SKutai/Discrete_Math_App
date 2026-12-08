//! Partition checker lab (Notes §3.3, Definition 3.3.0.2, p. 76; the nonempty-blocks convention
//! is decision C15, a block listed twice counts once, C16).
//!
//! The size buttons use `aria-disabled` (not `disabled`) at the limits, so keyboard focus stays on
//! the button that was pressed.
//!
//! Test ids (prefix `partition-checker`): `-size`, `-size-dec`, `-size-inc`, `-input`,
//! `-input-error`, `-example-valid|overlap|outside|missing|empty`, `-cond-nonempty|subset|
//! disjoint|union` (`data-ok`), `-violation-<k>` (1-based; `data-kind` = `empty|not-subset|overlap|
//! missing`, `data-block`, `data-block2`, `data-elem` in letters), `-why`; and unprefixed
//! `partition-checker-result` (`data-verdict` = `yes|no|unreadable`, `data-violation-count`,
//! `data-kinds`, `data-block-count`).

use dm_ui_kit::{LabFrame, WhyPanel};
use leptos::prelude::*;

use crate::checker::{
    check_text, set_text, violation_attrs, violation_kind, violation_sentence, CheckOutcome,
    CHECKER_MAX_N,
};
use crate::content::s3_3::LAB_PARTITION_CHECKER;
use crate::engine::partition_lab::block_text;

const P: &str = "partition-checker";
const MIN_N: usize = 1;

/// `(label, n, text)` of the example buttons, keyed by their test-id suffix.
const EXAMPLES: [(&str, &str, usize, &str); 5] = [
    ("valid", "A partition", 4, "{a, c}, {b}, {d}"),
    ("overlap", "Two blocks overlap", 4, "{a, b}, {b, c}, {d}"),
    ("outside", "A block sticks out of S", 4, "{a, b}, {c, d, e}"),
    ("missing", "An element is missed", 4, "{a, b}, {d}"),
    ("empty", "An empty block", 3, "{a, b}, {c}, {}"),
];

/// Look of a size button at its limit (it stays focusable; see the module comment).
fn limit_style(at_limit: bool) -> &'static str {
    if at_limit {
        "opacity:0.5;cursor:not-allowed"
    } else {
        ""
    }
}

#[component]
pub fn PartitionChecker() -> impl IntoView {
    let n = RwSignal::new(4usize);
    let text = RwSignal::new("{a, c}, {b}, {d}".to_string());

    let resize = move |delta: isize| {
        let cur = n.get_untracked();
        let new = (cur as isize + delta).clamp(MIN_N as isize, CHECKER_MAX_N as isize) as usize;
        n.set(new);
    };
    let outcome = Memo::new(move |_| check_text(n.get(), &text.get()));

    let cond = move |slug: &'static str, label: &'static str, ok: Option<bool>| {
        let (mark, state) = match ok {
            Some(true) => ("✓", "true"),
            Some(false) => ("✗", "false"),
            None => ("–", ""),
        };
        view! {
            <li data-testid=format!("{P}-cond-{slug}") data-ok=state style="position:relative">
                <span aria-hidden="true" style="display:inline-block;width:1.5em">{mark}</span>
                {label}
                <span style="position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap">{match ok { Some(true) => " (holds)", Some(false) => " (fails)", None => " (not checked)" }}</span>
            </li>
        }
    };

    let results = move || match outcome.get() {
        CheckOutcome::Unreadable(msg) => view! {
            <p class="lab-error" role="alert" data-testid=format!("{P}-input-error")>{msg}</p>
            <p data-testid="partition-checker-result" data-verdict="unreadable"
                data-violation-count="0" data-kinds="" data-block-count="0" aria-live="polite">
                "Nothing is checked until the blocks can be read."
            </p>
        }
        .into_any(),
        CheckOutcome::Valid(p) => {
            let shown = p
                .blocks()
                .iter()
                .map(|b| block_text(b))
                .collect::<Vec<_>>()
                .join(", ");
            let count = p.len();
            view! {
                <p data-testid="partition-checker-result" data-verdict="yes" data-violation-count="0"
                    data-kinds="" data-block-count=count.to_string() aria-live="polite" style="font-size:1.1rem">
                    {format!("Yes: this is a partition of S = {} into {count} block{}: {{{shown}}}.", set_text(n.get()), if count == 1 { "" } else { "s" })}
                </p>
                <ul style="list-style:none;padding:0">
                    {cond("nonempty", "Every block is nonempty (convention).", Some(true))}
                    {cond("subset", "Every block is a subset of S.", Some(true))}
                    {cond("disjoint", "Distinct blocks are pairwise disjoint.", Some(true))}
                    {cond("union", "The union of the blocks is S.", Some(true))}
                </ul>
            }
            .into_any()
        }
        CheckOutcome::Invalid(vs) => {
            let has = |k: &str| vs.iter().any(|v| violation_kind(v) == k);
            let mut kinds: Vec<&str> = vs.iter().map(violation_kind).collect();
            kinds.dedup();
            let count = vs.len();
            let items = vs
                .iter()
                .enumerate()
                .map(|(k, v)| {
                    let (b1, b2, e) = violation_attrs(v);
                    view! {
                        <li data-testid=format!("{P}-violation-{}", k + 1) data-kind=violation_kind(v)
                            data-block=b1 data-block2=b2 data-elem=e>
                            {violation_sentence(v)}
                        </li>
                    }
                })
                .collect_view();
            view! {
                <p data-testid="partition-checker-result" data-verdict="no"
                    data-violation-count=count.to_string() data-kinds=kinds.join(",") data-block-count="0"
                    aria-live="polite" style="font-size:1.1rem">
                    {format!("No: this is not a partition of S = {}. {count} problem{} found.", set_text(n.get()), if count == 1 { "" } else { "s" })}
                </p>
                <ul style="list-style:none;padding:0">
                    {cond("nonempty", "Every block is nonempty (convention).", Some(!has("empty")))}
                    {cond("subset", "Every block is a subset of S.", Some(!has("not-subset")))}
                    {cond("disjoint", "Distinct blocks are pairwise disjoint.", Some(!has("overlap")))}
                    {cond("union", "The union of the blocks is S.", Some(!has("missing")))}
                </ul>
                <ul class="lab-error" data-testid=format!("{P}-violations") style="padding-left:1.4em">{items}</ul>
            }
            .into_any()
        }
    };

    let example_buttons = EXAMPLES
        .iter()
        .map(|&(slug, label, size, body)| {
            view! {
                <button type="button" data-testid=format!("{P}-example-{slug}")
                    on:click=move |_| { n.set(size); text.set(body.to_string()); }>{label}</button>
                " "
            }
        })
        .collect_view();

    let info = crate::content::s3_3::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_PARTITION_CHECKER)
        .expect("partition-checker lab is registered");

    view! {
        <LabFrame info=info>
            <p class="lab-note">
                "A partition of S is a collection of subsets of S that are pairwise disjoint and whose union is S. Write the blocks in braces with letters inside, like {a, c}, {b}. Letters after the last element of S count as elements outside S. Blocks are taken to be nonempty (the notes do not say; this is the usual convention). A block written twice counts once."
            </p>
            <div class="controls">
                <div class="field">
                    <span>"Size of S (elements a to g)"</span>
                    <div>
                        <button type="button" data-testid=format!("{P}-size-dec") aria-label="Decrease size"
                            aria-disabled=move || (n.get() <= MIN_N).to_string()
                            style=move || limit_style(n.get() <= MIN_N)
                            on:click=move |_| resize(-1)>"−"</button>
                        " "
                        <strong data-testid=format!("{P}-size") aria-live="polite">{move || n.get()}</strong>
                        " "
                        <button type="button" data-testid=format!("{P}-size-inc") aria-label="Increase size"
                            aria-disabled=move || (n.get() >= CHECKER_MAX_N).to_string()
                            style=move || limit_style(n.get() >= CHECKER_MAX_N)
                            on:click=move |_| resize(1)>"+"</button>
                        {move || format!("  S = {}", set_text(n.get()))}
                    </div>
                </div>
                <label class="field">
                    <span>"The collection of blocks"</span>
                    <input type="text" data-testid=format!("{P}-input") aria-label="Blocks, for example {a, c}, {b}"
                        spellcheck="false" autocomplete="off" style="min-width:20em"
                        prop:value=move || text.get()
                        on:input=move |ev| text.set(event_target_value(&ev)) />
                </label>
            </div>
            <p class="lab-note">"Examples: " {example_buttons}</p>
            <div class="lab-results">{results}</div>
            <WhyPanel>
                <p data-testid=format!("{P}-why")>
                    "Definition 3.3.0.2 asks for three things: every block is a subset of S, two different blocks never share an element, and every element of S lies in some block. The checker tests each one separately and reports every failure, with an element that shows it, so a single mistake is never hidden behind another one. An element of S in no block shows that the union is smaller than S; an element in two blocks shows that two different blocks meet."
                </p>
            </WhyPanel>
        </LabFrame>
    }
}
