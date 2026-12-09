#[doc = "Register `backed_gap` reader"]
pub type R = crate::R<BackedGapSpec>;
#[doc = "Register `backed_gap` writer"]
pub type W = crate::W<BackedGapSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Back-to-back inter-packet gap register\n\nYou can [`read`](crate::Reg::read) this register and get [`backed_gap::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backed_gap::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackedGapSpec;
impl crate::RegisterSpec for BackedGapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backed_gap::R`](R) reader structure"]
impl crate::Readable for BackedGapSpec {}
#[doc = "`write(|w| ..)` method takes [`backed_gap::W`](W) writer structure"]
impl crate::Writable for BackedGapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets backed_gap to value 0"]
impl crate::Resettable for BackedGapSpec {}
