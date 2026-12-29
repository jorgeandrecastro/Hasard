#[doc = "Register `CH%s_TX_STATUS` reader"]
pub type R = crate::R<ChTxStatusSpec>;
#[doc = "Field `MEM_RADDR_EX` reader - reg_mem_raddr_ex_ch0."]
pub type MemRaddrExR = crate::FieldReader<u16>;
#[doc = "Field `STATE` reader - reg_state_ch0."]
pub type StateR = crate::FieldReader;
#[doc = "Field `APB_MEM_WADDR` reader - reg_apb_mem_waddr_ch0."]
pub type ApbMemWaddrR = crate::FieldReader<u16>;
#[doc = "Field `APB_MEM_RD_ERR` reader - reg_apb_mem_rd_err_ch0."]
pub type ApbMemRdErrR = crate::BitReader;
#[doc = "Field `MEM_EMPTY` reader - reg_mem_empty_ch0."]
pub type MemEmptyR = crate::BitReader;
#[doc = "Field `APB_MEM_WR_ERR` reader - reg_apb_mem_wr_err_ch0."]
pub type ApbMemWrErrR = crate::BitReader;
#[doc = "Field `APB_MEM_RADDR` reader - reg_apb_mem_raddr_ch0."]
pub type ApbMemRaddrR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:8 - reg_mem_raddr_ex_ch0."]
    #[inline(always)]
    pub fn mem_raddr_ex(&self) -> MemRaddrExR {
        MemRaddrExR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:11 - reg_state_ch0."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:20 - reg_apb_mem_waddr_ch0."]
    #[inline(always)]
    pub fn apb_mem_waddr(&self) -> ApbMemWaddrR {
        ApbMemWaddrR::new(((self.bits >> 12) & 0x01ff) as u16)
    }
    #[doc = "Bit 21 - reg_apb_mem_rd_err_ch0."]
    #[inline(always)]
    pub fn apb_mem_rd_err(&self) -> ApbMemRdErrR {
        ApbMemRdErrR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - reg_mem_empty_ch0."]
    #[inline(always)]
    pub fn mem_empty(&self) -> MemEmptyR {
        MemEmptyR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - reg_apb_mem_wr_err_ch0."]
    #[inline(always)]
    pub fn apb_mem_wr_err(&self) -> ApbMemWrErrR {
        ApbMemWrErrR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - reg_apb_mem_raddr_ch0."]
    #[inline(always)]
    pub fn apb_mem_raddr(&self) -> ApbMemRaddrR {
        ApbMemRaddrR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "RMT_CH%sSTATUS_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_tx_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChTxStatusSpec;
impl crate::RegisterSpec for ChTxStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_tx_status::R`](R) reader structure"]
impl crate::Readable for ChTxStatusSpec {}
#[doc = "`reset()` method sets CH%s_TX_STATUS to value 0"]
impl crate::Resettable for ChTxStatusSpec {}
