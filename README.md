# Discrete Math Lab

A desktop study app for an introduction to proof writing (fundamentals and logic, sets, equivalence relations, induction, functions). It follows a set of course notes section by section with typeset lessons, interactive labs, "arrange the proof steps" puzzles, auto-graded practice and progress tracking. Rust everywhere: Leptos (WebAssembly, built with Trunk), vendored KaTeX, and a small native WebView window (wry).

## Run it

Needs Rust with the `wasm32-unknown-unknown` target, and [`trunk`](https://trunkrs.dev). Run the commands from the repository root.

```sh
scripts/dev.sh 8110                 # dev server with live reload: http://127.0.0.1:8110/
(cd crates/dm-web && trunk build)   # web build -> crates/dm-web/dist
cargo run -p dm-desktop             # desktop window showing that build
scripts/build-app.sh                # builds "Discrete Math Lab.app" in target/bundle/ and prints its path
```

One command to get the app: `scripts/build-app.sh` (it also builds the web part). Then double-click `target/bundle/Discrete Math Lab.app` (or `open "target/bundle/Discrete Math Lab.app"`). Progress is kept between runs in `~/Library/Application Support/Discrete Math Lab/progress.json` (override the folder with `DM_DATA_DIR`). `scripts/desktop-smoke.sh` checks that on the real app.

Tests: `cargo test --workspace` (unit tests), `scripts/check.sh` (the full gate: format, tests, web build, TeX validation, browser tests; about 25 s warm).

## Docs

- [`ARCHITECTURE.md`](ARCHITECTURE.md): versions, crate layout, every command, and how to add a section, lesson, lab, puzzle, practice generator and browser test (examples from the reference section, Notes §1.3).
- `crates/area-foundations/src/content/s1_3.rs`: the reference section to copy.
- `e2e/README.md`: browser tests and TeX validation.
