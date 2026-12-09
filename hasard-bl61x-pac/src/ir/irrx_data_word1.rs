#[doc = "Register `irrx_data_word1` reader"]
pub type R = crate::R<IrrxDataWord1Spec>;
#[doc = "Field `ir_sts_irrx_data_word1` reader - "]
pub type IrStsIrrxDataWord1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn ir_sts_irrx_data_word1(&self) -> IrStsIrrxDataWord1R {
        IrStsIrrxDataWord1R::new(self.bits)
    }
}
#[doc = "irrx_data_word1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxDataWord1Spec;
impl crate::RegisterSpec for IrrxDataWord1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_data_word1::R`](R) reader structure"]
impl crate::Readable for IrrxDataWord1Spec {}
#[doc = "`reset()` method sets irrx_data_word1 to value 0"]
impl crate::Resettable for IrrxDataWord1Spec {}
