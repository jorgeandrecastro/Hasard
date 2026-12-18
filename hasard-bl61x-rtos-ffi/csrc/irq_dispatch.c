#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifndef CONFIG_IRQ_NUM
#define CONFIG_IRQ_NUM 80
#endif

typedef void (*irq_callback)(int irq, void *arg);
struct bflb_irq_info_s { irq_callback handler; void *arg; };

static struct bflb_irq_info_s g_irqvector[CONFIG_IRQ_NUM];
static bool g_irq_init;

static void irq_unexpected_isr(int irq, void *arg){ (void)irq; (void)arg; }

void bflb_irq_initialize(void){
    if (g_irq_init) return;
    for (int i=0;i<CONFIG_IRQ_NUM;i++){ g_irqvector[i].handler = irq_unexpected_isr; g_irqvector[i].arg=NULL; }
    g_irq_init = true;
}

uintptr_t bflb_irq_save(void){ uintptr_t flags; __asm__ volatile("csrrci %0, mstatus, 8" : "=r"(flags)); return flags; }
void bflb_irq_restore(uintptr_t flags){ __asm__ volatile("csrw mstatus, %0" :: "r"(flags)); }

int bflb_irq_attach(int irq, irq_callback isr, void *arg){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return -1;
    if (!g_irq_init) bflb_irq_initialize();
    g_irqvector[irq].handler = isr ? isr : irq_unexpected_isr;
    g_irqvector[irq].arg = arg;
    return 0;
}
int bflb_irq_detach(int irq){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return -1;
    g_irqvector[irq].handler = irq_unexpected_isr; g_irqvector[irq].arg=NULL; return 0;
}

/* CLIC enable for BL616 (E907) - address derived from SDK layout: CLIC_HART0_ADDR=0xE0800000 */
#define CLIC_HART0_ADDR 0xE0800000UL
#define CLIC_INTIE      0x1000UL
#define CLIC_INTIP      0x0000UL
void bflb_irq_enable(int irq){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return;
    volatile uint8_t *ie = (volatile uint8_t *)(CLIC_HART0_ADDR + CLIC_INTIE + (unsigned)irq);
    *ie = 1;
    __asm__ volatile("fence");
}
void bflb_irq_disable(int irq){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return;
    volatile uint8_t *ie = (volatile uint8_t *)(CLIC_HART0_ADDR + CLIC_INTIE + (unsigned)irq);
    *ie = 0;
    __asm__ volatile("fence");
}
void bflb_irq_clear_pending(int irq){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return;
    volatile uint8_t *ip = (volatile uint8_t *)(CLIC_HART0_ADDR + CLIC_INTIP + (unsigned)irq);
    *ip = 0;
}
void bflb_irq_set_pending(int irq){
    if ((unsigned)irq >= CONFIG_IRQ_NUM) return;
    volatile uint8_t *ip = (volatile uint8_t *)(CLIC_HART0_ADDR + CLIC_INTIP + (unsigned)irq);
    *ip = 1;
}

/* called by FreeRTOS portASM trap handler for external interrupts */
void interrupt_entry(void){
    uintptr_t mcause;
    __asm__ volatile("csrr %0, mcause" : "=r"(mcause));
    uint32_t irq = (uint32_t)mcause & 0x3FF;
    if (!g_irq_init) bflb_irq_initialize();
    if (irq < CONFIG_IRQ_NUM) {
        struct bflb_irq_info_s *v = &g_irqvector[irq];
        if (v->handler) v->handler((int)irq, v->arg);
    }
}
