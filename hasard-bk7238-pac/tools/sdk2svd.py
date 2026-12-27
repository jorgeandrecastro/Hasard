#!/usr/bin/env python3
"""Generates svd/bk7238-sdk.svd from the Beken SDK headers (BK7238 view).

Input: a clone of the Beken FreeRTOS SDK release (beken378 tree, 3.0.x).
Output: svd/bk7238-sdk.svd (peripherals, registers, fields, IRQ/FIQ lines)

The 32-bit core of the BK7238 is a Thumb-capable core of an older
generation (classic exception vectors, per-mode stacks, no NVIC-style
controller): there is no Rust runtime crate for it, so this PAC carries
register definitions only (see README.md). The SDK sources themselves are
not redistributed here
(local clones live in the git-ignored third_party/ only, see NOTICE): only
register facts (offsets, bit positions) and names from the public headers
end up in the SVD.

Header format (beken378/driver/...): each peripheral header defines a
*_BASE address, register addresses as (BASE + n * 4), then the fields of a
register as *_POSI/*_MASK pairs and/or single-bit (1 << n) defines, in the
section following the register define. Conditional compilation selects the
SoC view: this generator evaluates the conditionals for CFG_SOC_NAME =
SOC_BK7238 (values from beken378/app/config/sys_config_bk7238.h), then
extracts registers/fields section by section.

Adaptations (fix them here rather than in the generated SVD):
- fields defined once and shared by several registers are expanded through
  TEMPLATES (UART1/UART2 register pairs handled by section runs; GCFG_*
  GPIO config fields to every GPIO pin register; GDMA_X_* channel-0 fields
  to the six GDMA channels; PWM group fields are macro-indexed by channel
  and expanded by pwm_fields());
- CALENDAR sits inside the SYS_CTRL address range (offsets 0x55.. of the
  system-control base); it is its own peripheral at SYS_CTRL + 0x154;
- fixed-value defines (reset/power words, GPIO wakeup enums, ...) are not
  fields: they are skipped by SKIP_PATTERNS/SKIP_NAMES (every skipped
  candidate is reported on stderr for review);
- macro-indexed register/field defines (function-like macros) are skipped
  and reported, except the PWM/timer aliases documented in pwm_fields()
  and the timer period registers, which alias the TIMERx_CNT registers
  (REG_TIMERCTLA_PERIOD_ADDR(n) == TIMERn_CNT for n = 0..2, idem B/3..5);
- field access/reset are not in the headers: fields are read-write, no
  reset value (SVD default 0), same limitation as the GD32VW553 PAC.

Usage: tools/sdk2svd.py /path/to/beken_freertos_sdk_release
"""
import re
import sys
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
XS = "http://www.w3.org/2001/XMLSchema-instance"
ET.register_namespace("xs", XS)

# SoC ids (beken378/app/config/sys_config_bk7238.h, section 6).
SOC_IDS = {
    "SOC_BK7231": 1, "SOC_BK7231U": 2, "SOC_BK7221U": 3, "SOC_BK7271": 4,
    "SOC_BK7231N": 5, "SOC_BK7236": 6, "SOC_BK7238": 7, "SOC_BK7252N": 8,
    "SOC_PLATFORM": 1, "FPGA_PLATFORM": 0,
}

# (name, header relative to beken378/driver, base, base define(s),
#  register-name regex, strip prefix for SVD short names, description,
#  derived-from instance or None, instances sharing the defining block)
# The base define is asserted against the header during generation.
PERIPHS = [
    ("SYS_CTRL", "sys_ctrl/sys_ctrl.h", 0x0080_0000, ["SCTRL_BASE"],
     r"SCTRL_\w+", "SCTRL_", "System control (clocks, power, analog, eFuse)", None, []),
    ("CALENDAR", "calendar/calendar.h", 0x0080_0154, ["CALENDAR_ADDR_BASE"],
     r"CAL_\w+", "CAL_", "Calendar / RTC registers inside the SYS_CTRL range", None, []),
    ("ICU", "icu/icu.h", 0x0080_2000, ["ICU_BASE"],
     r"ICU_\w+", "ICU_", "Interrupt and clock/power control", None, []),
    ("UART1", "uart/uart.h", 0x0080_2100, ["UART1_BASE_ADDR"],
     r"REG_UART1_\w+", "REG_UART1_", "Universal asynchronous receiver/transmitter 1 (flash download)", None,
     [("UART2", 0x0080_2200)]),
    ("I2C1", "i2c/i2c1.h", 0x0080_2300, ["I2C1_BASE_ADDR"],
     r"REG_I2C1_\w+", "REG_I2C1_", "Inter-integrated circuit bus 1", None, []),
    ("IRDA", "irda/irda.h", 0x0080_2400, ["IRDA_BASE"],
     r"IRDA_\w+|RX_FIFO_DOUT", "", "Infrared data association receiver", None, []),
    ("TRNG", "irda/irda.h", 0x0080_2480, ["TRNG_BASE"],
     r"TRNG_\w+", "TRNG_", "True random number generator", None, []),
    ("I2C2", "i2c/i2c2.h", 0x0080_2600, ["I2C2_BASE_ADDR"],
     r"REG_I2C2_\w+", "REG_I2C2_", "Inter-integrated circuit bus 2", None, []),
    ("SPI", "spi/spi_bk7231n.h", 0x0080_2700, ["SPI_BASE"],
     r"SPI_(CTRL|CONFIG|STAT|DAT)", "SPI_", "Serial peripheral interface (master/slave)", None, []),
    ("GPIO", "gpio/gpio.h", 0x0080_2800, ["GPIO_BASE_ADDR"],
     r"REG_GPIO_\w+", "REG_", "General-purpose input/output and pin configuration", None, []),
    ("WDT", "wdt/wdt.h", 0x0080_2900, ["WDT_BASE"],
     r"WDT_CTRL_REG", "WDT_", "Watchdog timer", None, []),
    ("TIMER", "pwm/bk_timer.h", 0x0080_2A00, ["PWM_NEW_BASE"],
     r"TIMER\d+_(CNT|READ_VALUE)|TIMER\d+_\d+_(CTL|READ_CTL)", "TIMER_",
     "General-purpose timers 0-5 (two groups of three)", None, []),
    ("PWM", "pwm/pwm_bk7231n.h", 0x0080_2B00, ["REG_PWM_BASE_ADDR"],
     r"__PWM_EXPANDED__", "", "Pulse-width modulation, 3 groups of 2 channels", None, []),
    ("SARADC", "saradc/saradc_bk7238.h", 0x0080_2C00, ["SARADC_BASE"],
     r"SARADC_ADC_\w+", "SARADC_ADC_", "Auxiliary 10-bit SAR ADC", None, []),
    ("FLASH", "flash/flash.h", 0x0080_3000, ["FLASH_BASE"],
     r"REG_FLASH_\w+", "REG_FLASH_", "Serial flash controller", None, []),
    ("SPIDMA", "spidma/spidma.h", 0x0080_8000, ["SPI_DMA_BASE"],
     r"SPI_DMA_REG\w*", "SPI_DMA_", "SPI DMA / FIFO engine", None, []),
    ("GDMA", "general_dma/general_dma.h", 0x0080_9000, ["GENER_DMA_BASE"],
     r"GENER_DMA\w*", "GENER_", "General-purpose DMA, 6 channels", None, []),
    ("QSPI", "qspi/qspi.h", 0x0080_D000, ["QSPI_BASE"],
     r"REG_QSPI_\w+|QSPI_(CTRL|DCACHE_\w+)", "REG_QSPI_",
     "QSPI / GE flash and display cache controller", None, []),
]

# Interrupt lines for BK7238 (intc_pub.h, BK7231N/BK7238 branch): (name, value).
IRQ_MAP = {
    "UART1": [("UART1", 0)],
    "UART2": [("UART2", 1)],
    "I2C1": [("I2C1", 2)],
    "IRDA": [("IRDA", 3)],
    "I2C2": [("I2C2", 5)],
    "SPI": [("SPI", 6)],
    "GPIO": [("GPIO", 7)],
    "TIMER": [("TIMER", 8)],
    "PWM": [("PWM", 9)],
    "SARADC": [("SARADC", 11)],
    "GDMA": [("GENERDMA", 15)],
    # Remaining lines have no register block in this PAC (SDIO/SEC/LA blocks
    # and all FIQ radio/misc sources): attached to ICU, the block the SDK
    # intc driver actually programs for IRQ routing.
    "ICU": [("SDIO", 12), ("SEC", 13), ("LA", 14),
            ("MODEM", 16), ("MAC_TX_RX_TIMER", 17), ("MAC_TX_RX_MISC", 18),
            ("MAC_RX_TRIGGER", 19), ("MAC_TX_TRIGGER", 20),
            ("MAC_PROT_TRIGGER", 21), ("MAC_GENERAL", 22), ("MAC_WAKEUP", 26),
            ("DPLL_UNLOCK", 28), ("BTDM", 29), ("BLE", 30), ("BT", 31)],
}

# Defines matching these patterns are values/words, not fields.
SKIP_PATTERNS = [re.compile(p) for p in (
    r"_(WORD|FLAG|MAGIC)$", r"_KEY_\d", r"^DCO_CNTI_\d", r"^MODE_(STD|DUAL|QUAD)$",
    r"^FLASH_OPCODE", r"GPIO_WAKEUP_(ENABLE_FLAG|TYPE_\w+_EDGE)$",
    r"^VDD_1_DOT", r"^VDD_0_DOT", r"^PERIAL_MODE_\d$", r"_INDEX_\d$",
)]
SKIP_NAMES = {
    # Register-address aliases, not registers.
    "REG_GPIO_CFG_BASE_ADDR",
    # SYS_CTRL fixed power/reset words and enum values evaluated as powers of two.
    "PERI_CLK_26M_XTAL",
    "SLEEP_MODE_CFG_NORMAL_VOL_WORD", "MAC_PWD", "MODEM_PWD", "MAC_PWU", "MODEM_PWU",
    "BLE_PWD", "BLE_PWU", "MEM_PWD", "MEM_PWU", "DSP_PWD", "DSP_PWU",
    "LPO_SRC_ROSC", "LPO_SRC_32K_XTAL", "LPO_SRC_32K_DIV",
    "PWM_CLK_LPO", "PWM_CLK_PCLK",
    "GPIO_MODUL_NONE", "BLOCK_EN_VALID_MASK", "IRDA_KEY_HTIMER_CHNAL",
    "GDMA_PRIO_FIXED", "GDMA_DATA_WIDTH_8BIT", "GDMA_DATA_WIDTH_16BIT", "GDMA_DATA_WIDTH_32BIT",
    "INT_MASK_EN",
}

NOTE = (
    "\nRegister and field definitions are derived from the register macros of the\n"
    "Beken BK7238 SDK headers (beken378/driver, FreeRTOS SDK release 3.0.x).\n"
    "The SDK sources themselves are not redistributed here; see NOTICE.\n"
)


@dataclass
class Field:
    name: str
    lsb: int
    width: int


@dataclass
class Register:
    macro: str
    offset: int
    fields: list = field(default_factory=list)


# --------------------------------------------------------------------------
# Minimal C-preprocessor conditional evaluation for CFG_SOC_NAME = BK7238
# --------------------------------------------------------------------------

def clean(line):
    line = re.sub(r"/\*.*?\*/", " ", line)
    line = re.sub(r"//.*", " ", line)
    return line.strip()


def load_config_env(path):
    """Numeric #defines of sys_config_bk7238.h (single-value defines only)."""
    env = dict(SOC_IDS)
    defined = set(env)
    for raw in path.read_text(errors="replace").splitlines():
        s = clean(raw)
        m = re.match(r"#define\s+(\w+)(?:\([^)]*\))?\s*(.*)$", s)
        if m and "(" not in m.group(1):
            name, val = m.group(1), m.group(2).strip()
            if val and re.fullmatch(r"0[xX][0-9A-Fa-f]+[uUlL]*|\d+[uUlL]*|\w+", val):
                v = eval_int(val, env)
                if v is not None:
                    env[name] = v
            defined.add(name)
    env["CFG_SOC_NAME"] = SOC_IDS["SOC_BK7238"]
    env["CFG_RUNNING_PLATFORM"] = SOC_IDS["SOC_PLATFORM"]
    return env, defined


NUM_OR_ID = re.compile(r"0[xX][0-9A-Fa-f]+[uUlL]*|\d+[uUlL]*|[A-Za-z_]\w*")


def _subst(expr, env, missing):
    def repl(m):
        tok = m.group(0)
        if tok[0].isdigit():
            return tok.rstrip("uUlL") if not tok.lower().startswith("0x") else re.sub(r"[uUlL]+$", "", tok)
        return str(env[tok]) if tok in env else missing(tok)
    return NUM_OR_ID.sub(repl, expr)


def eval_int(expr, env):
    """Evaluate a simple integer C expression, or return None."""
    e = expr.strip()
    e = re.sub(r"\(\s*(?:volatile\s+)?(?:u?int\d+_t|unsigned\s+long)\s*\*?\s*\)", "", e)
    missing = []
    def repl_missing(name):
        missing.append(name)
        return name
    e = _subst(e, env, repl_missing)
    if missing:
        return None
    try:
        return int(eval(e, {"__builtins__": {}}, {}))
    except Exception:
        return None


def eval_cond(expr, env, defined):
    e = expr.strip()
    e = re.sub(r"defined\s*\(\s*(\w+)\s*\)", lambda m: "1" if m.group(1) in defined else "0", e)
    e = re.sub(r"defined\s+(\w+)", lambda m: "1" if m.group(1) in defined else "0", e)
    e = _subst(e, env, lambda name: "0")
    e = e.replace("&&", " and ").replace("||", " or ")
    e = re.sub(r"!(?!=)", " not ", e)
    try:
        return bool(eval(e, {"__builtins__": {}}, {}))
    except Exception:
        return False


def filtered_lines(path, env, defined_names):
    """Lines surviving BK7238 conditional compilation (macro-expansion free)."""
    out = []
    defined = set(defined_names)
    stack = []  # (parent_active, taken, active)
    active = True
    for raw in path.read_text(errors="replace").splitlines():
        s = clean(raw)
        if s.startswith("#if ") or s == "#if":
            cond = eval_cond(s[3:], env, defined) if active else False
            stack.append([active, active and cond, active and cond])
            active = stack[-1][2]
            continue
        if s.startswith("#ifdef") or s.startswith("#ifndef"):
            neg = s.startswith("#ifndef")
            name = s.split()[-1]
            cond = (name in defined) != neg
            stack.append([active, active and cond, active and cond])
            active = stack[-1][2]
            continue
        if s.startswith("#elif") and stack:
            fr = stack[-1]
            if fr[1] or not fr[0]:
                fr[2] = False
            else:
                fr[2] = eval_cond(s[5:], env, defined)
            fr[1] = fr[1] or fr[2]
            active = fr[2]
            continue
        if s.startswith("#else") and stack:
            fr = stack[-1]
            fr[2] = fr[0] and not fr[1]
            fr[1] = True
            active = fr[2]
            continue
        if s.startswith("#endif") and stack:
            stack.pop()
            active = stack[-1][2] if stack else True
            continue
        if s.startswith("#undef"):
            if active:
                nm = s.split()[-1]
                defined.discard(nm)
                env.pop(nm, None)
            continue
        if not active:
            continue
        out.append(s)
        m = re.match(r"#define\s+(\w+)", s)
        if m:
            defined.add(m.group(1))
    return out


def collect_defines(path, env):
    """Ordered (name, params|None, value-expr, evaluated|None) for active defines."""
    local = dict(env)
    result = []
    for s in filtered_lines(path, env, set(env)):
        m = re.match(r"#define\s+(\w+)(?:\(([^)]*)\))?\s+(.*?)\s*$", s)
        if not m:
            continue
        name, params, expr = m.group(1), m.group(2), m.group(3)
        val = eval_int(expr, local) if params is None else None
        result.append((name, params, expr, val))
        if params is None and val is not None:
            local[name] = val
    return result, local


def is_reg_expr(expr):
    """A register define addresses (SOME_BASE + offset); field masks do not."""
    e = expr.strip()
    return bool(re.fullmatch(r"\(?\s*\(?\s*\w*(?:_BASE|_BASE_ADDR)\s*\)?\s*(?:\+\s*.*)?\)?", e))


# --------------------------------------------------------------------------
# Field extraction (sequential sections, Beken header style)
# --------------------------------------------------------------------------

def is_pow2(v):
    return v is not None and v > 0 and (v & (v - 1)) == 0


def contiguous(mask):
    if mask <= 0:
        return None
    tz = (mask & -mask).bit_length() - 1
    if mask >> tz != (1 << bin(mask).count("1")) - 1:
        return None
    return tz, bin(mask).count("1")


def skip_reason(name, expr, val):
    if name in SKIP_NAMES:
        return "skip-list"
    for p in SKIP_PATTERNS:
        if p.search(name):
            return "skip-pattern"
    if "|" in expr:
        return "combined-expression"
    return None


def section_fields(defs, report, group, reg_shorts=()):
    """Fields from one section: POSI/MASK pairs, MASK-only, single bits."""
    by_name = {}
    for name, params, expr, val in defs:
        if params is None and name not in by_name:
            by_name[name] = (expr, val)
    fields = []

    def add(name, lsb, width):
        if lsb < 0 or width <= 0 or lsb + width > 32:
            report.append(f"{group}: field {name} out of range ({lsb},{width}) skipped")
            return
        for f in fields:
            if f.lsb < lsb + width and lsb < f.lsb + f.width:
                report.append(f"{group}: overlapping field {name} ({lsb}..{lsb+width-1}) skipped")
                return
            if f.name == name:
                report.append(f"{group}: duplicate field {name} skipped")
                return
        fields.append(Field(name, lsb, width))

    used = set()
    # 1. *_POSI/_POS + *_MASK pairs, any order.
    for name, (expr, val) in by_name.items():
        stem = None
        for suf in ("_POSI", "_POS"):
            if name.endswith(suf):
                stem = name[: -len(suf)]
        if stem is None or val is None or (stem + "_MASK") not in by_name:
            continue
        mask = by_name[stem + "_MASK"][1]
        if mask is None:
            continue
        used.add(name); used.add(stem + "_MASK")
        add(stem.lower(), val, bin(mask).count("1"))
    # 2. MASK-only with implicit position 0.. (contiguous mask), unless the
    #    stem is the register's own name (whole-register mask define).
    for name, (expr, val) in by_name.items():
        if name in used or not name.endswith("_MASK") or val is None:
            continue
        c = contiguous(val)
        if c is None:
            continue
        stem = name[: -len("_MASK")]
        if stem.lower() in reg_shorts or stem in SKIP_NAMES:
            report.append(f"{group}: whole-register mask {name} skipped")
            continue
        why = skip_reason(name, expr, val)
        if why:
            report.append(f"{group}: {name} skipped ({why})")
            continue
        used.add(name)
        add(stem.lower(), c[0], c[1])
    # 3. Single-bit defines.
    for name, (expr, val) in by_name.items():
        if name in used or not is_pow2(val):
            continue
        if name.endswith(("_MASK", "_POSI", "_POS")):
            continue
        why = skip_reason(name, expr, val)
        if why:
            report.append(f"{group}: {name} skipped ({why})")
            continue
        add(name.lower(), val.bit_length() - 1, 1)
    return fields


# Templates: field names collected in TEMPLATE_POOLS are expanded in a
# post-pass to every register whose short name matches the rule.
GDMA_CONF_FIELDS = {
    "gdma_x_dma_en", "gdma_x_fin_inten", "gdma_x_hfin_inten", "gdma_x_repeat_mode",
    "gdma_x_srcdata_width", "gdma_x_dstdata_width", "gdma_x_srcaddr_inc",
    "gdma_x_dstaddr_inc", "gdma_x_srcaddr_loop", "gdma_x_dstaddr_loop",
    "gdma_x_chnl_prio", "gdma_x_trans_len",
}
GDMA_CNTS_FIELDS = {"gdma_x_remain_len", "gdma_x_fin_cnt", "gdma_x_hfin_cnt"}
GDMA_MUX_FIELDS = {"gdma_x_src_req", "gdma_x_dst_req"}


def template_match(group, fname, rshort):
    if group == "GPIO" and fname.startswith("gcfg_"):
        return re.fullmatch(r"gpio_\d+_config", rshort) is not None
    if group == "GDMA" and fname in GDMA_CONF_FIELDS:
        return re.fullmatch(r"dma\d+_reg[0-9a-f]+_conf", rshort) is not None
    if group == "GDMA" and fname in GDMA_CNTS_FIELDS:
        return rshort.endswith("_int_cnts")
    if group == "GDMA" and fname in GDMA_MUX_FIELDS:
        return rshort.endswith("_mux_reqs")
    return False


def template_wanted(group, fname):
    if group == "GPIO" and fname.startswith("gcfg_"):
        return True
    if group == "GDMA" and fname in (GDMA_CONF_FIELDS | GDMA_CNTS_FIELDS | GDMA_MUX_FIELDS):
        return True
    return False


def pwm_fields():
    """Fields of one REG_PWM_GROUP_CTRL macro row (channels x = 0,1)."""
    out = []
    for c in (0, 1):
        b = 8 * c
        out += [Field(f"mode{c}", b, 3), Field(f"pwm_enable{c}", b + 3, 1),
                Field(f"pwm_int_enable{c}", b + 4, 1), Field(f"pwm_stop{c}", b + 5, 1),
                Field(f"pwm_int_level{c}", b + 6, 1), Field(f"pwm_cfg_updata{c}", b + 7, 1),
                Field(f"pwm_int_stat{c}", 30 + c, 1)]
    out += [Field("pwm_pre_div", 16, 8), Field("pwm_group_mode", 24, 1),
            Field("pwm_group_mode_enable", 25, 1)]
    return out


def parse_header(path, entry, env, report):
    name, _hdr, base, base_defines, reg_re, strip, _desc, _der, _inst = entry
    if name == "TIMER":
        # PWM_NEW_BASE is defined in pwm.h, included by bk_timer.h.
        extra, _l = collect_defines(path.parent / "pwm.h", env)
        env = dict(env)
        for n, p, _e, v in extra:
            if p is None and v is not None:
                env[n] = v
    defs, local = collect_defines(path, env)
    for bd in base_defines:
        if bd in local and local[bd] != base:
            if name == "CALENDAR":
                continue  # CALENDAR_ADDR_BASE is the SYS_CTRL base; offset checked below
            raise SystemExit(f"{path.name}: {bd} = 0x{local[bd]:08X}, expected 0x{base:08X}")
    if name == "CALENDAR":
        cb = local.get("CALENDAR_ADDR_BASE")
        if cb is None or cb + 0x55 * 4 != base:
            raise SystemExit(f"calendar.h: CALENDAR_ADDR_BASE + 0x154 != 0x{base:08X}")

    reg_pat = re.compile(reg_re)
    regs = {}
    template_pool = {}
    if name == "PWM":
        # Macro-indexed groups: REG_PWM_GROUP_ADDR(x), stride 0x40, 3 groups.
        layout = [("ctrl", 0x00), ("pwm0_t1", 0x01), ("pwm0_t2", 0x02),
                  ("pwm0_t3", 0x03), ("pwm0_t4", 0x04), ("pwm1_t1", 0x05),
                  ("pwm1_t2", 0x06), ("pwm1_t3", 0x07), ("pwm1_t4", 0x08),
                  ("cpu", 0x09), ("pwm0_rd_data", 0x0A), ("pwm1_rd_data", 0x0B)]
        for g in range(3):
            for short, word in layout:
                macro = f"PWM{g}_{short.upper()}"
                r = Register(macro, g * 0x40 + word * 4)
                if short == "ctrl":
                    r.fields = pwm_fields()
                regs[macro] = r
        return sorted(regs.values(), key=lambda r: r.offset)

    # Sequential sections: a run of register defines followed by field defines.
    sections = []
    current = []
    for d in defs:
        dname, params, expr, val = d
        if params is None and dname.endswith(("_BASE", "_BASE_ADDR")) and val is not None and val != base and current:
            # Another peripheral's base in the same header (e.g. TRNG in
            # irda.h): close the section. Aliases of this base do not split.
            sections.append(current); current = [d]
            continue
        if params is None and reg_pat.fullmatch(dname) and val is not None and is_reg_expr(expr):
            off = val - base
            if off < 0:
                continue
            if current and any(x[2] for x in current):
                sections.append(current); current = []
            current.append(d)
        elif current:
            current.append(d)
    if current:
        sections.append(current)

    for section in sections:
        reg_defs = [d for d in section
                    if d[1] is None and reg_pat.fullmatch(d[0]) and d[3] is not None and d[3] >= base
                    and is_reg_expr(d[2])
                    and not d[0].endswith(("_BASE", "_BASE_ADDR")) and d[0] not in SKIP_NAMES]
        if not reg_defs:
            continue
        field_defs = [d for d in section if d not in reg_defs and d[1] is None]
        macro_defs = [d[0] for d in section if d[1] is not None]
        for mname in macro_defs:
            report.append(f"{name}: macro-indexed define {mname} skipped")
        shorts = set()
        for dname, _p, _e, _v in reg_defs:
            sh = dname[len(strip):] if strip and dname.startswith(strip) else dname
            shorts.add(sh.lower()); shorts.add(dname.lower())
        sfields = section_fields(field_defs, report, name, shorts)
        for dname, _p, _e, val in reg_defs:
            off = val - base
            if dname in regs:
                report.append(f"{name}: duplicate register {dname} skipped")
                continue
            short = dname[len(strip):] if strip and dname.startswith(strip) else dname
            r = Register(dname, off)
            r.short = short.lower()
            regs[dname] = r
            r.fields.extend(sfields)
        for f in sfields:
            if template_wanted(name, f.name) and f.name not in template_pool:
                template_pool[f.name] = f
    # Template post-pass: expand pooled fields to every matching register.
    for r in regs.values():
        for f in template_pool.values():
            if template_match(name, f.name, r.short) and all(x.name != f.name for x in r.fields):
                if not any(x.lsb < f.lsb + f.width and f.lsb < x.lsb + x.width for x in r.fields):
                    r.fields.append(f)
    return sorted(regs.values(), key=lambda r: r.offset)


def sub(parent, tag, text=None):
    e = ET.SubElement(parent, tag)
    if text is not None:
        e.text = str(text)
    return e


def build_register(parent, r, group):
    reg = sub(parent, "register")
    short = getattr(r, "short", r.macro.lower())
    if group == "PWM":
        short = r.macro.lower()
    sub(reg, "name", short)
    sub(reg, "description", f"{short} register")
    sub(reg, "addressOffset", f"0x{r.offset:03X}")
    if r.fields:
        fs = sub(reg, "fields")
        for f in sorted(r.fields, key=lambda f: f.lsb):
            fe = sub(fs, "field")
            sub(fe, "name", f.name.lower())
            sub(fe, "lsb", f.lsb)
            sub(fe, "msb", f.lsb + f.width - 1)
            sub(fe, "access", "read-write")
    return reg


def build_peripheral(parent, name, desc, base, block, regs, group, derived, irqs):
    p = ET.SubElement(parent, "peripheral")
    if derived:
        p.set("derivedFrom", derived)
    sub(p, "name", name)
    sub(p, "description", desc)
    sub(p, "baseAddress", f"0x{base:08X}")
    ab = sub(p, "addressBlock")
    sub(ab, "offset", 0)
    sub(ab, "size", f"0x{block:X}")
    sub(ab, "usage", "registers")
    for iname, val in irqs:
        ie = sub(p, "interrupt")
        sub(ie, "name", iname)
        sub(ie, "description", f"{iname} interrupt")
        sub(ie, "value", val)
    if regs is not None:
        rs = sub(p, "registers")
        for r in regs:
            build_register(rs, r, group)
    return p


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sdk = Path(sys.argv[1])
    drv = sdk / "beken378/driver"
    cfg = sdk / "beken378/app/config/sys_config_bk7238.h"
    if not drv.is_dir() or not cfg.is_file():
        sys.exit(f"SDK not found: {sdk} (expected beken378/driver + beken378/app/config/sys_config_bk7238.h)")
    env, _defined = load_config_env(cfg)
    report = []

    dev = ET.Element("device", {"schemaVersion": "1.1",
                                f"{{http://www.w3.org/2001/XMLSchema-instance}}noNamespaceSchemaLocation": "CMSIS-SVD.xsd"})
    sub(dev, "vendor", "Beken Corporation")
    sub(dev, "vendorID", "beken")
    sub(dev, "name", "BK7238")
    sub(dev, "version", "1.0")
    sub(dev, "description", "BK7238 Wi-Fi/BLE microcontroller (generated from the Beken SDK headers)")
    sub(dev, "licenseText", "Register definitions derived from Beken SDK headers; see NOTICE." + NOTE)
    sub(dev, "addressUnitBits", 8)
    sub(dev, "width", 32)
    sub(dev, "size", 32)
    sub(dev, "access", "read-write")
    sub(dev, "resetValue", "0x00000000")
    sub(dev, "resetMask", "0xFFFFFFFF")
    periphs_el = sub(dev, "peripherals")

    entries = []
    cache = {}
    for entry in PERIPHS:
        pname, hdr, base, _bd, _re, _strip, desc, _der, instances = entry
        if hdr not in cache:
            cache[hdr] = parse_header(drv / hdr, entry, env, report)
        regs = cache[hdr]
        # Instances sharing a header define their own registers in the
        # header (UART1/UART2 pairs): only the defining instance carries
        # the register block; others derive from it. Headers parsed for a
        # second instance (IRDA/TRNG) have disjoint register sets, cached
        # per entry name instead.
        if pname in ("TRNG",):
            regs = parse_header(drv / hdr, entry, env, report)
        block = max((r.offset + 4 for r in regs), default=0)
        entries.append((base, pname, desc, block, regs, pname, None, IRQ_MAP.get(pname, [])))
        for iname, ibase in instances:
            entries.append((ibase, iname, desc, block, None, pname, pname, IRQ_MAP.get(iname, [])))
        nfields = sum(len(r.fields) for r in regs)
        print(f"{pname:8s} {len(regs):3d} registers, {nfields:4d} fields")

    for base, pname, desc, block, regs, group, derived, irqs in sorted(entries):
        build_peripheral(periphs_el, pname, desc, base, block, regs, group, derived, irqs)

    tree = ET.ElementTree(dev)
    ET.indent(tree, space="  ")
    out = ROOT / "svd/bk7238-sdk.svd"
    tree.write(out, encoding="utf-8", xml_declaration=True)
    nreg = sum(1 for _ in tree.iter("register"))
    nfld = sum(1 for _ in tree.iter("field"))
    print(f"wrote {out.relative_to(ROOT)}; {len(entries)} peripherals, {nreg} registers, {nfld} fields")
    for line in report:
        print("  report:", line, file=sys.stderr)


if __name__ == "__main__":
    main()
