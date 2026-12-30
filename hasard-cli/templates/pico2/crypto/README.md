# Crypto (RP2350 / Pico 2)

Crypto demo using `hasard-crypto`: SHA-256 **HW** (RP2350 accelerator) + TRNG **HW** + AES-128-GCM **SW** (RustCrypto), displayed on an SSD1306 (I2C0, GP4/GP5, addr 0x3C).

```sh
./flash.sh
```

The template validates SHA-256 (NIST vector), AES-128-GCM, TRNG and HMAC-SHA-256
(RFC 4231), and displays `sha OK gcm OK rng OK hmac OK` on the OLED.

Pitfall: AES-128-GCM AAD must have a length that is a multiple of 16 bytes (use
`&[]` for no AAD). Do not `unwrap()` `encrypt`: report the error on screen instead.
