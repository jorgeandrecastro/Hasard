#[doc = "Register `pid1` reader"]
pub type R = crate::R<Pid1Spec>;
#[doc = "Register `pid1` writer"]
pub type W = crate::W<Pid1Spec>;
#[doc = "Field `pid1` reader - < product ID 1"]
pub type Pid1R = crate::FieldReader<u16>;
#[doc = "Field `pid1` writer - < product ID 1"]
pub type Pid1W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < product ID 1"]
    #[inline(always)]
    pub fn pid1(&self) -> Pid1R {
        Pid1R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < product ID 1"]
    #[inline(always)]
    pub fn pid1(&mut self) -> Pid1W<'_, Pid1Spec> {
        Pid1W::new(self, 0)
    }
}
#[doc = "< FMC product ID1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pid1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pid1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pid1Spec;
impl crate::RegisterSpec for Pid1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pid1::R`](R) reader structure"]
impl crate::Readable for Pid1Spec {}
#[doc = "`write(|w| ..)` method takes [`pid1::W`](W) writer structure"]
impl crate::Writable for Pid1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pid1 to value 0"]
impl crate::Resettable for Pid1Spec {}
