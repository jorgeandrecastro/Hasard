#[doc = "Register `mcu1_log4` reader"]
pub type R = crate::R<Mcu1Log4Spec>;
#[doc = "Register `mcu1_log4` writer"]
pub type W = crate::W<Mcu1Log4Spec>;
#[doc = "Field `sts_mcu1_sp` reader - "]
pub type StsMcu1SpR = crate::BitReader;
#[doc = "Field `sts_mcu1_pc` reader - "]
pub type StsMcu1PcR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn sts_mcu1_sp(&self) -> StsMcu1SpR {
        StsMcu1SpR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:31"]
    #[inline(always)]
    pub fn sts_mcu1_pc(&self) -> StsMcu1PcR {
        StsMcu1PcR::new((self.bits >> 1) & 0x7fff_ffff)
    }
}
impl W {}
#[doc = "mcu1_log4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcu1Log4Spec;
impl crate::RegisterSpec for Mcu1Log4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcu1_log4::R`](R) reader structure"]
impl crate::Readable for Mcu1Log4Spec {}
#[doc = "`write(|w| ..)` method takes [`mcu1_log4::W`](W) writer structure"]
impl crate::Writable for Mcu1Log4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mcu1_log4 to value 0"]
impl crate::Resettable for Mcu1Log4Spec {}
