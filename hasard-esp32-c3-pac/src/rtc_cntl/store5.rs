#[doc = "Register `STORE5` reader"]
pub type R = crate::R<Store5Spec>;
#[doc = "Register `STORE5` writer"]
pub type W = crate::W<Store5Spec>;
#[doc = "Field `SCRATCH5` reader - reserved register"]
pub type Scratch5R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH5` writer - reserved register"]
pub type Scratch5W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch5(&self) -> Scratch5R {
        Scratch5R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch5(&mut self) -> Scratch5W<'_, Store5Spec> {
        Scratch5W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store5Spec;
impl crate::RegisterSpec for Store5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store5::R`](R) reader structure"]
impl crate::Readable for Store5Spec {}
#[doc = "`write(|w| ..)` method takes [`store5::W`](W) writer structure"]
impl crate::Writable for Store5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE5 to value 0"]
impl crate::Resettable for Store5Spec {}
