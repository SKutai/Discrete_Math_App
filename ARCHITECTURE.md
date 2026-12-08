# Discrete Math Lab: architecture and how to add things

Read this before writing code. The reference section is Notes §1.3 in `crates/area-foundations`; every example below is taken from it. Where something does not exist yet it says `TODO (platform)`: ask for it (section 9), do not invent an API. When the compiler disagrees with this file, trust the compiler and the source (`~/.cargo/registry/src/` for third-party crates), then tell platform.

## 1. Versions and crate layout

| Tool | Version |
|---|---|
| rustc / edition | 1.100.0 / 2021, target `wasm32-unknown-unknown` installed |
| leptos | 0.8.23 (feature `csr`, client-side rendering only) |
| wasm-bindgen / js-sys / web-sys | 0.2.130 / 0.3.107 / 0.3.107 (web-sys features are listed once in the workspace `Cargo.toml`) |
| wry / tao / muda (desktop) | 0.58.2 / 0.38.0 / 0.22.2 |
| trunk | 0.21.14 (build and dev server; `data-wasm-opt` is deliberately not used, it would download binaryen) |
| KaTeX | 0.19.1, vendored in `crates/dm-web/assets/katex` (no CDN at runtime) |
| Playwright / node | 1.65.2 (pinned in `e2e/package-lock.json`) / node 26 |

Workspace root: `/Users/seraiah/Projects/Discrete_Math/Discrete_Math_App` (main checkout). Leads work in `/Users/seraiah/Projects/Discrete_Math/worktrees/<role>` (branch `lead/<role>`); every command below works the same in a worktree. `.cargo/config.toml` sets `jobs = 2` because many builds run at once.

| Crate / dir | Owner | What |
|---|---|---|
| `crates/dm-kit` | platform | Pure Rust model, no UI: `richtext`, `lesson` (blocks, `Cite`), `puzzle`, `practice`, `rng`, `registry` (`SectionBundle`) |
| `crates/dm-ui-kit` | platform | Leptos widgets: `Math`, `RichText`, `LessonView`, `PuzzleWidget`, `PracticeWidget`, `LabFrame`, `WhyPanel`, `svg::NumberLine`, `Progress`, `parse_lab_int` |
| `crates/dm-web` | platform | App shell (Trunk): hash routes, skip link, sidebar with theme toggle, section page with 4 tabs, home page with chapter cards, `style.css` (light and dark), vendored KaTeX |
| `crates/dm-desktop` | platform | wry/tao native window showing the web build; `DM_SMOKE=1` |
| `crates/dm-catalog` | platform | Native tool over all areas: `routes`, `tex`, `check` |
| `crates/area-foundations` | foundations | Notes §1.1-1.4 (§1.3 is the reference) |
| `crates/area-logic-sets` | logic-sets | §1.5-1.6, §2.1-2.2 |
| `crates/area-relations` | relations | §3.1-3.3 |
| `crates/area-induction` | induction | §4.1-4.2 |
| `crates/area-functions` | functions | §5.1-5.3 |
| `e2e/` | platform (harness), each lead owns `e2e/tests/<area>/` | Playwright tests, TeX validation |
| `scripts/` | platform | `check.sh`, `integrate.sh`, `dev.sh`, `build-app.sh` |

Every area crate has the same shape (`crates/area-foundations` shown):

```
src/lib.rs            pub mod content; pub mod engine; #[cfg(feature="ui")] pub mod ui;
                      pub use content::sections;  #[cfg(feature="ui")] pub use ui::lab_view;
src/engine/           pure Rust, no UI dependency, exhaustively tested      (engine/division.rs)
src/content/          lessons, puzzles, practice generators as dm-kit data  (content/s1_3.rs, content/mod.rs)
src/ui/               Leptos lab views, only with feature `ui`              (ui/division.rs, ui/mod.rs)
```

Data flow: an area's `content::sections()` returns `Vec<SectionBundle>`. `dm-catalog` (native, no UI) and `dm-web` (wasm, areas built with feature `ui`) each keep their own list of the five areas (`crates/dm-catalog/src/lib.rs`, `crates/dm-web/src/registry.rs`); nobody adds an area crate tonight, so you normally never touch them. `dm-web` asks every area in turn for a lab view by id (`area_foundations::lab_view(id).or_else(...)`), so **lab ids are unique across the whole app**.

## 2. Commands

All paths absolute, no `cd` (`R=/Users/seraiah/Projects/Discrete_Math/Discrete_Math_App`, or your worktree instead of `$R`).

| What | Command |
|---|---|
| Unit tests (fast, no web build needed) | `cargo test --workspace --manifest-path $R/Cargo.toml`; one crate: `cargo test -p area-foundations --manifest-path $R/Cargo.toml` |
| Format (the gate checks it) | `cargo fmt --all --manifest-path $R/Cargo.toml` |
| Lints (not in the gate; keep warning-free) | `cargo clippy --workspace --manifest-path $R/Cargo.toml` |
| Registry check (embeds, ids, puzzles, generators, unbalanced `$`) | `cargo run -q -p dm-catalog --manifest-path $R/Cargo.toml -- check` (prints problems, exit 1) |
| All routes / all TeX fragments (JSON lines) | `... -p dm-catalog ... -- routes` / `-- tex` |
| Web build (debug) to `crates/dm-web/dist` | `trunk --config $R/crates/dm-web/Trunk.toml build` (add `--release` for the size-optimised build) |
| **Gate** | `bash $R/scripts/check.sh` |
| Dev server with live reload | `bash $R/scripts/dev.sh <port>` then open `http://127.0.0.1:<port>/` |
| Desktop window | `cargo run -p dm-desktop --manifest-path $R/Cargo.toml` (needs a web build) |
| Desktop smoke test | `DM_SMOKE=1 cargo run -q -p dm-desktop --manifest-path $R/Cargo.toml` |
| Desktop persistence check (.app, 2 runs) | `bash $R/scripts/desktop-smoke.sh` |
| The `.app` | `bash $R/scripts/build-app.sh` (prints the path: `target/bundle/Discrete Math Lab.app`) |
| Merge into main | `bash /Users/seraiah/Projects/Discrete_Math/Discrete_Math_App/scripts/integrate.sh lead/<role>` |

**Gate (`scripts/check.sh`)** runs from any directory, resolves the repo from its own location, and stops at the first failing stage. Each stage is timed. With a warm `target/` the whole gate takes about 25 s; a cold build takes several minutes (run it in the background or with Bash `timeout: 600000`). Priority rule: check.sh lowers its own priority at start (`renice -n ${DM_GATE_NICE:-10}`, children inherit it; `DM_GATE_NICE=0` disables it), except when `DM_GATE_CONTEXT=integration`, which integrate.sh sets for its gate run; in that context Playwright also uses 4 workers unless `DM_E2E_WORKERS` is set. Each integrate.sh run appends its stage timing lines, prefixed with date, time and branch, to `coordination/locks/gate-times.log` (next to `integration.log`), and a signal during the gate writes a `killed` row to `integration.log`.
- a. `cargo fmt --all -- --check`
- b. `cargo test --workspace`: unit tests plus the registry invariants of every area (`sections_are_valid` in each `content/mod.rs`)
- c. `trunk build` (debug) into `crates/dm-web/dist`
- d0/d. `npm ci` in `e2e/` if `node_modules` is missing, then every TeX fragment of every section is rendered with KaTeX (`throwOnError: true`); failures print the `where` (section, block, puzzle step, practice generator and seed)
- e. Playwright (2 workers): writes `e2e/.routes.txt` from `dm-catalog routes`, opens every route (fails on any console error, page error or `.katex-error`, screenshots each), then runs every `e2e/tests/**/*.spec.mjs`

**Dev server.** Each role has its own port block (platform 8110-8119, foundations 8120-8129, logic-sets 8130-8139, relations 8140-8149, induction 8150-8159, functions 8160-8169; see `/Users/seraiah/Projects/Discrete_Math/coordination/roles/`). `dev.sh` binds `127.0.0.1` only. Trunk prints a `localhost.` address; it still listens on 127.0.0.1. Stop the server when you are done. A running server rebuilds on file changes; wait for "success" in its log before testing.

**Desktop.** `dm-desktop` reads the web build from disk at runtime: `$DM_DIST`, else `<exe>/../Resources/dist` (inside the `.app`), else `crates/dm-web/dist`; `DM_DEV_URL=http://127.0.0.1:<port>/` loads a dev server instead. `DM_SMOKE=1` opens the window on `#/s/1.3`, waits for the shell and typeset math, prints one line `SMOKE_OK {...}` or `SMOKE_FAIL {...}`, exits 0 or 1, and times out after 30 s. Do not use it from an unattended shell unless you must; the browser tests cover the same ground without a window.

**Desktop persistence.** WKWebView does not reliably keep localStorage for the `dm://` origin, so the shell mirrors every `dm-lab.*` localStorage write (and the theme key `dm-theme`) over IPC to `<data dir>/progress.json` (atomic write) and seeds localStorage from that file at document start. Data dir: `$DM_DATA_DIR`, else `~/Library/Application Support/Discrete Math Lab/`; in smoke mode without `DM_DATA_DIR` nothing is persisted. Smoke hooks: `DM_SMOKE_SET_PROGRESS=<key>` adds a progress key before the app loads, `DM_SMOKE_EXPECT_PROGRESS=<key>` fails the smoke unless the key is present. The smoke line also reports `sections` (16 = all five areas). `bash scripts/desktop-smoke.sh` builds the `.app` (skip with `SKIP_BUILD=1`), runs it three times against `target/desktop-smoke-data/` (write, read back in a new process, negative control) and checks the section count; it opens a window for a few seconds per run, so it is not part of `check.sh` (run it once, not in parallel). Without a web build `cargo run -p dm-desktop` prints which command builds one.

**Integrate (`scripts/integrate.sh lead/<role>`).**
1. In your worktree: commit, `git -C <worktree> merge main`, resolve conflicts only in files you own (take `main`'s version of anyone else's), run `bash <worktree>/scripts/check.sh` until green.
2. Run integrate.sh from the **main** checkout path. It takes the lock `coordination/locks/main.lock`, merges your branch with `--no-ff` in a separate integration worktree (`worktrees/_integration`, detached, created on first use with APFS-cloned `target/` and `e2e/node_modules`), runs the gate THERE, and only after it passed fast-forwards the main checkout to the gated commit (`git merge --ff-only`; this also updates main's working tree), pushes, releases the lock. main therefore never holds an unverified merge, whatever happens (kill -9, crash). A lock is broken only when its holder pid is dead (a live gate is never displaced, however slow); the lock is released only if it is still ours. It can take several minutes (the lock wait is up to 8 minutes plus the gate): run it with Bash `timeout: 600000` or in the background.
3. Exit codes: **0** merged (a push failure prints a loud WARNING but still exits 0); **1** refused (bad usage, dirty tracked files in main, which is also logged as `refused-dirty-main` and listed, main not checked out, branch missing); **2** merge conflict (merge aborted, `main` untouched: merge `main` into your branch again and fix); **3** the gate failed in the integration worktree, or the gate modified a tracked file such as `Cargo.lock` (`main` was never touched; fix on your branch, **commit `Cargo.lock`**, merge main in, rerun check.sh); **4** lock timeout (retry in a few minutes; tell dm-orchestrator if it persists).
4. Results are appended to `coordination/locks/integration.log`. Never merge or push `main` by hand.

## 3. How to add a section

A section is one `SectionBundle` (`crates/dm-kit/src/registry.rs`). Copy `crates/area-foundations/src/content/s1_3.rs`:

```rust
pub const SECTION: &str = "1.3";
pub const LAB_DIVISION: &str = "division-explorer";

pub fn section() -> SectionBundle {
    SectionBundle {
        id: SECTION,                       // "1.3": the route is #/s/1.3
        chapter: 1,
        chapter_title: "Fundamentals",     // identical for every section of the chapter (sidebar groups by chapter)
        title: "Division Algorithm",       // as in the notes' table of contents
        pages: (23, 26),                   // first and last printed page
        lesson: lesson(),                  // Vec<Block>   (section 4)
        labs: vec![LabInfo { id: LAB_DIVISION, title: "Division explorer", description: r"Pick integers $m$ and $n$ ..." }],
        puzzles: vec![euclid_lemma(), coprime_product()],     // section 6
        practice: vec![PracticeGen { id: "remainder", title: "Find the remainder", generate: gen_remainder }, /* ... */],  // section 7
    }
}
```

Register it in the area's `content/mod.rs` (`pub mod s1_3;` and one entry in the vector):

```rust
pub mod s1_3;
pub fn sections() -> Vec<SectionBundle> {
    vec![s1_3::section()]      // keep notes order; dm-web and dm-catalog sort by numeric section id anyway
}
#[cfg(test)]
mod tests {
    #[test]
    fn sections_are_valid() {
        for s in super::sections() { assert!(s.problems().is_empty(), "{:?}", s.problems()); }
    }
}
```

A new section needs no change in `dm-web`, `dm-catalog`, the sidebar or the routes. It automatically gets four routes (`SectionBundle::routes`): `#/s/1.3` (Lesson), `#/s/1.3/labs`, `#/s/1.3/puzzles`, `#/s/1.3/practice`, plus a sidebar entry under its chapter, a "visited" tick, and the gate's route sweep. Placeholder sections (the other four areas still have one each) are replaced by changing the same `SectionBundle`; keep the id.

`SectionBundle::problems()` (run by `sections_are_valid` and `dm-catalog check`) fails on: a lesson block embedding an unknown lab/puzzle/practice id; duplicate ids; a puzzle with unknown or forward dependencies or whose intended order is not accepted by its own checker; a generator whose own correct answer is graded wrong (checked for seeds 0..20); an unterminated `$`.

## 4. How to write a lesson

A lesson is `Vec<Block>`; a `Block` is a `BlockKind` plus an optional notes citation. Use the `const fn` constructors and `.cite(...)`:

```rust
Block::heading("The theorem"),
Block::paragraph(r"Dividing one integer by another rarely comes out evenly. ...").cite(Cite::section(SECTION, 23)),
Block::result(ResultKind::Theorem, Some("Division Algorithm"),
    r"Let $m$ and $n$ be integers with $n > 0$. Then there are integers $q$ and $r$ with $0 \le r < n$ such that $m = n \cdot q + r$.",
    None)                                                    // Some(r"...proof...") to show a proof
    .cite(Cite::item(SECTION, "Theorem 1.3.0.1", 23)),
Block::definition("Divisor (recall)", r"For integers $a$ and $b$ ...").cite(Cite::item("1.1", "Definition 1.1.0.5", 7)),
Block::example(Some("Negative dividends"), r"For $m = -7$ and $n = 3$ we get ..."),   // None for no title
Block::remark(r"..."), Block::pitfall(r"Many programming languages ... $-7 \,\%\, 3$ ..."),
Block::display_math(r"m = n \cdot q + r"),                    // TeX without delimiters
Block::lab(LAB_DIVISION), Block::puzzle("euclid-lemma"), Block::practice("remainder"),   // embed by id
```

Block kinds: `Heading`, `Paragraph`, `Definition{term, body}`, `Result{kind: Theorem|Proposition|Lemma|Corollary, name, statement, proof}`, `Example{title, body}`, `Remark`, `Pitfall`, `DisplayMath`, and the embeds `Lab`, `Puzzle`, `Practice` (the id must exist in the same section). Every `&'static str` field is rich text. `Block::our_addition()` (const) sets `Block.ours = true` for material not in the notes: `LessonView` then shows a `(our addition)` badge (`.dm-ours`, `data-testid="ours-badge"`) instead of a citation. Browser test for the badge is pending K3 (the kit gallery; no current route has such a block).

`LessonView` wraps each inline `Lab` / `Puzzle` / `Practice` embed in `<div class="lesson-embed" data-testid="lesson-embed-<lab|puzzle|practice>-<id>">` (no layout of its own; inner test ids unchanged) so a test can scope to one embed; it appends nothing automatically. `PuzzleWidget` shows a check mark `<span class="puzzle-solved" data-testid="puzzle-solved" aria-label="Solved before">` in its heading when `puzzle:<section>/<id>` is in the stored progress (also right after solving, and after a reload); browser test `e2e/tests/platform/k3d-embed-solved.spec.mjs`.

**Citations.** `Cite::item("1.3", "Theorem 1.3.0.1", 23)` renders "Notes §1.3, Theorem 1.3.0.1 (p. 23)"; `Cite::section("1.3", 24)` renders "Notes §1.3 (p. 24)" for unnumbered text. Use the printed page (= PDF page). Put a citation on every definition and every numbered result; the first paragraph and remarks cite the section. A recalled item from another section cites that section (`Cite::item("1.1", ...)`). `TODO (platform)`: an "(our addition)" marker for blocks that go beyond the notes (K0).

**Rich text** (every text field, puzzle step, question prompt, option, explanation):
- `$...$` is inline math, `$$...$$` is display math (centered block). The TeX is passed to KaTeX untouched.
- A literal dollar sign in prose is `\$`: `r"costs \$5"`. Inside a formula `\$` is KaTeX's dollar sign and does not close the formula.
- An unterminated `$` is shown literally and reported by `problems()` ("unterminated $"); a stray `$` in prose means the gate fails, so escape it.
- Prose is plain text: no HTML, no markdown (`**bold**` shows the asterisks). Curly quotes and symbols such as `“ ” ≤ ∈` are fine in prose and in math.
- Display math (`$$...$$`) works inside paragraphs, examples and proofs. Do not use it in headings, puzzle steps or answer options (it breaks the line); put it in `Block::display_math`.

**Rust strings.** Write TeX in raw strings, `r"..."`, so backslashes are not doubled. If the text contains a double quote use `r#"..."#`. Non-raw strings need `\\le` and `\\$`; avoid them. In `format!` the braces of TeX must be doubled even in a raw string (`r"\{{{}\}}"` prints `\{1, 2\}`) and `{{`/`}}` appear in every `\mathbb{{Z}}`: put the TeX in a plain raw string and splice only the numbers when you can (`format!(r"${m} = {n} \cdot {qs} + {r}$")` as in `identity()`).

**KaTeX gotchas** (checked against 0.19.1). Defined: `\mid \nmid \le \ge \ne \equiv \pmod{n} \gcd \varnothing \emptyset \mathbb{Z} \N \implies \iff \therefore \square \lfloor \rfloor \dots \cdots \operatorname{...} \text{...}`, `aligned` inside `$$`. Not defined: `\lcm` (write `\operatorname{lcm}`), `\qed`, and `\begin{align}` in inline math (use `\begin{aligned}` or `$$`). `\newcommand` is accepted but does not carry over to other fragments, so spell everything out. Negative numbers in products need parentheses (`3 \cdot (-3)`), `-7 \,\%\, 3` needs `\%`. Words inside math go in `\text{...}`. The only authority is the gate's stage d (or `cargo run -q -p dm-catalog --manifest-path $R/Cargo.toml -- tex | node $R/e2e/validate-tex.mjs`, which needs `npm ci` in `e2e/` once).

## 5. How to add a lab

Four parts, in this order. Every lab: usable with mouse and keyboard, **never panics on any input**, shows *why* (witness or counterexample), has a browser test.

**a. Engine** (`src/engine/<name>.rs`, no Leptos): total functions that return `Result`/`Option` instead of panicking, exact arithmetic (`i128` for intermediate values, `checked_*` for `i64`), and tests with edge cases and a brute-force comparison. From `engine/division.rs`:

```rust
pub fn divide(m: i64, n: i64) -> Result<(i64, i64), DivError> {
    if n == 0 { return Err(DivError::ZeroDivisor); }
    let q = m.checked_div_euclid(n).ok_or(DivError::Overflow)?;   // never Rust's `/` and `%`: they truncate toward zero
    let r = m.checked_rem_euclid(n).ok_or(DivError::Overflow)?;
    Ok((q, r))
}
// tests: 0, negatives, n = 1, m = ±n, i64::MIN / -1, and
#[test]
fn brute_force_agrees() {
    for m in -60i64..=60 { for n in -12i64..=12 {
        if n == 0 { continue; }
        let r = (0..n.abs()).find(|r| (m - r) % n == 0).unwrap();     // the unique r found by search
        assert_eq!(divide(m, n), Ok(((m - r) / n, r)), "m={m} n={n}");
    } }
}
```

Give the engine a function that returns the *reason* (`check_pair` returns the list of failed conditions; `bezout` returns the coefficients) so the UI can show the witness.

**b. Describe the lab in the section** (`LabInfo` with a unique id, section 3) and embed it in the lesson with `Block::lab(id)`. Lab ids are unique across all areas: prefix when in doubt (`"sets-venn"`).

**c. UI** (`src/ui/<name>.rs`, compiled only with feature `ui`). Wrap the lab in `LabFrame` (title, description, body) and end the results with a `WhyPanel`. Condensed from `ui/division.rs`:

```rust
use dm_ui_kit::svg::{NumberLine, Point, Span, Tick};
use dm_ui_kit::{parse_lab_int, LabFrame, Math, WhyPanel};
use leptos::prelude::*;

#[component]
pub fn DivisionExplorer() -> impl IntoView {
    // Uncontrolled text inputs: set the signal in on:input, do NOT bind `prop:value`, or typing "-" gets wiped.
    let m_text = RwSignal::new(String::from("17"));
    let n_text = RwSignal::new(String::from("5"));
    let outcome = Memo::new(move |_| compute(&m_text.get(), &n_text.get()));   // Outcome::Ok{..} | Outcome::Error(String)
    let info = crate::content::s1_3::section().labs.into_iter().find(|l| l.id == LAB_DIVISION).expect("registered");
    let results = move || match outcome.get() {
        Outcome::Error(msg) => view! { <p class="lab-error" data-testid="div-error" role="alert">{msg}</p> }.into_any(),
        Outcome::Ok { m, n, q, r } => view! {
            <div class="lab-results">
                <p>"quotient q = " <strong data-testid="div-q">{q}</strong>
                   ", remainder r = " <strong data-testid="div-r">{r}</strong></p>
                <Math tex=format!(r"{m} = {} \cdot {} + {r}", paren(n), paren(q)) display=true />
                <NumberLine lo=lo hi=hi ticks=ticks spans=spans points=points testid="number-line" label="..." />
                <WhyPanel><p>{why}</p></WhyPanel>
            </div> }.into_any(),
    };
    view! {
        <LabFrame info=info>
            <div class="controls">
                <label class="field"><span>"Dividend m"</span>
                    <input type="text" inputmode="numeric" data-testid="div-a" value="17"
                           on:input=move |ev| m_text.set(event_target_value(&ev)) /></label>
                /* same for div-b */
            </div>
            {results}
        </LabFrame>
    }
}
```

Rules for the UI: text inputs parse with `parse_lab_int` (accepts `+`, the Unicode minus, rejects junk) and show an error message instead of blocking input; every failure path renders a message, never `unwrap`/index/`expect` on user data (the `expect` above is on a compile-time fact); put the pure input-to-outcome function (`compute`) in the same file with a `#[cfg(test)]` test that feeds `""`, `"abc"`, `"1e3"`, huge numbers and the engine's extremes. Use `Math tex=...` for formulas and `dm_ui_kit::rich_text(&str)` / `<RichText text=... />` for prose with `$...$`. `NumberLine` takes exact `i128` values. Look at `crates/dm-web/style.css` for existing classes (`controls`, `field`, `lab-results`, `lab-error`, `lab-note`, `why`); for new CSS or widgets, request them (section 9).

**d. Register the id** in the area's lab view function (`ui/mod.rs`); the app finds your lab through it, both in the lesson and on the Labs tab:

```rust
pub fn lab_view(id: &str) -> Option<AnyView> {
    match id {
        crate::content::s1_3::LAB_DIVISION => Some(view! { <division::DivisionExplorer /> }.into_any()),
        _ => None,
    }
}
```
(`mod division;` at the top of `ui/mod.rs`.) A `LabInfo` without a view shows "This lab is coming soon." on the Labs tab and nothing in the lesson, so register the view in the same commit.

**e. Test ids.** New labs name them `<lab-id>-<part>`: `division-explorer-input-m`, `division-explorer-q`, `division-explorer-error`, `division-explorer-why`. (The §1.3 lab predates the rule and keeps `div-a`, `div-b`, `div-q`, `div-r`, `div-identity`, `div-error`, `number-line`; its browser test depends on them.) Shell test ids already present: `sidebar`, `section-title`, `tab-lesson|labs|puzzles|practice`, `skip-link`, `theme-toggle`, `progress-summary`, `home-start-link`, `home-overall`, `home-chapter-<n>`, `home-section-<id>`, `home-counts-<id>`, `puzzle-<id>`, `puzzle-check`, `puzzle-result`, `practice-<id>`, `practice-input`, `practice-check`, `practice-new`, `practice-feedback`. `LabFrame` takes optional `id` (section `id` attribute) and `testid` (section `data-testid`, default `lab-<info.id>`, also `dm_ui_kit::lab_testid(id)`); existing callers need no change. `VerdictLine` (`children`, optional `testid`, optional extra `class`) renders `<p class="verdict" role="status" aria-live="polite" data-testid=..>` for the one-line live result; style hook `.verdict` in `dm-web/style.css`.

## 6. How to add a puzzle

A puzzle is "arrange the proof steps": the learner picks steps from a pool into an ordered list. Steps declare which steps they use (`after`), so any order that respects the dependencies is accepted, and distractors must be left out. Types are in `crates/dm-kit/src/puzzle.rs`; from `coprime_product()`:

```rust
Puzzle {
    id: "coprime-product",                       // unique in the section; test id is puzzle-coprime-product
    title: "Coprime divisors multiply",
    claim: r"If $m, n$ have no common prime factor, $m \mid k$ and $n \mid k$, then $mn \mid k$.",
    cite: Some(Cite::item(SECTION, "Proposition 1.3.0.6", 25)),
    steps: vec![                                  // listed in ONE valid order
        Step { id: "assume", text: r"Suppose $m \mid k$ and $n \mid k$, ...", after: &[] },
        Step { id: "unfold", text: r"Write $k = mq$ and $k = nr$ with integers $q, r$.", after: &["assume"] },
        Step { id: "bezout", text: r"As $\gcd(m, n) = 1$, ... $1 = sm + tn$.", after: &["assume"] },
        Step { id: "times-k", text: r"Multiply by $k$: $k = ksm + ktn$.", after: &["bezout"] },
        Step { id: "substitute", text: r"Use $k = nr$ ... $k = nrsm + mqtn$.", after: &["unfold", "times-k"] },
        /* factor, conclude ... */
    ],
    distractors: vec![
        Distractor { id: "ell-one", text: r"Take $\ell := sm + tn$.", why: r"$sm + tn = 1$, so this would claim $k = mn$." },
    ],
}
```

Rules: ids are unique across steps and distractors; `after` names earlier steps only (`problems()` rejects unknown or forward references and checks the intended order solves itself); give genuinely independent steps (`unfold` and `bezout` above) so there is more than one valid order, and add a test like `puzzles_accept_alternative_orders` that checks one alternative order and one wrong submission. Use 2-4 distractors that are *plausible mistakes* (a false inference, a misused hypothesis, a true but irrelevant statement); `why` explains the mistake and is shown after checking. The pool is shown in a fixed shuffled order (hash of the id), so listing order does not give the answer away.

What the checker reports (`Puzzle::check(&[ids])`, never panics): per submitted step in submitted order `Correct`, `NeedsFirst(ids)` (in the proof but a step it uses is not earlier), or `DoesNotBelong` (distractor, unknown id, repeated step); then one `Missing` per proof step left out; `solved` is true only when every entry is `Correct`. The widget shows these messages, marks the puzzle solved in `Progress`, and exposes `puzzle-check` / `puzzle-result`.

### Step groups (`GroupedPuzzle`)

`GroupedPuzzle { puzzle: Puzzle, groups: Vec<&'static [&'static str]> }` (`GroupedPuzzle::new(puzzle).with_groups(vec![&["b","c"]])`) is a wrapper beside `Puzzle` (area crates build `Puzzle` with struct literals, so it gets no new field). Ids of one group must be contiguous among the submitted steps; their inner order is only constrained by `after`; whole groups may swap. `check()` runs `Puzzle::check`, then turns the `Correct` entries of a split group into the new `StepFeedback::GroupSplit`; `problems()` adds: group id is not a proof step, id in two groups, empty group, intended order splits a group. `PuzzleWidget` does not use groups yet (pending K3: widget over `GroupedPuzzle`).

## 7. How to add a practice generator

A generator is a pure `fn(seed: u64) -> Question`, listed as `PracticeGen { id, title, generate }`. The widget shows the question for seed 0 first (so a browser test sees a fixed question), then seed+1 for each "New question". Use `dm_kit::Rng` (splitmix64, identical on wasm and native): `range(lo, hi)`, `nonzero(lo, hi)`, `coin()`, `index(len)`, `pick(&slice)`, `shuffle(&mut slice)`; aliases `choose` (= `pick`) and `bool()` (= `coin`). Only u64/i128 arithmetic: golden values for `Rng::new(42)` are pinned in `rng.rs` tests. Derive everything from the seed; if two generators in a section would otherwise correlate, offset the seed (`seed.wrapping_add(1000)`).

```rust
fn gen_remainder(seed: u64) -> Question {
    let (m, n) = pick_mn(seed);                       // Rng::new(seed).range(2, 12), ...
    let (q, r) = divide(m, n).unwrap_or((0, 0));      // never unwrap on generated data without a fallback
    Question {
        prompt: format!(r"Apply the Division Algorithm to $m = {m}$ and $n = {n}$. What is the remainder $r$?"),
        kind: QuestionKind::Numeric { answer: r },
        explanation: format!("{}.", identity(m, n, q, r)),    // shown after checking: say WHY it is right
    }
}
```

Question kinds (`QuestionKind`): `MultipleChoice{options, correct}` (radio buttons; shuffle options and compute `correct` after shuffling, as `gen_valid_pair` does; options must be distinct), `TrueFalse{answer}`, `SelectMany{options, correct: BTreeSet<usize>}` (checkboxes), `Numeric{answer: i64}`, `SetAnswer{answer: BTreeSet<i64>}`, `ListAnswer{answer: Vec<i64>}`. Answer formats students type (parsers never panic, whitespace and a leading `+` allowed, the Unicode minus `−` accepted): `-3`; sets `{1, -2, 3}` or `1 2 3` (order and duplicates ignored, `{}` is the empty set); lists `3, -1` (order matters; commas, semicolons or spaces; optional `{}`, `()`, `[]`). Three more kinds: `TokenSet{answer: BTreeSet<String>}` (typed words, `Answer::Tokens`; `parse_token_set`: optional braces, comma separated, trimmed, duplicates and order ignored, case-sensitive, `{}`/`∅`/empty = empty set; `answer_text()` is `{a, b}` sorted or `∅`), and `PairSet{answer: BTreeSet<(i64, i64)>}` (typed set of integer pairs, `Answer::Pairs`, for relations and graphs of functions; `parse_pair_set`: optional outer braces (`{}`, `\{ \}`, fullwidth), pairs in `()` (also `[]`, `⟨⟩`, fullwidth) with a comma inside, pairs separated by commas, semicolons or any whitespace, integers with optional `+`/`-`/`−`, so `{(1,2),(3,4)}` and `(1,2) (3,4)` both work; `{}`, `∅`, `\varnothing` and empty text are the empty set; order and duplicates ignored; `(1,2,3)`, `(1)`, `(a,b)`, unclosed or stray text and integers beyond `i64` are errors whose message quotes at most 30 characters of the typed text through `richtext::escape` and ends with the format hint; `pair_set_text(&set)` is TeX `\{(1,2),(3,4)\}` sorted, `\varnothing` for empty; `answer_text()` wraps it in `$...$`; the widget hint is `Type pairs like (1,2), (3,4); {} for none.`; `typed_question_problems` checks that the answer text is accepted by the parser) and `Custom{grader: Grader, sample_answer: String, format_hint: Option<&'static str>}` (typed text graded by a closure: `Question::custom(prompt, sample_answer, explanation, |text| Grade{..})`; `Grader(pub Arc<dyn Fn(&str) -> Grade + Send + Sync>)` with `Grader::new`, equality by `Arc::ptr_eq`; the closure gets the trimmed text and must not panic; `grade(&Answer::Text(..))` routes to it, other answer shapes are wrong; `sample_answer` must be non-empty and accepted by the grader: `registry_problems` and a dm-catalog test check this via `registry::typed_question_problems`). The prompt must say which order to type things in (`"Type them in the order q, r"`). The widget shows `Question::format_hint()` above the box. A malformed answer is graded wrong with a message that explains the format; it never errors.

Grading: `Question::grade(&Answer)` / `grade_text(&str)` returns `Grade{correct, feedback}`; the feedback says "Correct." or "Not quite. The answer is ..." followed by your `explanation`. The wrong-answer line strips one trailing full stop from the answer text first (`dm_kit::practice::trim_stop`, which keeps ellipses), so options may end in "." without doubling it; use `trim_stop` in your own templates too. `parse_int` (and so sets and lists) reports an out-of-range run of digits as "... has too many digits (limit 18)." instead of "is not an integer". In the widget, "New question" re-creates the whole prompt and answer controls (a `For` keyed by the seed) and the controls are controlled by the signals, so nothing ticked or typed survives it. Correct answers are recorded in `Progress` per generator.

**Echoing typed text.** Typed answers are untrusted: never put them raw into `Grade.feedback` (it is rendered as rich text, so `$\foo$` would become TeX and show a red KaTeX error). Wrap them with `dm_kit::richtext::escape(text)` (turns each `$` into `\$`; the built-in parse errors already do). A Custom grader that echoes its input must do the same.

**Invariants** (enforced by `SectionBundle::problems()` in your `sections_are_valid` test, `dm-catalog check` and the gate): for seeds 0..20, `q.grade(&q.correct_answer()).correct` holds, every TeX fragment of prompt, options, explanation and answer is balanced and rendered by KaTeX in stage d. Add your own test over many seeds as `generators_are_consistent` does (200 seeds, plus "four distinct options"). Generators must be total: no panic for any seed, including `u64::MAX`.

## 8. How to add a browser test

Create `e2e/tests/<area>/<name>.spec.mjs` (areas: `foundations`, `logic-sets`, `relations`, `induction`, `functions`; `platform` is the route sweep). Every `*.spec.mjs` below `e2e/tests/` is picked up by the gate. Copy the §1.3 one (`e2e/tests/foundations/division-explorer.spec.mjs`):

```js
import { test, expect } from '../../lib/fixtures.mjs';
const ROUTE = '#/s/1.3/labs';

test('division explorer: -7 divided by 3 gives q = -3, r = 2', async ({ app }) => {
  await app.open(ROUTE);                                   // loads the app once per worker, then switches by hash
  await app.fill('div-a', '-7');                           // by data-testid
  await app.fill('div-b', '3');
  await expect.poll(() => app.text('div-q')).toMatch(/(^|[^\d])-3(?!\d)/);   // app.text normalises the Unicode minus to "-"
  await expect(app.byTestId('number-line')).toBeVisible();
  await app.screenshot('division-explorer-neg7-by-3');     // -> e2e/screenshots/<name>.png
});
test('division explorer: b = 0 shows an error, no crash', async ({ app }) => {
  await app.open(ROUTE); await app.fill('div-a', '7'); await app.fill('div-b', '0');
  await expect(app.byTestId('div-error')).toBeVisible();
  await app.expectClean();                                 // throws on console/page errors or .katex-error seen so far
});
```

Cover per lab: a normal case with the exact displayed answer, an edge case (zero, negative, empty), junk input (`'abc'`, `''`, 23 digits) followed by recovery, and the "why" panel being visible. For puzzles and practice use the shell test ids (`puzzle-check`, `puzzle-result`, `practice-input`, `practice-check`, `practice-feedback`, `practice-new`). The first practice question is seed 0, so a test can type a wrong answer and assert the feedback starts with "Not quite"; to check a right answer, read the expected value from your engine's test or from the feedback text.

Helpers on `app` (see the header of `e2e/lib/fixtures.mjs`): `app.type(testid, text)` focuses the element (or its first input/textarea), selects all and types key by key so input events fire, without Enter; `app.typeEnter(testid, text)` does the same and presses Enter; `app.readText(testid)` is `app.text` (normalised); `app.assertNoConsoleErrors()` is `app.expectClean()`; `app.expectNoRawDollar()` fails if visible text in `#app` (outside `<code>`, `<pre>`, KaTeX MathML/annotation) still contains a `$`. `expectClean()` calls `expectNoRawDollar()` itself, so every test that ends clean is checked, and the route sweep checks every route. `fill`, `text`, `expectClean` are otherwise unchanged.

The `app` fixture fails the test at the end on any console error, page error or `.katex-error` (opt out with `app.allowErrors = true`); `freshApp` gives a clean browser context with empty localStorage (progress tests). Screenshots go to `e2e/screenshots/` (gitignored); look at them (Read tool) after a UI change. Never hard-code a port: the harness serves `crates/dm-web/dist` on an OS-assigned port on 127.0.0.1 and passes it as `DM_E2E_BASE_URL`. A test needs a fresh web build: run `trunk --config $R/crates/dm-web/Trunk.toml build` first, then `npm --prefix $R/e2e exec -- playwright test --config $R/e2e/playwright.config.mjs tests/<area>` (needs `e2e/.routes.txt` only for the route sweep; the gate does all of it). More in `e2e/README.md`.

`scripts/integrate.sh` kill safety: INT, TERM and HUP end in `exit 130` (the EXIT trap only releases our own lock); the merge and the gate run in the integration worktree, so even `kill -9` leaves main and origin untouched, and the next run (same or other branch) breaks the dead-pid lock, resets the integration worktree and gates again. `bash scripts/test-integrate.sh` (about 1 min, throwaway repo with a bare origin under `spikes/integrate-test-2`, deleted afterwards) tests: failing gate (3), conflict (2), a gate that dirties `Cargo.lock` (3), a stale lock file (3), kill -9, TERM, a live holder with an ancient lock (waiter exits 4, lock kept), a dead-pid lock, a dirty main (1), and the success path (ff, push, tree clean). check.sh runs everything with `--locked` (stage a2 fails with "commit your Cargo.lock").

## 8b. Widgets (dm-ui-kit)

Shared widgets for labs (`FormulaInput`, `TruthGrid`, `ArrowDiagram`, `RelationDigraph`, `VennSvg`); styled by a marked block "dm-ui-kit widgets" at the end of `crates/dm-web/style.css`. All are total: no panic on empty, long (10 000 chars), Unicode or junk input. Browser test: `e2e/tests/platform/kit-gallery.spec.mjs`.

**`FormulaInput`** (`formula.rs`). Props: `value: RwSignal<String>` (two-way; setting it from outside updates the box), optional `symbols: Vec<&'static str>` (default `DEFAULT_SYMBOLS` = ¬ ∧ ∨ → ↔ ⊕ ( )), `error_span: Signal<Option<(usize, usize)>>` (char range, clamped; empty or reversed range shows nothing), `on_enter: Callback<String>` (not while an IME composition is active), `testid` (default `formula-input`), `label` (aria-label, default "Formula"). Test ids: input `<testid>`, palette buttons `<testid>-sym-<index>` (`type=button`, `aria-label` in words via `symbol_name`), underline line `<testid>-error` (only present while the span is non-empty; the text is mirrored below the input with a wavy underline under the span). Palette clicks insert at the caret (replacing the selection), put the caret after the symbol and keep the focus (mousedown is prevented). Pure helpers: `insert_at(text, start_utf16, end_utf16, ins) -> (String, caret_utf16)` (swapped range put in order, out-of-range clamped, an offset inside a surrogate pair snaps to a character boundary), `split_span(text, (start_char, end_char)) -> (before, marked, after)`. Example: `<FormulaInput value=text error_span=span on_enter=Callback::new(move |t| submit(t)) testid="my-lab-formula" />`.

**`TruthGrid`** (`truth_grid.rs`). Props: `columns: Vec<GridColumn>` (`GridColumn { header_tex: String, editable: bool }`; the header is typeset with `Math`, no `$`), `rows: RwSignal<Vec<Vec<Option<bool>>>>` (row-major; edits write back, short rows are padded), optional `labels: GridLabels` (`TF` default: T/F; `Membership`: ∈/∉; blank is "—"), `highlight_row` / `highlight_col: Signal<Option<usize>>` (class `hl` on cells and headers), `on_change: Callback<(row, col, Option<bool>)>`, `on_focus: Callback<(row, col)>`, `testid` (default `truth-grid`), `label` (aria-label of the `role="grid"` container, default "Truth table"). Test ids: cell `<testid>-cell-<row>-<col>`, header `<testid>-head-<col>`. Editable cells are `<button role="gridcell">`, others `<div role="gridcell">`; cells have `aria-label` "Row r, column c: true|false|blank". Keyboard: click, Enter or Space cycle blank, T, F, blank (`next_value`); `t`/`f` set, Backspace/Delete clear (`key_value`); arrows, Home, End move the focus and clamp at the edges, no wrap (`move_focus(row, col, rows, cols, key) -> (row, col)`); roving tabindex (exactly one cell has `tabindex=0`). Zero rows or columns render an empty grid. Example: `<TruthGrid columns=cols rows=cells labels=GridLabels::Membership on_change=Callback::new(move |(r, c, v)| ...) />`.

**`ArrowDiagram`** (`arrow_diagram.rs`). Two or three columns of dots joined by arrows (functions, relations between sets). Props: `columns: Vec<Vec<ArrowNode>>` (`ArrowNode { label_tex, aria }`; labels are plain text, not TeX: shown cut to 12 characters (headings to 24), in full in `aria` and `<title>`), optional `headings: Vec<String>`, `arrows: Signal<Vec<Arrow>>` (`Arrow { from: (col, idx), to: (col, idx), class }`; an arrow with a missing end is skipped), optional `node_class: Signal<Vec<((col, idx), String)>>` (classes `hl`, `ok`, `bad`), optional `on_node: Callback<(col, idx)>`, `testid` (default `arrow-diagram`), `label` (aria-label, default "Arrow diagram"). Test ids: svg `<testid>`, node `<testid>-node-<col>-<idx>`, arrow `<testid>-arrow-<k>` (k = index in the input list; `data-from`/`data-to` = "col,idx", `aria-label` "from X to Y"). Arrowheads are polygons computed in Rust (they take the arrow colour in every browser; no `<marker>`). Keyboard (only when `on_node` is set, then the svg is `role="group"` and nodes are `role="button"` with roving tabindex; otherwise `role="img"` and nodes are not focusable): Up/Down inside a column, Left/Right to the next non-empty column, Home/End, clamped, no wrap (`move_node`; focus stays inside the diagram that has it); Enter, Space and click call `on_node`. Pure helpers: `node_center(cols, col, idx, count) -> (x, y)` (clamps, always inside the 560x320 box), `arrow_endpoints(a, b, r)` (pulls both ends in by `r`; closer than `2r` or equal points give the midpoint twice, never NaN), `arrow_head`, `valid_arrows`, `truncate_label`. Example: `<ArrowDiagram columns=cols arrows=arrows on_node=Callback::new(move |(c, i)| ...) testid="my-fn" />`.

**`RelationDigraph`** (`digraph.rs`). The directed graph of a relation on at most 12 elements on a circle. Props: `n` (clamped to 12), optional `labels: Vec<String>` (default 1..n; shown cut to 4 characters, full in aria and `<title>`), `edges: Signal<Vec<(usize, usize)>>` (`(i, j)` means i R j, 0-based; duplicates drawn once, out of range skipped, see `clean_edges`), optional `node_class: Signal<Vec<(usize, String)>>`, `edge_class: Signal<Vec<((usize, usize), String)>>` (`hl`, `ok`, `bad`, e.g. witnesses), `on_node: Callback<usize>`, `testid` (default `relation-digraph`), `label` (default "Relation digraph"). Test ids: svg `<testid>`, node `<testid>-node-<i>`, edge `<testid>-edge-<i>-<j>` (a `<g>` holding a `path.edge-line` and a head polygon; a self-loop is `-edge-<i>-<i>`). An edge whose reverse is also present is drawn as a curve bulging to the right of its direction, so the pair shows two arcs; other edges are straight. Same keyboard model as `ArrowDiagram` (Left/Up previous, Right/Down next, Home/End; `move_index`). Pure helpers: `circle_layout(n, w, h)` (n = 0 empty, 1 centre, always inside the box and finite), `edge_shape(a, b, r, bend)`, `loop_shape(p, centre, r, loop_r)`, `clean_edges(n, edges)`. Browser test: `e2e/tests/platform/kit-diagrams.spec.mjs`. Example: `<RelationDigraph n=4 edges=edges edge_class=witness on_node=Callback::new(move |i| ...) />`.

**`VennSvg`** (`venn.rs`). A Venn diagram of two or three sets in a universe box, every region shadeable and optionally clickable. Props: `sets: Vec<String>` (plain-text labels; 2 or 3, extra ones ignored, fewer than 2 padded to 2 with `A`, `B` (skipping a name already used), a blank label becomes `A`/`B`/`C`; shown cut to 8 characters, in full in aria and `<title>`), optional `universe_label` (default `U`), optional `shade: Signal<Vec<(u8, String)>>` (mask -> class `hl`, `ok` or `bad`; other class names and masks outside `0..2^n` are ignored), optional `on_region: Callback<u8>` (click, Enter, Space), `testid` (default `venn`; give two diagrams on one page different testids so test ids stay unique; clipPath ids carry a per-instance counter and never collide), `label` (aria-label, default "Venn diagram"). **Region id = membership bitmask**: bit `i` is set when the element is in set `i` (set 0 = value 1, set 1 = value 2, set 2 = value 4); mask 0 is the region outside every circle (inside the box). Test ids: svg `<testid>`, region `<testid>-region-<mask>` (`data-mask`, `aria-label` such as "in A and B, not C", "outside A, B and C", "in A, B and C"), circle outline `<testid>-set-<i>`. Layout is a fixed 560x320 viewBox: two circles r 100 at (210,160) and (350,160), or three circles r 85 at (230,125), (330,125), (280,208); regions are `<rect>`s clipped by `clipPath`s (a circle for "in set i", box-minus-circle with `evenodd` for "not in set i", nested for the intersection), no path intersections by hand. Keyboard only when `on_region` is set (then svg `role="group"`, regions `role="button"` with `aria-pressed` and one roving `tabindex=0`, Left/Up previous mask, Right/Down next, Home/End, clamped, no wrap; Enter/Space/click call `on_region`); otherwise svg `role="img"` and regions are not focusable. A click is hit-tested on the clipped shape (a click at `region_label_pos` lands in that region). Styled in the widgets block of `style.css` (`.venn-region.hl|ok|bad .venn-shape`, `.venn-focus-ring`; uses only the existing colour variables). Pure helpers (unit tested): `region_masks(n)` (0..2^n; `n` clamped to 2..=3 everywhere), `region_name(labels, mask)`, `region_label_pos(n, mask)` (inside the box, inside its own region, finite; out-of-range mask gives mask 0's position), `mask_of(n, &[bool])`, `point_mask(n, x, y)`, `move_mask(n, cur, key)`, `shade_class(n, list, mask)`, `venn_circles(n)`, `normalize_labels`. Example: to shade "A and B but not C" in a 3-set lab with `sets=vec!["A".to_string(), "B".into(), "C".into()]`, `shade=Signal::derive(move || vec![(mask_of(3, &[true, true, false]), "ok".to_string())])` (that is mask 3); `on_region=Callback::new(move |m| toggle(m))`. Browser test: `e2e/tests/platform/kit-venn.spec.mjs`.

**Kit gallery.** `dm_ui_kit::gallery::gallery_section()` is the section `kit` ("Kit gallery (developers)", chapter 99), with labs `kit-formula`, `kit-grid`, `kit-arrows`, `kit-digraph` and `kit-venn` (test ids `lab-kit-formula`, `lab-kit-grid`, `kit-formula-input`, `kit-grid`, `kit-arrows`, `kit-digraph`, `kit-venn` (three sets, clickable; status line `kit-venn-status` "Chosen masks: 1, 5"), `kit-venn2` (two sets, read-only, shaded), ...). `dm-catalog` and `dm-web` registries add it, so `#/s/kit/labs` is in `dm-catalog -- routes` and the route sweep; the sidebar skips it (filter on `gallery::KIT_SECTION` in `dm-web/src/app.rs`) and the start page does not link it. Add new widgets as a lab there.

## 8c. Shell (dm-web)

Files: `app.rs` (App, Sidebar, Home, SectionPage), `chapters.rs` (pure helpers `chapters_of`, `continue_section`, `roving_next`), `theme.rs`, `route.rs`, `registry.rs`. Browser test: `e2e/tests/platform/shell-a11y.spec.mjs`.

- **Skip link.** First element inside `#app`: `<a class="skip-link" data-testid="skip-link" href="#content">Skip to content</a>`. Off-screen until focused, then shown with a 4 px outline. Because routes are hashes, its click handler calls `preventDefault` and focuses `<main id="content" tabindex="-1" aria-label="Page content">` instead of changing the hash.
- **Focus management.** After every route change (not on first load) the shell scrolls to the top and focuses `<main>` (`land_on_content`). A visible focus ring is never removed: global `:focus-visible { outline: 3px solid var(--accent) }`, `main:focus-visible` has a thin inset ring. Area crates must not set `outline: none`. The four tab links (`tab-lesson|labs|puzzles|practice`, ids `dm-tab-0..3`) also answer ArrowLeft/ArrowRight (wrapping), Home and End by moving focus (`roving_next`); they stay ordinary links, all tabbable, Enter follows.
- **Theme.** `theme::Theme {System, Light, Dark}` (`next`, `parse`: unknown = System, `as_str`, `label`, `attr`). Stored in localStorage key `dm-theme` (`system|light|dark`; missing storage is tolerated), applied as `data-theme="light|dark"` on `<html>` (no attribute for System). `index.html` applies it in an inline script before first paint and `main` applies it again. The sidebar footer button `data-testid="theme-toggle"` shows `Theme: <mode>`, has an `aria-label` naming the current and the next mode, and cycles System, Light, Dark. The desktop shell mirrors `dm-theme` to its data file like the progress keys.
- **Colours in CSS.** Shell colours are variables on `:root` (`--bg --panel --ink --muted --line --accent --accent-soft --on-accent --def* --thm* --warm* --warm-line --ok* --hover --btn --btn-hover`); the dark values live in `:root[data-theme="dark"]`. The OS preference is deliberately NOT followed yet (theme System means light): several area labs set hard-coded light backgrounds inline, which are unreadable with the near-white dark `--ink` (cx-hunter chips §1.4, congruence explorer and partition chips §3.2/§3.3, diagonal lab §5.3). Dark is opt-in through the toggle. Once the area dark-mode pass has landed, add back an `@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { ... } }` block with the same variables. New CSS and area inline styles should use the variables (no hard-coded `#fff` or light greys); KaTeX inherits the text colour. The sidebar is `position: sticky` at viewport height so the toggle stays reachable.
- **Home page.** Chapter cards from `chapters_of(registry::sections())` (kit gallery skipped): `home-chapter-<n>` (a `section`), one `li` per section `home-section-<id>` with the lesson link, the visited tick (`.done`), and `home-counts-<id>` ("Puzzles 1 of 3 · Practice 0 of 4": `puzzle:<id>/` and `practice:<id>/` key counts over the section's own totals; "none" when a section has none). `home-start-link` reads "Start with §<id> <title>" on a fresh profile, "Continue with …" afterwards, and links to the first section in notes order whose `visited:<id>` key is missing (`continue_section`), or to the first section when all are visited. `home-overall` is the overall line; `progress-summary` keeps its three global counts (`visited:`, `puzzle:`, `practice:` prefixes).
- **Start link.** `home-start-link` (an `<a>`, class `home-continue`; formerly `home-continue`) names the section with its real registry title ("Continue with §1.1 ...", never hard-coded text). The label turns into "All lessons visited. Start again with" when everything is visited.
- **Progress wording and line.** All fractions read "a of N" (`fraction()`; "none" when N = 0), shared by the home counts, the overall line and the section header through `progress_line()`. `<p class="section-progress" data-testid="section-progress">` sits under every section title ("Puzzles 0 of 3 · Practice 1 of 4"), reactive, counting only real item keys (`solved_counts`).
- **Layout.** The sidebar is `position: sticky; top: 0; height: 100vh; overflow-y: auto` (static below 760 px); the sidebar number column is 48 px with an 8 px gap so `4.1.1` never touches the title; `.content` has `min-width: 0` and `.katex-display` scrolls inside itself, so there is no page-wide horizontal scroll at 900 px. Browser test: `e2e/tests/platform/shell-polish.spec.mjs`.
- **Desktop smoke count.** `scripts/desktop-smoke.sh` takes the expected sidebar section count from `cargo run -q -p dm-catalog -- routes` (lines matching `^#/s/[0-9][0-9.]*$`, which skips the kit gallery) and fails printing both numbers.

## 9. Conventions

- **Own words.** All app text is ours; mathematical statements are exact. Never paste the notes' prose, jokes or exercises (write new exercises of the same kind). The repo is public.
- **Follow the notes' conventions per section** (see `planning/notes-map/*.md`): for example 0 is a natural number; `b | a` is written only for `b != 0`; the Division Algorithm is stated for `n > 0` with `0 <= r < n` (the lab's negative-divisor case is labelled an extension). Where the app must choose, it chooses what the notes choose. A wrong definition is worse than a missing feature.
- **Citations**: `Notes §x.y, Definition x.y.z (p. N)` through `Cite::item`; numbered definitions and main results all carry one.
- **Names**: use the notes' variable names in prose and labels (`m`, `n`, `q`, `r`); lab ids and puzzle ids are lowercase-kebab; section files `s<chapter>_<section>.rs`.
- **Ownership**: edit only what you own (section 1). `Cargo.toml`/`Cargo.lock` at the root, `style.css`, and everything in `dm-kit`, `dm-ui-kit`, `dm-web`, `dm-desktop`, `scripts/` belong to platform. Need something? Write `/Users/seraiah/Projects/Discrete_Math/coordination/requests/<from>--platform--<slug>.md` (what you need, why, what you do meanwhile), then send Orchestrator 2 a one-line doorbell. Platform answers inside the file. Build a minimal private version in your area crate meanwhile and switch when the shared one lands.
- **Commits**: small and often, on your branch, in your worktree; integrate after every finished item.

Not built yet (`TODO (platform)`): glossary/search, a dark-mode pass over every lab (the shell and the kit widgets use the colour variables, area crates must too). Check the request files in `coordination/requests/` for their status before building private copies.

## 10. Pitfalls

- Rust `/` and `%` truncate toward zero: `-7 % 3 == -1`. Use `div_euclid`/`rem_euclid` (their `checked_` forms for `i64::MIN`).
- Leptos 0.8 closures must be `Send + Sync`, so content must be `'static` data: `SectionBundle` strings are `&'static str`, the registry is a `static OnceLock` handing out `&'static SectionBundle`. Keep lab state in signals created inside the component.
- Do not bind `prop:value` on text inputs that accept partial input (`-`, empty): it wipes what the user is typing. Use `on:input` plus an initial `value=` attribute.
- Never `unwrap`/index/`as` on user input or generated data without a bound. Parse with `parse_lab_int` / `parse_int*`, handle `Err`, and test `""`, `"abc"`, `"1e3"`, 25 digits, `i64::MIN`.
- `$` in prose must be `\$`; a stray one fails the gate. TeX in a `format!` needs doubled braces (see section 4). An unescaped `{`/`}` in a `format!` string is a compile error.
- Every TeX fragment of every generator seed 0..20 is validated: a generator that produces `$--3$` or `$x = 5 \cdot -3$` fails stage d. Parenthesise negatives.
- Lab ids are global; puzzle and practice ids are per section. Duplicate or unknown ids fail `problems()`.
- `chapter_title` must be identical in every section of a chapter (the sidebar groups consecutive sections by chapter number).
- A lab listed in `labs` but missing from `lab_view` is only a "coming soon" card: the gate will not tell you. Test the Labs tab.
- The first practice question of every generator is seed 0 and the pool order of a puzzle is fixed: browser tests may rely on both; changing a generator's seed use changes what tests see.
- `trunk build` writes `crates/dm-web/dist` (gitignored); the browser tests and the desktop app read it. After changing Rust or content, rebuild before running Playwright by hand. The gate always rebuilds.
- Do not run `integrate.sh` from a dirty main checkout, and never edit files in the main checkout by hand; the gate may be running there.
- Servers: only on 127.0.0.1 and only on your port block; stop every server and window you start. One zombie `trunk serve` holds the port and the build lock.
- `cargo fmt --all` before every commit: stage a of the gate rejects unformatted code.
- Known open issues in the skeleton: puzzle list focus is lost after Up/Down/Remove (the list re-renders); the §1.3 lab has no "try your own (q, r)" box yet (`check_pair` exists); `SectionPage` marks a lesson visited while rendering. Report others to platform as requests.
