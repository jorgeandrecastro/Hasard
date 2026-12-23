/* Template for GD32VW553K/H: addresses from datasheet Rev1.5, table 2-2.
 *
 * - FLASH: internal flash at 0x08000000. 4 MB on GD32VW553H, 2 MB on
 *   GD32VW553K (adjust LENGTH). SDK images (MBL + MSDK from the WiFi BLE SDK)
 *   start with the MBL header; a bare riscv-rt firmware links directly
 *   at the flash base, entry point read by the boot ROM.
 * - RAM: contiguous SRAM0..3 (4 x 64 KiB + extended SRAM3), 320 KiB total.
 */
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 4M
    RAM   : ORIGIN = 0x20000000, LENGTH = 320K
}

REGION_ALIAS("REGION_TEXT", FLASH);
REGION_ALIAS("REGION_RODATA", FLASH);
REGION_ALIAS("REGION_DATA", RAM);
REGION_ALIAS("REGION_BSS", RAM);
REGION_ALIAS("REGION_HEAP", RAM);
REGION_ALIAS("REGION_STACK", RAM);
