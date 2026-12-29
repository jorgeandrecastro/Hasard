#[doc = "Register `W7` reader"]
pub type R = crate::R<W7Spec>;
#[doc = "Register `W7` writer"]
pub type W = crate::W<W7Spec>;
#[doc = "Field `BUF7` reader - data buffer"]
pub type Buf7R = crate::FieldReader<u32>;
#[doc = "Field `BUF7` writer - data buffer"]
pub type Buf7W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf7(&self) -> Buf7R {
        Buf7R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf7(&mut self) -> Buf7W<'_, W7Spec> {
        Buf7W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer7\n\nYou can [`read`](crate::Reg::read) this register and get [`w7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W7Spec;
impl crate::RegisterSpec for W7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w7::R`](R) reader structure"]
impl crate::Readable for W7Spec {}
#[doc = "`write(|w| ..)` method takes [`w7::W`](W) writer structure"]
impl crate::Writable for W7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W7 to value 0"]
impl crate::Resettable for W7Spec {}
