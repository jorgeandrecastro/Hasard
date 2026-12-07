# Changelog

## 0.1.0
- SVD complété depuis le bouffalo_sdk (GLB, HBN, PDS, AON, CCI, MCU_MISC, TZC, TIMER, PWM, ...), table des IRQ.
- Squelette de la PAC : carte mémoire (datasheet v2.5), features `bl616` / `bl618`,
  pipeline `generate.sh` (svdtools + svd2rust + form).
- PAC générée avec svd2rust 0.37.1, auto-reexports invalides corrigés par
  `tools/fix_self_reexports.py`.
- Runtime `riscv-rt` 0.18 / `riscv` 0.16.1, builds release `bl616` / `bl618` validés.

## 0.2.0
- P0 interruptions : `patches/interrupts.yaml` corrigé (61 IRQ), `svd2rust-settings.yaml`,
  enum `ExternalInterrupt` et `device.x` non vide ; `riscv` devient une dépendance obligatoire.
- P0 runtime : `memory.x` migré vers les alias `REGION_*` de `riscv-rt` 0.18 ; test de
  liaison d'un binaire minimal avec `#[external_interrupt]` validé.
- P0 placeholders : 12 registres `todo` retirés, `TIMER.todo` remplacé par `timer_tccr` ;
  `tools/check_todos.py` et `tools/check_interrupts.py` ajoutés à la CI.
