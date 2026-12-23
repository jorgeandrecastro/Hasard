#[doc = "Register `puid1` reader"]
pub type R = crate::R<Puid1Spec>;
#[doc = "Register `puid1` writer"]
pub type W = crate::W<Puid1Spec>;
#[doc = "Field `uid` reader - < EFUSE MCU UID value"]
pub type UidR = crate::FieldReader<u32>;
#[doc = "Field `uid` writer - < EFUSE MCU UID value"]
pub type UidW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE MCU UID value"]
    #[inline(always)]
    pub fn uid(&self) -> UidR {
        UidR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE MCU UID value"]
    #[inline(always)]
    pub fn uid(&mut self) -> UidW<'_, Puid1Spec> {
        UidW::new(self, 0)
    }
}
#[doc = "< EFUSE product UID register1\n\nYou can [`read`](crate::Reg::read) this register and get [`puid1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`puid1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Puid1Spec;
impl crate::RegisterSpec for Puid1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`puid1::R`](R) reader structure"]
impl crate::Readable for Puid1Spec {}
#[doc = "`write(|w| ..)` method takes [`puid1::W`](W) writer structure"]
impl crate::Writable for Puid1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets puid1 to value 0"]
impl crate::Resettable for Puid1Spec {}
