#[doc = "Register `touch_channel` reader"]
pub type R = crate::R<TouchChannelSpec>;
#[doc = "Register `touch_channel` writer"]
pub type W = crate::W<TouchChannelSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_channel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_channel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchChannelSpec;
impl crate::RegisterSpec for TouchChannelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_channel::R`](R) reader structure"]
impl crate::Readable for TouchChannelSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_channel::W`](W) writer structure"]
impl crate::Writable for TouchChannelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_channel to value 0"]
impl crate::Resettable for TouchChannelSpec {}
