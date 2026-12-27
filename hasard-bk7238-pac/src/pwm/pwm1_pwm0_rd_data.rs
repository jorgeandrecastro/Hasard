#[doc = "Register `pwm1_pwm0_rd_data` reader"]
pub type R = crate::R<Pwm1Pwm0RdDataSpec>;
#[doc = "Register `pwm1_pwm0_rd_data` writer"]
pub type W = crate::W<Pwm1Pwm0RdDataSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "pwm1_pwm0_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_rd_data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_rd_data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm1Pwm0RdDataSpec;
impl crate::RegisterSpec for Pwm1Pwm0RdDataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm1_pwm0_rd_data::R`](R) reader structure"]
impl crate::Readable for Pwm1Pwm0RdDataSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm1_pwm0_rd_data::W`](W) writer structure"]
impl crate::Writable for Pwm1Pwm0RdDataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm1_pwm0_rd_data to value 0"]
impl crate::Resettable for Pwm1Pwm0RdDataSpec {}
