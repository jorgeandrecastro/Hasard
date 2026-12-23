#[doc = "Register `ssts` reader"]
pub type R = crate::R<SstsSpec>;
#[doc = "Register `ssts` writer"]
pub type W = crate::W<SstsSpec>;
#[doc = "Field `ssc` reader - < timestamp sub second units"]
pub type SscR = crate::FieldReader<u16>;
#[doc = "Field `ssc` writer - < timestamp sub second units"]
pub type SscW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < timestamp sub second units"]
    #[inline(always)]
    pub fn ssc(&self) -> SscR {
        SscR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < timestamp sub second units"]
    #[inline(always)]
    pub fn ssc(&mut self) -> SscW<'_, SstsSpec> {
        SscW::new(self, 0)
    }
}
#[doc = "< RTC sub second of timestamp register\n\nYou can [`read`](crate::Reg::read) this register and get [`ssts::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ssts::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SstsSpec;
impl crate::RegisterSpec for SstsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ssts::R`](R) reader structure"]
impl crate::Readable for SstsSpec {}
#[doc = "`write(|w| ..)` method takes [`ssts::W`](W) writer structure"]
impl crate::Writable for SstsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ssts to value 0"]
impl crate::Resettable for SstsSpec {}
