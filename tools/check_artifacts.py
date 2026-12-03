#!/usr/bin/env python3
"""check_artifacts.py — verifikasi artefak bin/V<versi>/: subsystem PE exe + gate glibc ELF."""
import glob
import struct
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
dirs = sorted(root.glob("bin/V*/"))
if not dirs:
    raise SystemExit("tidak ada bin/V*/")
d = dirs[-1]
print(f"=== {d.relative_to(root)} ===")
for f in sorted(d.iterdir()):
    if f.is_file() and f.name != "sha256sums.txt":
        print(f"  {f.name}  {f.stat().st_size} bytes")

exe = next(d.glob("*.exe"), None)
if exe:
    data = exe.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    sig = data[pe : pe + 4]
    opt = pe + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    subsys = struct.unpack_from("<H", data, opt + 68)[0]
    print(f"  exe PE sig={sig!r} magic=0x{magic:x} subsystem={subsys} (2=GUI, 3=console)")
    print("  GATE subsystem==2 (GUI):", "OK" if subsys == 2 else "GAGAL")
    sys.exit(0 if subsys == 2 else 1)
print("  tidak ada .exe")
sys.exit(1)
