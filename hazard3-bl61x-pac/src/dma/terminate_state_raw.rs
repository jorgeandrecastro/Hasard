#[doc = "Register `terminate_state_raw` reader"]
pub type R = crate::R<TerminateStateRawSpec>;
#[doc = "Register `terminate_state_raw` writer"]
pub type W = crate::W<TerminateStateRawSpec>;
#[doc = "Field `dma_rawinttcstatus` reader - "]
pub type DmaRawinttcstatusR = crate::FieldReader;
#[doc = "Field `dma_rawinttcstatus` writer - "]
pub type DmaRawinttcstatusW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinttcstatus(&self) -> DmaRawinttcstatusR {
        DmaRawinttcstatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinttcstatus(&mut self) -> DmaRawinttcstatusW<'_, TerminateStateRawSpec> {
        DmaRawinttcstatusW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_state_raw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_state_raw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TerminateStateRawSpec;
impl crate::RegisterSpec for TerminateStateRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`terminate_state_raw::R`](R) reader structure"]
impl crate::Readable for TerminateStateRawSpec {}
#[doc = "`write(|w| ..)` method takes [`terminate_state_raw::W`](W) writer structure"]
impl crate::Writable for TerminateStateRawSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets terminate_state_raw to value 0"]
impl crate::Resettable for TerminateStateRawSpec {}
