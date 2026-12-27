#[doc = "Register `rosc_cal` reader"]
pub type R = crate::R<RoscCalSpec>;
#[doc = "Register `rosc_cal` writer"]
pub type W = crate::W<RoscCalSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "rosc_cal register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_cal::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_cal::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RoscCalSpec;
impl crate::RegisterSpec for RoscCalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rosc_cal::R`](R) reader structure"]
impl crate::Readable for RoscCalSpec {}
#[doc = "`write(|w| ..)` method takes [`rosc_cal::W`](W) writer structure"]
impl crate::Writable for RoscCalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rosc_cal to value 0"]
impl crate::Resettable for RoscCalSpec {}
