//! Absolute value and triangle inequality lab (Notes §1.2.1).
//!
//! Test ids: inputs `abs-triangle-x`, `abs-triangle-y`; error `abs-triangle-error`;
//! outputs `abs-triangle-sum`, `-abs-x`, `-abs-y`, `-lhs` (|x + y|), `-rhs`
//! (|x| + |y|), `-gap`, `-verdict`, `-case` (sign case of Proposition 1.2.1.1),
//! `-product`, `-lemma`, `-why-text`; drawings `abs-triangle-line` (number line)
//! and `abs-triangle-bars` (the two bars).

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;

use crate::engine::absval::{
    abs_case, product_case, square_lemma, strict_gap, triangle, ProductCase, SignCase, Triangle,
};
use crate::engine::defs::AbsBranch;
use crate::engine::rat::{parse_rat, Rat, RatError};

#[derive(Debug, Clone, PartialEq)]
struct Calc {
    x: Rat,
    y: Rat,
    sum: Rat,
    tri: Triangle,
    /// 2·min(|x|, |y|), only meaningful when the inequality is strict.
    strict: Rat,
    prod: Result<ProductCase, RatError>,
    sq_x: Result<(Rat, Rat), RatError>,
    sq_y: Result<(Rat, Rat), RatError>,
}

#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Ok(Box<Calc>),
    Error(String),
}

fn compute(x_text: &str, y_text: &str) -> Outcome {
    let x = match parse_rat(x_text) {
        Ok(v) => v,
        Err(e) => return Outcome::Error(format!("x: {}", e.message())),
    };
    let y = match parse_rat(y_text) {
        Ok(v) => v,
        Err(e) => return Outcome::Error(format!("y: {}", e.message())),
    };
    let sum = match x.checked_add(y) {
        Ok(v) => v,
        Err(e) => return Outcome::Error(e.message().to_string()),
    };
    let (tri, strict) = match (triangle(x, y), strict_gap(x, y)) {
        (Ok(t), Ok(s)) => (t, s),
        (Err(e), _) | (_, Err(e)) => return Outcome::Error(e.message().to_string()),
    };
    Outcome::Ok(Box::new(Calc {
        x,
        y,
        sum,
        tri,
        strict,
        prod: product_case(x, y),
        sq_x: square_lemma(x),
        sq_y: square_lemma(y),
    }))
}

/// Plain text with a real minus sign.
fn s(r: Rat) -> String {
    r.to_string().replace('-', "−")
}

fn tex(r: Rat) -> String {
    let (n, d) = (r.num(), r.den());
    if d == 1 {
        if n < 0 {
            format!("{{-}}{}", -n)
        } else {
            n.to_string()
        }
    } else if n < 0 {
        format!(r"-\frac{{{}}}{{{d}}}", -n)
    } else {
        format!(r"\frac{{{n}}}{{{d}}}")
    }
}

fn texp(r: Rat) -> String {
    if r.is_negative() || !r.is_integer() {
        format!("({})", tex(r))
    } else {
        tex(r)
    }
}

/// Shorten a label for the drawings.
fn short(t: &str) -> String {
    if t.chars().count() > 12 {
        let head: String = t.chars().take(10).collect();
        format!("{head}…")
    } else {
        t.to_string()
    }
}

fn abs_sentence(name: &str, v: Rat) -> String {
    let (branch, a) = abs_case(v);
    let neg = if name.contains('+') {
        format!("−({name})")
    } else {
        format!("−{name}")
    };
    match branch {
        AbsBranch::NonNegative => {
            format!("{name} = {} ≥ 0, so |{name}| = {name} = {}.", s(v), s(a))
        }
        AbsBranch::Negative => format!("{name} = {} < 0, so |{name}| = {neg} = {}.", s(v), s(a)),
    }
}

fn case_text(c: SignCase) -> &'static str {
    match c {
        SignCase::BothNonNeg => "Case 1 of Proposition 1.2.1.1 (x ≥ 0 and y ≥ 0)",
        SignCase::BothNeg => "Case 2 of Proposition 1.2.1.1 (x < 0 and y < 0)",
        SignCase::Mixed { swapped: false } => "Case 3 of Proposition 1.2.1.1 (x ≥ 0 > y)",
        SignCase::Mixed { swapped: true } => {
            "Case 3 of Proposition 1.2.1.1 with x and y swapped (y ≥ 0 > x)"
        }
    }
}

fn f1(v: f64) -> String {
    format!("{v:.1}")
}

/// Number line with 0, x, y and x + y (labels on different levels so they never collide).
fn number_line(c: &Calc) -> AnyView {
    const W: f64 = 760.0;
    const PAD: f64 = 80.0;
    const AXIS: f64 = 95.0;
    let vals = [0.0, c.x.to_f64(), c.y.to_f64(), c.sum.to_f64()];
    let mut lo = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let mut hi = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !(hi - lo > 0.0) || !(hi - lo).is_finite() {
        lo -= 1.0;
        hi += 1.0;
    }
    let pos = move |v: f64| PAD + (v - lo) / (hi - lo) * (W - 2.0 * PAD);
    // (label, value, vertical offset of the label, colour)
    let marks: Vec<(String, f64, f64, &'static str)> = vec![
        ("0".to_string(), 0.0, 34.0, "var(--ink)"),
        (
            format!("x = {}", short(&s(c.x))),
            vals[1],
            -30.0,
            "var(--accent)",
        ),
        (
            format!("y = {}", short(&s(c.y))),
            vals[2],
            -58.0,
            "var(--warm)",
        ),
        (
            format!("x + y = {}", short(&s(c.sum))),
            vals[3],
            62.0,
            "var(--ink)",
        ),
    ];
    let items = marks
        .into_iter()
        .map(|(label, v, dy, colour)| {
            let px = pos(v);
            let ty = AXIS + dy;
            let (y1, y2) = if dy < 0.0 {
                (ty + 6.0, AXIS - 7.0)
            } else {
                (AXIS + 7.0, ty - 14.0)
            };
            let tx = px.clamp(70.0, W - 70.0);
            let style = format!("fill:{colour};font-size:14px;font-weight:700");
            let stroke = format!("stroke:{colour};stroke-width:1;stroke-dasharray:3 3");
            let fill = format!("fill:{colour};stroke:var(--panel);stroke-width:2");
            view! {
                <g>
                    <line x1=f1(px) y1=f1(y1) x2=f1(px) y2=f1(y2) style=stroke />
                    <circle cx=f1(px) cy=f1(AXIS) r="6" style=fill />
                    <text x=f1(tx) y=f1(ty) text-anchor="middle" style=style>{label}</text>
                </g>
            }
        })
        .collect_view();
    let label = format!(
        "Number line with 0, x = {}, y = {} and x + y = {}",
        s(c.x),
        s(c.y),
        s(c.sum)
    );
    view! {
        <svg class="number-line" data-testid="abs-triangle-line" viewBox="0 0 760 190" role="img" aria-label=label>
            <line x1="30" y1=f1(AXIS) x2="730" y2=f1(AXIS) style="stroke:var(--ink);stroke-width:2" />
            {items}
        </svg>
    }
    .into_any()
}

/// The two bars |x + y| and |x| + |y| (the second split into |x| and |y|).
fn bars(c: &Calc) -> AnyView {
    const X0: f64 = 130.0;
    const LEN: f64 = 500.0;
    let rhs = c.tri.rhs.to_f64();
    let scale = if rhs > 0.0 && rhs.is_finite() {
        LEN / rhs
    } else {
        0.0
    };
    let lhs_w = c.tri.lhs.to_f64() * scale;
    let ax = c.x.abs().to_f64() * scale;
    let ay = c.y.abs().to_f64() * scale;
    let full = LEN.min(ax + ay).max(0.0);
    let gap_w = (full - lhs_w).max(0.0);
    let lhs_txt = short(&s(c.tri.lhs));
    let rhs_txt = short(&s(c.tri.rhs));
    let gap_txt = short(&s(c.tri.gap));
    let label = format!(
        "Bars: |x + y| = {} and |x| + |y| = {}",
        s(c.tri.lhs),
        s(c.tri.rhs)
    );
    view! {
        <svg class="number-line" data-testid="abs-triangle-bars" viewBox="0 0 820 130" role="img" aria-label=label>
            <text x="120" y="38" text-anchor="end" style="fill:var(--ink);font-size:14px">"|x + y|"</text>
            <rect x=f1(X0) y="20" width=f1(lhs_w) height="26" style="fill:var(--ink);opacity:0.8" />
            <rect x=f1(X0 + lhs_w) y="20" width=f1(gap_w) height="26"
                style="fill:var(--warm-soft);stroke:var(--warm);stroke-width:1.5;stroke-dasharray:4 3" />
            <text x=f1(X0 + LEN + 14.0) y="38" style="fill:var(--ink);font-size:14px;font-weight:700">{format!("= {lhs_txt}")}</text>
            <text x="120" y="88" text-anchor="end" style="fill:var(--ink);font-size:14px">"|x| + |y|"</text>
            <rect x=f1(X0) y="70" width=f1(ax) height="26" style="fill:var(--accent);opacity:0.85" />
            <rect x=f1(X0 + ax) y="70" width=f1(ay) height="26" style="fill:var(--warm);opacity:0.85" />
            <text x=f1(X0 + LEN + 14.0) y="88" style="fill:var(--ink);font-size:14px;font-weight:700">{format!("= {rhs_txt}")}</text>
            <text x=f1(X0) y="118" style="fill:var(--muted);font-size:12px">
                {format!("blue: |x|, orange: |y|, dashed: the gap {gap_txt}")}
            </text>
        </svg>
    }
    .into_any()
}

fn lemma_line(name: &str, v: Rat, sq: &Result<(Rat, Rat), RatError>) -> AnyView {
    match sq {
        Ok((a, b)) => {
            let t = format!(
                r"{name}^2 = {}^2 = {} \quad\text{{and}}\quad |{name}|^2 = {}^2 = {}",
                texp(v),
                tex(*a),
                texp(v.abs()),
                tex(*b)
            );
            view! { <li><Math tex=t /></li> }.into_any()
        }
        Err(_) => {
            view! { <li>{format!("{name}² is not shown: it does not fit in exact arithmetic.")}</li> }
                .into_any()
        }
    }
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <AbsTriangle /> }.into_any()
}

#[component]
pub fn AbsTriangle() -> impl IntoView {
    // Uncontrolled inputs: binding the value would wipe partial entries like "-".
    let x_text = RwSignal::new(String::from("2"));
    let y_text = RwSignal::new(String::from("-3"));
    let outcome = Memo::new(move |_| compute(&x_text.get(), &y_text.get()));
    let info = crate::content::labs::abs_triangle::info();

    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="abs-triangle-error" role="alert">{msg}</p>
        }
        .into_any(),
        Outcome::Ok(c) => {
            let c = *c;
            let t = c.tri;
            let (x, y) = (c.x, c.y);
            let ineq = format!(
                r"|x+y| = |{}+{}| = |{}| = {} \qquad |x|+|y| = |{}|+|{}| = {}+{} = {}",
                texp(x),
                texp(y),
                tex(c.sum),
                tex(t.lhs),
                tex(x),
                tex(y),
                tex(x.abs()),
                tex(y.abs()),
                tex(t.rhs)
            );
            let verdict = if t.equality {
                format!(
                    "|x + y| = |x| + |y|: equal, because x and y do not have opposite signs (xy ≥ 0). Here both sides are {}.",
                    s(t.rhs)
                )
            } else {
                format!(
                    "|x + y| < |x| + |y|: strictly less, the gap is 2·min(|x|, |y|) = 2·{} = {}.",
                    s(x.abs().min(y.abs())),
                    s(c.strict)
                )
            };
            let case_view = match &c.prod {
                Ok(p) => {
                    let eq = if p.abs_xy == p.abs_x_times_abs_y {
                        "equal, as the proposition says"
                    } else {
                        "not equal (this would contradict the proposition)"
                    };
                    view! {
                        <p data-testid="abs-triangle-case"><strong>{case_text(p.case)}</strong></p>
                        <p data-testid="abs-triangle-product">
                            {format!("Product rule: |xy| = {} and |x|·|y| = {}: {eq}.", s(p.abs_xy), s(p.abs_x_times_abs_y))}
                        </p>
                    }
                    .into_any()
                }
                Err(_) => view! {
                    <p data-testid="abs-triangle-product">
                        xy is not shown: it does not fit in exact arithmetic.
                    </p>
                }
                .into_any(),
            };
            let why_gap = if t.equality {
                "Because x and y do not have opposite signs, nothing cancels when they are added: x + y has the same sign as both (or one of them is 0), so |x + y| = |x| + |y|.".to_string()
            } else {
                let (big, small) = (x.abs().max(y.abs()), x.abs().min(y.abs()));
                format!(
                    "Because x and y have opposite signs, part of one cancels the other: |x + y| = {} − {} = {}. Compared with |x| + |y| = {}, the sum has lost twice the smaller size, 2·{} = {}.",
                    s(big), s(small), s(t.lhs), s(t.rhs), s(small), s(c.strict)
                )
            };
            view! {
                <div class="lab-results">
                    <p>
                        "x + y = " <strong data-testid="abs-triangle-sum">{s(c.sum)}</strong>
                        ",  |x| = " <strong data-testid="abs-triangle-abs-x">{s(x.abs())}</strong>
                        ",  |y| = " <strong data-testid="abs-triangle-abs-y">{s(y.abs())}</strong>
                    </p>
                    <p>
                        "|x + y| = " <strong data-testid="abs-triangle-lhs">{s(t.lhs)}</strong>
                        ",  |x| + |y| = " <strong data-testid="abs-triangle-rhs">{s(t.rhs)}</strong>
                        ",  gap = " <strong data-testid="abs-triangle-gap">{s(t.gap)}</strong>
                    </p>
                    <Math tex=ineq display=true />
                    <p class="verdict" role="status" aria-live="polite" data-testid="abs-triangle-verdict">
                        <strong>{verdict}</strong>
                    </p>
                    {case_view}
                    {number_line(&c)}
                    {bars(&c)}
                    <p class="lab-note">"Lemma 1.2.1.2: x² = |x|² (and the same for y)."</p>
                    <ul data-testid="abs-triangle-lemma">
                        {lemma_line("x", x, &c.sq_x)}
                        {lemma_line("y", y, &c.sq_y)}
                    </ul>
                    <WhyPanel>
                        <div data-testid="abs-triangle-why-text">
                            <p>{abs_sentence("x", x)}</p>
                            <p>{abs_sentence("y", y)}</p>
                            <p>{abs_sentence("x + y", c.sum)}</p>
                            <p>{why_gap}</p>
                            <p class="lab-note">
                                "Compare Notes §1.2, Theorem 1.2.1.3 (pp. 20–21) for the inequality and Proposition 1.2.1.1 (pp. 19–20) for the sign cases."
                            </p>
                        </div>
                    </WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    view! {
        <LabFrame info=info>
            <p class="lab-note">
                "Type integers, fractions such as 7/4, or decimals such as -0.25. Tab moves from x to y; results update as you type."
            </p>
            <div class="controls">
                <label class="field">
                    <span>"Number x"</span>
                    <input
                        type="text"
                        inputmode="decimal"
                        data-testid="abs-triangle-x"
                        value="2"
                        on:input=move |ev| x_text.set(event_target_value(&ev))
                    />
                </label>
                <label class="field">
                    <span>"Number y"</span>
                    <input
                        type="text"
                        inputmode="decimal"
                        data-testid="abs-triangle-y"
                        value="-3"
                        on:input=move |ev| y_text.set(event_target_value(&ev))
                    />
                </label>
            </div>
            {results}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_never_panics() {
        match compute("2", "-3") {
            Outcome::Ok(c) => {
                assert_eq!(c.tri.lhs.to_string(), "1");
                assert_eq!(c.tri.rhs.to_string(), "5");
                assert!(!c.tri.equality);
                assert_eq!(c.strict.to_string(), "4");
            }
            Outcome::Error(e) => panic!("{e}"),
        }
        match compute("0", "-4") {
            Outcome::Ok(c) => assert!(c.tri.equality),
            Outcome::Error(e) => panic!("{e}"),
        }
        for bad in ["1/0", "", "abc", "1e3", &"9".repeat(40), "--1"] {
            assert!(matches!(compute(bad, "1"), Outcome::Error(_)), "{bad}");
            assert!(matches!(compute("1", bad), Outcome::Error(_)), "{bad}");
        }
        let big = "1".repeat(30);
        let _ = compute(&big, &format!("-{big}"));
        let _ = compute(&big, &format!("1/{big}"));
        assert_eq!(s(Rat::new(-3, 2).unwrap()), "−3/2");
        assert_eq!(tex(Rat::new(-3, 2).unwrap()), r"-\frac{3}{2}");
    }
}
