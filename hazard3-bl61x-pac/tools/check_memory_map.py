#!/usr/bin/env python3
"""Compare les bases de memory_map.rs avec le SVD et vérifie les blocs d'adresses.

- chaque périphérique du SVD doit avoir une constante *_BASE de même valeur ;
- les constantes hors SVD doivent figurer dans EXTRA (source bl616.h ou datasheet) ;
- les registres doivent tenir dans leur addressBlock, sans chevauchement entre blocs.
"""
import ast
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SVD = ROOT / "svd/bl616-sdk.svd"
MEMORY_MAP = ROOT / "src/memory_map.rs"

# Périphérique SVD -> constantes de memory_map.rs (instances dans l'ordre, alias acceptés).
BASE_MAP = {
    "GLB": ["GLB_BASE"],
    "GPIP": ["GPIP_BASE"],
    "AGC": ["AGC_BASE"],
    "SEC": ["SEC_ENG_BASE"],
    "UART[%s]": ["UART0_BASE", "UART1_BASE"],
    "SPI[%s]": ["SPI_BASE"],
    "I2C[%s]": ["I2C0_BASE", "I2C1_BASE"],
    "PWM": ["PWM_BASE"],
    "TIMER": ["TIMER_BASE"],
    "IR": ["IRR_BASE"],
    "CRC": ["CRC_BASE"],
    "DBI": ["DISPLAY_BASE"],
    "ISO11898": ["ISO11898_BASE"],
    "I2S": ["I2S_BASE"],
    "AUADC": ["AUDIO_ADC_BASE"],
    "FLASH": ["SF_CTRL_BASE"],
    "DMA": ["DMA_BASE"],
    "SDU": ["SDU_BASE"],
    "PDS": ["PDS_BASE"],
    "HBN": ["HBN_BASE"],
    "AON": ["AON_BASE"],
    "PSRAM": ["PSRAM_CTRL_BASE"],
    "AUDAC": ["AUDIO_DAC_BASE"],
    "EFUSE": ["EFUSE_BASE"],
    "DVP[%s]": ["DVP2AXI0_BASE", "DVP_BASE"],
    "MJPEG": ["MJPEG_BASE"],
    "SDH": ["SDH_BASE"],
    "EMAC": ["EMAC_BASE"],
    "USB": ["USB_BASE"],
    "CCI": ["CCI_BASE"],
    "MCU_MISC": ["MCU_MISC_BASE"],
    "TZC_SEC": ["TZC_SEC_BASE", "TZ_BASE"],
    "TZC_NSEC": ["TZC_NSEC_BASE"],
}

# Blocs présents dans memory_map.rs mais absents du SVD (vérifiés dans bl616.h).
EXTRA = {
    "MIX_BASE": (0x2000_1000, "bl616.h"),
    "PHY_BASE": (0x2000_2800, "bl616.h"),
    "SEC_DBG_BASE": (0x2000_3000, "bl616.h"),
    "SF_CTRL_BUF_BASE": (0x2000_B600, "bl616.h"),
    "MM_MISC_BASE": (0x2005_0000, "bl616.h"),
    "DVP2AXI1_BASE": (0x2005_8000, "bl616.h"),
    "DVP1_BASE": (0x2005_8000, "alias de DVP2AXI1_BASE"),
    "HBN_RAM_BASE": (0x2001_0000, "datasheet v2.5"),
}

PERIPH_START, PERIPH_END = 0x2000_0000, 0x2008_0000


def num(value):
    return int(value, 0)


def evaluate(expr, env):
    def ev(node):
        if isinstance(node, ast.Constant) and isinstance(node.value, int):
            return node.value
        if isinstance(node, ast.Name):
            return env[node.id]
        if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Add, ast.Sub, ast.Mult)):
            a, b = ev(node.left), ev(node.right)
            return a + b if isinstance(node.op, ast.Add) else a - b if isinstance(node.op, ast.Sub) else a * b
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -ev(node.operand)
        raise ValueError(ast.dump(node))

    return ev(ast.parse(expr, mode="eval").body)


def constants(path):
    env = {}
    for line in path.read_text().splitlines():
        m = re.match(r"\s*pub const (\w+): usize = (.+);", line)
        if m:
            env[m.group(1)] = evaluate(m.group(2), env)
    return env


def instances(root):
    out = []
    for p in root.find("peripherals").findall("peripheral"):
        name = p.findtext("name")
        base = num(p.findtext("baseAddress"))
        dim = num(p.findtext("dim") or "1")
        inc = num(p.findtext("dimIncrement") or "0")
        block = p.find("addressBlock")
        size = num(block.findtext("size")) if block is not None else 0
        for i in range(dim):
            out.append((name, i, base + i * inc, size, p))
    return out


def check(svd_path=SVD, memory_map=MEMORY_MAP):
    root = ET.parse(svd_path).getroot()
    env = constants(memory_map)
    probs = []
    used = set()

    periphs = instances(root)
    spans = []
    for name, idx, base, size, p in periphs:
        dim = num(p.findtext("dim") or "1")
        consts = BASE_MAP.get(name)
        if consts is None:
            probs.append(f"périphérique sans correspondance : {name}")
            continue
        if len(consts) == dim:
            candidates = [consts[idx]]
        elif dim == 1:
            candidates = consts
        else:
            probs.append(f"instances SVD et constantes incohérentes : {name} ({dim} vs {len(consts)})")
            continue
        for const in candidates:
            used.add(const)
            if const not in env:
                probs.append(f"constante absente : {const}")
            elif env[const] != base:
                probs.append(f"{const} = 0x{env[const]:08X}, SVD {name}[{idx}] = 0x{base:08X}")

        regs = p.find("registers")
        for r in regs.findall("register") if regs is not None else []:
            off = num(r.findtext("addressOffset"))
            dim = num(r.findtext("dim") or "1")
            inc = num(r.findtext("dimIncrement") or "0")
            end = off + (dim - 1) * inc + 4
            if end > size:
                probs.append(f"{name}.{r.findtext('name')} dépasse le bloc (0x{end:X} > 0x{size:X})")
        if size:
            spans.append((base, base + size, f"{name}[{idx}]"))

    for const, (expected, source) in EXTRA.items():
        used.add(const)
        if const not in env:
            probs.append(f"constante absente : {const} ({source})")
        elif env[const] != expected:
            probs.append(f"{const} = 0x{env[const]:08X}, attendu 0x{expected:08X} ({source})")

    for const, value in env.items():
        if (const.endswith("_BASE") and PERIPH_START <= value < PERIPH_END
                and const not in used):
            probs.append(f"constante non vérifiée : {const} = 0x{value:08X}")

    spans.sort()
    for (a0, a1, an), (b0, b1, bn) in zip(spans, spans[1:]):
        if b0 < a1:
            probs.append(f"blocs qui se chevauchent : {an} [0x{a0:08X},0x{a1:08X}) et {bn} @ 0x{b0:08X}")

    for prob in probs:
        print("  erreur :", prob)
    print(f"{len(periphs)} instances SVD, {len(env)} constantes, {len(probs)} problème(s)")
    return probs


if __name__ == "__main__":
    sys.exit(1 if check() else 0)
