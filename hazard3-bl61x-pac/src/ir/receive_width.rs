#[doc = "Register `receive_width` reader"]
pub type R = crate::R<ReceiveWidthSpec>;
#[doc = "Register `receive_width` writer"]
pub type W = crate::W<ReceiveWidthSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_width::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_width::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveWidthSpec;
impl crate::RegisterSpec for ReceiveWidthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_width::R`](R) reader structure"]
impl crate::Readable for ReceiveWidthSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_width::W`](W) writer structure"]
impl crate::Writable for ReceiveWidthSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_width to value 0"]
impl crate::Resettable for ReceiveWidthSpec {}
