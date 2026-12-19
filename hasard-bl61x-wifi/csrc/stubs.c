#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

/* Minimal weak stubs for symbols the SDK C adapter may reference when built
 * outside full SDK app context. Real platform should override/provide these. */
void __attribute__((weak)) board_init(void) {}
void __attribute__((weak)) bflb_irq_initialize(void) {}
int  __attribute__((weak)) mfg_media_read_macaddr_with_lock(uint8_t mac[6], uint8_t reload){ (void)reload; mac[0]=0x02;mac[1]=0x61;mac[2]=0x6C;mac[3]=0;mac[4]=0;mac[5]=1; return 0; }
int  __attribute__((weak)) platform_get_mac(uint8_t mac[6]) { return mfg_media_read_macaddr_with_lock(mac,1); }
int  __attribute__((weak)) platform_get_random(unsigned char *buf, size_t len){ for(size_t i=0;i<len;i++) buf[i]=(unsigned char)i; return 0; }
void __attribute__((weak)) easyflash_init(void) {}
int  __attribute__((weak)) bl_sys_em_config(void){ return 0; }
uint32_t __attribute__((weak)) bflb_mtimer_get_freq(void){ return 1000000; }
