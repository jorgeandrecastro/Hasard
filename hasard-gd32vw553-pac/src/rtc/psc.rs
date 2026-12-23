#[doc = "Register `psc` reader"]
pub type R = crate::R<PscSpec>;
#[doc = "Register `psc` writer"]
pub type W = crate::W<PscSpec>;
#[doc = "Field `factor_s` reader - < synchronous prescaler factor"]
pub type FactorSR = crate::FieldReader<u16>;
#[doc = "Field `factor_s` writer - < synchronous prescaler factor"]
pub type FactorSW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `factor_a` reader - < asynchronous prescaler factor"]
pub type FactorAR = crate::FieldReader;
#[doc = "Field `factor_a` writer - < asynchronous prescaler factor"]
pub type FactorAW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 0:14 - < synchronous prescaler factor"]
    #[inline(always)]
    pub fn factor_s(&self) -> FactorSR {
        FactorSR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:22 - < asynchronous prescaler factor"]
    #[inline(always)]
    pub fn factor_a(&self) -> FactorAR {
        FactorAR::new(((self.bits >> 16) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:14 - < synchronous prescaler factor"]
    #[inline(always)]
    pub fn factor_s(&mut self) -> FactorSW<'_, PscSpec> {
        FactorSW::new(self, 0)
    }
    #[doc = "Bits 16:22 - < asynchronous prescaler factor"]
    #[inline(always)]
    pub fn factor_a(&mut self) -> FactorAW<'_, PscSpec> {
        FactorAW::new(self, 16)
    }
}
#[doc = "< RTC time prescaler register\n\nYou can [`read`](crate::Reg::read) this register and get [`psc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`psc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PscSpec;
impl crate::RegisterSpec for PscSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`psc::R`](R) reader structure"]
impl crate::Readable for PscSpec {}
#[doc = "`write(|w| ..)` method takes [`psc::W`](W) writer structure"]
impl crate::Writable for PscSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets psc to value 0"]
impl crate::Resettable for PscSpec {}
