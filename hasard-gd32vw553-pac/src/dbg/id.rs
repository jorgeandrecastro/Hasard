#[doc = "Register `id` reader"]
pub type R = crate::R<IdSpec>;
#[doc = "Register `id` writer"]
pub type W = crate::W<IdSpec>;
#[doc = "Field `id_code` reader - < DBG ID code values"]
pub type IdCodeR = crate::FieldReader<u32>;
#[doc = "Field `id_code` writer - < DBG ID code values"]
pub type IdCodeW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < DBG ID code values"]
    #[inline(always)]
    pub fn id_code(&self) -> IdCodeR {
        IdCodeR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < DBG ID code values"]
    #[inline(always)]
    pub fn id_code(&mut self) -> IdCodeW<'_, IdSpec> {
        IdCodeW::new(self, 0)
    }
}
#[doc = "< DBG_ID code register\n\nYou can [`read`](crate::Reg::read) this register and get [`id::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`id::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IdSpec;
impl crate::RegisterSpec for IdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`id::R`](R) reader structure"]
impl crate::Readable for IdSpec {}
#[doc = "`write(|w| ..)` method takes [`id::W`](W) writer structure"]
impl crate::Writable for IdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets id to value 0"]
impl crate::Resettable for IdSpec {}
