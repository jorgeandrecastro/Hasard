/* Gabarit pour BL616/BL618 : adresses issues du datasheet v2.5, §2.5.
 *
 * - FLASH : XIP à 0xA0000000 (jusqu'à 128 MB selon la puce). Un firmware flashé
 *   doit être précédé de l'en-tête d'image Bouffalo et placé après boot2 :
 *   ajuste ORIGIN/LENGTH selon ton schéma de partition.
 * - RAM   : OCRAM (320 KB) + WRAM (160 KB) sont contigus via l'alias cacheable
 *   0x62FC0000..0x63040000. L'alias non-cacheable (0x22FC0000) sert aux tampons DMA.
 */
MEMORY
{
    FLASH : ORIGIN = 0xA0000000, LENGTH = 4M
    RAM   : ORIGIN = 0x62FC0000, LENGTH = 480K
}

REGION_ALIAS("REGION_TEXT", FLASH);
REGION_ALIAS("REGION_RODATA", FLASH);
REGION_ALIAS("REGION_DATA", RAM);
REGION_ALIAS("REGION_BSS", RAM);
REGION_ALIAS("REGION_HEAP", RAM);
REGION_ALIAS("REGION_STACK", RAM);
