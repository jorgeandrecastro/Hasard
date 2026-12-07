#[doc = "Register `pulse_width` reader"]
pub type R = crate::R<PulseWidthSpec>;
#[doc = "Register `pulse_width` writer"]
pub type W = crate::W<PulseWidthSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Pulse-Width Modulator control\n\nYou can [`read`](crate::Reg::read) this register and get [`pulse_width::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pulse_width::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PulseWidthSpec;
impl crate::RegisterSpec for PulseWidthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pulse_width::R`](R) reader structure"]
impl crate::Readable for PulseWidthSpec {}
#[doc = "`write(|w| ..)` method takes [`pulse_width::W`](W) writer structure"]
impl crate::Writable for PulseWidthSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pulse_width to value 0"]
impl crate::Resettable for PulseWidthSpec {}
