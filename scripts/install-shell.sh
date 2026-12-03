#!/bin/sh
# Pasang fungsi `zigma` ke zsh/bash (idempoten). Fish hanya bila ada.
set -eu

REPO=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TARGET="$REPO/scripts/zigma"
[ -f "$TARGET" ] || { echo "scripts/zigma tidak ditemukan" >&2; exit 1; }
chmod +x "$TARGET" 2>/dev/null || true

BEGIN="# >>> zigma >>>"
END="# <<< zigma <<<"
BLOCK="$BEGIN
zigma() { '$TARGET' \"\$@\"; }
$END"

install_rc() {
  rc="$1"
  [ -e "$rc" ] || return 0
  if grep -qF "$BEGIN" "$rc" 2>/dev/null; then
    # ganti blok lama
    awk -v b="$BEGIN" -v e="$END" -v blk="$BLOCK" '
      $0==b {print blk; skip=1; next}
      $0==e {skip=0; next}
      skip!=1 {print}
    ' "$rc" > "$rc.tmp" && mv "$rc.tmp" "$rc"
    echo "  ↻ diperbarui: $rc"
  else
    printf '\n%s\n' "$BLOCK" >> "$rc"
    echo "  ✓ ditambahkan: $rc"
  fi
}

echo "Repo: $REPO"
echo "Memasang fungsi zigma():"
for rc in "$HOME/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile"; do
  install_rc "$rc"
done

# Fish: siapkan file; pasang hanya jika fish benar-benar ada.
FISH_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/fish"
mkdir -p "$REPO/scripts/fish" 2>/dev/null
if [ -d "$FISH_DIR" ] && command -v fish >/dev/null 2>&1; then
  mkdir -p "$FISH_DIR/functions"
  sed "s|__ZIGMA_TARGET__|$TARGET|" "$REPO/scripts/fish/zigma.fish" > "$FISH_DIR/functions/zigma.fish"
  echo "  ✓ fish: $FISH_DIR/functions/zigma.fish"
else
  echo "  · fish tidak terpasang — disiapkan di scripts/fish/zigma.fish (tidak dipasang)"
fi

echo
echo "Selesai. Aktifkan sekarang:"
echo "  zsh : source ~/.zshrc   (atau: exec zsh)"
echo "  bash: source ~/.bashrc  (atau: exec bash)"
echo "Lalu: zigma"
