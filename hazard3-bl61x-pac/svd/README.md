# Fichiers SVD

- `bl616.svd` : SVD officiel de https://github.com/bouffalolab/bl-pac (`bl616/bl616.svd`, commit eb62bbb),
  copié sans modification. Licence Mulan PSL v2 (`LICENSE-MulanPSL-2.0`).
- `bl616-sdk.svd` : **fichier utilisé par `generate.sh`**. Il est produit par `tools/sdk2svd.py` à partir du
  précédent et du `bouffalo_sdk` ; ne le modifie pas à la main, corrige le script ou `patches/bl616.yaml`.

## Ce que le SVD officiel n'avait pas (constaté contre le SDK)

| Périphérique | SVD officiel | Après `sdk2svd.py` |
|---|---|---|
| GLB | 105 offsets sur 173 du SDK, champs manquants | 173 registres, accès et reset du SDK |
| HBN | 14 registres, 12 incomplets | 23 registres (+ 2 registres RTC conservés) |
| PDS | aucun registre du SDK (seulement le tactile) | 24 registres du SDK + tactile conservé |
| AON, CCI, MCU_MISC, TZC_SEC, TZC_NSEC | absents | ajoutés (PERMIT, qui recouvrait TZC_SEC, est retiré) |
| TIMER, PWM | 1 registre chacun | 40 et 13 registres |
| UART, SPI, I2C, DMA, IR | incomplets | registres et champs manquants ajoutés |
| Interruptions | aucune | 61 IRQ nommées (64 lignes CLIC, 3 RESERVED) dans `patches/interrupts.yaml` |

Le `<width>` du SVD (64) est ramené à 32.

## Limites connues

- Pour TIMER, PWM, UART, SPI, I2C, DMA et IR, les en-têtes du SDK n'indiquent ni accès ni reset :
  les champs ajoutés sont en lecture/écriture, sans valeur de reset.
- AON : deux registres (0xF00 `hbnram_ctrl`, 0xF04 `hbnram_r0`) ne figurent pas dans la `struct` de
  l'en-tête et ne sont pas repris.
- Les périphériques sans registre exploitable ne sont pas exposés par la PAC : AGC, SEC, DBI,
  ISO11898, FLASH, SDU, PSRAM, EFUSE, DVP, MJPEG, SDH (USB était déjà vide dans le SVD).
  Leurs adresses restent dans `memory_map.rs` ; ils pourront être réintroduits avec des définitions fiables.
- Périphériques non recoupés avec le SDK : GPIP, I2S, AUADC, AUDAC, EMAC, USB.
- TIMER à l’offset 0 : `timer_tccr` (Timer Clock Source), identifié depuis `timer_reg.h`.
- Les numéros d'interruption sont ceux du SDK (numéro CLIC = 16 + ligne externe) ; leurs descriptions sont génériques
  car certains commentaires du SDK sont manifestement faux.

## Régénérer

```bash
git clone --depth 1 https://github.com/bouffalolab/bouffalo_sdk
python3 tools/sdk2svd.py ./bouffalo_sdk   # exige gcc (prétraitement des en-têtes lhal)
python3 tools/check_svd.py svd/bl616-sdk.svd
python3 tools/check_todos.py svd/bl616-sdk.svd
python3 tools/check_interrupts.py
```

`svd2rust-settings.yaml` doit être présent : il produit `ExternalInterrupt` et `device.x`
via le rendu `riscv_config` de svd2rust.
