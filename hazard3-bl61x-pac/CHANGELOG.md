# Changelog

## 0.1.0
- SVD complété depuis le bouffalo_sdk (GLB, HBN, PDS, AON, CCI, MCU_MISC, TZC, TIMER, PWM, ...), table des IRQ.
- Squelette de la PAC : carte mémoire (datasheet v2.5), features `bl616` / `bl618`,
  pipeline `generate.sh` (svdtools + svd2rust + form).
- PAC générée avec svd2rust 0.37.1, auto-reexports invalides corrigés par
  `tools/fix_self_reexports.py`.
- Runtime `riscv-rt` 0.18 / `riscv` 0.16.1, builds release `bl616` / `bl618` validés.
