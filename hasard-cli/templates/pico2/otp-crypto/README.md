# OTP crypto (RP2350 / Pico 2)

Dérive une clé AES-128 depuis l'UID OTP (SHA-256 HW), chiffre/déchiffre un message (AES-128-GCM SW) et affiche le résultat sur SSD1306 (I2C0, GP4/GP5, addr 0x3C).

> Démo : la clé dérive de l'UID (unique par puce). Pour des secrets "au repos" réels, provisionne une clé aléatoire dans une page OTP verrouillée et ne l'affiche jamais.

```sh
./flash.sh
```

## Pièges / dépannage

- **L'écran reste figé sur `UID OK`, la LED s'arrête** : panic Rust, pas un
  problème SHA/I2C. `kdf_in` doit faire **21 octets** = 8 octets d'UID + 13
  octets du suffixe `b"hasard-otp-v1"`. Un tableau de 24 octets provoquait un
  `copy_from_slice` 16 octets ← 13 octets → panic → `panic-halt` fige le CPU.
- **AAD AES-GCM** : le driver exige une longueur multiple de 16 octets
  (`&[]` pour aucun AAD). Ne pas `unwrap()` le résultat d'`encrypt`.
- Ne pas réinitialiser le SHA-256 via `RESETS` dans l'application : il est déjà
  hors reset au boot et `hasard-rp` 0.13.1 ne touche plus à `RESETS` dans le
  driver (évite de bloquer I2C/timer actifs).
