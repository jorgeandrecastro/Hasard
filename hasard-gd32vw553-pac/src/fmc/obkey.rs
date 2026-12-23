#[doc = "Register `obkey` reader"]
pub type R = crate::R<ObkeySpec>;
#[doc = "Register `obkey` writer"]
pub type W = crate::W<ObkeySpec>;
#[doc = "Field `obkey` reader - < option bytes unlock key"]
pub type ObkeyR = crate::FieldReader<u32>;
#[doc = "Field `obkey` writer - < option bytes unlock key"]
pub type ObkeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < option bytes unlock key"]
    #[inline(always)]
    pub fn obkey(&self) -> ObkeyR {
        ObkeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < option bytes unlock key"]
    #[inline(always)]
    pub fn obkey(&mut self) -> ObkeyW<'_, ObkeySpec> {
        ObkeyW::new(self, 0)
    }
}
#[doc = "< FMC option bytes unlock key register\n\nYou can [`read`](crate::Reg::read) this register and get [`obkey::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obkey::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ObkeySpec;
impl crate::RegisterSpec for ObkeySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obkey::R`](R) reader structure"]
impl crate::Readable for ObkeySpec {}
#[doc = "`write(|w| ..)` method takes [`obkey::W`](W) writer structure"]
impl crate::Writable for ObkeySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obkey to value 0"]
impl crate::Resettable for ObkeySpec {}
