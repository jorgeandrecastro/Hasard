#!/usr/bin/env python3
"""Complète le SVD officiel Bouffalo avec les définitions du bouffalo_sdk.

Entrées : svd/bl616.svd (intact) et un clone de https://github.com/bouffalolab/bouffalo_sdk
Sorties : svd/bl616-sdk.svd         (SVD officiel + GLB/HBN/PDS complétés + AON, CCI, MCU_MISC, TZC)
          patches/interrupts.yaml   (table des 64 IRQ externes, depuis bl616.h)

Les en-têtes *_reg.h du SDK sont sous licence BSD-3-Clause (voir NOTICE).
Usage : tools/sdk2svd.py /chemin/vers/bouffalo_sdk
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from sdkparse import parse, parse_lhal  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
XS = "http://www.w3.org/2001/XMLSchema-instance"
ET.register_namespace("xs", XS)

# (nom SVD, en-tête, struct, base, mode)  mode : "merge" = complète un périphérique existant
PERIPHS = [
    ("GLB", "glb", "glb_reg", 0x2000_0000, "merge", "Global control registers"),
    ("HBN", "hbn", "hbn_reg", 0x2000_F000, "merge", "Hibernate registers"),
    ("PDS", "pds", "pds_reg", 0x2000_E000, "merge", "Power-down sleep registers"),
    ("AON", "aon", "aon_reg", 0x2000_F000, "add", "Always-on registers (PMU, LDO, DCDC, GPADC)"),
    ("CCI", "cci", "cci_reg", 0x2000_8000, "add", "Chip configuration interface (includes audio PLL)"),
    ("MCU_MISC", "mcu_misc", "mcu_misc_reg", 0x2000_9000, "add", "MCU miscellaneous registers"),
    ("TZC_SEC", "tzc_sec", "tzc_sec_reg", 0x2000_5000, "add", "TrustZone controller, secure view"),
    ("TZC_NSEC", "tzc_nsec", "tzc_nsec_reg", 0x2000_6000, "add", "TrustZone controller, non-secure view"),
]

# Périphériques à macros (drivers/lhal) : on ajoute seulement ce qui manque au SVD officiel.
LHAL = [("UART[%s]", "uart_reg.h"), ("SPI[%s]", "spi_reg.h"), ("I2C[%s]", "i2c_reg.h"),
        ("TIMER", "timer_reg.h"), ("DMA", "dma_reg.h"), ("PWM", "pwm_v2_reg.h"), ("IR", "ir_reg.h")]

ACCESS = {"r/w": "read-write", "r": "read-only", "w": "write-only",
          "w1c": "read-write", "w1p": "read-write", "None": "read-write"}

BSD_NOTE = ("\nPeripheral definitions of AON, CCI, MCU_MISC, TZC_SEC, TZC_NSEC and the registers added to\n"
            "GLB, HBN and PDS are derived from bouffalo_sdk *_reg.h headers,\n"
            "Copyright (c) Bouffalo Lab, BSD-3-Clause (see NOTICE).\n")


def sub(parent, tag, text=None):
    e = ET.SubElement(parent, tag)
    if text is not None:
        e.text = str(text)
    return e


def build_register(parent, r, shift, report):
    reg = sub(parent, "register")
    sub(reg, "name", r.name.lower())
    desc = r.comment_name if r.comment_name.lower() != r.name.lower() else f"{r.name} register"
    sub(reg, "description", desc)
    sub(reg, "addressOffset", f"0x{r.offset - shift:03X}")
    sub(reg, "resetValue", f"0x{r.reset:08X}")
    fields = sorted((f for f in r.fields if f.access != "rsvd"), key=lambda f: f.lsb)
    if fields:
        fs = sub(reg, "fields")
        top = -1
        for f in fields:
            if f.lsb <= top:
                report.append(f"chevauchement ignoré : {r.name}.{f.name}")
                continue
            top = f.lsb + f.width - 1
            fe = sub(fs, "field")
            sub(fe, "name", f.name.lower())
            sub(fe, "lsb", f.lsb)
            sub(fe, "msb", f.lsb + f.width - 1)
            sub(fe, "access", ACCESS.get(f.access, "read-write"))
            if f.access == "w1c":
                sub(fe, "modifiedWriteValues", "oneToClear")


def make_peripheral(name, hdr, struct, base, desc, regs, report):
    shift = (min(r.offset for r in regs) // 0x100) * 0x100
    p = ET.Element("peripheral")
    sub(p, "name", name)
    sub(p, "description", desc)
    sub(p, "baseAddress", f"0x{base + shift:08X}")
    ab = sub(p, "addressBlock")
    sub(ab, "offset", 0)
    sub(ab, "size", f"0x{((max(r.offset for r in regs) - shift) | 0xFF) + 1:X}")
    sub(ab, "usage", "registers")
    rs = sub(p, "registers")
    for r in sorted(regs, key=lambda x: x.offset):
        build_register(rs, r, shift, report)
    return p, shift


def covered(reg):
    off = int(reg.findtext("addressOffset"), 0)
    dim = int(reg.findtext("dim") or 1)
    inc = int(reg.findtext("dimIncrement") or "0", 0)
    return {off + i * inc for i in range(dim)}


def add_missing(p, regs, report):
    """Ajoute à `p` les registres absents (par offset) et les champs absents (par bits) de `regs`."""
    rs = p.find("registers")
    have = {}
    for e in rs.findall("register"):
        for o in covered(e):
            have[o] = e
    names = {e.findtext("name") for e in rs.findall("register")}
    new_regs = new_fields = 0
    for r in regs:
        if r.offset not in have:
            build_register(rs, r, 0, report)
            e = rs.findall("register")[-1]
            nm = e.findtext("name")
            if nm in names:
                nm = f"{nm}_{r.offset:x}"
                e.find("name").text = nm
            names.add(nm)
            e.find("description").text = f"{r.comment_name} (from bouffalo_sdk lhal)"
            e.remove(e.find("resetValue"))
            new_regs += 1
            continue
        e = have[r.offset]
        fs = e.find("fields")
        if fs is None:
            fs = sub(e, "fields")
        used = 0
        seen = {f.findtext("name") for f in fs.findall("field")}
        for f in fs.findall("field"):
            used |= ((1 << (int(f.findtext("msb")) - int(f.findtext("lsb")) + 1)) - 1) << int(f.findtext("lsb"))
        for f in sorted(r.fields, key=lambda x: x.lsb):
            mask = ((1 << f.width) - 1) << f.lsb
            if used & mask or f.lsb + f.width > 32:
                continue
            nm = f.name if f.name not in seen else f"{f.name}_{f.lsb}"
            fe = sub(fs, "field")
            sub(fe, "name", nm)
            sub(fe, "lsb", f.lsb)
            sub(fe, "msb", f.lsb + f.width - 1)
            used |= mask
            seen.add(nm)
            new_fields += 1
    items = sorted(rs.findall("register"), key=lambda e: int(e.findtext("addressOffset"), 0))
    for e in list(rs):
        rs.remove(e)
    for e in items:
        rs.append(e)
    for e in rs.findall("register"):
        fs = e.find("fields")
        if fs is not None:
            fl = sorted(fs.findall("field"), key=lambda f: int(f.findtext("lsb")))
            for f in list(fs):
                fs.remove(f)
            for f in fl:
                fs.append(f)
    return new_regs, new_fields


def interrupts(sdk, out):
    txt = (sdk / "drivers/soc/bl616/std/include/hardware/bl616.h").read_text(errors="replace")
    items = [(m.group(1), 16 + int(m.group(2)))
             for m in re.finditer(r"^\s*(\w+)_IRQn\s*=\s*IRQ_NUM_BASE\s*\+\s*(\d+)", txt, re.M)]
    lines = ["# Généré par tools/sdk2svd.py depuis bouffalo_sdk (drivers/soc/bl616/.../bl616.h).",
             "# Valeur = numéro d'interruption CLIC (16 + ligne externe 0..63). Les lignes RESERVED sont omises.",
             "_add:", "  _interrupts:", "    baseAddress: 0x0", "    interrupts:"]
    n = 0
    for name, val in items:
        if name.startswith("RESERVED"):
            continue
        lines += [f"      {name}:", f"        description: {name} interrupt (CLIC line {val})", f"        value: {val}"]
        n += 1
    out.write_text("\n".join(lines) + "\n")
    return n, len(items)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sdk = Path(sys.argv[1])
    hw = sdk / "drivers/soc/bl616/std/include/hardware"
    tree = ET.parse(ROOT / "svd/bl616.svd")
    dev = tree.getroot()
    peripherals = dev.find("peripherals")
    by_name = {p.findtext("name"): p for p in peripherals.findall("peripheral")}
    report = []

    # Placeholders "todo" du SVD officiel : on les retire avant de compléter avec le SDK.
    # TIMER.todo est remplacé par timer_tccr via les en-têtes lhal ; les autres
    # périphériques restent sans registre tant qu'aucune définition fiable n'existe.
    removed = 0
    for p in peripherals.findall("peripheral"):
        rs = p.find("registers")
        if rs is None:
            continue
        for r in list(rs.findall("register")):
            if (r.findtext("name") or "").strip().lower() == "todo":
                rs.remove(r)
                removed += 1
    if removed:
        print(f"placeholders todo retirés : {removed}")

    for name, hdr, struct, base, mode, desc in PERIPHS:
        regs = parse(hw / f"{hdr}_reg.h", struct)
        if mode == "merge":
            p = by_name[name]
            taken = {r.offset for r in regs}
            rs = p.find("registers")
            kept = dropped = 0
            for old in list(rs.findall("register")):
                if covered(old) & taken:
                    rs.remove(old); dropped += 1
                else:
                    kept += 1
            for r in regs:
                build_register(rs, r, 0, report)
            items = sorted(rs.findall("register"), key=lambda e: int(e.findtext("addressOffset"), 0))
            for e in list(rs):
                rs.remove(e)
            for e in items:
                rs.append(e)
            print(f"{name:9s} SDK {len(regs):3d} regs | SVD remplacés {dropped:3d}, conservés {kept:3d}")
        else:
            assert name not in by_name, name
            p, shift = make_peripheral(name, hdr, struct, base, desc, regs, report)
            idx = list(peripherals).index(by_name["HBN"]) + 1 if name == "AON" else len(peripherals)
            peripherals.insert(min(idx, len(peripherals)), p)
            by_name[name] = p
            print(f"{name:9s} SDK {len(regs):3d} regs | base 0x{base + shift:08X}")

    lhal = sdk / "drivers/lhal/include/hardware"
    for name, hdr in LHAL:
        regs = parse_lhal(lhal / hdr)
        nr, nf = add_missing(by_name[name], regs, report)
        print(f"{name:9s} lhal {len(regs):3d} regs | ajoutés : {nr:3d} registres, {nf:3d} champs")

    # PERMIT (1 registre) recouvre TZC_SEC à la même adresse : TZC_SEC le remplace.
    if "PERMIT" in by_name:
        peripherals.remove(by_name["PERMIT"])
        print("PERMIT    retiré (remplacé par TZC_SEC, même base 0x20005000)")

    # Le SVD officiel déclare width=64 pour un bus 32 bits.
    w = dev.find("width")
    if w is not None and w.text.strip() != "32":
        print(f"width {w.text.strip()} -> 32")
        w.text = "32"

    lic = dev.find("licenseText")
    if lic is not None and "bouffalo_sdk" not in (lic.text or ""):
        lic.text = (lic.text or "").rstrip() + "\n" + BSD_NOTE

    ET.indent(tree, space="  ")
    out = ROOT / "svd/bl616-sdk.svd"
    tree.write(out, encoding="utf-8", xml_declaration=True)
    n, total = interrupts(sdk, ROOT / "patches/interrupts.yaml")
    print(f"écrit {out.relative_to(ROOT)} ; interruptions : {n}/{total} (hors RESERVED)")
    for line in report:
        print("  avertissement :", line)


if __name__ == "__main__":
    main()
