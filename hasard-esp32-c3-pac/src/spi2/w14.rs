#[doc = "Register `W14` reader"]
pub type R = crate::R<W14Spec>;
#[doc = "Register `W14` writer"]
pub type W = crate::W<W14Spec>;
#[doc = "Field `BUF14` reader - data buffer"]
pub type Buf14R = crate::FieldReader<u32>;
#[doc = "Field `BUF14` writer - data buffer"]
pub type Buf14W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf14(&self) -> Buf14R {
        Buf14R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf14(&mut self) -> Buf14W<'_, W14Spec> {
        Buf14W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer14\n\nYou can [`read`](crate::Reg::read) this register and get [`w14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W14Spec;
impl crate::RegisterSpec for W14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w14::R`](R) reader structure"]
impl crate::Readable for W14Spec {}
#[doc = "`write(|w| ..)` method takes [`w14::W`](W) writer structure"]
impl crate::Writable for W14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W14 to value 0"]
impl crate::Resettable for W14Spec {}
