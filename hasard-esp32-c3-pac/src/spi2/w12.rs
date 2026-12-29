#[doc = "Register `W12` reader"]
pub type R = crate::R<W12Spec>;
#[doc = "Register `W12` writer"]
pub type W = crate::W<W12Spec>;
#[doc = "Field `BUF12` reader - data buffer"]
pub type Buf12R = crate::FieldReader<u32>;
#[doc = "Field `BUF12` writer - data buffer"]
pub type Buf12W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf12(&self) -> Buf12R {
        Buf12R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf12(&mut self) -> Buf12W<'_, W12Spec> {
        Buf12W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer12\n\nYou can [`read`](crate::Reg::read) this register and get [`w12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W12Spec;
impl crate::RegisterSpec for W12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w12::R`](R) reader structure"]
impl crate::Readable for W12Spec {}
#[doc = "`write(|w| ..)` method takes [`w12::W`](W) writer structure"]
impl crate::Writable for W12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W12 to value 0"]
impl crate::Resettable for W12Spec {}
