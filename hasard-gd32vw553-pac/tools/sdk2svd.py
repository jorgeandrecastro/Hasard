#!/usr/bin/env python3
"""Generates svd/gd32vw553-sdk.svd from the SPL headers of a GD32VW55x_Firmware_Library.

Input: clone of https://github.com/GigaDevice-GD32-MCU/GD32VW55x_Firmware_Library
Output: svd/gd32vw553-sdk.svd (peripherals, registers, fields, ECLIC interrupts)

The kit headers (gd32vw55x_*.h) describe each register with a REG32(BASE + offset)
macro and each field with BIT(n) / BITS(lo,hi) under the name
<PERIPH>_<REGISTER>_<FIELD>. Base addresses and the IRQn_Type table come from
gd32vw55x.h (root header, Apache-2.0); registers/fields come from the SPL
headers (BSD-3-Clause, see NOTICE).

Adaptations to the header format (tables below; fix them here rather than in
the generated SVD):
- parameterised registers: GPIO_CTL(gpiox), TIMER_CTL0(timerx),
  USART_CTL0(usartx), I2C_CTL0(i2cx) denote one register per instance; DMA
  registers are explicit (CH0..CH7) and the parameterised DMA_CHCTL(channel)
  aliases are ignored;
- macro-indexed registers: CAU_GCMCCMCTXSx(x)/CAU_GCMCTXSx(x), x = 0..7
  (cau_context_parameter_struct gcmccmctxs[8]/gcmctxs[8] allocations) and
  HAU_CTXS(regval), regval = 0..53 (hau_ctxs_bak[54]);
- fields defined under a template name (ADC_SAMPTX_SPTN, DMA_CHXCTL_CHEN,
  EFUSE_AESKEY_AESKEY, RTC_ALRMXTD_SCU, SYSCFG_TIMERxCFG_TSCFG0, ...) expanded
  to the real registers (TEMPLATE_REGS);
- GPIO_PIN_* and EXTI_SS_MASK are masks, not fields: skipped (SKIP_BITS);
- field access and reset values are not in the SPL headers: fields are
  read-write, reset omitted (see svd/README.md).

Usage: tools/sdk2svd.py /path/to/GD32VW55x_Firmware_Library
"""
import copy
import re
import sys
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
XS = "http://www.w3.org/2001/XMLSchema-instance"
ET.register_namespace("xs", XS)

APB1, APB2, AHB1, AHB2 = 0x4000_0000, 0x4001_0000, 0x4002_0000, 0x4C00_0000

# (header file, macro prefix, instances in SVD order,
#  instance defining the registers, description)
# Each instance base is checked against the kit macros (fails if the SDK changes).
PERIPHS = [
    ("gd32vw55x_adc.h", "ADC", [("ADC", APB2 + 0x2000)], "ADC", "Analog-to-digital converter (ADC)"),
    ("gd32vw55x_cau.h", "CAU", [("CAU", AHB2 + 0x60000)], "CAU", "Cryptographic acceleration unit (AES/DES/TDES/GCM/CCM)"),
    ("gd32vw55x_crc.h", "CRC", [("CRC", AHB1 + 0x3000)], "CRC", "Cyclic redundancy check (CRC)"),
    ("gd32vw55x_dbg.h", "DBG", [("DBG", 0xE004_4000)], "DBG", "Debug registers (Nuclei)"),
    ("gd32vw55x_dma.h", "DMA", [("DMA", AHB1 + 0x6000)], "DMA", "Direct memory access controller, 8 channels"),
    ("gd32vw55x_efuse.h", "EFUSE", [("EFUSE", AHB1 + 0x2800)], "EFUSE", "eFuse and OTP controller"),
    ("gd32vw55x_exti.h", "EXTI", [("EXTI", APB2 + 0x3C00)], "EXTI", "External interrupt/event controller"),
    ("gd32vw55x_fmc.h", "FMC", [("FMC", AHB1 + 0x2000)], "FMC", "Flash memory controller"),
    ("gd32vw55x_fwdgt.h", "FWDGT", [("FWDGT", APB1 + 0x3000)], "FWDGT", "Free watchdog timer"),
    ("gd32vw55x_gpio.h", "GPIO", [("GPIOA", AHB1 + 0x0000), ("GPIOB", AHB1 + 0x0400),
                                  ("GPIOC", AHB1 + 0x0800)], "GPIOA", "General-purpose input/output"),
    ("gd32vw55x_hau.h", "HAU", [("HAU", AHB2 + 0x60400)], "HAU", "Hash acceleration unit (SHA)"),
    ("gd32vw55x_i2c.h", "I2C", [("I2C0", APB1 + 0x5400), ("I2C1", APB1 + 0x5800)], "I2C0",
     "Inter-integrated circuit bus"),
    ("gd32vw55x_pkcau.h", "PKCAU", [("PKCAU", AHB2 + 0x61000)], "PKCAU",
     "Public-key cryptographic acceleration unit (RSA/ECC)"),
    ("gd32vw55x_pmu.h", "PMU", [("PMU", APB1 + 0x7000)], "PMU", "Power management unit"),
    ("gd32vw55x_qspi.h", "QSPI", [("QSPI", AHB1 + 0x5800)], "QSPI", "Quad SPI flash controller (registers)"),
    ("gd32vw55x_rcu.h", "RCU", [("RCU", AHB1 + 0x3800)], "RCU", "Reset and clock unit"),
    ("gd32vw55x_rtc.h", "RTC", [("RTC", APB1 + 0x2800)], "RTC", "Real-time clock"),
    ("gd32vw55x_spi.h", "SPI", [("SPI", APB2 + 0x3000)], "SPI", "Serial peripheral interface"),
    ("gd32vw55x_syscfg.h", "SYSCFG", [("SYSCFG", APB2 + 0x3800)], "SYSCFG", "System configuration"),
    ("gd32vw55x_timer.h", "TIMER", [("TIMER1", APB1 + 0x0000), ("TIMER0", APB2 + 0x0000),
                                    ("TIMER2", APB1 + 0x0400), ("TIMER5", APB1 + 0x1000),
                                    ("TIMER15", APB2 + 0x8000), ("TIMER16", APB2 + 0x8400)], "TIMER1",
     "General-purpose timers"),
    ("gd32vw55x_trng.h", "TRNG", [("TRNG", AHB2 + 0x60800)], "TRNG", "True random number generator"),
    ("gd32vw55x_usart.h", "USART", [("USART0", APB1 + 0x4800), ("UART1", APB1 + 0x4400),
                                    ("UART2", APB2 + 0x1000)], "USART0",
     "Universal synchronous/asynchronous receiver/transmitter"),
    ("gd32vw55x_wifi.h", "WIFI", [("WIFI", AHB1 + 0x10000)], None,
     "Wi-Fi MAC (no register definitions in the SPL headers; interrupts only)"),
    ("gd32vw55x_wwdgt.h", "WWDGT", [("WWDGT", APB1 + 0x2C00)], "WWDGT", "Window watchdog timer"),
]

# Address block sizes (datasheet Rev1.5, table 2-2: 1 KiB per peripheral,
# PKCAU fait 8 Ko, WIFI fait 320 Ko).
BLOCK_SIZES = {"PKCAU": 0x2000, "WIFI": 0x50000}
DEFAULT_BLOCK = 0x400

# Macro-indexed registers, expanded: (macro prefix, register count)
EXPANDED_REGS = [
    ("CAU_GCMCCMCTXSx", 8),   # cau_context_parameter_struct.gcmccmctxs[8], offsets 0x50..
    ("CAU_GCMCTXSx", 8),      # gcmctxs[8], offsets 0x70..
    ("HAU_CTXS", 54),         # hau_ctxs_bak[54], offsets 0xF8..
]

# Fields defined under a template name (bit define <PERIPH>_<TEMPLATE>_<FIELD>)
# expanded to the real registers. Ranges follow the headers' "x=a..b" comments
# and the registers actually defined.
def _series(prefix, lo, hi, suffix=""):
    return [f"{prefix}{i}{suffix}" for i in range(lo, hi + 1)]


TEMPLATE_REGS = {
    "ADC_SAMPTX": _series("ADC_SAMPT", 0, 1),
    "ADC_IOFFX": _series("ADC_IOFF", 0, 3),
    "ADC_RSQX": _series("ADC_RSQ", 0, 2),
    "ADC_IDATAX": _series("ADC_IDATA", 0, 3),
    "CAU_KEYXH": _series("CAU_KEY", 0, 3, "H"),
    "CAU_KEYXL": _series("CAU_KEY", 0, 3, "L"),
    "CAU_IVXH": _series("CAU_IV", 0, 1, "H"),
    "CAU_IVXL": _series("CAU_IV", 0, 1, "L"),
    "DMA_INTF": ["DMA_INTF0", "DMA_INTF1"],
    "DMA_INTC": ["DMA_INTC0", "DMA_INTC1"],
    "DMA_CHXCTL": _series("DMA_CH", 0, 7, "CTL"),
    "DMA_CHXCNT": _series("DMA_CH", 0, 7, "CNT"),
    "DMA_CHXPADDR": _series("DMA_CH", 0, 7, "PADDR"),
    "DMA_CHXM0ADDR": _series("DMA_CH", 0, 7, "M0ADDR"),
    "DMA_CHXM1ADDR": _series("DMA_CH", 0, 7, "M1ADDR"),
    "DMA_CHXFCTL": _series("DMA_CH", 0, 7, "FCTL"),
    "EFUSE_RES": _series("EFUSE_RES", 0, 2),
    "EFUSE_AESKEY": _series("EFUSE_AESKEY", 0, 3),
    "EFUSE_ROTPKKEY": _series("EFUSE_ROTPKKEY", 0, 7),
    "EFUSE_PUID": _series("EFUSE_PUID", 0, 3),
    "EFUSE_HUKKEY": _series("EFUSE_HUKKEY", 0, 3),
    "EFUSE_USER_DATA": _series("EFUSE_USER_DATA", 0, 7),
    "HAU_DOX": _series("HAU_DO", 0, 7),
    "RTC_ALRMXTD": ["RTC_ALRM0TD", "RTC_ALRM1TD"],
    "RTC_ALRMXSS": ["RTC_ALRM0SS", "RTC_ALRM1SS"],
    "SYSCFG_TIMERxCFG": ["SYSCFG_TIMER0CFG", "SYSCFG_TIMER1CFG", "SYSCFG_TIMER2CFG"],
}
# FMC_WFT_WIFI_TRIM: FMC_WFT template followed by an index present in the registers.
TEMPLATE_REGS["FMC_WFT"] = None  # resolved dynamically (FMC_WFTn registers)

# BIT/BITS definitions that are not register fields.
SKIP_BITS = {"EXTI_SS_MASK"}

# Interrupts per instance (IRQn_Type names without the _IRQn suffix, values
# checked against gd32vw55x.h). Every enum IRQ must be assigned here or to WIFI.
IRQ_MAP = {
    "ADC": ["ADC"],
    "CAU": ["CAU"],
    "DMA": [f"DMA_Channel{i}" for i in range(8)],
    "EFUSE": ["EFUSE"],
    "EXTI": ["LVD", "EXTI0", "EXTI1", "EXTI2", "EXTI3", "EXTI4", "EXTI5_9", "EXTI10_15"],
    "FMC": ["FMC"],
    "HAU": ["HAU_TRNG"],
    "I2C0": ["I2C0_EV", "I2C0_ER", "I2C0_WKUP"],
    "I2C1": ["I2C1_EV", "I2C1_ER"],
    "PKCAU": ["PKCAU"],
    "PMU": ["PMU", "VLVDF"],
    "QSPI": ["QSPI"],
    "RCU": ["RCU"],
    "RTC": ["TAMPER_STAMP", "RTC_WKUP", "RTC_Alarm"],
    "SPI": ["SPI"],
    "TIMER0": ["TIMER0_BRK", "TIMER0_UP", "TIMER0_CMT", "TIMER0_Channel"],
    "TIMER1": ["TIMER1"],
    "TIMER2": ["TIMER2"],
    "TIMER5": ["TIMER5"],
    "TIMER15": ["TIMER15"],
    "TIMER16": ["TIMER16"],
    "TRNG": ["HAU_TRNG"],
    "USART0": ["USART0", "USART0_WKUP"],
    "UART1": ["UART1"],
    "UART2": ["UART2"],
    "WWDGT": ["WWDGT"],
    "WIFI": ["WIFI_TRIGGER", "WIFI_MAC", "WIFI_TX", "WIFI_RX", "LA", "WIFI_WKUP",
             "BLE_WKUP", "PLATFORM_WAKE"] +
            [f"ISO_BT_STAMP{i}" for i in range(8)] +
            ["WIFI_INT", "WIFI_SW_TRIG", "WIFI_FINE_TIMER_TARGET", "WIFI_STAMP_TARGET1",
             "WIFI_STAMP_TARGET2", "WIFI_STAMP_TARGET3", "WIFI_ENCRYPTION_ENGINE", "WIFI_SLEEP_MODE",
             "WIFI_HALF_SLOT", "WIFI_FIFO_ACTIVITY", "WIFI_ERROR", "WIFI_FREQ_SELECT"],
}

BSD_NOTE = (
    "\nRegister and field definitions are derived from the register macros of the\n"
    "GD32VW55x Standard Peripheral Library headers (gd32vw55x_*.h, Copyright (c)\n"
    "GigaDevice Semiconductor Inc., BSD-3-Clause), base addresses and the IRQn\n"
    "table from gd32vw55x.h (Apache-2.0). The library sources themselves are not\n"
    "redistributed here; see NOTICE.\n"
)


@dataclass
class Field:
    name: str
    lsb: int
    width: int
    desc: str = ""


@dataclass
class Register:
    macro: str           # full name in the header, e.g. ADC_STAT
    offset: int
    desc: str
    fields: list = field(default_factory=list)


def sub(parent, tag, text=None):
    e = ET.SubElement(parent, tag)
    if text is not None:
        e.text = str(text)
    return e


def parse_int(tok):
    return int(tok, 16) if tok.lower().startswith("0x") else int(tok)


def core_bases(core_path):
    """<NAME>_BASE bases from gd32vw55x.h, resolved (same expressions as the SDK)."""
    env = {}
    for line in core_path.read_text(errors="replace").splitlines():
        s = line.strip()
        m = re.match(r"#define\s+(\w+_BASE)\s+\((?:\(uint32_t\))?(0x[0-9A-Fa-f]+)U?\)", s)
        if m:
            env[m.group(1)] = int(m.group(2), 16)
            continue
        m = re.match(r"#define\s+(\w+_BASE)\s+\((\w+_BASE)\s*\+\s*(0x[0-9A-Fa-f]+)U?\)", s)
        if m and m.group(2) in env:
            env[m.group(1)] = env[m.group(2)] + int(m.group(3), 16)
    return env


def irq_table(core_path):
    """IRQn_Type de gd32vw55x.h : nom (sans _IRQn) -> (valeur, description)."""
    txt = core_path.read_text(errors="replace")
    m = re.search(r"typedef enum IRQn\s*\{(.*?)\}\s*IRQn_Type;", txt, re.S)
    if not m:
        raise SystemExit(f"IRQn_Type not found in {core_path}")
    out = {}
    for name, val, desc in re.findall(r"(\w+)_IRQn\s*=\s*(\d+),\s*/\*!<\s*(.*?)\s*\*/", m.group(1)):
        out[name] = (int(val), desc)
    return out


def comment_of(line):
    m = re.search(r"/\*!\s*(.*?)\s*\*/", line)
    return m.group(1).strip() if m else ""


def parse_header(path, group, env, report):
    """Extract registers and fields from an SPL header. Returns (instance_bases, registers).

    instance_bases : {instance name defined in the header: resolved base}
    registers : [Register] with full macro name (e.g. TIMER_CTL0), offset from the group base.
    """
    text = path.read_text(errors="replace")
    lines = text.splitlines()

    # Bases defined in the header: `#define ADC ADC_BASE`, `#define TIMER0 (TIMER_BASE + 0x...)`.
    local = dict(env)
    inst_bases = {}
    for line in lines:
        s = line.strip()
        m = re.match(r"#define\s+(\w+)\s+\(?((?:\w+_BASE|\w+)(?:\s*\+\s*0x[0-9A-Fa-f]+U?)?)\)?\s*(?:/\*!|$)", s)
        if not m or m.group(1) in local:
            continue
        name, expr = m.groups()
        mm = re.match(r"^(\w+_BASE|\w+)(?:\s*\+\s*(0x[0-9A-Fa-f]+)U?)?$", expr)
        if not mm:
            continue
        base_sym, off = mm.group(1), mm.group(2)
        val = local.get(base_sym)
        if val is None and base_sym == group:
            continue  # group symbol defined further down in the file
        if val is not None:
            v = val + (int(off, 16) if off else 0)
            local[name] = v
            inst_bases[name] = v
    # The group symbol (e.g. ADC) is its *_BASE base (QSPI_REG_BASE for QSPI).
    gbase = local.get(group + "_BASE") or local.get(group)
    if gbase is None:
        raise SystemExit(f"{path.name}: group {group} base not found")

    regs = {}
    deferred = []  # (macro, offset or None, description, indexed)
    for line in lines:
        s = line.strip()
        m = re.match(r"#define\s+(\w+)(?:\((\w+)\))?\s+REG32\((.*)\)\s*(?:/\*!.*)?$", s)
        if not m:
            continue
        name, param, expr = m.groups()
        if name.endswith("_REG_VAL") or name == "RCU_REG_VAL":
            continue
        desc = comment_of(line)
        e = expr.strip()
        if param is None:
            # Forms: `GROUP + 0xXXU`, `(GROUP) + 0xXXU`
            mm = re.match(r"^\(?(\w+)\)?\s*\+\s*(0x[0-9A-Fa-f]+)U?$", e)
            if mm and mm.group(1) == group:
                regs[name] = Register(name, int(mm.group(2), 16), desc)
                continue
            raise SystemExit(f"{path.name}:{name}: unrecognised REG32 form: {e}")
        # Parameterised.
        mm = re.match(r"^\(\w+\)\s*\+\s*(0x[0-9A-Fa-f]+)U?$", e)  # (gpiox)/(timerx)/...: register per instance
        if mm:
            regs[name] = Register(name, int(mm.group(1), 16), desc)
            continue
        # Indexed: DMA_CHCTL(channel) (alias of the explicit registers, ignored),
        # CAU_GCMCCMCTXSx(x), HAU_CTXS(regval).
        if name.startswith("DMA_CH") and "channel" in e:
            continue
        deferred.append((name, e, desc))
    for name, e, desc in deferred:
        hit = [n for n, _ in EXPANDED_REGS if name == n]
        if not hit:
            raise SystemExit(f"{path.name}:{name}: unhandled parameterised register (see EXPANDED_REGS): {e}")
        count = dict(EXPANDED_REGS)[name]
        mm = re.match(r"^(\w+)\s*\+\s*(0x[0-9A-Fa-f]+)U?\s*\+\s*(?:4U|0x04U)\s*\*\s*\(\w+\)$", e)
        if not mm:
            raise SystemExit(f"{path.name}:{name}: unrecognised indexed form: {e}")
        base = int(mm.group(2), 16)
        stem = name.rstrip("x") if name.endswith("x") else name
        for i in range(count):
            regs[f"{stem}{i}"] = Register(f"{stem}{i}", base + 4 * i, desc.replace(" register x", f" register {i}").replace("regval", str(i)))
    if group + "_BASE" in local:
        inst_bases.setdefault(group, local[group + "_BASE"])

    # Dynamically resolved templates.
    templates = dict(TEMPLATE_REGS)
    if templates.get("FMC_WFT") is None:
        wft = sorted((r for r in regs if re.fullmatch(r"FMC_WFT\d+", r)),
                     key=lambda r: int(r.split("FMC_WFT")[1]))
        templates["FMC_WFT"] = wft

    def add_field(reg_macro, fname, lsb, width, desc):
        r = regs[reg_macro]
        for f in r.fields:
            if f.lsb < lsb + width and lsb < f.lsb + f.width:
                report.append(f"overlap skipped: {reg_macro}.{fname} ({lsb}..{lsb + width - 1})")
                return
        r.fields.append(Field(fname, lsb, width, desc))

    for line in lines:
        s = line.strip()
        m = re.match(r"#define\s+(\w+)\s+BIT\((\d+)\)", s)
        if m:
            full, lsb, width = m.group(1), int(m.group(2)), 1
        else:
            m = re.match(r"#define\s+(\w+)\s+BITS\((\d+),(\d+)\)", s)
            if not m:
                continue
            full = m.group(1)
            lsb, width = int(m.group(2)), int(m.group(3)) - int(m.group(2)) + 1
        if full in SKIP_BITS or full.startswith(group + "_PIN_"):
            continue
        desc = comment_of(line)
        cand = [r for r in regs if full.startswith(r + "_")]
        if cand:
            r = max(cand, key=len)
            add_field(r, full[len(r) + 1:].lower(), lsb, width, desc)
            continue
        tcand = [t for t in templates if full.startswith(t + "_")]
        if tcand:
            t = max(tcand, key=len)
            fname = full[len(t) + 1:].lower()
            targets = templates[t]
            if targets is None:
                raise SystemExit(f"{path.name}:{full}: unresolved template {t}")
            for r in targets:
                if r not in regs:
                    raise SystemExit(f"{path.name}:{full}: template register {r} missing from the header")
                add_field(r, fname, lsb, width, desc)
            continue
        raise SystemExit(f"{path.name}:{full}: field without a matching register (see TEMPLATE_REGS/SKIP_BITS)")

    return inst_bases, sorted(regs.values(), key=lambda r: r.offset)


def timer32_variant(regs):
    """Registres TIMER en vue 32 bits (TIMER1) : CNT16->CNT32 (0..31), idem CAR/CHxCV.

    The header's *32 fields are dropped by the overlap check in favour of the
    *16 ones (file order); this variant restores them at full width.
    """
    out = copy.deepcopy(regs)
    wide = {"TIMER_CNT": "cnt32", "TIMER_CAR": "carl32",
            "TIMER_CH0CV": "ch0val32", "TIMER_CH1CV": "ch1val32",
            "TIMER_CH2CV": "ch2val32", "TIMER_CH3CV": "ch3val32"}
    for r in out:
        if r.macro in wide:
            r.fields = [Field(wide[r.macro], 0, 32, f.desc) for f in r.fields]
    return out


def build_register(parent, r, group, report):
    reg = sub(parent, "register")
    short = r.macro[len(group) + 1:] if r.macro.startswith(group + "_") else r.macro
    sub(reg, "name", short.lower())
    sub(reg, "description", r.desc or f"{short.lower()} register")
    sub(reg, "addressOffset", f"0x{r.offset:03X}")
    if r.fields:
        fs = sub(reg, "fields")
        for f in sorted(r.fields, key=lambda f: f.lsb):
            fe = sub(fs, "field")
            sub(fe, "name", f.name.lower())
            if f.desc:
                sub(fe, "description", f.desc[0].upper() + f.desc[1:])
            sub(fe, "lsb", f.lsb)
            sub(fe, "msb", f.lsb + f.width - 1)
            sub(fe, "access", "read-write")
    return reg


def build_peripheral(parent, name, desc, base, block_size, regs, group, derived_from, irqs, report):
    p = ET.SubElement(parent, "peripheral")
    if derived_from:
        p.set("derivedFrom", derived_from)
    sub(p, "name", name)
    sub(p, "description", desc)
    sub(p, "baseAddress", f"0x{base:08X}")
    ab = sub(p, "addressBlock")
    sub(ab, "offset", 0)
    sub(ab, "size", f"0x{block_size:X}")
    sub(ab, "usage", "registers")
    if irqs:
        # CMSIS-SVD : <interrupt> est un enfant direct de <peripheral> (pas de
        # wrapper <interrupts>, which svd-parser would silently ignore).
        for irq_name, value, idesc in irqs:
            ie = sub(p, "interrupt")
            sub(ie, "name", irq_name)
            sub(ie, "description", idesc or f"{irq_name} interrupt")
            sub(ie, "value", value)
    if regs is not None:
        rs = sub(p, "registers")
        for r in regs:
            build_register(rs, r, group, report)
    return p


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sdk = Path(sys.argv[1])
    inc = sdk / "Firmware/GD32VW55x_standard_peripheral/Include"
    core = sdk / "Firmware/GD32VW55x_standard_peripheral/gd32vw55x.h"
    if not inc.is_dir() or not core.is_file():
        sys.exit(f"SDK not found: {sdk} (expected Firmware/GD32VW55x_standard_peripheral/Include)")
    env = core_bases(core)
    irqs_all = irq_table(core)
    report = []

    dev = ET.Element("device", {"schemaVersion": "1.1", f"{{http://www.w3.org/2001/XMLSchema-instance}}noNamespaceSchemaLocation": "CMSIS-SVD.xsd"})
    sub(dev, "vendor", "GigaDevice Semiconductor Inc.")
    sub(dev, "vendorID", "gigadevice")
    sub(dev, "name", "GD32VW553")
    sub(dev, "version", "1.0")
    sub(dev, "description", "GD32VW553xx RISC-V Wi-Fi/BLE microcontroller (generated from the GD32VW55x firmware library headers)")
    lic = sub(dev, "licenseText", "Register definitions derived from GigaDevice register headers; see NOTICE." + BSD_NOTE)
    sub(dev, "addressUnitBits", 8)
    sub(dev, "width", 32)
    sub(dev, "size", 32)
    sub(dev, "access", "read-write")
    sub(dev, "resetValue", "0x00000000")
    sub(dev, "resetMask", "0xFFFFFFFF")
    periphs_el = sub(dev, "peripherals")

    entries = []  # (base, name, peripheral_element_args...)
    seen_irqs = {}
    for hdr, group, instances, defining, desc in PERIPHS:
        if defining is None:  # WIFI: no SPL header
            for iname, base in instances:
                irqs = []
                for n in IRQ_MAP.get(iname, []):
                    if n not in irqs_all:
                        raise SystemExit(f"IRQ {n} missing from gd32vw55x.h")
                    v, d = irqs_all[n]
                    irqs.append((n, v, d))
                entries.append((base, iname, desc, base, BLOCK_SIZES.get(iname, DEFAULT_BLOCK), None, group, None, irqs))
            continue
        path = inc / hdr
        if not path.is_file():
            raise SystemExit(f"Missing header: {path}")
        inst_bases, regs = parse_header(path, group, env, report)
        for iname, expected in instances:
            got = inst_bases.get(iname)
            if got is None:
                # The instance may be the group symbol itself (ADC, SPI, ...).
                got = inst_bases.get(group) if iname == group else None
            if got != expected:
                raise SystemExit(f"{iname} : base {got} dans {hdr}, attendu 0x{expected:08X} "
                                 f"(SDK changed? fix PERIPHS in tools/sdk2svd.py)")
            irqs = []
            for n in IRQ_MAP.get(iname, []):
                if n not in irqs_all:
                    raise SystemExit(f"IRQ {n} missing from gd32vw55x.h")
                v, d = irqs_all[n]
                irqs.append((n, v, d))
                if n in seen_irqs and seen_irqs[n] != (iname, v):
                    report.append(f"shared IRQ {n}={v}: {seen_irqs[n][0]} and {iname}")
                seen_irqs[n] = (iname, v)
            # TIMER: TIMER1 is the only 32-bit counter (CNT32/CARL32 comments in
            # gd32vw55x_timer.h); it defines its block, TIMER0 defines the 16-bit
            # block that TIMER2/5/15/16 derive from. See timer32_variant().
            if group == "TIMER":
                if iname == "TIMER1":
                    entries.append((expected, iname, desc, expected, BLOCK_SIZES.get(iname, DEFAULT_BLOCK),
                                    timer32_variant(regs), group, None, irqs))
                elif iname == "TIMER0":
                    entries.append((expected, iname, desc, expected, BLOCK_SIZES.get(iname, DEFAULT_BLOCK),
                                    regs, group, None, irqs))
                else:
                    entries.append((expected, iname, desc, expected, BLOCK_SIZES.get(iname, DEFAULT_BLOCK),
                                    None, group, "TIMER0", irqs))
                continue
            is_def = iname == defining
            entries.append((expected, iname, desc, expected, BLOCK_SIZES.get(iname, DEFAULT_BLOCK),
                            regs if is_def else None, group, None if is_def else defining, irqs))
        nfields = sum(len(r.fields) for r in regs)
        print(f"{group:8s} {len(regs):3d} registers, {nfields:4d} fields (instances: "
              + ", ".join(n for n, _ in instances) + ")")

    # Every gd32vw55x.h IRQ must be assigned (including via WIFI).
    mapped = {n for names in IRQ_MAP.values() for n in names}
    unmapped = sorted(set(irqs_all) - mapped)
    if unmapped:
        raise SystemExit(f"unassigned IRQs (complete IRQ_MAP): {unmapped} "
                         f"{[irqs_all[u] for u in unmapped]}")
    unknown = sorted(mapped - set(irqs_all))
    if unknown:
        raise SystemExit(f"assigned IRQs missing from gd32vw55x.h: {unknown}")

    for base, iname, desc, b, block, regs, group, derived, irqs in sorted(entries):
        build_peripheral(periphs_el, iname, desc, b, block, regs, group, derived, irqs, report)

    tree = ET.ElementTree(dev)
    ET.indent(tree, space="  ")
    out = ROOT / "svd/gd32vw553-sdk.svd"
    tree.write(out, encoding="utf-8", xml_declaration=True)
    nreg = sum(1 for _ in tree.iter("register"))
    nfld = sum(1 for _ in tree.iter("field"))
    nirq = len(irqs_all)
    print(f"wrote {out.relative_to(ROOT)}; {len(entries)} peripherals, {nreg} registers, "
          f"{nfld} fields, {nirq} named interrupts (IRQn_Type)")
    for line in report:
        print("  warning:", line)


if __name__ == "__main__":
    main()
