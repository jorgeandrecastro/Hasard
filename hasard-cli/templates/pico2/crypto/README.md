# Crypto (RP2350 / Pico 2)

Demo crypto via `hasard-crypto` : SHA-256 **HW** (accélérateur RP2350) + TRNG **HW** + AES-128-GCM **SW** (RustCrypto), affichage SSD1306 (I2C0, GP4/GP5, addr 0x3C).

```sh
./flash.sh
```

Le template valide SHA-256 (vecteur NIST), AES-128-GCM, TRNG et HMAC-SHA-256
(RFC 4231) et affiche `sha OK gcm OK rng OK hmac OK` sur l'OLED.

Piège : l'AAD AES-128-GCM doit avoir une longueur multiple de 16 octets (utiliser
`&[]` pour aucun AAD). Ne pas `unwrap()` `encrypt` : remonter l'erreur à l'écran.
