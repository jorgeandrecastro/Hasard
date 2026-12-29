#[doc = "Register `STORE4` reader"]
pub type R = crate::R<Store4Spec>;
#[doc = "Register `STORE4` writer"]
pub type W = crate::W<Store4Spec>;
#[doc = "Field `SCRATCH4` reader - reserved register"]
pub type Scratch4R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH4` writer - reserved register"]
pub type Scratch4W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch4(&self) -> Scratch4R {
        Scratch4R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch4(&mut self) -> Scratch4W<'_, Store4Spec> {
        Scratch4W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store4Spec;
impl crate::RegisterSpec for Store4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store4::R`](R) reader structure"]
impl crate::Readable for Store4Spec {}
#[doc = "`write(|w| ..)` method takes [`store4::W`](W) writer structure"]
impl crate::Writable for Store4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE4 to value 0"]
impl crate::Resettable for Store4Spec {}
