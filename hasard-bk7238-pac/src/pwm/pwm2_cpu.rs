#[doc = "Register `pwm2_cpu` reader"]
pub type R = crate::R<Pwm2CpuSpec>;
#[doc = "Register `pwm2_cpu` writer"]
pub type W = crate::W<Pwm2CpuSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "pwm2_cpu register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_cpu::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_cpu::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm2CpuSpec;
impl crate::RegisterSpec for Pwm2CpuSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm2_cpu::R`](R) reader structure"]
impl crate::Readable for Pwm2CpuSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm2_cpu::W`](W) writer structure"]
impl crate::Writable for Pwm2CpuSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm2_cpu to value 0"]
impl crate::Resettable for Pwm2CpuSpec {}
