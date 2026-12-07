#!/usr/bin/env python3
"""Contrôles structurels du SVD : noms uniques, pas de chevauchement de registres ni de champs."""
import collections
import sys
import xml.etree.ElementTree as ET


def num(x):
    return int(x, 0)


def check(path):
    root = ET.parse(path).getroot()
    bad = nreg = nfld = 0
    pn = collections.Counter(p.findtext("name") for p in root.iter("peripheral"))
    for n, c in pn.items():
        if c > 1:
            print("périphérique dupliqué", n); bad += 1
    for p in root.iter("peripheral"):
        spans, names = [], collections.Counter()
        for r in p.find("registers").findall("register"):
            nreg += 1
            off, dim = num(r.findtext("addressOffset")), num(r.findtext("dim") or "1")
            inc = num(r.findtext("dimIncrement") or "0")
            names[r.findtext("name")] += 1
            spans += [(off + i * inc, off + i * inc + 3, r.findtext("name")) for i in range(dim)]
            fs, top, seen = r.find("fields"), -1, set()
            for f in sorted(fs.findall("field") if fs is not None else [], key=lambda f: num(f.findtext("lsb"))):
                l, m, nm = num(f.findtext("lsb")), num(f.findtext("msb")), f.findtext("name")
                nfld += 1
                if m > 31 or m < l or l <= top or nm in seen:
                    print("champ invalide", p.findtext("name"), r.findtext("name"), nm, l, m); bad += 1
                top = m
                seen.add(nm)
        spans.sort()
        for a, b in zip(spans, spans[1:]):
            if b[0] <= a[1]:
                print("registres qui se chevauchent", p.findtext("name"), a, b); bad += 1
        for n, c in names.items():
            if c > 1:
                print("registre dupliqué", p.findtext("name"), n); bad += 1
    print(f"{len(pn)} périphériques, {nreg} registres, {nfld} champs, {bad} problème(s)")
    return bad


if __name__ == "__main__":
    sys.exit(1 if check(sys.argv[1] if len(sys.argv) > 1 else "svd/bl616-sdk.svd") else 0)
