# Changelog

## 0.4.0

### Breaking changes

- Fix the BL616 I2C `config` register layout from the Bouffalo SDK:
  `slave_address` is now 10 bits at 8:17 and `packet_length` is 8 bits at
  20:27 (previously generated from the BL602/BL702 layout at 8:14 and
  16:23). `tools/sdk2svd.py` now corrects these fields during generation.
  Code that used the old `i2c::config` field positions must be updated,
  and the `slave_address` writer now takes a `u16`.

### Validation

- The corrected layout was validated on a BL616DK board through the HAL
  I2C driver: an SSD1306 OLED (Quirky sprite) initializes and displays
  correctly over `I2C0`. With 0.3.0, packets were programmed with the
  wrong address/length, every transfer was NACKed, and the display stayed
  black.

## Ecosystem rename - 2026-12-09

### Changed

- Renamed the ecosystem package and Rust library prefix from `hazard3-*` / `hazard3_*` to `hasard-*` / `hasard_*` for `hasard-bl61x-pac`. Package versions are unchanged.
## 0.3.0
- P1 DMA : 34 registres (14 globaux + 4 canaux × 5), canaux `C0..C3` à `0x100 + 0x100*n`,
  accès/reset confirmés par le RM BL616/BL618 0.95.
- P1 IR : bloc BL602 remplacé par les 9 registres du récepteur IR BL616/BL618 ; les registres
  d'émission, absents du manuel, sont retirés.
- P1 gating : `EMAC`, `AUADC`, `AUDAC` passent derrière `#[cfg(feature = "bl618")]`.
- P1 carte mémoire : `tools/check_memory_map.py` compare `memory_map.rs` au SVD et vérifie les
  blocs hors SVD ; `DVP2AXI1_BASE` et les tailles GPIP/TIMER sont corrigés.
- P1 accès : les registres dont tous les champs sont en lecture sont générés en lecture seule,
  et ceux dont tous les champs sont en écriture en écriture seule.
- Documentation : limites DMA/IR/lhal et runtime CLIC précisées dans les READMEs.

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
