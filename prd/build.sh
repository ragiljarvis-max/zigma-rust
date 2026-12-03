#!/usr/bin/env bash
# build.sh — salin aset tema + generate HTML PRD + validasi.
# Pemakaian: ./prd/build.sh [versi] [check]
set -euo pipefail

V="${1:-v0.1.0}"
MODE="${2:-}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIR="$ROOT/prd/$V"
ASSETS="$DIR/assets"
GEN="$ROOT/prd/tools/prdgen"

if [ ! -d "$DIR" ]; then
  echo "folder versi tidak ada: $DIR" >&2
  exit 1
fi

rm -rf "$ASSETS"
mkdir -p "$ASSETS"
cp "$ROOT/web/css/themes.css" "$ASSETS"/
cp "$GEN"/assets/prd-tokens.css "$GEN"/assets/base.css "$GEN"/assets/prd.js "$ASSETS"/

ARG=""
[ "$MODE" = "check" ] && ARG="-check"

echo "==> prdgen $V"
(cd "$GEN" && go run . -root "$ROOT" -version "$V" $ARG)