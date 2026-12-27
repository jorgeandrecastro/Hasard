#[doc = "Register `sw_retention` reader"]
pub type R = crate::R<SwRetentionSpec>;
#[doc = "Register `sw_retention` writer"]
pub type W = crate::W<SwRetentionSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "sw_retention register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_retention::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_retention::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwRetentionSpec;
impl crate::RegisterSpec for SwRetentionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sw_retention::R`](R) reader structure"]
impl crate::Readable for SwRetentionSpec {}
#[doc = "`write(|w| ..)` method takes [`sw_retention::W`](W) writer structure"]
impl crate::Writable for SwRetentionSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sw_retention to value 0"]
impl crate::Resettable for SwRetentionSpec {}
