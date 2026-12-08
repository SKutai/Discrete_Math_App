#!/bin/bash
# Desktop smoke + persistence check on the real .app (opens a window for a
# few seconds, twice; not part of check.sh). Usage: scripts/desktop-smoke.sh
# Builds the .app first unless DM_APP points at one (or SKIP_BUILD=1 and it exists).
#   run 1: adds a progress key, run 2 (new process, same DM_DATA_DIR) must find it.
# All data goes to target/desktop-smoke-data/ inside the checkout.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
APP="${DM_APP:-$ROOT/target/bundle/Discrete Math Lab.app}"
if [ -z "${DM_APP:-}" ] && { [ "${SKIP_BUILD:-0}" != 1 ] || [ ! -d "$APP" ]; }; then
  bash "$ROOT/scripts/build-app.sh" >/dev/null
fi
BIN="$APP/Contents/MacOS/dm-desktop"
export DM_DATA_DIR="$ROOT/target/desktop-smoke-data"
rm -rf "$DM_DATA_DIR"
KEY="puzzle:1.3/desktop-smoke"

echo "run 1: write progress"
out1="$(DM_SMOKE=1 DM_SMOKE_SET_PROGRESS="$KEY" "$BIN")"
echo "$out1"
case "$out1" in SMOKE_OK*) ;; *) echo "FAIL: run 1" >&2; exit 1;; esac
[ -s "$DM_DATA_DIR/progress.json" ] || { echo "FAIL: no progress.json written" >&2; exit 1; }
grep -q "desktop-smoke" "$DM_DATA_DIR/progress.json" || { echo "FAIL: progress.json lacks the key" >&2; exit 1; }

echo "run 2: read progress back (new process)"
out2="$(DM_SMOKE=1 DM_SMOKE_EXPECT_PROGRESS="$KEY" "$BIN")"
echo "$out2"
case "$out2" in SMOKE_OK*) ;; *) echo "FAIL: run 2" >&2; exit 1;; esac
# every area must show all its sections in the sidebar. The expected count comes from the
# catalog: section lesson routes are "#/s/<id>" (digits and dots, e.g. 1.3 or 4.1.1) with no further segment
# (the developer kit gallery "#/s/kit" is not numeric, so it is not counted).
ROUTES="$(cargo run -q --locked -p dm-catalog --manifest-path "$ROOT/Cargo.toml" -- routes)" || { echo "FAIL: dm-catalog routes failed" >&2; exit 1; }
EXPECT="$(printf '%s\n' "$ROUTES" | grep -Ec '^#/s/[0-9][0-9.]*$' || true)"
GOT="$(printf '%s' "$out2" | sed -n 's/.*"sections":\([0-9][0-9]*\).*/\1/p' | head -n 1)"
if [ -z "$EXPECT" ] || [ "$EXPECT" = 0 ] || [ "$GOT" != "$EXPECT" ]; then
  echo "FAIL: sidebar sections: smoke reports '${GOT:-none}', catalog expects '${EXPECT:-none}'" >&2; exit 1
fi

echo "run 3: expecting a key that was never written must fail"
if DM_SMOKE=1 DM_SMOKE_EXPECT_PROGRESS="never-written" "$BIN" >/dev/null; then
  echo "FAIL: negative control passed" >&2; exit 1
fi
rm -rf "$DM_DATA_DIR"
echo "desktop-smoke: ok"
