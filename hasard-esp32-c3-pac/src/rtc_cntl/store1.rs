#[doc = "Register `STORE1` reader"]
pub type R = crate::R<Store1Spec>;
#[doc = "Register `STORE1` writer"]
pub type W = crate::W<Store1Spec>;
#[doc = "Field `SCRATCH1` reader - reserved register"]
pub type Scratch1R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH1` writer - reserved register"]
pub type Scratch1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch1(&self) -> Scratch1R {
        Scratch1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch1(&mut self) -> Scratch1W<'_, Store1Spec> {
        Scratch1W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store1Spec;
impl crate::RegisterSpec for Store1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store1::R`](R) reader structure"]
impl crate::Readable for Store1Spec {}
#[doc = "`write(|w| ..)` method takes [`store1::W`](W) writer structure"]
impl crate::Writable for Store1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE1 to value 0"]
impl crate::Resettable for Store1Spec {}
