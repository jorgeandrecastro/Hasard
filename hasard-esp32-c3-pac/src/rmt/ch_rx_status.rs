#[doc = "Register `CH%s_RX_STATUS` reader"]
pub type R = crate::R<ChRxStatusSpec>;
#[doc = "Field `MEM_WADDR_EX` reader - reg_mem_waddr_ex_ch2."]
pub type MemWaddrExR = crate::FieldReader<u16>;
#[doc = "Field `APB_MEM_RADDR` reader - reg_apb_mem_raddr_ch2."]
pub type ApbMemRaddrR = crate::FieldReader<u16>;
#[doc = "Field `STATE` reader - reg_state_ch2."]
pub type StateR = crate::FieldReader;
#[doc = "Field `MEM_OWNER_ERR` reader - reg_mem_owner_err_ch2."]
pub type MemOwnerErrR = crate::BitReader;
#[doc = "Field `MEM_FULL` reader - reg_mem_full_ch2."]
pub type MemFullR = crate::BitReader;
#[doc = "Field `APB_MEM_RD_ERR` reader - reg_apb_mem_rd_err_ch2."]
pub type ApbMemRdErrR = crate::BitReader;
impl R {
    #[doc = "Bits 0:8 - reg_mem_waddr_ex_ch2."]
    #[inline(always)]
    pub fn mem_waddr_ex(&self) -> MemWaddrExR {
        MemWaddrExR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 12:20 - reg_apb_mem_raddr_ch2."]
    #[inline(always)]
    pub fn apb_mem_raddr(&self) -> ApbMemRaddrR {
        ApbMemRaddrR::new(((self.bits >> 12) & 0x01ff) as u16)
    }
    #[doc = "Bits 22:24 - reg_state_ch2."]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bit 25 - reg_mem_owner_err_ch2."]
    #[inline(always)]
    pub fn mem_owner_err(&self) -> MemOwnerErrR {
        MemOwnerErrR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reg_mem_full_ch2."]
    #[inline(always)]
    pub fn mem_full(&self) -> MemFullR {
        MemFullR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - reg_apb_mem_rd_err_ch2."]
    #[inline(always)]
    pub fn apb_mem_rd_err(&self) -> ApbMemRdErrR {
        ApbMemRdErrR::new(((self.bits >> 27) & 1) != 0)
    }
}
#[doc = "RMT_CH2STATUS_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChRxStatusSpec;
impl crate::RegisterSpec for ChRxStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_rx_status::R`](R) reader structure"]
impl crate::Readable for ChRxStatusSpec {}
#[doc = "`reset()` method sets CH%s_RX_STATUS to value 0"]
impl crate::Resettable for ChRxStatusSpec {}
