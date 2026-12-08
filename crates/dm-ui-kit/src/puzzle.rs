//! "Arrange the proof steps": pick steps from the pool, order them, check.
//!
//! Every action is a button (Add, Up, Down, Remove, Check, Reset), so the
//! widget works with the mouse and with the keyboard (Tab + Enter/Space).

use dm_kit::{Puzzle, PuzzleCheck, StepFeedback};
use leptos::prelude::*;

use crate::math::rich_text;
use crate::progress::Progress;

#[component]
pub fn PuzzleWidget(section: &'static str, puzzle: &'static Puzzle) -> impl IntoView {
    let chosen: RwSignal<Vec<&'static str>> = RwSignal::new(Vec::new());
    let result: RwSignal<Option<PuzzleCheck>> = RwSignal::new(None);
    let edit = move |f: &dyn Fn(&mut Vec<&'static str>)| {
        chosen.update(|v| f(v));
        result.set(None);
    };

    let pool = move || {
        let picked = chosen.get();
        puzzle
            .pool()
            .into_iter()
            .filter(|(id, _)| !picked.contains(id))
            .map(|(id, text)| {
                view! {
                    <li class="pool-step" data-step=id>
                        <span class="step-text">{rich_text(text)}</span>
                        <button
                            class="step-add"
                            aria-label="Add step to the proof"
                            on:click=move |_| edit(&|v| v.push(id))
                        >
                            "Add"
                        </button>
                    </li>
                }
            })
            .collect_view()
    };

    let proof = move || {
        let ids = chosen.get();
        let len = ids.len();
        let feedback = result.get();
        ids.into_iter()
            .enumerate()
            .map(|(i, id)| {
                let text = puzzle.text_of(id).unwrap_or("");
                let fb = feedback.as_ref().and_then(|r| r.steps.get(i)).map(|(_, f)| f.clone());
                let (class, msg) = match &fb {
                    None => ("proof-step", String::new()),
                    Some(f @ StepFeedback::Correct) => ("proof-step ok", puzzle.message(f, id)),
                    Some(f) => ("proof-step bad", puzzle.message(f, id)),
                };
                view! {
                    <li class=class data-step=id>
                        <span class="step-number">{i + 1}"."</span>
                        <span class="step-text">{rich_text(text)}</span>
                        <span class="step-buttons">
                            <button
                                aria-label="Move step up"
                                disabled=i == 0
                                on:click=move |_| edit(&|v| if i > 0 && i < v.len() { v.swap(i - 1, i) })
                            >
                                "Up"
                            </button>
                            <button
                                aria-label="Move step down"
                                disabled=i + 1 == len
                                on:click=move |_| edit(&|v| if i + 1 < v.len() { v.swap(i, i + 1) })
                            >
                                "Down"
                            </button>
                            <button
                                aria-label="Remove step"
                                on:click=move |_| edit(&|v| if i < v.len() { v.remove(i); })
                            >
                                "Remove"
                            </button>
                        </span>
                        {(!msg.is_empty()).then(|| view! { <p class="step-feedback">{rich_text(&msg)}</p> })}
                    </li>
                }
            })
            .collect_view()
    };

    let missing = move || {
        result.get().map(|r| {
            r.steps
                .iter()
                .filter(|(_, f)| *f == StepFeedback::Missing)
                .count()
        })
    };

    let check = move |_| {
        let r = puzzle.check(&chosen.get_untracked());
        if r.solved {
            if let Some(p) = Progress::get() {
                p.mark(Progress::puzzle_key(section, puzzle.id));
            }
        }
        result.set(Some(r));
    };

    let testid = format!("puzzle-{}", puzzle.id);
    // Solved now (this session) or earlier (stored progress, read reactively).
    let solved_key = Progress::puzzle_key(section, puzzle.id);
    let progress = Progress::get();
    let solved_before = move || progress.is_some_and(|p| p.has(&solved_key));
    view! {
        <section class="puzzle" data-testid=testid>
            <h3>
                "Puzzle: " {puzzle.title}
                {move || {
                    solved_before()
                        .then(|| {
                            view! {
                                <span
                                    class="puzzle-solved"
                                    data-testid="puzzle-solved"
                                    role="img"
                                    aria-label="Solved before"
                                    title="Solved before"
                                >
                                    " \u{2713}"
                                </span>
                            }
                        })
                }}
            </h3>
            <p class="puzzle-claim">"Prove: " {rich_text(puzzle.claim)}</p>
            {puzzle.cite.map(|c| view! { <p class="cite">{c.render()}</p> })}
            <div class="puzzle-columns">
                <div>
                    <h4>"Available steps"</h4>
                    <ul class="pool">{pool}</ul>
                </div>
                <div>
                    <h4>"Your proof"</h4>
                    <ol class="proof-list">{proof}</ol>
                </div>
            </div>
            <div class="actions">
                <button class="primary" data-testid="puzzle-check" on:click=check>"Check"</button>
                <button on:click=move |_| edit(&|v| v.clear())>"Reset"</button>
            </div>
            <p class="puzzle-result" data-testid="puzzle-result" role="status">
                {move || match (result.get(), missing()) {
                    (Some(r), _) if r.solved => "Correct: every step is in a valid place.".to_string(),
                    (Some(_), Some(m)) if m > 0 => format!("Not yet: {m} step(s) of the proof are missing."),
                    (Some(_), _) => "Not yet: see the notes on the marked steps.".to_string(),
                    (None, _) => String::new(),
                }}
            </p>
        </section>
    }
}
