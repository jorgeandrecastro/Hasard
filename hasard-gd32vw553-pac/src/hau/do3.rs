#[doc = "Register `do3` reader"]
pub type R = crate::R<Do3Spec>;
#[doc = "Register `do3` writer"]
pub type W = crate::W<Do3Spec>;
#[doc = "Field `dox` reader - < message digest result of hash algorithm"]
pub type DoxR = crate::FieldReader<u32>;
#[doc = "Field `dox` writer - < message digest result of hash algorithm"]
pub type DoxW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < message digest result of hash algorithm"]
    #[inline(always)]
    pub fn dox(&self) -> DoxR {
        DoxR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < message digest result of hash algorithm"]
    #[inline(always)]
    pub fn dox(&mut self) -> DoxW<'_, Do3Spec> {
        DoxW::new(self, 0)
    }
}
#[doc = "< data output register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`do3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Do3Spec;
impl crate::RegisterSpec for Do3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`do3::R`](R) reader structure"]
impl crate::Readable for Do3Spec {}
#[doc = "`write(|w| ..)` method takes [`do3::W`](W) writer structure"]
impl crate::Writable for Do3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets do3 to value 0"]
impl crate::Resettable for Do3Spec {}
