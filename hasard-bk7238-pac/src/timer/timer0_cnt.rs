#[doc = "Register `timer0_cnt` reader"]
pub type R = crate::R<Timer0CntSpec>;
#[doc = "Register `timer0_cnt` writer"]
pub type W = crate::W<Timer0CntSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "timer0_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer0CntSpec;
impl crate::RegisterSpec for Timer0CntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer0_cnt::R`](R) reader structure"]
impl crate::Readable for Timer0CntSpec {}
#[doc = "`write(|w| ..)` method takes [`timer0_cnt::W`](W) writer structure"]
impl crate::Writable for Timer0CntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer0_cnt to value 0"]
impl crate::Resettable for Timer0CntSpec {}
