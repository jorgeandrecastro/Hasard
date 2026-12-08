#!/usr/bin/env python3
"""Ajoute `#[cfg(feature = "bl618")]` aux périphériques présents uniquement sur BL618.

Le SVD est commun aux deux puces ; ce filtre est appliqué après `form` dans generate.sh.
Périphériques concernés (datasheet v2.5) : EMAC, AUADC, AUDAC.
"""
import sys
from pathlib import Path

BL618_ONLY = [("auadc", "Auadc"), ("audac", "Audac"), ("emac", "Emac")]
CFG = '#[cfg(feature = "bl618")]'


def gate(path):
    lines = path.read_text().splitlines()
    inserts = {}
    for module, pascal in BL618_ONLY:
        anchors = {
            f"pub type {pascal} =",
            f"impl core::fmt::Debug for {pascal} {{",
            f"pub mod {module};",
            f"pub {module}: {pascal},",
            f"{module}: {pascal}::steal(),",
        }
        for i, line in enumerate(lines):
            text = line.strip()
            if not any(text.startswith(anchor) if anchor.endswith("=") else text == anchor
                       for anchor in anchors):
                continue
            start = i
            while start > 0 and lines[start - 1].strip().startswith("#["):
                start -= 1
            if any(CFG in lines[k] for k in range(start, i + 1)):
                continue
            inserts[start] = len(lines[start]) - len(lines[start].lstrip())
    if not inserts:
        return 0
    out = []
    for i, line in enumerate(lines):
        if i in inserts:
            out.append(" " * inserts[i] + CFG)
        out.append(line)
    path.write_text("\n".join(out) + "\n")
    return len(inserts)


if __name__ == "__main__":
    path = Path(sys.argv[1] if len(sys.argv) > 1 else "src/lib.rs")
    n = gate(path)
    print(f"périphériques BL618-only filtrés : {n} attributs")
