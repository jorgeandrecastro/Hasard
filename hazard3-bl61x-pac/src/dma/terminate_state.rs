#[doc = "Register `terminate_state` reader"]
pub type R = crate::R<TerminateStateSpec>;
#[doc = "Register `terminate_state` writer"]
pub type W = crate::W<TerminateStateSpec>;
#[doc = "Field `dma_inttcstatus` reader - "]
pub type DmaInttcstatusR = crate::FieldReader;
#[doc = "Field `dma_inttcstatus` writer - "]
pub type DmaInttcstatusW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcstatus(&self) -> DmaInttcstatusR {
        DmaInttcstatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcstatus(&mut self) -> DmaInttcstatusW<'_, TerminateStateSpec> {
        DmaInttcstatusW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TerminateStateSpec;
impl crate::RegisterSpec for TerminateStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`terminate_state::R`](R) reader structure"]
impl crate::Readable for TerminateStateSpec {}
#[doc = "`write(|w| ..)` method takes [`terminate_state::W`](W) writer structure"]
impl crate::Writable for TerminateStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets terminate_state to value 0"]
impl crate::Resettable for TerminateStateSpec {}
