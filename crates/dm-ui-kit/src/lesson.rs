//! Renders a section's lesson blocks.

use dm_kit::{Block, BlockKind, SectionBundle};
use leptos::prelude::*;

use crate::math::{rich_text, Math};
use crate::practice::PracticeWidget;
use crate::puzzle::PuzzleWidget;

/// Maps a lab id to its view (the shell asks every area crate).
pub type LabResolver = fn(&str) -> Option<AnyView>;

#[component]
pub fn LessonView(section: &'static SectionBundle, labs: LabResolver) -> impl IntoView {
    view! {
        <article class="lesson">
            {section.lesson.iter().map(|b| block_view(section, b, labs)).collect_view()}
        </article>
    }
}

fn cite_view(block: &Block) -> AnyView {
    if block.ours {
        return view! {
            <p class="cite">
                <span class="dm-ours" data-testid="ours-badge">"(our addition)"</span>
            </p>
        }
        .into_any();
    }
    match block.cite {
        Some(c) => view! { <p class="cite">{c.render()}</p> }.into_any(),
        None => ().into_any(),
    }
}

/// Wraps an inline lab / puzzle / practice embed in a plain block element with
/// `data-testid="lesson-embed-<kind>-<id>"` so tests can scope to one embed.
fn embed(kind: &str, id: &str, inner: AnyView) -> AnyView {
    let testid = format!("lesson-embed-{kind}-{id}");
    view! { <div class="lesson-embed" data-testid=testid>{inner}</div> }.into_any()
}

fn block_view(
    section: &'static SectionBundle,
    block: &'static Block,
    labs: LabResolver,
) -> AnyView {
    let cite = cite_view(block);
    match &block.kind {
        BlockKind::Heading(t) => {
            view! { <h3 class="lesson-heading">{rich_text(t)}</h3> }.into_any()
        }
        BlockKind::Paragraph(t) => {
            view! { <div class="block paragraph">{rich_text(t)} {cite}</div> }.into_any()
        }
        BlockKind::Definition { term, body } => view! {
            <div class="block definition">
                <p class="block-label">"Definition " <span class="term">{rich_text(term)}</span></p>
                <div class="block-body">{rich_text(body)}</div>
                {cite}
            </div>
        }
        .into_any(),
        BlockKind::Result {
            kind,
            name,
            statement,
            proof,
        } => {
            let label = match name {
                Some(n) => format!("{} ({n})", kind.label()),
                None => kind.label().to_string(),
            };
            let proof = proof.map(|p| {
                view! {
                    <div class="proof">
                        <em>"Proof. "</em>
                        {rich_text(p)}
                        <span class="qed" aria-label="end of proof">"□"</span>
                    </div>
                }
            });
            let class = format!("block result {}", kind.label().to_lowercase());
            view! {
                <div class=class>
                    <p class="block-label">{label}</p>
                    <div class="block-body statement">{rich_text(statement)}</div>
                    {proof}
                    {cite}
                </div>
            }
            .into_any()
        }
        BlockKind::Example { title, body } => {
            let label = match title {
                Some(t) => format!("Example: {t}"),
                None => "Example".to_string(),
            };
            view! {
                <div class="block example">
                    <p class="block-label">{label}</p>
                    <div class="block-body">{rich_text(body)}</div>
                    {cite}
                </div>
            }
            .into_any()
        }
        BlockKind::Remark(t) => view! {
            <div class="block remark">
                <p class="block-label">"Remark"</p>
                <div class="block-body">{rich_text(t)}</div>
                {cite}
            </div>
        }
        .into_any(),
        BlockKind::Pitfall(t) => view! {
            <div class="block pitfall">
                <p class="block-label">"Watch out"</p>
                <div class="block-body">{rich_text(t)}</div>
                {cite}
            </div>
        }
        .into_any(),
        BlockKind::DisplayMath(tex) => view! { <Math tex=*tex display=true /> }.into_any(),
        BlockKind::Lab(id) => match labs(id) {
            Some(v) => embed("lab", id, v),
            None => view! { <p class="missing">"Lab coming soon: " {*id}</p> }.into_any(),
        },
        BlockKind::Puzzle(id) => match section.puzzle(id) {
            Some(p) => embed(
                "puzzle",
                id,
                view! { <PuzzleWidget section=section.id puzzle=p /> }.into_any(),
            ),
            None => ().into_any(),
        },
        BlockKind::Practice(id) => match section.practice_gen(id) {
            Some(g) => embed(
                "practice",
                id,
                view! { <PracticeWidget section=section.id generator=*g /> }.into_any(),
            ),
            None => ().into_any(),
        },
    }
}
