# {{project_name}}

Generated BL616 (Bouffalo) servo template for `hasard-bl61x-hal`.

## Wiring

- Servo signal -> GPIO12 (change `pin` in `main.rs` to match your wiring)
- Servo VCC -> external 5V servo supply (do not power the servo from 3.3V)
- Servo GND -> supply GND and board GND (common ground required)

Notes: use a free GPIO pad (avoid pins reserved by your board wiring). On the
BL616DK, GPIO17 is used by CAM/I2S in the SDK board config, so prefer another
exposed pad such as GPIO11/GPIO12.

The example uses `embedded-lie-fixed` (`Pose2`/SE2) for a smooth fixed-point
servo sweep.

## Build / Flash

```bash
cargo build --release --target riscv32imafc-unknown-none-elf
BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh
```
