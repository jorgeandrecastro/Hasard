#[doc = "Register `cfg0` reader"]
pub type R = crate::R<Cfg0Spec>;
#[doc = "Register `cfg0` writer"]
pub type W = crate::W<Cfg0Spec>;
#[doc = "Field `boot_mode` reader - < Boot mode"]
pub type BootModeR = crate::FieldReader;
#[doc = "Field `boot_mode` writer - < Boot mode"]
pub type BootModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - < Boot mode"]
    #[inline(always)]
    pub fn boot_mode(&self) -> BootModeR {
        BootModeR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - < Boot mode"]
    #[inline(always)]
    pub fn boot_mode(&mut self) -> BootModeW<'_, Cfg0Spec> {
        BootModeW::new(self, 0)
    }
}
#[doc = "< SYSCFG configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cfg0Spec;
impl crate::RegisterSpec for Cfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg0::R`](R) reader structure"]
impl crate::Readable for Cfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`cfg0::W`](W) writer structure"]
impl crate::Writable for Cfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cfg0 to value 0"]
impl crate::Resettable for Cfg0Spec {}
