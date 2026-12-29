#[doc = "Register `STORE7` reader"]
pub type R = crate::R<Store7Spec>;
#[doc = "Register `STORE7` writer"]
pub type W = crate::W<Store7Spec>;
#[doc = "Field `SCRATCH7` reader - reserved register"]
pub type Scratch7R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH7` writer - reserved register"]
pub type Scratch7W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch7(&self) -> Scratch7R {
        Scratch7R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch7(&mut self) -> Scratch7W<'_, Store7Spec> {
        Scratch7W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store7Spec;
impl crate::RegisterSpec for Store7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store7::R`](R) reader structure"]
impl crate::Readable for Store7Spec {}
#[doc = "`write(|w| ..)` method takes [`store7::W`](W) writer structure"]
impl crate::Writable for Store7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE7 to value 0"]
impl crate::Resettable for Store7Spec {}
