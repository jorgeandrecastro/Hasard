# {{project_name}} (CH32V203C8T6 CRC test)

Hardware-validated template for `hasard-ch32` CRC (CRC32/MPEG-2, poly 0x04C11DB7).

No external wiring needed.

## What it checks

- resets accumulator to `0xFFFF_FFFF`
- CRC of `0x12345678` == `0xDF8A8A2B`
- CRC of two words `[0x11223344, 0x55667788]` == `0xDABFB5CD`
- IDR (independent 8-bit register) read/write roundtrip

## LED verdict (PA15, active-low)

- PASS: PA15 blinks (heartbeat)
- FAIL: PA15 stays off

Flash:

```bash
./flash.sh
```
