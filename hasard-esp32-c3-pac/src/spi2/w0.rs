#[doc = "Register `W0` reader"]
pub type R = crate::R<W0Spec>;
#[doc = "Register `W0` writer"]
pub type W = crate::W<W0Spec>;
#[doc = "Field `BUF0` reader - data buffer"]
pub type Buf0R = crate::FieldReader<u32>;
#[doc = "Field `BUF0` writer - data buffer"]
pub type Buf0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf0(&self) -> Buf0R {
        Buf0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf0(&mut self) -> Buf0W<'_, W0Spec> {
        Buf0W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer0\n\nYou can [`read`](crate::Reg::read) this register and get [`w0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W0Spec;
impl crate::RegisterSpec for W0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w0::R`](R) reader structure"]
impl crate::Readable for W0Spec {}
#[doc = "`write(|w| ..)` method takes [`w0::W`](W) writer structure"]
impl crate::Writable for W0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W0 to value 0"]
impl crate::Resettable for W0Spec {}
