#[doc = "Register `timer1_cnt` reader"]
pub type R = crate::R<Timer1CntSpec>;
#[doc = "Register `timer1_cnt` writer"]
pub type W = crate::W<Timer1CntSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "timer1_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer1_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer1_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer1CntSpec;
impl crate::RegisterSpec for Timer1CntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer1_cnt::R`](R) reader structure"]
impl crate::Readable for Timer1CntSpec {}
#[doc = "`write(|w| ..)` method takes [`timer1_cnt::W`](W) writer structure"]
impl crate::Writable for Timer1CntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer1_cnt to value 0"]
impl crate::Resettable for Timer1CntSpec {}
