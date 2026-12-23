#[doc = "Register `do2` reader"]
pub type R = crate::R<Do2Spec>;
#[doc = "Register `do2` writer"]
pub type W = crate::W<Do2Spec>;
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
    pub fn dox(&mut self) -> DoxW<'_, Do2Spec> {
        DoxW::new(self, 0)
    }
}
#[doc = "< data output register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`do2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Do2Spec;
impl crate::RegisterSpec for Do2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`do2::R`](R) reader structure"]
impl crate::Readable for Do2Spec {}
#[doc = "`write(|w| ..)` method takes [`do2::W`](W) writer structure"]
impl crate::Writable for Do2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets do2 to value 0"]
impl crate::Resettable for Do2Spec {}
