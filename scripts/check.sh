#!/usr/bin/env bash
# THE GATE. Runs from any cwd; identical in the main checkout and in every worktree.
# Stages (each timed; stops at the first failure):
#   a. fmt   b. test   c. wasm build (trunk, debug)   d. TeX validation   e. browser tests
# Environment: DM_E2E_PORT (fixed port for the test server; default: OS-assigned),
#              DM_E2E_WORKERS (Playwright workers, default 2; 4 when DM_GATE_CONTEXT=integration),
#              DM_E2E_CHANNEL=chrome (force Chrome),
#              DM_GATE_NICE (priority lowered by renice at start, default 10; 0 = leave alone),
#              DM_GATE_CONTEXT=integration (set by integrate.sh: no renice, 4 Playwright workers).
set -euo pipefail

# Lower our own priority (children inherit it) so a lead's pre-check does not starve the integration
# gate. Never for the gate run by integrate.sh, and never fatal.
if [ "${DM_GATE_CONTEXT:-}" != "integration" ] && [ "${DM_GATE_NICE:-10}" != "0" ]; then
  renice -n "${DM_GATE_NICE:-10}" -p $$ >/dev/null 2>&1 || true
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$ROOT"

TOTAL_START=$SECONDS

fmt_time() { printf '%dm%02ds' $(($1 / 60)) $(($1 % 60)); }

run_stage() {
  local name="$1"; shift
  local start=$SECONDS
  cd "$ROOT"
  echo
  echo "=== [gate] $name"
  if "$@"; then
    echo "=== [gate] $name: ok ($(fmt_time $((SECONDS - start))))"
  else
    local rc=$?
    echo
    echo "!!! GATE FAILED at stage '$name' after $(fmt_time $((SECONDS - start))) (exit $rc) in $ROOT" >&2
    echo "!!! Fix it and rerun: $ROOT/scripts/check.sh" >&2
    exit 1
  fi
}

stage_fmt() { cargo fmt --all -- --check; }
# --locked everywhere: a gate run must never rewrite Cargo.lock (or any tracked file).
stage_locked() {
  if ! cargo metadata --locked --format-version 1 >/dev/null; then
    echo "Cargo.lock is out of date with the Cargo.toml files. Run 'cargo update -w' (or cargo build) on your branch and COMMIT Cargo.lock." >&2
    return 1
  fi
}
stage_test() { cargo test --workspace --locked --quiet; }
stage_wasm() { cd "$ROOT/crates/dm-web" && trunk build --locked; }
stage_tex() {
  # file, not a pipe: node v26 crashes/garbles reading a large pipe on fd 0
  local out="$ROOT/target/dm-tex-fragments.jsonl"
  mkdir -p "$ROOT/target" || return 1
  cargo run --locked -q -p dm-catalog -- tex > "$out" || { echo "dm-catalog tex failed" >&2; return 1; }
  node "$ROOT/e2e/validate-tex.mjs" "$out" || return 1
}
# NOTE: stage functions run inside an "if", where errexit is off: every step needs "|| return 1".
stage_browser() {
  cargo run --locked -q -p dm-catalog -- routes > "$ROOT/e2e/.routes.txt" || return 1
  if [ ! -s "$ROOT/e2e/.routes.txt" ]; then
    echo "dm-catalog printed no routes" >&2
    return 1
  fi
  cd "$ROOT/e2e" || return 1
  # chromium (shared download cache) or the installed Chrome as fallback
  node ensure-browser.mjs >/dev/null || return 1
  if [ -z "${DM_E2E_WORKERS:-}" ] && [ "${DM_GATE_CONTEXT:-}" = "integration" ]; then
    export DM_E2E_WORKERS=4
  fi
  npx playwright test || return 1
}

# stage d needs node_modules too (katex); make sure it exists before then
ensure_node_modules() {
  if [ ! -d "$ROOT/e2e/node_modules/katex" ] || [ ! -d "$ROOT/e2e/node_modules/@playwright/test" ]; then
    cd "$ROOT/e2e" && npm ci --no-audit --no-fund
  fi
}

run_stage "a. cargo fmt --check" stage_fmt
run_stage "a2. Cargo.lock is committed and current" stage_locked
run_stage "b. cargo test --workspace" stage_test
run_stage "c. wasm build (trunk build, debug)" stage_wasm
run_stage "d0. e2e npm deps" ensure_node_modules
run_stage "d. TeX validation (KaTeX, throwOnError)" stage_tex
run_stage "e. browser tests (Playwright)" stage_browser

echo
echo "=== [gate] ALL STAGES PASSED in $(fmt_time $((SECONDS - TOTAL_START))) ($ROOT)"
