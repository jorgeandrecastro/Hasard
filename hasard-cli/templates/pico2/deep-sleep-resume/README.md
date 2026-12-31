# {{project_name}} (Pico 2 / RP2350, deep sleep / POWMAN dormant resume POC)

POC for RP2350 dormant wake "resume" using retained POWMAN scratch state.
This is **not** full CPU/context resume: wake still reboots, but the app reads a
retained counter from POWMAN scratch and continues logically.

- AON timer dormant wake only (8 s, LPOSC)
- increments a counter stored in `POWMAN.SCRATCH0` across dormant wake/reboot
- shows wake source + counter on SSD1306 (I2C0, SDA=GP4, SCL=GP5)

Experimental/POC. No current measurement.
