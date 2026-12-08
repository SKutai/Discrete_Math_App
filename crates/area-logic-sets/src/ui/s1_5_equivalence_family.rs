//! Lab "Equivalence checker and implication family" (Notes §1.5).
//!
//! Test ids all start with `equivalence-implication-family-`:
//! equivalence part: `left-input`, `right-input` (+ `-palette-<name>`, `-error`), `preset-<name>`,
//! `swap`, `verdict` (attribute `data-result` = same | differ | incomplete | too-many),
//! `cmp-table`, `cmp-row-<i>` (attributes `data-assignment`, `data-differs`), `cmp-left-<i>`,
//! `cmp-right-<i>`, `first-difference`, `why`;
//! family part: `fam-input` (+ `fam-palette-<name>`, `fam-error`), `fam-preset-<name>`, `fam-table`,
//! `fam-head-<role>` (attributes `data-class`, `data-formula`), `fam-row-<i>`,
//! `fam-cell-<i>-<role>` (attributes `data-value`, `data-class`), `fam-groups`, `fam-message`,
//! `terminology`, `fam-why`. Roles: original, converse, contrapositive, notes-negation, true-negation.

use dm_ui_kit::{LabFrame, Math, WhyPanel};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::s1_5_truth_table::explain;
use super::widgets::{FormulaError, FormulaInput, SymbolKey, BTN_STYLE};
use crate::content::s1_5::LAB_EQUIV;
use crate::engine::eval::Assignment;
use crate::engine::expr::{Expr, Mode};
use crate::engine::family::{compare, family_table, Comparison, FamilyError, FamilyTable, Role};
use crate::engine::logic::{equivalent, Equivalence};
use crate::engine::parser::parse;
use crate::engine::print::{to_tex, to_text};

const P: &str = "equivalence-implication-family";
const LEFT: &str = "equivalence-implication-family-left";
const RIGHT: &str = "equivalence-implication-family-right";
const FAM: &str = "equivalence-implication-family-fam";

// ---------------------------------------------------------------------------
// Pure part
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Side {
    Empty,
    Bad(FormulaError),
    Ok(Expr),
}

pub(super) fn read(input: &str) -> Side {
    if input.trim().is_empty() {
        return Side::Empty;
    }
    match parse(input, Mode::Logic) {
        Err(e) => Side::Bad(FormulaError {
            message: format!("{} (near character {})", e.message, e.span.start + 1),
            span: e.span,
        }),
        Ok(e) => Side::Ok(e),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Verdict {
    /// One of the formulas is missing or unreadable.
    Incomplete,
    Same {
        table: Option<Comparison>,
    },
    Differ {
        assignment: Assignment,
        left: bool,
        right: bool,
        table: Option<Comparison>,
    },
    TooManyVars {
        found: usize,
    },
}

pub(super) fn judge(a: &Side, b: &Side) -> Verdict {
    let (Side::Ok(l), Side::Ok(r)) = (a, b) else {
        return Verdict::Incomplete;
    };
    let table = compare(l, r).ok();
    match equivalent(l, r) {
        Equivalence::Same => Verdict::Same { table },
        Equivalence::Differ {
            assignment,
            left,
            right,
        } => Verdict::Differ {
            assignment,
            left,
            right,
            table,
        },
        Equivalence::TooManyVars { found } => Verdict::TooManyVars { found },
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

#[derive(Clone, Debug, PartialEq)]
pub(super) enum FamOutcome {
    Empty,
    Bad(FormulaError),
    /// Readable, but not usable; the text says why.
    Unusable(String),
    Ok(Box<FamilyTable>),
}

pub(super) fn fam_compute(input: &str) -> FamOutcome {
    match read(input) {
        Side::Empty => FamOutcome::Empty,
        Side::Bad(e) => FamOutcome::Bad(e),
        Side::Ok(e) => match family_table(&e) {
            Ok(t) => FamOutcome::Ok(Box::new(t)),
            Err(FamilyError::NotAnImplication) => FamOutcome::Unusable(
                "The main connective of this formula is not ⇒, so it has no converse or contrapositive. Write an implication such as X ⇒ Y; use brackets around the parts, for example (P ∧ Q) ⇒ R.".to_string(),
            ),
            Err(FamilyError::TooManyVars { found, max }) => FamOutcome::Unusable(format!(
                "This implication has {found} variables; the family view shows at most {max}."
            )),
        },
    }
}

const CLASS_COLOURS: [&str; 5] = ["#cfe0ff", "#ffd9bd", "#cdeedb", "#f1d3f5", "#e6e3d8"];
const CLASS_LETTERS: [&str; 5] = ["a", "b", "c", "d", "e"];

fn colour(class: usize) -> &'static str {
    CLASS_COLOURS[class.min(4)]
}

/// Sentences naming the columns that agree, e.g. "contrapositive has the same table as original".
pub(super) fn group_lines(t: &FamilyTable) -> Vec<String> {
    let mut out = Vec::new();
    for j in 0..5 {
        if t.classes[j] != j {
            continue;
        }
        let members: Vec<&str> = (j..5)
            .filter(|&k| t.classes[k] == j)
            .map(|k| Role::ALL[k].name())
            .collect();
        if members.len() > 1 {
            out.push(format!("Same table: {}.", members.join(" = ")));
        }
    }
    if out.is_empty() {
        out.push("No two columns agree.".to_string());
    }
    out
}

/// The assignments where column `j` is F, as text.
fn false_rows(t: &FamilyTable, j: usize) -> String {
    let rows: Vec<String> = t
        .rows
        .iter()
        .filter(|r| !r.values[j])
        .map(|r| asg_text(&r.assignment))
        .collect();
    match rows.len() {
        0 => "never F".to_string(),
        n if n == t.rows.len() => "F in every row".to_string(),
        _ => format!("F at {}", rows.join("; ")),
    }
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

fn symbols(vars: [&'static str; 3]) -> Vec<SymbolKey> {
    let k = |insert, label, name| SymbolKey {
        insert,
        label,
        name,
    };
    let mut v = vec![
        k("∼", "∼", "not"),
        k(" ∧ ", "∧", "and"),
        k(" ∨ ", "∨", "or"),
        k(" ⇒ ", "⇒", "implies"),
        k(" ⇔ ", "⇔", "iff"),
        k("(", "(", "open"),
        k(")", ")", "close"),
    ];
    let names = ["v1", "v2", "v3"];
    for (s, n) in vars.into_iter().zip(names) {
        v.push(k(s, s, n));
    }
    v
}

/// Puts `value` into the text box with this prefix and into its signal.
fn set_field(prefix: &str, text: RwSignal<String>, value: &str) {
    let sel = format!("[data-testid=\"{prefix}-input\"]");
    if let Ok(Some(el)) = document().query_selector(&sel) {
        if let Ok(input) = el.dyn_into::<leptos::web_sys::HtmlInputElement>() {
            input.set_value(value);
        }
    }
    text.set(value.to_string());
}

const CELL: &str =
    "padding:4px 12px;text-align:center;border:1px solid var(--line);min-width:2.4rem;";

fn cmp_table_view(t: &Comparison, l: &Expr, r: &Expr) -> AnyView {
    let first = t.rows.iter().position(|x| x.differs());
    let heads = t
        .vars
        .iter()
        .map(|v| view! { <th scope="col" style=CELL><Math tex=v.to_string() /></th> })
        .collect_view();
    let rows = t
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let diff = row.differs();
            let is_first = first == Some(i);
            let row_style = if is_first {
                "background:var(--warm-soft);outline:2px solid var(--warm);outline-offset:-2px;"
            } else if diff {
                "background:var(--warm-soft);"
            } else {
                ""
            };
            let cell_style = if diff {
                format!("{CELL}font-weight:700;color:var(--warm);")
            } else {
                CELL.to_string()
            };
            let inputs = row
                .assignment
                .iter()
                .map(|(_, b)| view! { <td style=CELL>{tf(*b)}</td> })
                .collect_view();
            view! {
                <tr
                    style=row_style
                    data-testid=format!("{P}-cmp-row-{i}")
                    data-assignment=row_key(&row.assignment)
                    data-differs=diff.to_string()
                >
                    {inputs}
                    <td style=cell_style.clone() data-testid=format!("{P}-cmp-left-{i}") data-value=tf(row.left)>{tf(row.left)}</td>
                    <td style=cell_style data-testid=format!("{P}-cmp-right-{i}") data-value=tf(row.right)>{tf(row.right)}</td>
                    <td style="padding:4px 8px;font-size:0.9rem;color:var(--warm)">
                        {if is_first { "first difference" } else if diff { "differs" } else { "" }}
                    </td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div style="overflow-x:auto;margin:10px 0">
            <table data-testid=format!("{P}-cmp-table") style="border-collapse:collapse;background:var(--panel)" aria-label="Comparison of the two formulas">
                <thead>
                    <tr>
                        {heads}
                        <th scope="col" style=format!("{CELL}background:var(--accent-soft);") data-testid=format!("{P}-cmp-head-left")><Math tex=to_tex(l, Mode::Logic) /></th>
                        <th scope="col" style=format!("{CELL}background:var(--accent-soft);") data-testid=format!("{P}-cmp-head-right")><Math tex=to_tex(r, Mode::Logic) /></th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
    .into_any()
}

fn fam_table_view(t: &FamilyTable) -> AnyView {
    let vars_head = t
        .vars
        .iter()
        .map(|v| view! { <th scope="col" style=CELL><Math tex=v.to_string() /></th> })
        .collect_view();
    let heads = (0..5)
        .map(|j| {
            let role = Role::ALL[j];
            let class = t.classes[j];
            view! {
                <th
                    scope="col"
                    style=format!("{CELL}background:{};vertical-align:top;", colour(class))
                    data-testid=format!("{P}-fam-head-{}", role.key())
                    data-class=class.to_string()
                    data-formula=to_text(t.expr(j), Mode::Logic)
                >
                    <div style="font-size:0.85rem;font-weight:600">{role.name()}</div>
                    <Math tex=to_tex(t.expr(j), Mode::Logic) />
                    <div style="font-size:0.8rem">"colour " {CLASS_LETTERS[class.min(4)]}</div>
                </th>
            }
        })
        .collect_view();
    let rows = t
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let inputs = r
                .assignment
                .iter()
                .map(|(_, b)| view! { <td style=CELL>{tf(*b)}</td> })
                .collect_view();
            let cells = (0..5)
                .map(|j| {
                    let class = t.classes[j];
                    let v = r.values[j];
                    view! {
                        <td
                            style=format!("{CELL}background:{};{}", colour(class), if v { "" } else { "color:var(--warm);font-weight:600;" })
                            data-testid=format!("{P}-fam-cell-{i}-{}", Role::ALL[j].key())
                            data-value=tf(v)
                            data-class=class.to_string()
                        >
                            {tf(v)}
                        </td>
                    }
                })
                .collect_view();
            view! {
                <tr data-testid=format!("{P}-fam-row-{i}") data-assignment=row_key(&r.assignment)>
                    {inputs}
                    {cells}
                </tr>
            }
        })
        .collect_view();
    view! {
        <div style="overflow-x:auto;margin:10px 0">
            <table data-testid=format!("{P}-fam-table") style="border-collapse:collapse;background:var(--panel)" aria-label="The five relatives of the implication">
                <thead><tr>{vars_head}{heads}</tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
    .into_any()
}

#[component]
pub fn EquivalenceFamilyLab() -> impl IntoView {
    let left = RwSignal::new(String::from("X ⇒ Y"));
    let right = RwSignal::new(String::from("∼Y ⇒ ∼X"));
    let fam = RwSignal::new(String::from("X ⇒ Y"));

    let l_side = Memo::new(move |_| read(&left.get()));
    let r_side = Memo::new(move |_| read(&right.get()));
    let verdict = Memo::new(move |_| judge(&l_side.get(), &r_side.get()));
    let fam_out = Memo::new(move |_| fam_compute(&fam.get()));

    let l_err = Signal::derive(move || match l_side.get() {
        Side::Bad(e) => Some(e),
        _ => None,
    });
    let r_err = Signal::derive(move || match r_side.get() {
        Side::Bad(e) => Some(e),
        _ => None,
    });
    let f_err = Signal::derive(move || match fam_out.get() {
        FamOutcome::Bad(e) => Some(e),
        _ => None,
    });

    let info = crate::content::s1_5::section()
        .labs
        .into_iter()
        .find(|l| l.id == LAB_EQUIV)
        .expect("equivalence lab is registered");

    let preset = move |a: &'static str, b: &'static str| {
        set_field(LEFT, left, a);
        set_field(RIGHT, right, b);
    };
    let preset_btn = move |name: &'static str,
                           label: &'static str,
                           a: &'static str,
                           b: &'static str| {
        view! {
            <button type="button" style=BTN_STYLE data-testid=format!("{P}-preset-{name}") on:click=move |_| preset(a, b)>
                {label}
            </button>
        }
    };
    let swap = move |_| {
        let (a, b) = (left.get_untracked(), right.get_untracked());
        set_field(LEFT, left, &b);
        set_field(RIGHT, right, &a);
    };

    let verdict_view = move || {
        let (result, text) = match verdict.get() {
            Verdict::Incomplete => {
                let hint = match (l_side.get(), r_side.get()) {
                    (Side::Empty, _) | (_, Side::Empty) => {
                        "Type a formula in each box to compare them. Variables are capital letters; T and F are the constants."
                    }
                    _ => "Fix the formula marked above, then the comparison appears.",
                };
                ("incomplete", hint.to_string())
            }
            Verdict::Same { table } => (
                "same",
                match table {
                    Some(t) => format!(
                        "Same table: the two formulas have the same value in all {} rows, so they are logically equivalent (≡).",
                        t.rows.len()
                    ),
                    None => "Same table: the two formulas agree in every row, so they are logically equivalent (≡).".to_string(),
                },
            ),
            Verdict::Differ {
                assignment,
                left,
                right,
                table,
            } => {
                let count = table
                    .as_ref()
                    .map(|t| format!(" ({} differing rows in all)", t.differing().len()))
                    .unwrap_or_default();
                (
                    "differ",
                    format!(
                        "Not equivalent: at {} the left formula is {} and the right formula is {}{count}.",
                        asg_text(&assignment),
                        tf(left),
                        tf(right)
                    ),
                )
            }
            Verdict::TooManyVars { found } => (
                "too-many",
                format!("Together the formulas use {found} variables; at most 10 can be compared."),
            ),
        };
        view! {
            <p role="status" style="font-weight:600" data-testid=format!("{P}-verdict") data-result=result>{text}</p>
        }
    };

    let table_view = move || {
        match (verdict.get(), l_side.get(), r_side.get()) {
        (
            Verdict::Same { table: Some(t) } | Verdict::Differ { table: Some(t), .. },
            Side::Ok(l),
            Side::Ok(r),
        ) => cmp_table_view(&t, &l, &r),
        (Verdict::Same { table: None } | Verdict::Differ { table: None, .. }, _, _) => view! {
            <p class="lab-note" data-testid=format!("{P}-cmp-skipped")>
                "With more than 5 variables the table would be too long to show, but the verdict above is still exact."
            </p>
        }
        .into_any(),
        _ => ().into_any(),
    }
    };

    let why_view = move || {
        match (verdict.get(), l_side.get(), r_side.get()) {
        (Verdict::Same { .. }, Side::Ok(_), Side::Ok(_)) => view! {
            <p>"Two formulas are logically equivalent when their truth tables agree in every row (Notes §1.5, p. 38). Every row was checked and no row has different values on the two sides, so there is no assignment of T and F that separates them."</p>
        }
        .into_any(),
        (
            Verdict::Differ {
                assignment,
                left,
                right,
                ..
            },
            Side::Ok(l),
            Side::Ok(r),
        ) => {
            let lines = |e: &Expr| {
                explain(e, &assignment)
                    .into_iter()
                    .map(|ln| {
                        view! {
                            <li><Math tex=ln.tex /> " = " <strong>{tf(ln.value)}</strong> ": " {ln.reason}</li>
                        }
                    })
                    .collect_view()
            };
            view! {
                <div data-testid=format!("{P}-why-row")>
                    <p>
                        "One row is enough to show two formulas are different. This is the first row (in the order TT…, TF…, …) where they disagree: "
                        <strong>{asg_text(&assignment)}</strong> ". There the left formula is " <strong>{tf(left)}</strong>
                        " and the right formula is " <strong>{tf(right)}</strong> "."
                    </p>
                    <p>"Left formula, step by step:"</p>
                    <ol style="margin:4px 0 8px 18px">{lines(&l)}</ol>
                    <p>"Right formula, step by step:"</p>
                    <ol style="margin:4px 0 8px 18px">{lines(&r)}</ol>
                </div>
            }
            .into_any()
        }
        _ => view! {
            <p>"Once both formulas are readable, this panel says why they are equivalent, or shows the first row where they differ and how each side gets its value there."</p>
        }
        .into_any(),
    }
    };

    let fam_view = move || {
        match fam_out.get() {
        FamOutcome::Empty => view! {
            <p class="lab-note" data-testid=format!("{P}-fam-message")>"Type an implication such as X ⇒ Y."</p>
        }
        .into_any(),
        FamOutcome::Bad(_) => ().into_any(),
        FamOutcome::Unusable(msg) => view! {
            <p class="lab-error" role="alert" data-testid=format!("{P}-fam-message")>{msg}</p>
        }
        .into_any(),
        FamOutcome::Ok(t) => {
            let groups = group_lines(&t)
                .into_iter()
                .map(|g| view! { <li>{g}</li> })
                .collect_view();
            view! {
                <div>
                    {fam_table_view(&t)}
                    <p class="lab-note">"Columns with the same colour (and letter) have the same value in every row."</p>
                    <ul data-testid=format!("{P}-fam-groups") style="margin:4px 0 8px 18px">{groups}</ul>
                </div>
            }
            .into_any()
        }
    }
    };

    let fam_why = move || {
        match fam_out.get() {
        FamOutcome::Ok(t) => {
            let items = (0..5)
                .map(|j| {
                    view! {
                        <li>
                            <strong>{Role::ALL[j].name()}</strong> ", " <Math tex=to_tex(t.expr(j), Mode::Logic) /> ": " {false_rows(&t, j)} "."
                        </li>
                    }
                })
                .collect_view();
            let (part_a, part_b) = match t.expr(0) {
                Expr::Bin(_, a, b) => (to_tex(a, Mode::Logic), to_tex(b, Mode::Logic)),
                _ => (String::new(), String::new()),
            };
            let opposite = t.rows.iter().all(|r| r.values[0] != r.values[4]);
            view! {
                <div>
                    <p>"Where each column is F (in all the other rows it is T):"</p>
                    <ul style="margin:4px 0 8px 18px">{items}</ul>
                    <p>"Write the implication as " <Math tex=r"A \Rightarrow B" /> " with " <Math tex="A" /> " = " <Math tex=part_a.clone() /> " and " <Math tex="B" /> " = " <Math tex=part_b.clone() /> ". The original " <Math tex=r"A \Rightarrow B" /> " is false only when " <Math tex="A" /> " is T and " <Math tex="B" /> " is F. The contrapositive " <Math tex=r"\sim B \Rightarrow \sim A" /> " is false only when " <Math tex=r"\sim B" /> " is T and " <Math tex=r"\sim A" /> " is F, which is the same condition, so those two columns always agree. The notes' “negation” " <Math tex=r"\sim A \Rightarrow \sim B" /> " is false only when " <Math tex="A" /> " is F and " <Math tex="B" /> " is T, exactly where the converse " <Math tex=r"B \Rightarrow A" /> " is false, so those two always agree as well."</p>
                    <p>
                        "The true negation " <Math tex=r"A \wedge \sim B" /> " is T exactly in the rows where the original is F"
                        {if opposite { ", so its column is the opposite of the original in every row here." } else { "." }}
                    </p>
                </div>
            }
            .into_any()
        }
        _ => view! { <p>"Once the implication is readable, this panel shows where each of the five columns is false and why some of them always agree."</p> }.into_any(),
    }
    };

    view! {
        <LabFrame info=info>
            <h4>"Are two formulas equivalent?"</h4>
            <FormulaInput
                prefix=LEFT
                label="Left formula"
                text=left
                symbols=symbols(["X", "Y", "Z"])
                error=l_err
                on_enter=Callback::new(move |_| {})
            />
            <FormulaInput
                prefix=RIGHT
                label="Right formula"
                text=right
                symbols=symbols(["X", "Y", "Z"])
                error=r_err
                on_enter=Callback::new(move |_| {})
            />
            <div class="controls" style="align-items:center">
                <span class="lab-note">"Examples:"</span>
                {preset_btn("converse", "converse", "X ⇒ Y", "Y ⇒ X")}
                {preset_btn("contrapositive", "contrapositive", "X ⇒ Y", "∼Y ⇒ ∼X")}
                {preset_btn("de-morgan", "De Morgan", "∼(P ∧ Q)", "∼P ∨ ∼Q")}
                {preset_btn("distributive", "distributive law", "A ∨ (B ∧ C)", "(A ∨ B) ∧ (A ∨ C)")}
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-swap") on:click=swap>"Swap sides"</button>
            </div>
            {verdict_view}
            {table_view}
            <div data-testid=format!("{P}-why")>
                <WhyPanel>{why_view}</WhyPanel>
            </div>

            <h4 style="margin-top:28px">"The family of an implication"</h4>
            <FormulaInput
                prefix=FAM
                label="Implication"
                text=fam
                symbols=symbols(["X", "Y", "Z"])
                error=f_err
                on_enter=Callback::new(move |_| {})
            />
            <div class="controls" style="align-items:center">
                <span class="lab-note">"Examples:"</span>
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-fam-preset-xy") on:click=move |_| set_field(FAM, fam, "X ⇒ Y")>"X ⇒ Y"</button>
                <button type="button" style=BTN_STYLE data-testid=format!("{P}-fam-preset-compound") on:click=move |_| set_field(FAM, fam, "(P ∧ Q) ⇒ R")>"(P ∧ Q) ⇒ R"</button>
            </div>
            {fam_view}
            <aside
                data-testid=format!("{P}-terminology")
                style="border:1px solid var(--def);background:var(--def-soft);border-radius:8px;padding:10px 14px;margin:10px 0"
            >
                <strong>"Terminology: the notes' “negation”"</strong>
                <p style="margin:6px 0 0">
                    "The notes call " <Math tex=r"\sim X \Rightarrow \sim Y" /> " the “negation” of " <Math tex=r"X \Rightarrow Y" />
                    " (Notes §1.5, p. 39). Most books call it the inverse. It is not " <Math tex=r"\sim(X \Rightarrow Y)" />
                    ", the statement that is true exactly when " <Math tex=r"X \Rightarrow Y" /> " is false; that one is " <Math tex=r"X \wedge \sim Y" />
                    ", the last column above."
                </p>
            </aside>
            <div data-testid=format!("{P}-fam-why")>
                <WhyPanel>{fam_why}</WhyPanel>
            </div>
        </LabFrame>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Side {
        let r = read(s);
        assert!(matches!(r, Side::Ok(_)), "{s}: {r:?}");
        r
    }

    #[test]
    fn acceptance_converse_differs_at_tf() {
        match judge(&ok("X => Y"), &ok("Y => X")) {
            Verdict::Differ {
                assignment,
                left,
                right,
                table,
            } => {
                assert_eq!(asg_text(&assignment), "X = T, Y = F");
                assert!(!left && right);
                assert_eq!(table.unwrap().differing().len(), 2);
            }
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn acceptance_contrapositive_same() {
        assert!(matches!(
            judge(&ok("X => Y"), &ok("~Y => ~X")),
            Verdict::Same { table: Some(_) }
        ));
    }

    #[test]
    fn edge_cases() {
        assert_eq!(judge(&read(""), &ok("P")), Verdict::Incomplete);
        assert_eq!(judge(&read("P ∧"), &ok("P")), Verdict::Incomplete);
        assert!(matches!(read("   "), Side::Empty));
        // constants
        assert!(matches!(
            judge(&ok("T"), &ok("P | ~P")),
            Verdict::Same { .. }
        ));
        match judge(&ok("T"), &ok("F")) {
            Verdict::Differ { assignment, .. } => assert_eq!(asg_text(&assignment), "no variables"),
            v => panic!("{v:?}"),
        }
        // 6 variables: verdict without a table
        assert!(matches!(
            judge(&ok("A & B & C & D & E & G"), &ok("A & B & C & D & E & G")),
            Verdict::Same { table: None }
        ));
        // 12 variables together: refused with a count
        assert!(matches!(
            judge(&ok("A & B & C & D & E & G"), &ok("H & I & J & K & L & M")),
            Verdict::TooManyVars { found: 12 }
        ));
    }

    #[test]
    fn family_acceptance_and_messages() {
        let FamOutcome::Ok(t) = fam_compute("X => Y") else {
            panic!()
        };
        assert_eq!(t.classes, [0, 1, 0, 1, 4]);
        assert_eq!(
            group_lines(&t),
            vec![
                "Same table: original = contrapositive.".to_string(),
                "Same table: converse = notes' “negation”.".to_string()
            ]
        );
        assert!(matches!(fam_compute("X & Y"), FamOutcome::Unusable(_)));
        assert!(matches!(fam_compute("   "), FamOutcome::Empty));
        assert!(matches!(fam_compute("X =>"), FamOutcome::Bad(_)));
        assert!(matches!(
            fam_compute("(A & B & C) => (D & E & G)"),
            FamOutcome::Unusable(_)
        ));
        assert!(false_rows(&t, 0).contains("X = T, Y = F"));
    }

    #[test]
    fn never_panics_on_junk() {
        for s in [
            "",
            "abc",
            "((",
            "😀",
            "1e3",
            "\u{0}",
            "P ⇒ Q ⇒ R",
            &"(".repeat(5000),
            &"P ⇒ ".repeat(500),
        ] {
            let a = read(s);
            let _ = judge(&a, &a);
            let _ = fam_compute(s);
        }
    }
}
