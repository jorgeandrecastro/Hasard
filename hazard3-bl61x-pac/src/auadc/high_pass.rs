#[doc = "Register `high_pass` reader"]
pub type R = crate::R<HighPassSpec>;
#[doc = "Register `high_pass` writer"]
pub type W = crate::W<HighPassSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "High-Pass Filter control register\n\nYou can [`read`](crate::Reg::read) this register and get [`high_pass::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`high_pass::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HighPassSpec;
impl crate::RegisterSpec for HighPassSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`high_pass::R`](R) reader structure"]
impl crate::Readable for HighPassSpec {}
#[doc = "`write(|w| ..)` method takes [`high_pass::W`](W) writer structure"]
impl crate::Writable for HighPassSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets high_pass to value 0"]
impl crate::Resettable for HighPassSpec {}
