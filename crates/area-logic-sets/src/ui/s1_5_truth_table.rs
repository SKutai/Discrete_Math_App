//! Lab "Truth-table workbench" (Notes §1.5).
//!
//! Test ids all start with `truth-table-workbench-`: `input`, `palette-<name>`,
//! `error`, `order-standard`, `order-notes`, `start-over`, `next`, `show-all`,
//! `steps`, `table`, `head-<j>`, `row-<i>` (attributes `data-assignment`,
//! `data-target`), `cell-<i>-<j>`, `quiz-toggle`, `quiz-<i>`, `check`,
//! `quiz-result`, `verdict`, `why`, `why-row`, `hint`.

use std::collections::BTreeMap;

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::widgets::{FormulaError, FormulaInput, SymbolKey, BTN_ON_STYLE, BTN_STYLE};
use crate::content::s1_5::{LAB_TRUTH_TABLE, SECTION};
use crate::engine::eval::eval;
use crate::engine::expr::{vars, BinOp, Expr, Mode};
use crate::engine::logic::{classify, Class};
use crate::engine::parser::parse;
use crate::engine::print::{to_tex, to_text};
use crate::engine::table::{truth_table, RowOrder, TruthTable};

const P: &str = "truth-table-workbench";
const DEFAULT_FORMULA: &str = "P ⇒ (Q ∨ R)";

// ---------------------------------------------------------------------------
// Pure part: input to outcome, explanations
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Parsed {
    pub expr: Expr,
    /// Canonical plain text, used to detect "the formula changed".
    pub text: String,
    /// The table, or the reason there is none.
    pub table: Result<TruthTable, String>,
    pub class: Class,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Outcome {
    Empty,
    Bad(FormulaError),
    Ok(Box<Parsed>),
}

pub(super) fn compute(input: &str, order: RowOrder) -> Outcome {
    if input.trim().is_empty() {
        return Outcome::Empty;
    }
    match parse(input, Mode::Logic) {
        Err(e) => Outcome::Bad(FormulaError {
            message: format!("{} (near character {})", e.message, e.span.start + 1),
            span: e.span,
        }),
        Ok(expr) => {
            let table = truth_table(&expr, order).map_err(|e| e.to_string());
            let class = classify(&expr);
            Outcome::Ok(Box::new(Parsed {
                text: to_text(&expr, Mode::Logic),
                expr,
                table,
                class,
            }))
        }
    }
}

fn tf(b: bool) -> &'static str {
    if b {
        "T"
    } else {
        "F"
    }
}

fn row_key(asg: &[(char, bool)]) -> String {
    asg.iter().map(|(_, b)| tf(*b)).collect()
}

fn asg_text(asg: &[(char, bool)]) -> String {
    if asg.is_empty() {
        return "no variables".to_string();
    }
    asg.iter()
        .map(|(c, b)| format!("{c} = {}", tf(*b)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One line of the evaluation of a formula under an assignment.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub tex: String,
    pub value: bool,
    pub reason: String,
}

/// Value of every non-atomic subformula of `e` under `a`, each with the rule that gives it.
pub(super) fn explain(e: &Expr, a: &[(char, bool)]) -> Vec<Line> {
    let mut out = Vec::new();
    for s in crate::engine::expr::subformulas(e) {
        let value = eval(&s, a);
        let reason = match &s {
            Expr::Not(x) => format!(
                "{} is {}, and ∼ turns {} into {}.",
                to_text(x, Mode::Logic),
                tf(eval(x, a)),
                tf(eval(x, a)),
                tf(value)
            ),
            Expr::Bin(op, x, y) => {
                let (l, r) = (eval(x, a), eval(y, a));
                let rule = match op {
                    BinOp::And => "∧ is T only when both sides are T",
                    BinOp::Or => "∨ is F only when both sides are F",
                    BinOp::Implies => "⇒ is F only when the left side is T and the right side is F",
                    BinOp::Iff => "⇔ is T exactly when both sides have the same value",
                    BinOp::Diff | BinOp::SymDiff => "this connective compares the two sides",
                };
                format!(
                    "left side {} is {}, right side {} is {}; {rule}.",
                    to_text(x, Mode::Logic),
                    tf(l),
                    to_text(y, Mode::Logic),
                    tf(r)
                )
            }
            Expr::Var(c) => format!("{c} is {} in this row.", tf(value)),
            Expr::Const(_) => "a constant.".to_string(),
        };
        out.push(Line {
            tex: to_tex(&s, Mode::Logic),
            value,
            reason,
        });
    }
    out
}

/// Sentence for the verdict line.
fn verdict_text(c: &Class) -> String {
    match c {
        Class::Tautology => "Tautology: the target column is T in every row.".to_string(),
        Class::Contradiction => "Contradiction: the target column is F in every row.".to_string(),
        Class::Neither { true_at, false_at } => format!(
            "Neither a tautology nor a contradiction: T at {}, F at {}.",
            asg_text(true_at),
            asg_text(false_at)
        ),
        Class::TooManyVars { found } => format!(
            "This formula has {found} variables, too many to classify here; use at most 10."
        ),
    }
}

/// Score of the quiz: (wrong, empty) counts, keyed by assignment.
pub(super) fn score(table: &TruthTable, answers: &BTreeMap<String, bool>) -> (usize, usize) {
    let mut wrong = 0;
    let mut empty = 0;
    for r in &table.rows {
        let truth = r.values.last().copied().unwrap_or(false);
        match answers.get(&row_key(&r.assignment)) {
            None => empty += 1,
            Some(a) if *a != truth => wrong += 1,
            Some(_) => {}
        }
    }
    (wrong, empty)
}

// ---------------------------------------------------------------------------
// The lab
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
        k(" ⇒ ", "⇒", "implies"),
        k(" ⇔ ", "⇔", "iff"),
        k("(", "(", "open"),
        k(")", ")", "close"),
        k("T", "T", "true"),
        k("F", "F", "false"),
        k("P", "P", "p"),
        k("Q", "Q", "q"),
        k("R", "R", "r"),
    ]
}

fn focus_row(i: usize) {
    if let Some(el) = document().get_element_by_id(&format!("{P}-row-{i}")) {
        if let Ok(h) = el.dyn_into::<leptos::web_sys::HtmlElement>() {
            let _ = h.focus();
        }
    }
}

const CELL: &str =
    "padding:4px 12px;text-align:center;border:1px solid var(--line);min-width:2.4rem;";

#[component]
pub fn TruthTableWorkbench() -> impl IntoView {
    let text = RwSignal::new(DEFAULT_FORMULA.to_string());
    let order = RwSignal::new(RowOrder::Standard);
    // How many computed columns are visible (usize::MAX = all).
    let shown = RwSignal::new(usize::MAX);
    let quiz = RwSignal::new(false);
    let answers = RwSignal::new(BTreeMap::<String, bool>::new());
    let checked = RwSignal::new(false);
    let active = RwSignal::new(None::<usize>);

    let outcome = Memo::new(move |_| compute(&text.get(), order.get()));
    // Changes only when the formula itself changes (not on re-spacing or row order).
    let canon = Memo::new(move |_| match outcome.get() {
        Outcome::Ok(p) => p.text,
        _ => String::new(),
    });
    Effect::new(move |_| {
        canon.track();
        answers.set(BTreeMap::new());
        checked.set(false);
        active.set(None);
        shown.set(usize::MAX);
    });

    let error = Signal::derive(move || match outcome.get() {
        Outcome::Bad(e) => Some(e),
        _ => None,
    });

    let info = crate::content::s1_5::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_TRUTH_TABLE)
        .expect("truth-table lab is registered");

    let ncols = move || match outcome.get() {
        Outcome::Ok(p) => p.table.as_ref().map(|t| t.columns.len()).unwrap_or(0),
        _ => 0,
    };
    let visible = move || shown.get().min(ncols());
    let next = move || shown.set((visible() + 1).min(ncols()));
    // (`>=` inside an attribute of `view!` would be read as the end of the tag.)
    let all_shown = move || visible() >= ncols();

    let set_answer = move |key: String, v: Option<bool>| {
        answers.update(|m| match v {
            Some(b) => {
                m.insert(key, b);
            }
            None => {
                m.remove(&key);
            }
        });
        checked.set(false);
    };

    let table_view = move || {
        let Outcome::Ok(p) = outcome.get() else {
            return ().into_any();
        };
        let table = match &p.table {
            Ok(t) => t.clone(),
            Err(msg) => {
                return view! {
                    <p class="lab-error" role="alert" data-testid=format!("{P}-error-table")>
                        {msg.clone()}
                    </p>
                }
                .into_any();
            }
        };
        let nv = table.vars.len();
        let ncol = table.columns.len();
        let n_visible = visible();
        let in_quiz = quiz.get();
        let is_checked = checked.get();
        let ans = answers.get();

        let mut heads = Vec::new();
        for (i, v) in table.vars.iter().enumerate() {
            heads.push(
                view! {
                    <th scope="col" style=CELL data-testid=format!("{P}-head-in-{i}")>
                        <Math tex=v.to_string() />
                    </th>
                }
                .into_any(),
            );
        }
        for (j, c) in table.columns.iter().enumerate() {
            let is_target = j + 1 == ncol;
            if j >= n_visible && !is_target {
                continue;
            }
            if is_target && !in_quiz && j >= n_visible {
                continue;
            }
            heads.push(
                view! {
                    <th
                        scope="col"
                        style=format!("{CELL}{}", if is_target { "background:var(--accent-soft);" } else { "" })
                        data-testid=format!("{P}-head-{j}")
                        data-formula=to_text(&c.expr, Mode::Logic)
                    >
                        <Math tex=c.tex.clone() />
                    </th>
                }
                .into_any(),
            );
        }

        let rows = table
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let key = row_key(&r.assignment);
                let target = r.values.last().copied().unwrap_or(false);
                let mut cells = Vec::new();
                for (_, b) in &r.assignment {
                    cells.push(
                        view! { <td style=CELL>{tf(*b)}</td> }.into_any(),
                    );
                }
                for (j, v) in r.values.iter().enumerate() {
                    let is_target = j + 1 == ncol;
                    if j >= n_visible && !is_target {
                        continue;
                    }
                    if is_target && !in_quiz && j >= n_visible {
                        continue;
                    }
                    if is_target && in_quiz {
                        let given = ans.get(&key).copied();
                        let state = match (is_checked, given) {
                            (_, None) => "empty",
                            (false, Some(_)) => "filled",
                            (true, Some(g)) if g == target => "right",
                            (true, Some(_)) => "wrong",
                        };
                        let style = match state {
                            "wrong" => "background:var(--warm-soft);color:var(--warm);border:2px solid var(--warm);font-weight:700;",
                            "right" => "background:var(--ok-soft);color:var(--ok);border:1px solid var(--ok);",
                            _ => "background:var(--panel);border:1px solid var(--line);",
                        };
                        let k1 = key.clone();
                        let k2 = key.clone();
                        cells.push(
                            view! {
                                <td style=CELL>
                                    <button
                                        type="button"
                                        style=format!("{style}min-width:2.6rem;padding:3px 8px;border-radius:6px;cursor:pointer;")
                                        data-testid=format!("{P}-quiz-{i}")
                                        data-state=state
                                        aria-label=format!("Value in row {}: {}", i + 1, given.map(tf).unwrap_or("not filled in"))
                                        on:click=move |_| {
                                            let cur = answers.get_untracked().get(&k1).copied();
                                            set_answer(k1.clone(), match cur { None => Some(true), Some(true) => Some(false), Some(false) => None });
                                        }
                                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                            match ev.key().as_str() {
                                                "t" | "T" => { ev.prevent_default(); set_answer(k2.clone(), Some(true)); }
                                                "f" | "F" => { ev.prevent_default(); set_answer(k2.clone(), Some(false)); }
                                                "Backspace" | "Delete" => { ev.prevent_default(); set_answer(k2.clone(), None); }
                                                _ => {}
                                            }
                                        }
                                    >
                                        {given.map(tf).unwrap_or("?")}
                                    </button>
                                </td>
                            }
                            .into_any(),
                        );
                    } else {
                        let strong = if is_target { "background:var(--accent-soft);" } else { "" };
                        let red = if !*v { "color:var(--warm);" } else { "" };
                        cells.push(
                            view! {
                                <td
                                    style=format!("{CELL}{strong}{red}")
                                    data-testid=format!("{P}-cell-{i}-{j}")
                                    data-value=tf(*v)
                                >
                                    {tf(*v)}
                                </td>
                            }
                            .into_any(),
                        );
                    }
                }
                let asg = r.assignment.clone();
                let is_active = active.get() == Some(i);
                view! {
                    <tr
                        id=format!("{P}-row-{i}")
                        tabindex="0"
                        data-testid=format!("{P}-row-{i}")
                        data-assignment=row_key(&asg)
                        data-target=tf(target)
                        aria-selected=is_active.to_string()
                        style=if is_active { "background:var(--ok-soft);cursor:pointer;" } else { "cursor:pointer;" }
                        on:mouseenter=move |_| active.set(Some(i))
                        on:focus=move |_| active.set(Some(i))
                        on:click=move |_| active.set(Some(i))
                        on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                            match ev.key().as_str() {
                                "ArrowDown" if i + 1 < nrows_hint(nv) => { ev.prevent_default(); focus_row(i + 1); }
                                "ArrowUp" if i > 0 => { ev.prevent_default(); focus_row(i - 1); }
                                _ => {}
                            }
                        }
                    >
                        {cells}
                    </tr>
                }
            })
            .collect_view();

        view! {
            <div
                style="overflow-x:auto;margin:10px 0"
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    if ev.key() == "ArrowRight" && !quiz.get_untracked() {
                        ev.prevent_default();
                        next();
                    }
                }
            >
                <table
                    data-testid=format!("{P}-table")
                    style="border-collapse:collapse;background:var(--panel)"
                    aria-label="Truth table"
                >
                    <thead><tr>{heads}</tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        }
        .into_any()
    };

    let quiz_panel = move || {
        if !quiz.get() {
            return ().into_any();
        }
        let Outcome::Ok(p) = outcome.get() else {
            return ().into_any();
        };
        let Ok(table) = p.table.clone() else {
            return ().into_any();
        };
        let n = table.rows.len();
        let msg = move || {
            if !checked.get() {
                return format!(
                    "Click a cell (or focus it and press T or F) to fill in the target column for all {n} rows, then press Check."
                );
            }
            let (wrong, empty) = score(&table, &answers.get());
            let filled = n - empty;
            match (wrong, empty) {
                (0, 0) => format!("All {n} cells are correct."),
                (0, e) => format!("The {filled} cells you filled in are correct; {e} still empty."),
                (w, 0) => format!(
                    "{w} of {n} cells are wrong (marked in red). Open the marked row to see why."
                ),
                (w, e) => format!("{w} wrong (marked in red), {e} still empty."),
            }
        };
        view! {
            <div>
                <button
                    type="button"
                    style=BTN_STYLE
                    data-testid=format!("{P}-check")
                    on:click=move |_| checked.set(true)
                >
                    "Check"
                </button>
                <button
                    type="button"
                    style=BTN_STYLE
                    data-testid=format!("{P}-quiz-clear")
                    on:click=move |_| { answers.set(BTreeMap::new()); checked.set(false); }
                >
                    "Clear answers"
                </button>
                <p role="status" data-testid=format!("{P}-quiz-result")>{msg}</p>
            </div>
        }
        .into_any()
    };

    let verdict_view = move || {
        if quiz.get() && !checked.get() {
            return ().into_any();
        }
        match outcome.get() {
        Outcome::Ok(p) => {
            let t = verdict_text(&p.class);
            let hint = matches!(p.class, Class::Neither { .. }).then_some(());
            let _ = hint;
            view! {
                <p role="status" data-testid=format!("{P}-verdict") style="font-weight:600">{t}</p>
            }
            .into_any()
        }
        Outcome::Empty => view! {
            <p role="status" data-testid=format!("{P}-hint") class="lab-note">
                "Type a formula such as P ⇒ (Q ∨ R), or use the symbol buttons. Variables are capital letters; T and F are the constants."
            </p>
        }
        .into_any(),
        Outcome::Bad(_) => ().into_any(),
    }
    };

    let why_view = move || {
        let Outcome::Ok(p) = outcome.get() else {
            return view! {
                <p>"Once the formula is readable, this panel explains each value: hover or focus a row to see how every part of the formula gets its value in that row."</p>
            }
            .into_any();
        };
        let general = match &p.class {
            Class::Tautology => view! { <p>"No row makes the formula false, so it is a tautology (Notes §1.5, p. 41)."</p> }.into_any(),
            Class::Contradiction => view! { <p>"No row makes the formula true, so it is a contradiction (Notes §1.5, p. 41)."</p> }.into_any(),
            Class::Neither { true_at, false_at } => view! {
                <p>
                    "One row where it is true (" {asg_text(true_at)} ") and one where it is false (" {asg_text(false_at)}
                    ") show that it is neither a tautology nor a contradiction."
                </p>
            }
            .into_any(),
            Class::TooManyVars { .. } => view! { <p>{verdict_text(&p.class)}</p> }.into_any(),
        };
        let row = match (&p.table, active.get()) {
            (Ok(t), Some(i)) if i < t.rows.len() => {
                let r = &t.rows[i];
                let lines = explain(&p.expr, &r.assignment);
                let total = eval(&p.expr, &r.assignment);
                let items = lines
                    .into_iter()
                    .map(|l| {
                        view! {
                            <li>
                                <Math tex=l.tex />
                                " = " <strong>{tf(l.value)}</strong> ": " {l.reason}
                            </li>
                        }
                    })
                    .collect_view();
                let atomic = (!vars(&p.expr).is_empty() && p.expr.is_atomic())
                    .then(|| view! { <li>"The formula is a single variable, so its value is the one given."</li> });
                view! {
                    <div data-testid=format!("{P}-why-row")>
                        <p>
                            "Row " {i + 1} ": " {asg_text(&r.assignment)} ". The whole formula is " <strong>{tf(total)}</strong> "."
                        </p>
                        <ol style="margin:4px 0 8px 18px">{items}{atomic}</ol>
                    </div>
                }
                .into_any()
            }
            (Ok(_), _) => view! { <p class="lab-note">"Hover or focus a row to see how each part gets its value there."</p> }.into_any(),
            _ => ().into_any(),
        };
        view! { <div>{general}{row}</div> }.into_any()
    };

    let steps_note = move || match outcome.get() {
        Outcome::Ok(p) if p.table.is_ok() => {
            let n = ncols();
            let v = visible();
            Some(format!("Showing {v} of {n} columns."))
        }
        _ => None,
    };

    let order_note = move || {
        match outcome.get() {
        Outcome::Ok(p) => match &p.table {
            Ok(t) if t.vars.len() != 3 && order.get() == RowOrder::Notes => Some(
                "The notes' order differs from the standard one only for three variables, so nothing changes here.",
            ),
            _ => None,
        },
        _ => None,
    }
    };

    let _ = SECTION;
    view! {
        <LabFrame info=info>
            <FormulaInput
                prefix=P
                label="Formula"
                text=text
                symbols=symbols()
                error=error
                on_enter=Callback::new(move |_| shown.set(usize::MAX))
            />
            <div class="controls" style="align-items:center">
                <span class="lab-note">"Row order:"</span>
                <button
                    type="button"
                    style=move || if order.get() == RowOrder::Standard { BTN_ON_STYLE } else { BTN_STYLE }
                    aria-pressed=move || (order.get() == RowOrder::Standard).to_string()
                    data-testid=format!("{P}-order-standard")
                    on:click=move |_| order.set(RowOrder::Standard)
                >
                    "standard"
                </button>
                <button
                    type="button"
                    style=move || if order.get() == RowOrder::Notes { BTN_ON_STYLE } else { BTN_STYLE }
                    aria-pressed=move || (order.get() == RowOrder::Notes).to_string()
                    data-testid=format!("{P}-order-notes")
                    on:click=move |_| order.set(RowOrder::Notes)
                >
                    "notes"
                </button>
                <button
                    type="button"
                    style=move || if quiz.get() { BTN_ON_STYLE } else { BTN_STYLE }
                    aria-pressed=move || quiz.get().to_string()
                    data-testid=format!("{P}-quiz-toggle")
                    on:click=move |_| { quiz.update(|q| *q = !*q); checked.set(false); }
                >
                    "Quiz me"
                </button>
            </div>
            <p class="lab-note">{order_note}</p>
            <div class="controls" style="align-items:center">
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-start-over") on:click=move |_| shown.set(0)>
                    "Start over"
                </button>
                <button
                    type="button"
                    style=BTN_STYLE
                    data-testid=format!("{P}-next")
                    on:click=move |_| next()
                    disabled=all_shown
                >
                    "Next column"
                </button>
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-show-all") on:click=move |_| shown.set(usize::MAX)>
                    "Show all"
                </button>
                <span class="lab-note" data-testid=format!("{P}-steps")>{steps_note}</span>
            </div>
            {table_view}
            {quiz_panel}
            {verdict_view}
            <Show when=move || !(quiz.get() && !checked.get())>
                <div data-testid=format!("{P}-why")>
                    <WhyPanel>{why_view}</WhyPanel>
                </div>
            </Show>
        </LabFrame>
    }
}

/// Row count of a table over `n` variables (rows are `2^n`).
fn nrows_hint(n: usize) -> usize {
    1usize << n.min(10)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str, o: RowOrder) -> Parsed {
        match compute(s, o) {
            Outcome::Ok(p) => *p,
            other => panic!("{s}: {other:?}"),
        }
    }

    #[test]
    fn acceptance_formula() {
        let p = ok("P => Q | R", RowOrder::Standard);
        let t = p.table.unwrap();
        assert_eq!(t.rows.len(), 8);
        let falses: Vec<String> = t
            .rows
            .iter()
            .filter(|r| !r.values.last().unwrap())
            .map(|r| row_key(&r.assignment))
            .collect();
        assert_eq!(falses, vec!["TFF"]);
        let n = ok("P => Q | R", RowOrder::Notes).table.unwrap();
        assert_eq!(row_key(&n.rows[4].assignment), "TFF");
        assert_eq!(
            t.columns.last().unwrap().expr,
            n.columns.last().unwrap().expr
        );
    }

    #[test]
    fn errors_and_verdicts() {
        match compute("P & Q | R", RowOrder::Standard) {
            Outcome::Bad(e) => assert!(
                e.message.to_lowercase().contains("bracket"),
                "{}",
                e.message
            ),
            o => panic!("{o:?}"),
        }
        assert!(matches!(
            ok("X & ~X", RowOrder::Standard).class,
            Class::Contradiction
        ));
        assert!(matches!(
            ok("P | ~P", RowOrder::Standard).class,
            Class::Tautology
        ));
        assert!(matches!(compute("   ", RowOrder::Standard), Outcome::Empty));
        assert!(ok("A & B & C & D & E & G", RowOrder::Standard)
            .table
            .is_err());
    }

    #[test]
    fn compute_never_panics() {
        for s in [
            "",
            "abc",
            "((",
            "))",
            "P ⇒",
            "∼",
            "1e3",
            "😀",
            "P ∧ 😀",
            "[P)",
            "T",
            "F",
            "P",
            &"(".repeat(5000),
            &"P ∧ ".repeat(500),
            "P ⇒ Q ⇒ R",
            "\u{0}",
            "∅",
        ] {
            let _ = compute(s, RowOrder::Notes);
            let _ = compute(s, RowOrder::Standard);
        }
    }

    #[test]
    fn explain_names_each_part() {
        let e = parse("P ⇒ (Q ∨ R)", Mode::Logic).unwrap();
        let lines = explain(&e, &[('P', true), ('Q', false), ('R', false)]);
        assert_eq!(lines.len(), 2);
        assert!(!lines[0].value && !lines[1].value);
        assert!(lines[1].reason.contains('⇒'));
        // single variable: nothing to explain, no panic
        assert!(explain(&Expr::Var('P'), &[]).is_empty());
    }

    #[test]
    fn quiz_scores_by_assignment() {
        let t = ok("P ∧ Q", RowOrder::Standard).table.unwrap();
        let mut a = BTreeMap::new();
        a.insert("TT".to_string(), false); // wrong
        a.insert("FF".to_string(), false); // right
        assert_eq!(score(&t, &a), (1, 2));
        // row order does not matter
        let n = ok("P ∧ Q", RowOrder::Notes).table.unwrap();
        assert_eq!(score(&n, &a), (1, 2));
    }
}
