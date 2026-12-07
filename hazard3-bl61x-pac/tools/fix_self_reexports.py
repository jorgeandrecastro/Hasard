#!/usr/bin/env python3
"""Supprime les réexports svd2rust qui réimportent un type défini dans le même fichier."""
import re
import sys
from pathlib import Path

USE_RE = re.compile(r"^pub use ([A-Za-z_][A-Za-z0-9_]*)(?:\s+as\s+\1)?\s*;$")
ITEM_RE = re.compile(r"^\s*(?:pub )?(?:enum|struct|type|union|trait) ([A-Za-z_][A-Za-z0-9_]*)")


def fix(path):
    lines = path.read_text().splitlines()
    defined = {m.group(1) for line in lines if (m := ITEM_RE.match(line))}
    output, removed = [], 0
    for line in lines:
        match = USE_RE.match(line)
        if match and match.group(1) in defined:
            removed += 1
            while output and output[-1].lstrip().startswith("#[doc"):
                output.pop()
            continue
        output.append(line)
    if removed:
        path.write_text("\n".join(output) + "\n")
    return removed


def main():
    roots = [Path(arg) for arg in sys.argv[1:]] or [Path("src")]
    total = 0
    for root in roots:
        files = [root] if root.is_file() else root.rglob("*.rs")
        for path in files:
            total += fix(path)
    print(f"réexports automatiques retirés : {total}")


if __name__ == "__main__":
    main()
