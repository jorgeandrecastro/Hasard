#[doc = "Register `INTR_STATUS_REG_1` reader"]
pub type R = crate::R<IntrStatusReg1Spec>;
#[doc = "Field `INTR_STATUS_1` reader - reg_core0_intr_status_1"]
pub type IntrStatus1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core0_intr_status_1"]
    #[inline(always)]
    pub fn intr_status_1(&self) -> IntrStatus1R {
        IntrStatus1R::new(self.bits)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status_reg_1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntrStatusReg1Spec;
impl crate::RegisterSpec for IntrStatusReg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intr_status_reg_1::R`](R) reader structure"]
impl crate::Readable for IntrStatusReg1Spec {}
#[doc = "`reset()` method sets INTR_STATUS_REG_1 to value 0"]
impl crate::Resettable for IntrStatusReg1Spec {}
