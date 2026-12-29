#[doc = "Register `IN_EP0_ST` reader"]
pub type R = crate::R<InEp0StSpec>;
#[doc = "Field `IN_EP0_STATE` reader - State of IN Endpoint 0."]
pub type InEp0StateR = crate::FieldReader;
#[doc = "Field `IN_EP0_WR_ADDR` reader - Write data address of IN endpoint 0."]
pub type InEp0WrAddrR = crate::FieldReader;
#[doc = "Field `IN_EP0_RD_ADDR` reader - Read data address of IN endpoint 0."]
pub type InEp0RdAddrR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:1 - State of IN Endpoint 0."]
    #[inline(always)]
    pub fn in_ep0_state(&self) -> InEp0StateR {
        InEp0StateR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:8 - Write data address of IN endpoint 0."]
    #[inline(always)]
    pub fn in_ep0_wr_addr(&self) -> InEp0WrAddrR {
        InEp0WrAddrR::new(((self.bits >> 2) & 0x7f) as u8)
    }
    #[doc = "Bits 9:15 - Read data address of IN endpoint 0."]
    #[inline(always)]
    pub fn in_ep0_rd_addr(&self) -> InEp0RdAddrR {
        InEp0RdAddrR::new(((self.bits >> 9) & 0x7f) as u8)
    }
}
#[doc = "USB_DEVICE_IN_EP0_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_ep0_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InEp0StSpec;
impl crate::RegisterSpec for InEp0StSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_ep0_st::R`](R) reader structure"]
impl crate::Readable for InEp0StSpec {}
#[doc = "`reset()` method sets IN_EP0_ST to value 0x01"]
impl crate::Resettable for InEp0StSpec {
    const RESET_VALUE: u32 = 0x01;
}
