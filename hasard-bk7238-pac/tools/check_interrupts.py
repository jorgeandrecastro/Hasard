#!/usr/bin/env python3
"""Check the interrupt table for consistency.

There is no Rust runtime for this core in this PAC (no generated
external-interrupt enum, no device.x): the BK7238 IRQ/FIQ lines live in
the SVD (per-peripheral <interrupt> elements) and as IRQ_*/FIQ_*
constants in src/memory_map.rs, transcribed from intc_pub.h. This check
keeps the two transcriptions in sync.
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def svd_irqs():
    root = ET.parse(ROOT / "svd/bk7238-sdk.svd").getroot()
    out = {}
    for ie in root.iter("interrupt"):
        name, value = ie.findtext("name"), int(ie.findtext("value"))
        if name in out and out[name] != value:
            raise SystemExit(f"SVD: interrupt {name} with two values {out[name]} and {value}")
        out[name] = value
    return out


def const_irqs():
    text = (ROOT / "src/memory_map.rs").read_text()
    out = {}
    for m in re.finditer(r"pub const (?:IRQ|FIQ)_(\w+): usize = (\d+);", text):
        out[m.group(1)] = int(m.group(2))
    return out


def main():
    svd, consts = svd_irqs(), const_irqs()
    errors = []
    if not svd:
        errors.append("no interrupts in the SVD")
    if svd != consts:
        only_svd = sorted(set(svd) - set(consts))
        only_consts = sorted(set(consts) - set(svd))
        wrong = sorted(n for n in set(svd) & set(consts) if svd[n] != consts[n])
        errors.append(f"SVD != memory_map constants (missing: {only_svd}, extra: {only_consts}, values: {wrong})")
    if errors:
        for e in errors:
            print(e)
        return 1
    print(f"OK: {len(svd)} consistent interrupts (SVD, memory_map.rs)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
