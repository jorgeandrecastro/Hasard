#[doc = "Register `IBUS_ACS_CNT` reader"]
pub type R = crate::R<IbusAcsCntSpec>;
#[doc = "Field `IBUS_ACS_CNT` reader - The bits are used to count the number of ibus access flash through icache."]
pub type IbusAcsCntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to count the number of ibus access flash through icache."]
    #[inline(always)]
    pub fn ibus_acs_cnt(&self) -> IbusAcsCntR {
        IbusAcsCntR::new(self.bits)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_acs_cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusAcsCntSpec;
impl crate::RegisterSpec for IbusAcsCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_acs_cnt::R`](R) reader structure"]
impl crate::Readable for IbusAcsCntSpec {}
#[doc = "`reset()` method sets IBUS_ACS_CNT to value 0"]
impl crate::Resettable for IbusAcsCntSpec {}
