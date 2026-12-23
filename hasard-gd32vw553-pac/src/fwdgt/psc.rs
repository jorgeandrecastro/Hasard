#[doc = "Register `psc` reader"]
pub type R = crate::R<PscSpec>;
#[doc = "Register `psc` writer"]
pub type W = crate::W<PscSpec>;
#[doc = "Field `psc` reader - < FWDGT prescaler divider value"]
pub type PscR = crate::FieldReader;
#[doc = "Field `psc` writer - < FWDGT prescaler divider value"]
pub type PscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - < FWDGT prescaler divider value"]
    #[inline(always)]
    pub fn psc(&self) -> PscR {
        PscR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - < FWDGT prescaler divider value"]
    #[inline(always)]
    pub fn psc(&mut self) -> PscW<'_, PscSpec> {
        PscW::new(self, 0)
    }
}
#[doc = "< FWDGT prescaler register\n\nYou can [`read`](crate::Reg::read) this register and get [`psc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`psc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
