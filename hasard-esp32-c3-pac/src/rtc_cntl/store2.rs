#[doc = "Register `STORE2` reader"]
pub type R = crate::R<Store2Spec>;
#[doc = "Register `STORE2` writer"]
pub type W = crate::W<Store2Spec>;
#[doc = "Field `SCRATCH2` reader - reserved register"]
pub type Scratch2R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH2` writer - reserved register"]
pub type Scratch2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch2(&self) -> Scratch2R {
        Scratch2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch2(&mut self) -> Scratch2W<'_, Store2Spec> {
        Scratch2W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store2Spec;
impl crate::RegisterSpec for Store2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store2::R`](R) reader structure"]
impl crate::Readable for Store2Spec {}
#[doc = "`write(|w| ..)` method takes [`store2::W`](W) writer structure"]
impl crate::Writable for Store2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE2 to value 0"]
impl crate::Resettable for Store2Spec {}
