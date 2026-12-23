#[doc = "Register `res2` reader"]
pub type R = crate::R<Res2Spec>;
#[doc = "Register `res2` writer"]
pub type W = crate::W<Res2Spec>;
#[doc = "Field `res` reader - < EFUSE reserved data"]
pub type ResR = crate::FieldReader<u32>;
#[doc = "Field `res` writer - < EFUSE reserved data"]
pub type ResW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE reserved data"]
    #[inline(always)]
    pub fn res(&self) -> ResR {
        ResR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE reserved data"]
    #[inline(always)]
    pub fn res(&mut self) -> ResW<'_, Res2Spec> {
        ResW::new(self, 0)
    }
}
#[doc = "< EFUSE reserved register2\n\nYou can [`read`](crate::Reg::read) this register and get [`res2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`res2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Res2Spec;
impl crate::RegisterSpec for Res2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`res2::R`](R) reader structure"]
impl crate::Readable for Res2Spec {}
#[doc = "`write(|w| ..)` method takes [`res2::W`](W) writer structure"]
impl crate::Writable for Res2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets res2 to value 0"]
impl crate::Resettable for Res2Spec {}
