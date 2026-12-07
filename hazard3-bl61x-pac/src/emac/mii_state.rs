#[doc = "Register `mii_state` reader"]
pub type R = crate::R<MiiStateSpec>;
#[doc = "Register `mii_state` writer"]
pub type W = crate::W<MiiStateSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "MII bus and link layer state\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MiiStateSpec;
impl crate::RegisterSpec for MiiStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mii_state::R`](R) reader structure"]
impl crate::Readable for MiiStateSpec {}
#[doc = "`write(|w| ..)` method takes [`mii_state::W`](W) writer structure"]
impl crate::Writable for MiiStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mii_state to value 0"]
impl crate::Resettable for MiiStateSpec {}
