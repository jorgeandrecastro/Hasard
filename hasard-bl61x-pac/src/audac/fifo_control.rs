#[doc = "Register `fifo_control` reader"]
pub type R = crate::R<FifoControlSpec>;
#[doc = "Register `fifo_control` writer"]
pub type W = crate::W<FifoControlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Controls audio output FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoControlSpec;
impl crate::RegisterSpec for FifoControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_control::R`](R) reader structure"]
impl crate::Readable for FifoControlSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_control::W`](W) writer structure"]
impl crate::Writable for FifoControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_control to value 0"]
impl crate::Resettable for FifoControlSpec {}
