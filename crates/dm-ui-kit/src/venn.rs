//! `VennSvg`: a Venn diagram of two or three sets inside a universe box, with every region
//! shadeable and (optionally) clickable. Geometry is computed in Rust (pure helpers, unit
//! tested); the widget is total.
//!
//! A region is identified by its membership bitmask: bit `i` is set when the element is in set
//! `i` (set 0 is bit 0, value 1; set 1 is value 2; set 2 is value 4). Mask `0` is the region
//! outside every set (the universe box minus the circles). Region shapes are `<rect>`s clipped
//! by SVG `clipPath`s (a circle for "in set i", the box minus the circle for "not in set i"),
//! so no path intersections are computed by hand.
//!
//! Labels are plain text (not TeX); long labels are shortened on screen (8 characters) and shown
//! in full in the `aria-label`s and `<title>`s.

use std::sync::atomic::{AtomicUsize, Ordering};

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::arrow_diagram::{fnum, truncate_label};

/// Width and height of the drawing (svg user units).
pub const VENN_W: f64 = 560.0;
pub const VENN_H: f64 = 320.0;
/// The universe box: `(x0, y0, x1, y1)`.
pub const VENN_BOX: (f64, f64, f64, f64) = (8.0, 8.0, 552.0, 312.0);
/// Characters of a set label (or the universe label) shown before it is cut with an ellipsis.
pub const VENN_LABEL_MAX: usize = 8;

/// Number of sets drawn for a request of `n`: always 2 or 3.
pub fn set_count(n: usize) -> usize {
    n.clamp(2, 3)
}

/// The circles `(cx, cy, r)` of the layout for `n` sets (`n` is clamped to 2..=3).
pub fn venn_circles(n: usize) -> Vec<(f64, f64, f64)> {
    if set_count(n) == 2 {
        vec![(210.0, 160.0, 100.0), (350.0, 160.0, 100.0)]
    } else {
        vec![
            (230.0, 125.0, 85.0),
            (330.0, 125.0, 85.0),
            (280.0, 208.0, 85.0),
        ]
    }
}

/// All region masks `0..2^n` in increasing order (`n` is clamped to 2..=3, so 4 or 8 masks).
pub fn region_masks(n: usize) -> Vec<u8> {
    (0..(1u16 << set_count(n))).map(|m| m as u8).collect()
}

/// The mask of an element given its memberships: bit `i` is set when `memberships[i]` is true.
/// Only the first `n` (clamped to 2..=3) entries count; missing entries are false.
pub fn mask_of(n: usize, memberships: &[bool]) -> u8 {
    (0..set_count(n))
        .filter(|&i| memberships.get(i).copied().unwrap_or(false))
        .fold(0u8, |m, i| m | (1 << i))
}

/// The labels actually used: at most 3, padded to at least 2, and a blank label becomes the
/// default `A`, `B`, `C` (the next unused one when the slot's own default is already a label).
pub fn normalize_labels(labels: &[String]) -> Vec<String> {
    let n = set_count(labels.len());
    let given: Vec<Option<String>> = (0..n)
        .map(|i| {
            labels
                .get(i)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
        .collect();
    let mut out: Vec<String> = Vec::with_capacity(n);
    for (i, g) in given.iter().enumerate() {
        out.push(match g {
            Some(s) => s.clone(),
            None => {
                // The default for this slot, unless a given or earlier label already uses it.
                let taken =
                    |d: &str| given.iter().flatten().any(|s| s == d) || out.iter().any(|s| s == d);
                let pick = std::iter::once(["A", "B", "C"][i])
                    .chain(["A", "B", "C"])
                    .find(|d| !taken(d))
                    .unwrap_or(["A", "B", "C"][i]);
                pick.to_string()
            }
        });
    }
    out
}

/// Spoken name of a region, built from the full labels: `in A and B, not C`, `in A, B and C`,
/// `outside A, B and C` for mask 0. Bits of `mask` beyond the number of sets are ignored.
pub fn region_name(labels: &[String], mask: u8) -> String {
    let labels = normalize_labels(labels);
    let n = labels.len();
    let inside: Vec<&str> = (0..n)
        .filter(|&i| mask >> i & 1 == 1)
        .map(|i| labels[i].as_str())
        .collect();
    let outside: Vec<String> = (0..n)
        .filter(|&i| mask >> i & 1 == 0)
        .map(|i| format!("not {}", labels[i]))
        .collect();
    let list = |v: &[&str]| match v {
        [] => String::new(),
        [a] => a.to_string(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    };
    if inside.is_empty() {
        let all: Vec<&str> = labels.iter().map(String::as_str).collect();
        format!("outside {}", list(&all))
    } else if outside.is_empty() {
        format!("in {}", list(&inside))
    } else {
        format!("in {}, {}", list(&inside), outside.join(", "))
    }
}

/// A point inside region `mask`, where the focus ring is drawn. Always inside the box and finite.
/// `n` is clamped to 2..=3; a mask outside `0..2^n` gives the position of mask 0.
pub fn region_label_pos(n: usize, mask: u8) -> (f64, f64) {
    let n = set_count(n);
    let mask = if u16::from(mask) < (1 << n) { mask } else { 0 };
    if n == 2 {
        match mask {
            1 => (160.0, 160.0),
            2 => (400.0, 160.0),
            3 => (280.0, 160.0),
            _ => (60.0, 280.0),
        }
    } else {
        match mask {
            1 => (195.0, 105.0),
            2 => (365.0, 105.0),
            3 => (280.0, 85.0),
            4 => (280.0, 255.0),
            5 => (237.0, 185.0),
            6 => (323.0, 185.0),
            7 => (280.0, 152.0),
            _ => (60.0, 280.0),
        }
    }
}

/// The region that contains the point `(x, y)` of the drawing (mask 0 for outside every circle,
/// including points outside the box and non-finite coordinates).
pub fn point_mask(n: usize, x: f64, y: f64) -> u8 {
    if !x.is_finite() || !y.is_finite() {
        return 0;
    }
    venn_circles(n)
        .iter()
        .enumerate()
        .filter(|(_, &(cx, cy, r))| (x - cx).hypot(y - cy) < r)
        .fold(0u8, |m, (i, _)| m | (1 << i))
}

/// Keyboard move between regions, in mask order: Left/Up previous, Right/Down next, Home first,
/// End last. Clamped, no wrap; an out-of-range `cur` is first clamped; unknown keys keep `cur`.
pub fn move_mask(n: usize, cur: u8, key: &str) -> u8 {
    let last = ((1u16 << set_count(n)) - 1) as u8;
    let cur = cur.min(last);
    match key {
        "ArrowLeft" | "ArrowUp" => cur.saturating_sub(1),
        "ArrowRight" | "ArrowDown" => (cur + 1).min(last),
        "Home" => 0,
        "End" => last,
        _ => cur,
    }
}

/// The shading classes of a region: the tokens `hl`, `ok`, `bad` registered for `mask`, each at
/// most once, in that order. Other class names and masks outside `0..2^n` are ignored.
pub fn shade_class(n: usize, list: &[(u8, String)], mask: u8) -> String {
    if u16::from(mask) >= (1 << set_count(n)) {
        return String::new();
    }
    let tokens: Vec<&str> = list
        .iter()
        .filter(|(m, _)| *m == mask)
        .flat_map(|(_, c)| c.split_whitespace())
        .collect();
    ["hl", "ok", "bad"]
        .into_iter()
        .filter(|c| tokens.contains(c))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The chain of clips of region `mask`: `(set index, inside)` for every set, in order.
pub fn region_clips(n: usize, mask: u8) -> Vec<(usize, bool)> {
    (0..set_count(n)).map(|i| (i, mask >> i & 1 == 1)).collect()
}

/// `testid` reduced to characters that are safe inside an element id.
pub fn safe_id(testid: &str) -> String {
    let s: String = testid
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    if s.is_empty() {
        "venn".to_string()
    } else {
        s
    }
}

fn clip_id(safe: &str, i: usize, inside: bool) -> String {
    format!("{safe}-clip-{}-{i}", if inside { "in" } else { "out" })
}

/// Path of a circle (two half arcs).
fn circle_path(cx: f64, cy: f64, r: f64) -> String {
    format!(
        "M{} {}A{} {} 0 1 0 {} {}A{} {} 0 1 0 {} {}Z",
        fnum(cx - r),
        fnum(cy),
        fnum(r),
        fnum(r),
        fnum(cx + r),
        fnum(cy),
        fnum(r),
        fnum(r),
        fnum(cx - r),
        fnum(cy)
    )
}

/// Path of the universe box.
fn box_path() -> String {
    let (x0, y0, x1, y1) = VENN_BOX;
    format!(
        "M{} {}H{}V{}H{}Z",
        fnum(x0),
        fnum(y0),
        fnum(x1),
        fnum(y1),
        fnum(x0)
    )
}

/// Positions and anchors of the set labels, outside the circles.
fn set_label_pos(n: usize, i: usize) -> (f64, f64) {
    if set_count(n) == 2 {
        [(160.0, 44.0), (400.0, 44.0)][i.min(1)]
    } else {
        [(185.0, 30.0), (375.0, 30.0), (385.0, 292.0)][i.min(2)]
    }
}

/// A Venn diagram of two or three sets. See the module docs.
#[component]
pub fn VennSvg(
    sets: Vec<String>,
    #[prop(optional, into)] universe_label: String,
    #[prop(optional, into)] shade: Signal<Vec<(u8, String)>>,
    #[prop(optional, into)] on_region: Option<Callback<u8>>,
    #[prop(optional, into)] testid: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let testid = if testid.is_empty() {
        "venn".to_string()
    } else {
        testid
    };
    let label = if label.is_empty() {
        "Venn diagram".to_string()
    } else {
        label
    };
    let universe = if universe_label.trim().is_empty() {
        "U".to_string()
    } else {
        universe_label.trim().to_string()
    };
    let labels = normalize_labels(&sets);
    let n = labels.len();
    static NEXT_VENN: AtomicUsize = AtomicUsize::new(0);
    // A per-instance suffix keeps clipPath ids unique even when two diagrams share a testid.
    let safe = format!(
        "{}-{}",
        safe_id(&testid),
        NEXT_VENN.fetch_add(1, Ordering::Relaxed)
    );
    let interactive = on_region.is_some();
    let active = RwSignal::new(0u8);
    let (bx0, by0, bx1, by1) = VENN_BOX;
    let circles = venn_circles(n);

    // clipPaths: a circle for "in set i", the box minus the circle for "not in set i".
    let defs = circles
        .iter()
        .enumerate()
        .flat_map(|(i, &(cx, cy, r))| {
            let inside = view! {
                <clipPath id=clip_id(&safe, i, true)>
                    <path d=circle_path(cx, cy, r) />
                </clipPath>
            };
            let outside = view! {
                <clipPath id=clip_id(&safe, i, false)>
                    <path
                        d=format!("{}{}", box_path(), circle_path(cx, cy, r))
                        clip-rule="evenodd"
                    />
                </clipPath>
            };
            [inside.into_any(), outside.into_any()]
        })
        .collect_view();

    let focus_region = |ev: &web_sys::KeyboardEvent, m: u8| {
        let root = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("svg").ok().flatten());
        let sel = format!("[data-mask=\"{m}\"]");
        if let Some(Ok(Some(el))) = root.map(|r| r.query_selector(&sel)) {
            if let Ok(el) = el.dyn_into::<web_sys::SvgElement>() {
                let _ = el.focus();
            }
        }
    };

    let region_views = region_masks(n)
        .into_iter()
        .map(|mask| {
            let name = region_name(&labels, mask);
            let (lx, ly) = region_label_pos(n, mask);
            let mut shape: AnyView = view! {
                <rect
                    class="venn-shape"
                    x=fnum(bx0)
                    y=fnum(by0)
                    width=fnum(bx1 - bx0)
                    height=fnum(by1 - by0)
                />
            }
            .into_any();
            for (i, inside) in region_clips(n, mask).into_iter().rev() {
                shape = view! {
                    <g clip-path=format!("url(#{})", clip_id(&safe, i, inside))>{shape}</g>
                }
                .into_any();
            }
            let role = if interactive { "button" } else { "presentation" };
            let tab = move || {
                if interactive {
                    Some(if active.get() == mask { "0" } else { "-1" })
                } else {
                    None
                }
            };
            let cls = move || format!("venn-region {}", shade.with(|l| shade_class(n, l, mask)));
            let pressed = move || {
                if interactive {
                    Some(if shade.with(|l| shade_class(n, l, mask)).is_empty() {
                        "false"
                    } else {
                        "true"
                    })
                } else {
                    None
                }
            };
            let activate = move || {
                if let Some(cb) = on_region {
                    cb.run(mask);
                }
            };
            view! {
                <g
                    class=cls
                    role=role
                    aria-label=name.clone()
                    tabindex=tab
                    data-testid=format!("{}-region-{mask}", testid)
                    data-mask=mask.to_string()
                    aria-pressed=pressed
                    on:click=move |_| {
                        if interactive {
                            active.set(mask);
                        }
                        activate();
                    }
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
                                let next = move_mask(n, mask, &key);
                                active.set(next);
                                focus_region(&ev, next);
                            }
                            _ => {}
                        }
                    }
                >
                    <title>{name.clone()}</title>
                    {shape}
                    <circle class="venn-focus-ring" cx=fnum(lx) cy=fnum(ly) r="14" />
                </g>
            }
        })
        .collect_view();

    let outline_views = circles
        .iter()
        .enumerate()
        .map(|(i, &(cx, cy, r))| {
            let (tx, ty) = set_label_pos(n, i);
            view! {
                <circle
                    class="venn-outline"
                    cx=fnum(cx)
                    cy=fnum(cy)
                    r=fnum(r)
                    data-testid=format!("{}-set-{i}", testid)
                    data-set=i.to_string()
                >
                    <title>{labels[i].clone()}</title>
                </circle>
                <g>
                    <title>{labels[i].clone()}</title>
                    <text class="venn-set-label" x=fnum(tx) y=fnum(ty) text-anchor="middle">
                        {truncate_label(&labels[i], VENN_LABEL_MAX)}
                    </text>
                </g>
            }
        })
        .collect_view();

    let svg_role = if interactive { "group" } else { "img" };
    view! {
        <svg
            class="diagram venn"
            data-testid=testid.clone()
            viewBox=format!("0 0 {} {}", VENN_W as i32, VENN_H as i32)
            role=svg_role
            aria-label=label
        >
            <defs>{defs}</defs>
            <g class="venn-regions">{region_views}</g>
            <g class="venn-outlines">{outline_views}</g>
            <rect
                class="venn-frame"
                x=fnum(bx0)
                y=fnum(by0)
                width=fnum(bx1 - bx0)
                height=fnum(by1 - by0)
            />
            <g>
                <title>{universe.clone()}</title>
                <text class="venn-universe" x=fnum(bx0 + 10.0) y=fnum(by0 + 22.0)>
                    {truncate_label(&universe, VENN_LABEL_MAX)}
                </text>
            </g>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn region_counts_and_masks() {
        assert_eq!(region_masks(2), vec![0, 1, 2, 3]);
        assert_eq!(region_masks(3), (0..8).collect::<Vec<u8>>());
        assert_eq!(region_masks(0), region_masks(2));
        assert_eq!(region_masks(1), region_masks(2));
        assert_eq!(region_masks(9), region_masks(3));
        assert_eq!(region_masks(usize::MAX), region_masks(3));
        assert_eq!(venn_circles(2).len(), 2);
        assert_eq!(venn_circles(3).len(), 3);
        assert_eq!(venn_circles(0).len(), 2);
        assert_eq!(venn_circles(7).len(), 3);
    }

    #[test]
    fn mask_of_memberships() {
        assert_eq!(mask_of(3, &[]), 0);
        assert_eq!(mask_of(3, &[true]), 1);
        assert_eq!(mask_of(3, &[false, true]), 2);
        assert_eq!(mask_of(3, &[true, false, true]), 5);
        assert_eq!(mask_of(3, &[true, true, true]), 7);
        assert_eq!(mask_of(2, &[true, true, true]), 3);
        assert_eq!(mask_of(1, &[false, false, true]), 0);
        assert_eq!(mask_of(3, &[true; 100]), 7);
        // round trip over every membership pattern
        for n in [2usize, 3] {
            for m in region_masks(n) {
                let bits: Vec<bool> = (0..n).map(|i| m >> i & 1 == 1).collect();
                assert_eq!(mask_of(n, &bits), m);
            }
        }
    }

    #[test]
    fn names_follow_the_masks() {
        let l = labels(&["A", "B", "C"]);
        assert_eq!(region_name(&l, 0), "outside A, B and C");
        assert_eq!(region_name(&l, 1), "in A, not B, not C");
        assert_eq!(region_name(&l, 3), "in A and B, not C");
        assert_eq!(region_name(&l, 5), "in A and C, not B");
        assert_eq!(region_name(&l, 7), "in A, B and C");
        assert_eq!(region_name(&l, 6), "in B and C, not A");
        assert_eq!(region_name(&l, 4), "in C, not A, not B");
        let l2 = labels(&["P", "Q"]);
        assert_eq!(region_name(&l2, 0), "outside P and Q");
        assert_eq!(region_name(&l2, 3), "in P and Q");
        assert_eq!(region_name(&l2, 2), "in Q, not P");
        // bits beyond the sets are ignored
        assert_eq!(region_name(&l2, 7), "in P and Q");
        assert_eq!(region_name(&l2, 255), "in P and Q");
        // all names distinct
        for l in [&l, &l2] {
            let names: std::collections::BTreeSet<String> = region_masks(l.len())
                .iter()
                .map(|&m| region_name(l, m))
                .collect();
            assert_eq!(names.len(), 1 << l.len());
        }
    }

    #[test]
    fn labels_are_normalized() {
        assert_eq!(normalize_labels(&[]), labels(&["A", "B"]));
        assert_eq!(normalize_labels(&labels(&["X"])), labels(&["X", "B"]));
        assert_eq!(normalize_labels(&labels(&["B"])), labels(&["B", "A"]));
        assert_eq!(
            normalize_labels(&labels(&["B", "", "A"])),
            labels(&["B", "C", "A"])
        );
        assert_eq!(normalize_labels(&labels(&["", "  "])), labels(&["A", "B"]));
        assert_eq!(
            normalize_labels(&labels(&["a", "b", "c", "d", "e"])),
            labels(&["a", "b", "c"])
        );
        let long = "\u{1F600}".repeat(10_000);
        assert_eq!(normalize_labels(&[long.clone(), "y".into()])[0], long);
        assert!(region_name(&[long], 1).starts_with("in "));
    }

    #[test]
    fn label_positions_are_in_the_box_and_in_their_region() {
        let (x0, y0, x1, y1) = VENN_BOX;
        for n in [0usize, 1, 2, 3, 4, 100] {
            for mask in 0..=255u8 {
                let (x, y) = region_label_pos(n, mask);
                assert!(x.is_finite() && y.is_finite());
                assert!(x > x0 && x < x1 && y > y0 && y < y1, "{n} {mask}: {x} {y}");
            }
        }
        for n in [2usize, 3] {
            for mask in region_masks(n) {
                let (x, y) = region_label_pos(n, mask);
                assert_eq!(point_mask(n, x, y), mask, "n={n} mask={mask} at {x},{y}");
            }
        }
        // out of range masks give the outside position
        assert_eq!(region_label_pos(2, 4), region_label_pos(2, 0));
        assert_eq!(region_label_pos(3, 200), region_label_pos(3, 0));
    }

    #[test]
    fn every_region_has_room_and_circles_fit_in_the_box() {
        let (x0, y0, x1, y1) = VENN_BOX;
        for n in [2usize, 3] {
            for &(cx, cy, r) in &venn_circles(n) {
                assert!(cx - r > x0 && cx + r < x1 && cy - r > y0 && cy + r < y1);
            }
            let mut area = vec![0u32; 1 << n];
            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    area[point_mask(n, x, y) as usize] += 1;
                    x += 2.0;
                }
                y += 2.0;
            }
            for (m, a) in area.iter().enumerate() {
                // each sample stands for 4 square units
                assert!(*a * 4 >= 1500, "n={n} mask={m} area={}", *a * 4);
            }
        }
    }

    #[test]
    fn point_mask_is_total() {
        assert_eq!(point_mask(3, f64::NAN, 1.0), 0);
        assert_eq!(point_mask(3, 1.0, f64::INFINITY), 0);
        assert_eq!(point_mask(2, -1e300, 1e300), 0);
        assert_eq!(point_mask(2, 210.0, 160.0), 1);
        assert_eq!(point_mask(2, 280.0, 160.0), 3);
    }

    #[test]
    fn keyboard_moves_are_clamped() {
        assert_eq!(move_mask(3, 0, "ArrowLeft"), 0);
        assert_eq!(move_mask(3, 0, "ArrowUp"), 0);
        assert_eq!(move_mask(3, 0, "ArrowRight"), 1);
        assert_eq!(move_mask(3, 3, "ArrowDown"), 4);
        assert_eq!(move_mask(3, 7, "ArrowRight"), 7);
        assert_eq!(move_mask(2, 3, "ArrowRight"), 3);
        assert_eq!(move_mask(2, 3, "End"), 3);
        assert_eq!(move_mask(3, 3, "End"), 7);
        assert_eq!(move_mask(3, 5, "Home"), 0);
        assert_eq!(move_mask(2, 200, "ArrowLeft"), 2);
        assert_eq!(move_mask(2, 200, "x"), 3);
        assert_eq!(move_mask(3, 4, ""), 4);
    }

    #[test]
    fn shade_classes_are_filtered() {
        let l = vec![
            (1u8, "hl".to_string()),
            (1, "ok hl".to_string()),
            (2, "bad".to_string()),
            (3, "evil <script>".to_string()),
            (9, "hl".to_string()),
            (4, "hl".to_string()),
        ];
        assert_eq!(shade_class(3, &l, 1), "hl ok");
        assert_eq!(shade_class(3, &l, 2), "bad");
        assert_eq!(shade_class(3, &l, 3), "");
        assert_eq!(shade_class(3, &l, 0), "");
        assert_eq!(shade_class(3, &l, 4), "hl");
        assert_eq!(shade_class(2, &l, 4), ""); // outside 0..2^2
        assert_eq!(shade_class(3, &l, 9), ""); // outside 0..2^3
        assert_eq!(shade_class(3, &[], 1), "");
    }

    #[test]
    fn clips_cover_every_set() {
        assert_eq!(region_clips(3, 5), vec![(0, true), (1, false), (2, true)]);
        assert_eq!(region_clips(2, 0), vec![(0, false), (1, false)]);
        assert_eq!(region_clips(9, 0).len(), 3);
    }

    #[test]
    fn ids_and_paths_are_safe() {
        assert_eq!(safe_id("kit-venn"), "kit-venn");
        assert_eq!(safe_id("a b\"c)"), "a_b_c_");
        assert_eq!(safe_id(""), "venn");
        assert!(safe_id(&"x".repeat(500)).len() <= 40);
        assert_eq!(clip_id("v", 2, false), "v-clip-out-2");
        let p = circle_path(10.0, 20.0, 5.0);
        assert!(p.starts_with("M5.0 20.0A5.0 5.0 0 1 0 15.0 20.0"));
        assert!(!circle_path(f64::NAN, 0.0, f64::INFINITY).contains("NaN"));
        assert_eq!(box_path(), "M8.0 8.0H552.0V312.0H8.0Z");
    }
}
