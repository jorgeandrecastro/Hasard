#!/usr/bin/env python3
"""Vérifie la cohérence de la table d'interruptions et du code généré.

- patches/interrupts.yaml contient la section `_interrupts.interrupts` ;
- src/interrupt.rs expose les mêmes variantes dans `ExternalInterrupt` ;
- device.x fournit un symbole `PROVIDE(NAME = DefaultHandler)` pour chacune.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def yaml_names():
    text = (ROOT / "patches/interrupts.yaml").read_text()
    if "    baseAddress:" not in text or "    interrupts:" not in text:
        raise SystemExit("patches/interrupts.yaml : structure _interrupts.interrupts absente")
    return re.findall(r"^      (\w+):$", text, re.M)


def enum_names():
    text = (ROOT / "src/interrupt.rs").read_text()
    m = re.search(r"pub enum ExternalInterrupt \{(.*?)\n\}", text, re.S)
    if not m:
        raise SystemExit("src/interrupt.rs : enum ExternalInterrupt absente")
    return re.findall(r"^\s*(\w+) = \d+,", m.group(1), re.M)


def device_names():
    text = (ROOT / "device.x").read_text()
    return re.findall(r"^PROVIDE\((\w+) = DefaultHandler\);$", text, re.M)


def main():
    yaml, enum, device = yaml_names(), enum_names(), device_names()
    errors = []
    if not yaml:
        errors.append("aucune IRQ dans patches/interrupts.yaml")
    if yaml != enum:
        errors.append(f"IRQ YAML != ExternalInterrupt ({len(yaml)} vs {len(enum)})")
    if yaml != device:
        errors.append(f"IRQ YAML != device.x ({len(yaml)} vs {len(device)})")
    if errors:
        for e in errors:
            print(e)
        return 1
    print(f"OK : {len(yaml)} interruptions cohérentes (YAML, ExternalInterrupt, device.x)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
