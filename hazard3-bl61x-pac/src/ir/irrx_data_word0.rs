#[doc = "Register `irrx_data_word0` reader"]
pub type R = crate::R<IrrxDataWord0Spec>;
#[doc = "Field `ir_sts_irrx_data_word0` reader - "]
pub type IrStsIrrxDataWord0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn ir_sts_irrx_data_word0(&self) -> IrStsIrrxDataWord0R {
        IrStsIrrxDataWord0R::new(self.bits)
    }
}
#[doc = "irrx_data_word0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxDataWord0Spec;
impl crate::RegisterSpec for IrrxDataWord0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_data_word0::R`](R) reader structure"]
impl crate::Readable for IrrxDataWord0Spec {}
#[doc = "`reset()` method sets irrx_data_word0 to value 0"]
impl crate::Resettable for IrrxDataWord0Spec {}
