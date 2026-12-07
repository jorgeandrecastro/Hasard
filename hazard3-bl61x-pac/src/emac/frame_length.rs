#[doc = "Register `frame_length` reader"]
pub type R = crate::R<FrameLengthSpec>;
#[doc = "Register `frame_length` writer"]
pub type W = crate::W<FrameLengthSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Minimum and maximum ethernet frame length\n\nYou can [`read`](crate::Reg::read) this register and get [`frame_length::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frame_length::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FrameLengthSpec;
impl crate::RegisterSpec for FrameLengthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`frame_length::R`](R) reader structure"]
impl crate::Readable for FrameLengthSpec {}
#[doc = "`write(|w| ..)` method takes [`frame_length::W`](W) writer structure"]
impl crate::Writable for FrameLengthSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets frame_length to value 0"]
impl crate::Resettable for FrameLengthSpec {}
