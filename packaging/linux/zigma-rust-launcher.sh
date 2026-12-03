#!/usr/bin/env bash
# zigma-rust-launcher.sh — double-click launcher untuk Linux.
# Jalankan binary zigma-rust di latar belakang lalu buka jendela --app.
# Letakkan file ini SEJAJAR dengan binary zigma-rust_V*_linux-amd64.
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

BIN="$(ls -1 "$DIR"/zigma-rust_V*_linux-amd64 2>/dev/null | head -1 || true)"
if [ -z "$BIN" ]; then
  # fallback: binary tanpa suffix versi
  BIN="$DIR/zigma-rust"
fi
if [ ! -x "$BIN" ] && [ -f "$BIN" ]; then chmod +x "$BIN"; fi
if [ ! -x "$BIN" ]; then
  # tanpa terminal (double-click) → pakai zenity/kdialog bila ada
  MSG="Binary zigma-rust tidak ditemukan di:\n$DIR"
  if command -v zenity >/dev/null 2>&1; then zenity --error --text="$MSG"; 
  elif command -v kdialog >/dev/null 2>&1; then kdialog --error "$MSG"; fi
  exit 1
fi

chmod +x "$BIN" 2>/dev/null || true
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/zigma-rust"
mkdir -p "$DATA"

# Jalankan detached supaya tidak menyandarkan jendela terminal.
nohup "$BIN" -data "$DATA" >>"$DATA/zigma-rust.log" 2>&1 &
disown 2>/dev/null || true
exit 0
