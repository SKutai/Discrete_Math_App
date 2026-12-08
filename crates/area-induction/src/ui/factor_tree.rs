//! Factor tree lab (Notes §4.2, Theorem 4.2.0.6, the Fundamental Theorem of Arithmetic).
//!
//! Test ids (prefix `factor-tree-`): `n` (input), `error`, `tree` (`data-n`, `data-complete`,
//! `data-leaves`), `node-<id>` (`data-value`, `data-kind`: `prime`, `composite`, `split`;
//! `data-selected`), `leaves`, `selected` (`data-id`, `data-value`), `split-<a>` (buttons, one
//! per split `a * b` with `a <= b`), `a` (input), `split` (button), `split-error`, `auto`,
//! `auto-all`, `reset`, `result` (`data-factorisation`), `primes`, `check`, `routes`,
//! `route-<i>`, `routes-summary`, `why`.

use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::content::s4_2::LAB_FACTOR_TREE;
use crate::engine::factor::{factor, smallest_factor, splits, FactorTree, MAX_FACTOR_N};

/// How many split buttons are listed for one node (the input box takes any divisor).
const MAX_SPLIT_BUTTONS: usize = 24;
/// How many finished trees are remembered for the comparison list.
const MAX_ROUTES: usize = 8;
const DEFAULT_N: &str = "360";

/// A finished tree: its shape and the primes at its leaves.
#[derive(Debug, Clone, PartialEq)]
struct Route {
    shape: String,
    primes: String,
}

/// For a whole number too long for `i64` (optional sign, then only digits), whether it is
/// negative; `None` for anything that is not such a number.
fn overlong_sign(text: &str) -> Option<bool> {
    let t = text.trim().replace('−', "-");
    let (neg, digits) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(&t)),
    };
    (!digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && parse_lab_int(text).is_none())
    .then_some(neg)
}

fn parse_n(text: &str) -> Result<u64, String> {
    let Some(v) = parse_lab_int(text) else {
        if let Some(neg) = overlong_sign(text) {
            return Err(if neg {
                "This n is negative. The theorem is about integers n > 1; enter a number from 2 to 1000000000.".to_string()
            } else {
                format!("This n has too many digits for exact trial division here. Enter a number up to {MAX_FACTOR_N}.")
            });
        }
        return Err(format!(
            "Enter n as a whole number from 2 to {MAX_FACTOR_N}, for example 360."
        ));
    };
    if v < 2 {
        return Err(format!(
            "n = {v} is below 2. The theorem is about integers n > 1 (a prime or a product of primes); 1 has no prime factors and is not covered. Enter 2 or more."
        ));
    }
    if v > i64::try_from(MAX_FACTOR_N).unwrap_or(i64::MAX) {
        return Err(format!(
            "n = {v} is too large for exact trial division here. Enter a number up to {MAX_FACTOR_N}."
        ));
    }
    Ok(v.unsigned_abs())
}

/// Reads the divisor `a` the student typed for the leaf with value `v`.
fn parse_a(text: &str, v: u64) -> Result<u64, String> {
    let Some(a) = parse_lab_int(text) else {
        if let Some(neg) = overlong_sign(text) {
            return Err(if neg {
                format!("This a is negative. Choose a divisor a with 1 < a < {v}.")
            } else {
                format!("This a is far larger than {v}. Choose a divisor a with 1 < a < {v}.")
            });
        }
        return Err(format!(
            "Enter a divisor a of {v} as a whole number, for example {}.",
            smallest_factor(v).unwrap_or(2)
        ));
    };
    if a < 1 {
        return Err(format!(
            "a = {a} is not positive. Choose a with 1 < a < {v}."
        ));
    }
    let a = a.unsigned_abs();
    if a == 1 || a == v {
        return Err(format!(
            "a = {a} gives {v} = 1 · {v}: nothing gets smaller, so the strong hypothesis would not apply. Choose a with 1 < a < {v}."
        ));
    }
    if a > v {
        return Err(format!(
            "a = {a} is larger than {v}. Choose a with 1 < a < {v}."
        ));
    }
    if !v.is_multiple_of(a) {
        return Err(format!(
            "{a} does not divide {v} ({v} = {q}·{a} + {r}), so it is not a factor. Choose a divisor with 1 < a < {v}.",
            q = v / a,
            r = v % a
        ));
    }
    Ok(a)
}

fn dot_join<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn plain_factorisation(f: &[(u64, u32)]) -> String {
    f.iter()
        .map(|(p, e)| {
            if *e == 1 {
                p.to_string()
            } else {
                format!("{p}^{e}")
            }
        })
        .collect::<Vec<_>>()
        .join("*")
}

fn tex_factorisation(n: u64, f: &[(u64, u32)]) -> String {
    let rhs = f
        .iter()
        .map(|(p, e)| {
            if *e == 1 {
                p.to_string()
            } else {
                format!("{p}^{{{e}}}")
            }
        })
        .collect::<Vec<_>>()
        .join(r" \cdot ");
    format!("{n} = {rhs}")
}

/// The first composite leaf from the left, if any.
fn first_open(t: &FactorTree) -> Option<usize> {
    t.leaves()
        .into_iter()
        .find(|&id| t.node(id).is_some_and(|n| !n.prime))
}

fn open_count(t: &FactorTree) -> usize {
    t.leaves()
        .into_iter()
        .filter(|&id| t.node(id).is_some_and(|n| !n.prime))
        .count()
}

/// The explanation shown in the Why panel for the current state.
fn why_text(t: &FactorTree, sel: Option<usize>) -> String {
    let n = t.root_value();
    let Some(node) = sel.and_then(|id| t.node(id)) else {
        return if t.is_complete() {
            complete_why(t)
        } else {
            format!(
                "Pick a leaf in the tree. A composite leaf can be split; a prime leaf cannot. The goal is a tree for {n} whose leaves are all prime."
            )
        };
    };
    let v = node.value;
    if let Some((l, r)) = node.children {
        let (lv, rv) = (
            t.node(l).map_or(0, |x| x.value),
            t.node(r).map_or(0, |x| x.value),
        );
        return format!(
            "{v} was split as {lv} · {rv}, and indeed {lv} · {rv} = {v}. Both factors are at least 2 and smaller than {v}, so the strong hypothesis (every j with 2 ≤ j < {v} is a prime or a product of primes) applies to each of them. Putting the two products together gives a product of primes for {v}."
        );
    }
    if node.prime {
        let tail = if t.is_complete() {
            format!(" {}", complete_why(t))
        } else {
            String::new()
        };
        return format!(
            "{v} is prime: its only positive divisors are 1 and {v}. A split {v} = a · b with 2 ≤ a, b < {v} would need a divisor a with 1 < a < {v}, and the trial division behind this lab found none. So this branch stops here: it is the case \"the number is prime\" in the existence proof.{tail}"
        );
    }
    let p = smallest_factor(v).unwrap_or(v);
    let ways = splits(v).map_or(0, |s| s.len());
    let split_txt = if ways == 1 {
        "there is 1 split".to_string()
    } else {
        format!("there are {ways} different splits")
    };
    format!(
        "{v} is not prime: it has the divisor {p} with 1 < {p} < {v}, so {v} = {p} · {q}. Both factors are at least 2 and smaller than {v}, so the strong hypothesis applies to each of them; this is the step of the existence proof (Notes §4.2, Theorem 4.2.0.6 (p. 101)). Any divisor a with 1 < a < {v} would do equally well: {split_txt} of {v} into a · b with a ≤ b. Each split replaces one number by two strictly smaller ones, so the process cannot go on forever.",
        q = v / p
    )
}

fn complete_why(t: &FactorTree) -> String {
    let n = t.root_value();
    format!(
        "Every leaf is prime, and the product of the leaves is {n}: this is the existence part of the theorem, found by repeatedly splitting. The splits you chose did not matter for the end result: any two complete trees for {n} have the same multiset of leaves, because a prime that divides a product of primes must equal one of them (Euclid's lemma, Notes §4.1.2, Exercise 4.1.2.24 (p. 95)), so two lists of primes with the same product can be cancelled factor by factor. Start over, try other splits, and compare the finished trees listed above."
    )
}

fn node_style(kind: &str, selected: bool) -> String {
    let (border, bg, fg) = match kind {
        "prime" => ("var(--ok)", "var(--ok-soft)", "var(--ok)"),
        "composite" => ("var(--warm)", "var(--warm-soft)", "var(--warm)"),
        _ => ("var(--line)", "var(--panel)", "var(--ink)"),
    };
    let outline = if selected {
        "outline:3px solid var(--accent);outline-offset:2px;"
    } else {
        ""
    };
    format!(
        "min-width:44px;padding:6px 10px;border:2px solid {border};border-radius:8px;background:{bg};color:{fg};font-weight:700;cursor:pointer;{outline}"
    )
}

/// Recursive view of the subtree at `id` (depth is bounded by the tree size).
fn render_node(t: &FactorTree, id: usize, sel: RwSignal<Option<usize>>, depth: usize) -> AnyView {
    let Some(node) = t.node(id) else {
        return ().into_any();
    };
    if depth > 70 {
        return ().into_any();
    }
    let kind = if node.children.is_some() {
        "split"
    } else if node.prime {
        "prime"
    } else {
        "composite"
    };
    let is_sel = sel.get() == Some(id);
    let label = match kind {
        "prime" => format!("{}, prime leaf", node.value),
        "composite" => format!("{}, composite leaf, not yet split", node.value),
        _ => format!("{}, split", node.value),
    };
    let marker = match kind {
        "prime" => " ✓",
        "composite" => " ?",
        _ => "",
    };
    let children = node.children.map(|(l, r)| {
        let left = render_node(t, l, sel, depth + 1);
        let right = render_node(t, r, sel, depth + 1);
        view! {
            <div style="width:2px;height:12px;background:var(--line);"></div>
            <div style="display:flex;gap:6px;align-items:flex-start;">
                {left}
                <span aria-hidden="true" style="margin-top:8px;color:var(--muted);font-weight:700;">"×"</span>
                {right}
            </div>
        }
    });
    view! {
        <div style="display:flex;flex-direction:column;align-items:center;">
            <button
                type="button"
                data-testid=format!("factor-tree-node-{id}")
                data-value=node.value.to_string()
                data-kind=kind
                data-selected=if is_sel { "true" } else { "false" }
                aria-label=label
                aria-pressed=if is_sel { "true" } else { "false" }
                style=node_style(kind, is_sel)
                on:click=move |_| sel.set(Some(id))
            >
                {format!("{}{marker}", node.value)}
            </button>
            {children}
        </div>
    }
    .into_any()
}

#[component]
pub fn FactorTreeLab() -> impl IntoView {
    let n_text = RwSignal::new(String::from(DEFAULT_N));
    let n_error = RwSignal::new(None::<String>);
    let tree = RwSignal::new(FactorTree::new(360).ok());
    let selected = RwSignal::new(Some(0usize));
    let a_text = RwSignal::new(String::new());
    let split_error = RwSignal::new(None::<String>);
    let routes = RwSignal::new(Vec::<Route>::new());

    let info = crate::content::s4_2::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_FACTOR_TREE)
        .expect("factor tree lab is registered");

    // After any change: record a finished tree and move the selection to the next open leaf.
    let settle = move |t: &FactorTree| {
        selected.set(first_open(t));
        if t.is_complete() && t.split_count() > 0 {
            let route = Route {
                shape: t.shape(),
                primes: dot_join(t.leaf_values_sorted()),
            };
            routes.update(|r| {
                if !r.iter().any(|x| x.shape == route.shape) {
                    r.push(route);
                    if r.len() > MAX_ROUTES {
                        r.remove(0);
                    }
                }
            });
        }
    };

    let set_n = move |text: String| {
        n_text.set(text.clone());
        a_text.set(String::new());
        split_error.set(None);
        routes.set(Vec::new());
        match parse_n(&text).and_then(|n| {
            FactorTree::new(n).map_err(|e| format!("This number cannot be handled ({e})."))
        }) {
            Ok(t) => {
                n_error.set(None);
                selected.set(first_open(&t).or(Some(0)));
                tree.set(Some(t));
            }
            Err(msg) => {
                n_error.set(Some(msg));
                tree.set(None);
                selected.set(None);
            }
        }
    };

    // Applies `step` to a copy of the tree; the tree signal changes only when it succeeds.
    let apply =
        move |step: &dyn Fn(&mut FactorTree) -> Result<(), crate::engine::common::EngineError>,
              fail: &str| {
            let Some(mut t) = tree.get_untracked() else {
                return;
            };
            match step(&mut t) {
                Ok(()) => {
                    split_error.set(None);
                    a_text.set(String::new());
                    settle(&t);
                    tree.set(Some(t));
                }
                Err(e) => split_error.set(Some(format!("{fail} ({e})."))),
            }
        };

    let do_split = move |id: usize, a: u64| {
        apply(
            &|t| t.split(id, a).map(|_| ()),
            "That split is not possible",
        );
    };

    let do_auto = move |_| {
        let Some(id) = selected.get_untracked() else {
            split_error.set(Some("Select a composite leaf first.".to_string()));
            return;
        };
        apply(
            &|t| t.auto_split(id).map(|_| ()),
            "Select a composite leaf first: that node cannot be split",
        );
    };

    let do_auto_all = move |_| {
        apply(&|t| t.auto_all(), "Could not finish the tree");
    };

    let do_reset = move |_| {
        if let Ok(n) = parse_n(&n_text.get_untracked()) {
            if let Ok(t) = FactorTree::new(n) {
                selected.set(first_open(&t).or(Some(0)));
                tree.set(Some(t));
                a_text.set(String::new());
                split_error.set(None);
            }
        }
    };

    let do_typed_split = move || {
        let Some(id) = selected.get_untracked() else {
            split_error.set(Some("Select a composite leaf first.".to_string()));
            return;
        };
        let Some(v) = tree.with_untracked(|t| {
            t.as_ref()
                .and_then(|t| t.node(id))
                .filter(|n| n.children.is_none() && !n.prime)
                .map(|n| n.value)
        }) else {
            split_error.set(Some(
                "Select a composite leaf (marked ?) first: only those can be split.".to_string(),
            ));
            return;
        };
        match parse_a(&a_text.get_untracked(), v) {
            Ok(a) => do_split(id, a),
            Err(msg) => split_error.set(Some(msg)),
        }
    };

    let body = move || {
        let Some(t) = tree.get() else {
            let msg = n_error.get().unwrap_or_default();
            return view! {
                <p class="lab-error" data-testid="factor-tree-error" role="alert">{msg}</p>
                <div data-testid="factor-tree-why">
                    <WhyPanel>
                        <p>"For an integer n from 2 to 1 000 000 000 the lab builds a tree: the root is n, and a composite leaf v can be split as a · b with 1 < a < v. The leaves end as primes, and every route gives the same multiset of primes."</p>
                    </WhyPanel>
                </div>
            }
            .into_any();
        };
        let n = t.root_value();
        let sel = selected.get();
        let complete = t.is_complete();
        let leaves_text = dot_join(
            t.leaves()
                .into_iter()
                .filter_map(|id| t.node(id).map(|x| x.value)),
        );
        let open = open_count(&t);
        let sel_node = sel.and_then(|id| t.node(id)).cloned();
        let panel = match (&sel_node, sel) {
            (Some(node), Some(id)) => {
                let kind = if node.children.is_some() {
                    "split"
                } else if node.prime {
                    "prime"
                } else {
                    "composite"
                };
                let choices = if kind == "composite" {
                    let all = splits(node.value).unwrap_or_default();
                    let shown = all.len().min(MAX_SPLIT_BUTTONS);
                    let more = all.len() - shown;
                    let buttons = all
                        .iter()
                        .take(MAX_SPLIT_BUTTONS)
                        .map(|&(a, b)| {
                            view! {
                                <button
                                    type="button"
                                    data-testid=format!("factor-tree-split-{a}")
                                    data-a=a.to_string()
                                    aria-label=format!("Split {} as {a} times {b}", node.value)
                                    on:click=move |_| do_split(id, a)
                                >
                                    {format!("{a} × {b}")}
                                </button>
                            }
                        })
                        .collect_view();
                    let more_note = (more > 0).then(|| {
                        view! { <p class="lab-note">{format!("… and {more} more splits; type any divisor below.")}</p> }
                    });
                    Some(view! {
                        <p class="lab-note">{format!("Choose how to split {}:", node.value)}</p>
                        <div style="display:flex;flex-wrap:wrap;gap:6px;margin:6px 0;">{buttons}</div>
                        {more_note}
                        <label class="field">
                            <span>{format!("Or type a divisor a of {} with 1 < a < {}", node.value, node.value)}</span>
                            <input
                                type="text"
                                inputmode="numeric"
                                autocomplete="off"
                                data-testid="factor-tree-a"
                                prop:value=move || a_text.get()
                                on:input=move |ev| a_text.set(event_target_value(&ev))
                                on:keydown=move |ev| {
                                    if ev.key() == "Enter" {
                                        ev.prevent_default();
                                        do_typed_split();
                                    }
                                }
                            />
                        </label>
                        <div style="display:flex;gap:6px;margin-top:6px;">
                            <button type="button" data-testid="factor-tree-split" on:click=move |_| do_typed_split()>"Split"</button>
                            <button type="button" data-testid="factor-tree-auto" on:click=do_auto>"Auto split (smallest prime factor)"</button>
                        </div>
                    })
                } else {
                    None
                };
                view! {
                    <p data-testid="factor-tree-selected" data-id=id.to_string() data-value=node.value.to_string() role="status">
                        {format!(
                            "Selected: {} ({})",
                            node.value,
                            match kind {
                                "prime" => "prime leaf",
                                "composite" => "composite leaf, not yet split",
                                _ => "already split",
                            }
                        )}
                    </p>
                    {choices}
                }
                .into_any()
            }
            _ => view! {
                <p data-testid="factor-tree-selected" data-id="" data-value="" role="status">
                    {if complete { "All leaves are prime: the tree is complete." } else { "Nothing selected: click a node." }}
                </p>
            }
            .into_any(),
        };
        let err = move || {
            split_error.get().map(|m| {
                view! { <p class="lab-error" data-testid="factor-tree-split-error" role="alert">{m}</p> }
            })
        };
        let result = complete.then(|| {
            let f = t.exponents();
            let tex = tex_factorisation(n, &f);
            let independent = factor(n).ok();
            let product: u128 = t.leaf_values_sorted().iter().map(|&x| u128::from(x)).product();
            let matches = independent.as_ref() == Some(&f);
            let check = format!(
                "Product of the leaves = {product} {} n = {n}; the same primes as plain trial division finds: {}.",
                if product == u128::from(n) { "=" } else { "≠" },
                if matches { "yes" } else { "NO (this would be a bug)" }
            );
            view! {
                <div data-testid="factor-tree-result" data-factorisation=plain_factorisation(&f)>
                    <Math tex=tex display=true />
                </div>
                <p>"Primes at the leaves: " <strong data-testid="factor-tree-primes">{dot_join(t.leaf_values_sorted())}</strong></p>
                <p data-testid="factor-tree-check">{check}</p>
            }
        });
        let route_list = routes.get();
        let routes_view = (!route_list.is_empty()).then(|| {
            let mut distinct: Vec<&str> = route_list.iter().map(|r| r.primes.as_str()).collect();
            distinct.sort_unstable();
            distinct.dedup();
            let summary = format!(
                "{} different finished tree{} for {n}, {} multiset{} of primes.",
                route_list.len(),
                if route_list.len() == 1 { "" } else { "s" },
                distinct.len(),
                if distinct.len() == 1 { "" } else { "s" }
            );
            let items = route_list
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    view! {
                        <li data-testid=format!("factor-tree-route-{i}") data-shape=r.shape.clone()>
                            {format!("tree {}: leaves {}", r.shape.replace('*', " · "), r.primes)}
                        </li>
                    }
                })
                .collect_view();
            view! {
                <h4>"Finished trees for this n"</h4>
                <p data-testid="factor-tree-routes-summary">{summary}</p>
                <ul data-testid="factor-tree-routes">{items}</ul>
            }
        });
        let why = why_text(&t, sel);
        let tree_view = render_node(&t, 0, selected, 0);
        view! {
            <div class="lab-results">
                <p class="lab-note">"Click a node to select it. A composite leaf (orange ?) can be split; a prime leaf (green ✓) is final. Tab moves between nodes, Enter or Space selects."</p>
                <div style="overflow-x:auto;padding:10px 4px;">
                    <div
                        data-testid="factor-tree-tree"
                        data-n=n.to_string()
                        data-complete=if complete { "true" } else { "false" }
                        data-leaves=leaves_text.clone()
                        style="display:inline-flex;flex-direction:column;align-items:center;min-width:100%;"
                    >
                        {tree_view}
                    </div>
                </div>
                <p>
                    "Leaves, left to right: "
                    <strong data-testid="factor-tree-leaves">{leaves_text}</strong>
                    {format!(" ({open} composite {} left)", if open == 1 { "leaf" } else { "leaves" })}
                </p>
                {panel}
                {err}
                <div style="display:flex;gap:6px;margin:8px 0;">
                    <button type="button" data-testid="factor-tree-auto-all" on:click=do_auto_all>"Finish automatically"</button>
                    <button type="button" data-testid="factor-tree-reset" on:click=do_reset>"Start over"</button>
                </div>
                {result}
                {routes_view}
                <div data-testid="factor-tree-why">
                    <WhyPanel>
                        <p>{why}</p>
                    </WhyPanel>
                </div>
            </div>
        }
        .into_any()
    };

    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field">
                    <span>"Number n (2 to 1 000 000 000)"</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="factor-tree-n"
                        prop:value=move || n_text.get()
                        on:input=move |ev| set_n(event_target_value(&ev))
                        on:keydown=move |ev| {
                            let delta: i64 = match ev.key().as_str() {
                                "ArrowUp" => 1,
                                "ArrowDown" => -1,
                                _ => return,
                            };
                            ev.prevent_default();
                            let text = n_text.get_untracked();
                            let max = i64::try_from(MAX_FACTOR_N).unwrap_or(i64::MAX);
                            let cur = parse_lab_int(&text).unwrap_or(match overlong_sign(&text) {
                                Some(false) => max,
                                _ => 2,
                            });
                            set_n(cur.saturating_add(delta).clamp(2, max).to_string());
                        }
                    />
                </label>
            </div>
            {body}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_n_accepts_range_and_rejects_junk() {
        assert_eq!(parse_n("360"), Ok(360));
        assert_eq!(parse_n(" 2 "), Ok(2));
        assert_eq!(parse_n("1000000000"), Ok(MAX_FACTOR_N));
        for bad in [
            "",
            "abc",
            "1e3",
            "0",
            "1",
            "-5",
            "1000000001",
            "1.5",
            "12 3",
            "1234567890123456789012345",
            "-9223372036854775808",
        ] {
            assert!(parse_n(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn parse_a_messages() {
        assert_eq!(parse_a("6", 360), Ok(6));
        for bad in [
            "",
            "x",
            "0",
            "-2",
            "1",
            "360",
            "361",
            "7",
            "2.5",
            "99999999999999999999999",
        ] {
            assert!(parse_a(bad, 360).is_err(), "{bad:?}");
        }
        assert!(parse_a("5", 12).unwrap_err().contains("does not divide"));
        assert!(parse_a("99999999999999999999999", 12)
            .unwrap_err()
            .contains("larger"));
        assert!(parse_a("-99999999999999999999999", 12)
            .unwrap_err()
            .contains("negative"));
    }

    #[test]
    fn overlong_numbers_get_a_size_message() {
        assert!(parse_n("1234567890123456789012345")
            .unwrap_err()
            .contains("too many digits"));
        assert!(parse_n("+1234567890123456789012345")
            .unwrap_err()
            .contains("too many digits"));
        assert!(parse_n("-1234567890123456789012345")
            .unwrap_err()
            .contains("negative"));
        assert!(parse_n("abc").unwrap_err().contains("whole number"));
        assert!(parse_n("-").unwrap_err().contains("whole number"));
        assert_eq!(overlong_sign("12"), None);
        assert_eq!(overlong_sign("1.5"), None);
        assert_eq!(overlong_sign(""), None);
    }

    #[test]
    fn why_text_for_every_state() {
        for n in [2u64, 4, 12, 97, 360, 1024, 999_999_937, MAX_FACTOR_N] {
            let mut t = FactorTree::new(n).unwrap();
            for id in 0..t.nodes().len() {
                assert!(!why_text(&t, Some(id)).is_empty());
            }
            assert!(!why_text(&t, None).is_empty());
            assert!(!why_text(&t, Some(999)).is_empty());
            t.auto_all().unwrap();
            for id in 0..t.nodes().len() {
                assert!(!why_text(&t, Some(id)).is_empty());
            }
            assert!(why_text(&t, None).contains("Euclid"));
        }
    }

    #[test]
    fn factorisation_text() {
        assert_eq!(
            tex_factorisation(360, &[(2, 3), (3, 2), (5, 1)]),
            r"360 = 2^{3} \cdot 3^{2} \cdot 5"
        );
        assert_eq!(plain_factorisation(&[(2, 3), (3, 2), (5, 1)]), "2^3*3^2*5");
        assert_eq!(dot_join([2, 2, 3]), "2 · 2 · 3");
    }
}
