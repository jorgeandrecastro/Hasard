# Quirky sur Pico 2 (écran SSD1306 I2C)

Affiche le sprite Quirky fourni sur un écran OLED **SSD1306 128x64 en I2C** et
fait clignoter la LED embarquée (GP25). Ce projet est pour une **Pico 2**, pas
une Pico 2 W : sur la Pico 2 W, la LED est reliée à la puce CYW43 et GP25 ne
l'allume pas.

| SSD1306 | Pico 2 |
|---|---|
| VCC | 3.3V (pin 36) |
| GND | GND (pin 38) |
| SDA | GP4 (pin 6) |
| SCL | GP5 (pin 7) |

Utilisez un écran compatible 3.3V. Le projet suppose un SSD1306 128x64 à
l'adresse I2C `0x3C`, avec l'I2C0 à 400 kHz (repassez à 100 kHz en cas de
problème).

```sh
rustup target add riscv32imac-unknown-none-elf
./flash.sh
```

Installez Rust et Cargo, la cible RISC-V ci-dessus et
[picotool](https://github.com/raspberrypi/picotool) avant de lancer le script.
Il nécessite Bash et `sudo`. Branchez la Pico 2 en mode BOOTSEL avant de
flasher. Le script compile le firmware, crée `quirky.uf2`, puis le flashe et le
démarre avec picotool.

Vous pouvez aussi compiler avec `cargo build --release` et utiliser
`cargo run --release` avec `elf2uf2-rs` installé.

## Dépannage

- **Écran noir** : vérifiez le câblage SDA/SCL et les résistances de pull-up.
- **Adresse** : certains modules utilisent `0x3D` au lieu de `0x3C`.
- **Image absente** : `assets/quirky.png` doit exister et faire 64x64 pixels.
- **LED immobile** : vérifiez que c'est bien une Pico 2 et non une Pico 2 W.

## Différences avec l'exemple d'origine

- Suppression de `hazard3-cyw43`, `hazard3-cyw43-pio`, `cyw43-setup` (donc plus
  de firmware CYW43 ni de licence associée), `hazard3-st7789v` et
  `embedded-hal-bus`.
- Écran SPI ST7789V (240x320) remplacé par un SSD1306 I2C (128x64).
- LED pilotée directement sur GP25.