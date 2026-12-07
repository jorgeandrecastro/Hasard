#[doc = "Register `fifo_state` reader"]
pub type R = crate::R<FifoStateSpec>;
#[doc = "Register `fifo_state` writer"]
pub type W = crate::W<FifoStateSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Gets states of audio output FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoStateSpec;
impl crate::RegisterSpec for FifoStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_state::R`](R) reader structure"]
impl crate::Readable for FifoStateSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_state::W`](W) writer structure"]
impl crate::Writable for FifoStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_state to value 0"]
impl crate::Resettable for FifoStateSpec {}
