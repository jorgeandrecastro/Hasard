#[doc = "Register `W13` reader"]
pub type R = crate::R<W13Spec>;
#[doc = "Register `W13` writer"]
pub type W = crate::W<W13Spec>;
#[doc = "Field `BUF13` reader - data buffer"]
pub type Buf13R = crate::FieldReader<u32>;
#[doc = "Field `BUF13` writer - data buffer"]
pub type Buf13W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf13(&self) -> Buf13R {
        Buf13R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - data buffer"]
    #[inline(always)]
    pub fn buf13(&mut self) -> Buf13W<'_, W13Spec> {
        Buf13W::new(self, 0)
    }
}
#[doc = "SPI CPU-controlled buffer13\n\nYou can [`read`](crate::Reg::read) this register and get [`w13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`w13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct W13Spec;
impl crate::RegisterSpec for W13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`w13::R`](R) reader structure"]
impl crate::Readable for W13Spec {}
#[doc = "`write(|w| ..)` method takes [`w13::W`](W) writer structure"]
impl crate::Writable for W13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets W13 to value 0"]
impl crate::Resettable for W13Spec {}
