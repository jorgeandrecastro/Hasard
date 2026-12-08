# Fichiers SVD

- `bl616.svd` : SVD officiel de https://github.com/bouffalolab/bl-pac (`bl616/bl616.svd`, commit eb62bbb),
  copié sans modification. Licence Mulan PSL v2 (`LICENSE-MulanPSL-2.0`).
- `bl616-sdk.svd` : **fichier utilisé par `generate.sh`**. Il est produit par `tools/sdk2svd.py` à partir du
  précédent et du `bouffalo_sdk` ; ne le modifie pas à la main, corrige le script ou `patches/bl616.yaml`.

## Changements 0.3.0

- DMA : 34 registres, 14 globaux et 4 canaux × 5 (`C0..C3` à `0x100 + 0x100*n`), avec les
  accès et resets du RM BL616/BL618 0.95.
- IR : 9 registres du récepteur BL616/BL618 remplacent le bloc BL602 ; les registres
  d'émission absents du manuel sont retirés.
- Tailles de blocs GPIP (0x400) et TIMER (0x100) corrigées ; `DVP2AXI1_BASE` documenté.
- `tools/check_memory_map.py` vérifie la carte mémoire ; `tools/gate_bl618.py` filtre
  EMAC, AUADC et AUDAC hors `bl618`.
- Les registres tout-lecture sont générés en lecture seule, les registres tout-écriture en
  écriture seule.

## Ce que le SVD officiel n'avait pas (constaté contre le SDK)

| Périphérique | SVD officiel | Après `sdk2svd.py` |
|---|---|---|
| GLB | 105 offsets sur 173 du SDK, champs manquants | 173 registres, accès et reset du SDK |
| HBN | 14 registres, 12 incomplets | 23 registres (+ 2 registres RTC conservés) |
| PDS | aucun registre du SDK (seulement le tactile) | 24 registres du SDK + tactile conservé |
| AON, CCI, MCU_MISC, TZC_SEC, TZC_NSEC | absents | ajoutés (PERMIT, qui recouvrait TZC_SEC, est retiré) |
| TIMER, PWM | 1 registre chacun | 40 et 13 registres |
| UART, SPI, I2C | incomplets | registres et champs manquants ajoutés |
| IR | 9 registres BL602 (émission + réception) | 9 registres IRRX du BL616/BL618, bloc remplacé |
| DMA | 14 registres globaux, champs inconnus | 34 registres : 14 globaux + 4 canaux × 5 |
| Interruptions | aucune | 61 IRQ nommées (64 lignes CLIC, 3 RESERVED) dans `patches/interrupts.yaml` |

Le `<width>` du SVD (64) est ramené à 32. Les tailles des blocs GPIP (0x400) et TIMER (0x100)
sont corrigées d'après le datasheet : le SVD officiel les faisait chevaucher AGC et IR.

`src/memory_map.rs` est comparé au SVD par `tools/check_memory_map.py` (bases, blocs, registres
hors bloc). `DVP2AXI1_BASE` (0x2005_8000) et les blocs MIX/PHY/SEC_DBG/SF_CTRL_BUF/MM_MISC
viennent de `bl616.h` et sont vérifiés séparément.

## Limites connues

- Pour TIMER, PWM, UART, SPI et I2C, les en-têtes du SDK n'indiquent ni accès ni reset :
  les champs ajoutés sont en lecture/écriture, reset 0 (approximatif).
- DMA et IR sont confirmés par le manuel (RM 0.95) : bits de statut en lecture seule, effacements
  `w1c`/`w`, resets de `irrx_config` (0x2), `irrx_int_sts` (0x0700_0700) et `irrx_pw_config`
  (0x2327_0D47). L'IR du BL616/BL618 est un récepteur : les registres d'émission du SVD BL602
  ont été retirés.
- AON : deux registres (0xF00 `hbnram_ctrl`, 0xF04 `hbnram_r0`) ne figurent pas dans la `struct` de
  l'en-tête et ne sont pas repris.
- Les périphériques sans registre exploitable ne sont pas exposés par la PAC : AGC, SEC, DBI,
  ISO11898, FLASH, SDU, PSRAM, EFUSE, DVP, MJPEG, SDH (USB était déjà vide dans le SVD).
  Leurs adresses restent dans `memory_map.rs` ; ils pourront être réintroduits avec des définitions fiables.
- Périphériques non recoupés avec le SDK : GPIP, I2S, USB ; les périphériques BL618
  `AUADC`, `AUDAC`, `EMAC` sont exposés derrière `bl618`, mais sans vérification SDK dédiée.
- TIMER à l'offset 0 : `timer_tccr` (Timer Clock Source), identifié depuis `timer_reg.h`.
- Les numéros d'interruption sont ceux du SDK (numéro CLIC = 16 + ligne externe) ; leurs descriptions sont génériques
  car certains commentaires du SDK sont manifestement faux.

## Régénérer

```bash
git clone --depth 1 https://github.com/bouffalolab/bouffalo_sdk
python3 tools/sdk2svd.py ./bouffalo_sdk   # exige gcc (prétraitement des en-têtes lhal)
python3 tools/check_svd.py svd/bl616-sdk.svd
python3 tools/check_memory_map.py
python3 tools/check_todos.py svd/bl616-sdk.svd
python3 tools/check_interrupts.py
```

`svd2rust-settings.yaml` doit être présent : il produit `ExternalInterrupt` et `device.x`
via le rendu `riscv_config` de svd2rust.
