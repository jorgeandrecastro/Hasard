#[doc = "Register `bootaddr` reader"]
pub type R = crate::R<BootaddrSpec>;
#[doc = "Register `bootaddr` writer"]
pub type W = crate::W<BootaddrSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "< EFUSE boot address register\n\nYou can [`read`](crate::Reg::read) this register and get [`bootaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bootaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BootaddrSpec;
impl crate::RegisterSpec for BootaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bootaddr::R`](R) reader structure"]
impl crate::Readable for BootaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`bootaddr::W`](W) writer structure"]
impl crate::Writable for BootaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bootaddr to value 0"]
impl crate::Resettable for BootaddrSpec {}
