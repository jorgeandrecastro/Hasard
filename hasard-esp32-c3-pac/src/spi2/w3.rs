#[doc = "Register `W3` reader"]
pub type R = crate::R<W3Spec>;
#[doc = "Register `W3` writer"]
pub type W = crate::W<W3Spec>;
#[doc = "Field `BUF3` reader - data buffer"]
pub type Buf3R = crate::FieldReader<u32>;
#[doc = "Field `BUF3` writer - data buffer"]
pub type Buf3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf3(&self) -> Buf3R {
        Buf3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf3(&mut self) -> Buf3W<'_, W3Spec> {
        Buf3W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer3\n\nYou can [`read`](crate::Reg::read) this register and get [`w3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W3Spec;
impl crate::RegisterSpec for W3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w3::R`](R) reader structure"]
impl crate::Readable for W3Spec {}
#[doc = "`write(|w| ..)` method takes [`w3::W`](W) writer structure"]
impl crate::Writable for W3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W3 to value 0"]
impl crate::Resettable for W3Spec {}
