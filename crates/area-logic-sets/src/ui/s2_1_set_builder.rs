//! Lab "Set-builder playground and subset checker" (Notes §2.1, Definition 2.1.0.3).
//!
//! Test ids all start with `set-builder-playground-`: `win-z`, `win-n`, `lo`, `hi`, `win-error`,
//! per set `s` in {`a`, `b`}: `s-formula-input` (+ `-palette-<name>`, `-error`), `s-atom-<P|Q|R>`,
//! `s-atom-<L>-error`, `s-chip-<n>`, `s-def`, `s-list`, `s-count`; and `verdict`, `witness`,
//! `missing`, `chips`, `chip-<x>`, `reverse`, `equal`, `blocked`, `why`.

use std::ops::Range;

use dm_ui_kit::{parse_lab_int, LabFrame, Math, VerdictLine, WhyPanel};
use leptos::prelude::*;

use super::widgets::{FormulaError, FormulaInput, SymbolKey, BTN_ON_STYLE, BTN_STYLE};
use crate::content::s2_1::LAB_SET_BUILDER;
use crate::engine::builder::{list, subset_witness, Atom, Pred, Window};
use crate::engine::expr::{vars, BinOp, Expr, Mode};
use crate::engine::parser::parse;
use crate::engine::print::to_text;

const P: &str = "set-builder-playground";
const A_PREFIX: &str = "set-builder-playground-a-formula";
const B_PREFIX: &str = "set-builder-playground-b-formula";
/// The letters that have an atom field.
const LETTERS: [char; 3] = ['P', 'Q', 'R'];
/// Most elements printed in a list or drawn as chips.
const SHOW_MAX: usize = 120;

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

/// Why a set description could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PredError {
    /// Problem in the formula; `span` is a character range of the formula text.
    Formula { span: Range<usize>, message: String },
    /// Problem in the condition attached to one letter.
    Atom { letter: char, message: String },
}

/// Read a set description: a logic formula over `P`, `Q`, `R` and the condition behind each letter.
/// Only the letters the formula uses need a condition. Total: never panics.
pub(super) fn parse_pred(formula: &str, atoms: &[String; 3]) -> Result<Pred, PredError> {
    if formula.trim().is_empty() {
        return Err(PredError::Formula {
            span: 0..0,
            message: "Type a formula such as P, or P ∧ ∼Q, built from the letters P, Q, R."
                .to_string(),
        });
    }
    let expr = parse(formula, Mode::Logic).map_err(|e| PredError::Formula {
        span: e.span,
        message: e.message,
    })?;
    let used = vars(&expr);
    for v in &used {
        if !LETTERS.contains(v) {
            let at = formula.chars().position(|c| c == *v).unwrap_or(0);
            return Err(PredError::Formula {
                span: at..at + 1,
                message: format!("The letter {v} has no condition. Use the letters P, Q and R."),
            });
        }
    }
    let mut bound = Vec::new();
    for v in used {
        let i = LETTERS.iter().position(|l| *l == v).unwrap_or(0);
        let text = atoms[i].trim();
        if text.is_empty() {
            return Err(PredError::Atom {
                letter: v,
                message: format!(
                    "Fill in the condition for {v}, for example 4 | x, even, prime, x < 5 or x^2 = 1."
                ),
            });
        }
        let atom = Atom::parse(text).map_err(|e| PredError::Atom {
            letter: v,
            message: e.to_string(),
        })?;
        bound.push((v, atom));
    }
    let pred = Pred::new(bound, expr);
    pred.check().map_err(|e| PredError::Formula {
        span: 0..0,
        message: e.to_string(),
    })?;
    Ok(pred)
}

/// Read the window controls. `lo_text` is ignored for ℕ (the window starts at 0).
pub(super) fn parse_window(is_n: bool, lo_text: &str, hi_text: &str) -> Result<Window, String> {
    let hi = parse_lab_int(hi_text).ok_or_else(|| {
        "The upper end of the window must be a whole number such as 20 or -5 (digits only)."
            .to_string()
    })?;
    let w = if is_n {
        Window::N { hi }
    } else {
        let lo = parse_lab_int(lo_text).ok_or_else(|| {
            "The lower end of the window must be a whole number such as -10 (digits only)."
                .to_string()
        })?;
        Window::Z { lo, hi }
    };
    w.values().map_err(|e| e.to_string())?;
    Ok(w)
}

/// Everything the checker shows for one window and two sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Report {
    pub a: Vec<i64>,
    pub b: Vec<i64>,
    /// Smallest `x` in A and not in B.
    pub witness: Option<i64>,
    /// How many elements of A are not in B.
    pub missing: usize,
    /// Smallest `x` in B and not in A.
    pub reverse_witness: Option<i64>,
}

pub(super) fn analyse(w: &Window, a: &Pred, b: &Pred) -> Result<Report, String> {
    let la = list(w, a).map_err(|e| e.to_string())?;
    let lb = list(w, b).map_err(|e| e.to_string())?;
    let witness = subset_witness(w, a, b).map_err(|e| e.to_string())?;
    let reverse_witness = subset_witness(w, b, a).map_err(|e| e.to_string())?;
    let missing = la.iter().filter(|x| lb.binary_search(x).is_err()).count();
    Ok(Report {
        a: la,
        b: lb,
        witness,
        missing,
        reverse_witness,
    })
}

/// `{0, 4, 8}`, or `∅`; long lists are cut after `SHOW_MAX` elements.
pub(super) fn set_text(v: &[i64]) -> String {
    if v.is_empty() {
        return "∅".to_string();
    }
    let shown: Vec<String> = v.iter().take(SHOW_MAX).map(|x| x.to_string()).collect();
    if v.len() > SHOW_MAX {
        format!("{{{}, … ({} more)}}", shown.join(", "), v.len() - SHOW_MAX)
    } else {
        format!("{{{}}}", shown.join(", "))
    }
}

/// TeX of the condition with each letter replaced by its atom.
pub(super) fn cond_tex(p: &Pred) -> String {
    fn atom(p: &Pred, c: char) -> String {
        p.atoms
            .get(&c)
            .map(|a| a.to_tex())
            .unwrap_or_else(|| c.to_string())
    }
    fn go(p: &Pred, e: &Expr, top: bool) -> String {
        match e {
            Expr::Const(true) => "\\text{true}".to_string(),
            Expr::Const(false) => "\\text{false}".to_string(),
            Expr::Var(c) => {
                if top {
                    atom(p, *c)
                } else {
                    format!("({})", atom(p, *c))
                }
            }
            Expr::Not(x) => match **x {
                Expr::Var(c) => format!("\\sim ({})", atom(p, c)),
                Expr::Bin(..) => format!("\\sim ({})", go(p, x, true)),
                _ => format!("\\sim {}", go(p, x, false)),
            },
            Expr::Bin(op, l, r) => {
                let wrap = |x: &Expr| match x {
                    Expr::Bin(..) => format!("({})", go(p, x, true)),
                    _ => go(p, x, false),
                };
                let sym = match op {
                    BinOp::And => "\\wedge",
                    BinOp::Or => "\\vee",
                    BinOp::Implies => "\\Rightarrow",
                    BinOp::Iff => "\\Leftrightarrow",
                    BinOp::Diff => "\\setminus",
                    BinOp::SymDiff => "\\triangle",
                };
                format!("{} {sym} {}", wrap(l), wrap(r))
            }
        }
    }
    go(p, &p.expr, true)
}

/// A sentence saying what each letter of the condition is at `x`.
pub(super) fn explain(p: &Pred, x: i64) -> String {
    let used = vars(&p.expr);
    let parts: Vec<String> = p
        .atoms
        .iter()
        .filter(|(c, _)| used.contains(c))
        .map(|(c, a)| {
            format!(
                "{c} (“{}”) is {}",
                a.to_text(),
                if a.holds(x) { "true" } else { "false" }
            )
        })
        .collect();
    let whole = if p.holds(x) { "true" } else { "false" };
    let formula = to_text(&p.expr, Mode::Logic);
    if parts.is_empty() {
        format!("At x = {x} the condition {formula} is {whole}.")
    } else {
        format!(
            "At x = {x}: {}. So the condition {formula} is {whole}.",
            parts.join("; ")
        )
    }
}

fn window_tex(w: &Window) -> &'static str {
    match w {
        Window::Z { .. } => "\\mathbb{Z}",
        Window::N { .. } => "\\mathbb{N}",
    }
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

fn symbols() -> Vec<SymbolKey> {
    let k = |insert, label, name| SymbolKey {
        insert,
        label,
        name,
    };
    vec![
        k("∼", "∼", "not"),
        k(" ∧ ", "∧", "and"),
        k(" ∨ ", "∨", "or"),
        k("(", "(", "open"),
        k(")", ")", "close"),
        k("P", "P", "p"),
        k("Q", "Q", "q"),
        k("R", "R", "r"),
    ]
}

const CHIPS: [(&str, &str); 8] = [
    ("4 | x", "4 | x"),
    ("2 | x", "2 | x"),
    ("x is even", "even"),
    ("x is odd", "odd"),
    ("x is prime", "prime"),
    ("x < 5", "x < 5"),
    ("x² = 1", "x^2 = 1"),
    ("x² < 10", "x^2 < 10"),
];

#[derive(Clone, Copy)]
struct SetState {
    formula: RwSignal<String>,
    atoms: [RwSignal<String>; 3],
    target: RwSignal<usize>,
    pred: Memo<Result<Pred, PredError>>,
}

impl SetState {
    fn new(formula: &str, p_atom: &str) -> SetState {
        let formula = RwSignal::new(formula.to_string());
        let atoms = [
            RwSignal::new(p_atom.to_string()),
            RwSignal::new(String::new()),
            RwSignal::new(String::new()),
        ];
        let pred = Memo::new(move |_| {
            let texts = [atoms[0].get(), atoms[1].get(), atoms[2].get()];
            parse_pred(&formula.get(), &texts)
        });
        SetState {
            formula,
            atoms,
            target: RwSignal::new(0),
            pred,
        }
    }
}

#[component]
fn SetPane(
    name: &'static str,
    prefix: &'static str,
    state: SetState,
    win: Memo<Result<Window, String>>,
) -> impl IntoView {
    let id = move |s: &str| format!("{P}-{name}-{s}");
    let upper = name.to_uppercase();
    let formula_error = Signal::derive(move || match state.pred.get() {
        Err(PredError::Formula { span, message }) => Some(FormulaError { span, message }),
        _ => None,
    });
    let atom_fields = LETTERS
        .iter()
        .enumerate()
        .map(|(i, letter)| {
            let letter = *letter;
            let sig = state.atoms[i];
            view! {
                <div>
                    <label class="field"><span>{format!("Condition for {letter}")}</span>
                        <input type="text" autocomplete="off" spellcheck="false"
                            style="font-family:ui-monospace,monospace"
                            data-testid=id(&format!("atom-{letter}"))
                            placeholder=if i == 0 { "" } else { "(unused)" }
                            prop:value=move || sig.get()
                            on:focus=move |_| state.target.set(i)
                            on:input=move |ev| sig.set(event_target_value(&ev)) /></label>
                    {move || match state.pred.get() {
                        Err(PredError::Atom { letter: l, message }) if l == letter => view! {
                            <p class="lab-error" role="alert"
                                data-testid=id(&format!("atom-{letter}-error"))>{message}</p>
                        }.into_any(),
                        _ => ().into_any(),
                    }}
                </div>
            }
        })
        .collect_view();
    let chips = CHIPS
        .iter()
        .enumerate()
        .map(|(n, (label, text))| {
            let text = *text;
            view! {
                <button type="button" style=BTN_STYLE data-testid=id(&format!("chip-{n}"))
                    on:click=move |_| state.atoms[state.target.get_untracked().min(2)].set(text.to_string())>
                    {*label}
                </button>
            }
        })
        .collect_view();
    let upper2 = upper.clone();
    let results = move || {
        let (w, p) = match (win.get(), state.pred.get()) {
            (Ok(w), Ok(p)) => (w, p),
            _ => return ().into_any(),
        };
        match list(&w, &p) {
            Err(e) => view! { <p class="lab-error" role="alert">{e.to_string()}</p> }.into_any(),
            Ok(v) => {
                let def = format!(
                    "{} = \\{{x \\in {} : {}\\}}",
                    upper2,
                    window_tex(&w),
                    cond_tex(&p)
                );
                view! {
                    <div class="lab-results">
                        <p data-testid=id("def")><Math tex=def /></p>
                        <p>"On this window ("{w.describe()}"): "
                            <strong data-testid=id("list")>{set_text(&v)}</strong></p>
                        <p>"Number of elements: "
                            <strong data-testid=id("count")>{v.len().to_string()}</strong></p>
                    </div>
                }
                .into_any()
            }
        }
    };
    view! {
        <div class="lab-pane" style="margin:12px 0">
            <h4>{format!("Set {upper}")}</h4>
            <FormulaInput
                prefix=prefix
                label="Condition on x (formula in P, Q, R)"
                text=state.formula
                symbols=symbols()
                error=formula_error
                on_enter=Callback::new(|_| {})
            />
            <div class="controls">{atom_fields}</div>
            <p class="lab-note" style="margin:6px 0;display:flex;gap:6px;flex-wrap:wrap;align-items:center">
                {move || format!("Insert into the condition for {}: ", LETTERS[state.target.get().min(2)])}
                {chips}
            </p>
            {results}
        </div>
    }
}

#[component]
pub fn SetBuilderPlayground() -> impl IntoView {
    let is_n = RwSignal::new(true);
    let lo = RwSignal::new(String::from("-10"));
    let hi = RwSignal::new(String::from("20"));
    let win = Memo::new(move |_| parse_window(is_n.get(), &lo.get(), &hi.get()));
    let a = SetState::new("P", "4 | x");
    let b = SetState::new("P", "2 | x");
    let info = crate::content::s2_1::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_SET_BUILDER)
        .expect("registered");

    let report = Memo::new(move |_| match (win.get(), a.pred.get(), b.pred.get()) {
        (Ok(w), Ok(pa), Ok(pb)) => Some(analyse(&w, &pa, &pb)),
        _ => None,
    });

    let verdict = move || {
        let Some(rep) = report.get() else {
            let why = match (win.get(), a.pred.get(), b.pred.get()) {
                (Err(_), _, _) => "Fix the window first.",
                (_, Err(_), Err(_)) => "Fix the conditions of both sets first.",
                (_, Err(_), _) => "Fix the condition of set A first.",
                _ => "Fix the condition of set B first.",
            };
            return view! {
                <p class="lab-note" data-testid=format!("{P}-blocked")>
                    {why}" The subset check needs a window and two readable sets."
                </p>
            }
            .into_any();
        };
        let rep = match rep {
            Ok(r) => r,
            Err(m) => return view! { <p class="lab-error" role="alert">{m}</p> }.into_any(),
        };
        let (Ok(pa), Ok(pb)) = (a.pred.get(), b.pred.get()) else {
            return ().into_any();
        };
        let n = rep.a.len();
        let chips = rep
            .a
            .iter()
            .take(SHOW_MAX)
            .map(|x| {
                let x = *x;
                let inside = rep.b.binary_search(&x).is_ok();
                let style = if inside {
                    "display:inline-block;margin:2px;padding:1px 8px;border-radius:10px;background:var(--accent-soft);color:var(--accent)"
                } else {
                    "display:inline-block;margin:2px;padding:1px 8px;border-radius:10px;background:#f3c9b5;color:#7a1f00;font-weight:700"
                };
                view! {
                    <span style=style data-testid=format!("{P}-chip-{x}")
                        data-in-b=inside.to_string()>
                        {format!("{x} {}", if inside { "∈ B" } else { "∉ B" })}
                    </span>
                }
            })
            .collect_view();
        let headline = match rep.witness {
            None if n == 0 => "A ⊆ B on this window, vacuously: A has no element here, so there is nothing to check (the empty set is a subset of every set).".to_string(),
            None => format!("A ⊆ B on this window: all {n} elements of A lie in B."),
            Some(x) => format!(
                "A ⊄ B on this window. Witness: {x} ∈ A but {x} ∉ B (the first such element in the window)."
            ),
        };
        let reverse = match rep.reverse_witness {
            None => "B ⊆ A on this window.".to_string(),
            Some(x) => format!("B ⊄ A on this window. Witness: {x} ∈ B but {x} ∉ A."),
        };
        let equal = if rep.witness.is_none() && rep.reverse_witness.is_none() {
            "A = B on this window: the two lists are the same set."
        } else {
            "A ≠ B on this window."
        };
        let why = match rep.witness {
            Some(x) => view! {
                <div data-testid=format!("{P}-why")>
                    <p>"To show A ⊄ B one element of A that is missing from B is enough."</p>
                    <p><strong>"x = "{x.to_string()}": "</strong>
                        "in A? "{explain(&pa, x)}</p>
                    <p>"in B? "{explain(&pb, x)}</p>
                    <p>{format!("So {x} ∈ A and {x} ∉ B. In all, {} of the {} elements of A on this window are not in B.", rep.missing, n)}</p>
                </div>
            }
            .into_any(),
            None => {
                let first = rep.a.first().copied();
                view! {
                    <div data-testid=format!("{P}-why")>
                        <p>"To show A ⊆ B you take an arbitrary a ∈ A and show a ∈ B. On a finite window the lab can simply test every element of A, and none was missing from B."</p>
                        {match first {
                            Some(x) => view! { <p>"Example, a = "{x.to_string()}": in A? "{explain(&pa, x)}" In B? "{explain(&pb, x)}</p> }.into_any(),
                            None => view! { <p>"A is empty on this window, so the statement “every element of A is in B” holds with nothing to check."</p> }.into_any(),
                        }}
                        <p>"This only covers the window. For all integers you still need an argument, such as the proof of Proposition 2.1.0.5 (Notes §2.1, p. 50)."</p>
                    </div>
                }
                .into_any()
            }
        };
        view! {
            <div class="lab-results">
                <VerdictLine testid=format!("{P}-verdict")>{headline.clone()}</VerdictLine>
                {rep.witness.map(|x| view! {
                    <p>"Witness: "<strong data-testid=format!("{P}-witness")>{x.to_string()}</strong>
                       " ("<span data-testid=format!("{P}-missing")>{rep.missing.to_string()}</span>
                       " elements of A are not in B)"</p>
                })}
                <p data-testid=format!("{P}-chips")>"Elements of A, checked against B: "{chips}
                    {(n > SHOW_MAX).then(|| format!(" … and {} more", n - SHOW_MAX))}</p>
                <p data-testid=format!("{P}-reverse")>{reverse}</p>
                <p data-testid=format!("{P}-equal")>{equal}</p>
                <WhyPanel>{why}</WhyPanel>
            </div>
        }
        .into_any()
    };

    view! {
        <LabFrame info=info>
            <h4>"Window"</h4>
            <p class="lab-note">"A set such as the multiples of 4 is infinite; the lab lists it on a finite window of integers."</p>
            <div class="controls" style="align-items:center">
                <button type="button" data-testid=format!("{P}-win-z")
                    style=move || if is_n.get() { BTN_STYLE } else { BTN_ON_STYLE }
                    on:click=move |_| is_n.set(false)>"ℤ (all integers)"</button>
                <button type="button" data-testid=format!("{P}-win-n")
                    style=move || if is_n.get() { BTN_ON_STYLE } else { BTN_STYLE }
                    on:click=move |_| is_n.set(true)>"ℕ (0, 1, 2, …)"</button>
                <label class="field"><span>"From"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-lo")
                        disabled=move || is_n.get()
                        prop:value=move || if is_n.get() { "0".to_string() } else { lo.get() }
                        on:input=move |ev| lo.set(event_target_value(&ev)) /></label>
                <label class="field"><span>"Up to"</span>
                    <input type="text" inputmode="numeric" data-testid=format!("{P}-hi")
                        prop:value=move || hi.get()
                        on:input=move |ev| hi.set(event_target_value(&ev)) /></label>
            </div>
            {move || win.get().err().map(|m| view! {
                <p class="lab-error" role="alert" data-testid=format!("{P}-win-error")>{m}</p>
            })}
            <SetPane name="a" prefix=A_PREFIX state=a win=win />
            <SetPane name="b" prefix=B_PREFIX state=b win=win />
            <h4>"Is A a subset of B?"</h4>
            {verdict}
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atoms(p: &str, q: &str, r: &str) -> [String; 3] {
        [p.to_string(), q.to_string(), r.to_string()]
    }

    #[test]
    fn lists_and_witness() {
        let w = parse_window(true, "", "20").unwrap();
        let a = parse_pred("P", &atoms("4 | x", "", "")).unwrap();
        let b = parse_pred("P", &atoms("2 | x", "", "")).unwrap();
        let rep = analyse(&w, &a, &b).unwrap();
        assert_eq!(set_text(&rep.a), "{0, 4, 8, 12, 16, 20}");
        assert_eq!(rep.witness, None);
        let rep = analyse(&w, &b, &a).unwrap();
        assert_eq!(rep.witness, Some(2));
        let w = parse_window(false, "-10", "10").unwrap();
        let sq = parse_pred("P", &atoms("x^2 = 1", "", "")).unwrap();
        assert_eq!(set_text(&list(&w, &sq).unwrap()), "{-1, 1}");
    }

    #[test]
    fn windows() {
        assert!(parse_window(true, "", "5000")
            .unwrap_err()
            .contains("too wide"));
        assert!(parse_window(true, "", "abc").is_err());
        assert!(parse_window(false, "x", "3").is_err());
        assert!(parse_window(false, "5", "3").is_err());
        assert!(parse_window(true, "", "-1").is_err());
        assert!(parse_window(false, "-1000000001", "0").is_err());
    }

    #[test]
    fn junk_formulas_never_panic() {
        let at = atoms("4 | x", "bogus", "");
        for f in [
            "",
            "   ",
            "P &",
            "(P",
            "P ∧ Q ∨ R",
            "Z",
            "Q",
            "R",
            "😀",
            "∩",
            "P ⇒ ⇒",
            "((((",
            "T",
            "F",
            "P & ~P",
        ] {
            let _ = parse_pred(f, &at);
        }
        let long = "P ∧ ".repeat(5000);
        assert!(parse_pred(&long, &at).is_err());
        assert!(matches!(
            parse_pred("Q", &at),
            Err(PredError::Atom { letter: 'Q', .. })
        ));
        assert!(matches!(
            parse_pred("Z", &at),
            Err(PredError::Formula { .. })
        ));
        assert!(matches!(
            parse_pred("P ∧ Q ∨ P", &at),
            Err(PredError::Formula { .. })
        ));
        let p = parse_pred("P ∧ ∼P", &at).unwrap();
        assert!(list(&Window::N { hi: 30 }, &p).unwrap().is_empty());
    }

    #[test]
    fn tex_and_explain() {
        let p = parse_pred("P ∧ ∼Q", &atoms("4 | x", "x < 9", "")).unwrap();
        assert_eq!(cond_tex(&p), "(4 \\mid x) \\wedge \\sim (x < 9)");
        assert!(explain(&p, 12).contains("true"));
        let single = parse_pred("P", &atoms("even", "", "")).unwrap();
        assert_eq!(cond_tex(&single), "x \\text{ is even}");
        assert_eq!(set_text(&[]), "∅");
        let many: Vec<i64> = (0..500).collect();
        assert!(set_text(&many).contains("380 more"));
    }
}
