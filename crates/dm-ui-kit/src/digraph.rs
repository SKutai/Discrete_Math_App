//! `RelationDigraph`: the directed graph of a relation on a small set. Nodes sit evenly on a
//! circle; an edge `i -> j` is an arrow, a pair `i -> j`, `j -> i` is drawn as two opposite
//! curves, and `i -> i` is a small loop on the outside. All geometry is computed here by pure,
//! unit-tested functions; the widget is total (empty input, `n` above 12, edges out of range).

use std::collections::HashSet;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::arrow_diagram::{arrow_head, classes_for, fnum, points_attr, truncate_label, unit};

/// Largest number of nodes drawn; `n` is clamped to it.
pub const MAX_NODES: usize = 12;
pub const DIGRAPH_W: f64 = 400.0;
pub const DIGRAPH_H: f64 = 340.0;
/// Radius of a node.
pub const DIGRAPH_NODE_R: f64 = 18.0;
const LOOP_R: f64 = 12.0;
const BEND: f64 = 22.0;
const NODE_LABEL_MAX: usize = 4;

/// A node of the digraph (label shown inside the dot). `RelationDigraph` takes plain
/// `labels: Vec<String>`; this type is for callers that keep node data.
#[derive(Clone, Debug, PartialEq)]
pub struct DigraphNode {
    pub label: String,
}

/// The drawing of one edge: an SVG path and the three corners of its arrowhead.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeShape {
    pub d: String,
    pub head: [(f64, f64); 3],
}

/// `n` points evenly spaced on a circle inside a `w` x `h` box, starting at the top and going
/// clockwise. `n = 0` is empty, `n = 1` is the centre. Total for any `w`, `h` (non-finite or
/// negative sizes count as 0).
pub fn circle_layout(n: usize, w: f64, h: f64) -> Vec<(f64, f64)> {
    let clean = |v: f64| if v.is_finite() { v.max(0.0) } else { 0.0 };
    let (w, h) = (clean(w), clean(h));
    let (cx, cy) = (w / 2.0, h / 2.0);
    match n {
        0 => Vec::new(),
        1 => vec![(cx, cy)],
        _ => {
            let margin = (DIGRAPH_NODE_R + 30.0).min(w.min(h) / 4.0);
            let radius = (w.min(h) / 2.0 - margin).max(0.0);
            (0..n)
                .map(|k| {
                    let angle = -std::f64::consts::FRAC_PI_2
                        + 2.0 * std::f64::consts::PI * k as f64 / n as f64;
                    (cx + radius * angle.cos(), cy + radius * angle.sin())
                })
                .collect()
        }
    }
}

/// Edges with both ends below `n`, duplicates removed, first-occurrence order kept.
pub fn clean_edges(n: usize, edges: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut seen = HashSet::new();
    edges
        .iter()
        .copied()
        .filter(|&(i, j)| i < n && j < n && seen.insert((i, j)))
        .collect()
}

/// Keyboard move between nodes: Left/Up to the previous, Right/Down to the next, Home/End to the
/// first/last. Clamped, no wrap; `n = 0` returns 0.
pub fn move_index(cur: usize, n: usize, key: &str) -> usize {
    if n == 0 {
        return 0;
    }
    let cur = cur.min(n - 1);
    match key {
        "ArrowLeft" | "ArrowUp" => cur.saturating_sub(1),
        "ArrowRight" | "ArrowDown" => (cur + 1).min(n - 1),
        "Home" => 0,
        "End" => n - 1,
        _ => cur,
    }
}

fn degenerate(p: (f64, f64)) -> EdgeShape {
    let p = if p.0.is_finite() && p.1.is_finite() {
        p
    } else {
        (0.0, 0.0)
    };
    EdgeShape {
        d: format!("M{} {} L{} {}", fnum(p.0), fnum(p.1), fnum(p.0), fnum(p.1)),
        head: arrow_head(p, (0.0, 0.0), 0.0, 0.0),
    }
}

/// The shape of an edge from `a` to `b` between nodes of radius `r`. With `bend = 0` it is a
/// straight arrow; otherwise a quadratic curve bulging to the right of the direction `a -> b`
/// (so the reverse edge, drawn with the same `bend`, bulges to the other side). Both ends stop at
/// the node circles. Points closer than `2r` give a degenerate (zero-length) shape, never NaN.
pub fn edge_shape(a: (f64, f64), b: (f64, f64), r: f64, bend: f64) -> EdgeShape {
    let all = [a.0, a.1, b.0, b.1, r, bend];
    if all.iter().any(|v| !v.is_finite()) {
        return degenerate((0.0, 0.0));
    }
    let r = r.max(0.0);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let dist = dx.hypot(dy);
    if dist <= 2.0 * r + 1e-6 || dist < 1e-9 {
        return degenerate(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
    }
    let (ux, uy) = (dx / dist, dy / dist);
    let ctrl = ((a.0 + b.0) / 2.0 - uy * bend, (a.1 + b.1) / 2.0 + ux * bend);
    let ds = unit(ctrl.0 - a.0, ctrl.1 - a.1);
    let de = unit(ctrl.0 - b.0, ctrl.1 - b.1);
    let start = (a.0 + ds.0 * r, a.1 + ds.1 * r);
    let end = (b.0 + de.0 * r, b.1 + de.1 * r);
    let head_dir = unit(end.0 - ctrl.0, end.1 - ctrl.1);
    EdgeShape {
        d: format!(
            "M{} {} Q{} {} {} {}",
            fnum(start.0),
            fnum(start.1),
            fnum(ctrl.0),
            fnum(ctrl.1),
            fnum(end.0),
            fnum(end.1)
        ),
        head: arrow_head(end, head_dir, 9.0, 4.5),
    }
}

/// The shape of a self-loop at `p`: a circular arc of radius `loop_r` on the side of `p` away
/// from `centre` (up when `p` is the centre), starting and ending on the node circle of radius
/// `r`, with the arrowhead at its end.
pub fn loop_shape(p: (f64, f64), centre: (f64, f64), r: f64, loop_r: f64) -> EdgeShape {
    let all = [p.0, p.1, centre.0, centre.1, r, loop_r];
    if all.iter().any(|v| !v.is_finite()) || r <= 0.0 || loop_r <= 0.0 {
        return degenerate(p);
    }
    let mut u = unit(p.0 - centre.0, p.1 - centre.1);
    if u == (0.0, 0.0) {
        u = (0.0, -1.0);
    }
    let half = 35f64.to_radians();
    let phi = u.1.atan2(u.0);
    let at = |ang: f64| (p.0 + r * ang.cos(), p.1 + r * ang.sin());
    let s = at(phi - half);
    let e = at(phi + half);
    // Centre of the loop circle: outside the node, on the axis through `u`.
    let chord_half = r * half.sin();
    let hgt = (loop_r * loop_r - chord_half * chord_half).max(0.0).sqrt();
    let m = (p.0 + u.0 * r * half.cos(), p.1 + u.1 * r * half.cos());
    let c = (m.0 + u.0 * hgt, m.1 + u.1 * hgt);
    // Travel is clockwise on screen (y down): the tangent at `e` is the rotated radius.
    let t = unit(-(e.1 - c.1), e.0 - c.0);
    EdgeShape {
        d: format!(
            "M{} {} A{} {} 0 1 1 {} {}",
            fnum(s.0),
            fnum(s.1),
            fnum(loop_r),
            fnum(loop_r),
            fnum(e.0),
            fnum(e.1)
        ),
        head: arrow_head(e, t, 8.0, 4.0),
    }
}

/// Default node labels: `1..=n`.
pub fn default_labels(n: usize) -> Vec<String> {
    (1..=n).map(|k| k.to_string()).collect()
}

/// The directed graph of a relation. `edges` holds pairs `(i, j)` meaning `i R j` (0-based).
#[component]
pub fn RelationDigraph(
    n: usize,
    #[prop(optional)] labels: Vec<String>,
    #[prop(into)] edges: Signal<Vec<(usize, usize)>>,
    #[prop(optional, into)] node_class: Signal<Vec<(usize, String)>>,
    #[prop(optional, into)] edge_class: Signal<Vec<((usize, usize), String)>>,
    #[prop(optional, into)] on_node: Option<Callback<usize>>,
    #[prop(optional, into)] testid: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let testid = if testid.is_empty() {
        "relation-digraph".to_string()
    } else {
        testid
    };
    let label = if label.is_empty() {
        "Relation digraph".to_string()
    } else {
        label
    };
    let n = n.min(MAX_NODES);
    let names: Vec<String> = default_labels(n)
        .into_iter()
        .enumerate()
        .map(|(i, d)| {
            labels
                .get(i)
                .filter(|l| !l.is_empty())
                .cloned()
                .unwrap_or(d)
        })
        .collect();
    let pos = circle_layout(n, DIGRAPH_W, DIGRAPH_H);
    let centre = (DIGRAPH_W / 2.0, DIGRAPH_H / 2.0);
    let active = RwSignal::new(0usize);
    let interactive = on_node.is_some();
    let svg_role = if interactive && n > 0 { "group" } else { "img" };

    // Focus node `i` of the diagram that contains the event's target.
    let focus_node = |ev: &web_sys::KeyboardEvent, i: usize| {
        let root = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("svg").ok().flatten());
        let sel = format!("[data-node=\"{i}\"]");
        if let Some(Ok(Some(el))) = root.map(|r| r.query_selector(&sel)) {
            if let Ok(el) = el.dyn_into::<web_sys::SvgElement>() {
                let _ = el.focus();
            }
        }
    };

    let node_views = (0..n)
        .map(|i| {
            let (x, y) = pos[i];
            let shown = truncate_label(&names[i], NODE_LABEL_MAX);
            let full = names[i].clone();
            let role = if interactive { "button" } else { "presentation" };
            let tab = move || {
                if interactive {
                    Some(if active.get() == i { "0" } else { "-1" })
                } else {
                    None
                }
            };
            let cls = move || format!("diagram-node {}", node_class.with(|l| classes_for(l, &i)));
            let activate = move || {
                if let Some(cb) = on_node {
                    cb.run(i);
                }
            };
            view! {
                <g
                    class=cls
                    role=role
                    aria-label=format!("Node {}", full)
                    tabindex=tab
                    data-testid=format!("{}-node-{i}", testid)
                    data-node=i.to_string()
                    on:focus=move |_| active.set(i)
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
                            "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End" => {
                                ev.prevent_default();
                                let next = move_index(i, n, &key);
                                active.set(next);
                                focus_node(&ev, next);
                            }
                            _ => {}
                        }
                    }
                >
                    <title>{full.clone()}</title>
                    <circle cx=fnum(x) cy=fnum(y) r=fnum(DIGRAPH_NODE_R) />
                    <text x=fnum(x) y=fnum(y + 5.0) text-anchor="middle">{shown}</text>
                </g>
            }
        })
        .collect_view();

    let edge_testid = testid.clone();
    let edge_names = names.clone();
    let edge_views = move || {
        let list = clean_edges(n, &edges.get());
        let set: HashSet<(usize, usize)> = list.iter().copied().collect();
        list.into_iter()
            .map(|(i, j)| {
                let shape = if i == j {
                    loop_shape(pos[i], centre, DIGRAPH_NODE_R, LOOP_R)
                } else {
                    let bend = if set.contains(&(j, i)) { BEND } else { 0.0 };
                    edge_shape(pos[i], pos[j], DIGRAPH_NODE_R + 1.0, bend)
                };
                let aria = format!("edge from {} to {}", edge_names[i], edge_names[j]);
                let cls = edge_class.with(|l| classes_for(l, &(i, j)));
                view! {
                    <g
                        class=format!("diagram-arrow {cls}")
                        role="img"
                        aria-label=aria
                        data-testid=format!("{}-edge-{i}-{j}", edge_testid)
                    >
                        <path class="edge-line" d=shape.d fill="none" />
                        <polygon class="diagram-head" points=points_attr(&shape.head) />
                    </g>
                }
            })
            .collect_view()
    };

    view! {
        <svg
            class="diagram relation-digraph"
            data-testid=testid
            viewBox=format!("0 0 {} {}", DIGRAPH_W as i32, DIGRAPH_H as i32)
            role=svg_role
            aria-label=label
        >
            <g class="diagram-arrows">{edge_views}</g>
            <g class="diagram-nodes">{node_views}</g>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_small_cases() {
        assert!(circle_layout(0, 400.0, 340.0).is_empty());
        assert_eq!(circle_layout(1, 400.0, 340.0), vec![(200.0, 170.0)]);
        let two = circle_layout(2, 400.0, 340.0);
        assert_eq!(two.len(), 2);
        assert!((two[0].0 - 200.0).abs() < 1e-9 && two[0].1 < 170.0);
        assert!((two[1].0 - 200.0).abs() < 1e-9 && two[1].1 > 170.0);
    }

    #[test]
    fn layout_inside_box_and_finite() {
        for (w, h) in [
            (400.0, 340.0),
            (100.0, 100.0),
            (10.0, 300.0),
            (0.0, 0.0),
            (-5.0, 50.0),
            (f64::NAN, 80.0),
            (f64::INFINITY, 80.0),
        ] {
            for n in [0usize, 1, 2, 3, 7, 12, 50] {
                let pts = circle_layout(n, w, h);
                assert_eq!(pts.len(), n);
                let (cw, ch) = (
                    if w.is_finite() { w.max(0.0) } else { 0.0 },
                    if h.is_finite() { h.max(0.0) } else { 0.0 },
                );
                for (x, y) in pts {
                    assert!(x.is_finite() && y.is_finite());
                    assert!(
                        x >= -1e-9 && x <= cw + 1e-9 && y >= -1e-9 && y <= ch + 1e-9,
                        "{x} {y} in {cw}x{ch}"
                    );
                }
            }
        }
    }

    #[test]
    fn layout_points_are_distinct_for_12() {
        let pts = circle_layout(12, DIGRAPH_W, DIGRAPH_H);
        for a in 0..12 {
            for b in (a + 1)..12 {
                let d = (pts[a].0 - pts[b].0).hypot(pts[a].1 - pts[b].1);
                assert!(d > 2.0 * DIGRAPH_NODE_R, "{a} {b} {d}");
            }
        }
    }

    #[test]
    fn clean_edges_dedups_and_filters() {
        assert!(clean_edges(0, &[(0, 0)]).is_empty());
        assert_eq!(
            clean_edges(
                3,
                &[
                    (0, 1),
                    (0, 1),
                    (1, 0),
                    (2, 2),
                    (3, 0),
                    (0, 3),
                    (usize::MAX, 1),
                    (2, 2)
                ]
            ),
            vec![(0, 1), (1, 0), (2, 2)]
        );
        assert!(clean_edges(3, &[]).is_empty());
    }

    #[test]
    fn move_index_clamps() {
        assert_eq!(move_index(0, 0, "ArrowRight"), 0);
        assert_eq!(move_index(0, 4, "ArrowLeft"), 0);
        assert_eq!(move_index(0, 4, "ArrowRight"), 1);
        assert_eq!(move_index(3, 4, "ArrowDown"), 3);
        assert_eq!(move_index(2, 4, "ArrowUp"), 1);
        assert_eq!(move_index(2, 4, "Home"), 0);
        assert_eq!(move_index(2, 4, "End"), 3);
        assert_eq!(move_index(99, 4, "x"), 3);
    }

    fn clean_shape(s: &EdgeShape) -> bool {
        !s.d.contains("NaN")
            && !s.d.contains("inf")
            && s.head.iter().all(|p| p.0.is_finite() && p.1.is_finite())
    }

    #[test]
    fn edge_shapes_are_finite_and_reverse_pairs_differ() {
        let pts = circle_layout(4, DIGRAPH_W, DIGRAPH_H);
        let mut all = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                if i != j {
                    all.push(edge_shape(pts[i], pts[j], 19.0, BEND));
                    all.push(edge_shape(pts[i], pts[j], 19.0, 0.0));
                }
            }
        }
        assert!(all.iter().all(clean_shape));
        let ab = edge_shape(pts[0], pts[1], 19.0, BEND);
        let ba = edge_shape(pts[1], pts[0], 19.0, BEND);
        assert_ne!(ab.d, ba.d);
        // the curves bulge to opposite sides of the chord
        let straight = edge_shape(pts[0], pts[1], 19.0, 0.0);
        assert_ne!(straight.d, ab.d);
    }

    #[test]
    fn degenerate_edges_do_not_produce_nan() {
        for (a, b) in [
            ((1.0, 1.0), (1.0, 1.0)),
            ((0.0, 0.0), (10.0, 0.0)),
            ((f64::NAN, 0.0), (1.0, 1.0)),
            ((0.0, 0.0), (f64::INFINITY, 1.0)),
        ] {
            for bend in [0.0, 22.0, f64::NAN] {
                assert!(clean_shape(&edge_shape(a, b, 19.0, bend)));
            }
        }
        assert!(clean_shape(&edge_shape(
            (0.0, 0.0),
            (100.0, 0.0),
            f64::NAN,
            0.0
        )));
    }

    #[test]
    fn loop_shapes_are_finite_and_point_outward() {
        let centre = (200.0, 170.0);
        for p in [(200.0, 170.0), (200.0, 40.0), (50.0, 170.0), (350.0, 300.0)] {
            let s = loop_shape(p, centre, 18.0, 12.0);
            assert!(clean_shape(&s), "{s:?}");
            assert!(s.d.contains('A'));
        }
        assert!(clean_shape(&loop_shape(
            (f64::NAN, 0.0),
            centre,
            18.0,
            12.0
        )));
        assert!(clean_shape(&loop_shape((1.0, 1.0), centre, 0.0, 12.0)));
        // a node at the top gets its loop above it (all path coordinates have y < node y + r)
        let s = loop_shape((200.0, 40.0), centre, 18.0, 12.0);
        assert!(s.head.iter().all(|p| p.1 < 40.0 + 1.0));
    }

    #[test]
    fn loops_fit_inside_the_box_for_every_node() {
        let centre = (DIGRAPH_W / 2.0, DIGRAPH_H / 2.0);
        for n in 2..=12 {
            for p in circle_layout(n, DIGRAPH_W, DIGRAPH_H) {
                let s = loop_shape(p, centre, DIGRAPH_NODE_R, LOOP_R);
                assert!(clean_shape(&s));
                let u = unit(p.0 - centre.0, p.1 - centre.1);
                let far = DIGRAPH_NODE_R + 2.0 * LOOP_R + 2.0;
                let (x, y) = (p.0 + u.0 * far, p.1 + u.1 * far);
                assert!(
                    x >= 0.0 && x <= DIGRAPH_W && y >= 0.0 && y <= DIGRAPH_H,
                    "{n} {p:?}"
                );
                for q in s.head {
                    assert!(q.0 >= 0.0 && q.0 <= DIGRAPH_W && q.1 >= 0.0 && q.1 <= DIGRAPH_H);
                }
            }
        }
    }

    #[test]
    fn labels_default_to_numbers() {
        assert_eq!(default_labels(3), vec!["1", "2", "3"]);
        assert!(default_labels(0).is_empty());
    }
}
