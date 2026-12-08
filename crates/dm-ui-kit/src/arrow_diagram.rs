//! `ArrowDiagram`: two or three columns of dots joined by arrows, for functions and relations
//! between sets. Coordinates are computed in Rust (pure helpers, unit tested); the widget is total.
//!
//! Labels are plain text (not TeX); long labels are shortened on screen and shown in full in the
//! `aria-label` and the `<title>`. Arrowheads are small polygons computed here, so they take the
//! colour of the arrow class in every browser. Arrows inside one column, or from the first to the
//! third column, are straight lines and may cross other nodes.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Width and height of the drawing (svg user units).
pub const DIAGRAM_W: f64 = 560.0;
pub const DIAGRAM_H: f64 = 320.0;
/// Radius of a node.
pub const NODE_R: f64 = 16.0;
const MARGIN_X: f64 = 140.0;
const STACK_TOP: f64 = 60.0;
const STACK_BOTTOM: f64 = 300.0;
const MAX_SPACING: f64 = 56.0;
/// Characters of a label shown before it is cut with an ellipsis.
pub const LABEL_MAX: usize = 12;

/// A node (dot) of one column.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrowNode {
    /// Shown as plain text (no TeX, no `$`).
    pub label_tex: String,
    /// Accessible name, also used in arrow labels.
    pub aria: String,
}

/// An arrow between two nodes; a node is `(column, index)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrow {
    pub from: (usize, usize),
    pub to: (usize, usize),
    /// CSS classes such as `hl`, `ok`, `bad` (may be empty).
    pub class: String,
}

/// Formats a coordinate; never prints `NaN` or `inf`.
pub fn fnum(v: f64) -> String {
    if v.is_finite() {
        format!("{v:.1}")
    } else {
        "0.0".to_string()
    }
}

/// Cuts a label to `max` characters, adding an ellipsis when it was longer.
pub fn truncate_label(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('\u{2026}');
        t
    }
}

/// Centre of node `idx` of a column with `count` nodes, in a diagram with `cols` columns.
/// Total: out-of-range `col`/`idx` are clamped; always finite.
pub fn node_center(cols: usize, col: usize, idx: usize, count: usize) -> (f64, f64) {
    let x = if cols <= 1 {
        DIAGRAM_W / 2.0
    } else {
        let col = col.min(cols - 1);
        MARGIN_X + col as f64 * (DIAGRAM_W - 2.0 * MARGIN_X) / (cols - 1) as f64
    };
    let count = count.max(1);
    let idx = idx.min(count - 1);
    let spacing = MAX_SPACING.min((STACK_BOTTOM - STACK_TOP) / count as f64);
    let mid = (STACK_TOP + STACK_BOTTOM) / 2.0;
    let y = mid + (idx as f64 - (count as f64 - 1.0) / 2.0) * spacing;
    (x, y)
}

/// Unit vector of `(dx, dy)`; the zero vector when the length is (almost) zero or not finite.
pub fn unit(dx: f64, dy: f64) -> (f64, f64) {
    let len = dx.hypot(dy);
    if len.is_finite() && len > 1e-9 {
        (dx / len, dy / len)
    } else {
        (0.0, 0.0)
    }
}

/// The start and end of an arrow from `a` to `b`, each pulled in by `r` (the node radius). When
/// the points are closer than `2r` (or equal) the arrow degenerates to the midpoint twice.
pub fn arrow_endpoints(a: (f64, f64), b: (f64, f64), r: f64) -> ((f64, f64), (f64, f64)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy);
    let r = if r.is_finite() { r.max(0.0) } else { 0.0 };
    if !d.is_finite() || d <= 2.0 * r || d < 1e-9 {
        let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        return if m.0.is_finite() && m.1.is_finite() {
            (m, m)
        } else {
            (a, a)
        };
    }
    let (ux, uy) = (dx / d, dy / d);
    ((a.0 + ux * r, a.1 + uy * r), (b.0 - ux * r, b.1 - uy * r))
}

/// The three corners of an arrowhead whose tip is `tip`, pointing along `dir` (unit vector).
/// A zero `dir` gives a head pointing right.
pub fn arrow_head(tip: (f64, f64), dir: (f64, f64), len: f64, half_width: f64) -> [(f64, f64); 3] {
    let dir = if dir.0 == 0.0 && dir.1 == 0.0 {
        (1.0, 0.0)
    } else {
        dir
    };
    let (px, py) = (-dir.1, dir.0);
    let base = (tip.0 - dir.0 * len, tip.1 - dir.1 * len);
    [
        tip,
        (base.0 + px * half_width, base.1 + py * half_width),
        (base.0 - px * half_width, base.1 - py * half_width),
    ]
}

/// The `points` attribute of a polygon.
pub fn points_attr(p: &[(f64, f64)]) -> String {
    p.iter()
        .map(|&(x, y)| format!("{},{}", fnum(x), fnum(y)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Joins the classes registered for `key`.
pub fn classes_for<K: PartialEq>(list: &[(K, String)], key: &K) -> String {
    list.iter()
        .filter(|(k, _)| k == key)
        .map(|(_, c)| c.as_str())
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Keyboard move between nodes: Up/Down inside a column, Left/Right to the neighbouring column
/// (the index is clamped to that column), Home/End to the first/last node of the column.
/// Clamped, no wrap; empty neighbour columns and unknown keys leave the position unchanged.
pub fn move_node(cur: (usize, usize), counts: &[usize], key: &str) -> (usize, usize) {
    let (c, i) = cur;
    let Some(&here) = counts.get(c) else {
        return cur;
    };
    if here == 0 {
        return cur;
    }
    let i = i.min(here - 1);
    match key {
        "ArrowUp" => (c, i.saturating_sub(1)),
        "ArrowDown" => (c, (i + 1).min(here - 1)),
        "Home" => (c, 0),
        "End" => (c, here - 1),
        "ArrowLeft" | "ArrowRight" => {
            let found = if key == "ArrowLeft" {
                (0..c).rev().find(|&k| counts[k] > 0)
            } else {
                (c + 1..counts.len()).find(|&k| counts[k] > 0)
            };
            match found {
                Some(nc) => (nc, i.min(counts[nc] - 1)),
                None => (c, i),
            }
        }
        _ => (c, i),
    }
}

/// Keeps the arrows whose two ends exist in columns of the given sizes, with their input index.
pub fn valid_arrows(counts: &[usize], arrows: &[Arrow]) -> Vec<(usize, Arrow)> {
    let ok = |(c, i): (usize, usize)| counts.get(c).is_some_and(|&n| i < n);
    arrows
        .iter()
        .enumerate()
        .filter(|(_, a)| ok(a.from) && ok(a.to))
        .map(|(k, a)| (k, a.clone()))
        .collect()
}

/// Two or three columns of dots with arrows between them. See the module docs.
#[component]
pub fn ArrowDiagram(
    columns: Vec<Vec<ArrowNode>>,
    #[prop(optional)] headings: Vec<String>,
    #[prop(into)] arrows: Signal<Vec<Arrow>>,
    #[prop(optional, into)] node_class: Signal<Vec<((usize, usize), String)>>,
    #[prop(optional, into)] on_node: Option<Callback<(usize, usize)>>,
    #[prop(optional, into)] testid: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let testid = if testid.is_empty() {
        "arrow-diagram".to_string()
    } else {
        testid
    };
    let label = if label.is_empty() {
        "Arrow diagram".to_string()
    } else {
        label
    };
    let counts: Vec<usize> = columns.iter().map(|c| c.len()).collect();
    let ncols = columns.len();
    let first = counts
        .iter()
        .position(|&n| n > 0)
        .map(|c| (c, 0))
        .unwrap_or((0, 0));
    let active = RwSignal::new(first);
    let interactive = on_node.is_some();
    let svg_role = if interactive && counts.iter().any(|&n| n > 0) {
        "group"
    } else {
        "img"
    };

    let aria_of: Vec<Vec<String>> = columns
        .iter()
        .map(|c| c.iter().map(|n| n.aria.clone()).collect())
        .collect();

    let heading_views = headings
        .iter()
        .take(ncols)
        .enumerate()
        .map(|(c, h)| {
            let (x, _) = node_center(ncols, c, 0, 1);
            view! {
                <text class="diagram-heading" x=fnum(x) y="28" text-anchor="middle">
                    {truncate_label(h, 24)}
                </text>
            }
        })
        .collect_view();

    // Focus the node `(c, i)` of the diagram that contains the event's target.
    let focus_node = |ev: &web_sys::KeyboardEvent, c: usize, i: usize| {
        let root = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("svg").ok().flatten());
        let sel = format!("[data-node=\"{c},{i}\"]");
        if let Some(Ok(Some(el))) = root.map(|r| r.query_selector(&sel)) {
            if let Ok(el) = el.dyn_into::<web_sys::SvgElement>() {
                let _ = el.focus();
            }
        }
    };

    let node_views = columns
        .iter()
        .enumerate()
        .flat_map(|(c, col)| {
            let count = col.len();
            col.iter()
                .enumerate()
                .map(|(i, node)| {
                    let (x, y) = node_center(ncols, c, i, count);
                    let (tx, ty, anchor) = if ncols >= 2 && c == 0 {
                        (x - NODE_R - 8.0, y + 5.0, "end")
                    } else if ncols >= 2 && c == ncols - 1 {
                        (x + NODE_R + 8.0, y + 5.0, "start")
                    } else {
                        (x, y + NODE_R + 16.0, "middle")
                    };
                    let counts = counts.clone();
                    let shown = truncate_label(&node.label_tex, LABEL_MAX);
                    let title = if node.aria.is_empty() {
                        node.label_tex.clone()
                    } else {
                        node.aria.clone()
                    };
                    let aria = node.aria.clone();
                    let role = if interactive {
                        "button"
                    } else {
                        "presentation"
                    };
                    let tab = move || {
                        if interactive {
                            Some(if active.get() == (c, i) { "0" } else { "-1" })
                        } else {
                            None
                        }
                    };
                    let cls = move || {
                        format!(
                            "diagram-node {}",
                            node_class.with(|l| classes_for(l, &(c, i)))
                        )
                    };
                    let activate = move || {
                        if let Some(cb) = on_node {
                            cb.run((c, i));
                        }
                    };
                    view! {
                        <g
                            class=cls
                            role=role
                            aria-label=aria
                            tabindex=tab
                            data-testid=format!("{}-node-{c}-{i}", testid)
                            data-node=format!("{c},{i}")
                            on:focus=move |_| active.set((c, i))
                            on:click=move |_| activate()
                            on:keydown=move |ev| {
                                if !interactive || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                                    return;
                                }
                                let key = ev.key();
                                match key.as_str() {
                                    "Enter" | " " => {
                                        ev.prevent_default();
                                        activate();
                                    }
                                    "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home"
                                    | "End" => {
                                        ev.prevent_default();
                                        let (nc, ni) = move_node((c, i), &counts, &key);
                                        active.set((nc, ni));
                                        focus_node(&ev, nc, ni);
                                    }
                                    _ => {}
                                }
                            }
                        >
                            <title>{title}</title>
                            <circle cx=fnum(x) cy=fnum(y) r=fnum(NODE_R) />
                            <text x=fnum(tx) y=fnum(ty) text-anchor=anchor>{shown}</text>
                        </g>
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect_view();

    let arrow_testid = testid.clone();
    let arrow_counts = counts.clone();
    let arrow_views = move || {
        let list = arrows.get();
        valid_arrows(&arrow_counts, &list)
            .into_iter()
            .map(|(k, a)| {
                let pos = |(c, i): (usize, usize)| node_center(ncols, c, i, arrow_counts[c]);
                let (p, q) = (pos(a.from), pos(a.to));
                let (s, e) = arrow_endpoints(p, q, NODE_R + 2.0);
                let dir = unit(e.0 - s.0, e.1 - s.1);
                let degenerate = s == e;
                let head = arrow_head(e, dir, 10.0, 5.0);
                let name = |(c, i): (usize, usize)| aria_of[c][i].clone();
                let aria = format!("from {} to {}", name(a.from), name(a.to));
                view! {
                    <g
                        class=format!("diagram-arrow {}", a.class)
                        role="img"
                        aria-label=aria
                        data-testid=format!("{}-arrow-{k}", arrow_testid)
                        data-from=format!("{},{}", a.from.0, a.from.1)
                        data-to=format!("{},{}", a.to.0, a.to.1)
                    >
                        <line x1=fnum(s.0) y1=fnum(s.1) x2=fnum(e.0) y2=fnum(e.1) />
                        {(!degenerate).then(|| view! {
                            <polygon class="diagram-head" points=points_attr(&head) />
                        })}
                    </g>
                }
            })
            .collect_view()
    };

    view! {
        <svg
            class="diagram arrow-diagram"
            data-testid=testid
            viewBox=format!("0 0 {} {}", DIAGRAM_W as i32, DIAGRAM_H as i32)
            role=svg_role
            aria-label=label
        >
            {heading_views}
            <g class="diagram-arrows">{arrow_views}</g>
            <g class="diagram-nodes">{node_views}</g>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finite(p: (f64, f64)) -> bool {
        p.0.is_finite() && p.1.is_finite()
    }

    #[test]
    fn node_center_inside_box_and_ordered() {
        for cols in 0..=4 {
            for col in 0..=5 {
                for count in 0..=40 {
                    for idx in [0, 1, count / 2, count, count + 7] {
                        let (x, y) = node_center(cols, col, idx, count);
                        assert!(finite((x, y)));
                        assert!(
                            x > 0.0 && x < DIAGRAM_W && y > 0.0 && y < DIAGRAM_H,
                            "{x} {y}"
                        );
                    }
                }
            }
        }
        let a = node_center(2, 0, 0, 3);
        let b = node_center(2, 0, 1, 3);
        let c = node_center(2, 0, 2, 3);
        assert!(a.1 < b.1 && b.1 < c.1);
        assert_eq!(a.0, b.0);
        assert!(node_center(2, 1, 0, 3).0 > a.0);
        assert!(node_center(3, 1, 0, 1).0 > node_center(3, 0, 0, 1).0);
        assert_eq!(node_center(1, 0, 0, 1).0, DIAGRAM_W / 2.0);
    }

    #[test]
    fn node_center_many_nodes_do_not_overlap_the_box() {
        let (_, first) = node_center(2, 0, 0, 1000);
        let (_, last) = node_center(2, 0, 999, 1000);
        assert!(first >= STACK_TOP - 1.0 && last <= STACK_BOTTOM + 1.0);
    }

    #[test]
    fn endpoints_are_shortened_and_total() {
        let (s, e) = arrow_endpoints((0.0, 0.0), (100.0, 0.0), 16.0);
        assert_eq!((s, e), ((16.0, 0.0), (84.0, 0.0)));
        let (s, e) = arrow_endpoints((0.0, 0.0), (0.0, 0.0), 16.0);
        assert_eq!(s, e);
        assert_eq!(s, (0.0, 0.0));
        let (s, e) = arrow_endpoints((5.0, 5.0), (5.0, 5.0), 0.0);
        assert_eq!((s, e), ((5.0, 5.0), (5.0, 5.0)));
        let (s, e) = arrow_endpoints((0.0, 0.0), (10.0, 0.0), 16.0);
        assert_eq!(s, e);
        assert_eq!(s, (5.0, 0.0));
        for r in [f64::NAN, f64::INFINITY, -3.0] {
            let (s, e) = arrow_endpoints((0.0, 0.0), (50.0, 50.0), r);
            assert!(finite(s) && finite(e));
        }
    }

    #[test]
    fn head_and_unit_are_finite() {
        assert_eq!(unit(0.0, 0.0), (0.0, 0.0));
        assert_eq!(unit(f64::NAN, 1.0), (0.0, 0.0));
        let h = arrow_head((10.0, 10.0), (0.0, 0.0), 10.0, 5.0);
        assert!(h.iter().all(|&p| finite(p)));
        assert_eq!(h[0], (10.0, 10.0));
        let pts = points_attr(&h);
        assert!(!pts.contains("NaN") && !pts.contains("inf"));
        assert_eq!(fnum(f64::NAN), "0.0");
        assert_eq!(fnum(f64::INFINITY), "0.0");
    }

    #[test]
    fn labels_truncate_by_chars() {
        assert_eq!(truncate_label("abc", 12), "abc");
        assert_eq!(truncate_label("", 12), "");
        let long = "\u{1F600}".repeat(20);
        let t = truncate_label(&long, 12);
        assert_eq!(t.chars().count(), 12);
        assert!(t.ends_with('\u{2026}'));
        assert_eq!(truncate_label("abcd", 0), "\u{2026}");
    }

    #[test]
    fn move_node_clamps_and_crosses_columns() {
        let counts = [3, 3];
        assert_eq!(move_node((0, 0), &counts, "ArrowUp"), (0, 0));
        assert_eq!(move_node((0, 0), &counts, "ArrowDown"), (0, 1));
        assert_eq!(move_node((0, 2), &counts, "ArrowDown"), (0, 2));
        assert_eq!(move_node((0, 1), &counts, "ArrowRight"), (1, 1));
        assert_eq!(move_node((1, 1), &counts, "ArrowRight"), (1, 1));
        assert_eq!(move_node((0, 1), &counts, "ArrowLeft"), (0, 1));
        assert_eq!(move_node((1, 2), &counts, "Home"), (1, 0));
        assert_eq!(move_node((1, 0), &counts, "End"), (1, 2));
        assert_eq!(move_node((0, 2), &[3, 1], "ArrowRight"), (1, 0));
        assert_eq!(move_node((0, 1), &[3, 0], "ArrowRight"), (0, 1));
        assert_eq!(move_node((0, 1), &[3, 0, 2], "ArrowRight"), (2, 1));
        assert_eq!(move_node((2, 1), &[3, 0, 2], "ArrowLeft"), (0, 1));
        assert_eq!(move_node((9, 9), &counts, "ArrowDown"), (9, 9));
        assert_eq!(move_node((0, 9), &counts, "x"), (0, 2));
        assert_eq!(move_node((0, 0), &[], "ArrowDown"), (0, 0));
        assert_eq!(move_node((0, 0), &[0], "ArrowDown"), (0, 0));
    }

    #[test]
    fn missing_nodes_are_skipped() {
        let arrow = |from, to| Arrow {
            from,
            to,
            class: String::new(),
        };
        let list = vec![
            arrow((0, 0), (1, 0)),
            arrow((0, 3), (1, 0)),
            arrow((0, 0), (2, 0)),
            arrow((1, 1), (0, 2)),
            arrow((usize::MAX, 0), (0, 0)),
        ];
        let kept = valid_arrows(&[3, 2], &list);
        assert_eq!(kept.iter().map(|(k, _)| *k).collect::<Vec<_>>(), vec![0, 3]);
        assert!(valid_arrows(&[], &list).is_empty());
        assert!(valid_arrows(&[3, 2], &[]).is_empty());
    }

    #[test]
    fn class_lookup_joins_matches() {
        let l = vec![
            ((0, 0), "hl".to_string()),
            ((1, 0), "ok".to_string()),
            ((0, 0), "bad".to_string()),
        ];
        assert_eq!(classes_for(&l, &(0, 0)), "hl bad");
        assert_eq!(classes_for(&l, &(5, 5)), "");
    }
}
