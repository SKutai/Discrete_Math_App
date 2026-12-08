#!/usr/bin/env bash
# The only way main changes tonight:  scripts/integrate.sh lead/<role>
#
# Merges the branch into main in a separate integration worktree (default worktrees/_integration,
# detached), runs the gate THERE, and only after it passed fast-forwards the MAIN checkout (found via
# git's common dir) to the gated commit and pushes. A crash or SIGKILL at any point leaves main and
# origin untouched. A lock is only broken when its holder pid is dead. Exit codes:
#   0 merged (and pushed, or pushed-failed with a loud WARNING)   1 refused (bad state / bad usage)
#   2 merge conflict (merge aborted)   3 gate failed (main reset to where it was)   4 lock timeout
#
# Test overrides (env): DM_INT_MAIN_DIR, DM_INT_LOCK_DIR, DM_INT_LOG, DM_INT_GATE_CMD,
#   DM_INT_LOCK_WAIT (seconds, default 480), DM_INT_POLL (seconds, default 10),
#   DM_INT_WORK_DIR (integration worktree), DM_INT_PUSH_RETRY_DELAY (seconds, default 10)
set -euo pipefail
export GIT_TERMINAL_PROMPT=0

BRANCH="${1:-}"
if [[ -z "$BRANCH" || $# -ne 1 || ! "$BRANCH" =~ ^[A-Za-z0-9._/-]+$ ]]; then
  echo "usage: scripts/integrate.sh lead/<role>" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
if [[ -n "${DM_INT_MAIN_DIR:-}" ]]; then
  MAIN_DIR="$DM_INT_MAIN_DIR"
else
  COMMON="$(git -C "$SCRIPT_DIR" rev-parse --path-format=absolute --git-common-dir)"
  MAIN_DIR="$(dirname "$COMMON")"
fi
LOCK_DIR="${DM_INT_LOCK_DIR:-/Users/seraiah/Projects/Discrete_Math/coordination/locks/main.lock}"
LOG_FILE="${DM_INT_LOG:-$(dirname "$LOCK_DIR")/integration.log}"
TIMES_FILE="${DM_INT_TIMES_LOG:-$(dirname "$LOG_FILE")/gate-times.log}"
WORK_DIR="${DM_INT_WORK_DIR:-$(dirname "$MAIN_DIR")/worktrees/_integration}"
GATE_CMD="${DM_INT_GATE_CMD:-$WORK_DIR/scripts/check.sh}"
LOCK_WAIT="${DM_INT_LOCK_WAIT:-480}"
POLL="${DM_INT_POLL:-10}"
PUSH_DELAY="${DM_INT_PUSH_RETRY_DELAY:-10}"

git_main() { git -C "$MAIN_DIR" "$@"; }
log() { echo "[integrate] $*"; }
log_result() { # <old> <new> <result>
  mkdir -p "$(dirname "$LOG_FILE")"
  echo "$(date '+%F %T') $BRANCH $1..$2 $3" >> "$LOG_FILE" || true
}

# Append the gate's stage timing lines (and the total) to gate-times.log; never fatal.
record_gate_times() { # <file with the gate's stdout>
  [[ -f "$1" ]] || return 0
  { mkdir -p "$(dirname "$TIMES_FILE")" \
      && grep -E '^=== \[gate\] .*(: ok \(|ALL STAGES PASSED)' "$1" \
        | sed "s|^|$(date '+%F %T') $BRANCH |" >> "$TIMES_FILE"; } 2>/dev/null || true
  rm -f "$1" 2>/dev/null || true
}

# Set while the gate runs, so a signal during the gate is logged as `killed`.
IN_GATE=0
GATE_OUT=""
# shellcheck disable=SC2329  # invoked via trap
on_signal() {
  if [[ "$IN_GATE" == 1 ]]; then
    IN_GATE=0
    log_result "-" "-" "killed"
    [[ -n "$GATE_OUT" && -f "$GATE_OUT" ]] && rm -f "$GATE_OUT" || true
  fi
  exit 130
}

# --- preconditions that do not need the lock ---
if [[ ! -d "$MAIN_DIR" ]] || ! git_main rev-parse --git-dir >/dev/null 2>&1; then
  echo "REFUSED: $MAIN_DIR is not a git checkout" >&2; exit 1
fi
if ! git_main rev-parse --verify --quiet "refs/heads/$BRANCH" >/dev/null; then
  echo "REFUSED: branch $BRANCH does not exist in $MAIN_DIR" >&2; exit 1
fi

# --- lock ---
HAVE_LOCK=0
lock_field() { sed -n "s/^$1=//p" "$LOCK_DIR/info" 2>/dev/null | head -1 || true; }
# shellcheck disable=SC2329  # invoked via trap
release_lock() {
  # main is only ever changed by a fast-forward to an already gated commit, so there is nothing to
  # undo on main. Release the lock only if it is still ours (never delete a successor's lock).
  if [[ "$HAVE_LOCK" == 1 ]]; then
    if [[ "$(lock_field pid)" == "$$" ]]; then rm -rf "$LOCK_DIR"; fi
    HAVE_LOCK=0
  fi
}
trap release_lock EXIT
trap on_signal INT TERM HUP

# A lock is stale only if its holder is dead. A live holder is NEVER displaced, however long the
# gate takes. Only a lock without a readable pid (holder died before writing info) ages out.
lock_is_stale() {
  local pid start now
  pid="$(lock_field pid)"
  start="$(lock_field start_epoch)"
  now="$(date +%s)"
  if [[ -z "$pid" ]]; then
    [[ -z "$start" ]] && start="$(stat -f %m "$LOCK_DIR" 2>/dev/null || stat -c %Y "$LOCK_DIR" 2>/dev/null || echo "$now")"
    (( now - start > 60 )) && { log "lock has no holder pid and is older than 60s"; return 0; }
    return 1
  fi
  if ! kill -0 "$pid" 2>/dev/null; then
    log "lock holder pid $pid is dead"; return 0
  fi
  return 1
}

acquire_lock() {
  mkdir -p "$(dirname "$LOCK_DIR")"
  local waited=0 snap
  while true; do
    if mkdir "$LOCK_DIR" 2>/dev/null; then
      HAVE_LOCK=1
      {
        echo "branch=$BRANCH"
        echo "pid=$$"
        echo "start=$(date '+%F %T')"
        echo "start_epoch=$(date +%s)"
      } > "$LOCK_DIR/info"
      return 0
    fi
    snap="$(cat "$LOCK_DIR/info" 2>/dev/null || true)"
    if lock_is_stale; then
      # TOCTOU guard: another waiter may have broken this lock and a new holder taken it since.
      if [[ "$(cat "$LOCK_DIR/info" 2>/dev/null || true)" == "$snap" ]]; then
        log "breaking stale lock ($(echo "$snap" | tr '\n' ' '))"
        local graveyard="$LOCK_DIR.stale.$$"
        mv "$LOCK_DIR" "$graveyard" 2>/dev/null && rm -rf "$graveyard"
      fi
      continue
    fi
    if (( waited >= LOCK_WAIT )); then
      echo "TIMEOUT: could not get $LOCK_DIR within ${LOCK_WAIT}s (held by: $(echo "$snap" | tr '\n' ' '))" >&2
      log_result "-" "-" "lock-timeout"
      exit 4
    fi
    log "waiting for lock (held by: $(lock_field branch)), ${waited}s of ${LOCK_WAIT}s"
    sleep "$POLL"
    waited=$((waited + POLL))
  done
}
acquire_lock

# --- state checks (under the lock) ---
CUR="$(git_main symbolic-ref --short -q HEAD || echo "(detached)")"
if [[ "$CUR" != "main" ]]; then
  echo "REFUSED: $MAIN_DIR is on '$CUR', not main" >&2; exit 1
fi
if [[ -n "$(git_main status --porcelain --untracked-files=no)" ]]; then
  echo "REFUSED: $MAIN_DIR has uncommitted changes to tracked files (listed below). Nobody edits main by hand;" >&2
  echo "REFUSED: tell the orchestrator, or restore them with: git -C $MAIN_DIR checkout -- <file>" >&2
  git_main status --short --untracked-files=no >&2
  log_result "-" "-" "refused-dirty-main"
  exit 1
fi

OLD="$(git_main rev-parse HEAD)"
log "merging $BRANCH into main at ${OLD:0:10} (merge and gate run in $WORK_DIR, not in main)"

# --- the integration worktree: merge and gate here, main is only fast-forwarded afterwards ---
if [[ ! -e "$WORK_DIR/.git" ]]; then
  mkdir -p "$(dirname "$WORK_DIR")"
  git_main worktree prune >/dev/null 2>&1 || true
  git_main worktree add --detach "$WORK_DIR" "$OLD" >/dev/null 2>&1 \
    || { echo "REFUSED: cannot create integration worktree $WORK_DIR" >&2; exit 1; }
  # warm the build caches with APFS clones (best effort)
  [[ -d "$MAIN_DIR/target" ]] && cp -Rc "$MAIN_DIR/target" "$WORK_DIR/target" 2>/dev/null || true
  [[ -d "$MAIN_DIR/e2e/node_modules" ]] && cp -Rc "$MAIN_DIR/e2e/node_modules" "$WORK_DIR/e2e/node_modules" 2>/dev/null || true
fi
git_work() { git -C "$WORK_DIR" "$@"; }
git_work merge --abort >/dev/null 2>&1 || true
git_work checkout -q --detach --force "$OLD" \
  && git_work reset -q --hard "$OLD" && git_work clean -fdq \
  || { echo "REFUSED: cannot reset integration worktree $WORK_DIR to $OLD" >&2; exit 1; }

if ! git_work merge --no-ff --no-edit "$BRANCH"; then
  git_work merge --abort >/dev/null 2>&1 || true
  git_work reset -q --hard "$OLD" >/dev/null 2>&1 || true
  echo "CONFLICT: $BRANCH does not merge cleanly into main (merge aborted, main untouched). Merge main into your branch, resolve, and retry." >&2
  log_result "${OLD:0:10}" "${OLD:0:10}" "conflict"
  exit 2
fi
NEW="$(git_work rev-parse HEAD)"

if [[ "$NEW" == "$OLD" ]]; then
  log "nothing new to merge ($BRANCH is already in main); skipping the gate"
else
  log "running the gate in $WORK_DIR: $GATE_CMD"
  GATE_OUT="$(mktemp "${TMPDIR:-/tmp}/dm-gate-out.XXXXXX" 2>/dev/null || echo /dev/null)"
  IN_GATE=1
  # The gate's stdout still reaches our stdout; a copy is kept to extract the stage timings
  # (stderr is untouched). pipefail makes the pipeline fail exactly when the gate fails.
  if ! (cd "$WORK_DIR" && DM_GATE_CONTEXT=integration bash -c "$GATE_CMD") | tee "$GATE_OUT"; then
    IN_GATE=0
    record_gate_times "$GATE_OUT"
    echo "GATE FAILED: main stays at ${OLD:0:10}; $BRANCH was NOT integrated. Fix it on your branch, merge main in, and retry." >&2
    log_result "${OLD:0:10}" "${NEW:0:10}" "gate-failed"
    exit 3
  fi
  IN_GATE=0
  record_gate_times "$GATE_OUT"
  if [[ -n "$(git_work status --porcelain --untracked-files=no)" ]]; then
    git_work status --short --untracked-files=no >&2
    echo "GATE FAILED: the gate modified tracked files (listed above), so the merge is not what was tested. Commit your Cargo.lock (and any generated tracked file) on your branch, merge main in, and retry. main stays at ${OLD:0:10}." >&2
    log_result "${OLD:0:10}" "${NEW:0:10}" "gate-failed"
    exit 3
  fi
fi

# gate passed: advance main by fast-forward only (updates the main working tree too)
if [[ "$(git_main rev-parse HEAD)" != "$OLD" ]] || ! git_main merge --ff-only "$NEW" >/dev/null; then
  echo "REFUSED: main moved or cannot fast-forward to ${NEW:0:10}; nothing was changed. Retry." >&2
  log_result "${OLD:0:10}" "${NEW:0:10}" "ff-failed"
  exit 1
fi

RESULT="merged+pushed"
if ! git_main push origin main; then
  log "push failed; retrying in ${PUSH_DELAY}s"
  sleep "$PUSH_DELAY"
  if ! git_main push origin main; then
    RESULT="merged-PUSH-FAILED"
    echo "WARNING: ******************************************************************" >&2
    echo "WARNING: push of main FAILED twice. The (gated) merge is kept locally in $MAIN_DIR" >&2
    echo "WARNING: (${OLD:0:10}..${NEW:0:10}); the next successful integrate.sh or a manual push publishes it." >&2
    echo "WARNING: ******************************************************************" >&2
  fi
fi

log_result "${OLD:0:10}" "${NEW:0:10}" "$RESULT"
log "done: $BRANCH ${OLD:0:10}..${NEW:0:10} $RESULT"
exit 0
