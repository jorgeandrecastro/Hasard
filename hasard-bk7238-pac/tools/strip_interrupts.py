#!/usr/bin/env python3
"""Write a copy of the SVD without <interrupt> elements, for svd2rust.

The committed SVD keeps the BK7238 IRQ/FIQ lines (documentation and the
cross-check against src/memory_map.rs by tools/check_interrupts.py).
Code generation, however, would render them through a different core
profile's interrupt machinery (trait + vector-table symbol that do not
exist on this chip), so generate.sh feeds svd2rust this stripped copy.
A future runtime/HAL port will wire its own vectors from the IRQ/FIQ
constants in src/memory_map.rs.
"""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    src = ROOT / "svd/bk7238-sdk.svd"
    dst = ROOT / "target/gen/bk7238-noirq.svd"
    tree = ET.parse(src)
    root = tree.getroot()
    removed = 0
    for per in root.iter("peripheral"):
        for ie in per.findall("interrupt"):
            per.remove(ie)
            removed += 1
    dst.parent.mkdir(parents=True, exist_ok=True)
    tree.write(dst, encoding="utf-8", xml_declaration=True)
    print(f"wrote {dst.relative_to(ROOT)} ({removed} interrupt elements stripped)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
