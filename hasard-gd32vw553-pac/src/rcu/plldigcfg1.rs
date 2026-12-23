#[doc = "Register `plldigcfg1` reader"]
pub type R = crate::R<Plldigcfg1Spec>;
#[doc = "Register `plldigcfg1` writer"]
pub type W = crate::W<Plldigcfg1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< PLLDIG configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`plldigcfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plldigcfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Plldigcfg1Spec;
impl crate::RegisterSpec for Plldigcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`plldigcfg1::R`](R) reader structure"]
impl crate::Readable for Plldigcfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`plldigcfg1::W`](W) writer structure"]
impl crate::Writable for Plldigcfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets plldigcfg1 to value 0"]
impl crate::Resettable for Plldigcfg1Spec {}
