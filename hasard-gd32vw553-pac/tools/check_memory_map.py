#!/usr/bin/env python3
"""Compare memory_map.rs bases with the SVD and check the address blocks.

- every SVD peripheral must have a <NAME>_BASE constant of the same value
  (derivedFrom instances have their own constant);
- constants outside the SVD must be listed in EXTRA (datasheet Rev1.5, table 2-2,
  or gd32vw55x.h for ECLIC/SysTimer);
- registers must fit in their addressBlock, with no overlap between blocks.
"""
import ast
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SVD = ROOT / "svd/gd32vw553-sdk.svd"
MEMORY_MAP = ROOT / "src/memory_map.rs"

# Blocks present in memory_map.rs but absent from the SVD (no SPL registers).
EXTRA = {
    "FLASH_BASE": (0x0800_0000, "datasheet table 2-2"),
    "ROM_BASE": (0x0BF4_0000, "datasheet table 2-2"),
    "EFUSE_RO_BASE": (0x0FFC_0000, "datasheet table 2-2"),
    "QSPI_MEM_BASE": (0x9000_0000, "datasheet table 2-2"),
    "BLE_BASE": (0x2100_0000, "datasheet table 2-2"),
    "WIFI_RF_BASE": (0x4001_7800, "datasheet table 2-2 / gd32vw55x.h"),
    "RFI_BASE": (0x4000_CC00, "datasheet table 2-2"),
    "SRAM_BASE": (0x2000_0000, "datasheet table 2-2"),
    "SRAM0_BASE": (0x2000_0000, "datasheet table 2-2"),
    "SRAM1_BASE": (0x2001_0000, "datasheet table 2-2"),
    "SRAM2_BASE": (0x2002_0000, "datasheet table 2-2"),
    "SRAM3_BASE": (0x2003_0000, "datasheet table 2-2"),
    "APB1_BUS_BASE": (0x4000_0000, "gd32vw55x.h"),
    "APB2_BUS_BASE": (0x4001_0000, "gd32vw55x.h"),
    "AHB1_BUS_BASE": (0x4002_0000, "gd32vw55x.h"),
    "AHB2_BUS_BASE": (0x4C00_0000, "gd32vw55x.h"),
    "ECLIC_BASE": (0xD200_0000, "gd32vw55x.h (__ECLIC_BASEADDR)"),
    "SYSTIMER_BASE": (0xD100_0000, "gd32vw55x.h (__SYSTIMER_BASEADDR)"),
}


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


def check(svd_path=SVD, memory_map=MEMORY_MAP):
    root = ET.parse(svd_path).getroot()
    env = constants(memory_map)
    probs = []
    used = set()

    spans = []
    for p in root.find("peripherals").findall("peripheral"):
        name = p.findtext("name")
        base = num(p.findtext("baseAddress"))
        block = p.find("addressBlock")
        size = num(block.findtext("size")) if block is not None else 0
        const = f"{name}_BASE"
        used.add(const)
        if const not in env:
            probs.append(f"missing constant: {const}")
        elif env[const] != base:
            probs.append(f"{const} = 0x{env[const]:08X}, SVD {name} = 0x{base:08X}")
        if size:
            spans.append((base, base + size, name))

    for const, (expected, source) in EXTRA.items():
        used.add(const)
        if const not in env:
            probs.append(f"missing constant: {const} ({source})")
        elif env[const] != expected:
            probs.append(f"{const} = 0x{env[const]:08X}, attendu 0x{expected:08X} ({source})")

    for const, value in env.items():
        if const.endswith("_BASE") and const not in used:
            probs.append(f"unchecked constant: {const} = 0x{value:08X}")

    spans.sort()
    for (a0, a1, an), (b0, b1, bn) in zip(spans, spans[1:]):
        if b0 < a1:
            probs.append(f"overlapping blocks: {an} [0x{a0:08X},0x{a1:08X}) and {bn} @ 0x{b0:08X}")

    # Contiguous SRAM0..3 (already asserted in memory_map.rs, rechecked here).
    if env.get("SRAM3_BASE", 0) + 128 * 1024 != env.get("SRAM_BASE", 0) + 320 * 1024:
        probs.append("SRAM: SRAM3_BASE + 128 KiB != SRAM_BASE + 320 KiB")

    for prob in probs:
        print("  error:", prob)
    n = len(root.find("peripherals").findall("peripheral"))
    print(f"{n} SVD peripherals, {len(env)} constants, {len(probs)} problem(s)")
    return probs


if __name__ == "__main__":
    sys.exit(1 if check() else 0)
