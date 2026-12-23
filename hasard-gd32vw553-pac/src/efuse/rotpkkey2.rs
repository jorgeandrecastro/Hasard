#[doc = "Register `rotpkkey2` reader"]
pub type R = crate::R<Rotpkkey2Spec>;
#[doc = "Register `rotpkkey2` writer"]
pub type W = crate::W<Rotpkkey2Spec>;
#[doc = "Field `rkey` reader - < EFUSE ROTPK or its hash value"]
pub type RkeyR = crate::FieldReader<u32>;
#[doc = "Field `rkey` writer - < EFUSE ROTPK or its hash value"]
pub type RkeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE ROTPK or its hash value"]
    #[inline(always)]
    pub fn rkey(&self) -> RkeyR {
        RkeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE ROTPK or its hash value"]
    #[inline(always)]
    pub fn rkey(&mut self) -> RkeyW<'_, Rotpkkey2Spec> {
        RkeyW::new(self, 0)
    }
}
#[doc = "< EFUSE RoTPK key register2\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rotpkkey2Spec;
impl crate::RegisterSpec for Rotpkkey2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rotpkkey2::R`](R) reader structure"]
impl crate::Readable for Rotpkkey2Spec {}
#[doc = "`write(|w| ..)` method takes [`rotpkkey2::W`](W) writer structure"]
impl crate::Writable for Rotpkkey2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rotpkkey2 to value 0"]
impl crate::Resettable for Rotpkkey2Spec {}
