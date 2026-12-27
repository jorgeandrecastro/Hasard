#[doc = "Register `timer2_cnt` reader"]
pub type R = crate::R<Timer2CntSpec>;
#[doc = "Register `timer2_cnt` writer"]
pub type W = crate::W<Timer2CntSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "timer2_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer2CntSpec;
impl crate::RegisterSpec for Timer2CntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer2_cnt::R`](R) reader structure"]
impl crate::Readable for Timer2CntSpec {}
#[doc = "`write(|w| ..)` method takes [`timer2_cnt::W`](W) writer structure"]
impl crate::Writable for Timer2CntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer2_cnt to value 0"]
impl crate::Resettable for Timer2CntSpec {}
