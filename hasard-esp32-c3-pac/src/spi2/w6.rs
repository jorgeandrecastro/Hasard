#[doc = "Register `W6` reader"]
pub type R = crate::R<W6Spec>;
#[doc = "Register `W6` writer"]
pub type W = crate::W<W6Spec>;
#[doc = "Field `BUF6` reader - data buffer"]
pub type Buf6R = crate::FieldReader<u32>;
#[doc = "Field `BUF6` writer - data buffer"]
pub type Buf6W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf6(&self) -> Buf6R {
        Buf6R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf6(&mut self) -> Buf6W<'_, W6Spec> {
        Buf6W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer6\n\nYou can [`read`](crate::Reg::read) this register and get [`w6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W6Spec;
impl crate::RegisterSpec for W6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w6::R`](R) reader structure"]
impl crate::Readable for W6Spec {}
#[doc = "`write(|w| ..)` method takes [`w6::W`](W) writer structure"]
impl crate::Writable for W6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W6 to value 0"]
impl crate::Resettable for W6Spec {}
