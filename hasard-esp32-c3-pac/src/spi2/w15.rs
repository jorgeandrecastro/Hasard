#[doc = "Register `W15` reader"]
pub type R = crate::R<W15Spec>;
#[doc = "Register `W15` writer"]
pub type W = crate::W<W15Spec>;
#[doc = "Field `BUF15` reader - data buffer"]
pub type Buf15R = crate::FieldReader<u32>;
#[doc = "Field `BUF15` writer - data buffer"]
pub type Buf15W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf15(&self) -> Buf15R {
        Buf15R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf15(&mut self) -> Buf15W<'_, W15Spec> {
        Buf15W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer15\n\nYou can [`read`](crate::Reg::read) this register and get [`w15::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w15::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W15Spec;
impl crate::RegisterSpec for W15Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w15::R`](R) reader structure"]
impl crate::Readable for W15Spec {}
#[doc = "`write(|w| ..)` method takes [`w15::W`](W) writer structure"]
impl crate::Writable for W15Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W15 to value 0"]
impl crate::Resettable for W15Spec {}
