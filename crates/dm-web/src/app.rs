//! The shell: sidebar (chapters -> sections), hash routing, section pages
//! with four tabs, home page with progress.

use dm_kit::SectionBundle;
use dm_ui_kit::{rich_text, LessonView, PracticeWidget, Progress, PuzzleWidget};
use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::chapters::{chapters_of, continue_section, roving_next};
use crate::registry;
use crate::route::{href, Route, Tab};
use crate::theme::{self, Theme};

fn current_route() -> Route {
    Route::parse(&window().location().hash().unwrap_or_default())
}

/// Moves keyboard focus to the element with this id (no-op if it is missing).
fn focus_id(id: &str) {
    let el = window()
        .document()
        .and_then(|d| d.get_element_by_id(id))
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(el) = el {
        let _ = el.focus();
    }
}

/// After a route change: back to the top of the page, focus on `<main>` so a
/// keyboard or screen-reader user starts reading the new page.
fn land_on_content() {
    focus_id("content");
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

#[component]
pub fn App() -> impl IntoView {
    let route = RwSignal::new(current_route());
    // The shell lives for the whole session, so the listener is never removed.
    let _listener = window_event_listener(ev::hashchange, move |_| route.set(current_route()));

    // Focus management: not on first load (the browser's own start is right),
    // on every later route change.
    Effect::new(move |previous: Option<()>| {
        route.track();
        if previous.is_some() {
            land_on_content();
        }
    });

    let progress = Progress::load();
    provide_context(progress);
    let theme = RwSignal::new(theme::load());

    view! {
        <div id="app" class="shell">
            // Hash routing: a plain href="#content" would change the route.
            <a
                class="skip-link"
                href="#content"
                data-testid="skip-link"
                on:click=move |ev: ev::MouseEvent| {
                    ev.prevent_default();
                    focus_id("content");
                }
            >
                "Skip to content"
            </a>
            <Sidebar route=route theme=theme />
            <main class="content" id="content" tabindex="-1" aria-label="Page content">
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
fn Sidebar(route: RwSignal<Route>, theme: RwSignal<Theme>) -> impl IntoView {
    let progress = Progress::get();
    let chapters = chapters_of(registry::sections());
    view! {
        <nav class="sidebar" data-testid="sidebar" aria-label="Sections">
            <a class="brand" href="#/">"Discrete Math Lab"</a>
            {chapters
                .into_iter()
                .map(|c| {
                    let (num, title, list) = (c.num, c.title, c.sections);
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
                                                    <span class="done" aria-label=move || done().then_some("visited")>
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
            <div class="sidebar-footer">
                <button
                    type="button"
                    class="theme-toggle"
                    data-testid="theme-toggle"
                    title="System shows the light theme for now. Dark is a preview: some labs are not yet readable in it."
                    aria-label=move || {
                        let t = theme.get();
                        format!("Theme: {}. Switch to {}.", t.label(), t.next().label())
                    }
                    on:click=move |_| {
                        let next = theme.get_untracked().next();
                        theme::save(next);
                        theme::apply(next);
                        theme.set(next);
                    }
                >
                    {move || format!("Theme: {}", theme.get().label())}
                </button>
            </div>
        </nav>
    }
}

/// "2 of 5" for `done` of `total`, or "none" when there is nothing to do.
/// Stale progress keys can never push the numerator past the total.
fn fraction(done: usize, total: usize) -> String {
    if total == 0 {
        "none".to_string()
    } else {
        format!("{} of {}", done.min(total), total)
    }
}

/// "Puzzles 1 of 3 · Practice 0 of 4": the per-section progress wording shared by the
/// home page cards and the section header.
fn progress_line(puzzles: (usize, usize), practice: (usize, usize)) -> String {
    format!(
        "Puzzles {} · Practice {}",
        fraction(puzzles.0, puzzles.1),
        fraction(practice.0, practice.1),
    )
}

/// Real items of `s` that are marked done: stale or foreign keys in storage never count.
fn solved_counts(progress: Option<Progress>, s: &'static SectionBundle) -> (usize, usize) {
    let has = |k: String| progress.map(|p| p.has(&k)).unwrap_or(false);
    (
        s.puzzles
            .iter()
            .filter(|p| has(Progress::puzzle_key(s.id, p.id)))
            .count(),
        s.practice
            .iter()
            .filter(|p| has(Progress::practice_key(s.id, p.id)))
            .count(),
    )
}

#[component]
fn Home() -> impl IntoView {
    let progress = Progress::get();
    let count = move |prefix: &str| progress.map(|p| p.count(prefix)).unwrap_or(0);
    let visited = move |id: &str| {
        progress
            .map(|p| p.has(&Progress::visited_key(id)))
            .unwrap_or(false)
    };
    let chapters = chapters_of(registry::sections());
    let ids: Vec<&'static str> = chapters
        .iter()
        .flat_map(|c| c.sections.iter().map(|s| s.id))
        .collect();
    let total_sections = ids.len();
    let solved = move |s: &'static SectionBundle| solved_counts(progress, s);
    let all_sections: Vec<&'static SectionBundle> = chapters
        .iter()
        .flat_map(|c| c.sections.iter().copied())
        .collect();
    let total_puzzles: usize = all_sections.iter().map(|s| s.puzzles.len()).sum();
    let total_practice: usize = all_sections.iter().map(|s| s.practice.len()).sum();
    let continue_ids = ids.clone();
    let continue_target = move || continue_section(continue_ids.iter().copied(), visited);
    let overall_ids = ids;
    let overall = move || {
        let seen = overall_ids.iter().filter(|id| visited(id)).count();
        let (puzzles_done, practice_done) = all_sections
            .iter()
            .map(|s| solved(s))
            .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        format!(
            "Overall: {} lessons visited, {} puzzles solved, {} practice sets done.",
            fraction(seen, total_sections),
            fraction(puzzles_done, total_puzzles),
            fraction(practice_done, total_practice),
        )
    };
    let cards = chapters
        .into_iter()
        .map(|c| {
            let heading = format!("Chapter {}: {}", c.num, c.title);
            let heading_id = format!("home-chapter-title-{}", c.num);
            let heading_id2 = heading_id.clone();
            let testid = format!("home-chapter-{}", c.num);
            let items = c
                .sections
                .into_iter()
                .map(|s| {
                    let id = s.id;
                    let puzzles_total = s.puzzles.len();
                    let practice_total = s.practice.len();
                    view! {
                        <li data-testid=format!("home-section-{id}")>
                            <a href=href(id, Tab::Lesson)>
                                <span class="sec-num">{format!("§{id}")}</span>
                                " "
                                <span class="sec-title">{s.title}</span>
                            </a>
                            <span class="done" aria-label=move || visited(id).then_some("visited")>
                                {move || if visited(id) { "✓" } else { "" }}
                            </span>
                            <span class="home-counts" data-testid=format!("home-counts-{id}")>
                                {move || {
                                    let (p, q) = solved(s);
                                    progress_line((p, puzzles_total), (q, practice_total))
                                }}
                            </span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <section
                    class="home-chapter"
                    data-testid=testid
                    aria-labelledby=heading_id
                >
                    <h2 id=heading_id2>{heading}</h2>
                    <ul class="home-sections">{items}</ul>
                </section>
            }
        })
        .collect_view();
    view! {
        <section class="home">
            <h1 data-testid="section-title">"Discrete Math Lab"</h1>
            <p>
                "Short lessons, interactive labs, proof puzzles and practice that follow the course notes section by section. Pick a section below or from the list of sections."
            </p>
            {move || {
                continue_target()
                    .and_then(|id| registry::section(id))
                    .map(|s| {
                        let label = if visited(s.id) {
                            "All lessons visited. Start again with"
                        } else if count("visited:") == 0 {
                            "Start with"
                        } else {
                            "Continue with"
                        };
                        view! {
                            <p class="home-continue-line">
                                <a
                                    class="home-continue"
                                    data-testid="home-start-link"
                                    href=href(s.id, Tab::Lesson)
                                >
                                    {format!("{label} §{} {}", s.id, s.title)}
                                </a>
                            </p>
                        }
                    })
            }}
            <ul class="progress-summary" data-testid="progress-summary">
                <li>"Lessons visited: " <strong>{move || count("visited:")}</strong></li>
                <li>"Puzzles solved: " <strong>{move || count("puzzle:")}</strong></li>
                <li>"Practice sets answered correctly: " <strong>{move || count("practice:")}</strong></li>
            </ul>
            <p class="home-overall" data-testid="home-overall">{overall}</p>
            <div class="home-chapters">{cards}</div>
        </section>
    }
}

#[component]
fn SectionPage(section: &'static SectionBundle, tab: Tab) -> impl IntoView {
    let progress = Progress::get();
    if tab == Tab::Lesson {
        if let Some(p) = progress {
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
                <p class="section-progress" data-testid="section-progress">
                    {move || {
                        let (p, q) = solved_counts(progress, section);
                        progress_line((p, section.puzzles.len()), (q, section.practice.len()))
                    }}
                </p>
                <nav class="tabs" aria-label="Section parts">
                    {Tab::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(i, t)| {
                            view! {
                                <a
                                    id=format!("dm-tab-{i}")
                                    on:keydown=move |ev: ev::KeyboardEvent| {
                                        if ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
                                            return;
                                        }
                                        if let Some(n) = roving_next(i, Tab::ALL.len(), &ev.key()) {
                                            ev.prevent_default();
                                            focus_id(&format!("dm-tab-{n}"));
                                        }
                                    }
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

#[cfg(test)]
mod tests {
    use super::{fraction, progress_line};

    #[test]
    fn progress_line_wording() {
        assert_eq!(
            progress_line((0, 3), (1, 4)),
            "Puzzles 0 of 3 · Practice 1 of 4"
        );
        assert_eq!(
            progress_line((0, 0), (9, 2)),
            "Puzzles none · Practice 2 of 2"
        );
    }

    #[test]
    fn fraction_formats_and_clamps() {
        assert_eq!(fraction(0, 3), "0 of 3");
        assert_eq!(fraction(2, 3), "2 of 3");
        assert_eq!(fraction(5, 3), "3 of 3"); // stale keys never exceed the total
        assert_eq!(fraction(0, 0), "none");
        assert_eq!(fraction(4, 0), "none");
    }
}
