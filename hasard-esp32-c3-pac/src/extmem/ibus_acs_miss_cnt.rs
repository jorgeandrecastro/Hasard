#[doc = "Register `IBUS_ACS_MISS_CNT` reader"]
pub type R = crate::R<IbusAcsMissCntSpec>;
#[doc = "Field `IBUS_ACS_MISS_CNT` reader - The bits are used to count the number of the cache miss caused by ibus access flash."]
pub type IbusAcsMissCntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to count the number of the cache miss caused by ibus access flash."]
    #[inline(always)]
    pub fn ibus_acs_miss_cnt(&self) -> IbusAcsMissCntR {
        IbusAcsMissCntR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_acs_miss_cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusAcsMissCntSpec;
impl crate::RegisterSpec for IbusAcsMissCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_acs_miss_cnt::R`](R) reader structure"]
impl crate::Readable for IbusAcsMissCntSpec {}
#[doc = "`reset()` method sets IBUS_ACS_MISS_CNT to value 0"]
impl crate::Resettable for IbusAcsMissCntSpec {}
