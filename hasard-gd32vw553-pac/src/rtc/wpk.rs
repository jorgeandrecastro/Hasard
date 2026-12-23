#[doc = "Register `wpk` reader"]
pub type R = crate::R<WpkSpec>;
#[doc = "Register `wpk` writer"]
pub type W = crate::W<WpkSpec>;
#[doc = "Field `wpk` reader - < key for write protection"]
pub type WpkR = crate::FieldReader;
#[doc = "Field `wpk` writer - < key for write protection"]
pub type WpkW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - < key for write protection"]
    #[inline(always)]
    pub fn wpk(&self) -> WpkR {
        WpkR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - < key for write protection"]
    #[inline(always)]
    pub fn wpk(&mut self) -> WpkW<'_, WpkSpec> {
        WpkW::new(self, 0)
    }
}
#[doc = "< RTC write protection key register\n\nYou can [`read`](crate::Reg::read) this register and get [`wpk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wpk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WpkSpec;
impl crate::RegisterSpec for WpkSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wpk::R`](R) reader structure"]
impl crate::Readable for WpkSpec {}
#[doc = "`write(|w| ..)` method takes [`wpk::W`](W) writer structure"]
impl crate::Writable for WpkSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wpk to value 0"]
impl crate::Resettable for WpkSpec {}
