#[doc = "Register `W8` reader"]
pub type R = crate::R<W8Spec>;
#[doc = "Register `W8` writer"]
pub type W = crate::W<W8Spec>;
#[doc = "Field `BUF8` reader - data buffer"]
pub type Buf8R = crate::FieldReader<u32>;
#[doc = "Field `BUF8` writer - data buffer"]
pub type Buf8W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf8(&self) -> Buf8R {
        Buf8R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf8(&mut self) -> Buf8W<'_, W8Spec> {
        Buf8W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer8\n\nYou can [`read`](crate::Reg::read) this register and get [`w8::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w8::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W8Spec;
impl crate::RegisterSpec for W8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w8::R`](R) reader structure"]
impl crate::Readable for W8Spec {}
#[doc = "`write(|w| ..)` method takes [`w8::W`](W) writer structure"]
impl crate::Writable for W8Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W8 to value 0"]
impl crate::Resettable for W8Spec {}
