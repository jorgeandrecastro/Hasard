#!/usr/bin/env python3
"""Check the interrupt table and the generated code for consistency.

- the SVD exposes a set of (name, value) ECLIC interrupts;
- src/interrupt.rs exposes the same variants in `ExternalInterrupt`;
- device.x provides a `PROVIDE(NAME = DefaultHandler)` symbol for each.
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def svd_irqs():
    root = ET.parse(ROOT / "svd/gd32vw553-sdk.svd").getroot()
    out = {}
    for ie in root.iter("interrupt"):
        name, value = ie.findtext("name"), int(ie.findtext("value"))
        if name in out and out[name] != value:
            raise SystemExit(f"SVD: interrupt {name} with two values {out[name]} and {value}")
        out[name] = value
    return out


def enum_irqs():
    text = (ROOT / "src/interrupt.rs").read_text()
    m = re.search(r"pub enum ExternalInterrupt \{(.*?)\n\}", text, re.S)
    if not m:
        raise SystemExit("src/interrupt.rs: ExternalInterrupt enum missing")
    return {name: int(val) for name, val in re.findall(r"^\s*(\w+) = (\d+),", m.group(1), re.M)}


def device_irqs():
    text = (ROOT / "device.x").read_text()
    return set(re.findall(r"^PROVIDE\((\w+) = DefaultHandler\);$", text, re.M))


def main():
    svd, enum, device = svd_irqs(), enum_irqs(), device_irqs()
    errors = []
    if not svd:
        errors.append("no interrupts in the SVD")
    if svd != enum:
        only_svd = sorted(set(svd) - set(enum))
        only_enum = sorted(set(enum) - set(svd))
        wrong = sorted(n for n in set(svd) & set(enum) if svd[n] != enum[n])
        errors.append(f"SVD != ExternalInterrupt (missing: {only_svd}, extra: {only_enum}, values: {wrong})")
    if set(enum) != device:
        errors.append(f"ExternalInterrupt != device.x (missing: {sorted(set(enum) - device)}, extra: {sorted(device - set(enum))})")
    if errors:
        for e in errors:
            print(e)
        return 1
    print(f"OK: {len(svd)} consistent interrupts (SVD, ExternalInterrupt, device.x)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
