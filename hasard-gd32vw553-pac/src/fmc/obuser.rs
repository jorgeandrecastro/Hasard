#[doc = "Register `obuser` reader"]
pub type R = crate::R<ObuserSpec>;
#[doc = "Register `obuser` writer"]
pub type W = crate::W<ObuserSpec>;
#[doc = "Field `user` reader - < option bytes user value"]
pub type UserR = crate::FieldReader<u32>;
#[doc = "Field `user` writer - < option bytes user value"]
pub type UserW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < option bytes user value"]
    #[inline(always)]
    pub fn user(&self) -> UserR {
        UserR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < option bytes user value"]
    #[inline(always)]
    pub fn user(&mut self) -> UserW<'_, ObuserSpec> {
        UserW::new(self, 0)
    }
}
#[doc = "< FMC option byte user register\n\nYou can [`read`](crate::Reg::read) this register and get [`obuser::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obuser::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ObuserSpec;
impl crate::RegisterSpec for ObuserSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obuser::R`](R) reader structure"]
impl crate::Readable for ObuserSpec {}
#[doc = "`write(|w| ..)` method takes [`obuser::W`](W) writer structure"]
impl crate::Writable for ObuserSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obuser to value 0"]
impl crate::Resettable for ObuserSpec {}
