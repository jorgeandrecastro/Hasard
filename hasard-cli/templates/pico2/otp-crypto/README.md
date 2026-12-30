# OTP crypto (RP2350 / Pico 2)

> **WARNING: irreversible OTP operation.** The first boot permanently
> provisions a key into OTP page 3 and locks the page. It cannot be erased or
> rewritten, and reflashing the firmware does not reset it. Use a dedicated
> Pico 2 board you can permanently sacrifice for this demo.

Provisions a random AES-128 key into OTP page 3 on first boot, permanently locks
the page (secure read-only, non-secure and bootloader inaccessible), derives the
AES key with the SHA-256 hardware accelerator, encrypts/decrypts a message
(AES-128-GCM software driver) and displays the status on an SSD1306 (I2C0,
GP4/GP5, addr 0x3C).

The key is never displayed. The OLED shows `KEY PROVISIONED` on the first boot
and `KEY LOADED` on later boots, `PAGE3 LOCK OK`, a short key fingerprint
(`id`), `dec OK msg OK`, and `SECRET OK!`.

OTP is one-time programmable: page 3 is permanently locked after provisioning
and cannot be erased or rewritten. The template refuses to overwrite an
already-used page 3 and shows `OTP KEY ERR` instead. There is no undo, recovery,
or factory-reset path for page 3.

```sh
./flash.sh
```

## Hardware validation

Validated on a Pico 2 (RP2350, RISC-V) with `hasard-rp 0.13.3` and an SSD1306
on I2C0 (GP4/GP5):

- First boot shows `KEY PROVISIONED`, `PAGE3 LOCK OK`, `dec OK msg OK` and
  `SECRET OK!`.
- After a reset without BOOTSEL it shows `KEY LOADED`, `PAGE3 LOCK OK`, the same
  `id`, `dec OK msg OK` and `SECRET OK!`.

This validation permanently consumed OTP page 3 on the test board.

## Pitfalls and troubleshooting

- **The screen freezes and the LED stops**: a Rust panic, not an SHA-256 or I2C
  problem. Slice lengths passed to `copy_from_slice` must match exactly; a
  mismatch panics, and `panic-halt` freezes the CPU. Here the KDF input is 29
  bytes = 16-byte OTP key + 13-byte context `b"hasard-otp-v2"`.
- **AES-GCM AAD**: the driver requires a length that is a multiple of 16 bytes
  (`&[]` for no AAD). Do not `unwrap()` the result of `encrypt`.
- Do not reset SHA-256 through `RESETS` in the application: it is already out
  of reset at boot, and `hasard-rp` 0.13.1+ no longer touches `RESETS` in the
  driver (avoids disturbing active I2C/timer peripherals).
- Page 3 is the first free user OTP page (pages 3 through 60 are free for
  users). Its lock row (`0xF87`) grants secure read-only access and denies
  non-secure and bootloader access; `SW_LOCK` applies the same restriction
  immediately until the next reset.
