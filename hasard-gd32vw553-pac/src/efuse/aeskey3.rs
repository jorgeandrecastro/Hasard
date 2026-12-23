#[doc = "Register `aeskey3` reader"]
pub type R = crate::R<Aeskey3Spec>;
#[doc = "Register `aeskey3` writer"]
pub type W = crate::W<Aeskey3Spec>;
#[doc = "Field `aeskey` reader - < EFUSE AES key value"]
pub type AeskeyR = crate::FieldReader<u32>;
#[doc = "Field `aeskey` writer - < EFUSE AES key value"]
pub type AeskeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE AES key value"]
    #[inline(always)]
    pub fn aeskey(&self) -> AeskeyR {
        AeskeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE AES key value"]
    #[inline(always)]
    pub fn aeskey(&mut self) -> AeskeyW<'_, Aeskey3Spec> {
        AeskeyW::new(self, 0)
    }
}
#[doc = "< EFUSE firmware AES key register3\n\nYou can [`read`](crate::Reg::read) this register and get [`aeskey3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aeskey3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Aeskey3Spec;
impl crate::RegisterSpec for Aeskey3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aeskey3::R`](R) reader structure"]
impl crate::Readable for Aeskey3Spec {}
#[doc = "`write(|w| ..)` method takes [`aeskey3::W`](W) writer structure"]
impl crate::Writable for Aeskey3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets aeskey3 to value 0"]
impl crate::Resettable for Aeskey3Spec {}
