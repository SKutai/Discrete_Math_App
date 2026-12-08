//! Lab `def-checker` (Notes §1.1): pick a definition, enter one or two integers,
//! and see a certificate for why the definition does or does not apply.
//!
//! Test ids: radios `def-checker-radio-<key>` with key one of `ge`, `gt`,
//! `divides`, `prime`, `composite`, `even`, `odd`, `gcd`, `abs`; the definition
//! text `def-checker-definition` and its citation `def-checker-cite`; the first
//! and second integer field `def-checker-input-a` and `def-checker-input-b`
//! (positional: for "divides" the first is the divisor b, the second the
//! number a; the second field is hidden for one-integer definitions); outputs
//! `def-checker-verdict`, `def-checker-certificate`, `def-checker-divisors`
//! (the divisor / common-divisor list, `data-ring` marks the ringed gcd),
//! `def-checker-why-text`; error sentence `def-checker-error`.

use dm_kit::Cite;
use dm_ui_kit::{parse_lab_int, LabFrame, RichText, WhyPanel};
use leptos::prelude::*;

use crate::engine::defs::{
    abs_piecewise, classify, divides, gcd_by_def, order, parity, positive_divisors, AbsBranch,
    Divides, NeitherReason, Parity, Primality, MAX_GCD_INPUT,
};

/// The definitions of §1.1 the lab can check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Def {
    Ge,
    Gt,
    Divides,
    Prime,
    Composite,
    Even,
    Odd,
    Gcd,
    Abs,
}

const ALL: [Def; 9] = [
    Def::Ge,
    Def::Gt,
    Def::Divides,
    Def::Prime,
    Def::Composite,
    Def::Even,
    Def::Odd,
    Def::Gcd,
    Def::Abs,
];

impl Def {
    fn key(self) -> &'static str {
        match self {
            Def::Ge => "ge",
            Def::Gt => "gt",
            Def::Divides => "divides",
            Def::Prime => "prime",
            Def::Composite => "composite",
            Def::Even => "even",
            Def::Odd => "odd",
            Def::Gcd => "gcd",
            Def::Abs => "abs",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Def::Ge => "a ≥ b",
            Def::Gt => "a > b",
            Def::Divides => "b divides a",
            Def::Prime => "n is prime",
            Def::Composite => "n is composite",
            Def::Even => "n is even",
            Def::Odd => "n is odd",
            Def::Gcd => "gcd(m, n)",
            Def::Abs => "|x|",
        }
    }

    fn statement(self) -> &'static str {
        match self {
            Def::Ge => "For integers $a$ and $b$, $a \\ge b$ means that $a - b$ is a natural number (and 0 counts as a natural number).",
            Def::Gt => "For integers $a$ and $b$, $a > b$ means that $a \\ge b$ and $a - b \\ne 0$.",
            Def::Divides => "For integers $b \\ne 0$ and $a$, $b \\mid a$ means that $a = b \\cdot n$ for some integer $n$. When $b = 0$ the statement is not defined.",
            Def::Prime => "An integer $p$ is prime if $p > 1$ and the only positive divisors of $p$ are 1 and $p$.",
            Def::Composite => "An integer $n$ is composite if $n > 1$ and $n$ is not prime.",
            Def::Even => "An integer $n$ is even if $n = 2k$ for some integer $k$.",
            Def::Odd => "An integer $n$ is odd if $n = 2k + 1$ for some integer $k$.",
            Def::Gcd => "For positive integers $m$ and $n$, $\\gcd(m, n)$ is the largest positive integer that divides both $m$ and $n$.",
            Def::Abs => "For an integer $x$: $|x| = x$ if $x \\ge 0$, and $|x| = -x$ if $x < 0$.",
        }
    }

    fn cite(self) -> Cite {
        match self {
            Def::Ge | Def::Gt => Cite::item("1.1", "Definition 1.1.0.4", 6),
            Def::Divides => Cite::item("1.1", "Definition 1.1.0.5", 7),
            Def::Prime => Cite::item("1.1", "Definition 1.1.0.6", 7),
            Def::Composite => Cite::item("1.1", "Definition 1.1.0.7", 7),
            Def::Even => Cite::item("1.1", "Definition 1.1.0.9", 8),
            Def::Odd => Cite::item("1.1", "Definition 1.1.0.10", 8),
            Def::Gcd => Cite::item("1.1", "Definition 1.1.0.11", 9),
            Def::Abs => Cite::item("1.1", "Definition 1.1.0.13", 9),
        }
    }

    /// Does the definition take two integers?
    fn two_fields(self) -> bool {
        matches!(self, Def::Ge | Def::Gt | Def::Divides | Def::Gcd)
    }

    /// Labels of the first and second field.
    fn labels(self) -> (&'static str, &'static str) {
        match self {
            Def::Ge | Def::Gt => ("Number a", "Number b"),
            Def::Divides => ("Divisor b", "Number a"),
            Def::Prime | Def::Composite | Def::Even | Def::Odd => ("Integer n", ""),
            Def::Gcd => ("Positive integer m", "Positive integer n"),
            Def::Abs => ("Integer x", ""),
        }
    }
}

/// What the lab shows for one definition and one input.
#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    Error(String),
    Ok(Report),
}

#[derive(Debug, Clone, PartialEq)]
struct Report {
    /// One-line answer, e.g. "−3 | 12 is true".
    verdict: String,
    /// The certificate: witness, bracket, difference, ...
    certificate: String,
    /// The reasoning, one sentence per entry.
    why: Vec<String>,
    /// A list of divisors to display, with the one to ring (the gcd).
    list: Option<DivList>,
}

#[derive(Debug, Clone, PartialEq)]
struct DivList {
    title: String,
    items: Vec<u64>,
    ring: Option<u64>,
}

/// Integer for display: Unicode minus.
fn fmt(v: impl Into<i128>) -> String {
    v.into().to_string().replace('-', "−")
}

/// Integer for display inside a product or difference: negatives in parentheses.
fn pr(v: impl Into<i128>) -> String {
    let v = v.into();
    if v < 0 {
        format!("({})", fmt(v))
    } else {
        fmt(v)
    }
}

/// Echo of the user's text inside a sentence, shortened.
fn echo(text: &str) -> String {
    let t = text.trim();
    let mut s: String = t.chars().take(24).collect();
    if t.chars().count() > 24 {
        s.push('…');
    }
    s
}

fn parse_field(label: &str, text: &str) -> Result<i64, String> {
    if text.trim().is_empty() {
        return Err(format!(
            "{label}: type a whole number, for example 12 or −3."
        ));
    }
    parse_lab_int(text).ok_or_else(|| {
        format!(
            "{label}: “{}” is not a whole number. Use digits with an optional minus sign; the size limit is about 9.2 × 10^18.",
            echo(text)
        )
    })
}

fn too_large(n: &str) -> Outcome {
    Outcome::Error(format!(
        "{n} is larger than 10^12: this lab only searches for divisors up to 10^12. Try a smaller number."
    ))
}

fn ok(verdict: String, certificate: String, why: Vec<String>, list: Option<DivList>) -> Outcome {
    Outcome::Ok(Report {
        verdict,
        certificate,
        why,
        list,
    })
}

/// Pure input-to-outcome function: never panics.
fn compute(def: Def, t1: &str, t2: &str) -> Outcome {
    let (l1, l2) = def.labels();
    let first = match parse_field(l1, t1) {
        Ok(v) => v,
        Err(e) => return Outcome::Error(e),
    };
    let second = if def.two_fields() {
        match parse_field(l2, t2) {
            Ok(v) => v,
            Err(e) => return Outcome::Error(e),
        }
    } else {
        0
    };
    match def {
        Def::Ge | Def::Gt => compute_order(def, first, second),
        Def::Divides => compute_divides(first, second),
        Def::Prime | Def::Composite => compute_prime(def, first),
        Def::Even | Def::Odd => compute_parity(def, first),
        Def::Gcd => compute_gcd(first, second),
        Def::Abs => compute_abs(first),
    }
}

fn compute_order(def: Def, a: i64, b: i64) -> Outcome {
    let c = order(a, b);
    let diff = format!("{} − {} = {}", fmt(a), pr(b), fmt(c.diff));
    let (sym, nsym, truth) = if def == Def::Ge {
        ("≥", "≱", c.ge)
    } else {
        (">", "≯", c.gt)
    };
    let verdict = format!(
        "{} {sym} {} is {}",
        fmt(a),
        fmt(b),
        if truth { "true" } else { "false" }
    );
    let certificate = if c.ge {
        if def == Def::Ge || c.gt {
            format!(
                "{diff} ∈ ℕ, so {} {sym} {}{}",
                fmt(a),
                fmt(b),
                if def == Def::Gt {
                    " (and the difference is not 0)"
                } else {
                    ""
                }
            )
        } else {
            format!(
                "{diff} ∈ ℕ, so {} ≥ {}, but the difference is 0, so {} {nsym} {}",
                fmt(a),
                fmt(b),
                fmt(a),
                fmt(b)
            )
        }
    } else {
        format!(
            "{diff} ∉ ℕ, so {} ≱ {}{}",
            fmt(a),
            fmt(b),
            if def == Def::Gt {
                ", and therefore not >"
            } else {
                ""
            }
        )
    };
    let mut why = vec![
        "The definition looks only at the difference a − b, so the first step is always to compute it."
            .to_string(),
        format!(
            "Here a − b = {}, which is {}a natural number (0, 1, 2, …).",
            fmt(c.diff),
            if c.ge { "" } else { "not " }
        )
        ,
    ];
    if def == Def::Gt && c.ge {
        why.push(format!(
            "For > the difference must also be nonzero; here it is {}.",
            if c.gt { "nonzero" } else { "0" }
        ));
    }
    if def == Def::Gt && !c.ge {
        why.push("a > b needs a ≥ b first, and that already fails.".to_string());
    }
    ok(verdict, certificate, why, None)
}

fn compute_divides(b: i64, a: i64) -> Outcome {
    match divides(b, a) {
        Divides::Undefined => ok(
            format!("{} | {} is not defined", fmt(b), fmt(a)),
            "The divisor is 0, and the definition requires b ≠ 0.".to_string(),
            vec![
                "Definition 1.1.0.5 only speaks about b | a when b ≠ 0, so for b = 0 the statement is neither true nor false."
                    .to_string(),
                if a == 0 {
                    "(0 = 0 · n does hold for every n, but that does not make 0 | 0 true: the statement is simply outside the definition.)"
                        .to_string()
                } else {
                    format!(
                        "(Even without that rule it could not be true: {a} = 0 · n has no solution n at all, since 0 · n = 0 for every n. The notes simply do not use the notation b | a when b = 0; Notes §1.1, Definition 1.1.0.5, p. 7.)",
                        a = fmt(a)
                    )
                },
            ],
            None,
        ),
        Divides::Yes { n } => ok(
            format!("{} | {} is true", fmt(b), fmt(a)),
            format!(
                "{} = {}·{}, so {} | {} (n = {})",
                fmt(a),
                pr(b),
                pr(n),
                fmt(b),
                fmt(a),
                fmt(n)
            ),
            vec![
                format!(
                    "We found the integer n = {} with a = b·n, which is exactly what the definition asks for.",
                    fmt(n)
                ),
                "This is a statement about multiples, not about the fraction a/b.".to_string(),
            ],
            None,
        ),
        Divides::No { below, above } => {
            let ab = i128::from(b).abs();
            let j = below / ab; // ab != 0 because b != 0
            ok(
                format!("{} | {} is false", fmt(b), fmt(a)),
                format!(
                    "{}·{} = {} < {} < {} = {}·{}: no integer n works",
                    fmt(ab),
                    pr(j),
                    fmt(below),
                    fmt(a),
                    fmt(above),
                    fmt(ab),
                    pr(j + 1)
                ),
                vec![
                    format!(
                        "The multiples of {} are spaced {} apart, and a = {} lies strictly between the consecutive multiples {} and {}.",
                        fmt(b),
                        fmt(ab),
                        fmt(a),
                        fmt(below),
                        fmt(above)
                    ),
                    "So a is not b·n for any integer n: such a counterexample to every n at once is what makes b | a false."
                        .to_string(),
                    "(The multiples of b and of |b| are the same numbers, so it is enough to look at |b|.)"
                        .to_string(),
                ],
                None,
            )
        }
    }
}

fn divisor_list(n: i64, title: String, ring: Option<u64>) -> Option<DivList> {
    positive_divisors(n)
        .ok()
        .map(|items| DivList { title, items, ring })
}

fn compute_prime(def: Def, n: i64) -> Outcome {
    match classify(n) {
        Primality::TooLarge => too_large(&fmt(n)),
        Primality::Neither { reason } => {
            let (cert, extra) = match reason {
                NeitherReason::Negative => (
                    format!("{} < 1, so it is neither", fmt(n)),
                    "Both definitions begin with n > 1, and a negative number fails that.",
                ),
                NeitherReason::Zero => (
                    "0 is neither: the definitions need n > 1".to_string(),
                    "Both definitions begin with n > 1, and 0 fails that.",
                ),
                NeitherReason::One => (
                    "1 is neither: the definition needs p > 1".to_string(),
                    "Without the requirement p > 1, the number 1 would count as prime, since its only positive divisor is 1 itself; the condition excludes it. It is not composite either, because composite also needs n > 1.",
                ),
            };
            ok(
                format!("{} is neither prime nor composite", fmt(n)),
                cert,
                vec![extra.to_string()],
                None,
            )
        }
        Primality::Prime => {
            let list = divisor_list(n, format!("positive divisors of {}", fmt(n)), None);
            let verdict = if def == Def::Prime {
                format!("{} is prime", fmt(n))
            } else {
                format!("{} is not composite (it is prime)", fmt(n))
            };
            ok(
                verdict,
                format!(
                    "positive divisors of {}: 1, {}; {} > 1 and there are no others, so it is prime",
                    fmt(n),
                    fmt(n),
                    fmt(n)
                ),
                vec![
                    format!(
                        "n = {} is greater than 1, and no integer from 2 up to √n divides it, so its only positive divisors are 1 and {}.",
                        fmt(n),
                        fmt(n)
                    ),
                    if def == Def::Prime {
                        format!("That is the definition of prime, so {} is prime.", fmt(n))
                    } else {
                        format!(
                            "Composite requires n > 1 and not prime; {} is prime, so it is not composite.",
                            fmt(n)
                        )
                    },
                ],
                list,
            )
        }
        Primality::Composite { a, b } => {
            let list = divisor_list(n, format!("positive divisors of {}", fmt(n)), None);
            let verdict = if def == Def::Composite {
                format!("{} is composite", fmt(n))
            } else {
                format!("{} is not prime (it is composite)", fmt(n))
            };
            ok(
                verdict,
                format!(
                    "{} = {a}·{b} with 1 < {a}, {b} < {}",
                    fmt(n),
                    fmt(n)
                ),
                vec![
                    format!(
                        "{a} divides {} and {a} is neither 1 nor {}, so {} has a positive divisor other than 1 and itself: it is not prime.",
                        fmt(n),
                        fmt(n),
                        fmt(n)
                    ),
                    format!(
                        "Since {} > 1 and it is not prime, it is composite.",
                        fmt(n)
                    ),
                ],
                list,
            )
        }
    }
}

fn compute_parity(def: Def, n: i64) -> Outcome {
    let p = parity(n);
    let (is_even, k) = match p {
        Parity::Even { k } => (true, k),
        Parity::Odd { k, .. } => (false, k),
    };
    let want_even = def == Def::Even;
    let truth = is_even == want_even;
    let word = if want_even { "even" } else { "odd" };
    let verdict = format!("{} is {}{word}", fmt(n), if truth { "" } else { "not " });
    let certificate = match p {
        Parity::Even { k } => format!(
            "{} = 2·{}, so {} is even (k = {}){}",
            fmt(n),
            pr(k),
            fmt(n),
            fmt(k),
            if want_even {
                ""
            } else {
                ", and so it is not odd"
            }
        ),
        Parity::Odd { k, l } => format!(
            "{} = 2·{} + 1, so {} is odd (k = {}); also {} = 2·{} − 1 (l = {}){}",
            fmt(n),
            pr(k),
            fmt(n),
            fmt(k),
            fmt(n),
            pr(l),
            fmt(l),
            if want_even {
                ", and so it is not even"
            } else {
                ""
            }
        ),
    };
    let mut why = vec![format!(
        "Division by 2 with a remainder between 0 and 1 gives n = 2k or n = 2k + 1; here k = {}.",
        fmt(k)
    )];
    if !truth {
        why.push(
            "An integer is never both even and odd; the notes prove this later (Proposition 2.2.0.14), and here we rely on it."
                .to_string(),
        );
    }
    if n == 0 {
        why.push("0 = 2·0, so 0 is even.".to_string());
    }
    ok(verdict, certificate, why, None)
}

fn compute_gcd(m: i64, n: i64) -> Outcome {
    match gcd_by_def(m, n) {
        Err(crate::engine::defs::DefsError::OutOfRange) => Outcome::Error(format!(
            "Listing common divisors is limited to numbers up to {MAX_GCD_INPUT}. Try smaller numbers."
        )),
        Err(_) => Outcome::Error(
            "gcd(m, n) is defined in the notes for positive integers m and n (Definition 1.1.0.11). Enter two integers greater than 0."
                .to_string(),
        ),
        Ok(g) => {
            let strs: Vec<String> = g.common.iter().map(u64::to_string).collect();
            let listing = if strs.len() > 20 {
                format!("{}, …, {}", strs[..20].join(", "), strs[strs.len() - 1])
            } else {
                strs.join(", ")
            };
            ok(
                format!("gcd({}, {}) = {}", fmt(m), fmt(n), g.d),
                format!(
                    "common positive divisors of {} and {}: {listing}; the largest is {}",
                    fmt(m),
                    fmt(n),
                    g.d
                ),
                vec![
                    "A common divisor is a positive integer that divides both numbers; the gcd is the largest one."
                        .to_string(),
                    format!(
                        "Every number in the list divides both {} and {}, and nothing larger than {} does, because every common divisor is at most the smaller of the two numbers and the list is complete.",
                        fmt(m),
                        fmt(n),
                        g.d
                    ),
                ],
                Some(DivList {
                    title: format!("common positive divisors of {} and {}", fmt(m), fmt(n)),
                    items: g.common,
                    ring: Some(g.d),
                }),
            )
        }
    }
}

fn compute_abs(x: i64) -> Outcome {
    let (branch, v) = abs_piecewise(x);
    let (cert, why) = match branch {
        AbsBranch::NonNegative => (
            format!("{} ≥ 0, so |{}| = {} = {}", fmt(x), fmt(x), fmt(x), fmt(v)),
            "The first case of the definition applies, so the value is x itself.".to_string(),
        ),
        AbsBranch::Negative => (
            format!(
                "{} < 0, so |{}| = −x = −({}) = {}",
                fmt(x),
                fmt(x),
                fmt(x),
                fmt(v)
            ),
            "The second case applies because x < 0, so the value is −x, which is positive."
                .to_string(),
        ),
    };
    let mut why = vec![why];
    if x == 0 {
        why.push("0 falls in the case x ≥ 0, so |0| = 0.".to_string());
    }
    ok(format!("|{}| = {}", fmt(x), fmt(v)), cert, why, None)
}

/// Entry point used by `ui::lab_view`.
pub fn view() -> AnyView {
    view! { <DefChecker /> }.into_any()
}

#[component]
pub fn DefChecker() -> impl IntoView {
    let info = crate::content::labs::def_checker::info();
    let def = RwSignal::new(Def::Divides);
    // Uncontrolled inputs: only the signal is updated, never the field.
    let t1 = RwSignal::new(String::from("-3"));
    let t2 = RwSignal::new(String::from("12"));
    let outcome = Memo::new(move |_| compute(def.get(), &t1.get(), &t2.get()));

    let radios = ALL
        .iter()
        .map(|&d| {
            let is_default = d == Def::Divides;
            view! {
                <label class="def-radio" style="display:inline-flex;gap:6px;align-items:center;margin:2px 14px 2px 0;">
                    <input
                        type="radio"
                        name="def-checker-def"
                        value=d.key()
                        data-testid=format!("def-checker-radio-{}", d.key())
                        checked=is_default
                        on:change=move |_| def.set(d)
                    />
                    <span>{d.name()}</span>
                </label>
            }
        })
        .collect_view();

    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! {
            <p class="lab-error" data-testid="def-checker-error" role="alert">{msg}</p>
        }
        .into_any(),
        Outcome::Ok(r) => {
            let list = r.list.map(|l| {
                let ring = l.ring;
                let total = l.items.len();
                let (shown, hidden) = if total > 60 { (59, total - 60) } else { (total, 0) };
                let mut visible: Vec<u64> = l.items[..shown].to_vec();
                if hidden > 0 {
                    visible.push(l.items[total - 1]);
                }
                let last = visible.len() - 1;
                let chips = visible
                    .iter()
                    .enumerate()
                    .map(|(idx, &v)| {
                        let ringed = ring == Some(v);
                        let gap = (hidden > 0 && idx == last).then(|| view! { <span class="lab-note">{format!(" … ({hidden} more) … ")}</span> });
                        let style = if ringed {
                            "display:inline-block;min-width:1.6em;text-align:center;padding:2px 8px;margin:3px;border:3px solid var(--ok);border-radius:999px;font-weight:700;"
                        } else {
                            "display:inline-block;min-width:1.6em;text-align:center;padding:2px 8px;margin:3px;border:1px solid var(--muted);border-radius:999px;"
                        };
                        view! { {gap}<span style=style data-ring=ringed.to_string()>{v}</span> }
                    })
                    .collect_view();
                view! {
                    <div data-testid="def-checker-divisors" role="group" aria-label=l.title.clone()>
                        <p class="lab-note">{l.title.clone()}{ring.map(|d| format!(" (ringed: the largest, {d})"))}</p>
                        <p>{chips}</p>
                    </div>
                }
            });
            let why = r
                .why
                .into_iter()
                .map(|s| view! { <p>{s}</p> })
                .collect_view();
            view! {
                <div class="lab-results">
                    <p class="verdict" role="status" aria-live="polite" data-testid="def-checker-verdict">{r.verdict}</p>
                    <p data-testid="def-checker-certificate">{r.certificate}</p>
                    {list}
                    <WhyPanel><div data-testid="def-checker-why-text">{why}</div></WhyPanel>
                </div>
            }
            .into_any()
        }
    };

    let on_enter = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" {
            t1.set(event_target_value(&ev));
        }
    };
    let on_enter2 = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" {
            t2.set(event_target_value(&ev));
        }
    };

    view! {
        <LabFrame info=info>
            <fieldset class="def-picker" style="border:1px solid var(--line);border-radius:8px;margin:0 0 12px;padding:6px 12px;">
                <legend>"Definition (arrow keys move between choices)"</legend>
                {radios}
            </fieldset>
            <div class="def-statement" data-testid="def-checker-definition" style="margin-bottom:10px;">
                {move || view! { <RichText text=def.get().statement() /> }}
                " "
                <span class="lab-note" data-testid="def-checker-cite">
                    {move || format!("({})", def.get().cite().render())}
                </span>
            </div>
            <div class="controls">
                <label class="field">
                    <span>{move || def.get().labels().0}</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="def-checker-input-a"
                        value="-3"
                        on:input=move |ev| t1.set(event_target_value(&ev))
                        on:keydown=on_enter
                    />
                </label>
                <label
                    class="field"
                    style:display=move || if def.get().two_fields() { "grid" } else { "none" }
                >
                    <span>{move || def.get().labels().1}</span>
                    <input
                        type="text"
                        inputmode="numeric"
                        data-testid="def-checker-input-b"
                        value="12"
                        on:input=move |ev| t2.set(event_target_value(&ev))
                        on:keydown=on_enter2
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

    fn report(def: Def, a: &str, b: &str) -> Report {
        match compute(def, a, b) {
            Outcome::Ok(r) => r,
            Outcome::Error(e) => panic!("unexpected error: {e}"),
        }
    }

    fn is_err(def: Def, a: &str, b: &str) -> bool {
        matches!(compute(def, a, b), Outcome::Error(_))
    }

    #[test]
    fn zero_divisor_why_depends_on_a() {
        let r = report(Def::Divides, "0", "5");
        let w = r.why.join(" ");
        assert!(r.verdict.contains("not defined"));
        assert!(w.contains("5 = 0 · n has no solution"), "{w}");
        assert!(w.contains("Definition 1.1.0.5"));
        assert!(!w.contains("0 | 0"));
        let r = report(Def::Divides, "0", "0");
        let w = r.why.join(" ");
        assert!(w.contains("0 = 0 · n does hold for every n"), "{w}");
        assert!(w.contains("0 | 0"));
    }

    #[test]
    fn never_panics_on_junk_and_extremes() {
        let junk = [
            "",
            " ",
            "abc",
            "1e3",
            "-",
            "+",
            "0",
            "-0",
            "99999999999999999999999",
            "-9223372036854775808",
            "9223372036854775807",
            "1000000000000",
            "1000000000001",
            "−7",
            "1.5",
        ];
        for def in ALL {
            for a in junk {
                for b in junk {
                    let _ = compute(def, a, b);
                }
            }
        }
    }

    #[test]
    fn divides_cases() {
        let r = report(Def::Divides, "-3", "12");
        assert!(r.certificate.contains("(−4)"));
        assert!(r.verdict.contains("true"));
        let r = report(Def::Divides, "0", "5");
        assert!(r.verdict.contains("not defined"));
        let r = report(Def::Divides, "4", "10");
        assert!(r.certificate.contains("4·2 = 8 < 10 < 12 = 4·3"));
        assert!(report(Def::Divides, "5", "0").verdict.contains("true"));
        assert!(report(Def::Divides, "0", "0")
            .verdict
            .contains("not defined"));
    }

    #[test]
    fn order_cases() {
        assert!(report(Def::Ge, "4", "7").certificate.contains("∉ ℕ"));
        assert!(report(Def::Gt, "4", "4").verdict.contains("false"));
        assert!(report(Def::Ge, "4", "4").verdict.contains("true"));
        let _ = report(Def::Ge, "-9223372036854775808", "9223372036854775807");
    }

    #[test]
    fn primes_and_neither() {
        assert!(report(Def::Prime, "1", "").verdict.contains("neither"));
        assert!(report(Def::Composite, "0", "").verdict.contains("neither"));
        assert!(report(Def::Prime, "-7", "").verdict.contains("neither"));
        assert_eq!(
            report(Def::Prime, "13", "").list.map(|l| l.items),
            Some(vec![1, 13])
        );
        assert!(report(Def::Composite, "91", "")
            .certificate
            .contains("7·13"));
        assert!(is_err(Def::Prime, "1000000000001", ""));
        assert!(report(Def::Prime, "-9223372036854775808", "")
            .verdict
            .contains("neither"));
    }

    #[test]
    fn parity_gcd_abs() {
        assert!(report(Def::Odd, "-7", "")
            .certificate
            .contains("2·(−4) + 1"));
        assert!(report(Def::Even, "0", "").verdict.contains("is even"));
        assert!(report(Def::Even, "7", "").verdict.contains("not even"));
        let g = report(Def::Gcd, "84", "36");
        assert_eq!(g.verdict, "gcd(84, 36) = 12");
        assert_eq!(g.list.and_then(|l| l.ring), Some(12));
        assert!(is_err(Def::Gcd, "0", "5"));
        assert!(is_err(Def::Gcd, "-4", "6"));
        assert!(is_err(Def::Gcd, "10000001", "3"));
        assert_eq!(report(Def::Abs, "-5", "").verdict, "|−5| = 5");
        assert_eq!(report(Def::Abs, "0", "").verdict, "|0| = 0");
        let _ = report(Def::Abs, "-9223372036854775808", "");
    }
}
