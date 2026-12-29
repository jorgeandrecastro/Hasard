#[doc = "Register `IN_STATE_CH2` reader"]
pub type R = crate::R<InStateCh2Spec>;
#[doc = "Field `INLINK_DSCR_ADDR` reader - This register stores the current inlink descriptor's address."]
pub type InlinkDscrAddrR = crate::FieldReader<u32>;
#[doc = "Field `IN_DSCR_STATE` reader - reserved"]
pub type InDscrStateR = crate::FieldReader;
#[doc = "Field `IN_STATE` reader - reserved"]
pub type InStateR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:17 - This register stores the current inlink descriptor's address."]
    #[inline(always)]
    pub fn inlink_dscr_addr(&self) -> InlinkDscrAddrR {
        InlinkDscrAddrR::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:19 - reserved"]
    #[inline(always)]
    pub fn in_dscr_state(&self) -> InDscrStateR {
        InDscrStateR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:22 - reserved"]
    #[inline(always)]
    pub fn in_state(&self) -> InStateR {
        InStateR::new(((self.bits >> 20) & 7) as u8)
    }
}
#[doc = "DMA_IN_STATE_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_state_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InStateCh2Spec;
impl crate::RegisterSpec for InStateCh2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_state_ch2::R`](R) reader structure"]
impl crate::Readable for InStateCh2Spec {}
#[doc = "`reset()` method sets IN_STATE_CH2 to value 0"]
impl crate::Resettable for InStateCh2Spec {}
