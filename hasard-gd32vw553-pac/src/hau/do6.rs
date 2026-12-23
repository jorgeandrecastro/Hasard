#[doc = "Register `do6` reader"]
pub type R = crate::R<Do6Spec>;
#[doc = "Register `do6` writer"]
pub type W = crate::W<Do6Spec>;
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
    pub fn dox(&mut self) -> DoxW<'_, Do6Spec> {
        DoxW::new(self, 0)
    }
}
#[doc = "< data output register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`do6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Do6Spec;
impl crate::RegisterSpec for Do6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`do6::R`](R) reader structure"]
impl crate::Readable for Do6Spec {}
#[doc = "`write(|w| ..)` method takes [`do6::W`](W) writer structure"]
impl crate::Writable for Do6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets do6 to value 0"]
impl crate::Resettable for Do6Spec {}
