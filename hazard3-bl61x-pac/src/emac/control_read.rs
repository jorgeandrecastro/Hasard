#[doc = "Register `control_read` reader"]
pub type R = crate::R<ControlReadSpec>;
#[doc = "Register `control_read` writer"]
pub type W = crate::W<ControlReadSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Read data from MII physcial layer\n\nYou can [`read`](crate::Reg::read) this register and get [`control_read::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`control_read::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ControlReadSpec;
impl crate::RegisterSpec for ControlReadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`control_read::R`](R) reader structure"]
impl crate::Readable for ControlReadSpec {}
#[doc = "`write(|w| ..)` method takes [`control_read::W`](W) writer structure"]
impl crate::Writable for ControlReadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets control_read to value 0"]
impl crate::Resettable for ControlReadSpec {}
