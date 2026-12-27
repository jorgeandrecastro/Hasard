#[doc = "Register `pwm1_cpu` reader"]
pub type R = crate::R<Pwm1CpuSpec>;
#[doc = "Register `pwm1_cpu` writer"]
pub type W = crate::W<Pwm1CpuSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "pwm1_cpu register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_cpu::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_cpu::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm1CpuSpec;
impl crate::RegisterSpec for Pwm1CpuSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm1_cpu::R`](R) reader structure"]
impl crate::Readable for Pwm1CpuSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm1_cpu::W`](W) writer structure"]
impl crate::Writable for Pwm1CpuSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm1_cpu to value 0"]
impl crate::Resettable for Pwm1CpuSpec {}
