#!/usr/bin/env bash
# build.sh — build dua artefak rilis zigma-rust (port Rust dari ZIGMA-go):
#   1) Linux  amd64 : glibc floor <= 2.31 (Ubuntu 20.04) via zig cc wrapper zcc231
#   2) Windows amd64: portable .exe GUI (tanpa jendela console) via gcc mingw
#      (toolchain diekstrak ke ~/tools/root, tanpa sudo; subsystem=windows)
#
# Butuh:
#   - ~/tools/bin/zcc231        (zig cc -target x86_64-linux-gnu.2.31) — Linux
#   - ~/tools/root/usr/bin/...  (binutils + CRT mingw-w64) — Windows
#   - rustup target x86_64-unknown-linux-gnu + x86_64-pc-windows-gnu
# Offline: bila direktori vendor/ tersedia, build dipaksa CARGO_NET_OFFLINE=true.
#
# Pemakaian:
#   bash build.sh            # build kedua target
#   SKIP_WINDOWS=1 bash build.sh   # Linux saja
#   MAXGLIBC=2.31 bash build.sh    # override lantai glibc (default 2.31)
#   bash build.sh test       # cargo test (wrapper sama dengan build Linux)
set -euo pipefail
cd "$(dirname "$0")"

VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')"
OUT="bin/V${VERSION}"
ZIGCC="${ZIGCC:-$HOME/tools/bin/zcc231}"
MAXGLIBC="${MAXGLIBC:-2.31}"
STAMP="${ZIGMA_BUILD_STAMP:-$(date +%Y-%m-%d.%H:%M:%S)}"

[ -x "$ZIGCC" ] || { echo "FATAL: zcc231 tidak ada di $ZIGCC (set ZIGCC=...)" >&2; exit 1; }

# Offline bila vendor/ tersedia.
if [ -d vendor ]; then
  export CARGO_NET_OFFLINE=true
  echo "==> mode offline (vendor/ ditemukan)"
else
  echo "==> mode online (vendor/ tidak ada; cargo boleh pakai cache registry)"
fi

# Target `test`: host ini tak punya binutils `ar` (dipakai build-script crate
# seperti libc/proc-macro2/quote), jadi uji lewat wrapper yang sama dengan build
# Linux (`zig ar` + zcc231). `cargo test` polos akan gagal "failed to find tool ar".
if [ "${1:-}" = "test" ]; then
  # Sama seperti build Linux: CC = zcc231-rs (buang --target triple Rust yang
  # tak dikenal zig cc), linker = zcc231, `ar` = zig ar (host tak punya binutils).
  PATH="$(pwd)/.cargo/linux-shim:$HOME/tools/bin:$PATH" \
  CC="$(pwd)/.cargo/zcc231-rs" \
  CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$HOME/tools/bin/zcc231" \
    cargo test --quiet
  exit $?
fi

mkdir -p "$OUT"

# ---------------------------------------------------------------- Linux amd64
LINUX_BIN="$OUT/zigma-rust_V${VERSION}_linux-amd64"
echo "==> [linux] cargo build --release (zig cc -> glibc <= $MAXGLIBC)"
CC="$(pwd)/.cargo/zcc231-rs" \
ZIGMA_BUILD_STAMP="$STAMP" \
PATH="$(pwd)/.cargo/linux-shim:$PATH" \
CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$ZIGCC" \
  cargo build --release --target x86_64-unknown-linux-gnu
cp -f "target/x86_64-unknown-linux-gnu/release/zigma-rust" "$LINUX_BIN"
chmod 755 "$LINUX_BIN"

echo "==> [linux] gate glibc <= $MAXGLIBC"
python3 tools/glibc_floor.py --max "$MAXGLIBC" "$LINUX_BIN"

# ------------------------------------------------- Linux double-click bundel
# Binary mentah tak selalu jalan saat double-click di Nautilus/GNOME. Bundel
# tar.gz berisi binary + launcher + .desktop supaya ekstrak → double-click.
LAUNCHER_SRC="packaging/linux/zigma-rust-launcher.sh"
DESKTOP_SRC="packaging/linux/zigma-rust.desktop"
LAUNCHER_BIN="$OUT/zigma-rust-launcher.sh"
DESKTOP_BIN="$OUT/zigma-rust.desktop"
BUNDLE="$OUT/zigma-rust_V${VERSION}_linux-amd64.tar.gz"
cp -f "$LAUNCHER_SRC" "$LAUNCHER_BIN"
cp -f "$DESKTOP_SRC" "$DESKTOP_BIN"
chmod 755 "$LAUNCHER_BIN"
( cd "$OUT" && tar -czf "zigma-rust_V${VERSION}_linux-amd64.tar.gz" \
    "zigma-rust_V${VERSION}_linux-amd64" zigma-rust-launcher.sh zigma-rust.desktop )
echo "OK: bundel double-click $BUNDLE"

# ------------------------------------------------------------- Windows amd64
EXE=""
if [ "${SKIP_WINDOWS:-0}" != "1" ]; then
  EXE="$OUT/zigma-rust_V${VERSION}_portable.exe"
  echo "==> [windows] cargo build --release --target x86_64-pc-windows-gnu (mingw gcc, subsystem GUI)"
  # Windows-gnu butuh CRT + binutils + gcc mingw. Tidak ada paket distro terpasang,
  # jadi build.sh pakai toolchain yang diekstrak ke ~/tools/root (lihat README:
  # mingw-w64-x86-64-dev, binutils-mingw-w64-x86-64, gcc-mingw-w64-x86-64-posix
  # dari archive.ubuntu.com; diekstrak `dpkg-deb -x`, tanpa sudo).
  # Linker driver = gcc mingw asli (wrapper .cargo/x86_64-w64-mingw32-gcc ->
  # gcc-13-posix) karena rustc memakai flag GNU (`-l:libpthread.a`, `-lmsvcrt`)
  # yang hanya dipahami ld.bfd, bukan lld milik zig cc. dlltool asli mingw dari
  # PATH dipakai rustc untuk import lib raw-dylib (windows-sys).
  MINGW_BIN="$HOME/tools/root/usr/bin"
  if [ ! -x "$MINGW_BIN/x86_64-w64-mingw32-dlltool" ]; then
    echo "FATAL: toolchain mingw tidak ada di $MINGW_BIN (lihat komentar di build.sh)" >&2
    exit 1
  fi
  # cc-rs memakai gcc-13-posix (cross) dari ~/tools/root: butuh lib host
  # libisl/libgmp/libmpfr/libmpc (LD_LIBRARY_PATH) dan CC target ber-prefix
  # x86_64-w64-mingw32- agar cc-rs menambah -I/-L include+lib mingw sendiri
  # (stdarg.h dsb.); CC_COMPILER=gcc melewatkan deteksi keluarga compiler.
  # Header C umum mingw (paket mingw-w64-common, tak ada di repo noble) diekstrak
  # ke ~/tools/root/usr/share/mingw-w64/include — target symlink header
  # mingw-w64-x86-64-dev — sehingga gcc menemukannya via jalur include default.
  if ! env \
      PATH="$(pwd)/.cargo/win-shim:$MINGW_BIN:$HOME/tools/bin:$(pwd)/.cargo:$PATH" \
      LD_LIBRARY_PATH="$HOME/tools/root/usr/lib/x86_64-linux-gnu" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$(pwd)/.cargo/x86_64-w64-mingw32-gcc" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_CC="$(pwd)/.cargo/x86_64-w64-mingw32-gcc" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_CC_COMPILER=gcc \
      ZIGMA_BUILD_STAMP="$STAMP" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-args=-Wl,--subsystem,windows" \
      cargo build --release --target x86_64-pc-windows-gnu; then
    echo "PERINGATAN: gcc mingw -> windows-gnu gagal; coba alternatif rust-lld" >&2
    env \
      PATH="$(pwd)/.cargo/win-shim:$MINGW_BIN:$HOME/tools/bin:$(pwd)/.cargo:$PATH" \
      LD_LIBRARY_PATH="$HOME/tools/root/usr/lib/x86_64-linux-gnu" \
      ZIGMA_BUILD_STAMP="$STAMP" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="rust-lld" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C linker-flavor=ld.lld -C link-args=-Wl,--subsystem,windows" \
      cargo build --release --target x86_64-pc-windows-gnu
  fi
  cp -f "target/x86_64-pc-windows-gnu/release/zigma-rust.exe" "$EXE"
  chmod 755 "$EXE"
  # Gate: exe wajib subsystem GUI (2), bukan console (3) — tanpa jendela cmd.
  python3 - "$EXE" <<'PY'
import struct, sys
d = open(sys.argv[1], "rb").read()
pe = struct.unpack_from("<I", d, 0x3C)[0]
assert d[pe:pe+4] == b"PE\x00\x00", "bukan PE"
subsys = struct.unpack_from("<H", d, pe + 24 + 68)[0]
print(f"  {sys.argv[1]}: subsystem={subsys} (2=GUI, 3=console)")
if subsys != 2:
    print("GAGAL: exe bukan subsystem GUI" , file=sys.stderr)
    sys.exit(1)
print("OK: exe subsystem GUI")
PY
fi

# ------------------------------------------------------------------ checksum
echo "==> sha256sums.txt"
(
  cd "$OUT"
  if [ -n "$EXE" ]; then
    sha256sum "zigma-rust_V${VERSION}_linux-amd64" "zigma-rust_V${VERSION}_portable.exe" > sha256sums.txt
  else
    sha256sum "zigma-rust_V${VERSION}_linux-amd64" > sha256sums.txt
  fi
)

echo
echo "==> hasil: $OUT/"
ls -lh "$OUT"
echo "==> versi binary linux:"
"$LINUX_BIN" -version
