#[doc = "Register `timer3_cnt` reader"]
pub type R = crate::R<Timer3CntSpec>;
#[doc = "Register `timer3_cnt` writer"]
pub type W = crate::W<Timer3CntSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "timer3_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer3CntSpec;
impl crate::RegisterSpec for Timer3CntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer3_cnt::R`](R) reader structure"]
impl crate::Readable for Timer3CntSpec {}
#[doc = "`write(|w| ..)` method takes [`timer3_cnt::W`](W) writer structure"]
impl crate::Writable for Timer3CntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer3_cnt to value 0"]
impl crate::Resettable for Timer3CntSpec {}
