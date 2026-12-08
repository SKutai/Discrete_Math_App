#!/usr/bin/env bash
# Kill-safety test for integrate.sh, on a scratch repo (never the real main). ~10 s. Run by hand:
#   bash scripts/test-integrate.sh
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
T="$(mktemp -d "${TMPDIR:-/tmp}/dm-int-test.XXXXXX")"
trap 'rm -rf "$T"' EXIT
g() { git -C "$T/main" -c user.email=t@t -c user.name=t "$@"; }
fail=0
check() { if [[ "$2" == "$3" ]]; then echo "ok   $1"; else echo "FAIL $1 (got '$2', want '$3')"; fail=1; fi; }

git init -q --bare "$T/origin.git"
git init -q -b main "$T/main"
g remote add origin "$T/origin.git"
echo a > "$T/main/a"; g add a; g commit -qm base
g checkout -q -b lead/x; echo b > "$T/main/b"; g add b; g commit -qm feature; g checkout -q main
OLD="$(g rev-parse HEAD)"

# (INT is not tested: background jobs of a script ignore it; the trap list covers INT TERM HUP)
for SIG in TERM HUP; do
  rm -f "$T/started"
  cat > "$T/gate.sh" <<G
touch "$T/started"; sleep 4
G
  DM_INT_MAIN_DIR="$T/main" DM_INT_LOCK_DIR="$T/lock" DM_INT_LOG="$T/log" \
    DM_INT_GATE_CMD="bash $T/gate.sh" bash "$HERE/integrate.sh" lead/x >"$T/out" 2>&1 &
  PID=$!
  for _ in $(seq 100); do [[ -e "$T/started" ]] && break; sleep 0.1; done
  check "$SIG: gate started" "$([[ -e $T/started ]] && echo y)" y
  check "$SIG: merge present during gate" "$([[ -e $T/main/b ]] && echo y)" y
  kill -"$SIG" "$PID"
  wait "$PID"; RC=$?
  check "$SIG: exit code" "$RC" 130
  check "$SIG: main back at old sha" "$(g rev-parse HEAD)" "$OLD"
  check "$SIG: work tree clean" "$(g status --porcelain)" ""
  check "$SIG: lock dir gone" "$([[ -e $T/lock ]] && echo present || echo gone)" gone
done

# normal success still exits 0 and keeps the merge
DM_INT_MAIN_DIR="$T/main" DM_INT_LOCK_DIR="$T/lock" DM_INT_LOG="$T/log" DM_INT_GATE_CMD="true" \
  bash "$HERE/integrate.sh" lead/x >"$T/out" 2>&1
check "success: exit 0" "$?" 0
check "success: merge kept" "$([[ -e $T/main/b ]] && echo y)" y
check "success: lock gone" "$([[ -e $T/lock ]] && echo present || echo gone)" gone
exit $fail
