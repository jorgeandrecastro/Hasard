#[doc = "Register `pwm2_pwm1_t2` reader"]
pub type R = crate::R<Pwm2Pwm1T2Spec>;
#[doc = "Register `pwm2_pwm1_t2` writer"]
pub type W = crate::W<Pwm2Pwm1T2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "pwm2_pwm1_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_t2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_t2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm2Pwm1T2Spec;
impl crate::RegisterSpec for Pwm2Pwm1T2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm2_pwm1_t2::R`](R) reader structure"]
impl crate::Readable for Pwm2Pwm1T2Spec {}
#[doc = "`write(|w| ..)` method takes [`pwm2_pwm1_t2::W`](W) writer structure"]
impl crate::Writable for Pwm2Pwm1T2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm2_pwm1_t2 to value 0"]
impl crate::Resettable for Pwm2Pwm1T2Spec {}
