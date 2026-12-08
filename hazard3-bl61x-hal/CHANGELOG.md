# Changelog

## 0.3.0
- Update to `hazard3-bl61x-pac` 0.3.0: complete DMA and IR, `bl618` gating for
  EMAC/AUADC/AUDAC, checked memory map and register-level access.
- Document the PAC 0.3.0 changes and the remaining CLIC runtime limitation in
  the README.

## 0.1.0
- Initial HAL foundation for Bouffalo Lab BL616 and BL618.
- Re-exports the PAC and runtime entry point, with chip and critical-section features.
- Adds optional `hazard3-time` and `hazard3-executor` integrations.
- Peripheral drivers and the BL61x time driver are not implemented yet.
