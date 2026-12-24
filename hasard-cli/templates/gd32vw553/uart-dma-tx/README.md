# {{project-name}}

USART0 TX over DMA (channel 7, SUBPERI4) on a GD32VW553, 115200 8N1
via the board CH340 (PB15 TX, PA8 RX). Toggles LED PC13 each line.

```sh
# BOOT0=ON, BOOT1=OFF, RESET then:
TYUTOOL=1 ./flash.sh
# BOOT0=OFF, RESET then:
stty -F /dev/ttyUSB0 115200 raw -echo; cat /dev/ttyUSB0
```

Expected: `Hasard GD32VW553 uart-dma-tx` once, then `dma tick` every 500 ms.
