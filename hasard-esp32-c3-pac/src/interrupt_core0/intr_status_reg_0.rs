#[doc = "Register `INTR_STATUS_REG_0` reader"]
pub type R = crate::R<IntrStatusReg0Spec>;
#[doc = "Field `INTR_STATUS_0` reader - reg_core0_intr_status_0"]
pub type IntrStatus0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core0_intr_status_0"]
    #[inline(always)]
    pub fn intr_status_0(&self) -> IntrStatus0R {
        IntrStatus0R::new(self.bits)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status_reg_0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntrStatusReg0Spec;
impl crate::RegisterSpec for IntrStatusReg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intr_status_reg_0::R`](R) reader structure"]
impl crate::Readable for IntrStatusReg0Spec {}
#[doc = "`reset()` method sets INTR_STATUS_REG_0 to value 0"]
impl crate::Resettable for IntrStatusReg0Spec {}
