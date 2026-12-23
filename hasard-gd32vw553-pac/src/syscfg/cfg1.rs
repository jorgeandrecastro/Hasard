#[doc = "Register `cfg1` reader"]
pub type R = crate::R<Cfg1Spec>;
#[doc = "Register `cfg1` writer"]
pub type W = crate::W<Cfg1Spec>;
#[doc = "Field `lvd_lock` reader - < LVD lock enable bit"]
pub type LvdLockR = crate::BitReader;
#[doc = "Field `lvd_lock` writer - < LVD lock enable bit"]
pub type LvdLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - < LVD lock enable bit"]
    #[inline(always)]
    pub fn lvd_lock(&self) -> LvdLockR {
        LvdLockR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2 - < LVD lock enable bit"]
    #[inline(always)]
    pub fn lvd_lock(&mut self) -> LvdLockW<'_, Cfg1Spec> {
        LvdLockW::new(self, 2)
    }
}
#[doc = "< SYSCFG configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cfg1Spec;
impl crate::RegisterSpec for Cfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg1::R`](R) reader structure"]
impl crate::Readable for Cfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`cfg1::W`](W) writer structure"]
impl crate::Writable for Cfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cfg1 to value 0"]
impl crate::Resettable for Cfg1Spec {}
