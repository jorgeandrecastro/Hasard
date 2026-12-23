#[doc = "Register `bkp4` reader"]
pub type R = crate::R<Bkp4Spec>;
#[doc = "Register `bkp4` writer"]
pub type W = crate::W<Bkp4Spec>;
#[doc = "Field `data` reader - < backup domain registers"]
pub type DataR = crate::FieldReader<u32>;
#[doc = "Field `data` writer - < backup domain registers"]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < backup domain registers"]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < backup domain registers"]
    #[inline(always)]
    pub fn data(&mut self) -> DataW<'_, Bkp4Spec> {
        DataW::new(self, 0)
    }
}
#[doc = "< RTC backup register\n\nYou can [`read`](crate::Reg::read) this register and get [`bkp4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bkp4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Bkp4Spec;
impl crate::RegisterSpec for Bkp4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bkp4::R`](R) reader structure"]
impl crate::Readable for Bkp4Spec {}
#[doc = "`write(|w| ..)` method takes [`bkp4::W`](W) writer structure"]
impl crate::Writable for Bkp4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bkp4 to value 0"]
impl crate::Resettable for Bkp4Spec {}
