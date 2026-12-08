#!/usr/bin/env bash
# The only way main changes tonight:  scripts/integrate.sh lead/<role>
#
# Merges the branch into main in the MAIN checkout (found via git's common dir, whichever copy of
# this script runs), runs the gate there, and pushes. Exit codes:
#   0 merged (and pushed, or pushed-failed with a loud WARNING)   1 refused (bad state / bad usage)
#   2 merge conflict (merge aborted)   3 gate failed (main reset to where it was)   4 lock timeout
#
# Test overrides (env): DM_INT_MAIN_DIR, DM_INT_LOCK_DIR, DM_INT_LOG, DM_INT_GATE_CMD,
#   DM_INT_LOCK_WAIT (seconds, default 480), DM_INT_POLL (seconds, default 10),
#   DM_INT_STALE_AGE (seconds, default 1800), DM_INT_PUSH_RETRY_DELAY (seconds, default 10)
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
GATE_CMD="${DM_INT_GATE_CMD:-$MAIN_DIR/scripts/check.sh}"
LOCK_WAIT="${DM_INT_LOCK_WAIT:-480}"
POLL="${DM_INT_POLL:-10}"
STALE_AGE="${DM_INT_STALE_AGE:-1800}"
PUSH_DELAY="${DM_INT_PUSH_RETRY_DELAY:-10}"

git_main() { git -C "$MAIN_DIR" "$@"; }
log() { echo "[integrate] $*"; }
log_result() { # <old> <new> <result>
  mkdir -p "$(dirname "$LOG_FILE")"
  echo "$(date '+%F %T') $BRANCH $1..$2 $3" >> "$LOG_FILE" || true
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
# shellcheck disable=SC2329  # invoked via trap
release_lock() {
  # Kill safety: an interrupted run (INT/TERM/HUP all end in `exit`, which fires this EXIT trap)
  # must not leave a half-merged or ungated merge on main. Undo it BEFORE releasing the lock.
  if [[ "${MERGE_PENDING:-0}" == 1 ]]; then
    git_main merge --abort >/dev/null 2>&1 || true
    git_main reset --hard "$MERGE_OLD" >/dev/null 2>&1 || true
    MERGE_PENDING=0
  fi
  if [[ "$HAVE_LOCK" == 1 ]]; then
    rm -rf "$LOCK_DIR"
    HAVE_LOCK=0
  fi
}
MERGE_PENDING=0
MERGE_OLD=""
trap release_lock EXIT
trap 'exit 130' INT TERM HUP

lock_is_stale() {
  local pid start now
  pid="$(sed -n 's/^pid=//p' "$LOCK_DIR/info" 2>/dev/null | head -1 || true)"
  start="$(sed -n 's/^start_epoch=//p' "$LOCK_DIR/info" 2>/dev/null | head -1 || true)"
  now="$(date +%s)"
  if [[ -z "$start" ]]; then
    # info not written (yet?): fall back to the directory's age, with a short grace period
    start="$(stat -f %m "$LOCK_DIR" 2>/dev/null || stat -c %Y "$LOCK_DIR" 2>/dev/null || echo "$now")"
    (( now - start > 60 )) && return 0
    return 1
  fi
  if [[ -n "$pid" ]] && ! kill -0 "$pid" 2>/dev/null; then
    log "lock holder pid $pid is dead"; return 0
  fi
  if (( now - start > STALE_AGE )); then
    log "lock is older than ${STALE_AGE}s"; return 0
  fi
  return 1
}

acquire_lock() {
  mkdir -p "$(dirname "$LOCK_DIR")"
  local waited=0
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
    if lock_is_stale; then
      log "breaking stale lock ($(tr '\n' ' ' < "$LOCK_DIR/info" 2>/dev/null || true))"
      local graveyard="$LOCK_DIR.stale.$$"
      mv "$LOCK_DIR" "$graveyard" 2>/dev/null && rm -rf "$graveyard"
      continue
    fi
    if (( waited >= LOCK_WAIT )); then
      echo "TIMEOUT: could not get $LOCK_DIR within ${LOCK_WAIT}s (held by: $(tr '\n' ' ' < "$LOCK_DIR/info" 2>/dev/null || true))" >&2
      log_result "-" "-" "lock-timeout"
      exit 4
    fi
    log "waiting for lock (held by: $(sed -n 's/^branch=//p' "$LOCK_DIR/info" 2>/dev/null | head -1)), ${waited}s of ${LOCK_WAIT}s"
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
  echo "REFUSED: $MAIN_DIR has uncommitted changes:" >&2
  git_main status --short --untracked-files=no >&2
  exit 1
fi

OLD="$(git_main rev-parse HEAD)"
log "merging $BRANCH into main at ${OLD:0:10} in $MAIN_DIR"

MERGE_OLD="$OLD"
MERGE_PENDING=1  # from here until the gate passes, an EXIT/signal undoes the merge
if ! git_main merge --no-ff --no-edit "$BRANCH"; then
  MERGE_PENDING=0
  git_main merge --abort >/dev/null 2>&1 || true
  echo "CONFLICT: $BRANCH does not merge cleanly into main (merge aborted, main untouched). Merge main into your branch, resolve, and retry." >&2
  log_result "${OLD:0:10}" "${OLD:0:10}" "conflict"
  exit 2
fi
NEW="$(git_main rev-parse HEAD)"

if [[ "$NEW" == "$OLD" ]]; then
  log "nothing new to merge ($BRANCH is already in main); skipping the gate"
else
  log "running the gate: $GATE_CMD"
  if ! (cd "$MAIN_DIR" && bash -c "$GATE_CMD"); then
    git_main reset --hard "$OLD" >/dev/null
    MERGE_PENDING=0
    echo "GATE FAILED: main reset to ${OLD:0:10}; $BRANCH was NOT integrated. Fix it on your branch, merge main in, and retry." >&2
    log_result "${OLD:0:10}" "${NEW:0:10}" "gate-failed"
    exit 3
  fi
fi

MERGE_PENDING=0  # gate passed (or nothing to merge): the merge stays
RESULT="merged+pushed"
if ! git_main push origin main; then
  log "push failed; retrying in ${PUSH_DELAY}s"
  sleep "$PUSH_DELAY"
  if ! git_main push origin main; then
    RESULT="merged-PUSH-FAILED"
    echo "WARNING: ******************************************************************" >&2
    echo "WARNING: push of main FAILED twice. The merge is kept locally in $MAIN_DIR" >&2
    echo "WARNING: (${OLD:0:10}..${NEW:0:10}); the next successful integrate.sh or a manual push publishes it." >&2
    echo "WARNING: ******************************************************************" >&2
  fi
fi

log_result "${OLD:0:10}" "${NEW:0:10}" "$RESULT"
log "done: $BRANCH ${OLD:0:10}..${NEW:0:10} $RESULT"
exit 0
