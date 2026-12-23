#!/usr/bin/env python3
"""Structural SVD checks: unique names, no overlapping registers or fields."""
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
            print("duplicate peripheral", n); bad += 1
    known = set(pn)
    for p in root.iter("peripheral"):
        derived = p.get("derivedFrom")
        if derived is not None and derived not in known:
            print("unknown derivedFrom", p.findtext("name"), derived); bad += 1
        spans, names = [], collections.Counter()
        regs = p.find("registers")
        if regs is None:
            continue  # derived peripheral (derivedFrom) or register-less (WIFI)
        for r in regs.findall("register"):
            nreg += 1
            off, dim = num(r.findtext("addressOffset")), num(r.findtext("dim") or "1")
            inc = num(r.findtext("dimIncrement") or "0")
            names[r.findtext("name")] += 1
            spans += [(off + i * inc, off + i * inc + 3, r.findtext("name")) for i in range(dim)]
            fs, top, seen = r.find("fields"), -1, set()
            for f in sorted(fs.findall("field") if fs is not None else [], key=lambda f: num(f.findtext("bitOffset") or f.findtext("lsb"))):
                l = num(f.findtext("bitOffset") or f.findtext("lsb"))
                w = num(f.findtext("bitWidth") or "1")
                m = l + w - 1
                nm = f.findtext("name")
                nfld += 1
                if m > 31 or m < l or l <= top or nm in seen:
                    print("invalid field", p.findtext("name"), r.findtext("name"), nm, l, m); bad += 1
                top = max(top, m)
                seen.add(nm)
        spans.sort()
        for a, b in zip(spans, spans[1:]):
            if b[0] <= a[1]:
                print("overlapping registers", p.findtext("name"), a, b); bad += 1
        for n, c in names.items():
            if c > 1:
                print("duplicate register", p.findtext("name"), n); bad += 1
        block = p.find("addressBlock")
        if block is not None:
            size = num(block.findtext("size"))
            for lo, hi, nm in spans:
                if hi + 1 > size:
                    print("register outside block", p.findtext("name"), nm); bad += 1
    print(f"{len(pn)} peripherals, {nreg} registers, {nfld} fields, {bad} problem(s)")
    return bad


if __name__ == "__main__":
    sys.exit(1 if check(sys.argv[1] if len(sys.argv) > 1 else "svd/gd32vw553-sdk.svd") else 0)
