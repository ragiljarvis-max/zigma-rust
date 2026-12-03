#!/usr/bin/env python3
"""glibc_floor.py — ukur lantai glibc sebuah ELF dari Verneed/Vernaux.

Hanya mem-parse bagian .gnu.version_r (SHT_GNU_verneed) + .dynstr, sesuai
peringatan skill glibc-floor-packaging: jangan grep string "GLIBC_" (itu
menangkap simbol yang didefinisikan, bukan yang direferensikan).

Pemakaian:
    python3 tools/glibc_floor.py target/release/terrazzo
    python3 tools/glibc_floor.py --max 2.31 FILE...     # exit 1 bila melebihi
"""
import struct
import sys

SHT_GNU_verneed = 0x6FFFFFFE
SHT_DYNSYM = 0x0B
SHT_DYNSTR = 0x03
VER_FLG_BASE = 0x1


def _cstr(buf, off):
    end = buf.find(b"\0", off)
    return buf[off:end].decode("utf-8", "replace")


def parse_elf(path):
    with open(path, "rb") as fh:
        data = fh.read()
    if data[:4] != b"\x7fELF":
        raise SystemExit(f"{path}: bukan ELF")
    if data[4] != 2 or data[5] != 1:
        raise SystemExit(f"{path}: hanya ELF64 little-endian yang didukung")
    e_shoff = struct.unpack_from("<Q", data, 0x28)[0]
    e_shentsize = struct.unpack_from("<H", data, 0x3A)[0]
    e_shnum = struct.unpack_from("<H", data, 0x3C)[0]
    secs = []
    for i in range(e_shnum):
        off = e_shoff + i * e_shentsize
        sh_name, sh_type, _flags, _addr, sh_offset, sh_size, sh_link = struct.unpack_from(
            "<IIQQQQI", data, off
        )
        secs.append(
            dict(name=sh_name, type=sh_type, off=sh_offset, size=sh_size, link=sh_link)
        )

    dynstr = None
    for s in secs:
        if s["type"] == SHT_DYNSTR:
            dynstr = data[s["off"]: s["off"] + s["size"]]
            break

    needed = []
    for s in secs:
        if s["type"] == SHT_GNU_verneed and dynstr is not None:
            base = s["off"]
            pos = base
            for _ in range(64):  # pengaman
                if pos + 16 > base + s["size"]:
                    break
                _vn_version, vn_cnt, vn_file, vn_aux, vn_next = struct.unpack_from(
                    "<HHIII", data, pos
                )
                library = _cstr(dynstr, vn_file) if vn_file < len(dynstr) else "?"
                apos = pos + vn_aux
                for _a in range(vn_cnt):
                    _hash, _flags, _other, vna_name, vna_next = struct.unpack_from(
                        "<IHHII", data, apos
                    )
                    name = _cstr(dynstr, vna_name) if vna_name < len(dynstr) else "?"
                    if name.startswith("GLIBC_") and not (_flags & VER_FLG_BASE):
                        try:
                            needed.append((library, name.split("_", 1)[1]))
                        except IndexError:
                            pass
                    if not vna_next:
                        break
                    apos += vna_next
                if not vn_next:
                    break
                pos += vn_next
    return needed, data


def main(argv):
    check_max = None
    files = []
    args = argv[1:]
    i = 0
    while i < len(args):
        if args[i] == "--max":
            check_max = args[i + 1]
            i += 2
            continue
        files.append(args[i])
        i += 1
    if not files:
        print(__doc__)
        return 2
    worst = 0
    for path in files:
        needed, data = parse_elf(path)
        libs = sorted({lib for lib, _ in needed})
        vers = sorted({v for _, v in needed}, key=lambda s: tuple(int(x) for x in s.split(".")))
        top = vers[-1] if vers else "0"
        print(f"{path}")
        print(f"  needed: {', '.join(libs) if libs else '(statis / tanpa versi)'}")
        print(f"  versi glibc tertinggi: {top}")
        if vers:
            print(f"  semua: {', '.join(vers)}")
    if check_max:
        worst_t = tuple(int(x) for x in check_max.split("."))
        for path in files:
            needed, _ = parse_elf(path)
            for _, v in needed:
                if tuple(int(x) for x in v.split(".")) > worst_t:
                    print(f"GAGAL: {path} butuh GLIBC_{v} > {check_max}")
                    return 1
        print(f"OK: semua <= {check_max}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
