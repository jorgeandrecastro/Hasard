#[doc = "Register `W4` reader"]
pub type R = crate::R<W4Spec>;
#[doc = "Register `W4` writer"]
pub type W = crate::W<W4Spec>;
#[doc = "Field `BUF4` reader - data buffer"]
pub type Buf4R = crate::FieldReader<u32>;
#[doc = "Field `BUF4` writer - data buffer"]
pub type Buf4W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf4(&self) -> Buf4R {
        Buf4R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf4(&mut self) -> Buf4W<'_, W4Spec> {
        Buf4W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer4\n\nYou can [`read`](crate::Reg::read) this register and get [`w4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W4Spec;
impl crate::RegisterSpec for W4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w4::R`](R) reader structure"]
impl crate::Readable for W4Spec {}
#[doc = "`write(|w| ..)` method takes [`w4::W`](W) writer structure"]
impl crate::Writable for W4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W4 to value 0"]
impl crate::Resettable for W4Spec {}
