#include <stdint.h>
#include <stddef.h>

#include "FreeRTOS.h"
#include "task.h"

/* IRQ stack symbol provided by freertos_irq_stack.S */

/* bflb_irq_enable/interrupt_entry provided by csrc/irq_dispatch.c */
void Default_IRQHandler(void) { while (1) { __asm__ volatile("nop"); } }
#ifndef HASARD_USE_SDK_IRQ
void exception_entry(void) { while (1) { __asm__ volatile("nop"); } }
#endif

void *bflb_get_no_cache_addr(void *p) {
    uintptr_t x = (uintptr_t)p;
    if (x >= 0x62FC0000u && x < 0x63000000u) return (void *)(x - 0x40000000u);
    return p;
}
void bflb_l1c_dcache_clean_invalidate_range(void *p, uint32_t size) { (void)p; (void)size; }

extern void __attribute__((weak)) wifi_main(void *param);
static TaskHandle_t s_wifi_task;
void __attribute__((weak)) _wifi_task_create(void) {
    if (wifi_main) {
        xTaskCreate(wifi_main, "wifi fw", 2048, NULL, 27, &s_wifi_task);
    }
}
void __attribute__((weak)) wifi_task_resume(void) { if (s_wifi_task) vTaskResume(s_wifi_task); }
void __attribute__((weak)) wifi_task_suspend(void) { if (s_wifi_task) vTaskSuspend(s_wifi_task); }

/* weak so real SDK platform can override */
int __attribute__((weak)) platform_chip_rf_init(void) { return 0; }

/* Optional debug hook (override in app to show on OLED). */
void __attribute__((weak)) oled_show_lines(const char *l0, const char *l1, const char *l2, const char *l3){
    (void)l0; (void)l1; (void)l2; (void)l3;
}
static void hex32(char *out, uint32_t v){
    const char *h="0123456789abcdef";
    out[0]='0'; out[1]='x';
    for(int i=0;i<8;i++){ out[2+i]=h[(v>>(28-4*i))&0xF]; }
    out[10]=0;
}
void hasard_trap_report_c(uint32_t mcause, uint32_t mepc, uint32_t mtval){
    char a[11], b[11], c[11];
    hex32(a, mcause); hex32(b, mepc); hex32(c, mtval);
    char l1[20]="mcause "; char l2[20]="mepc   "; char l3[20]="mtval  ";
    for(int i=0;i<10;i++){ l1[7+i]=a[i]; l2[7+i]=b[i]; l3[7+i]=c[i]; }
    l1[17]=0; l2[17]=0; l3[17]=0;
    oled_show_lines("TRAP!", l1, l2, l3);
    for(;;){}
}
static void delay_big(void){ for(volatile int i=0;i<12000000;i++){} }
void hasard_debug_mark(const char *msg){
    oled_show_lines("DBG", msg?msg:"?", "", "");
    delay_big();
    for(;;){ delay_big(); }
}
void hasard_debug_mark2(const char *msg, uint32_t a1, uint32_t a2, uint32_t a3){
    (void)a2; (void)a3;
    char b[11]; hex32(b,a1);
    char l2[16]="ra "; 
    for(int i=0;i<10;i++){ l2[3+i]=b[i]; } l2[13]=0;
    oled_show_lines(msg?msg:"DBG2", l2, "hold", "");
    for(;;){ delay_big(); }
}

/* Entry hook called from Rust after basic hal init. */
extern void hasard_rust_app_task(void *arg);
void hasard_start_freertos_app(void) {
    xTaskCreate(hasard_rust_app_task, "app", 2048, NULL, 10, NULL);
    vTaskStartScheduler();
    for (;;) {}
}

/* weak default interrupt dispatcher expected by portASM when building with SDK flags */
void __attribute__((weak)) interrupt_entry(void) { }

void __attribute__((weak)) vApplicationMallocFailedHook(void){ oled_show_lines("HOOK","malloc fail","",""); for(;;){} }
void __attribute__((weak)) vApplicationStackOverflowHook(TaskHandle_t task, char *name){ (void)task; oled_show_lines("HOOK","stack overflow", name?name:"?",""); for(;;){} }
