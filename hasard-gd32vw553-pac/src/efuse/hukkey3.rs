#[doc = "Register `hukkey3` reader"]
pub type R = crate::R<Hukkey3Spec>;
#[doc = "Register `hukkey3` writer"]
pub type W = crate::W<Hukkey3Spec>;
#[doc = "Field `hkey` reader - < EFUSE HUK value"]
pub type HkeyR = crate::FieldReader<u32>;
#[doc = "Field `hkey` writer - < EFUSE HUK value"]
pub type HkeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE HUK value"]
    #[inline(always)]
    pub fn hkey(&self) -> HkeyR {
        HkeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE HUK value"]
    #[inline(always)]
    pub fn hkey(&mut self) -> HkeyW<'_, Hukkey3Spec> {
        HkeyW::new(self, 0)
    }
}
#[doc = "< EFUSE HUK key register3\n\nYou can [`read`](crate::Reg::read) this register and get [`hukkey3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hukkey3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Hukkey3Spec;
impl crate::RegisterSpec for Hukkey3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hukkey3::R`](R) reader structure"]
impl crate::Readable for Hukkey3Spec {}
#[doc = "`write(|w| ..)` method takes [`hukkey3::W`](W) writer structure"]
impl crate::Writable for Hukkey3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets hukkey3 to value 0"]
impl crate::Resettable for Hukkey3Spec {}
