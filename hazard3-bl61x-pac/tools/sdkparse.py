#!/usr/bin/env python3
"""Lit un en-tête `*_reg.h` du bouffalo_sdk (struct <x>_reg) et en extrait registres et champs.

Les en-têtes décrivent chaque registre par un commentaire `/* 0xOFFSET : nom */` suivi d'une
union { struct { uint32_t champ : largeur; /* [hi:lo], accès, reset */ } BF; uint32_t WORD; }.
"""
import re
from dataclasses import dataclass, field

REG_RE = re.compile(r"^\s*/\*\s*(0x[0-9A-Fa-f]+)\s*:\s*(.+?)\s*\*/\s*$")
FIELD_RE = re.compile(
    r"^\s*uint32_t\s+(\w+)\s*:\s*(\d+);\s*/\*\s*\[\s*(\d+)\s*(?::\s*(\d+))?\s*\],\s*([\w/]+)\s*,\s*(0x[0-9A-Fa-f]+|\w+)\s*\*/")
END_RE = re.compile(r"^\s*\}\s*(\w+)(?:\[(\w+)\])?\s*;")
WORD_RE = re.compile(r"^\s*uint32_t\s+(\w+)\s*;")


@dataclass
class Field:
    name: str
    lsb: int
    width: int
    access: str
    reset: int


@dataclass
class Register:
    offset: int
    comment_name: str
    name: str = ""
    fields: list = field(default_factory=list)
    array: str = ""

    @property
    def reset(self):
        v = 0
        for f in self.fields:
            v |= (f.reset & ((1 << f.width) - 1)) << f.lsb
        return v


def parse(path, struct_name):
    regs, cur = [], None
    inside = False
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if not inside:
                if re.match(rf"^struct\s+{struct_name}\s*\{{", line):
                    inside = True
                continue
            if line.startswith("};"):
                break
            m = REG_RE.match(line)
            if m:
                cur = Register(int(m.group(1), 16), m.group(2))
                regs.append(cur)
                continue
            if cur is None:
                continue
            m = FIELD_RE.match(line)
            if m:
                name, width, hi, lo, acc, rst = m.groups()
                lsb = int(lo) if lo is not None else int(hi)
                try:
                    rv = int(rst, 16)
                except ValueError:
                    rv = 0
                cur.fields.append(Field(name, lsb, int(width), acc, rv))
                continue
            m = END_RE.match(line)
            if m:
                cur.name, cur.array = m.group(1), (m.group(2) or "")
                continue
            m = WORD_RE.match(line)
            if m and not cur.name:
                cur.name = m.group(1)
    return [r for r in regs if r.name]


if __name__ == "__main__":
    import sys, collections
    base = "/tmp/sdk/drivers/soc/bl616/std/include/hardware/"
    acc = collections.Counter()
    for f, s in [("aon", "aon_reg"), ("cci", "cci_reg"), ("mcu_misc", "mcu_misc_reg"),
                 ("tzc_sec", "tzc_sec_reg"), ("tzc_nsec", "tzc_nsec_reg"),
                 ("glb", "glb_reg"), ("hbn", "hbn_reg"), ("pds", "pds_reg")]:
        r = parse(base + f + "_reg.h", s)
        n = sum(len(x.fields) for x in r)
        arr = [x.name for x in r if x.array]
        nofld = [x.name for x in r if not x.fields]
        print(f, "regs", len(r), "fields", n, "arrays", arr[:5], "sans champs", nofld[:5])
        for x in r:
            for fl in x.fields:
                acc[fl.access] += 1
    print(acc)


def parse_lhal(path, chip_defs=("BL616",), comments_as_registers=False):
    """Lit un en-tête lhal à macros (`*_OFFSET`, `*_SHIFT`/`*_MASK`) après prétraitement pour la puce.

    Ces en-têtes n'indiquent ni accès ni valeur de reset : les champs sont rendus `r/w`, reset 0.
    Si `comments_as_registers` est vrai, un commentaire `/* 0xNNN : nom */` sans `_OFFSET`
    crée le registre correspondant (utile pour les canaux DMA, décrits par un offset relatif).
    """
    import subprocess
    cmd = ["gcc", "-E", "-dD", "-C", "-P", "-undef", "-nostdinc"] + [f"-D{d}" for d in chip_defs] + [str(path)]
    txt = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    regs, shifts, cur = {}, {}, None
    names = {}
    for line in txt.splitlines():
        m = re.match(r"^#define\s+(\w+?)_OFFSET\s+\((0x[0-9A-Fa-f]+)\)", line)
        if m:
            off = int(m.group(2), 16)
            regs.setdefault(off, Register(off, m.group(1).lower(), m.group(1).lower()))
            names[m.group(1).lower()] = off
            continue
        m = re.match(r"^/\*\s*(0x[0-9A-Fa-f]+)\s*:\s*(.+?)\s*\*/\s*$", line)
        if m:
            off = int(m.group(1), 16)
            cur = regs.get(off)
            if cur is None and comments_as_registers:
                name = m.group(2).lower()
                cur = Register(off, name, name)
                regs[off] = cur
            continue
        if cur is None:
            continue
        m = re.match(r"^#define\s+(\w+)\s+\(1U?\s*<<\s*(\d+)U?\)", line)
        if m:
            cur.fields.append(Field(m.group(1).lower(), int(m.group(2)), 1, "r/w", 0))
            continue
        m = re.match(r"^#define\s+(\w+)_SHIFT\s+\((\d+)U?\)", line)
        if m:
            shifts[m.group(1)] = int(m.group(2))
            continue
        m = re.match(r"^#define\s+(\w+)_MASK\s+\(0x([0-9A-Fa-f]+)U?\s*<<\s*(\w+)\)", line)
        if m and m.group(3) in (m.group(1) + "_SHIFT",):
            w = bin(int(m.group(2), 16)).count("1")
            if m.group(1) in shifts and w:
                cur.fields.append(Field(m.group(1).lower(), shifts[m.group(1)], w, "r/w", 0))
    return sorted(regs.values(), key=lambda r: r.offset)
