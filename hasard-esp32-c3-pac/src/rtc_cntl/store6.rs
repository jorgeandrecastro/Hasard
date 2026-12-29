#[doc = "Register `STORE6` reader"]
pub type R = crate::R<Store6Spec>;
#[doc = "Register `STORE6` writer"]
pub type W = crate::W<Store6Spec>;
#[doc = "Field `SCRATCH6` reader - reserved register"]
pub type Scratch6R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH6` writer - reserved register"]
pub type Scratch6W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch6(&self) -> Scratch6R {
        Scratch6R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch6(&mut self) -> Scratch6W<'_, Store6Spec> {
        Scratch6W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store6Spec;
impl crate::RegisterSpec for Store6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store6::R`](R) reader structure"]
impl crate::Readable for Store6Spec {}
#[doc = "`write(|w| ..)` method takes [`store6::W`](W) writer structure"]
impl crate::Writable for Store6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE6 to value 0"]
impl crate::Resettable for Store6Spec {}
