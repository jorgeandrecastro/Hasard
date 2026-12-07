#[doc = "Register `zero_signal` reader"]
pub type R = crate::R<ZeroSignalSpec>;
#[doc = "Register `zero_signal` writer"]
pub type W = crate::W<ZeroSignalSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Zero signal detection\n\nYou can [`read`](crate::Reg::read) this register and get [`zero_signal::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`zero_signal::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ZeroSignalSpec;
impl crate::RegisterSpec for ZeroSignalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`zero_signal::R`](R) reader structure"]
impl crate::Readable for ZeroSignalSpec {}
#[doc = "`write(|w| ..)` method takes [`zero_signal::W`](W) writer structure"]
impl crate::Writable for ZeroSignalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets zero_signal to value 0"]
impl crate::Resettable for ZeroSignalSpec {}
