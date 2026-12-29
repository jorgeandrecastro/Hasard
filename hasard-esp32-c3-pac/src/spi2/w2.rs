#[doc = "Register `W2` reader"]
pub type R = crate::R<W2Spec>;
#[doc = "Register `W2` writer"]
pub type W = crate::W<W2Spec>;
#[doc = "Field `BUF2` reader - data buffer"]
pub type Buf2R = crate::FieldReader<u32>;
#[doc = "Field `BUF2` writer - data buffer"]
pub type Buf2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf2(&self) -> Buf2R {
        Buf2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf2(&mut self) -> Buf2W<'_, W2Spec> {
        Buf2W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer2\n\nYou can [`read`](crate::Reg::read) this register and get [`w2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W2Spec;
impl crate::RegisterSpec for W2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w2::R`](R) reader structure"]
impl crate::Readable for W2Spec {}
#[doc = "`write(|w| ..)` method takes [`w2::W`](W) writer structure"]
impl crate::Writable for W2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W2 to value 0"]
impl crate::Resettable for W2Spec {}
