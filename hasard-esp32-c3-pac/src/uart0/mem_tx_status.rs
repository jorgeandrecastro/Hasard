#[doc = "Register `MEM_TX_STATUS` reader"]
pub type R = crate::R<MemTxStatusSpec>;
#[doc = "Field `APB_TX_WADDR` reader - This register stores the offset address in Tx-FIFO when software writes Tx-FIFO via APB."]
pub type ApbTxWaddrR = crate::FieldReader<u16>;
#[doc = "Field `TX_RADDR` reader - This register stores the offset address in Tx-FIFO when Tx-FSM reads data via Tx-FIFO_Ctrl."]
pub type TxRaddrR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:9 - This register stores the offset address in Tx-FIFO when software writes Tx-FIFO via APB."]
    #[inline(always)]
    pub fn apb_tx_waddr(&self) -> ApbTxWaddrR {
        ApbTxWaddrR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 11:20 - This register stores the offset address in Tx-FIFO when Tx-FSM reads data via Tx-FIFO_Ctrl."]
    #[inline(always)]
    pub fn tx_raddr(&self) -> TxRaddrR {
        TxRaddrR::new(((self.bits >> 11) & 0x03ff) as u16)
    }
}
#[doc = "Tx-FIFO write and read offset address.\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_tx_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemTxStatusSpec;
impl crate::RegisterSpec for MemTxStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_tx_status::R`](R) reader structure"]
impl crate::Readable for MemTxStatusSpec {}
#[doc = "`reset()` method sets MEM_TX_STATUS to value 0"]
impl crate::Resettable for MemTxStatusSpec {}
