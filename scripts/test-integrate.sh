#!/usr/bin/env bash
# Behaviour test for integrate.sh on a throwaway repo with a bare origin (never the real main).
#   bash scripts/test-integrate.sh [scratch-dir]     (default: <Discrete_Math>/spikes/integrate-test-2; deleted afterwards)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
T="${1:-/Users/seraiah/Projects/Discrete_Math/spikes/integrate-test-2}"
rm -rf "$T"; mkdir -p "$T"
trap 'rm -rf "$T"' EXIT
fail=0
check() { if [[ "$2" == "$3" ]]; then echo "ok   $1"; else echo "FAIL $1 (got '$2', want '$3')"; fail=1; fi; }
g() { git -C "$T/main" -c user.email=t@t -c user.name=t "$@"; }
head_of() { git -C "$1" rev-parse "$2"; }
integ() { # branch [extra env as VAR=val ...]; runs in background-friendly way
  local b="$1"; shift
  env DM_INT_MAIN_DIR="$T/main" DM_INT_WORK_DIR="$T/wt" DM_INT_LOCK_DIR="$T/lock" DM_INT_LOG="$T/log" \
    DM_INT_POLL=1 DM_INT_PUSH_RETRY_DELAY=1 "$@" bash "$HERE/integrate.sh" "$b"
}
lockpid() { sed -n 's/^pid=//p' "$T/lock/info" 2>/dev/null; }
mkbranch() { # name file content [gatefile]
  g checkout -q -b "$1" main; echo "$3" > "$T/main/$2"; g add "$2"; g commit -qm "$1"; g checkout -q main
}

git init -q --bare "$T/origin.git"
git init -q -b main "$T/main"
g config commit.gpgsign false
g remote add origin "$T/origin.git"
mkdir -p "$T/main/c/src"
printf '[package]\nname = "c"\nversion = "0.1.0"\nedition = "2021"\n' > "$T/main/c/Cargo.toml"
echo 'fn main(){}' > "$T/main/c/src/main.rs"
echo a > "$T/main/a"
cargo generate-lockfile --manifest-path "$T/main/c/Cargo.toml" -q 2>/dev/null
printf 'target\n' > "$T/main/.gitignore"
g add -A; g commit -qm base; g push -q origin main
BASE="$(head_of "$T/main" HEAD)"
mkbranch lead/x b feature
mkbranch lead/y a other      # conflicts with nothing yet; changed later below
g checkout -q -b lead/conf main; echo conf1 > "$T/main/a"; g add a; g commit -qm c1; g checkout -q main
g checkout -q -b lead/conf2 main; echo conf2 > "$T/main/a"; g add a; g commit -qm c2; g checkout -q main

# 1. failing gate: exit 3, main and origin untouched
integ lead/x DM_INT_GATE_CMD=false >"$T/out" 2>&1; check "failing gate: exit 3" "$?" 3
check "failing gate: main untouched" "$(head_of "$T/main" HEAD)" "$BASE"
check "failing gate: main clean tree" "$([[ -e $T/main/b ]] && echo merged || echo clean)" clean
check "failing gate: origin untouched" "$(head_of "$T/origin.git" main)" "$BASE"
check "failing gate: lock gone" "$([[ -e $T/lock ]] && echo present || echo gone)" gone

# 2. gate that modifies a tracked file (Cargo.lock): exit 3 with a clear message
integ lead/x "DM_INT_GATE_CMD=echo '# x' >> c/Cargo.lock" >"$T/out" 2>&1; check "Cargo.lock dirtied: exit 3" "$?" 3
check "Cargo.lock dirtied: message" "$(grep -c 'Commit your Cargo.lock' "$T/out")" 1
check "Cargo.lock dirtied: main untouched" "$(head_of "$T/main" HEAD)$(g status --porcelain)" "$BASE"

# 3. stale Cargo.lock on a branch: the --locked gate command fails
g checkout -q -b lead/lk main; sed -i '' 's/0.1.0/0.2.0/' "$T/main/c/Cargo.toml"; g commit -qam bump; g checkout -q main
integ lead/lk "DM_INT_GATE_CMD=cargo metadata --locked --format-version 1 --manifest-path c/Cargo.toml >/dev/null" >"$T/out" 2>&1
check "stale Cargo.lock: exit 3" "$?" 3
check "stale Cargo.lock: main untouched" "$(head_of "$T/main" HEAD)" "$BASE"

# 4. conflict: exit 2, main untouched
integ lead/conf DM_INT_GATE_CMD=true >"$T/out" 2>&1; check "first conf branch merges: exit 0" "$?" 0
CONFMAIN="$(head_of "$T/main" HEAD)"
integ lead/conf2 DM_INT_GATE_CMD=true >"$T/out" 2>&1; check "conflict: exit 2" "$?" 2
check "conflict: main untouched" "$(head_of "$T/main" HEAD)" "$CONFMAIN"
check "conflict: main tree clean" "$(g status --porcelain)" ""

# 5. success: ff-only into main, working tree updated, origin pushed, lock gone
integ lead/x "DM_INT_GATE_CMD=echo \"\$DM_GATE_CONTEXT\" > $T/ctx; echo '=== [gate] a. fmt: ok (0m01s)'; echo 'noise'; echo '=== [gate] ALL STAGES PASSED in 0m02s (x)'" >"$T/out" 2>&1; check "success: exit 0" "$?" 0
check "success: gate saw DM_GATE_CONTEXT=integration" "$(cat "$T/ctx" 2>/dev/null)" integration
check "success: gate output still shown" "$(grep -c '^=== .gate. ALL STAGES PASSED' "$T/out")" 1
check "success: gate-times.log has 2 timing lines" "$(wc -l < "$T/gate-times.log" | tr -d ' ')" 2
check "success: gate-times.log prefixed with branch" "$(grep -c ' lead/x === \[gate\] a. fmt: ok (0m01s)' "$T/gate-times.log")" 1
check "success: no killed row" "$(grep -c killed "$T/log")" 0
check "success: main working tree has the merge" "$([[ -e $T/main/b ]] && echo y)" y
check "success: main == origin" "$(head_of "$T/main" HEAD)" "$(head_of "$T/origin.git" main)"
check "success: main tree clean" "$(g status --porcelain)" ""
check "success: lock gone" "$([[ -e $T/lock ]] && echo present || echo gone)" gone
check "success: log line" "$(grep -c 'merged+pushed' "$T/log")" 2
OLD="$(head_of "$T/main" HEAD)"
g checkout -q -b lead/z main; echo z > "$T/main/z"; g add z; g commit -qm z; g checkout -q main

# 6. kill -9 during the gate: main and origin untouched; rerun of the same branch is gated again
echo "touch $T/started; sleep 30" > "$T/gate.sh"
rm -f "$T/started"
integ lead/z "DM_INT_GATE_CMD=bash $T/gate.sh" >"$T/out" 2>&1 &
PID=$!
for _ in $(seq 100); do [[ -e "$T/started" ]] && break; sleep 0.1; done
check "kill -9: gate started" "$([[ -e $T/started ]] && echo y)" y
check "kill -9: main untouched during gate" "$(head_of "$T/main" HEAD)" "$OLD"
pkill -KILL -P "$PID" 2>/dev/null; kill -9 "$PID"; wait "$PID" 2>/dev/null
check "kill -9: main untouched" "$(head_of "$T/main" HEAD)$([[ -e $T/main/z ]] && echo z)" "$OLD"
check "kill -9: origin untouched" "$(head_of "$T/origin.git" main)" "$OLD"
check "kill -9: main tree clean" "$(g status --porcelain)" ""
check "kill -9: stale lock left" "$([[ -e $T/lock ]] && echo present)" present
integ lead/z DM_INT_GATE_CMD=false >"$T/out" 2>&1; check "after kill -9: rerun is GATED (fails -> 3)" "$?" 3
check "after kill -9: origin still untouched" "$(head_of "$T/origin.git" main)" "$OLD"
check "after kill -9: dead lock was broken" "$(grep -c 'is dead' "$T/out")" 1

# 7. TERM during the gate: exit 130, lock gone, main untouched
rm -f "$T/started"
integ lead/z "DM_INT_GATE_CMD=bash $T/gate.sh" >"$T/out" 2>&1 &
PID=$!
for _ in $(seq 100); do [[ -e "$T/started" ]] && break; sleep 0.1; done
kill -TERM "$(lockpid)"; wait "$PID"; check "TERM: exit 130" "$?" 130
pkill -f "$T/gate.sh" 2>/dev/null
check "TERM: killed row logged" "$(grep -c 'lead/z -..- killed' "$T/log")" 1
check "TERM: lock gone" "$([[ -e $T/lock ]] && echo present || echo gone)" gone
check "TERM: main untouched" "$(head_of "$T/main" HEAD)" "$OLD"

# 8. live holder: others wait and exit 4, the lock is NOT broken even if ancient; holder's lock survives
rm -f "$T/started"
integ lead/z "DM_INT_GATE_CMD=bash $T/gate.sh" >"$T/out1" 2>&1 &
HOLD=$!
for _ in $(seq 100); do [[ -e "$T/started" ]] && break; sleep 0.1; done
HOLDPID="$(lockpid)"
sed -i '' 's/^start_epoch=.*/start_epoch=1000/' "$T/lock/info"   # looks ancient (M-1)
integ lead/x DM_INT_GATE_CMD=true DM_INT_LOCK_WAIT=3 >"$T/out" 2>&1; check "live holder: waiter exit 4" "$?" 4
check "live holder: lock still the holder's" "$(lockpid)" "$HOLDPID"
kill -TERM "$HOLDPID"; wait "$HOLD" 2>/dev/null; pkill -f "$T/gate.sh" 2>/dev/null
check "holder released its own lock" "$([[ -e $T/lock ]] && echo present || echo gone)" gone

# 9. release_lock must not delete a successor's lock
mkdir "$T/lock"; printf 'branch=other\npid=999999\nstart_epoch=1\n' > "$T/lock/info"   # dead pid, will be broken
integ lead/z DM_INT_GATE_CMD=true >"$T/out" 2>&1; check "dead-pid lock broken, run succeeds" "$?" 0
check "final: main == origin" "$(head_of "$T/main" HEAD)" "$(head_of "$T/origin.git" main)"

# 10. dirty main is refused loudly and logged
echo dirty >> "$T/main/a"
integ lead/y DM_INT_GATE_CMD=true >"$T/out" 2>&1; check "dirty main: exit 1" "$?" 1
check "dirty main: message names the file" "$(grep -c ' M a' "$T/out")" 1
check "dirty main: logged" "$(grep -c refused-dirty-main "$T/log")" 1

# 11. check.sh lowers its own priority, except in the integration context or with DM_GATE_NICE=0
# (fake renice records its arguments; fake cargo fails so the gate stops at stage a at once)
mkdir -p "$T/fakebin"
printf '#!/bin/sh\necho "$@" >> "%s/renice.log"\n' "$T" > "$T/fakebin/renice"
printf '#!/bin/sh\nexit 1\n' > "$T/fakebin/cargo"
chmod +x "$T/fakebin/renice" "$T/fakebin/cargo"
nice_run() { env PATH="$T/fakebin:$PATH" "$@" bash "$HERE/check.sh" >/dev/null 2>&1; }
rm -f "$T/renice.log"; nice_run DM_GATE_CONTEXT=; check "check.sh: stops at stage a with the fake cargo" "$?" 1
check "check.sh: renice -n 10 by default" "$(sed 's/ [0-9]*$//' "$T/renice.log" 2>/dev/null)" "-n 10 -p"
rm -f "$T/renice.log"; nice_run DM_GATE_NICE=3 DM_GATE_CONTEXT=
check "check.sh: DM_GATE_NICE=3 honoured" "$(sed 's/ [0-9]*$//' "$T/renice.log" 2>/dev/null)" "-n 3 -p"
rm -f "$T/renice.log"; nice_run DM_GATE_CONTEXT=integration
check "check.sh: no renice in the integration context" "$([[ -e $T/renice.log ]] && echo renice || echo none)" none
rm -f "$T/renice.log"; nice_run DM_GATE_NICE=0 DM_GATE_CONTEXT=
check "check.sh: no renice with DM_GATE_NICE=0" "$([[ -e $T/renice.log ]] && echo renice || echo none)" none
exit $fail
