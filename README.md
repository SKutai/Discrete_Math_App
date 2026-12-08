# Discrete Math Lab

A desktop study app for an introduction to proofs (fundamentals and logic, sets, equivalence relations, induction, functions): lessons with typeset mathematics, interactive labs, "arrange the proof steps" puzzles, auto-graded practice and progress tracking. Rust everywhere: Leptos (WebAssembly, built with Trunk) with vendored KaTeX, inside a small native WebView shell (wry).

Needs: Rust with the `wasm32-unknown-unknown` target, and `trunk`.

```sh
scripts/dev.sh 8110                 # dev server with live reload: http://127.0.0.1:8110/
(cd crates/dm-web && trunk build)   # web build -> crates/dm-web/dist
cargo run -p dm-desktop             # desktop window showing crates/dm-web/dist
DM_SMOKE=1 cargo run -p dm-desktop  # smoke test: prints SMOKE_OK / SMOKE_FAIL, exits 0 / 1
scripts/build-app.sh                # builds "Discrete Math Lab.app" under target/bundle/ and prints its path
cargo test --workspace              # unit tests (no web build needed)
cargo run -q -p dm-catalog -- routes   # every route; `tex` lists every TeX fragment as JSON lines
```
