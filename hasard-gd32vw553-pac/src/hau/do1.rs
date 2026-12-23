#[doc = "Register `do1` reader"]
pub type R = crate::R<Do1Spec>;
#[doc = "Register `do1` writer"]
pub type W = crate::W<Do1Spec>;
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
    pub fn dox(&mut self) -> DoxW<'_, Do1Spec> {
        DoxW::new(self, 0)
    }
}
#[doc = "< data output register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`do1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Do1Spec;
impl crate::RegisterSpec for Do1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`do1::R`](R) reader structure"]
impl crate::Readable for Do1Spec {}
#[doc = "`write(|w| ..)` method takes [`do1::W`](W) writer structure"]
impl crate::Writable for Do1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets do1 to value 0"]
impl crate::Resettable for Do1Spec {}
