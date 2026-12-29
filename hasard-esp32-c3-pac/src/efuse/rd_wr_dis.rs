#[doc = "Register `RD_WR_DIS` reader"]
pub type R = crate::R<RdWrDisSpec>;
#[doc = "Field `WR_DIS` reader - Disable programming of individual eFuses."]
pub type WrDisR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Disable programming of individual eFuses."]
    #[inline(always)]
    pub fn wr_dis(&self) -> WrDisR {
        WrDisR::new(self.bits)
    }
}
#[doc = "BLOCK0 data register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_wr_dis::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdWrDisSpec;
impl crate::RegisterSpec for RdWrDisSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_wr_dis::R`](R) reader structure"]
impl crate::Readable for RdWrDisSpec {}
#[doc = "`reset()` method sets RD_WR_DIS to value 0"]
impl crate::Resettable for RdWrDisSpec {}
