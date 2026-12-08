#!/bin/sh
# Development server: trunk serve for crates/dm-web on 127.0.0.1:<port> (live reload).
# Usage: scripts/dev.sh [port]     (default 8110)
set -eu
PORT="${1:-8110}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/crates/dm-web"
exec trunk serve --address 127.0.0.1 --port "$PORT"
