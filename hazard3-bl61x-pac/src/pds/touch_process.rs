#[doc = "Register `touch_process` reader"]
pub type R = crate::R<TouchProcessSpec>;
#[doc = "Register `touch_process` writer"]
pub type W = crate::W<TouchProcessSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_process::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_process::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchProcessSpec;
impl crate::RegisterSpec for TouchProcessSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_process::R`](R) reader structure"]
impl crate::Readable for TouchProcessSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_process::W`](W) writer structure"]
impl crate::Writable for TouchProcessSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_process to value 0"]
impl crate::Resettable for TouchProcessSpec {}
