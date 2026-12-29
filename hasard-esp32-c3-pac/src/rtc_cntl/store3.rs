#[doc = "Register `STORE3` reader"]
pub type R = crate::R<Store3Spec>;
#[doc = "Register `STORE3` writer"]
pub type W = crate::W<Store3Spec>;
#[doc = "Field `SCRATCH3` reader - reserved register"]
pub type Scratch3R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH3` writer - reserved register"]
pub type Scratch3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch3(&self) -> Scratch3R {
        Scratch3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch3(&mut self) -> Scratch3W<'_, Store3Spec> {
        Scratch3W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store3Spec;
impl crate::RegisterSpec for Store3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store3::R`](R) reader structure"]
impl crate::Readable for Store3Spec {}
#[doc = "`write(|w| ..)` method takes [`store3::W`](W) writer structure"]
impl crate::Writable for Store3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE3 to value 0"]
impl crate::Resettable for Store3Spec {}
