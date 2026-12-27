#!/usr/bin/env python3
"""Remove the generated interrupt block from src/lib.rs (post cargo fmt).

Even from an interrupt-stripped SVD, the generator's default rendering
emits an (empty) interrupt enum, a Vector union/__INTERRUPTS table and an
impl of the other core profile's InterruptNumber trait, plus a
Peripherals::take() gated on a critical-section feature this crate does
not ship. None of that compiles or runs on the BK7238: IRQ/FIQ numbers
live in the committed SVD and src/memory_map.rs (checked by
tools/check_interrupts.py), take() is replaced by steal().

Operates on the cargo-fmt'ed lib.rs; brace-balance based, fails loudly
if the markers drift. Must run after the first `cargo fmt` in
generate.sh.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def find_one(lines, exact, label):
    starts = [i for i, l in enumerate(lines) if l.strip() == exact]
    if len(starts) != 1:
        raise SystemExit(f"drop_interrupt_module: expected 1 {label}, found {len(starts)}")
    return starts[0]


def main():
    lib = ROOT / "src/lib.rs"
    lines = lib.read_text().splitlines()

    # Region 1: rt extern block .. InterruptNumber impl (inclusive).
    # The cfg(rt) marker appears twice (extern block, then the table);
    # the region starts at the first one, followed by the extern block.
    starts = [k for k, l in enumerate(lines)
              if l.strip() == '#[cfg(feature = "rt")]' and "extern" in lines[k + 1]]
    if len(starts) != 1:
        raise SystemExit(f"drop_interrupt_module: expected 1 rt block, found {len(starts)}")
    i = starts[0]
    depth = 0
    seen_impl = False
    j = i
    while j < len(lines):
        depth += lines[j].count("{") - lines[j].count("}")
        if "unsafe impl" in lines[j] and "InterruptNumber" in lines[j]:
            seen_impl = True
        if seen_impl and depth == 0 and lines[j].strip() == "}":
            break
        j += 1
    else:
        raise SystemExit("drop_interrupt_module: unterminated interrupt block")
    lines = lines[:i] + lines[j + 1:]
    n1 = j - i + 1

    # Region 2: Peripherals::take() under cfg(feature = "critical-section").
    i = find_one(lines, '#[cfg(feature = "critical-section")]', "take() block")
    depth = 0
    seen_open = False
    j = i
    while j < len(lines):
        depth += lines[j].count("{") - lines[j].count("}")
        seen_open = seen_open or "{" in lines[j]
        if seen_open and depth == 0 and lines[j].strip() == "}":
            break
        j += 1
    else:
        raise SystemExit("drop_interrupt_module: unterminated take() block")
    lines = lines[:i] + lines[j + 1:]
    n2 = j - i + 1

    lib.write_text("\n".join(lines) + "\n")
    print(f"removed interrupt block: {n1} lines, take() block: {n2} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
