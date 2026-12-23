#[doc = "Register `ss` reader"]
pub type R = crate::R<SsSpec>;
#[doc = "Register `ss` writer"]
pub type W = crate::W<SsSpec>;
#[doc = "Field `ssc` reader - < sub second value"]
pub type SscR = crate::FieldReader<u16>;
#[doc = "Field `ssc` writer - < sub second value"]
pub type SscW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < sub second value"]
    #[inline(always)]
    pub fn ssc(&self) -> SscR {
        SscR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < sub second value"]
    #[inline(always)]
    pub fn ssc(&mut self) -> SscW<'_, SsSpec> {
        SscW::new(self, 0)
    }
}
#[doc = "< RTC sub second register\n\nYou can [`read`](crate::Reg::read) this register and get [`ss::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ss::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SsSpec;
impl crate::RegisterSpec for SsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ss::R`](R) reader structure"]
impl crate::Readable for SsSpec {}
#[doc = "`write(|w| ..)` method takes [`ss::W`](W) writer structure"]
impl crate::Writable for SsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ss to value 0"]
impl crate::Resettable for SsSpec {}
