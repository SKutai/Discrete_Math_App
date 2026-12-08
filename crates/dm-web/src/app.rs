//! The shell: sidebar (chapters -> sections), hash routing, section pages
//! with four tabs, home page with progress.

use dm_kit::SectionBundle;
use dm_ui_kit::{rich_text, LessonView, PracticeWidget, Progress, PuzzleWidget};
use leptos::ev;
use leptos::prelude::*;

use crate::registry;
use crate::route::{href, Route, Tab};

fn current_route() -> Route {
    Route::parse(&window().location().hash().unwrap_or_default())
}

#[component]
pub fn App() -> impl IntoView {
    let route = RwSignal::new(current_route());
    // The shell lives for the whole session, so the listener is never removed.
    let _listener = window_event_listener(ev::hashchange, move |_| route.set(current_route()));

    let progress = Progress::load();
    provide_context(progress);

    view! {
        <div id="app" class="shell">
            <Sidebar route=route />
            <main class="content" id="content">
                {move || match route.get() {
                    Route::Home => view! { <Home /> }.into_any(),
                    Route::Section(id, tab) => match registry::section(&id) {
                        Some(section) => view! { <SectionPage section=section tab=tab /> }.into_any(),
                        None => not_found(&id),
                    },
                    Route::NotFound(hash) => not_found(&hash),
                }}
            </main>
        </div>
    }
}

fn not_found(what: &str) -> AnyView {
    view! {
        <section class="not-found">
            <h1 data-testid="section-title">"Not found"</h1>
            <p>"There is no page " <code>{what.to_string()}</code> ". "
                <a href="#/">"Back to the start page"</a></p>
        </section>
    }
    .into_any()
}

#[component]
fn Sidebar(route: RwSignal<Route>) -> impl IntoView {
    let progress = Progress::get();
    let sections = registry::sections();
    let mut chapters: Vec<(u8, &'static str, Vec<&'static SectionBundle>)> = Vec::new();
    for s in sections
        .iter()
        .filter(|s| s.id != dm_ui_kit::gallery::KIT_SECTION)
    {
        match chapters.last_mut() {
            Some((c, _, list)) if *c == s.chapter => list.push(s),
            _ => chapters.push((s.chapter, s.chapter_title, vec![s])),
        }
    }
    view! {
        <nav class="sidebar" data-testid="sidebar" aria-label="Sections">
            <a class="brand" href="#/">"Discrete Math Lab"</a>
            {chapters
                .into_iter()
                .map(|(num, title, list)| {
                    view! {
                        <div class="chapter">
                            <p class="chapter-title">{format!("{num}. {title}")}</p>
                            <ul>
                                {list
                                    .into_iter()
                                    .map(|s| {
                                        let id = s.id;
                                        let active = move || {
                                            matches!(route.get(), Route::Section(ref r, _) if r == id)
                                        };
                                        let done = move || {
                                            progress
                                                .map(|p| p.has(&Progress::visited_key(id)))
                                                .unwrap_or(false)
                                        };
                                        view! {
                                            <li>
                                                <a
                                                    href=href(id, Tab::Lesson)
                                                    class:active=active
                                                    aria-current=move || active().then_some("page")
                                                    data-section=id
                                                >
                                                    <span class="sec-num">{id}</span>
                                                    <span class="sec-title">{s.title}</span>
                                                    <span class="done" aria-label="visited">
                                                        {move || if done() { "✓" } else { "" }}
                                                    </span>
                                                </a>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </div>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
fn Home() -> impl IntoView {
    let progress = Progress::get();
    let count = move |prefix: &'static str| progress.map(|p| p.count(prefix)).unwrap_or(0);
    view! {
        <section class="home">
            <h1 data-testid="section-title">"Discrete Math Lab"</h1>
            <p>
                "Short lessons, interactive labs, proof puzzles and practice that follow the course notes section by section. Pick a section on the left."
            </p>
            <ul class="progress-summary" data-testid="progress-summary">
                <li>"Lessons visited: " <strong>{move || count("visited:")}</strong></li>
                <li>"Puzzles solved: " <strong>{move || count("puzzle:")}</strong></li>
                <li>"Practice sets answered correctly: " <strong>{move || count("practice:")}</strong></li>
            </ul>
            <p>
                "Start with " <a href=href("1.3", Tab::Lesson)>"§1.3 Division Algorithm"</a> "."
            </p>
        </section>
    }
}

#[component]
fn SectionPage(section: &'static SectionBundle, tab: Tab) -> impl IntoView {
    if tab == Tab::Lesson {
        if let Some(p) = Progress::get() {
            p.mark(Progress::visited_key(section.id));
        }
    }
    let body = match tab {
        Tab::Lesson => view! { <LessonView section=section labs=registry::lab_view /> }.into_any(),
        Tab::Labs => {
            if section.labs.is_empty() {
                empty("No labs in this section yet.")
            } else {
                section
                    .labs
                    .iter()
                    .map(|l| {
                        registry::lab_view(l.id).unwrap_or_else(|| {
                            view! {
                                <section class="lab">
                                    <h3>{l.title}</h3>
                                    <p>{rich_text(l.description)}</p>
                                    <p class="missing">"This lab is coming soon."</p>
                                </section>
                            }
                            .into_any()
                        })
                    })
                    .collect_view()
                    .into_any()
            }
        }
        Tab::Puzzles => {
            if section.puzzles.is_empty() {
                empty("No puzzles in this section yet.")
            } else {
                section
                    .puzzles
                    .iter()
                    .map(|p| view! { <PuzzleWidget section=section.id puzzle=p /> })
                    .collect_view()
                    .into_any()
            }
        }
        Tab::Practice => {
            if section.practice.is_empty() {
                empty("No practice in this section yet.")
            } else {
                section
                    .practice
                    .iter()
                    .map(|g| view! { <PracticeWidget section=section.id generator=*g /> })
                    .collect_view()
                    .into_any()
            }
        }
    };
    view! {
        <article class="section-page" data-section=section.id data-tab=tab.label()>
            <header class="section-header">
                <p class="section-kicker">
                    {format!("Chapter {}: {} · Notes pp. {}-{}", section.chapter, section.chapter_title, section.pages.0, section.pages.1)}
                </p>
                <h1 data-testid="section-title">{format!("§{} {}", section.id, section.title)}</h1>
                <nav class="tabs" aria-label="Section parts">
                    {Tab::ALL
                        .into_iter()
                        .map(|t| {
                            view! {
                                <a
                                    href=href(section.id, t)
                                    data-testid=t.testid()
                                    class:active=t == tab
                                    aria-current=(t == tab).then_some("page")
                                >
                                    {t.label()}
                                </a>
                            }
                        })
                        .collect_view()}
                </nav>
            </header>
            <div class="tab-body">{body}</div>
        </article>
    }
}

fn empty(msg: &'static str) -> AnyView {
    view! { <p class="empty">{msg}</p> }.into_any()
}
