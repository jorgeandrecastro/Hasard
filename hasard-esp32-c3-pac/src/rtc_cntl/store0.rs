#[doc = "Register `STORE0` reader"]
pub type R = crate::R<Store0Spec>;
#[doc = "Register `STORE0` writer"]
pub type W = crate::W<Store0Spec>;
#[doc = "Field `SCRATCH0` reader - reserved register"]
pub type Scratch0R = crate::FieldReader<u32>;
#[doc = "Field `SCRATCH0` writer - reserved register"]
pub type Scratch0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch0(&self) -> Scratch0R {
        Scratch0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reserved register"]
    #[inline(always)]
    pub fn scratch0(&mut self) -> Scratch0W<'_, Store0Spec> {
        Scratch0W::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Store0Spec;
impl crate::RegisterSpec for Store0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`store0::R`](R) reader structure"]
impl crate::Readable for Store0Spec {}
#[doc = "`write(|w| ..)` method takes [`store0::W`](W) writer structure"]
impl crate::Writable for Store0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STORE0 to value 0"]
impl crate::Resettable for Store0Spec {}
