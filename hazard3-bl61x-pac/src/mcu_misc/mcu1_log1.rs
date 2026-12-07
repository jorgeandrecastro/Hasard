#[doc = "Register `mcu1_log1` reader"]
pub type R = crate::R<Mcu1Log1Spec>;
#[doc = "Register `mcu1_log1` writer"]
pub type W = crate::W<Mcu1Log1Spec>;
#[doc = "Field `sts_mcu1_mcause` reader - "]
pub type StsMcu1McauseR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn sts_mcu1_mcause(&self) -> StsMcu1McauseR {
        StsMcu1McauseR::new(self.bits)
    }
}
impl W {}
#[doc = "mcu1_log1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcu1Log1Spec;
impl crate::RegisterSpec for Mcu1Log1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcu1_log1::R`](R) reader structure"]
impl crate::Readable for Mcu1Log1Spec {}
#[doc = "`write(|w| ..)` method takes [`mcu1_log1::W`](W) writer structure"]
impl crate::Writable for Mcu1Log1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mcu1_log1 to value 0"]
impl crate::Resettable for Mcu1Log1Spec {}
