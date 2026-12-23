#[doc = "Register `pid0` reader"]
pub type R = crate::R<Pid0Spec>;
#[doc = "Register `pid0` writer"]
pub type W = crate::W<Pid0Spec>;
#[doc = "Field `pid0` reader - < product ID 0"]
pub type Pid0R = crate::FieldReader<u32>;
#[doc = "Field `pid0` writer - < product ID 0"]
pub type Pid0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < product ID 0"]
    #[inline(always)]
    pub fn pid0(&self) -> Pid0R {
        Pid0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < product ID 0"]
    #[inline(always)]
    pub fn pid0(&mut self) -> Pid0W<'_, Pid0Spec> {
        Pid0W::new(self, 0)
    }
}
#[doc = "< FMC product ID0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pid0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pid0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pid0Spec;
impl crate::RegisterSpec for Pid0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pid0::R`](R) reader structure"]
impl crate::Readable for Pid0Spec {}
#[doc = "`write(|w| ..)` method takes [`pid0::W`](W) writer structure"]
impl crate::Writable for Pid0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pid0 to value 0"]
impl crate::Resettable for Pid0Spec {}
