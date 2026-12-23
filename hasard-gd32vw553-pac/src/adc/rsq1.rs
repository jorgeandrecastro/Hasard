#[doc = "Register `rsq1` reader"]
pub type R = crate::R<Rsq1Spec>;
#[doc = "Register `rsq1` writer"]
pub type W = crate::W<Rsq1Spec>;
#[doc = "Field `rsqn` reader - < x(x = 0..8) conversion in routine sequence"]
pub type RsqnR = crate::FieldReader;
#[doc = "Field `rsqn` writer - < x(x = 0..8) conversion in routine sequence"]
pub type RsqnW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - < x(x = 0..8) conversion in routine sequence"]
    #[inline(always)]
    pub fn rsqn(&self) -> RsqnR {
        RsqnR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - < x(x = 0..8) conversion in routine sequence"]
    #[inline(always)]
    pub fn rsqn(&mut self) -> RsqnW<'_, Rsq1Spec> {
        RsqnW::new(self, 0)
    }
}
#[doc = "< ADC routine sequence register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rsq1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsq1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rsq1Spec;
impl crate::RegisterSpec for Rsq1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rsq1::R`](R) reader structure"]
impl crate::Readable for Rsq1Spec {}
#[doc = "`write(|w| ..)` method takes [`rsq1::W`](W) writer structure"]
impl crate::Writable for Rsq1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rsq1 to value 0"]
impl crate::Resettable for Rsq1Spec {}
