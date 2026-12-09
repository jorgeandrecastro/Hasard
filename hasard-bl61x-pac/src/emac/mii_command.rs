#[doc = "Register `mii_command` reader"]
pub type R = crate::R<MiiCommandSpec>;
#[doc = "Register `mii_command` writer"]
pub type W = crate::W<MiiCommandSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "MII control data, read and scan state\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_command::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_command::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MiiCommandSpec;
impl crate::RegisterSpec for MiiCommandSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mii_command::R`](R) reader structure"]
impl crate::Readable for MiiCommandSpec {}
#[doc = "`write(|w| ..)` method takes [`mii_command::W`](W) writer structure"]
impl crate::Writable for MiiCommandSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mii_command to value 0"]
impl crate::Resettable for MiiCommandSpec {}
