//! Practice: one generated question at a time, Check, feedback, New question.

use std::collections::BTreeSet;

use dm_kit::practice::{Answer, Grade, QuestionKind};
use dm_kit::PracticeGen;
use leptos::prelude::*;

use crate::math::rich_text;
use crate::progress::Progress;

#[component]
pub fn PracticeWidget(
    section: &'static str,
    generator: PracticeGen,
    /// First seed (default 0, so tests see a fixed first question).
    #[prop(optional)]
    seed: u64,
) -> impl IntoView {
    let seed = RwSignal::new(seed);
    let question = Memo::new(move |_| (generator.generate)(seed.get()));
    let text = RwSignal::new(String::new());
    let choice: RwSignal<Option<usize>> = RwSignal::new(None);
    let many: RwSignal<BTreeSet<usize>> = RwSignal::new(BTreeSet::new());
    let truth: RwSignal<Option<bool>> = RwSignal::new(None);
    let grade: RwSignal<Option<Grade>> = RwSignal::new(None);

    let check = move || {
        let q = question.get_untracked();
        let g = match &q.kind {
            QuestionKind::Numeric { .. }
            | QuestionKind::SetAnswer { .. }
            | QuestionKind::ListAnswer { .. }
            | QuestionKind::TokenSet { .. }
            | QuestionKind::PairSet { .. }
            | QuestionKind::Custom { .. } => q.grade_text(&text.get_untracked()),
            QuestionKind::MultipleChoice { .. } => match choice.get_untracked() {
                Some(c) => q.grade(&Answer::Choice(c)),
                None => Grade {
                    correct: false,
                    feedback: "Choose one option first.".into(),
                },
            },
            QuestionKind::TrueFalse { .. } => match truth.get_untracked() {
                Some(b) => q.grade(&Answer::Bool(b)),
                None => Grade {
                    correct: false,
                    feedback: "Choose True or False first.".into(),
                },
            },
            QuestionKind::SelectMany { .. } => q.grade(&Answer::Choices(many.get_untracked())),
        };
        if g.correct {
            if let Some(p) = Progress::get() {
                p.mark(Progress::practice_key(section, generator.id));
            }
        }
        grade.set(Some(g));
    };

    let next = move |_| {
        seed.update(|s| *s = s.wrapping_add(1));
        text.set(String::new());
        choice.set(None);
        many.set(BTreeSet::new());
        truth.set(None);
        grade.set(None);
    };

    // Unique-enough name for radio groups when several widgets share a page.
    let group = format!("q-{section}-{}", generator.id);

    // The whole prompt-and-controls subtree is keyed by the seed (a `For` over a
    // one-element list), so "New question" throws the old DOM nodes away and
    // builds fresh ones: a ticked radio or typed text can never outlive the reset.
    let body = move |_s: u64| {
        let q = question.get_untracked();
        let group = group.clone();
        let input = match q.kind.clone() {
            QuestionKind::Numeric { .. }
            | QuestionKind::SetAnswer { .. }
            | QuestionKind::ListAnswer { .. }
            | QuestionKind::TokenSet { .. }
            | QuestionKind::PairSet { .. }
            | QuestionKind::Custom { .. } => view! {
                <label class="typed">
                    <span class="hint">{q.format_hint().unwrap_or("")}</span>
                    <input
                        type="text"
                        data-testid="practice-input"
                        autocomplete="off"
                        prop:value=move || text.get()
                        on:input=move |ev| text.set(event_target_value(&ev))
                        on:keydown=move |ev| if ev.key() == "Enter" { check() }
                    />
                </label>
            }
            .into_any(),
            QuestionKind::MultipleChoice { options, .. } => options
                .into_iter()
                .enumerate()
                .map(|(i, o)| {
                    view! {
                        <label class="option">
                            <input
                                type="radio"
                                name=group.clone()
                                prop:checked=move || choice.get() == Some(i)
                                on:change=move |_| choice.set(Some(i))
                            />
                            {rich_text(&o)}
                        </label>
                    }
                })
                .collect_view()
                .into_any(),
            QuestionKind::TrueFalse { .. } => [(true, "True"), (false, "False")]
                .into_iter()
                .map(|(b, label)| {
                    view! {
                        <label class="option">
                            <input
                                type="radio"
                                name=group.clone()
                                prop:checked=move || truth.get() == Some(b)
                                on:change=move |_| truth.set(Some(b))
                            />
                            {label}
                        </label>
                    }
                })
                .collect_view()
                .into_any(),
            QuestionKind::SelectMany { options, .. } => options
                .into_iter()
                .enumerate()
                .map(|(i, o)| {
                    view! {
                        <label class="option">
                            <input
                                type="checkbox"
                                prop:checked=move || many.with(|m| m.contains(&i))
                                on:change=move |ev| {
                                    let on = event_target_checked(&ev);
                                    many.update(|s| {
                                        if on { s.insert(i); } else { s.remove(&i); }
                                    });
                                }
                            />
                            {rich_text(&o)}
                        </label>
                    }
                })
                .collect_view()
                .into_any(),
        };
        view! {
            <div class="question-prompt">{rich_text(&q.prompt)}</div>
            <div class="answer">{input}</div>
        }
    };

    let testid = format!("practice-{}", generator.id);
    view! {
        <section class="practice" data-testid=testid>
            <h3>"Practice: " {generator.title}</h3>
            <For each=move || [seed.get()] key=|s| *s children=body />
            <div class="actions">
                <button class="primary" data-testid="practice-check" on:click=move |_| check()>
                    "Check"
                </button>
                <button data-testid="practice-new" on:click=next>"New question"</button>
            </div>
            <div class="feedback" data-testid="practice-feedback" role="status">
                {move || grade.get().map(|g| {
                    let class = if g.correct { "feedback-ok" } else { "feedback-bad" };
                    view! { <div class=class>{rich_text(&g.feedback)}</div> }
                })}
            </div>
        </section>
    }
}
