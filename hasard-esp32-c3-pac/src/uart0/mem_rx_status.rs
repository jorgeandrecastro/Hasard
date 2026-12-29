#[doc = "Register `MEM_RX_STATUS` reader"]
pub type R = crate::R<MemRxStatusSpec>;
#[doc = "Field `APB_RX_RADDR` reader - This register stores the offset address in RX-FIFO when software reads data from Rx-FIFO via APB. UART0 is 10'h100. UART1 is 10'h180."]
pub type ApbRxRaddrR = crate::FieldReader<u16>;
#[doc = "Field `RX_WADDR` reader - This register stores the offset address in Rx-FIFO when Rx-FIFO_Ctrl writes Rx-FIFO. UART0 is 10'h100. UART1 is 10'h180."]
pub type RxWaddrR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:9 - This register stores the offset address in RX-FIFO when software reads data from Rx-FIFO via APB. UART0 is 10'h100. UART1 is 10'h180."]
    #[inline(always)]
    pub fn apb_rx_raddr(&self) -> ApbRxRaddrR {
        ApbRxRaddrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 11:20 - This register stores the offset address in Rx-FIFO when Rx-FIFO_Ctrl writes Rx-FIFO. UART0 is 10'h100. UART1 is 10'h180."]
    #[inline(always)]
    pub fn rx_waddr(&self) -> RxWaddrR {
        RxWaddrR::new(((self.bits >> 11) & 0x03ff) as u16)
    }
}
#[doc = "Rx-FIFO write and read offset address.\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_rx_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemRxStatusSpec;
impl crate::RegisterSpec for MemRxStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_rx_status::R`](R) reader structure"]
impl crate::Readable for MemRxStatusSpec {}
#[doc = "`reset()` method sets MEM_RX_STATUS to value 0x0008_0100"]
impl crate::Resettable for MemRxStatusSpec {
    const RESET_VALUE: u32 = 0x0008_0100;
}
