//! SVG helpers. Coordinates are computed in Rust; values are exact integers
//! (`i128`) converted to `f64` only for drawing.

use leptos::prelude::*;

/// A labelled tick on the number line.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub value: i128,
    /// Main label under the tick (e.g. the value).
    pub label: String,
    /// Second, smaller label (e.g. `5·3`); may be empty.
    pub sublabel: String,
    /// Highlight this tick.
    pub strong: bool,
}

/// A highlighted interval drawn above the axis, e.g. the remainder.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub from: i128,
    pub to: i128,
    pub label: String,
}

/// A marked point drawn on the axis, e.g. the dividend.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub value: i128,
    pub label: String,
}

/// A horizontal number line covering `lo..=hi`.
#[component]
pub fn NumberLine(
    lo: i128,
    hi: i128,
    ticks: Vec<Tick>,
    #[prop(optional)] spans: Vec<Span>,
    #[prop(optional)] points: Vec<Point>,
    /// `data-testid` of the svg element.
    #[prop(optional, into)]
    testid: String,
    /// Accessible description.
    #[prop(optional, into)]
    label: String,
) -> impl IntoView {
    const W: f64 = 760.0;
    const PAD: f64 = 60.0;
    const Y: f64 = 100.0;
    let width = (hi - lo).max(1) as f64;
    let x = move |v: i128| PAD + (v - lo) as f64 / width * (W - 2.0 * PAD);
    let f = |v: f64| format!("{v:.1}");

    let ticks = ticks
        .into_iter()
        .map(|t| {
            let tx = f(x(t.value));
            view! {
                <g class="tick" class:strong=t.strong data-value=t.value.to_string()>
                    <line x1=tx.clone() y1=f(Y - 8.0) x2=tx.clone() y2=f(Y + 8.0) />
                    <text class="tick-label" x=tx.clone() y=f(Y + 26.0) text-anchor="middle">{t.label}</text>
                    <text class="tick-sublabel" x=tx y=f(Y + 42.0) text-anchor="middle">{t.sublabel}</text>
                </g>
            }
        })
        .collect_view();
    let spans = spans
        .into_iter()
        .map(|s| {
            let (x1, x2) = (x(s.from), x(s.to));
            view! {
                <g class="span">
                    <line x1=f(x1) y1=f(Y - 20.0) x2=f(x2) y2=f(Y - 20.0) />
                    <line x1=f(x1) y1=f(Y - 26.0) x2=f(x1) y2=f(Y - 14.0) />
                    <line x1=f(x2) y1=f(Y - 26.0) x2=f(x2) y2=f(Y - 14.0) />
                    <text x=f((x1 + x2) / 2.0) y=f(Y - 30.0) text-anchor="middle">{s.label}</text>
                </g>
            }
        })
        .collect_view();
    let points = points
        .into_iter()
        .map(|p| {
            let px = f(x(p.value));
            view! {
                <g class="point" data-value=p.value.to_string()>
                    <circle cx=px.clone() cy=f(Y) r="6" />
                    <text x=px y=f(Y - 50.0) text-anchor="middle">{p.label}</text>
                </g>
            }
        })
        .collect_view();

    view! {
        <svg
            class="number-line"
            data-testid=testid
            viewBox="0 0 760 160"
            role="img"
            aria-label=label
        >
            <line class="axis" x1=f(PAD - 40.0) y1=f(Y) x2=f(W - PAD + 40.0) y2=f(Y) />
            {ticks}
            {spans}
            {points}
        </svg>
    }
}
