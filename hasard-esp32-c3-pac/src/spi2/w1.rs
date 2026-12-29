#[doc = "Register `W1` reader"]
pub type R = crate::R<W1Spec>;
#[doc = "Register `W1` writer"]
pub type W = crate::W<W1Spec>;
#[doc = "Field `BUF1` reader - data buffer"]
pub type Buf1R = crate::FieldReader<u32>;
#[doc = "Field `BUF1` writer - data buffer"]
pub type Buf1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf1(&self) -> Buf1R {
        Buf1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf1(&mut self) -> Buf1W<'_, W1Spec> {
        Buf1W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer1\n\nYou can [`read`](crate::Reg::read) this register and get [`w1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W1Spec;
impl crate::RegisterSpec for W1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w1::R`](R) reader structure"]
impl crate::Readable for W1Spec {}
#[doc = "`write(|w| ..)` method takes [`w1::W`](W) writer structure"]
impl crate::Writable for W1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W1 to value 0"]
impl crate::Resettable for W1Spec {}
