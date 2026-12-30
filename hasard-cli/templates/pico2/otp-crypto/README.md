# OTP crypto (RP2350 / Pico 2)

Dérive une clé AES-128 depuis l'UID OTP (SHA-256 HW), chiffre/déchiffre un message (AES-128-GCM SW) et affiche le résultat sur SSD1306 (I2C0, GP4/GP5, addr 0x3C).

> Démo : la clé dérive de l'UID (unique par puce). Pour des secrets "au repos" réels, provisionne une clé aléatoire dans une page OTP verrouillée et ne l'affiche jamais.

```sh
./flash.sh
```
