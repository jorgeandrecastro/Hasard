#[doc = "Register `CH%sDATA` reader"]
pub type R = crate::R<ChdataSpec>;
#[doc = "Register `CH%sDATA` writer"]
pub type W = crate::W<ChdataSpec>;
#[doc = "Field `DATA` reader - Reserved."]
pub type DataR = crate::FieldReader<u32>;
#[doc = "Field `DATA` writer - Reserved."]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Reserved."]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Reserved."]
    #[inline(always)]
    pub fn data(&mut self) -> DataW<'_, ChdataSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "RMT_CH%sDATA_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`chdata::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chdata::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChdataSpec;
impl crate::RegisterSpec for ChdataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chdata::R`](R) reader structure"]
impl crate::Readable for ChdataSpec {}
#[doc = "`write(|w| ..)` method takes [`chdata::W`](W) writer structure"]
impl crate::Writable for ChdataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%sDATA to value 0"]
impl crate::Resettable for ChdataSpec {}
