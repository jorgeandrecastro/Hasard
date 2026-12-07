#[doc = "Register `control_write` reader"]
pub type R = crate::R<ControlWriteSpec>;
#[doc = "Register `control_write` writer"]
pub type W = crate::W<ControlWriteSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Write data to MII physcial layer\n\nYou can [`read`](crate::Reg::read) this register and get [`control_write::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`control_write::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ControlWriteSpec;
impl crate::RegisterSpec for ControlWriteSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`control_write::R`](R) reader structure"]
impl crate::Readable for ControlWriteSpec {}
#[doc = "`write(|w| ..)` method takes [`control_write::W`](W) writer structure"]
impl crate::Writable for ControlWriteSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets control_write to value 0"]
impl crate::Resettable for ControlWriteSpec {}
