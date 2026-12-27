#[doc = "Register `pwm0_pwm1_t1` reader"]
pub type R = crate::R<Pwm0Pwm1T1Spec>;
#[doc = "Register `pwm0_pwm1_t1` writer"]
pub type W = crate::W<Pwm0Pwm1T1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "pwm0_pwm1_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_t1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_t1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm0Pwm1T1Spec;
impl crate::RegisterSpec for Pwm0Pwm1T1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm0_pwm1_t1::R`](R) reader structure"]
impl crate::Readable for Pwm0Pwm1T1Spec {}
#[doc = "`write(|w| ..)` method takes [`pwm0_pwm1_t1::W`](W) writer structure"]
impl crate::Writable for Pwm0Pwm1T1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm0_pwm1_t1 to value 0"]
impl crate::Resettable for Pwm0Pwm1T1Spec {}
