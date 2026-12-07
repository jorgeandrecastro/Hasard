#[doc = "Register `touch_config` reader"]
pub type R = crate::R<TouchConfigSpec>;
#[doc = "Register `touch_config` writer"]
pub type W = crate::W<TouchConfigSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchConfigSpec;
impl crate::RegisterSpec for TouchConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_config::R`](R) reader structure"]
impl crate::Readable for TouchConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_config::W`](W) writer structure"]
impl crate::Writable for TouchConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_config to value 0"]
impl crate::Resettable for TouchConfigSpec {}
