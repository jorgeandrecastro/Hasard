#[doc = "Register `RSA_INT_MAP` reader"]
pub type R = crate::R<RsaIntMapSpec>;
#[doc = "Register `RSA_INT_MAP` writer"]
pub type W = crate::W<RsaIntMapSpec>;
#[doc = "Field `RSA_INT_MAP` reader - reg_core0_rsa_int_map"]
pub type RsaIntMapR = crate::FieldReader;
#[doc = "Field `RSA_INT_MAP` writer - reg_core0_rsa_int_map"]
pub type RsaIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rsa_int_map"]
    #[inline(always)]
    pub fn rsa_int_map(&self) -> RsaIntMapR {
        RsaIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rsa_int_map"]
    #[inline(always)]
    pub fn rsa_int_map(&mut self) -> RsaIntMapW<'_, RsaIntMapSpec> {
        RsaIntMapW::new(self, 0)
    }
}
#[doc = "rsa intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rsa_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsa_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RsaIntMapSpec;
impl crate::RegisterSpec for RsaIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rsa_int_map::R`](R) reader structure"]
impl crate::Readable for RsaIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rsa_int_map::W`](W) writer structure"]
impl crate::Writable for RsaIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RSA_INT_MAP to value 0"]
impl crate::Resettable for RsaIntMapSpec {}
