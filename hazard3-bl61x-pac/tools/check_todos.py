#!/usr/bin/env python3
"""Vérifie qu'aucun placeholder TODO ne subsiste dans le SVD final ou dans src/.

Les 12 registres `todo` du SVD officiel ont été retirés : 11 périphériques sans
définition fiable et TIMER.todo, remplacé par timer_tccr. Ce contrôle évite leur
réapparition lors d'une régénération.
"""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def check_svd(path):
    root = ET.parse(path).getroot()
    bad = []
    for per in root.iter("peripheral"):
        regs = per.find("registers")
        if regs is None:
            continue
        for reg in regs.findall("register"):
            if (reg.findtext("name") or "").strip().lower() == "todo":
                bad.append(f"{per.findtext('name')}.todo")
    return bad


def check_src(root):
    bad = []
    for path in root.rglob("*.rs"):
        text = path.read_text(errors="replace")
        if "pub mod todo" in text:
            bad.append(str(path.relative_to(root.parent)))
    return bad


def main():
    args = [a for a in sys.argv[1:] if a != "--svd-only"]
    svd = Path(args[0] if args else "svd/bl616-sdk.svd")
    bad = [f"{svd}: {name}" for name in check_svd(svd)]
    if "--svd-only" not in sys.argv:
        bad += [f"{name}: pub mod todo" for name in check_src(Path(__file__).resolve().parent.parent / "src")]
    if bad:
        print("Placeholders TODO restants :")
        for item in bad:
            print(" ", item)
        return 1
    print(f"OK : aucun registre todo ni module todo ({svd})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
